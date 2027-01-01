// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use bytemuck::{Pod, Zeroable};
use teksilo_core::ColorProp;
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::styles::{PaintState, Theme};
use teksilo_gpu::wgpu;
use teksilo_tokens::{Color, SurfaceRole, TextRole};

/// How many styles a [`Palette`] holds.
pub const STYLES: usize = 16;

/// How much wider lines and points are for a user who asked for more contrast.
const HIGH_CONTRAST: f32 = 1.5;

/// The name a unit's items go by in the [`Palette`]: an index below
/// [`STYLES`].
///
/// An item that says its style and not its color costs nothing when the theme
/// changes: its buffer stays as it is, and only the palette is sent again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Style(pub u8);

impl Style {
    /// The same item in a color of its own, which the theme does not change.
    /// The style still says its width.
    pub fn color(self, color: Color) -> Paint {
        Paint::from(self).color(color)
    }

    /// The same item, known by `key` to [`Marks`](crate::Marks). The two largest
    /// numbers are no keys.
    pub fn key(self, key: u32) -> Paint {
        Paint::from(self).key(key)
    }
}

/// How one item is painted: its style, and for some a color and a key of their
/// own. A [`Style`] is one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    style: Style,
    color: Option<Color>,
    key: Option<u32>,
    selected: bool,
}

impl From<Style> for Paint {
    fn from(style: Style) -> Self {
        Self {
            style,
            color: None,
            key: None,
            selected: false,
        }
    }
}

impl Paint {
    /// See [`Style::color`].
    pub fn color(self, color: Color) -> Self {
        Self {
            color: Some(color),
            ..self
        }
    }

    /// See [`Style::key`].
    pub fn key(self, key: u32) -> Self {
        Self {
            key: Some(key),
            ..self
        }
    }

    /// Show it as the one of [`Marks::selected`](crate::Marks::selected), where
    /// several are. Unlike that one, it takes another list of the items to
    /// change.
    pub fn selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }
}

/// [`Paint`] as the shaders read it.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub(crate) struct PaintData {
    /// Encoded in sRGB, as it comes.
    color: [u8; 4],
    /// The style, 256 when `color` counts, and 512 when it is selected.
    pub(crate) style: u32,
    key: u32,
}

/// Of an item that [`Paint::selected`] says is.
pub(crate) const SELECTED: u32 = 512;

/// Of an item with no key.
const NO_KEY: u32 = u32::MAX;

/// Of a state that no item is in: not the one of an item with no key.
pub(crate) const NO_ITEM: u32 = NO_KEY - 1;

/// `key`, or `none` where it is not one.
pub(crate) fn key_or(key: Option<u32>, none: u32) -> u32 {
    key.filter(|key| *key < NO_ITEM).unwrap_or(none)
}

impl From<Paint> for PaintData {
    fn from(paint: Paint) -> Self {
        let Style(style) = paint.style;
        assert!(
            usize::from(style) < STYLES,
            "{:?}: a palette has {STYLES} styles",
            paint.style
        );
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Self {
            color: paint.color.map_or([0; 4], |c| c.to_array().map(byte)),
            style: u32::from(style)
                | u32::from(paint.color.is_some()) << 8
                | if paint.selected { SELECTED } else { 0 },
            key: key_or(paint.key, NO_KEY),
        }
    }
}

/// What a [`Style`] looks like.
#[derive(Debug, Clone)]
pub struct Look {
    color: ColorProp,
    behind: Option<ColorProp>,
    width: f32,
    radius: f32,
    lift: f32,
    in_model_units: bool,
}

impl Look {
    /// A theme role or a color, one logical point wide.
    pub fn new(color: impl Into<ColorProp>) -> Self {
        Self {
            color: color.into(),
            behind: None,
            width: 1.0,
            radius: 0.0,
            lift: 1.0,
            in_model_units: false,
        }
    }

    /// Of a line, across a point, or the size of the text of a label, in logical
    /// points.
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    /// The width is in the units of the model: it grows with the zoom.
    pub fn in_model_units(self) -> Self {
        Self {
            in_model_units: true,
            ..self
        }
    }

    /// Put a plate of this color behind a label.
    pub fn on(self, behind: impl Into<ColorProp>) -> Self {
        Self {
            behind: Some(behind.into()),
            ..self
        }
    }

    /// Round the corners of a rectangle by this many logical points.
    pub fn rounded(self, radius: f32) -> Self {
        Self { radius, ..self }
    }

    /// A little before what it is on, as the edge of a face is.
    pub fn lifted(self) -> Self {
        Self {
            lift: 1.002,
            ..self
        }
    }

    /// Before all that is not, whatever hides it: a measure through a wall. Of
    /// two in front, the nearer one hides the other, and a label hides what is
    /// not one.
    ///
    /// It has the nearest eighth of the depths, where an
    /// [`Orbit`](crate::Orbit) has nothing else but what nearly touches the eye.
    /// A [`Camera`](crate::Camera) of your own keeps its depths under 0.875 to
    /// have the same.
    pub fn in_front(self) -> Self {
        Self { lift: 0.0, ..self }
    }
}

/// The colors of one picture, in the theme the window paints with.
///
/// ```
/// use teksilo_core::presets::intui;
/// use teksilo_core::styles::PaintState;
/// use teksilo_gpu_kit::{Look, Palette, Style};
/// use teksilo_tokens::TextRole;
///
/// const EDGE: Style = Style(0);
///
/// let state = PaintState { window_active: true, high_contrast: false };
/// let palette = Palette::of(&intui::dark(), state)
///     .style(EDGE, Look::new(TextRole::Primary).width(1.4));
/// # let _ = palette;
/// ```
#[derive(Debug, Clone)]
pub struct Palette {
    theme: Theme,
    high_contrast: bool,
    text_scale: f32,
    background: Color,
    styles: [StyleData; STYLES],
}

/// A style as the shaders read it.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub(crate) struct StyleData {
    color: [f32; 4],
    /// Of the plate of a label. Without alpha, there is none.
    behind: [f32; 4],
    pub(crate) width: f32,
    /// What the depth is multiplied by.
    lift: f32,
    pub(crate) in_model_units: u32,
    /// Of the corners of a rectangle.
    radius: f32,
}

/// What every picture needs of the palette.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub(crate) struct PaletteData {
    accent: [f32; 4],
    on_accent: [f32; 4],
    ink: [f32; 4],
    pub(crate) styles: [StyleData; STYLES],
}

impl Palette {
    /// Of `theme` as a window in `state` paints it: muted where it is not the
    /// active one, stronger where the user asked for more contrast.
    pub fn of(theme: &Theme, state: PaintState) -> Self {
        let theme = theme.for_paint_state(state);
        let ink = linear(theme.colors.text_primary);
        Self {
            high_contrast: state.high_contrast,
            text_scale: 1.0,
            background: SurfaceRole::Sunken.resolve(&theme.colors),
            styles: [StyleData {
                color: ink,
                behind: [0.0; 4],
                width: 1.0,
                lift: 1.0,
                in_model_units: 0,
                radius: 0.0,
            }; STYLES],
            theme,
        }
    }

    /// The palette of the window a widget is built in, as it changes. Give it
    /// to [`GpuView::redraw_on`](teksilo_gpu::GpuView::redraw_on) in the place
    /// of the theme, and read it in `render`.
    pub fn signal(ctx: &BuildContext) -> Signal<Self> {
        let state = ctx.window_active_signal().zip(&ctx.high_contrast_signal());
        ctx.theme_signal()
            .zip3(&state, &ctx.text_scale_signal())
            .map(|(theme, (window_active, high_contrast), text_scale)| {
                let state = PaintState {
                    window_active: *window_active,
                    high_contrast: *high_contrast,
                };
                Self::of(theme, state).text_scale(*text_scale)
            })
    }

    /// What the user asked text to be multiplied by, which
    /// [`signal`](Self::signal) knows.
    pub fn text_scale(self, text_scale: f32) -> Self {
        Self { text_scale, ..self }
    }

    /// Say what a style looks like. One that is not said is a line of one point
    /// in the color of the text.
    pub fn style(mut self, style: Style, look: Look) -> Self {
        self.styles[usize::from(style.0)] = StyleData {
            color: linear(self.color(look.color)),
            behind: look.behind.map_or([0.0; 4], |c| linear(self.color(c))),
            width: look.width,
            lift: look.lift,
            in_model_units: look.in_model_units.into(),
            radius: look.radius,
        };
        self
    }

    /// Fill the picture with another color than the theme's sunken surface.
    pub fn background(mut self, color: impl Into<ColorProp>) -> Self {
        self.background = self.color(color);
        self
    }

    /// A role, or any other color, as this palette has it: to mix it, or for a
    /// shader of the application's own, through [`linear`].
    pub fn color(&self, color: impl Into<ColorProp>) -> Color {
        color.into().resolve(&self.theme, true)
    }

    /// What [`GpuFrame::begin`](teksilo_gpu::GpuFrame::begin) clears with.
    pub fn clear(&self) -> wgpu::Color {
        let [r, g, b, a] = linear(self.background).map(f64::from);
        // The picture's colors are premultiplied by their alpha.
        wgpu::Color {
            r: r * a,
            g: g * a,
            b: b * a,
            a,
        }
    }

    pub(crate) fn data(&self) -> PaletteData {
        PaletteData {
            accent: linear(self.color(SurfaceRole::Accent)),
            on_accent: linear(self.color(TextRole::OnAccent)),
            ink: linear(self.color(TextRole::Primary)),
            styles: self.styles,
        }
    }

    /// What text, then lines and points, are multiplied by where their size is
    /// in logical points.
    pub(crate) fn scales(&self) -> [f32; 2] {
        let wider = if self.high_contrast {
            HIGH_CONTRAST
        } else {
            1.0
        };
        [self.text_scale, wider]
    }
}

/// A color, encoded in sRGB as a theme's are, as the linear light a shader
/// works in.
pub fn linear(color: Color) -> [f32; 4] {
    let decode = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b, a] = color.to_array();
    [decode(r), decode(g), decode(b), a]
}
