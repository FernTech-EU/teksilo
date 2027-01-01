// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The two axes of the view: time, in samples, zooms and scrolls; the tracks
//! only scroll. And what the graduations of time are.

use teksilo::gpu::kit::Axis;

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

/// Across, then down.
pub type Axes = [Axis; 2];

/// The beginning of the hour, with a part of it in a view of an ordinary width,
/// and tracks of `lane` points.
pub fn start(lane: f64) -> Axes {
    [
        Axis::new(0.0..=LENGTH as f64, 180.0 * RATE / 900.0).closest(CLOSEST),
        Axis::new(0.0..=TRACKS.len() as f64, 1.0 / lane),
    ]
}

/// Samples between two graduations. The keyboard moves clips by a fifth of it,
/// which is also what they stick to.
pub fn graduation(time: &Axis) -> i64 {
    STEPS
        .into_iter()
        .find(|&step| step as f64 / time.per_point >= STEP_ROOM)
        .unwrap_or(STEPS[STEPS.len() - 1])
}

pub fn grid(time: &Axis) -> i64 {
    graduation(time) / 5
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
