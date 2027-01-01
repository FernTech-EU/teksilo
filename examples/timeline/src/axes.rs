// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The two axes of the view. Time zooms and scrolls, the tracks only scroll.
//!
//! Time is an `f64`: one hour at 48 kHz is ten times what an `f32` counts
//! exactly. Positions on the screen are small, and are given back as `f32`.

use teksilo::prelude::Size;

use crate::model::{LENGTH, RATE, TRACKS};

const SECOND: i64 = RATE as i64;

/// Samples between two graduations, for each zoom. Each divides by five, for the
/// small ones in between.
const STEPS: [i64; 22] = [
    5,
    10,
    20,
    60,
    120,
    SECOND / 200,
    SECOND / 100,
    SECOND / 50,
    SECOND / 20,
    SECOND / 10,
    SECOND / 5,
    SECOND / 2,
    SECOND,
    2 * SECOND,
    5 * SECOND,
    10 * SECOND,
    15 * SECOND,
    30 * SECOND,
    60 * SECOND,
    120 * SECOND,
    300 * SECOND,
    600 * SECOND,
];

/// Two graduations are at least this far apart, in logical points.
const STEP_ROOM: f64 = 80.0;

/// The closest zoom: forty points for one sample.
const CLOSEST: f64 = 1.0 / 40.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axes {
    /// The sample at the left edge.
    pub start: f64,
    /// Samples in one logical point.
    pub per_point: f64,
    /// How far the tracks are scrolled, in logical points.
    pub top: f64,
    /// The height of one track.
    pub lane: f64,
}

impl Axes {
    pub fn x(&self, sample: f64) -> f32 {
        ((sample - self.start) / self.per_point) as f32
    }

    pub fn sample(&self, x: f32) -> f64 {
        self.start + f64::from(x) * self.per_point
    }

    /// The top of a track.
    pub fn y(&self, track: usize) -> f32 {
        (track as f64 * self.lane - self.top) as f32
    }

    /// The track at `y`, below 0 or past the last one outside of them.
    pub fn track(&self, y: f32) -> i32 {
        ((f64::from(y) + self.top) / self.lane).floor() as i32
    }

    /// The whole hour.
    pub fn whole(&self, size: Size) -> Self {
        Self {
            start: 0.0,
            per_point: LENGTH as f64 / f64::from(size.width.max(1.0)),
            ..*self
        }
    }

    /// Come `factor` times nearer to what is at `x`, which stays there.
    pub fn zoom(&self, factor: f64, x: f32, size: Size) -> Self {
        let farthest = self.whole(size).per_point;
        let per_point = (self.per_point / factor).clamp(CLOSEST, farthest);
        Self {
            start: self.sample(x) - f64::from(x) * per_point,
            per_point,
            ..*self
        }
        .within(size)
    }

    /// Move what is shown by this many logical points.
    pub fn pan(&self, dx: f64, dy: f64, size: Size) -> Self {
        Self {
            start: self.start - dx * self.per_point,
            top: self.top - dy,
            ..*self
        }
        .within(size)
    }

    /// Scroll as little as it takes to show these samples of `track`, with some
    /// room around them.
    pub fn reveal(&self, from: f64, to: f64, track: usize, size: Size) -> Self {
        let room = 24.0 * self.per_point;
        let width = f64::from(size.width) * self.per_point;
        let (from, to) = (from - room, to + room);
        let mut start = self.start.max(to - width).min(from);
        // Longer than the view: its beginning, unless some of it shows already.
        if to - from > width && from < self.start && to > self.start + width {
            start = self.start;
        }
        let y = track as f64 * self.lane;
        let top = self.top.max(y + self.lane - f64::from(size.height)).min(y);
        Self {
            start,
            top,
            ..*self
        }
        .within(size)
    }

    /// The same view, kept on the hour and on the tracks.
    pub fn within(self, size: Size) -> Self {
        let width = f64::from(size.width) * self.per_point;
        Self {
            start: self.start.clamp(0.0, (LENGTH as f64 - width).max(0.0)),
            top: self.top.clamp(0.0, self.farthest_top(size)),
            ..self
        }
    }

    pub fn farthest_top(&self, size: Size) -> f64 {
        (TRACKS.len() as f64 * self.lane - f64::from(size.height)).max(0.0)
    }

    /// Samples between two graduations. The keyboard moves clips by a fifth of
    /// it, which is also what they stick to.
    pub fn graduation(&self) -> i64 {
        STEPS
            .into_iter()
            .find(|&step| step as f64 / self.per_point >= STEP_ROOM)
            .unwrap_or(STEPS[STEPS.len() - 1])
    }

    pub fn grid(&self) -> i64 {
        self.graduation() / 5
    }
}

/// `1:02:03.450`, with as many decimals as `step` samples need.
pub fn clock(sample: f64, step: i64) -> String {
    let decimals = (0..=3)
        .find(|&d| step % (SECOND / 10_i64.pow(d)) == 0)
        .unwrap_or(5);
    let unit = 10_i64.pow(decimals);
    let ticks = (sample / RATE * unit as f64).round() as i64;
    let (seconds, rest) = (ticks / unit, ticks % unit);
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut text = if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    };
    if decimals > 0 {
        text += &format!(".{rest:0width$}", width = decimals as usize);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size {
        width: 1000.0,
        height: 600.0,
    };

    fn axes() -> Axes {
        Axes {
            start: 0.0,
            per_point: 1.0,
            top: 0.0,
            lane: 64.0,
        }
        .whole(SIZE)
    }

    /// In the last second of the hour and down to one sample: what an `f32`
    /// cannot do.
    #[test]
    fn zooming_to_a_sample_keeps_it_under_the_pointer() {
        let mut axes = Axes {
            start: LENGTH as f64 - RATE,
            per_point: RATE / 1000.0,
            ..axes()
        };
        let x = 737.0;
        let sample = axes.sample(x);
        for _ in 0..200 {
            axes = axes.zoom(1.15, x, SIZE);
            assert!((axes.x(sample) - x).abs() < 0.01, "{axes:?}");
        }
        assert_eq!(axes.per_point, CLOSEST);
        let next = axes.x(sample + 1.0) - axes.x(sample);
        assert!((next - 40.0).abs() < 0.01, "one sample is {next} wide");
        for _ in 0..200 {
            axes = axes.zoom(1.0 / 1.15, x, SIZE);
        }
        assert_eq!(axes, self::axes(), "the whole hour, and no further");
    }

    #[test]
    fn it_reveals_with_the_smallest_move() {
        let axes = Axes {
            start: 10_000.0,
            per_point: 10.0,
            ..axes()
        };
        let seen = axes.reveal(12_000.0, 13_000.0, 2, SIZE);
        assert_eq!(seen, axes, "it already shows");
        let right = axes.reveal(30_000.0, 31_000.0, 20, SIZE);
        assert_eq!(right.x(31_000.0), SIZE.width - 24.0);
        assert_eq!(right.y(20) + 64.0, SIZE.height);
        let left = axes.reveal(5_000.0, 6_000.0, 0, SIZE);
        assert_eq!(left.x(5_000.0), 24.0);
    }

    #[test]
    fn a_clock_says_what_its_step_needs() {
        assert_eq!(clock(RATE * 62.5, RATE as i64), "1:03");
        assert_eq!(clock(RATE * 62.5, RATE as i64 / 2), "1:02.5");
        assert_eq!(clock(RATE * 3723.045, 48), "1:02:03.045");
        assert_eq!(clock(RATE * 59.9996, 48), "1:00.000");
        assert_eq!(clock(5.0, 1), "0:00.00010");
        assert!(STEPS.iter().all(|step| step % 5 == 0));
    }
}
