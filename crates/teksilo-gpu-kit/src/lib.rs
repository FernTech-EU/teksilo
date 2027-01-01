// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What most applications that draw in a [`GpuView`](teksilo_gpu::GpuView) need
//! and would otherwise write again: a camera and the input that moves it, lines
//! of any width, lit meshes, points, text, rectangles, a grid, the theme's
//! colors, and the picking. [`Orbit`] turns around a model; [`PanZoom`] and two
//! [`Axis`] look straight at a plane, in a [`View::flat`].
//!
//! It is not an engine. There is no scene, no object and no renderer here: the
//! application still has its own [`GpuRenderer`](teksilo_gpu::GpuRenderer),
//! keeps the units it uses in its `Resources`, and draws them in its own pass,
//! between draws of its own if it has any. Each unit works without the others.
//! None asks for a picture: what is drawn again and when stays the
//! application's list of `redraw_on`.
//!
//! ```
//! use teksilo_core::signal::Signal;
//! use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, Next};
//! use teksilo_gpu_kit::{LineList, Lines, Orbit, Palette, Style, View};
//!
//! struct Triangle {
//!     camera: Signal<Orbit>,
//!     palette: Signal<Palette>,
//! }
//!
//! struct Resources {
//!     view: View,
//!     lines: Lines,
//! }
//!
//! impl GpuRenderer for Triangle {
//!     type Resources = Resources;
//!
//!     fn setup(
//!         &mut self,
//!         gpu: &GpuSetup<'_>,
//!     ) -> Result<Resources, Box<dyn std::error::Error>> {
//!         let view = View::new(gpu.device, gpu.target);
//!         Ok(Resources {
//!             lines: Lines::new(&view),
//!             view,
//!         })
//!     }
//!
//!     fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
//!         let Resources { view, lines } = resources;
//!         // Listed once: the version never changes.
//!         lines.sync((), |list: &mut LineList| {
//!             let corners = [[0.0, 0.0, 0.0], [90.0, 0.0, 0.0], [0.0, 60.0, 0.0]];
//!             list.polyline(corners.into_iter().cycle().take(4), Style(0));
//!         });
//!         let mut pass = view.begin(frame, &self.camera.get(), &self.palette.get());
//!         lines.draw(&mut pass);
//!         Next::Idle
//!     }
//! }
//! ```
//!
//! # Positions
//!
//! The world and the camera are in `f64`. What goes to the GPU is in `f32`,
//! counted from the origin of its list: give it one near what it holds
//! ([`LineList::origin`]) where positions are large, and nothing trembles at
//! any zoom. No math library is named: an array is taken, and whatever becomes
//! one.

mod axis;
mod batch;
mod flight;
mod grid;
mod id_pick;
mod labels;
mod lines;
mod math;
mod mesh;
mod motion;
mod orbit;
mod orbit_input;
mod palette;
mod pan_zoom;
mod pan_zoom_input;
pub mod pick;
mod points;
mod rects;
#[cfg(feature = "testing")]
pub mod testing;
mod view;

pub use axis::Axis;
pub use batch::{List, Marks, Shared};
pub use flight::Flight;
pub use grid::Grid;
pub use id_pick::IdPick;
pub use labels::{LabelList, LabelSheet, Labels};
pub use lines::{LineBuffer, LineList, Lines};
pub use mesh::{Mesh, MeshBuffer, MeshList};
pub use motion::Motion;
pub use orbit::Orbit;
pub use orbit_input::OrbitInput;
pub use palette::{Look, Paint, Palette, STYLES, Style, linear};
pub use pan_zoom::PanZoom;
pub use pan_zoom_input::{PanZoomInput, Plane};
pub use points::{PointBuffer, PointList, Points};
pub use rects::{RectList, Rects};
pub use view::{Camera, Pass, Shader, Sight, View};
