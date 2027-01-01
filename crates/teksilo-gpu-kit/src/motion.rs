// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::time::{Duration, Instant};

use teksilo_gpu::Next;

/// How long the camera has to be still before the full picture.
const STILL: Duration = Duration::from_millis(150);

/// Tells a renderer whether its camera moves, for a lighter picture meanwhile:
/// keep one in the renderer and ask it in
/// [`render`](teksilo_gpu::GpuRenderer::render).
///
/// ```
/// use teksilo_gpu::Next;
/// use teksilo_gpu_kit::{Motion, Orbit};
///
/// let mut motion = Motion::default();
/// let mut camera = Orbit::new([0.0, 0.0, 0.0], 500.0);
/// assert!(matches!(motion.moving(camera), (false, Next::Idle)));
/// camera.yaw += 0.1;
/// assert!(matches!(motion.moving(camera), (true, Next::At(_))));
/// ```
#[derive(Debug, Clone)]
pub struct Motion<C> {
    camera: Option<C>,
    moved: Option<Instant>,
}

impl<C> Default for Motion<C> {
    fn default() -> Self {
        Self {
            camera: None,
            moved: None,
        }
    }
}

impl<C: PartialEq> Motion<C> {
    /// Whether the picture of `camera` is one of a move, and what `render`
    /// returns for the full one to come 150 ms after the last of them.
    pub fn moving(&mut self, camera: C) -> (bool, Next) {
        if self.camera.as_ref().is_some_and(|last| *last != camera) {
            self.moved = Some(Instant::now());
        }
        self.camera = Some(camera);
        match self.moved {
            Some(at) if at.elapsed() < STILL => (true, Next::At(at + STILL)),
            _ => (false, Next::Idle),
        }
    }
}
