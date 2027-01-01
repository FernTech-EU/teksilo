// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::{Point, Size};
use teksilo_core::PanAxes;
use teksilo_core::event::{EventResponse, Key, Modifiers, ScrollDelta, WidgetEvent};
use teksilo_core::gesture::{DragPhase, PinchPhase};
use teksilo_core::signal::Signal;
use teksilo_core::widget::EventContext;
use teksilo_core::widget_builder::{WidgetBuilder, WidgetWithHandlers};
use teksilo_gpu::{GpuView, GpuViewHandle};

use crate::orbit_input::{LINE, NOTCH, middle, size_of, under_the_pointer};
use crate::view::Camera;

/// A camera that looks straight at a plane, for [`PanZoomInput`]:
/// [`PanZoom`](crate::PanZoom), two [`Axis`](crate::Axis), or one of the
/// application's own.
pub trait Plane: Camera + Copy + PartialEq + 'static {
    /// The position of the plane at a point of the view.
    fn point(&self, at: Point) -> [f64; 2];

    /// Scroll until `point` is at `at`, or as near as the camera's limits let
    /// it. `size` is the view's, in logical points.
    fn bring(&mut self, point: [f64; 2], at: Point, size: Size);

    /// Come `factor` times nearer to what is at `at`, which stays there.
    fn zoom(&mut self, factor: f64, at: Point, size: Size);
}

/// What the pointer and the keyboard do to a camera that looks at a [`Plane`]:
///
/// - a drag moves the picture, with any button; a finger does too, and the
///   picture goes on for a while once it is lifted;
/// - the wheel scrolls, sideways with Shift, and with Ctrl zooms at the pointer;
///   two fingers zoom and move;
/// - the arrows with Ctrl, or Command on macOS, scroll by an eighth of the view;
///   `+` and `-` zoom;
/// - a click of the right button and a long press are left to the view's context
///   menu, if it has one.
///
/// It writes the camera's signal when the camera changes and asks for no
/// picture: give the signal to the view's `redraw_on`.
pub struct PanZoomInput<C: 'static> {
    camera: Signal<C>,
    view: GpuViewHandle,
    /// What the drag under way holds.
    held: Rc<Cell<Option<[f64; 2]>>>,
    /// What is between the two fingers, while there are two.
    pinched: Rc<Cell<Option<[f64; 2]>>>,
}

impl<C> Clone for PanZoomInput<C> {
    fn clone(&self) -> Self {
        Self {
            camera: self.camera.clone(),
            view: self.view.clone(),
            held: self.held.clone(),
            pinched: self.pinched.clone(),
        }
    }
}

impl<C> std::fmt::Debug for PanZoomInput<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PanZoomInput").finish_non_exhaustive()
    }
}

impl<C: Plane> PanZoomInput<C> {
    /// For the camera `view` is drawn with.
    pub fn new(camera: &Signal<C>, view: &GpuViewHandle) -> Self {
        Self {
            camera: camera.clone(),
            view: view.clone(),
            held: Rc::default(),
            pinched: Rc::default(),
        }
    }

    /// Attach it all to the view, which takes the focus.
    ///
    /// A widget has one handler of each kind, and this sets `on_drag`,
    /// `on_scroll`, `on_pinch` and `on_key`. Where a drag or a key does
    /// something else too, set that handler again after this, and give
    /// [`drag`](Self::drag) and [`key`](Self::key) what you leave.
    pub fn attach(&self, view: GpuView) -> WidgetWithHandlers<GpuView> {
        let [drag, wheel, pinch, key] = std::array::from_fn(|_| self.clone());
        view.focusable(true)
            .scroll_container(PanAxes::BOTH)
            .context_menu_on_release()
            .on_drag(move |phase, _| drag.drag(phase))
            .on_scroll(move |event, ctx| wheel.wheel(event, ctx))
            .on_pinch(move |phase, _| pinch.pinch(phase))
            .on_key(move |event, _| key.key(event))
    }

    /// What `on_drag` does.
    pub fn drag(&self, phase: DragPhase) {
        match phase {
            DragPhase::Started { position, .. } => {
                self.held.set(Some(self.camera.get().point(position)));
            }
            DragPhase::Moved { position, .. } => {
                if let Some(held) = self.held.get() {
                    self.change(|camera, size| camera.bring(held, position, size));
                }
            }
            _ => self.held.set(None),
        }
    }

    /// What `on_key` does.
    pub fn key(&self, event: &WidgetEvent) -> EventResponse {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return EventResponse::Ignored;
        };
        let (key, modifiers) = (*key, *modifiers);
        let Size { width, height } = size_of(&self.view);
        let by = match key {
            Key::ArrowLeft => Point::new(width / 8.0, 0.0),
            Key::ArrowRight => Point::new(-width / 8.0, 0.0),
            Key::ArrowUp => Point::new(0.0, height / 8.0),
            Key::ArrowDown => Point::new(0.0, -height / 8.0),
            Key::Character('+' | '=' | '-') => {
                if modifiers.ctrl() || modifiers.alt() || modifiers.super_key() {
                    return EventResponse::Ignored;
                }
                let factor = if key == Key::Character('-') {
                    1.0 / NOTCH
                } else {
                    NOTCH
                };
                self.change(|camera, size| camera.zoom(factor, middle(size), size));
                return EventResponse::Handled;
            }
            _ => return EventResponse::Ignored,
        };
        if modifiers != Modifiers::COMMAND {
            return EventResponse::Ignored;
        }
        self.scroll(by);
        EventResponse::Handled
    }

    fn wheel(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::Scroll {
            delta,
            modifiers,
            window_position,
            ..
        } = event
        else {
            return EventResponse::Ignored;
        };
        let (mut x, mut y) = match delta {
            ScrollDelta::Lines { x, y } => (x * LINE, y * LINE),
            ScrollDelta::Pixels { x, y } => (*x, *y),
        };
        if modifiers.ctrl() {
            let at = under_the_pointer(*window_position, size_of(&self.view), ctx);
            let factor = NOTCH.powf(f64::from(-y / LINE));
            self.change(|camera, size| camera.zoom(factor, at, size));
            return EventResponse::Handled;
        }
        if modifiers.shift() && x == 0.0 {
            (x, y) = (y, 0.0);
        }
        self.scroll(Point::new(-x, -y));
        EventResponse::Handled
    }

    fn pinch(&self, phase: PinchPhase) {
        match phase {
            PinchPhase::Started { center, .. } => {
                self.pinched.set(Some(self.camera.get().point(center)));
            }
            PinchPhase::Changed { center, scale, .. } => {
                let pinched = self.pinched.get();
                self.change(|camera, size| {
                    let pinched = pinched.unwrap_or_else(|| camera.point(center));
                    camera.zoom(f64::from(scale), center, size);
                    camera.bring(pinched, center, size);
                });
            }
            _ => self.pinched.set(None),
        }
    }

    /// Move the picture by this many logical points.
    fn scroll(&self, by: Point) {
        self.change(|camera, size| {
            let corner = camera.point(Point::new(0.0, 0.0));
            camera.bring(corner, by, size);
        });
    }

    fn change(&self, change: impl FnOnce(&mut C, Size)) {
        let before = self.camera.get();
        let mut camera = before;
        change(&mut camera, size_of(&self.view));
        if camera != before {
            self.camera.set(camera);
        }
    }
}
