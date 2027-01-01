// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A widget an application draws with wgpu.
//!
//! [`GpuView`] gives a [`GpuRenderer`] the window's device and a target sized
//! to the widget, and draws the result in the window's own pass: other
//! widgets go over it, under it and into the same clips, opacities and
//! transforms as over any widget.
//!
//! It is idle until asked. The renderer runs when the picture is first shown,
//! when its size or scale changes, and when something asks for a redraw: a
//! signal named with [`GpuView::redraw_on`], a [`GpuRedraw`] from any thread,
//! or the renderer itself through the [`Next`] it returns. A caret blinking
//! in a panel over the view redraws the window with the picture it already
//! has. A view whose renderer refused the GPU waits for a request.
//!
//! Widgets that belong to the view (a floating panel, a label that follows a
//! point of the model) are its siblings in a `ZStack`, not its children.
//!
//! ```no_run
//! use teksilo_core::Signal;
//! use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
//!
//! struct Backdrop {
//!     level: Signal<f64>,
//! }
//!
//! impl GpuRenderer for Backdrop {
//!     type Resources = ();
//!
//!     fn setup(&mut self, _gpu: &GpuSetup<'_>) -> Result<(), Box<dyn std::error::Error>> {
//!         Ok(())
//!     }
//!
//!     fn render(&mut self, _: &mut (), frame: &mut GpuFrame<'_>) -> Next {
//!         let blue = self.level.get();
//!         frame.begin(wgpu::Color { r: 0.0, g: 0.1, b: blue, a: 1.0 });
//!         Next::Idle
//!     }
//! }
//!
//! let level = Signal::new(0.4);
//! let view = GpuView::new(Backdrop { level: level.clone() })
//!     .label("Backdrop")
//!     .redraw_on(&level);
//! # let _ = view;
//! ```

mod canvas;
mod export;
mod frame;
mod host;
mod redraw;
mod view;

pub use canvas::GpuCanvas;
pub use export::{GpuExport, GpuImage};
pub use frame::{GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuTarget, Next};
pub use redraw::GpuRedraw;
pub use teksilo_render::GpuRequest;
pub use view::{GpuStatus, GpuView, GpuViewHandle};
/// The wgpu Teksilo renders with, the one a [`GpuRenderer`] must use.
pub use wgpu;

/// What an application may not count on, so that a variant or a field can be
/// added. The first program shows what it may: only the last lines differ.
///
/// ```
/// use teksilo_gpu::{GpuStatus, Next};
/// fn status(s: GpuStatus) { match s { GpuStatus::Preparing | GpuStatus::Ready | GpuStatus::Failed(_) => {} _ => {} } }
/// fn next(n: Next) { match n { Next::Idle | Next::NextFrame | Next::At(_) => {} _ => {} } }
/// ```
/// ```compile_fail,E0004
/// use teksilo_gpu::GpuStatus;
/// fn status(s: GpuStatus) { match s { GpuStatus::Preparing | GpuStatus::Ready | GpuStatus::Failed(_) => {} } }
/// ```
/// ```compile_fail,E0004
/// use teksilo_gpu::Next;
/// fn next(n: Next) { match n { Next::Idle | Next::NextFrame | Next::At(_) => {} } }
/// ```
/// ```compile_fail,E0639
/// use teksilo_gpu::{GpuTarget, wgpu};
/// let _ = GpuTarget { color: wgpu::TextureFormat::Rgba8UnormSrgb, depth: None, samples: 1 };
/// ```
#[cfg(doctest)]
struct OpenTypes;
