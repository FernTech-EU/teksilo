// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::time::{Duration, Instant};

use teksilo::gpu::Next;

/// How long the camera has to be still before the full picture.
const STILL: Duration = Duration::from_millis(150);

/// Kept by the renderer, which asks it at each picture.
#[derive(Default)]
pub struct Motion {
    camera: Option<f32>,
    moved: Option<Instant>,
}

impl Motion {
    /// Whether to draw a lighter picture of `camera`, and what `render` returns
    /// then.
    pub fn of(&mut self, camera: f32) -> (bool, Next) {
        if self
            .camera
            .replace(camera)
            .is_some_and(|last| last != camera)
        {
            self.moved = Some(Instant::now());
        }
        match self.moved {
            Some(at) if at.elapsed() < STILL => (true, Next::At(at + STILL)),
            _ => (false, Next::Idle),
        }
    }
}
