// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Bringing bytes back from the GPU to the UI thread while no frame is drawn.
//!
//! wgpu says that a buffer can be read only when its device is polled, which
//! a window at rest does not do. What waits here is looked at by
//! [`gpu_turn`](crate::gpu_reclaim::gpu_turn), and given on the thread that
//! asked for it, the UI thread, where it may write signals.

use std::cell::RefCell;
use std::sync::{Arc, OnceLock};

use crate::device_health::DeviceHealth;

/// Given the bytes, or `None` when they can no longer come.
type Done = Box<dyn FnOnce(Option<&[u8]>)>;

struct Waiting {
    /// `None` for an answer that needs nothing of the GPU, or no longer does.
    source: Option<Source>,
    kind: Kind,
    done: Done,
}

/// What is read back, which decides how it is given.
// Used by teksilo-gpu.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A few bytes for a renderer. Dropped without a word when the device is
    /// lost, with what it holds.
    Bytes,
    /// A part of an image: a turn of the event loop takes one only, and it is
    /// told when the device is lost. It holds no wgpu object itself.
    Tile,
}

struct Source {
    health: DeviceHealth,
    device: wgpu::Device,
    buffer: wgpu::Buffer,
    /// Whether the buffer could be mapped, once that is known.
    mapped: Arc<OnceLock<bool>>,
}

impl Source {
    /// Whether the bytes are there, `None` while they may come yet.
    fn ready(&self) -> Option<bool> {
        if self.health.is_lost() {
            return Some(false);
        }
        self.mapped.get().copied()
    }
}

thread_local! {
    /// Never borrowed while an answer is given, which may ask for another.
    static WAITING: RefCell<Vec<Waiting>> = const { RefCell::new(Vec::new()) };
}

/// Give `done` the bytes of `buffer`, once the GPU has done the work submitted
/// so far. The buffer has the `MAP_READ` usage and serves nothing else. `None`
/// when they can no longer come.
// Used by teksilo-gpu (an answer to a renderer, an exported picture).
#[doc(hidden)]
pub fn answer(
    health: &DeviceHealth,
    device: &wgpu::Device,
    buffer: wgpu::Buffer,
    kind: Kind,
    done: impl FnOnce(Option<&[u8]>) + 'static,
) {
    let mapped = Arc::new(OnceLock::new());
    let tell = mapped.clone();
    buffer.map_async(wgpu::MapMode::Read, .., move |result| {
        let _ = tell.set(result.is_ok());
    });
    let source = Some(Source {
        health: health.clone(),
        device: device.clone(),
        buffer,
        mapped,
    });
    let done = Box::new(done);
    WAITING.with_borrow_mut(|w| w.push(Waiting { source, kind, done }));
}

/// Call `done` at the next turn of the event loop, for an answer that needs
/// nothing of the GPU.
// Used by teksilo-gpu (an export that could not be).
#[doc(hidden)]
pub fn answer_soon(done: impl FnOnce() + 'static) {
    WAITING.with_borrow_mut(|w| {
        w.push(Waiting {
            source: None,
            kind: Kind::Tile,
            done: Box::new(|_| done()),
        });
    });
}

/// Whether anything waits on this thread.
pub(crate) fn waiting() -> bool {
    WAITING.with_borrow(|waiting| !waiting.is_empty())
}

/// Let go of every lost device and its buffers. Those to be told are, at the
/// next [`deliver`]: nothing of the application runs here.
pub(crate) fn release_lost() {
    let mut dropped = Vec::new();
    WAITING.with_borrow_mut(|waiting| {
        for mut w in std::mem::take(waiting) {
            let lost = w.source.as_ref().is_some_and(|s| s.health.is_lost());
            if lost && w.kind == Kind::Bytes {
                dropped.push(w);
                continue;
            }
            if lost {
                w.source = None;
            }
            waiting.push(w);
        }
    });
}

/// Give the answers that are there, in the order they were asked for. Whether
/// any was given. Those asked for by an answer wait for the next turn.
pub(crate) fn deliver() -> bool {
    // Once for each device.
    let mut polled: Vec<DeviceHealth> = Vec::new();
    WAITING.with_borrow(|waiting| {
        for source in waiting.iter().filter_map(|w| w.source.as_ref()) {
            let known = polled.iter().any(|p| p.same_device(&source.health));
            if !known && !source.health.is_lost() {
                let _ = source.device.poll(wgpu::PollType::Poll);
                polled.push(source.health.clone());
            }
        }
    });
    // Known before the first answer runs, which may let the GPU end more work:
    // what was asked for first is given first.
    let ready: Vec<Option<bool>> = WAITING.with_borrow(|waiting| {
        let ready = |w: &Waiting| w.source.as_ref().map_or(Some(false), Source::ready);
        waiting.iter().map(ready).collect()
    });

    let mut gave = false;
    let mut took_tile = false;
    let mut at = 0;
    for ready in ready {
        // Taken out one at a time: the others stay where they are whatever the
        // application does with this one.
        let next = WAITING.with_borrow_mut(|waiting| {
            let tile = waiting[at].kind == Kind::Tile && ready == Some(true);
            if ready.is_none() || (tile && took_tile) {
                return None;
            }
            took_tile |= tile;
            Some(waiting.remove(at))
        });
        let Some(Waiting { source, done, .. }) = next else {
            at += 1;
            continue;
        };
        gave = true;
        match source.filter(|_| ready == Some(true)) {
            Some(source) => done(source.buffer.get_mapped_range(..).ok().as_deref()),
            None => done(None),
        }
    }
    gave
}
