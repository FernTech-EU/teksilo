// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::fmt;
use std::rc::Rc;
use std::time::Instant;

use teksilo_canvas::{Canvas, GpuContent, Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::accesskit::Role;
use teksilo_core::{
    BindingLevel, BuildContext, LayoutContext, LayoutResponse, PaintContext, Prop, Signal, Widget,
    WidgetId,
};

use crate::host::Host;
use crate::redraw::GpuRedraw;
use crate::{GpuCanvas, GpuDepth, GpuExport, GpuImage, GpuRenderer, GpuTarget};

/// Whether a [`GpuView`] has a picture to show.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GpuStatus {
    /// Nothing was drawn yet. It stays so where there is no GPU.
    Preparing,
    /// The last render succeeded.
    Ready,
    /// The last one failed, with the reason. The view shows the last good
    /// picture, and runs its renderer again at the next request.
    Failed(String),
}

/// Makes a mounted view follow one signal, its type erased: what it is given is
/// called at each change.
pub(crate) type Attach = Box<dyn Fn(&mut BuildContext, Rc<dyn Fn()>)>;

/// A widget an application draws with wgpu. See the [crate] documentation.
///
/// It fills the space it is given, and takes [`ideal_size`](Self::ideal_size)
/// where it is given none. A `ZStack` is such a place, being as large as its
/// content: put the stack in an `Expand` to have view and overlaid widgets fill
/// what is around them. Input is the widget's as any other's: attach
/// `on_drag`, `on_scroll` or `focusable` to it.
pub struct GpuView {
    host: Rc<Host>,
    content: GpuContent,
    label: Option<Prop<String>>,
    a11y_hidden: bool,
    ideal: Size,
    redraw_on: Vec<Attach>,
}

impl GpuView {
    /// A view `renderer` draws.
    pub fn new(renderer: impl GpuRenderer) -> Self {
        let host = Rc::new(Host::new(renderer));
        Self {
            content: teksilo_render::gpu_content::gpu_content(host.clone()),
            host,
            label: None,
            a11y_hidden: false,
            ideal: Size::new(320.0, 240.0),
            redraw_on: Vec::new(),
        }
    }

    /// What the view shows, for a screen reader. Give it, or call
    /// [`a11y_hidden`](Self::a11y_hidden): a debug build asserts one of them.
    /// What is in the picture is listed with
    /// [`access_objects`](teksilo_core::WidgetBuilder::access_objects).
    pub fn label(mut self, label: impl Into<Prop<String>>) -> Self {
        let label = label.into();
        *self.host.name.borrow_mut() = label.get();
        self.label = Some(label);
        self
    }

    /// Hide a decorative view from assistive technology: what it shows is said
    /// by text beside it.
    pub fn a11y_hidden(mut self) -> Self {
        self.a11y_hidden = true;
        self
    }

    /// Give the renderer a depth target. It is cleared to 0, for a reversed
    /// depth compared with `Greater`.
    pub fn depth(self, depth: GpuDepth) -> Self {
        self.with_target(|t| t.depth = Some(depth.format()))
    }

    /// Samples per pixel: 1 (default) or 4, the counts every device has.
    ///
    /// # Panics
    ///
    /// On any other count.
    pub fn samples(self, samples: u32) -> Self {
        assert!(matches!(samples, 1 | 4), "a GpuView has 1 or 4 samples");
        self.with_target(|t| t.samples = samples)
    }

    /// Blend the picture over what is behind the view, its color premultiplied
    /// by its alpha. By default alpha is ignored.
    pub fn transparent(self) -> Self {
        self.host.opaque.set(false);
        self
    }

    /// The size taken where the parent proposes none (320 by 240).
    pub fn ideal_size(mut self, width: f32, height: f32) -> Self {
        self.ideal = Size::new(width, height);
        self
    }

    /// Run the renderer again when `signal` changes. Neither the view nor
    /// anything around it is laid out again. Call it once per signal the
    /// renderer reads.
    pub fn redraw_on<T: Clone + 'static>(mut self, signal: &Signal<T>) -> Self {
        let signal = signal.clone();
        self.redraw_on.push(Box::new(move |ctx, redraw| {
            ctx.effect(&signal, move |_| redraw());
        }));
        self
    }

    /// Give the renderer a sheet of Teksilo's text and shapes, for
    /// [`GpuFrame::canvas`](crate::GpuFrame::canvas). Call it once per sheet.
    pub fn canvas(self, canvas: &GpuCanvas) -> Self {
        canvas.0.give_to(&self.host);
        self.host.canvases.borrow_mut().push(canvas.clone());
        self
    }

    /// What the application keeps to follow the view and ask it to redraw.
    pub fn handle(&self) -> GpuViewHandle {
        GpuViewHandle {
            host: self.host.clone(),
        }
    }

    /// Have `canvas` drawn again with everything a widget would be.
    fn follow(&self, canvas: &GpuCanvas, ctx: &mut BuildContext) {
        let (sheet, redraw) = (Rc::downgrade(&canvas.0), self.host.redraw.clone());
        let stale: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(sheet) = sheet.upgrade() {
                sheet.set_stale();
                redraw.paint();
            }
        });
        stale();
        for attach in &*canvas.0.redraw_on.borrow() {
            attach(ctx, stale.clone());
        }
        let (theme, scale) = (ctx.theme_signal(), ctx.device_scale_signal());
        let locale = ctx.locale_signal();
        let (again, once_more) = (stale.clone(), stale.clone());
        ctx.effect(&theme, move |_| stale());
        ctx.effect(&scale, move |_| again());
        ctx.effect(&locale, move |_| once_more());
    }

    fn with_target(self, change: impl FnOnce(&mut GpuTarget)) -> Self {
        let mut target = self.host.target.get();
        change(&mut target);
        self.host.target.set(target);
        self
    }
}

impl fmt::Debug for GpuView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuView")
            .field("target", &self.host.target.get())
            .field("status", &self.host.status.get())
            .field("renders", &self.host.renders.get())
            .finish_non_exhaustive()
    }
}

/// Follows a mounted [`GpuView`], on the UI thread. `Clone` shares it.
#[derive(Clone)]
pub struct GpuViewHandle {
    host: Rc<Host>,
}

impl GpuViewHandle {
    /// Whether the view has a picture, reactively.
    pub fn status(&self) -> Signal<GpuStatus> {
        self.host.status.clone()
    }

    /// Asks for a redraw from any thread.
    pub fn redraw(&self) -> GpuRedraw {
        self.host.redraw.clone()
    }

    /// The view's size in logical points, zero before it is first painted. An
    /// event handler divides a position by it to cast a ray.
    pub fn size(&self) -> Size {
        self.host.size.get()
    }

    /// Draw the picture at another size into an image: for a printer, a
    /// thumbnail or the clipboard. The renderer and its resources are those of
    /// the screen; what lies over the view is not in the image. A view that was
    /// hidden since its last picture exports too.
    ///
    /// The picture is drawn before this returns, as things are now, in tiles
    /// where it is large: the renderer runs once for each, and
    /// [`GpuFrame::viewport`](crate::GpuFrame::viewport) says where the tile is.
    /// What it returns is ignored, and it does not count in
    /// [`renders`](Self::renders). `answer` comes later, once, on the UI thread, as
    /// long as the event loop runs.
    ///
    /// An `Err` says why there is no image: the view has no picture yet, or
    /// none since the GPU was lost, a side is larger than a texture of this GPU,
    /// there is not enough memory, the renderer failed, the GPU was lost on the
    /// way, or it was called from inside the renderer. The view keeps its picture.
    pub fn export(
        &self,
        export: GpuExport,
        answer: impl FnOnce(Result<GpuImage, String>) + 'static,
    ) {
        self.host.export(export, Box::new(answer));
    }

    /// How many times the renderer ran for the screen.
    pub fn renders(&self) -> u64 {
        self.host.renders.get()
    }
}

impl fmt::Debug for GpuViewHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuViewHandle")
            .field("status", &self.host.status.get())
            .field("renders", &self.host.renders.get())
            .finish()
    }
}

impl Widget for GpuView {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        ctx.attach_repaint_trigger(self.host.redraw.trigger());
        let redraw = self.host.redraw.clone();
        let redraw: Rc<dyn Fn()> = Rc::new(move || redraw.request());
        for attach in &self.redraw_on {
            attach(ctx, redraw.clone());
        }
        for canvas in &*self.host.canvases.borrow() {
            self.follow(canvas, ctx);
        }

        let id = ctx.self_id();
        if let Some(label) = &self.label {
            label.register_if_bound(id, ctx.binding_registry(), BindingLevel::AccessibilityOnly);
        }
        let shown = ctx.activation_signal(id);
        self.host.redraw.set_shown(shown.get());
        let host = self.host.clone();
        ctx.effect(&shown, move |shown| {
            host.redraw.set_shown(*shown);
            // What changed while it was hidden asked for no paint.
            if *shown && host.canvases.borrow().iter().any(|c| c.0.needs_paint()) {
                host.redraw.paint();
            }
        });

        *self.host.wake_at.borrow_mut() = Some(ctx.wake_at_handle());
        let host = self.host.clone();
        ctx.effect(&ctx.frame_tick(), move |_| host.tick(Instant::now()));
        vec![]
    }

    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(self.ideal.width, self.ideal.height).into()
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, ctx: &PaintContext) {
        self.host.size.set(bounds.size());
        for sheet in &*self.host.canvases.borrow() {
            sheet.0.record(&self.host, canvas, ctx);
        }
        canvas.draw_gpu_content(bounds, &self.content);
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        if self.a11y_hidden {
            builder.set_hidden();
            return;
        }
        debug_assert!(
            self.label.is_some(),
            "GpuView has no label: call .label(..) with what it shows, or .a11y_hidden()"
        );
        builder.set_role(Role::Image);
        if let Some(label) = &self.label {
            builder.set_name(label.get());
        }
    }
}
