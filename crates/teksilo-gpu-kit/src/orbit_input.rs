// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::{Point, Rect, Size, Vec2};
use teksilo_core::access_objects::AccessObjects;
use teksilo_core::event::{EventResponse, Key, Modifiers, PointerButton, ScrollDelta, WidgetEvent};
use teksilo_core::gesture::{DragPhase, PinchPhase};
use teksilo_core::signal::Signal;
use teksilo_core::widget::EventContext;
use teksilo_core::widget_builder::{WidgetBuilder, WidgetWithHandlers};
use teksilo_core::{LongPressRole, TouchAction};
use teksilo_gpu::{GpuView, GpuViewHandle};

use crate::orbit::Orbit;

/// How much nearer one line of the wheel or one press of a key comes.
pub(crate) const NOTCH: f64 = 1.15;
/// One line of the wheel, in logical points.
pub(crate) const LINE: f32 = 40.0;
/// How far one press of an arrow turns, as a drag in logical points.
const TURN: f32 = 15.0;

type Under = Rc<dyn Fn(Point, Size) -> Option<[f64; 3]>>;
type Enter = Rc<dyn Fn() -> Option<u64>>;

/// What the drag under way does.
#[derive(Clone, Copy, Default)]
enum Drag {
    #[default]
    Nothing,
    Turn,
    Sideways,
}

/// What the pointer and the keyboard do to an [`Orbit`]:
///
/// - a drag turns it, a drag with another button than the primary one moves it
///   sideways, and neither stops at the edge of the screen;
/// - the wheel zooms at the pointer, and two fingers zoom and move;
/// - the arrows turn it, `+` and `-` zoom;
/// - a click of the right button and a long press are left to the view's
///   context menu, if it has one.
///
/// It writes the camera's signal when the camera changes and asks for no
/// picture: give the signal to the view's `redraw_on`.
#[derive(Clone)]
pub struct OrbitInput {
    camera: Signal<Orbit>,
    view: GpuViewHandle,
    under: Option<Under>,
    objects: Option<(AccessObjects, Enter)>,
    drag: Rc<Cell<Drag>>,
    /// The middle of the two fingers, while there are two.
    middle: Rc<Cell<Option<Point>>>,
}

impl std::fmt::Debug for OrbitInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrbitInput").finish_non_exhaustive()
    }
}

impl OrbitInput {
    /// For the camera `view` is drawn with.
    pub fn new(camera: &Signal<Orbit>, view: &GpuViewHandle) -> Self {
        Self {
            camera: camera.clone(),
            view: view.clone(),
            under: None,
            objects: None,
            drag: Rc::default(),
            middle: Rc::default(),
        }
    }

    /// Zoom towards what `under` finds at a point of the view, so that the eye
    /// never goes through it. Without it, or where it finds nothing, the zoom
    /// is towards a point as far as the camera's target.
    pub fn zoom_to(self, under: impl Fn(Point, Size) -> Option<[f64; 3]> + 'static) -> Self {
        Self {
            under: Some(Rc::new(under)),
            ..self
        }
    }

    /// Let the keyboard go into the picture: Enter goes to the object whose key
    /// `enter` gives, the keys of
    /// [`handle_key`](AccessObjects::handle_key) then travel among the
    /// objects, and Escape comes back to the camera, as does leaving the view.
    pub fn objects(
        self,
        objects: &AccessObjects,
        enter: impl Fn() -> Option<u64> + 'static,
    ) -> Self {
        Self {
            objects: Some((objects.clone(), Rc::new(enter))),
            ..self
        }
    }

    /// Attach it all to the view, which takes the focus.
    ///
    /// A widget has one handler of each kind, and this sets `on_drag`,
    /// `on_scroll`, `on_pinch`, `on_key` and `on_focus`. To take more keys, set
    /// `on_key` again after this, and give [`key`](Self::key) those you leave.
    pub fn attach(&self, view: GpuView) -> WidgetWithHandlers<GpuView> {
        let [drag, wheel, pinch, key, focus] = std::array::from_fn(|_| self.clone());
        let view = view
            .focusable(true)
            .touch_action(TouchAction::PINCH_ZOOM)
            .long_press_role(LongPressRole::ContextMenu)
            .context_menu_on_release()
            .endless_drag()
            .on_drag(move |phase, _| drag.drag(phase))
            .on_scroll(move |event, ctx| wheel.wheel(event, ctx))
            .on_pinch(move |phase, _| pinch.pinch(phase))
            .on_key(move |event, ctx| key.key(event, ctx))
            .on_focus(move |gained, ctx| focus.focus(gained, ctx));
        match &self.objects {
            Some((objects, _)) => view.access_objects(objects),
            None => view,
        }
    }

    /// What `on_key` does.
    pub fn key(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return EventResponse::Ignored;
        };
        if let Some((objects, enter)) = &self.objects {
            let current = objects.current();
            match (key, current.get()) {
                (Key::Enter, None) => {
                    current.set(enter());
                    return EventResponse::Handled;
                }
                (Key::Escape, Some(_)) => {
                    current.set(None);
                    return EventResponse::Handled;
                }
                (_, Some(_)) if objects.handle_key(event, ctx) => return EventResponse::Handled,
                _ => {}
            }
        }
        self.camera_key(*key, *modifiers)
    }

    fn camera_key(&self, key: Key, modifiers: Modifiers) -> EventResponse {
        if modifiers.ctrl() || modifiers.alt() || modifiers.super_key() {
            return EventResponse::Ignored;
        }
        let turn = |x, y| self.change(|camera| camera.orbit(Vec2::new(x, y)));
        let middle = middle(self.size());
        match key {
            Key::ArrowLeft => turn(-TURN, 0.0),
            Key::ArrowRight => turn(TURN, 0.0),
            Key::ArrowUp => turn(0.0, -TURN),
            Key::ArrowDown => turn(0.0, TURN),
            Key::Character('+' | '=') => self.zoom(NOTCH, middle),
            Key::Character('-') => self.zoom(1.0 / NOTCH, middle),
            _ => return EventResponse::Ignored,
        }
        EventResponse::Handled
    }

    fn focus(&self, gained: bool, ctx: &mut EventContext) {
        if let Some((objects, _)) = &self.objects
            && !gained
            && !ctx.focus_lost_to_own_menu()
        {
            objects.current().set(None);
        }
    }

    fn drag(&self, phase: DragPhase) {
        match phase {
            // The first of two fingers may travel enough to start one.
            DragPhase::Started { .. } if self.middle.get().is_some() => {}
            DragPhase::Started { button, .. } => self.drag.set(match button {
                PointerButton::Primary => Drag::Turn,
                _ => Drag::Sideways,
            }),
            DragPhase::Moved { delta, .. } => match self.drag.get() {
                Drag::Nothing => {}
                Drag::Turn => self.change(|camera| camera.orbit(delta)),
                Drag::Sideways => {
                    let size = self.size();
                    self.change(|camera| camera.pan(delta, size));
                }
            },
            _ => self.drag.set(Drag::Nothing),
        }
    }

    fn pinch(&self, phase: PinchPhase) {
        match phase {
            PinchPhase::Started { center, .. } => {
                // And the finger that stays after the other turns nothing.
                self.drag.set(Drag::Nothing);
                self.middle.set(Some(center));
            }
            PinchPhase::Changed { center, scale, .. } => {
                let before = self.middle.replace(Some(center)).unwrap_or(center);
                let moved = Vec2::new(center.x - before.x, center.y - before.y);
                let size = self.size();
                self.change(|camera| camera.pan(moved, size));
                self.zoom(f64::from(scale), center);
            }
            _ => self.middle.set(None),
        }
    }

    fn wheel(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::Scroll {
            delta,
            window_position,
            ..
        } = event
        else {
            return EventResponse::Ignored;
        };
        let lines = match delta {
            ScrollDelta::Lines { y, .. } => *y,
            ScrollDelta::Pixels { y, .. } => y / LINE,
        };
        let at = under_the_pointer(*window_position, self.size(), ctx);
        self.zoom(NOTCH.powf(f64::from(-lines)), at);
        EventResponse::Handled
    }

    fn size(&self) -> Size {
        size_of(&self.view)
    }

    fn zoom(&self, factor: f64, at: Point) {
        let size = self.size();
        let under = self.under.as_ref().and_then(|under| under(at, size));
        self.change(|camera| {
            let point = under.unwrap_or_else(|| camera.facing_target(at, size));
            camera.zoom(factor, point);
        });
    }

    fn change(&self, change: impl FnOnce(&mut Orbit)) {
        let before = self.camera.get();
        let mut camera = before;
        change(&mut camera);
        if camera != before {
            self.camera.set(camera);
        }
    }
}

/// Of a view, in logical points, and of one that was not laid out yet.
pub(crate) fn size_of(view: &GpuViewHandle) -> Size {
    let size = view.size();
    Size::new(size.width.max(1.0), size.height.max(1.0))
}

pub(crate) fn middle(size: Size) -> Point {
    Point::new(size.width * 0.5, size.height * 0.5)
}

/// Where in a view of `size` an `on_scroll` happens.
pub(crate) fn under_the_pointer(
    window_position: Option<Point>,
    size: Size,
    ctx: &mut EventContext,
) -> Point {
    // A wheel says no position, since it goes to what the pointer is over; a
    // touch scroll says one. During a drag the pointer may be out of the view.
    window_position
        .or_else(|| ctx.tree_pointer_position())
        .and_then(|at| ctx.to_local(at))
        .filter(|at| Rect::new(0.0, 0.0, size.width, size.height).contains(*at))
        .unwrap_or(middle(size))
}
