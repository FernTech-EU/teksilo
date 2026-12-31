// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Losing the GPU: when it may be opened again, and hearing of a loss while
//! nothing is drawn.
//!
//! A driver that is reset or updated, or a GPU that is unplugged, takes the
//! device with it. wgpu notices at the next call that reaches the driver, so a
//! window that draws nothing would keep whatever the loss left of it. Direct3D
//! 12 can say so by itself ([`watch`]); elsewhere the loss is found by the next
//! frame.

use std::time::{Duration, Instant};

use teksilo_render::DeviceHealth;

/// Losses closer than this are one series.
const SERIES: Duration = Duration::from_secs(60);
/// How long after each loss of a series the GPU is opened again. Windows ends
/// the session of a GPU reset more than five times in a minute, so a renderer
/// that loses every device it is given must not be given one at once.
const WAITS: [Duration; 4] = [
    Duration::ZERO,
    Duration::from_secs(5),
    Duration::from_secs(20),
    Duration::from_secs(60),
];
/// How long after an attempt that found no GPU another one is made.
const RETRY: Duration = Duration::from_secs(1);
/// How long a hardware GPU is waited for before a software one is taken: a
/// driver being replaced is missing for some seconds, and an application that
/// fell back at once would stay slow until it is closed.
const HARDWARE_GRACE: Duration = Duration::from_secs(8);

/// The losses of the process's GPU.
#[derive(Debug)]
pub(crate) struct Losses {
    in_a_row: usize,
    lost_at: Option<Instant>,
    not_before: Option<Instant>,
    /// Attempts have failed since the last loss.
    failing: bool,
    /// The device lost was a software one, so another will do.
    was_software: bool,
}

impl Losses {
    pub(crate) const NONE: Self = Self {
        in_a_row: 0,
        lost_at: None,
        not_before: None,
        failing: false,
        was_software: false,
    };

    pub(crate) fn lost(&mut self, now: Instant, software: bool) {
        let series = self.lost_at.is_some_and(|at| now - at < SERIES);
        self.in_a_row = if series { self.in_a_row + 1 } else { 0 };
        self.lost_at = Some(now);
        self.not_before = Some(now + WAITS[self.in_a_row.min(WAITS.len() - 1)]);
        self.failing = false;
        self.was_software = software;
    }

    /// No GPU could be opened at `now`. Returns whether it is the first
    /// failure since the loss, the one worth a message.
    pub(crate) fn failed(&mut self, now: Instant) -> bool {
        self.not_before = Some(now + RETRY);
        !std::mem::replace(&mut self.failing, true)
    }

    pub(crate) fn may_open(&self, now: Instant) -> bool {
        self.not_before.is_none_or(|at| now >= at)
    }

    pub(crate) fn accepts_software(&self, now: Instant) -> bool {
        self.was_software || self.lost_at.is_none_or(|at| now - at >= HARDWARE_GRACE)
    }
}

/// Lose `device` as a driver reset would: for tests, and for
/// `TEKSILO_LOSE_GPU`. On Direct3D 12 the device is really removed. Elsewhere
/// it is destroyed, after which every use of it fails the same way.
pub(crate) fn lose(device: wgpu::Device, health: &DeviceHealth) {
    #[cfg(target_os = "windows")]
    if windows::remove(&device) {
        return;
    }
    device.destroy();
    // Gone before the windows wake: they open another.
    drop(device);
    health.report_lost("lost on purpose");
}

/// Have the loss of the process's shared device reported even while nothing
/// is drawn, where the platform can tell.
///
/// In a debug build, `TEKSILO_LOSE_GPU=<seconds>` loses each device that long
/// after it was opened, to see an application recover.
pub(crate) fn watch(device: &wgpu::Device, health: &DeviceHealth) {
    #[cfg(target_os = "windows")]
    windows::watch_removal(device, health);

    #[cfg(debug_assertions)]
    if let Some(after) = std::env::var("TEKSILO_LOSE_GPU")
        .ok()
        .and_then(|s| s.parse().ok())
        .and_then(|s| Duration::try_from_secs_f64(s).ok())
    {
        let (device, health) = (device.clone(), health.clone());
        std::thread::spawn(move || {
            std::thread::sleep(after);
            lose(device, &health);
        });
    }
    #[cfg(not(any(target_os = "windows", debug_assertions)))]
    let _ = (device, health);
}

#[cfg(target_os = "windows")]
mod windows {
    use teksilo_render::DeviceHealth;
    use wgpu::hal::api::Dx12;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Graphics::Direct3D12::{D3D12_FENCE_FLAG_NONE, ID3D12Device5, ID3D12Fence};
    use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
    use windows::core::Interface;

    /// `false` when the device is not a Direct3D 12 one, or Windows is too old
    /// to remove it.
    pub(super) fn remove(device: &wgpu::Device) -> bool {
        // SAFETY: the raw device is used while the guard is held, and removing
        // it is what a driver reset does to it.
        unsafe {
            let Some(device) = device.as_hal::<Dx12>() else {
                return false;
            };
            let Ok(device) = device.raw_device().cast::<ID3D12Device5>() else {
                return false;
            };
            device.RemoveDevice();
        }
        true
    }

    /// When a device is removed, Direct3D 12 completes every fence of it with
    /// the largest value: a thread sleeps until one of them gets there. The
    /// fence keeps the device alive meanwhile, so this is for a device the
    /// process keeps.
    pub(super) fn watch_removal(device: &wgpu::Device, health: &DeviceHealth) {
        // SAFETY: plain calls on a live device; the event outlives the wait,
        // which is the only user of it.
        let armed = unsafe {
            let Some(device) = device.as_hal::<Dx12>() else {
                return;
            };
            let arm = || -> windows::core::Result<(ID3D12Fence, HANDLE)> {
                let fence: ID3D12Fence =
                    device.raw_device().CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
                let event = CreateEventW(None, true, false, None)?;
                fence.SetEventOnCompletion(u64::MAX, event)?;
                Ok((fence, event))
            };
            arm()
        };
        let Ok((fence, event)) = armed else {
            return;
        };
        let event = event.0 as usize;
        let health = health.clone();
        let _ = std::thread::Builder::new()
            .name("teksilo-gpu-loss".into())
            .spawn(move || {
                let event = HANDLE(event as *mut _);
                // SAFETY: this thread owns the event from here on.
                unsafe {
                    WaitForSingleObject(event, INFINITE);
                    let _ = CloseHandle(event);
                }
                // Before the windows wake: it holds the removed device.
                drop(fence);
                health.report_lost("Direct3D 12 removed the device");
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn a_first_loss_is_recovered_at_once_and_a_series_is_not() {
        let start = Instant::now();
        let mut losses = Losses::NONE;
        assert!(losses.may_open(start));
        losses.lost(start, false);
        assert!(losses.may_open(start));

        let second = start + 2 * S;
        losses.lost(second, false);
        assert!(!losses.may_open(second + 4 * S));
        assert!(losses.may_open(second + 5 * S));

        let third = second + 7 * S;
        losses.lost(third, false);
        assert!(!losses.may_open(third + 19 * S));
        assert!(losses.may_open(third + 20 * S));

        // A minute without one ends the series.
        let later = third + 61 * S;
        losses.lost(later, false);
        assert!(losses.may_open(later));
    }

    #[test]
    fn a_device_lost_as_soon_as_it_is_used_is_not_opened_five_times_in_a_minute() {
        let start = Instant::now();
        let mut losses = Losses::NONE;
        let (mut now, mut opened) = (start, 0);
        while now < start + 60 * S {
            if losses.may_open(now) {
                opened += 1;
                losses.lost(now, false);
            }
            now += S / 4;
        }
        assert!(opened < 5, "opened {opened} times");
    }

    #[test]
    fn a_software_gpu_is_taken_only_once_the_hardware_had_time_to_come_back() {
        let now = Instant::now();
        let mut losses = Losses::NONE;
        assert!(losses.accepts_software(now), "at startup");
        losses.lost(now, false);
        assert!(!losses.accepts_software(now + 7 * S));
        assert!(losses.accepts_software(now + 8 * S));
        losses.lost(now, true);
        assert!(losses.accepts_software(now), "it was one already");
    }

    #[test]
    fn an_attempt_that_found_nothing_is_not_repeated_at_once() {
        let now = Instant::now();
        let mut losses = Losses::NONE;
        losses.lost(now, false);
        assert!(losses.failed(now), "said once");
        assert!(!losses.may_open(now));
        assert!(losses.may_open(now + S));
        assert!(!losses.failed(now + S), "not at every attempt");
        losses.lost(now + 2 * S, false);
        assert!(losses.failed(now + 2 * S), "a new loss is news");
    }

    /// The one test of this binary that opens a device: two software Direct3D
    /// 12 devices drawing at once fault.
    #[test]
    fn a_lost_device_is_heard_of_while_idle_and_another_opens_once_it_is_gone() {
        let open = || {
            let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
            descriptor.flags = teksilo_render::instance_flags();
            let instance = wgpu::Instance::new(descriptor);
            let adapter =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    force_fallback_adapter: false,
                    ..Default::default()
                }))
                .ok()?;
            let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
            let (device, _) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_limits: limits,
                ..Default::default()
            }))
            .ok()?;
            Some((adapter, device))
        };
        let Some((adapter, device)) = open() else {
            assert!(
                !teksilo_render::test_support::adapter_required(),
                "an adapter is required and none opened"
            );
            return;
        };
        let health = DeviceHealth::install(&device);
        watch(&device, &health);
        assert!(!health.is_lost());

        lose(device.clone(), &health);
        // No wgpu call from here on: a window at rest makes none.
        let deadline = Instant::now() + 10 * S;
        while !health.is_lost() {
            assert!(Instant::now() < deadline, "nobody said it was lost");
            std::thread::sleep(Duration::from_millis(1));
        }

        drop((adapter, device));
        let (_adapter, device) = open().expect("another device");
        let again = DeviceHealth::install(&device);
        let _ = device.poll(wgpu::PollType::Poll);
        assert!(!again.is_lost(), "a live one");
    }
}
