// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Asking the event loop to wake at a moment in the future.
//!
//! A window has **one** wake deadline: the cell
//! [`WidgetTree::wake_at_handle`](crate::widget_tree::WidgetTree::wake_at_handle)
//! hands out. Every timer in that window shares it: a caret's blink, a
//! toast's dismissal, a button that repeats while held, and whatever the
//! application schedules for itself (an autosave, a debounce, a message that
//! leaves after a minute).
//!
//! Sharing one cell is what keeps an idle window idle, and it has one rule:
//! **a deadline may be moved earlier, never later.** Code that writes its own
//! deadline straight into the cell with `set(Some(at))` breaks it. When `at`
//! is later than what the cell held, the earlier wake is gone, and the timer
//! that asked for it is only served when the later one comes round. The
//! symptom is a timer that is late by however long its neighbour's is, and
//! only when both happen to be pending.
//!
//! [`request_wake_at`] is the rule as a function. Call it instead of `set`.
//! A caller that holds a `BuildContext` can use
//! [`BuildContext::request_wake_at`](crate::build_context::BuildContext::request_wake_at);
//! one that only kept the cell, as a frame-tick effect does, passes the cell
//! here.
//!
//! The cell is one-shot. The tree clears it on the layout pass that finds the
//! deadline reached, and fires the frame tick on that pass. Each timer then
//! looks at the clock, does what is due, and asks again for what is not: so a
//! timer whose deadline was the later of two is not lost when the earlier one
//! fires, as long as it re-asks from its frame-tick effect. That is the shape
//! every timer on this cell must have.

use std::cell::Cell;
use std::time::Instant;

/// Ask for a wake at `at`, keeping an earlier deadline already in `slot`.
///
/// `slot` is the cell from
/// [`wake_at_handle`](crate::widget_tree::WidgetTree::wake_at_handle).
pub fn request_wake_at(slot: &Cell<Option<Instant>>, at: Instant) {
    let merged = match slot.get() {
        Some(existing) if existing <= at => existing,
        _ => at,
    };
    slot.set(Some(merged));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn an_empty_slot_takes_the_deadline() {
        let slot = Cell::new(None);
        let at = Instant::now() + Duration::from_secs(5);
        request_wake_at(&slot, at);
        assert_eq!(slot.get(), Some(at));
    }

    #[test]
    fn an_earlier_request_moves_the_deadline_in() {
        let now = Instant::now();
        let slot = Cell::new(Some(now + Duration::from_secs(60)));
        let sooner = now + Duration::from_secs(1);
        request_wake_at(&slot, sooner);
        assert_eq!(slot.get(), Some(sooner));
    }

    #[test]
    fn a_later_request_never_pushes_a_pending_wake_back() {
        let now = Instant::now();
        let sooner = now + Duration::from_millis(500);
        let slot = Cell::new(Some(sooner));
        request_wake_at(&slot, now + Duration::from_secs(60));
        assert_eq!(slot.get(), Some(sooner));
    }

    #[test]
    fn asking_twice_for_the_same_moment_changes_nothing() {
        let at = Instant::now() + Duration::from_secs(2);
        let slot = Cell::new(Some(at));
        request_wake_at(&slot, at);
        assert_eq!(slot.get(), Some(at));
    }
}
