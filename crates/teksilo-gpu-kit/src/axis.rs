// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::ops::RangeInclusive;

use teksilo_canvas::{Point, Size};

use crate::view::{Camera, Sight};

/// One direction of a picture, from the left or from the top, in a unit of its
/// own: samples, dates, tracks.
///
/// It is a plain value, in `f64`: an hour of samples is ten times what an `f32`
/// counts exactly. Two of them, across then down, are a [`Camera`] and a
/// [`Plane`](crate::Plane):
///
/// ```
/// use teksilo_canvas::{Point, Size};
/// use teksilo_gpu_kit::{Axis, Plane};
///
/// // A day of minutes that zooms, and 50 rows of 20 points that only scroll.
/// let time = Axis::new(0.0..=1440.0, 2.0).closest(0.01);
/// let rows = Axis::new(0.0..=50.0, 1.0 / 20.0);
/// let mut camera = [time, rows];
/// camera.zoom(4.0, Point::new(300.0, 0.0), Size::new(600.0, 400.0));
/// let [time, rows] = camera;
/// assert_eq!((time.per_point, time.value(300.0)), (0.5, 600.0));
/// assert_eq!(rows.at(3.0), 60.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    /// The value at the left or top edge of the view.
    pub start: f64,
    /// How much of its unit a logical point is, above 0.
    pub per_point: f64,
    from: f64,
    to: f64,
    closest: Option<f64>,
}

impl Axis {
    /// From the beginning of `limits`, which it does not leave, with
    /// `per_point` of its unit in a logical point. It scrolls and does not zoom.
    pub fn new(limits: RangeInclusive<f64>, per_point: f64) -> Self {
        let (from, to) = limits.into_inner();
        Self {
            start: from,
            per_point,
            from,
            to,
            closest: None,
        }
    }

    /// Let it zoom, from all that is within its limits down to this much of its
    /// unit in a logical point.
    pub fn closest(self, per_point: f64) -> Self {
        Self {
            closest: Some(per_point),
            ..self
        }
    }

    /// Where `value` is, in logical points from the edge of the view.
    pub fn at(&self, value: f64) -> f32 {
        ((value - self.start) / self.per_point) as f32
    }

    /// The value at `at`, in logical points from the edge of the view.
    pub fn value(&self, at: f32) -> f64 {
        self.start + f64::from(at) * self.per_point
    }

    /// How much of its unit a view of `length` logical points shows.
    pub fn span(&self, length: f32) -> f64 {
        f64::from(length) * self.per_point
    }

    /// The same, kept within its limits in a view of `length` logical points:
    /// for what wrote its fields, and for a view whose size changed.
    pub fn within(self, length: f32) -> Self {
        let last = (self.to - self.span(length)).max(self.from);
        Self {
            start: self.start.clamp(self.from, last),
            ..self
        }
    }

    /// All that is within its limits, or the beginning of it where it does not
    /// zoom.
    pub fn whole(self, length: f32) -> Self {
        Self {
            start: self.from,
            per_point: match self.closest {
                Some(_) => self.farthest(length),
                None => self.per_point,
            },
            ..self
        }
    }

    fn farthest(&self, length: f32) -> f64 {
        let all = self.to - self.from;
        // An empty document has no scale of its own.
        if all > 0.0 {
            all / f64::from(length.max(1.0))
        } else {
            self.per_point
        }
    }

    /// Scroll until `value` is at `at`, or as near as its limits let it.
    pub fn bring(&mut self, value: f64, at: f32, length: f32) {
        self.start = value - f64::from(at) * self.per_point;
        *self = self.within(length);
    }

    /// Come `factor` times nearer to what is at `at`, which stays there. Nothing
    /// without [`closest`](Self::closest).
    pub fn zoom(&mut self, factor: f64, at: f32, length: f32) {
        let Some(closest) = self.closest else { return };
        let (value, farthest) = (self.value(at), self.farthest(length));
        self.per_point = (self.per_point / factor).clamp(closest.min(farthest), farthest);
        self.bring(value, at, length);
    }

    /// Scroll as little as it takes to show what goes from `from` to `to`, with
    /// `room` logical points on each side. Of what is longer than the view, show
    /// the beginning, unless it fills the view already.
    pub fn reveal(&mut self, from: f64, to: f64, room: f32, length: f32) {
        let (room, shown) = (self.span(room), self.span(length));
        let (from, to) = (from - room, to + room);
        if from < self.start && to > self.start + shown {
            return;
        }
        self.start = self.start.max(to - shown).min(from);
        *self = self.within(length);
    }
}

/// Across, then down.
impl Camera for [Axis; 2] {
    fn sight(&self, size: Size) -> Sight {
        let [across, down] = self;
        let x = 2.0 / across.span(size.width);
        let y = -2.0 / down.span(size.height);
        let clip = [
            [x, 0.0, 0.0, 0.0],
            [0.0, y, 0.0, 0.0],
            [0.0; 4],
            [-1.0, 1.0, 0.5, 1.0],
        ];
        // The eye is on the side the z axis comes from.
        Sight::new(clip, [across.start, down.start, 0.0]).light([0.0, 0.0, -1.0])
    }
}

impl crate::Plane for [Axis; 2] {
    fn point(&self, at: Point) -> [f64; 2] {
        [self[0].value(at.x), self[1].value(at.y)]
    }

    fn bring(&mut self, [x, y]: [f64; 2], at: Point, size: Size) {
        self[0].bring(x, at.x, size.width);
        self[1].bring(y, at.y, size.height);
    }

    fn zoom(&mut self, factor: f64, at: Point, size: Size) {
        self[0].zoom(factor, at.x, size.width);
        self[1].zoom(factor, at.y, size.height);
    }
}
