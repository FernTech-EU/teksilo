// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A pinch on the touchpad, as a Wayland compositor reports it.
//!
//! winit 0.30 has the events (`PinchGesture`, `RotationGesture`) and sends them
//! on macOS only. Here the compositor's own gesture
//! (`zwp_pointer_gesture_pinch_v1`) is heard on the process's Wayland hub
//! (`wayland_data::pinch`), posted to the event loop as a
//! [`TouchpadPinchPayload`], and turned by the window's
//! [`TranslationState`](crate::TranslationState) into the gesture macOS and the
//! two fingers of a touchscreen produce.
//!
//! A compositor that reports no gestures, and every other window system, gives
//! no source, and nothing happens.
//!
//! # When winit sends it
//!
//! winit 0.31 (read at 0.31.0-beta.5) has the same pinch on Wayland, and its
//! events are already understood here (`PinchTracker::apply_winit`). They are
//! ignored while a window has a source of its own, so moving to that winit
//! gives no pinch twice. What is left is to delete the source: [`attach`],
//! [`TouchpadPinchPayload`], `wayland_data::pinch`,
//! `TranslationState::set_touchpad_pinch_source` and `teksilo-app`'s
//! `try_route_touchpad_pinch_payload`. winit's events then come through
//! `PointerBackend::translate`, and `PinchTracker` stays. A test
//! (`the_source_goes_when_winit_has_the_pinch`) fails from that winit on, until
//! it is done.

// Used by teksilo-app (the window manager attaches, the event loop routes).

use std::sync::Arc;

use teksilo_canvas::Point;
use teksilo_core::AppEventPoster;
use teksilo_core::gesture::GestureEvent;
use teksilo_core::pointer::CancelReason;
use teksilo_core::raw_handle::ParentHandle;
use teksilo_core::window::TeksiloWindowId;
use winit::event::{TouchPhase, WindowEvent};

/// One event of a pinch, in the compositor's own units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TouchpadPinch {
    /// The fingers began to pinch over the window.
    Begin {
        /// Where the pointer is, in the window's logical pixels. The
        /// compositor's word rather than winit's last `CursorMoved`: the event
        /// loop takes what was posted to it before the window events waiting
        /// with it, so after a slow frame that one can be far behind.
        at: Point,
    },
    /// They moved.
    Update {
        /// How far their middle moved since the last event, in logical pixels.
        dx: f64,
        /// See `dx`.
        dy: f64,
        /// Their distance now over their distance at the beginning.
        scale: f64,
        /// How far they turned since the last event, in degrees clockwise.
        rotation: f64,
    },
    /// The pinch is over.
    End {
        /// It was taken away rather than finished.
        cancelled: bool,
    },
}

/// A [`TouchpadPinch`] and the window it is over, posted to the event loop.
#[derive(Debug)]
pub struct TouchpadPinchPayload {
    /// The window the pinch began over.
    pub window_id_owner: TeksiloWindowId,
    /// What the compositor reported.
    pub event: TouchpadPinch,
}

/// Have the pinches over the window behind `parent` posted to `poster`, until
/// what this returns is dropped. `None` where the window system reports none.
pub fn attach(
    parent: &ParentHandle,
    window_id: TeksiloWindowId,
    poster: Arc<dyn AppEventPoster>,
) -> Option<Box<dyn std::fmt::Debug>> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        crate::wayland_data::pinch::attach(parent, window_id, poster)
            .map(|route| Box::new(route) as Box<dyn std::fmt::Debug>)
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let _ = (parent, window_id, poster);
        None
    }
}

/// Turns the compositor's events into a window's [`GestureEvent`]s: a
/// cumulative scale into steps, degrees into radians, and relative movement
/// into a centre that starts at the pointer.
#[derive(Debug, Default)]
pub(crate) struct PinchTracker {
    live: Option<LivePinch>,
}

/// A pinch a widget was told had started.
#[derive(Debug)]
struct LivePinch {
    center: Point,
    /// The scale of the last event kept.
    scale: f64,
}

impl PinchTracker {
    /// The gesture `event` makes. `None` for an event that changes nothing: a
    /// value no compositor should send, or the rest of a pinch this tracker did
    /// not start or has cancelled.
    pub(crate) fn apply(&mut self, event: TouchpadPinch) -> Option<GestureEvent> {
        match event {
            TouchpadPinch::Begin { at: center } => {
                self.live = Some(LivePinch { center, scale: 1.0 });
                Some(GestureEvent::PinchStarted { center })
            }
            TouchpadPinch::Update {
                dx,
                dy,
                scale,
                rotation,
            } => {
                let live = self.live.as_mut()?;
                if scale <= 0.0 || ![dx, dy, scale, rotation].iter().all(|v| v.is_finite()) {
                    return None;
                }
                let step = scale / live.scale;
                live.scale = scale;
                live.center = Point::new(live.center.x + dx as f32, live.center.y + dy as f32);
                Some(GestureEvent::PinchChanged {
                    center: live.center,
                    scale: step as f32,
                    rotation: rotation.to_radians() as f32,
                })
            }
            TouchpadPinch::End { cancelled: true } => self.cancel(CancelReason::Platform),
            TouchpadPinch::End { cancelled: false } => {
                self.live.take().map(|_| GestureEvent::PinchEnded)
            }
        }
    }

    /// The gesture one of winit's events makes, on Wayland, with the cursor at
    /// `cursor`: winit says no more than that, and in order. It sends three for
    /// each of the compositor's: the movement (`PanGesture`, in physical
    /// pixels), the scale and the rotation, each with a phase of its own. The
    /// scale's phase is the one followed.
    ///
    /// Two of its units are not what they look like. Its scale is the
    /// *difference* from the last one, where macOS's is a factor less one, so it
    /// is added up again before the step is taken. And it turns the rotation
    /// over, to count counterclockwise as macOS does.
    pub(crate) fn apply_winit(
        &mut self,
        event: &WindowEvent,
        scale_factor: f64,
        cursor: Option<Point>,
    ) -> Option<GestureEvent> {
        let scale = self.live.as_ref().map_or(1.0, |live| live.scale);
        let moved = |dx: f64, dy: f64, scale: f64, rotation: f64| TouchpadPinch::Update {
            dx,
            dy,
            scale,
            rotation,
        };
        let event = match event {
            WindowEvent::PinchGesture { delta, phase, .. } => match phase {
                TouchPhase::Started => TouchpadPinch::Begin { at: cursor? },
                TouchPhase::Moved => moved(0.0, 0.0, scale + delta, 0.0),
                TouchPhase::Ended => TouchpadPinch::End { cancelled: false },
                TouchPhase::Cancelled => TouchpadPinch::End { cancelled: true },
            },
            WindowEvent::PanGesture {
                delta,
                phase: TouchPhase::Moved,
                ..
            } => moved(
                f64::from(delta.x) / scale_factor,
                f64::from(delta.y) / scale_factor,
                scale,
                0.0,
            ),
            WindowEvent::RotationGesture {
                delta,
                phase: TouchPhase::Moved,
                ..
            } => moved(0.0, 0.0, scale, -f64::from(*delta)),
            _ => return None,
        };
        self.apply(event)
    }

    /// Take the pinch under way from its widget, if there is one. What the
    /// compositor still reports of it makes nothing.
    pub(crate) fn cancel(&mut self, reason: CancelReason) -> Option<GestureEvent> {
        self.live
            .take()
            .map(|_| GestureEvent::PinchCancelled { reason })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURSOR: Point = Point { x: 100.0, y: 50.0 };
    const BEGIN: TouchpadPinch = TouchpadPinch::Begin { at: CURSOR };
    const END: TouchpadPinch = TouchpadPinch::End { cancelled: false };

    fn update(dx: f64, dy: f64, scale: f64, rotation: f64) -> TouchpadPinch {
        TouchpadPinch::Update {
            dx,
            dy,
            scale,
            rotation,
        }
    }

    fn run(events: &[TouchpadPinch]) -> Vec<GestureEvent> {
        let mut tracker = PinchTracker::default();
        events
            .iter()
            .filter_map(|event| tracker.apply(*event))
            .collect()
    }

    /// The (centre x, centre y, scale, rotation) of every change.
    fn changes(events: &[GestureEvent]) -> Vec<[f32; 4]> {
        events
            .iter()
            .filter_map(|event| match event {
                GestureEvent::PinchChanged {
                    center,
                    scale,
                    rotation,
                } => Some([center.x, center.y, *scale, *rotation]),
                _ => None,
            })
            .collect()
    }

    fn assert_close(got: &[[f32; 4]], want: &[[f32; 4]]) {
        assert_eq!(got.len(), want.len(), "{got:?}");
        for (got, want) in got.iter().zip(want) {
            assert!(
                got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4),
                "{got:?} is not {want:?}"
            );
        }
    }

    #[test]
    fn a_pinch_starts_at_the_pointer_and_ends_once() {
        let out = run(&[BEGIN, END, END]);
        assert!(
            matches!(
                out[..],
                [GestureEvent::PinchStarted { center }, GestureEvent::PinchEnded] if center == CURSOR
            ),
            "{out:?}"
        );
    }

    /// The compositor counts from the beginning of the pinch, a widget from the
    /// sample before.
    #[test]
    fn a_cumulative_scale_becomes_steps() {
        let out = run(&[
            BEGIN,
            update(0.0, 0.0, 1.5, 0.0),
            update(0.0, 0.0, 3.0, 0.0),
            update(0.0, 0.0, 1.5, 0.0),
            END,
        ]);
        assert_close(
            &changes(&out),
            &[
                [100.0, 50.0, 1.5, 0.0],
                [100.0, 50.0, 2.0, 0.0],
                [100.0, 50.0, 0.5, 0.0],
            ],
        );
    }

    /// Each pinch counts from one again.
    #[test]
    fn the_next_pinch_forgets_the_scale_of_the_last() {
        let out = run(&[
            BEGIN,
            update(0.0, 0.0, 4.0, 0.0),
            END,
            BEGIN,
            update(0.0, 0.0, 2.0, 0.0),
        ]);
        assert_eq!(changes(&out)[1][2], 2.0);
    }

    /// Already a step, and clockwise is positive on both sides.
    #[test]
    fn a_rotation_is_turned_into_radians_and_not_added_up() {
        let out = run(&[
            BEGIN,
            update(0.0, 0.0, 1.0, 90.0),
            update(0.0, 0.0, 1.0, 90.0),
            update(0.0, 0.0, 1.0, -45.0),
        ]);
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
        assert_close(
            &changes(&out),
            &[
                [100.0, 50.0, 1.0, FRAC_PI_2],
                [100.0, 50.0, 1.0, FRAC_PI_2],
                [100.0, 50.0, 1.0, -FRAC_PI_4],
            ],
        );
    }

    #[test]
    fn the_centre_follows_the_fingers() {
        let out = run(&[
            BEGIN,
            update(10.0, -5.0, 1.0, 0.0),
            update(2.5, 1.0, 1.0, 0.0),
        ]);
        assert_close(
            &changes(&out),
            &[[110.0, 45.0, 1.0, 0.0], [112.5, 46.0, 1.0, 0.0]],
        );
    }

    /// A widget multiplies by what it is given: one zero would end its zoom for
    /// good. The next good value is measured from the last good one.
    #[test]
    fn a_value_that_makes_no_sense_is_dropped() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let out = run(&[
                BEGIN,
                update(0.0, 0.0, 2.0, 0.0),
                update(0.0, 0.0, bad, 0.0),
                update(0.0, 0.0, 3.0, 0.0),
            ]);
            assert_close(
                &changes(&out),
                &[[100.0, 50.0, 2.0, 0.0], [100.0, 50.0, 1.5, 0.0]],
            );
        }
        for bad in [
            update(f64::NAN, 0.0, 1.0, 0.0),
            update(0.0, f64::INFINITY, 1.0, 0.0),
            update(0.0, 0.0, 1.0, f64::NAN),
        ] {
            let out = run(&[BEGIN, bad, update(1.0, 1.0, 1.0, 0.0)]);
            assert_close(&changes(&out), &[[101.0, 51.0, 1.0, 0.0]]);
        }
    }

    #[test]
    fn a_pinch_the_compositor_takes_back_is_cancelled() {
        let out = run(&[BEGIN, TouchpadPinch::End { cancelled: true }, END]);
        assert!(
            matches!(
                out[..],
                [
                    GestureEvent::PinchStarted { .. },
                    GestureEvent::PinchCancelled {
                        reason: CancelReason::Platform
                    }
                ]
            ),
            "{out:?}"
        );
    }

    /// The window lost the focus: the widget is told once, and the fingers
    /// still on the touchpad do nothing until they pinch again.
    #[test]
    fn what_follows_a_cancel_is_dropped_until_the_next_pinch() {
        let mut tracker = PinchTracker::default();
        tracker.apply(BEGIN);
        assert!(matches!(
            tracker.cancel(CancelReason::WindowDeactivated),
            Some(GestureEvent::PinchCancelled {
                reason: CancelReason::WindowDeactivated
            })
        ));
        assert!(tracker.cancel(CancelReason::Platform).is_none());
        for event in [
            update(0.0, 0.0, 2.0, 0.0),
            TouchpadPinch::End { cancelled: true },
            END,
        ] {
            assert!(tracker.apply(event).is_none());
        }
        assert!(tracker.apply(BEGIN).is_some());
    }

    /// What winit 0.31.0-beta.5 sends for one event of the compositor's
    /// (`winit-wayland`, `pointer_gesture.rs`): three events, in this order.
    fn winit_events(
        pan: (f32, f32),
        scale_difference: f64,
        counterclockwise: f32,
        phase: TouchPhase,
    ) -> [WindowEvent; 3] {
        let device_id = winit::event::DeviceId::dummy();
        [
            WindowEvent::PanGesture {
                device_id,
                delta: winit::dpi::PhysicalPosition::new(pan.0, pan.1),
                phase,
            },
            WindowEvent::PinchGesture {
                device_id,
                delta: scale_difference,
                phase,
            },
            WindowEvent::RotationGesture {
                device_id,
                delta: counterclockwise,
                phase,
            },
        ]
    }

    /// The same pinch, straight from the compositor and through winit, folds
    /// into the same zoom, turn and centre.
    #[test]
    fn a_pinch_through_winit_is_the_pinch_of_the_compositor() {
        let direct = run(&[
            BEGIN,
            update(10.0, 4.0, 2.0, 30.0),
            update(-3.0, 0.0, 3.0, -10.0),
            END,
        ]);
        let mut tracker = PinchTracker::default();
        let through_winit: Vec<GestureEvent> = [
            winit_events((0.0, 0.0), 0.0, 0.0, TouchPhase::Started),
            // On a screen at 200 %.
            winit_events((20.0, 8.0), 1.0, -30.0, TouchPhase::Moved),
            winit_events((-6.0, 0.0), 1.0, 10.0, TouchPhase::Moved),
            winit_events((0.0, 0.0), 0.0, 0.0, TouchPhase::Ended),
        ]
        .iter()
        .flatten()
        .filter_map(|event| tracker.apply_winit(event, 2.0, Some(CURSOR)))
        .collect();

        let count = |events: &[GestureEvent], wanted: fn(&GestureEvent) -> bool| {
            events.iter().filter(|event| wanted(event)).count()
        };
        for events in [&direct, &through_winit] {
            assert_eq!(
                count(events, |e| matches!(e, GestureEvent::PinchStarted { .. })),
                1
            );
            assert_eq!(count(events, |e| matches!(e, GestureEvent::PinchEnded)), 1);
            assert!(matches!(events.last(), Some(GestureEvent::PinchEnded)));
        }
        let fold = |events: &[GestureEvent]| {
            changes(events)
                .into_iter()
                .reduce(|a, b| [b[0], b[1], a[2] * b[2], a[3] + b[3]])
                .expect("the pinch changed")
        };
        assert_close(
            &[fold(&direct), fold(&through_winit)],
            &[[107.0, 54.0, 3.0, 20.0_f32.to_radians()]; 2],
        );
    }

    #[test]
    fn a_pinch_winit_cancels_is_cancelled_once() {
        let mut tracker = PinchTracker::default();
        let out: Vec<GestureEvent> = [TouchPhase::Started, TouchPhase::Cancelled]
            .into_iter()
            .flat_map(|phase| winit_events((0.0, 0.0), 0.0, 0.0, phase))
            .filter_map(|event| tracker.apply_winit(&event, 1.0, Some(CURSOR)))
            .collect();
        assert!(
            matches!(
                out[..],
                [
                    GestureEvent::PinchStarted { .. },
                    GestureEvent::PinchCancelled { .. }
                ]
            ),
            "{out:?}"
        );
    }

    /// A reminder, not a check of this crate: see the module's documentation.
    /// The lock file is not in the published crate, and the test passes there.
    #[test]
    fn the_source_goes_when_winit_has_the_pinch() {
        let lock = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock");
        let Ok(lock) = std::fs::read_to_string(lock) else {
            return;
        };
        let version = lock
            .split("[[package]]")
            .find(|package| package.contains("\nname = \"winit\"\n"))
            .and_then(|package| package.split("version = \"").nth(1)?.split('"').next())
            .expect("winit is in the lock file");
        assert!(
            version.starts_with("0.30."),
            "winit {version} may send a touchpad pinch on Wayland itself. Follow \"When winit \
             sends it\" in crates/teksilo-platform/src/touchpad_pinch.rs, and check its units \
             against `apply_winit` first: they were read in 0.31.0-beta.5"
        );
    }
}
