// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Whether a GPU device is still alive.
//!
//! wgpu reports a lost device through the one callback a device holds, and
//! drops the error otherwise. Teksilo shares one device between every window
//! (and every offscreen renderer) of a process, so the latch belongs to the
//! device: [`DeviceHealth::install`] sets the callback once, where the device
//! is opened, and every renderer built on that device reads the same flag
//! (`Renderer::with_device_health`). A device the process destroys on purpose
//! is not lost.
//!
//! A lost device never comes back: the windows on it open another. The latch
//! wakes each of them ([`DeviceHealth::wake_on_loss`]), since a window that has
//! nothing to draw would otherwise go on showing what the loss left of it.
//!
//! The latch is carried with the device rather than looked up by it: wgpu
//! compares devices by an id that two instances in one process can share, so
//! a registry keyed by `wgpu::Device` would let one device's loss mark
//! another.
//!
//! It carries the device's live textures too: the renderers that share a
//! latch publish theirs after each render, and one whose texture lacks a
//! commit another already holds copies that texture on the device instead of
//! uploading the frame again.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use teksilo_canvas::live_image::internal::DeviceTextures;
use teksilo_canvas::wake::{RedrawWaker, WakeKind};

/// The lost-device latch of one device. `Clone` shares it.
#[derive(Clone)]
pub struct DeviceHealth {
    lost: Arc<AtomicBool>,
    /// Whether [`report_uncaptured_errors`](Self::report_uncaptured_errors) ran.
    errors_reported: Arc<AtomicBool>,
    /// The windows that draw on the device.
    wakers: Arc<Mutex<Vec<Weak<dyn RedrawWaker>>>>,
    /// The live textures of the renderers on the device.
    live_textures: DeviceTextures<wgpu::Texture>,
}

impl std::fmt::Debug for DeviceHealth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceHealth")
            .field("lost", &self.is_lost())
            .finish_non_exhaustive()
    }
}

impl DeviceHealth {
    /// Install a lost-device latch on `device`. It replaces any lost-device
    /// callback the device had: install it once per device, where it is
    /// opened, and hand the latch to every renderer on that device.
    pub fn install(device: &wgpu::Device) -> Self {
        let health = Self {
            lost: Arc::new(AtomicBool::new(false)),
            errors_reported: Arc::default(),
            wakers: Arc::default(),
            live_textures: DeviceTextures::new(),
        };
        let latch = health.clone();
        device.set_device_lost_callback(move |reason, message| {
            if reason != wgpu::DeviceLostReason::Destroyed {
                latch.report_lost(&message);
            }
        });
        health
    }

    /// The device was lost: latch it and wake the windows on it. For what
    /// learns of a loss before wgpu does. Any thread, any number of times.
    #[doc(hidden)]
    pub fn report_lost(&self, reason: &str) {
        if self.lost.swap(true, Ordering::AcqRel) {
            return;
        }
        eprintln!("teksilo-render: the GPU device was lost ({reason})");
        // Woken outside the lock, as a waker requires.
        let wakers = std::mem::take(&mut *self.wakers());
        for waker in wakers.iter().filter_map(Weak::upgrade) {
            waker.wake(WakeKind::Draw);
        }
    }

    /// Have the errors that no error scope catches on `device`, this latch's,
    /// written in a release build instead of ending the program. In a debug
    /// build they still panic. For a device an application draws on: a pipeline
    /// it compiles on a thread, or a buffer it writes between two renders, fails
    /// outside every scope of ours. Once per device, so that a handler the
    /// application sets afterwards stays.
    pub(crate) fn report_uncaptured_errors(&self, device: &wgpu::Device) {
        if self.errors_reported.swap(true, Ordering::AcqRel) {
            return;
        }
        device.on_uncaptured_error(Arc::new(|error: wgpu::Error| {
            let message = format!("teksilo-render: a GPU error outside any render: {error}");
            if cfg!(debug_assertions) {
                panic!("{message}");
            }
            eprintln!("{message}");
        }));
    }

    /// Wake `waker` when the device is lost, once: at once when it already is.
    pub fn wake_on_loss(&self, waker: &Arc<dyn RedrawWaker>) {
        let mut wakers = self.wakers();
        wakers.retain(|w| w.strong_count() > 0);
        wakers.push(Arc::downgrade(waker));
        drop(wakers);
        if self.is_lost() {
            waker.wake(WakeKind::Draw);
        }
    }

    fn wakers(&self) -> std::sync::MutexGuard<'_, Vec<Weak<dyn RedrawWaker>>> {
        self.wakers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the device was lost. Once it is, it stays lost.
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }

    /// The live textures of the renderers built with this latch.
    pub(crate) fn live_textures(&self) -> &DeviceTextures<wgpu::Texture> {
        &self.live_textures
    }

    /// Whether `self` and `other` are the latch of one device.
    pub fn same_device(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.lost, &other.lost)
    }

    /// Test hook: behave as if the device were lost.
    #[doc(hidden)]
    pub fn mark_lost_for_testing(&self) {
        self.lost.store(true, Ordering::Release);
    }
}
