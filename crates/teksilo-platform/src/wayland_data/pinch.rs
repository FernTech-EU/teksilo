// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The touchpad's pinch (`zwp_pointer_gesture_pinch_v1`), posted to the window
//! it begins over. See [`crate::touchpad_pinch`].
//!
//! The gesture object belongs to the hub's own `wl_pointer`: it is made when
//! the seat announces a pointer and destroyed just before that pointer goes. A
//! compositor without the protocol has no manager to make it from, and then
//! none of this does anything.

use std::collections::HashMap;
use std::sync::Arc;

use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use teksilo_canvas::Point;
use teksilo_core::AppEventPoster;
use teksilo_core::raw_handle::ParentHandle;
use teksilo_core::window::TeksiloWindowId;
use wayland_client::globals::GlobalList;
use wayland_client::protocol::wl_pointer::WlPointer;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::wp::pointer_gestures::zv1::client::zwp_pointer_gesture_pinch_v1::{
    Event as PinchEvent, ZwpPointerGesturePinchV1,
};
use wayland_protocols::wp::pointer_gestures::zv1::client::zwp_pointer_gestures_v1::ZwpPointerGesturesV1;

use super::{HubState, WaylandDataHub};
use crate::touchpad_pinch::{TouchpadPinch, TouchpadPinchPayload};

/// The pinch's part of the hub's state.
pub(crate) struct PinchState {
    /// `None`: the compositor reports no gestures.
    manager: Option<ZwpPointerGesturesV1>,
    gesture: Option<ZwpPointerGesturePinchV1>,
    /// Where our pointer last was, on the surface it is over: `begin` names the
    /// surface and not the place.
    pointer: Option<Point>,
    routes: Routes,
}

impl PinchState {
    /// Bind the gesture manager, when the compositor has one.
    pub(super) fn bind(globals: &GlobalList, qh: &QueueHandle<HubState>) -> Self {
        Self {
            manager: globals.bind(qh, 1..=3, ()).ok(),
            gesture: None,
            pointer: None,
            routes: Routes::default(),
        }
    }

    pub(super) fn supported(&self) -> bool {
        self.manager.is_some()
    }

    /// The seat has a pointer, and `pointer` is ours on it.
    pub(super) fn pointer_gained(&mut self, pointer: &WlPointer, qh: &QueueHandle<HubState>) {
        self.gesture = self
            .manager
            .as_ref()
            .map(|manager| manager.get_pinch_gesture(pointer, qh, ()));
    }

    /// The pointer entered a surface, or moved on it, to `x`, `y`.
    pub(super) fn pointer_at(&mut self, x: f64, y: f64) {
        self.pointer = Some(Point::new(x as f32, y as f32));
    }

    /// The seat's pointer goes away. No event follows on a gesture object that
    /// is destroyed, so a pinch under way ends here.
    pub(super) fn pointer_lost(&mut self) {
        if let Some(gesture) = self.gesture.take() {
            gesture.destroy();
        }
        self.pointer = None;
        self.routes.end(true);
    }

    /// A pinch of `fingers` begins over `surface`.
    ///
    /// Two fingers, as on macOS and in winit 0.31. A pinch of more is dropped to
    /// its end, as one over a surface that is no window's.
    fn begin(&mut self, surface: u32, fingers: u32) {
        let over = self.pointer.filter(|_| fingers == 2);
        self.routes.begin(over.map(|at| (surface, at)));
    }
}

/// Where a window's pinches are posted.
#[derive(Clone)]
struct Route {
    window_id: TeksiloWindowId,
    poster: Arc<dyn AppEventPoster>,
}

impl Route {
    fn post(&self, event: TouchpadPinch) {
        self.poster.post_external(Box::new(TouchpadPinchPayload {
            window_id_owner: self.window_id,
            event,
        }));
    }
}

/// The windows by the protocol id of their surface, and the one being pinched.
#[derive(Default)]
struct Routes {
    windows: HashMap<u32, Route>,
    /// The window the pinch under way began over. Only `begin` names a surface.
    active: Option<Route>,
}

impl Routes {
    fn add(&mut self, surface: u32, route: Route) {
        self.windows.insert(surface, route);
    }

    /// Forget `window_id`. Its surface's id may already be another window's:
    /// Wayland reuses them.
    fn remove(&mut self, surface: u32, window_id: TeksiloWindowId) {
        if self
            .windows
            .get(&surface)
            .is_some_and(|route| route.window_id == window_id)
        {
            self.windows.remove(&surface);
        }
        if self
            .active
            .as_ref()
            .is_some_and(|route| route.window_id == window_id)
        {
            self.active = None;
        }
    }

    /// A pinch begins over a surface, at a place on it, or is one to ignore.
    fn begin(&mut self, over: Option<(u32, Point)>) {
        // One that never ended, which the protocol does not allow.
        self.end(true);
        let Some((surface, at)) = over else {
            return;
        };
        self.active = self.windows.get(&surface).cloned();
        self.post(TouchpadPinch::Begin { at });
    }

    fn end(&mut self, cancelled: bool) {
        self.post(TouchpadPinch::End { cancelled });
        self.active = None;
    }

    fn post(&self, event: TouchpadPinch) {
        if let Some(route) = &self.active {
            route.post(event);
        }
    }
}

/// A window's place on the hub. Dropping it takes the window off.
pub(crate) struct PinchRoute {
    hub: Arc<WaylandDataHub>,
    surface: u32,
    window_id: TeksiloWindowId,
}

impl std::fmt::Debug for PinchRoute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PinchRoute")
            .field("window_id", &self.window_id)
            .finish_non_exhaustive()
    }
}

impl Drop for PinchRoute {
    fn drop(&mut self) {
        let (surface, window_id) = (self.surface, self.window_id);
        // An error is a connection that is gone, and its pinches with it.
        let _ = self
            .hub
            .with_state(|state| state.pinch.routes.remove(surface, window_id));
    }
}

/// Post the pinches over the window behind `parent` to `poster`. `None` off
/// Wayland, or when the compositor reports no gestures.
pub(crate) fn attach(
    parent: &ParentHandle,
    window_id: TeksiloWindowId,
    poster: Arc<dyn AppEventPoster>,
) -> Option<PinchRoute> {
    let RawDisplayHandle::Wayland(display) = parent.raw_display_handle() else {
        return None;
    };
    let RawWindowHandle::Wayland(window) = parent.raw_window_handle() else {
        return None;
    };
    let hub = WaylandDataHub::serving(display.display.as_ptr()).ok()?;
    let surface = hub
        .with_state(|state| {
            if !state.pinch.supported() {
                return None;
            }
            let surface = state.surface(window)?.id().protocol_id();
            state.pinch.routes.add(surface, Route { window_id, poster });
            Some(surface)
        })
        .ok()??;
    Some(PinchRoute {
        hub,
        surface,
        window_id,
    })
}

impl Dispatch<ZwpPointerGesturesV1, ()> for HubState {
    fn event(
        _: &mut Self,
        _: &ZwpPointerGesturesV1,
        _: <ZwpPointerGesturesV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpPointerGesturePinchV1, ()> for HubState {
    fn event(
        state: &mut Self,
        _: &ZwpPointerGesturePinchV1,
        event: PinchEvent,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let pinch = &mut state.pinch;
        match event {
            PinchEvent::Begin {
                surface, fingers, ..
            } => pinch.begin(surface.id().protocol_id(), fingers),
            PinchEvent::Update {
                dx,
                dy,
                scale,
                rotation,
                ..
            } => pinch.routes.post(TouchpadPinch::Update {
                dx,
                dy,
                scale,
                rotation,
            }),
            PinchEvent::End { cancelled, .. } => pinch.routes.end(cancelled != 0),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::sync::Mutex;

    use teksilo_core::event_source::SubscriptionId;

    use super::*;

    #[derive(Default)]
    struct Posted(Mutex<Vec<(u64, TouchpadPinch)>>);

    impl AppEventPoster for Posted {
        fn post_subscription_event(&self, _: SubscriptionId, _: Box<dyn Any + Send>) {}
        fn post_external(&self, payload: Box<dyn Any + Send>) {
            let payload = payload
                .downcast::<TouchpadPinchPayload>()
                .expect("a pinch and nothing else");
            self.0
                .lock()
                .unwrap()
                .push((payload.window_id_owner.raw(), payload.event));
        }
    }

    impl Posted {
        fn take(&self) -> Vec<(u64, TouchpadPinch)> {
            std::mem::take(&mut self.0.lock().unwrap())
        }
    }

    const AT: Point = Point { x: 30.0, y: 40.0 };
    const BEGIN: TouchpadPinch = TouchpadPinch::Begin { at: AT };
    const MOVED: TouchpadPinch = TouchpadPinch::Update {
        dx: 1.0,
        dy: 2.0,
        scale: 1.5,
        rotation: 3.0,
    };
    const ENDED: TouchpadPinch = TouchpadPinch::End { cancelled: false };
    const CANCELLED: TouchpadPinch = TouchpadPinch::End { cancelled: true };

    /// Window 1 on surface 10, window 2 on surface 20.
    fn two_windows() -> (Routes, Arc<Posted>) {
        let posted = Arc::new(Posted::default());
        let mut routes = Routes::default();
        for window in [1, 2] {
            routes.add(
                window * 10,
                Route {
                    window_id: TeksiloWindowId::new(window.into()),
                    poster: posted.clone(),
                },
            );
        }
        (routes, posted)
    }

    #[test]
    fn each_window_gets_its_own_pinch_and_all_of_it() {
        let (mut routes, posted) = two_windows();
        for (surface, window) in [(20, 2), (10, 1)] {
            routes.begin(Some((surface, AT)));
            routes.post(MOVED);
            routes.end(false);
            assert_eq!(
                posted.take(),
                [(window, BEGIN), (window, MOVED), (window, ENDED)]
            );
        }
    }

    /// A surface that is no window's (another toolkit's in this process) has its
    /// pinch ignored to the end, not given to the window pinched before.
    #[test]
    fn a_pinch_over_an_unknown_surface_goes_nowhere() {
        let (mut routes, posted) = two_windows();
        routes.begin(Some((10, AT)));
        routes.end(false);
        posted.take();
        for ignored in [Some((99, AT)), None] {
            routes.begin(ignored);
            routes.post(MOVED);
            routes.end(false);
        }
        assert_eq!(posted.take(), []);
    }

    /// At the last place the compositor put the pointer, and only with two
    /// fingers.
    #[test]
    fn a_pinch_begins_where_the_pointer_is() {
        let (routes, posted) = two_windows();
        let mut state = PinchState {
            manager: None,
            gesture: None,
            pointer: None,
            routes,
        };
        state.begin(10, 2);
        assert_eq!(posted.take(), [], "over nowhere");
        state.pointer_at(1.0, 2.0);
        state.pointer_at(30.0, 40.0);
        state.begin(10, 3);
        state.routes.post(MOVED);
        assert_eq!(posted.take(), [], "three fingers");
        state.begin(10, 2);
        assert_eq!(posted.take(), [(1, BEGIN)]);
    }

    #[test]
    fn a_pinch_that_loses_its_pointer_is_cancelled_once() {
        let (mut routes, posted) = two_windows();
        let mut state = PinchState {
            manager: None,
            gesture: None,
            pointer: None,
            routes: {
                routes.begin(Some((10, AT)));
                routes
            },
        };
        state.pointer_lost();
        state.pointer_lost();
        assert_eq!(posted.take(), [(1, BEGIN), (1, CANCELLED)]);
    }

    #[test]
    fn a_pinch_that_never_ended_is_cancelled_by_the_next() {
        let (mut routes, posted) = two_windows();
        routes.begin(Some((10, AT)));
        routes.begin(Some((20, AT)));
        assert_eq!(posted.take(), [(1, BEGIN), (1, CANCELLED), (2, BEGIN)]);
    }

    #[test]
    fn a_closed_window_is_sent_nothing_more() {
        let (mut routes, posted) = two_windows();
        routes.begin(Some((10, AT)));
        routes.remove(10, TeksiloWindowId::new(1));
        posted.take();
        routes.post(MOVED);
        routes.end(false);
        routes.begin(Some((10, AT)));
        assert_eq!(posted.take(), []);
    }

    /// The id of a closed window's surface is given to the next one, which may
    /// attach before the first lets go.
    #[test]
    fn a_closing_window_leaves_the_one_that_took_its_surface_id() {
        let (mut routes, posted) = two_windows();
        let next = Route {
            window_id: TeksiloWindowId::new(3),
            poster: posted.clone(),
        };
        routes.add(10, next);
        routes.remove(10, TeksiloWindowId::new(1));
        routes.begin(Some((10, AT)));
        assert_eq!(posted.take(), [(3, BEGIN)]);
    }
}
