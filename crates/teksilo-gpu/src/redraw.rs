// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use teksilo_core::RepaintTrigger;

/// Asks one [`GpuView`](crate::GpuView) to run its renderer again, from any
/// thread. Requests made before the next frame are one render.
#[derive(Clone, Debug)]
pub struct GpuRedraw(Arc<Inner>);

#[derive(Debug)]
struct Inner {
    trigger: RepaintTrigger,
    pending: AtomicBool,
    /// Whether the view is active. A hidden one keeps the request and wakes
    /// nobody: the frame that shows it again finds it pending.
    shown: AtomicBool,
}

impl GpuRedraw {
    pub(crate) fn new() -> Self {
        Self(Arc::new(Inner {
            trigger: RepaintTrigger::new(),
            pending: AtomicBool::new(true),
            shown: AtomicBool::new(true),
        }))
    }

    /// Run the renderer in the window's next frame, or in the frame that
    /// shows the view again when it is hidden.
    pub fn request(&self) {
        self.0.pending.store(true, Ordering::Release);
        self.paint();
    }

    /// Have the view painted again, unless it is hidden.
    pub(crate) fn paint(&self) {
        if self.0.shown.load(Ordering::Acquire) {
            self.0.trigger.request_repaint();
        }
    }

    pub(crate) fn trigger(&self) -> &RepaintTrigger {
        &self.0.trigger
    }

    pub(crate) fn set_shown(&self, shown: bool) {
        self.0.shown.store(shown, Ordering::Release);
    }

    pub(crate) fn take(&self) -> bool {
        self.0.pending.swap(false, Ordering::AcqRel)
    }
}
