// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::error::Error;

use teksilo_canvas::Size;
use teksilo_core::presets::intui;
use teksilo_core::styles::PaintState;
use teksilo_gpu::{GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuView, Next};
use teksilo_gpu_kit::testing::{Pixels, Window};
use teksilo_gpu_kit::{Camera, Look, Palette, Sight, Style, View};
use teksilo_tokens::Color;

pub const SIDE: u32 = 100;
pub const ACTIVE: PaintState = PaintState {
    window_active: true,
    high_contrast: false,
};

pub const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
pub const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
pub const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);

/// A renderer made of two closures.
pub struct Draw<S, D> {
    setup: S,
    draw: D,
}

impl<R: 'static, S, D> GpuRenderer for Draw<S, D>
where
    S: FnMut(&View) -> R + 'static,
    D: FnMut(&View, &mut R, &mut GpuFrame<'_>) + 'static,
{
    type Resources = (View, R);

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<(View, R), Box<dyn Error>> {
        let view = View::new(gpu.device, gpu.target);
        let units = (self.setup)(&view);
        Ok((view, units))
    }

    fn render(&mut self, (view, units): &mut (View, R), frame: &mut GpuFrame<'_>) -> Next {
        (self.draw)(view, units, frame);
        Next::Idle
    }
}

pub fn view<R: 'static>(
    setup: impl FnMut(&View) -> R + 'static,
    draw: impl FnMut(&View, &mut R, &mut GpuFrame<'_>) + 'static,
) -> GpuView {
    GpuView::new(Draw { setup, draw })
        .label("test")
        .depth(GpuDepth::Depth32Float)
}

/// What it draws in a window of [`SIDE`] by [`SIDE`]. `None` without a GPU.
pub fn picture<R: 'static>(
    setup: impl FnMut(&View) -> R + 'static,
    draw: impl FnMut(&View, &mut R, &mut GpuFrame<'_>) + 'static,
) -> Option<Pixels> {
    picture_of(view(setup, draw))
}

/// What a view draws in such a window.
pub fn picture_of(view: GpuView) -> Option<Pixels> {
    let status = view.handle().status();
    let mut window = Window::with_gpu(view, intui::light(), (SIDE, SIDE))?;
    let pixels = window.pixels();
    let status = status.get();
    assert!(
        matches!(status, teksilo_gpu::GpuStatus::Ready),
        "{status:?}"
    );
    Some(pixels)
}

/// On black, with style 0 blue and 10 points wide.
pub fn on_black(state: PaintState) -> Palette {
    Palette::of(&intui::light(), state)
        .background(Color::BLACK)
        .style(Style(0), Look::new(BLUE).width(10.0))
}

/// From above, a unit of the model a pixel, the origin of the world in the
/// middle and `up` to the top. Nearer is higher, up to 100.
pub struct Plan {
    pub at: [f64; 3],
    pub zoom: f64,
}

pub const PLAN: Plan = Plan {
    at: [0.0; 3],
    zoom: 1.0,
};

impl Camera for Plan {
    fn sight(&self, size: Size) -> Sight {
        let (x, y) = (
            2.0 * self.zoom / f64::from(size.width),
            2.0 * self.zoom / f64::from(size.height),
        );
        let clip = [
            [x, 0.0, 0.0, 0.0],
            [0.0, y, 0.0, 0.0],
            [0.0, 0.0, 0.005, 0.0],
            [0.0, 0.0, 0.5, 1.0],
        ];
        Sight::new(clip, self.at)
    }
}

/// The pixels of a picture whose color passes, as a box (left, top, right,
/// bottom) and how many there are.
pub fn found(pixels: &Pixels, color: impl Fn([u8; 3]) -> bool) -> (Option<[u32; 4]>, u32) {
    let (mut bounds, mut count) = (None, 0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            if color(pixels.at(x, y)) {
                let [left, top, right, bottom] = bounds.unwrap_or([x, y, x, y]);
                bounds = Some([left.min(x), top.min(y), right.max(x), bottom.max(y)]);
                count += 1;
            }
        }
    }
    (bounds, count)
}

pub fn is_blue([r, g, b]: [u8; 3]) -> bool {
    b > 200 && r < 50 && g < 50
}
