// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::ops::RangeInclusive;

use teksilo_canvas::{Point, Rect, Size, Vec2};

use crate::math::{
    M4, V3, add, cross, dot, length, lerp, looking, mul, normalize, perspective, scale, sub,
    transform,
};
use crate::pick::Ray;
use crate::view::{Camera, Sight};

/// From the top of the picture to its bottom, in radians.
const FOV: f64 = 0.6;

/// A camera that turns around a point, in the units of the model, z up.
///
/// It is a plain value: keep it in a [`Signal`](teksilo_core::Signal), and let
/// the picture, the picking and what stands on the picture all go through it,
/// which is what keeps them agreeing. Sizes and points are the view's, in
/// logical points.
///
/// ```
/// use teksilo_canvas::{Point, Size};
/// use teksilo_gpu_kit::Orbit;
///
/// let camera = Orbit::new([0.0, 0.0, 10.0], 500.0);
/// let size = Size::new(900.0, 600.0);
/// let at = camera.project(camera.target, size).unwrap();
/// assert!((at.x - 450.0).abs() < 0.01 && (at.y - 300.0).abs() < 0.01);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    /// What it turns around, in the middle of the picture.
    pub target: [f64; 3],
    /// Around z, from the x axis, in radians.
    pub yaw: f64,
    /// Above the horizon, in radians.
    pub pitch: f64,
    /// From the target to the eye, above 0.
    pub distance: f64,
    nearest: f64,
    farthest: f64,
}

impl Orbit {
    /// The isometric view of `target`, which a zoom brings a hundred times
    /// nearer or farther at most. Without a distance above 0, as of an empty
    /// model, it is 1.
    pub fn new(target: impl Into<[f64; 3]>, distance: f64) -> Self {
        let some = distance.is_finite() && distance > 0.0;
        let distance = if some { distance } else { 1.0 };
        Self {
            target: target.into(),
            yaw: -0.9,
            pitch: 0.6,
            distance,
            nearest: distance * 0.01,
            farthest: distance * 100.0,
        }
    }

    /// How near, above 0, and how far the eye goes. Nothing nearer to it than a fortieth
    /// of the nearest is drawn.
    pub fn range(self, distances: RangeInclusive<f64>) -> Self {
        let (nearest, farthest) = distances.into_inner();
        Self {
            distance: self.distance.clamp(nearest, farthest),
            nearest,
            farthest,
            ..self
        }
    }

    /// Where it looks from.
    pub fn eye(&self) -> [f64; 3] {
        add(self.target, scale(self.back(), self.distance))
    }

    fn near(&self) -> f64 {
        self.nearest / 40.0
    }

    /// From the target to the eye.
    fn back(&self) -> V3 {
        let ((sy, cy), (sp, cp)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        [cp * cy, cp * sy, sp]
    }

    /// Never parallel to the view, straight down included.
    fn up(&self) -> V3 {
        let ((sy, cy), (sp, cp)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        [-sp * cy, -sp * sy, cp]
    }

    fn right(&self) -> V3 {
        cross(self.up(), self.back())
    }

    /// From a position less the eye's.
    fn clip_from_eye(&self, size: Size) -> M4 {
        let axes = looking(self.right(), self.up(), self.back(), [0.0; 3]);
        mul(&perspective(FOV, aspect(size), self.near()), &axes)
    }

    /// Where `point` is in the view, `None` behind the camera.
    pub fn project(&self, point: impl Into<[f64; 3]>, size: Size) -> Option<Point> {
        let clip = self.clip_from_eye(size);
        self.project_with(&clip, self.eye(), point.into(), size)
    }

    fn project_with(&self, clip: &M4, eye: V3, point: V3, size: Size) -> Option<Point> {
        let [x, y, _, w] = transform(clip, sub(point, eye));
        (w > self.near()).then(|| {
            Point::new(
                ((x / w + 1.0) * 0.5) as f32 * size.width,
                ((1.0 - y / w) * 0.5) as f32 * size.height,
            )
        })
    }

    /// The box around what shows of these points, `None` of nothing: the bounds
    /// of an [`AccessObject`](teksilo_core::AccessObject).
    pub fn on_screen<P: Into<[f64; 3]>>(
        &self,
        points: impl IntoIterator<Item = P>,
        size: Size,
    ) -> Option<Rect> {
        let (clip, eye) = (self.clip_from_eye(size), self.eye());
        let (mut min, mut max) = (Point::new(size.width, size.height), Point::new(0.0, 0.0));
        for point in points {
            if let Some(at) = self.project_with(&clip, eye, point.into(), size) {
                let (x, y) = (at.x.clamp(0.0, size.width), at.y.clamp(0.0, size.height));
                (min.x, min.y) = (min.x.min(x), min.y.min(y));
                (max.x, max.y) = (max.x.max(x), max.y.max(y));
            }
        }
        let (width, height) = (max.x - min.x, max.y - min.y);
        (width > 0.0 && height > 0.0).then(|| Rect::new(min.x, min.y, width, height))
    }

    /// How many logical points a unit of the model takes at `point`. `None`
    /// behind the camera.
    pub fn points_per_unit(&self, point: impl Into<[f64; 3]>, size: Size) -> Option<f64> {
        let depth = -dot(sub(point.into(), self.eye()), self.back());
        (depth > self.near()).then(|| f64::from(size.height) / (2.0 * depth * (FOV * 0.5).tan()))
    }

    /// The ray from the eye through a point of the view.
    pub fn ray(&self, at: Point, size: Size) -> Ray {
        let half = (FOV * 0.5).tan();
        let x = (f64::from(at.x / size.width.max(1.0)) * 2.0 - 1.0) * half * aspect(size);
        let y = (1.0 - f64::from(at.y / size.height.max(1.0)) * 2.0) * half;
        let across = add(scale(self.right(), x), scale(self.up(), y));
        Ray {
            from: self.eye(),
            direction: normalize(sub(across, self.back())),
        }
    }

    /// Turn under a pointer that moved by `delta`.
    pub fn orbit(&mut self, delta: Vec2) {
        self.yaw = (self.yaw - f64::from(delta.x) * 0.01) % TAU;
        self.pitch = (self.pitch + f64::from(delta.y) * 0.01).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    /// Move with the picture under a pointer that moved by `delta`.
    pub fn pan(&mut self, delta: Vec2, size: Size) {
        // The target is always ahead.
        let per_unit = self.points_per_unit(self.target, size).unwrap_or(1.0);
        let (x, y) = (f64::from(delta.x), f64::from(delta.y));
        let by = sub(scale(self.up(), y), scale(self.right(), x));
        self.target = add(self.target, scale(by, 1.0 / per_unit));
    }

    /// Come `factor` times nearer to `point`, which stays where it is in the
    /// picture. The eye goes straight at it and never past it.
    pub fn zoom(&mut self, factor: f64, point: impl Into<[f64; 3]>) {
        let point = point.into();
        let closest = self.nearest * 0.25;
        let most = (length(sub(point, self.eye())) / closest).max(1.0);
        let distance = (self.distance / factor.min(most)).clamp(self.nearest, self.farthest);
        self.target = lerp(point, self.target, distance / self.distance);
        self.distance = distance;
    }

    /// The point of the view `at`, as far as the target is: what to
    /// [zoom](Self::zoom) at where there is nothing.
    pub fn facing_target(&self, at: Point, size: Size) -> [f64; 3] {
        let ray = self.ray(at, size);
        let ahead = -dot(ray.direction, self.back());
        ray.at(self.distance / ahead)
    }

    /// The same view of a sphere, filling a view of `size` as far as the
    /// [`range`](Self::range) lets it: for a model of quite another size, start
    /// from a [`new`](Self::new) camera.
    pub fn fit(self, center: impl Into<[f64; 3]>, radius: f64, size: Size) -> Self {
        let narrow = aspect(size).min(1.0);
        let distance = radius / (FOV * 0.5 * narrow).sin();
        Self {
            target: center.into(),
            distance: distance.clamp(self.nearest, self.farthest),
            ..self
        }
    }

    /// Between `self` and `to`, turning the short way round.
    pub fn lerp(&self, to: &Self, t: f64) -> Self {
        let turn = (to.yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        let mix = |from: f64, to: f64| from + (to - from) * t;
        Self {
            target: lerp(self.target, to.target, t),
            yaw: self.yaw + turn * t,
            pitch: mix(self.pitch, to.pitch),
            distance: mix(self.distance, to.distance),
            ..*to
        }
    }
}

impl Camera for Orbit {
    fn sight(&self, size: Size) -> Sight {
        // A light above, and one on the camera: no face that is seen is dark.
        let above = normalize([0.3, -0.5, 1.0]);
        Sight::new(self.clip_from_eye(size), self.eye())
            .light(normalize(add(self.back(), above)))
            .near(self.near())
    }
}

/// Width over height, of a view that may not have been laid out yet.
fn aspect(size: Size) -> f64 {
    f64::from(size.width.max(1.0)) / f64::from(size.height.max(1.0))
}
