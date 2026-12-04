// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Helpers for driving a control with a synthetic touch contact.
//!
//! The framework press first lands on the button family; every control reaches it
//! through here.

use teksilo_canvas::Point;
use teksilo_core::event::Modifiers;
use teksilo_core::pointer::{
    BackendDeviceKey, EventTime, PointerId, PointerIdAllocator, PointerInfo, PointerPhase,
    PointerSample,
};
use teksilo_core::widget_tree::WidgetTree;

/// A brand-new contact id. Every touch press mints one — winit reuses
/// `Touch::id`, the allocator does not.
pub fn finger() -> PointerId {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    PointerIdAllocator::global().begin(
        BackendDeviceKey::new(0x0B24),
        NEXT.fetch_add(1, Ordering::Relaxed),
    )
}

/// One touch sample for `id` at `at`, stamped `ms` into the tree epoch.
pub fn touch(id: PointerId, phase: PointerPhase, at: Point, ms: u64) -> PointerSample {
    PointerSample {
        pointer: PointerInfo::touch(id, EventTime::from_millis(ms)),
        phase,
        position: at,
        button: None,
        modifiers: Modifiers::NONE,
        coalesced: Vec::new(),
    }
}

/// Press, then release, at the same point: the whole touch tap.
pub fn touch_tap(tree: &mut WidgetTree, at: Point) {
    let id = finger();
    tree.dispatch_pointer(touch(id, PointerPhase::Down, at, 0));
    tree.dispatch_pointer(touch(id, PointerPhase::Up, at, 30));
}
