// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Since when the input of an event-loop turn may have been waiting.
//!
//! winit gives an event no time: the tree stamps a pointer event when it is
//! dispatched. That is the time it happened only while the loop sleeps
//! between events. When a turn runs long (a click opened a document and the
//! frame that shows it takes a while), the events that arrive meanwhile wait
//! unread, and are stamped at the end of the wait. A double click whose first
//! click started the work then reads as two slow clicks.
//!
//! The loop cannot learn when such an event arrived, but it knows a bound.
//! Every turn starts by reading what is waiting, so an event dispatched in
//! this turn was not there when the previous turn started. And whether it was
//! waiting at all shows in how the turn began: a loop that slept before this
//! turn was woken by its events, which are then as fresh as their stamp. A
//! loop that had no time to sleep found them already there.
//!
//! [`TurnClock::begin_turn`] answers with that bound, which the handler
//! gives every tree through `WidgetTree::set_input_pending_since`. Only the
//! tap streak reads it, to measure a double click's interval.

use std::time::{Duration, Instant};

/// When the loop's turns started and when its work last ended.
#[derive(Debug, Default)]
pub(crate) struct TurnClock {
    /// When the current turn started.
    turn_started: Option<Instant>,
    /// When a handler of this application last returned to winit.
    work_ended: Option<Instant>,
}

impl TurnClock {
    /// Less than this between the end of the last turn's work and the start
    /// of a turn means the loop did not sleep: what it reads was waiting.
    ///
    /// The value only decides how tight the bound is, never whether it holds:
    /// the previous turn's start is a time the events were not there in
    /// either case.
    const SLEPT: Duration = Duration::from_millis(1);

    /// A turn starts at `now`. The earliest its input can have arrived when
    /// it was already waiting, or `None` when the loop slept and its input is
    /// as fresh as its stamp.
    pub(crate) fn begin_turn(&mut self, now: Instant) -> Option<Instant> {
        let pending_since = match (self.turn_started, self.work_ended) {
            (Some(previous_turn), Some(work_ended))
                if now.saturating_duration_since(work_ended) < Self::SLEPT =>
            {
                Some(previous_turn)
            }
            _ => None,
        };
        self.turn_started = Some(now);
        pending_since
    }

    /// A handler returned to winit at `now`.
    pub(crate) fn work_ended(&mut self, now: Instant) {
        self.work_ended = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_turn_after_a_sleep_has_fresh_input() {
        let t0 = Instant::now();
        let mut clock = TurnClock::default();
        assert_eq!(clock.begin_turn(t0), None, "the first turn");
        clock.work_ended(t0 + ms(2));
        assert_eq!(clock.begin_turn(t0 + ms(40)), None, "it slept 38 ms");
    }

    #[test]
    fn a_turn_straight_after_a_long_one_was_waiting_since_that_one_started() {
        let t0 = Instant::now();
        let mut clock = TurnClock::default();
        clock.begin_turn(t0);
        // The click's handler, then the frame it asked for: 400 ms of work.
        clock.work_ended(t0 + ms(5));
        clock.work_ended(t0 + ms(400));
        assert_eq!(clock.begin_turn(t0 + ms(400)), Some(t0));
        // The bound is the previous turn's start, not the start of the run:
        // a third turn straight after is bounded by the second.
        clock.work_ended(t0 + ms(410));
        assert_eq!(clock.begin_turn(t0 + ms(410)), Some(t0 + ms(400)));
        // And a sleep ends it.
        clock.work_ended(t0 + ms(412));
        assert_eq!(clock.begin_turn(t0 + ms(500)), None);
    }
}
