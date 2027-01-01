// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::ops::RangeInclusive;

use teksilo_canvas::{Point, Rect, Size, Vec2};

use crate::view::{Camera, Sight};

/// A camera that looks straight at the plane z = 0, x to the right and y down:
/// a map, a plan, a drawing.
///
/// It is a plain value, in `f64`: keep it in a
/// [`Signal`](teksilo_core::Signal). A position of the plane is turned by
/// `rotation`, multiplied by `zoom`, then moved by `pan`, which is what the four
/// signals of a `teksilo-scene` view say too.
///
/// ```
/// use teksilo_canvas::{Point, Size};
/// use teksilo_gpu_kit::PanZoom;
///
/// let size = Size::new(800.0, 600.0);
/// let camera = PanZoom::default().fit([0.0, 0.0], [1000.0, 300.0], size);
/// assert_eq!(camera.zoom, 0.8);
/// assert_eq!(camera.project([500.0, 150.0]), Point::new(400.0, 300.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanZoom {
    /// Where the origin of the plane is, in logical points from the top left
    /// corner of the view.
    pub pan: [f64; 2],
    /// How many logical points a unit of the plane takes, above 0.
    pub zoom: f64,
    /// Clockwise, in radians.
    pub rotation: f64,
    closest: f64,
    farthest: f64,
}

/// One unit a logical point, from the origin, without limits.
impl Default for PanZoom {
    fn default() -> Self {
        Self {
            pan: [0.0; 2],
            zoom: 1.0,
            rotation: 0.0,
            closest: f64::INFINITY,
            farthest: 0.0,
        }
    }
}

impl PanZoom {
    /// How small, above 0, and how large the plane is shown.
    pub fn range(self, zooms: RangeInclusive<f64>) -> Self {
        let (farthest, closest) = zooms.into_inner();
        Self {
            zoom: self.zoom.clamp(farthest, closest),
            closest,
            farthest,
            ..self
        }
    }

    /// Where a position of the plane is in the view.
    pub fn project(&self, point: impl Into<[f64; 2]>) -> Point {
        let [x, y] = self.turned(point.into());
        Point::new(
            (x * self.zoom + self.pan[0]) as f32,
            (y * self.zoom + self.pan[1]) as f32,
        )
    }

    fn turned(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (sin, cos) = self.rotation.sin_cos();
        [x * cos - y * sin, x * sin + y * cos]
    }

    /// The position of the plane at a point of the view.
    pub fn point(&self, at: Point) -> [f64; 2] {
        let x = (f64::from(at.x) - self.pan[0]) / self.zoom;
        let y = (f64::from(at.y) - self.pan[1]) / self.zoom;
        let (sin, cos) = self.rotation.sin_cos();
        [x * cos + y * sin, y * cos - x * sin]
    }

    /// The box around a rectangle of the plane, given by two opposite corners,
    /// in the view and out of it.
    pub fn on_screen(&self, from: impl Into<[f64; 2]>, to: impl Into<[f64; 2]>) -> Rect {
        let corners = corners(from.into(), to.into());
        let [min, max] = bounds(corners.map(|corner| {
            let at = self.project(corner);
            [f64::from(at.x), f64::from(at.y)]
        }));
        Rect::new(
            min[0] as f32,
            min[1] as f32,
            (max[0] - min[0]) as f32,
            (max[1] - min[1]) as f32,
        )
    }

    /// The smallest rectangle of the plane that has all that a view of `size`
    /// shows: its least corner, then its greatest.
    pub fn shown(&self, size: Size) -> [[f64; 2]; 2] {
        let far = [f64::from(size.width), f64::from(size.height)];
        bounds(corners([0.0; 2], far).map(|[x, y]| self.point(Point::new(x as f32, y as f32))))
    }

    /// Move with the picture under a pointer that moved by `delta`.
    pub fn pan(&mut self, delta: Vec2) {
        self.pan[0] += f64::from(delta.x);
        self.pan[1] += f64::from(delta.y);
    }

    /// Scroll until `point` is at `at`.
    pub fn bring(&mut self, point: impl Into<[f64; 2]>, at: Point) {
        let [x, y] = self.turned(point.into());
        self.pan = [
            f64::from(at.x) - x * self.zoom,
            f64::from(at.y) - y * self.zoom,
        ];
    }

    /// Come `factor` times nearer to what is at `at`, which stays there.
    pub fn zoom(&mut self, factor: f64, at: Point) {
        let zoom = (self.zoom * factor).clamp(self.farthest, self.closest);
        // At its limit it stays as it is, to the last bit.
        if zoom == self.zoom || zoom <= 0.0 {
            return;
        }
        let point = self.point(at);
        self.zoom = zoom;
        self.bring(point, at);
    }

    /// The same view of the rectangle between two opposite corners, in the
    /// middle of a view of `size` and as large as it lets it. A single point is
    /// shown at the zoom there is.
    pub fn fit(self, from: impl Into<[f64; 2]>, to: impl Into<[f64; 2]>, size: Size) -> Self {
        let (from, to) = (from.into(), to.into());
        let [min, max] = bounds(corners(from, to).map(|corner| self.turned(corner)));
        let (width, height) = (f64::from(size.width), f64::from(size.height));
        let zoom = (width / (max[0] - min[0])).min(height / (max[1] - min[1]));
        let mut camera = self;
        if zoom.is_finite() {
            camera.zoom = zoom.clamp(self.farthest, self.closest);
        }
        let middle = [0, 1].map(|n| (from[n] + to[n]) * 0.5);
        camera.bring(middle, Point::new(size.width * 0.5, size.height * 0.5));
        camera
    }

    /// What a view of `view` shows, in the middle of a picture of `picture` and
    /// as large as it lets it: an [`export`](teksilo_gpu::GpuViewHandle::export)
    /// whose shape is not the view's. Its zoom has the limits of no one.
    pub fn framed(self, view: Size, picture: Size) -> Self {
        let (from, to) = ([view.width, view.height], [picture.width, picture.height]);
        let [x, y] = [0, 1].map(|n| f64::from(to[n]) / f64::from(from[n].max(1.0)));
        let by = x.min(y);
        Self {
            pan: std::array::from_fn(|n| {
                self.pan[n] * by + (f64::from(to[n]) - f64::from(from[n].max(1.0)) * by) * 0.5
            }),
            zoom: self.zoom * by,
            closest: f64::INFINITY,
            farthest: 0.0,
            ..self
        }
    }
}

fn corners([ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> [[f64; 2]; 4] {
    [[ax, ay], [bx, ay], [ax, by], [bx, by]]
}

/// The least and the greatest of each coordinate.
fn bounds(points: [[f64; 2]; 4]) -> [[f64; 2]; 2] {
    let over = |best: fn(f64, f64) -> f64| {
        let pick = |n: usize| points.map(|point| point[n]).into_iter().reduce(best);
        [0, 1].map(|n| pick(n).expect("four of them"))
    };
    [over(f64::min), over(f64::max)]
}

impl Camera for PanZoom {
    fn sight(&self, size: Size) -> Sight {
        let (sin, cos) = self.rotation.sin_cos();
        let x = 2.0 * self.zoom / f64::from(size.width);
        let y = -2.0 * self.zoom / f64::from(size.height);
        let clip = [
            [cos * x, sin * y, 0.0, 0.0],
            [-sin * x, cos * y, 0.0, 0.0],
            [0.0; 4],
            [0.0, 0.0, 0.5, 1.0],
        ];
        let [cx, cy] = self.point(Point::new(size.width * 0.5, size.height * 0.5));
        // The eye is on the side the z axis comes from.
        Sight::new(clip, [cx, cy, 0.0]).light([0.0, 0.0, -1.0])
    }
}

impl crate::Plane for PanZoom {
    fn point(&self, at: Point) -> [f64; 2] {
        self.point(at)
    }

    fn bring(&mut self, point: [f64; 2], at: Point, _: Size) {
        self.bring(point, at);
    }

    fn zoom(&mut self, factor: f64, at: Point, _: Size) {
        self.zoom(factor, at);
    }
}
