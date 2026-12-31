// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Textures a picture needs only while it is drawn: its depth, and its samples
//! before they are resolved. Cleared when its pass begins and discarded when it
//! ends, they are several times larger than the picture itself.
//!
//! So a picture takes them for the time of its drawing and gives them back:
//! the next one of the same size draws in the same textures, in whichever
//! window it is, and [`gpu_turn`](crate::gpu_reclaim::gpu_turn) drops those
//! that nothing has drawn in for [`KEPT_FOR`].

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::device_health::DeviceHealth;
use crate::gpu_reclaim::flag_device;

/// How long a texture waits for another picture.
#[doc(hidden)]
pub const KEPT_FOR: Duration = Duration::from_secs(2);

/// What two pictures need alike to draw in one texture.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScratchKey {
    pub size: (u32, u32),
    pub format: wgpu::TextureFormat,
    pub samples: u32,
}

/// A texture taken for one picture. Dropped rather than [kept](Self::keep), it
/// serves no other: what a picture that failed should do with it.
// Used by teksilo-gpu (the depth and the samples of a GpuView).
#[doc(hidden)]
#[derive(Debug)]
pub struct Scratch {
    key: ScratchKey,
    health: DeviceHealth,
    device: wgpu::Device,
    view: wgpu::TextureView,
}

struct Kept {
    scratch: Scratch,
    since: Instant,
    /// The last work that uses it, `None` when its device took none.
    submission: Option<wgpu::SubmissionIndex>,
}

/// Never held while a texture is dropped or a device is polled.
static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

fn kept() -> MutexGuard<'static, Vec<Kept>> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner())
}

impl Scratch {
    /// A texture nothing draws in now, on the device of `health`: one that was
    /// kept, or a new one.
    pub fn take(health: &DeviceHealth, device: &wgpu::Device, key: ScratchKey) -> Self {
        {
            let mut kept = kept();
            if let Some(i) = position(&kept, health, key) {
                return kept.swap_remove(i).scratch;
            }
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gpu_scratch"),
            size: wgpu::Extent3d {
                width: key.size.0,
                height: key.size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: key.samples,
            dimension: wgpu::TextureDimension::D2,
            format: key.format,
            // Never stored: a tiling GPU needs no memory for it.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TRANSIENT_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Self {
            key,
            health: health.clone(),
            device: device.clone(),
            view: texture.create_view(&Default::default()),
        }
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Give it back, for the next picture. `submission` is the last work that
    /// uses it.
    pub fn keep(self, submission: Option<wgpu::SubmissionIndex>) {
        // Kept here, it would keep a dead device alive.
        if self.health.is_lost() {
            return;
        }
        kept().push(Kept {
            scratch: self,
            since: Instant::now(),
            submission,
        });
    }

    /// Drop the kept texture a picture no longer needs, because its size
    /// changed: a window resized by hand would keep one per step for two
    /// seconds. A picture that still needs it makes another.
    pub fn forget(health: &DeviceHealth, key: ScratchKey) {
        let forgotten = {
            let mut kept = kept();
            position(&kept, health, key).map(|i| kept.swap_remove(i))
        };
        if let Some(forgotten) = forgotten {
            free(forgotten);
        }
    }
}

fn position(kept: &[Kept], health: &DeviceHealth, key: ScratchKey) -> Option<usize> {
    kept.iter()
        .position(|k| k.scratch.key == key && k.scratch.health.same_device(health))
}

/// Drop a texture, and have its device polled until the GPU is done with it:
/// with nothing more to draw, nothing else would free it.
fn free(kept: Kept) {
    let Scratch {
        health,
        device,
        view,
        ..
    } = kept.scratch;
    drop(view);
    if let Some(submission) = kept.submission {
        flag_device(&health, &device, submission);
    }
}

/// Drop what nothing has drawn in for [`KEPT_FOR`] at `now`, and all that is
/// on a lost device.
pub(crate) fn drop_unused(now: Instant) {
    let unused = kept()
        .extract_if(.., |k| {
            k.scratch.health.is_lost() || now.saturating_duration_since(k.since) >= KEPT_FOR
        })
        .collect::<Vec<_>>();
    unused.into_iter().for_each(free);
}

/// When [`drop_unused`] has something to drop next.
pub(crate) fn next_drop() -> Option<Instant> {
    kept().iter().map(|k| k.since + KEPT_FOR).min()
}

/// How many textures are kept.
#[doc(hidden)]
pub fn kept_scratches() -> usize {
    kept().len()
}
