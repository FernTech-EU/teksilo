// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The camera under a mouse, a finger, a pen, two fingers and the keyboard.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use teksilo_canvas::{Point, SizeProposal, Vec2};
use teksilo_core::access_objects::{AccessObject, AccessObjects};
use teksilo_core::accesskit::Role;
use teksilo_core::event::{Key, Modifiers, PointerButton, ScrollDelta, WidgetEvent};
use teksilo_core::presets::intui;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, Widget};
use teksilo_core::widget_builder::WidgetBuilder;
use teksilo_core::{BuildContext, LayoutResponse, WidgetId};
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, GpuViewHandle, Next};
use teksilo_gpu_kit::testing::Window;
use teksilo_gpu_kit::{Flight, Orbit, OrbitInput};

const SIZE: (u32, u32) = (400, 300);
const MIDDLE: Point = Point { x: 200.0, y: 150.0 };

struct Nothing;

impl GpuRenderer for Nothing {
    type Resources = ();

    fn setup(&mut self, _: &GpuSetup<'_>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn render(&mut self, (): &mut (), _: &mut GpuFrame<'_>) -> Next {
        Next::Idle
    }
}

/// A view whose camera the input moves, and what is under the pointer.
struct Content {
    camera: Signal<Orbit>,
    under: Option<[f64; 3]>,
    objects: Option<AccessObjects>,
    flight: Rc<RefCell<Option<Flight>>>,
    view: Option<GpuViewHandle>,
    root: Vec<WidgetId>,
}

impl std::fmt::Debug for Content {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Content")
    }
}

impl Widget for Content {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        *self.flight.borrow_mut() = Some(Flight::new(&self.camera, ctx));
        let view = GpuView::new(Nothing).label("test").redraw_on(&self.camera);
        let handle = view.handle();
        let mut input = OrbitInput::new(&self.camera, &handle);
        if let Some(point) = self.under {
            input = input.zoom_to(move |_, _| Some(point));
        }
        if let Some(objects) = &self.objects {
            input = input.objects(objects, || Some(2));
        }
        self.view = Some(handle);
        let view = input.attach(view);
        // A second stop, for the focus to go to.
        let other = GpuView::new(Nothing).label("other").focusable(true);
        self.root = vec![ctx.add(view), ctx.add(other)];
        self.root.clone()
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _: SizeProposal,
        children: &mut [teksilo_core::WidgetPlacement],
        _: &LayoutContext,
    ) {
        for (child, height) in children.iter_mut().zip([bounds.height, 0.0]) {
            child.origin = Point::new(bounds.x, bounds.y);
            child.size = teksilo_canvas::Size::new(bounds.width, height);
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root.clone()
    }
}

struct Played {
    window: Window,
    camera: Signal<Orbit>,
    flight: Flight,
}

fn open(under: Option<[f64; 3]>, objects: Option<AccessObjects>) -> Played {
    let camera = Signal::new(start());
    let flight = Rc::default();
    let content = Content {
        camera: camera.clone(),
        under,
        objects,
        flight: Rc::clone(&flight),
        view: None,
        root: Vec::new(),
    };
    let window = Window::without_gpu(content, intui::light(), SIZE);
    let flight = flight.take().expect("built");
    Played {
        window,
        camera,
        flight,
    }
}

fn start() -> Orbit {
    Orbit::new([0.0; 3], 500.0).range(40.0..=4000.0)
}

impl Played {
    /// What the last gesture did, and back to the start.
    fn taken(&mut self) -> Orbit {
        self.window.frame();
        self.window.tree.assert_no_leaked_pointer_state();
        let camera = self.camera.get();
        self.camera.set(start());
        // Not the next tap of the last one.
        self.window.tree.advance_time(Duration::from_secs(1));
        self.window.frame();
        camera
    }

    fn mouse(&mut self, button: PointerButton) -> Orbit {
        let tree = &mut self.window.tree;
        tree.pointer_down_button(MIDDLE, button);
        for x in [20.0, 40.0, 60.0] {
            tree.pointer_move(Point::new(MIDDLE.x + x, MIDDLE.y));
        }
        tree.pointer_up_button(Point::new(MIDDLE.x + 60.0, MIDDLE.y), button);
        self.taken()
    }

    fn press(&mut self, key: Key) -> Orbit {
        self.window.tree.press_key(key, Modifiers::NONE);
        self.window.frame();
        self.camera.get()
    }
}

fn turned(camera: &Orbit) -> bool {
    camera.target == start().target
        && camera.distance == start().distance
        && camera.yaw < start().yaw
        && camera.pitch == start().pitch
}

#[test]
fn a_drag_turns_with_a_mouse_a_finger_and_a_pen() {
    let mut played = open(None, None);
    let camera = played.mouse(PointerButton::Primary);
    assert!(turned(&camera), "the mouse: {camera:?}");

    let to = Point::new(MIDDLE.x + 60.0, MIDDLE.y);
    played.window.tree.touch_drag(MIDDLE, to, 6);
    let camera = played.taken();
    assert!(turned(&camera), "a finger: {camera:?}");

    let tree = &mut played.window.tree;
    tree.pen_down(MIDDLE, 0.5, (0.0, 0.0));
    for x in [20.0, 40.0, 60.0] {
        tree.pen_move(Point::new(MIDDLE.x + x, MIDDLE.y), 0.5, (0.0, 0.0));
    }
    tree.pen_up(to, 0.0, (0.0, 0.0));
    let camera = played.taken();
    assert!(turned(&camera), "a pen: {camera:?}");
}

#[test]
fn another_button_moves_it_sideways() {
    let mut played = open(None, None);
    for button in [PointerButton::Secondary, PointerButton::Middle] {
        let camera = played.mouse(button);
        assert!(camera.target != start().target, "{button:?}");
        assert_eq!((camera.yaw, camera.pitch), (start().yaw, start().pitch));
    }
    // The next one turns again.
    assert!(turned(&played.mouse(PointerButton::Primary)));
}

#[test]
fn two_fingers_zoom_at_their_middle_and_move_with_it() {
    let mut played = open(None, None);
    let spread = |x: f32, half: f32| {
        [
            Point::new(x - half, MIDDLE.y),
            Point::new(x + half, MIDDLE.y),
        ]
    };
    let [a0, b0] = spread(MIDDLE.x, 30.0);
    let [a1, b1] = spread(MIDDLE.x, 90.0);
    played.window.tree.pinch(a0, b0, a1, b1, 8);
    let camera = played.taken();
    assert!(camera.distance < start().distance * 0.7, "{camera:?}");
    assert_eq!((camera.yaw, camera.pitch), (start().yaw, start().pitch));
    let moved = camera.target.iter().map(|v| v.abs()).sum::<f64>();
    assert!(moved < 1.0, "it stays in the middle: {camera:?}");

    let [a1, b1] = spread(MIDDLE.x + 60.0, 30.0);
    played.window.tree.pinch(a0, b0, a1, b1, 8);
    let camera = played.taken();
    assert!((camera.distance / start().distance - 1.0).abs() < 0.05);
    let size = teksilo_canvas::Size::new(400.0, 300.0);
    let at = camera.project(start().target, size).unwrap();
    assert!((30.0..=62.0).contains(&(at.x - MIDDLE.x)), "{at:?}");
}

/// A finger that was turning the camera stops turning it when a second one
/// comes, and until it is pressed again.
#[test]
fn a_second_finger_ends_the_turn() {
    let mut played = open(None, None);
    let at = |x: f32| Point::new(x, MIDDLE.y);
    let tree = &mut played.window.tree;
    let [a, b] = [tree.new_contact(), tree.new_contact()];
    tree.touch_down(a, at(100.0));
    tree.touch_move(a, at(130.0));
    tree.touch_move(a, at(150.0));
    let turned = played.camera.get();
    assert!(turned.yaw != start().yaw);
    tree.touch_down(b, at(250.0));
    for step in 1..=5 {
        tree.touch_move(a, at(150.0 - 10.0 * step as f32));
        tree.touch_move(b, at(250.0 + 10.0 * step as f32));
    }
    assert!(played.camera.get().distance < turned.distance * 0.7);
    tree.touch_up(b, at(300.0));
    tree.touch_move(a, at(60.0));
    tree.touch_up(a, at(60.0));
    assert_eq!(played.taken().yaw, turned.yaw);
}

#[test]
fn the_wheel_zooms_at_the_pointer_and_stops_before_what_is_there() {
    let size = teksilo_canvas::Size::new(400.0, 300.0);
    let at = Point::new(320.0, 90.0);
    let point = start().facing_target(at, size);
    for under in [None, Some(point)] {
        let mut played = open(under, None);
        played
            .window
            .tree
            .dispatch_event(WidgetEvent::pointer_move(at));
        for _ in 0..30 {
            let wheel = ScrollDelta::Lines { x: 0.0, y: -3.0 };
            let wheel = WidgetEvent::scroll(wheel, Modifiers::NONE);
            played.window.tree.dispatch_event(wheel);
        }
        let camera = played.taken();
        assert_eq!(camera.distance, 40.0);
        if under.is_some() {
            let seen = camera.project(point, size).unwrap();
            assert!((seen.x - at.x).hypot(seen.y - at.y) < 0.1, "{seen:?}");
        }
    }
}

#[test]
fn the_keys_turn_and_zoom_and_leave_the_shortcuts_alone() {
    let mut played = open(None, None);
    played.press(Key::Tab);
    assert!(turned(&{
        played.press(Key::ArrowRight);
        played.taken()
    }));
    assert!(played.press(Key::Character('+')).distance < 500.0);
    played.press(Key::Character('-'));
    assert!((played.press(Key::Character('-')).distance - 575.0).abs() < 0.01);
    let before = played.camera.get();
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::SUPER] {
        played.window.tree.press_key(Key::ArrowLeft, modifiers);
        assert!(played.camera.get() == before, "{modifiers:?}");
    }
}

#[test]
fn enter_goes_to_the_objects_and_escape_or_leaving_comes_back() {
    let objects = AccessObjects::new(|_| {
        let bounds = |i: f32| teksilo_canvas::Rect::new(50.0 * i, 100.0, 40.0, 40.0);
        let object =
            |i: u64| AccessObject::new(i, Role::Button, format!("{i}")).bounds(bounds(i as f32));
        (1..4).map(object).collect()
    });
    let mut played = open(None, Some(objects.clone()));
    let current = objects.current();
    played.press(Key::Tab);
    played.press(Key::Enter);
    assert_eq!(current.get(), Some(2));
    let camera = played.press(Key::ArrowRight);
    assert_eq!(current.get(), Some(3));
    assert!(camera == start(), "the arrows travel");
    played.press(Key::Escape);
    assert_eq!(current.get(), None);
    assert!(played.press(Key::ArrowRight) != start(), "and turn again");
    played.press(Key::Enter);
    played.press(Key::Tab);
    assert_eq!(current.get(), None, "the focus is elsewhere");
}

#[test]
fn a_flight_arrives_and_leaves_the_camera_to_who_takes_it() {
    let mut played = open(None, None);
    let mut to = start();
    (to.yaw, to.distance) = (1.0, 100.0);
    played.flight.to(to);
    played.window.tree.advance_time(Duration::from_millis(50));
    let on_the_way = played.camera.get();
    assert!(on_the_way != start() && on_the_way != to, "{on_the_way:?}");
    played.window.settle();
    assert_eq!(played.camera.get(), to);

    played.flight.to(start());
    played.window.tree.advance_time(Duration::from_millis(50));
    let mut taken = played.camera.get();
    taken.pan(
        Vec2::new(10.0, 0.0),
        teksilo_canvas::Size::new(400.0, 300.0),
    );
    played.camera.set(taken);
    played.window.settle();
    assert_eq!(played.camera.get(), taken, "nothing pulls it away");

    // And there is a next one.
    played.flight.to(to);
    played.window.settle();
    assert_eq!(played.camera.get(), to);
}
