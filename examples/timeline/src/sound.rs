// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The sounds, computed, and their peaks at several levels.
//!
//! Each level holds the lowest and the highest sample of every block of 1, 4,
//! 16... samples. At any zoom, one of them has between one and four blocks
//! under a pixel, so a pixel costs the same whether it shows a sample or a
//! minute.

use std::f64::consts::TAU;
use std::sync::{Arc, OnceLock};

use crate::model::RATE;

pub const SOUNDS: usize = 12;
/// Samples in one sound: eleven seconds, twice a power of four.
pub const SAMPLES: usize = 1 << 19;
pub const LEVELS: u32 = 10;

/// The levels of one sound, one after the other. A block is two `i16` in one
/// `u32`, the low half the lowest.
pub type Peaks = Vec<u32>;

/// Where `level` starts in [`Peaks`].
pub fn start_of(level: u32) -> usize {
    (0..level).map(|k| SAMPLES >> (2 * k)).sum()
}

fn pack(low: i16, high: i16) -> u32 {
    u32::from(low as u16) | u32::from(high as u16) << 16
}

fn unpack(block: u32) -> (i16, i16) {
    (block as u16 as i16, (block >> 16) as u16 as i16)
}

/// Notes with an attack and a decay, lower or higher with `sound`.
fn sample(sound: usize, n: usize) -> i16 {
    let t = n as f64 / RATE;
    let beat = 0.25 * (1 + sound % 4) as f64;
    let (note, since) = ((t / beat).floor(), t % beat);
    let pitch = 55.0 * (1.0 + sound as f64 / 3.0) * 2_f64.powf((note * 7.0 % 12.0) / 12.0);
    let loud = (since * 200.0).min(1.0) * (-since * (2.0 + sound as f64)).exp();
    let wave = (TAU * pitch * t).sin() + 0.4 * (TAU * pitch * 2.01 * t).sin();
    let accent = 0.55 + 0.45 * (note * 2.4).sin().abs();
    (wave / 1.4 * loud * accent * f64::from(i16::MAX)) as i16
}

pub fn peaks(sound: usize) -> Peaks {
    let mut peaks = Vec::with_capacity(start_of(LEVELS));
    peaks.extend((0..SAMPLES).map(|n| {
        let v = sample(sound, n);
        pack(v, v)
    }));
    for level in 1..LEVELS {
        for at in (start_of(level - 1)..start_of(level)).step_by(4) {
            let (low, high) = peaks[at..at + 4]
                .iter()
                .map(|&b| unpack(b))
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
                .expect("four blocks");
            peaks.push(pack(low, high));
        }
    }
    peaks
}

/// The peaks of every sound, each there once its thread has computed it.
pub type Sounds = Arc<[OnceLock<Peaks>; SOUNDS]>;

pub fn silence() -> Sounds {
    Arc::new([const { OnceLock::new() }; SOUNDS])
}

/// Compute the sounds, a thread for each, and call `done` after each one.
pub fn compute(sounds: &Sounds, done: impl Fn() + Clone + Send + 'static) {
    for sound in 0..SOUNDS {
        let (sounds, done) = (sounds.clone(), done.clone());
        std::thread::spawn(move || {
            let _ = sounds[sound].set(peaks(sound));
            done();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_of_any_level_holds_the_extremes_of_its_samples() {
        let peaks = peaks(5);
        assert_eq!(peaks.len(), start_of(LEVELS));
        for level in [1, 4, LEVELS - 1] {
            let size = 1 << (2 * level);
            for block in [0, 1, SAMPLES / size - 1] {
                let samples = || (block * size..(block + 1) * size).map(|n| sample(5, n));
                let expected = (samples().min().unwrap(), samples().max().unwrap());
                assert_eq!(unpack(peaks[start_of(level) + block]), expected);
            }
        }
    }
}
