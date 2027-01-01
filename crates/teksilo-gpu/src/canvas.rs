// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Teksilo's text and shapes in a texture a renderer samples.
//!
//! The application's closure runs in the view's `paint`, where the window's
//! typesetter is, and only records. The window's renderer draws what was
//! recorded before it asks for the picture. Until then the sheet stays stale:
//! where the glyph atlas had to let go of glyphs, the window paints everything
//! again before it draws, and this has to be part of it.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use teksilo_canvas::{Canvas, RenderFrame};
use teksilo_core::environment::LayoutDirection;
use teksilo_core::language::LanguageTag;
use teksilo_core::{PaintContext, Signal};
use teksilo_render::gpu_content::Sheet;

use crate::host::Host;
use crate::view::Attach;

type Paint = Box<dyn Fn(&mut Canvas, &PaintContext<'_>)>;

/// A sheet of Teksilo's text, icons and shapes, as a texture for a
/// [`GpuRenderer`](crate::GpuRenderer): labels that the model hides, that lean
/// with a surface or that shrink with the distance.
///
/// Labels that stay upright and in front of the picture need none: a widget
/// over the view paints them, for less.
///
/// Draw many labels on one sheet, each in its own rectangle, and give the shader
/// the rectangle of each. Give the sheet to the view with
/// [`GpuView::canvas`](crate::GpuView::canvas), and take its texture with
/// [`GpuFrame::canvas`](crate::GpuFrame::canvas).
///
/// The closure runs when the sheet has to be drawn again: when a signal named
/// with [`redraw_on`](Self::redraw_on) changes, and when the theme, the
/// language, the size of text or the window's scale do. The renderer then runs
/// once more, unless the view failed and waits for a request. Moving the camera does neither. The closure is given the
/// context a widget paints with. It draws no live image, no `GpuView` and no
/// shader animation.
///
/// A sheet belongs to one view. `Clone` shares it.
///
/// ```
/// use teksilo_canvas::Rect;
/// use teksilo_core::Signal;
/// use teksilo_gpu::GpuCanvas;
///
/// let names = Signal::new(vec!["Kernel".to_string(), "Shell".to_string()]);
/// let shown = names.clone();
/// let labels = GpuCanvas::new(512.0, 1024.0, move |canvas, ctx| {
///     let style = &ctx.theme.typography.body;
///     for (i, name) in shown.get().iter().enumerate() {
///         let cell = Rect::new(0.0, 32.0 * i as f32, 512.0, 32.0);
///         canvas.draw_text(name, cell, style, ctx.theme.colors.text_primary);
///     }
/// })
/// .redraw_on(&names)
/// .mipmaps(true);
/// # let _ = labels;
/// ```
#[derive(Clone)]
pub struct GpuCanvas(pub(crate) Rc<Canvases>);

pub(crate) struct Canvases {
    size: (f32, f32),
    mipmaps: Cell<bool>,
    paint: Paint,
    pub(crate) redraw_on: RefCell<Vec<Attach>>,
    /// Whether the texture shows something else than the closure would draw.
    stale: Cell<bool>,
    /// What the closure was told when it last ran.
    told: RefCell<Option<Told>>,
    /// What it drew, until the renderer takes it.
    recorded: RefCell<Option<RenderFrame>>,
    texture: RefCell<Option<Result<wgpu::TextureView, String>>>,
    /// The view it was last given to.
    owner: RefCell<Weak<Host>>,
}

/// What a closure reads in its context that no signal is watched for.
#[derive(PartialEq)]
struct Told {
    window_active: bool,
    enabled: bool,
    high_contrast: bool,
    reduced_motion: bool,
    large_text: bool,
    text_scale: f32,
    direction: LayoutDirection,
    language: Option<LanguageTag>,
}

impl Told {
    fn by(ctx: &PaintContext<'_>) -> Self {
        Self {
            window_active: ctx.window_active,
            enabled: ctx.effective_enabled,
            high_contrast: ctx.prefers_high_contrast,
            reduced_motion: ctx.prefers_reduced_motion,
            large_text: ctx.prefers_large_text,
            text_scale: ctx.text_scale,
            direction: ctx.layout_direction,
            language: ctx.content_language.clone(),
        }
    }
}

impl GpuCanvas {
    /// A sheet of `width` by `height` logical points that `paint` draws on,
    /// transparent where it does not. The texture is that many times the
    /// window's scale, or less where the GPU has none that large.
    ///
    /// # Panics
    ///
    /// On a side that is not above 0.
    pub fn new(
        width: f32,
        height: f32,
        paint: impl Fn(&mut Canvas, &PaintContext<'_>) + 'static,
    ) -> Self {
        assert!(width > 0.0 && height > 0.0, "a GpuCanvas has a size");
        Self(Rc::new(Canvases {
            size: (width, height),
            mipmaps: Cell::new(false),
            paint: Box::new(paint),
            redraw_on: RefCell::default(),
            stale: Cell::new(true),
            told: RefCell::default(),
            recorded: RefCell::default(),
            texture: RefCell::default(),
            owner: RefCell::default(),
        }))
    }

    /// Draw the sheet again when `signal` changes, and the picture with it. Call
    /// it once per signal the closure reads, before the sheet is given to its
    /// view.
    pub fn redraw_on<T: Clone + 'static>(self, signal: &Signal<T>) -> Self {
        let signal = signal.clone();
        self.0
            .redraw_on
            .borrow_mut()
            .push(Box::new(move |ctx, redraw| {
                ctx.effect(&signal, move |_| redraw());
            }));
        self
    }

    /// Give the texture smaller copies of itself, for a sampler with a
    /// `mipmap_filter`: text far from the camera stays smooth. A third more
    /// memory. Leave a few empty points between two labels, which the smaller
    /// copies mix.
    pub fn mipmaps(self, mipmaps: bool) -> Self {
        self.0.mipmaps.set(mipmaps);
        self
    }
}

impl fmt::Debug for GpuCanvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuCanvas")
            .field("size", &self.0.size)
            .field("mipmaps", &self.0.mipmaps.get())
            .field("stale", &self.0.stale.get())
            .finish_non_exhaustive()
    }
}

impl Canvases {
    pub(crate) fn give_to(&self, host: &Rc<Host>) {
        *self.owner.borrow_mut() = Rc::downgrade(host);
        self.forget();
    }

    fn is_of(&self, host: &Host) -> bool {
        std::ptr::eq(self.owner.borrow().as_ptr(), host)
    }

    /// Have it drawn again.
    pub(crate) fn set_stale(&self) {
        self.stale.set(true);
    }

    /// Whether the view has to paint for it.
    pub(crate) fn needs_paint(&self) -> bool {
        self.stale.get() || !matches!(&*self.texture.borrow(), Some(Ok(_)))
    }

    /// Whether `host`'s renderer can be run: there is a texture, or a reason why
    /// there never will be.
    pub(crate) fn is_drawn(&self, host: &Host) -> bool {
        self.texture.borrow().is_some() || !self.is_of(host)
    }

    /// Let go of everything that is on the GPU, if it is `host`'s.
    pub(crate) fn release(&self, host: &Host) {
        if self.is_of(host) {
            self.forget();
        }
    }

    fn forget(&self) {
        self.stale.set(true);
        *self.recorded.borrow_mut() = None;
        *self.texture.borrow_mut() = None;
    }

    /// Run the closure, if what it draws may have changed.
    pub(crate) fn record(&self, host: &Host, canvas: &Canvas, ctx: &PaintContext<'_>) {
        let is_of = self.is_of(host);
        debug_assert!(
            is_of,
            "a GpuCanvas was given to two views: make one for each"
        );
        let told = Told::by(ctx);
        if !is_of || (!self.needs_paint() && self.told.borrow().as_ref() == Some(&told)) {
            return;
        }
        *self.told.borrow_mut() = Some(told);
        // The sheet is not drawn at the zoom the view is under.
        let backend = canvas.text_backend().cloned();
        let zoom = backend.as_ref().map(|backend| {
            let mut backend = backend.borrow_mut();
            let zoom = backend.raster_scale();
            backend.set_raster_scale(1.0);
            zoom
        });
        let mut sheet = match &backend {
            Some(backend) => Canvas::with_text_backend(backend.clone()),
            None => Canvas::new(),
        };
        let ctx = PaintContext {
            theme: ctx.theme,
            scale_factor: 1.0,
            text_scale: ctx.text_scale,
            layout_direction: ctx.layout_direction,
            effective_enabled: ctx.effective_enabled,
            prefers_high_contrast: ctx.prefers_high_contrast,
            prefers_reduced_motion: ctx.prefers_reduced_motion,
            prefers_large_text: ctx.prefers_large_text,
            window_active: ctx.window_active,
            clip_bounds: None,
            content_language: ctx.content_language.clone(),
        };
        (self.paint)(&mut sheet, &ctx);
        if let (Some(backend), Some(zoom)) = (backend, zoom) {
            backend.borrow_mut().set_raster_scale(zoom);
        }
        self.stale.set(true);
        *self.recorded.borrow_mut() = Some(sheet.into_render_frame());
    }

    /// What was recorded since the last call. `fresh` is told once it is drawn.
    pub(crate) fn take(self: &Rc<Self>, fresh: Rc<Cell<bool>>) -> Option<Sheet> {
        let frame = self.recorded.borrow_mut().take()?;
        self.stale.set(false);
        let sheet = self.clone();
        Some(Sheet {
            frame,
            size: self.size,
            mipmaps: self.mipmaps.get(),
            done: Box::new(move |texture| {
                *sheet.texture.borrow_mut() = Some(texture);
                fresh.set(true);
            }),
        })
    }

    pub(crate) fn texture(&self) -> wgpu::TextureView {
        match &*self.texture.borrow() {
            Some(Ok(texture)) => texture.clone(),
            Some(Err(message)) => panic!("a GpuCanvas could not be drawn: {message}"),
            None => panic!("a GpuCanvas that this view was not given: see GpuView::canvas"),
        }
    }
}
