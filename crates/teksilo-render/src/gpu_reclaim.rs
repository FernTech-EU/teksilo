// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Getting dropped textures freed while nothing is drawn.
//!
//! Dropping a `wgpu::Texture` only schedules its destruction: wgpu frees it
//! at the first device maintenance after the last submission that used it
//! completes, and a submission runs one. A window that stops drawing (the
//! live image it showed went away, the window closed) submits nothing more,
//! so its freed textures would wait for some other window's frame. A
//! renderer that drops textures records here its device and its last
//! submission; [`poll_gpu_reclaim`] polls each recorded device without
//! blocking until every submission recorded for it is complete.
//!
//! The event loop calls it through [`gpu_turn`], once per turn of its own, and
//! sleeps no longer than [`next_gpu_turn`] says. No frame is drawn for it.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::device_health::DeviceHealth;

/// A device with textures waiting to be freed, and the submissions after
/// which they can be.
struct Pending {
    /// Identifies the device: wgpu's own device comparison can mistake two
    /// instances' devices for one (see [`DeviceHealth`]).
    health: DeviceHealth,
    device: wgpu::Device,
    /// Every flagged submission not yet seen complete. A later flag does not
    /// replace an earlier one: renderers sharing the device flag in the
    /// order they drop textures, not in the order they submitted (a window
    /// that closes flags its last frame, which may be older than another
    /// window's), and wgpu does not let two submissions be compared.
    submissions: Vec<wgpu::SubmissionIndex>,
}

/// Whether `submission` is no longer on the GPU, without waiting: complete,
/// or on a device that can no longer run it.
fn finished(device: &wgpu::Device, submission: &wgpu::SubmissionIndex) -> bool {
    let polled = device.poll(wgpu::PollType::Wait {
        submission_index: Some(submission.clone()),
        timeout: Some(std::time::Duration::ZERO),
    });
    // Only a timeout says it still runs.
    !matches!(polled, Err(wgpu::PollError::Timeout))
}

/// Never held while a device is polled: that runs the callbacks its
/// application left on it, and one may drop a renderer, which flags it.
static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());

fn pending() -> MutexGuard<'static, Vec<Pending>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

/// How long the event loop sleeps at most while something waits for the GPU:
/// dropped textures, or an answer.
#[doc(hidden)]
pub const POLL_INTERVAL: Duration = Duration::from_millis(8);

/// The device `health` latches dropped textures that `submission`, its
/// renderer's last, may still use. Joins a pending record for the same
/// device, first forgetting the submissions of it already complete, so a
/// record holds no more than the flagged work still on the GPU, even where
/// nothing calls [`poll_gpu_reclaim`].
pub fn flag_device(
    health: &DeviceHealth,
    device: &wgpu::Device,
    submission: wgpu::SubmissionIndex,
) {
    // Kept here, it would keep a dead device alive.
    if health.is_lost() {
        return;
    }
    let earlier = {
        let mut pending = pending();
        let known = pending.iter().position(|p| p.health.same_device(health));
        known.map(|i| pending.swap_remove(i))
    };
    let mut submissions = earlier.map_or_else(Vec::new, |p| p.submissions);
    submissions.retain(|s| !finished(device, s));
    submissions.push(submission);
    record(Pending {
        health: health.clone(),
        device: device.clone(),
        submissions,
    });
}

/// Add `new` to the list, or to the record of its device.
fn record(new: Pending) {
    let mut pending = pending();
    match pending
        .iter_mut()
        .find(|p| p.health.same_device(&new.health))
    {
        Some(p) => p.submissions.extend(new.submissions),
        None => pending.push(new),
    }
}

/// Poll every device with textures waiting to be freed, without blocking.
/// Returns `true` while another poll is needed: some submission is still on
/// the GPU.
pub fn poll_gpu_reclaim() -> bool {
    let polled = std::mem::take(&mut *pending());
    for mut p in polled {
        if p.health.is_lost() {
            continue;
        }
        p.submissions.retain(|s| !finished(&p.device, s));
        // None left: nothing more to wait for.
        if !p.submissions.is_empty() {
            record(p);
        }
    }
    !pending().is_empty()
}

/// What the GPU needs of a turn of the event loop at `now`, without drawing:
/// give what was read back from it, let go of the textures no picture has used
/// for a while, and get the dropped ones freed. Costs two locks when there is
/// nothing to do. On the UI thread.
///
/// `true` when it gave an answer: the application's code has run and may have
/// written signals, so the windows that show them need a look.
// Used by teksilo-app, every turn.
#[doc(hidden)]
pub fn gpu_turn(now: Instant) -> bool {
    let answered = crate::gpu_answers::deliver();
    crate::gpu_scratch::drop_unused(now);
    poll_gpu_reclaim();
    answered
}

/// What is left of lost devices, let go of before another is opened. Nothing of
/// the application runs: an answer that can no longer come is told so by the
/// next [`gpu_turn`].
// Used by teksilo-platform (a window lets go of its lost GPU).
#[doc(hidden)]
pub fn release_lost(now: Instant) {
    crate::gpu_answers::release_lost();
    crate::gpu_scratch::drop_unused(now);
    poll_gpu_reclaim();
}

/// When the event loop has to call [`gpu_turn`] again, `None` when only a
/// frame can change that.
// Used by teksilo-app.
#[doc(hidden)]
pub fn next_gpu_turn(now: Instant) -> Option<Instant> {
    if pending().is_empty() && !crate::gpu_answers::waiting() {
        crate::gpu_scratch::next_drop()
    } else {
        Some(now + POLL_INTERVAL)
    }
}

/// How many devices wait for a reclaim poll.
#[doc(hidden)]
pub fn pending_reclaims() -> usize {
    pending().len()
}
