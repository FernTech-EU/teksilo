// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The cameras that look straight at a plane, and what moves them.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use teksilo_canvas::{Point, Rect, Size, Vec2};
use teksilo_core::event::{Key, Modifiers, PointerButton, ScrollDelta, WidgetEvent};
use teksilo_core::presets::intui;
use teksilo_core::signal::Signal;
use teksilo_core::widget_builder::WidgetWithHandlers;
use teksilo_gpu::GpuView;
use teksilo_gpu_kit::testing::Window;
use teksilo_gpu_kit::{Axis, Orbit, OrbitInput, PanZoom, PanZoomInput, Plane};

use crate::support::view;

const SIZE: Size = Size {
    width: 400.0,
    height: 300.0,
};
const MIDDLE: Point = Point { x: 200.0, y: 150.0 };
/// An hour of samples.
const HOUR: f64 = 3600.0 * 48_000.0;

fn near(a: Point, b: Point) {
    assert!((a.x - b.x).hypot(a.y - b.y) < 0.01, "{a:?} {b:?}");
}

/// In the last second of the hour and down to one sample: what an `f32` cannot
/// do.
#[test]
fn zooming_an_axis_keeps_the_value_under_the_pointer() {
    let all = Axis::new(0.0..=HOUR, 48.0).closest(0.025).whole(1000.0);
    let mut axis = all;
    axis.per_point = 48.0;
    axis.start = HOUR - 48_000.0;
    let value = axis.value(737.0);
    for _ in 0..200 {
        axis.zoom(1.15, 737.0, 1000.0);
        assert!((axis.at(value) - 737.0).abs() < 0.01, "{axis:?}");
    }
    assert_eq!(axis.per_point, 0.025);
    let next = axis.at(value + 1.0) - axis.at(value);
    assert!((next - 40.0).abs() < 0.01, "one sample is {next} wide");
    for _ in 0..200 {
        axis.zoom(1.0 / 1.15, 737.0, 1000.0);
    }
    assert_eq!(axis, all, "all of it, and no further");
}

#[test]
fn an_axis_stays_within_its_limits() {
    let mut axis = Axis::new(10.0..=110.0, 0.5);
    axis.zoom(4.0, 20.0, 100.0);
    assert_eq!(axis, Axis::new(10.0..=110.0, 0.5), "it only scrolls");
    axis.bring(60.0, 0.0, 100.0);
    assert_eq!((axis.start, axis.span(100.0)), (60.0, 50.0));
    axis.bring(110.0, 0.0, 100.0);
    assert_eq!(axis.start, 60.0);
    axis.bring(10.0, 50.0, 100.0);
    assert_eq!(axis.start, 10.0);
    // All of it is smaller than the view.
    axis.start = 50.0;
    assert_eq!(axis.within(1000.0).start, 10.0);
    assert_eq!(axis.whole(1000.0).per_point, 0.5);

    let mut empty = Axis::new(10.0..=10.0, 0.5).closest(0.01);
    empty.zoom(0.25, 20.0, 100.0);
    for axis in [empty, empty.whole(100.0)] {
        assert_eq!((axis.start, axis.per_point), (10.0, 0.5));
    }
}

#[test]
fn an_axis_reveals_with_the_smallest_move() {
    let mut axis = Axis::new(0.0..=1.0e6, 10.0);
    axis.start = 10_000.0;
    let after = |from, to| {
        let mut moved = axis;
        moved.reveal(from, to, 24.0, 1000.0);
        moved
    };
    assert_eq!(after(12_000.0, 13_000.0), axis, "it already shows");
    assert_eq!(after(30_000.0, 31_000.0).at(31_000.0), 976.0);
    assert_eq!(after(5_000.0, 6_000.0).at(5_000.0), 24.0);
    // Longer than the view.
    assert_eq!(after(30_000.0, 50_000.0).at(30_000.0), 24.0);
    assert_eq!(after(5_000.0, 50_000.0), axis, "it fills the view");
}

#[test]
fn a_flat_camera_goes_from_the_plane_to_the_view_and_back() {
    let mut camera = PanZoom::default();
    (camera.zoom, camera.rotation) = (3.0, 0.5);
    camera.pan = [-3.0e7, 12.0];
    for at in [Point::new(0.0, 0.0), Point::new(390.0, 20.0)] {
        near(camera.project(camera.point(at)), at);
    }
    // A quarter of a turn is clockwise.
    camera = PanZoom::default();
    camera.rotation = std::f64::consts::FRAC_PI_2;
    near(camera.project([10.0, 0.0]), Point::new(0.0, 10.0));

    camera.pan(Vec2::new(5.0, 7.0));
    near(camera.project([10.0, 0.0]), Point::new(5.0, 17.0));
    camera.bring([10.0, 0.0], MIDDLE);
    near(camera.project([10.0, 0.0]), MIDDLE);
    let seen = camera.on_screen([0.0, 0.0], [20.0, 10.0]);
    let expected = Rect::new(190.0, 140.0, 10.0, 20.0);
    near(Point::new(seen.x, seen.y), Point::new(190.0, 140.0));
    near(
        Point::new(seen.width, seen.height),
        Point::new(expected.width, expected.height),
    );
}

#[test]
fn a_flat_camera_zooms_where_it_is_told_and_as_far_as_it_may() {
    let mut camera = PanZoom::default().range(0.5..=8.0);
    camera.rotation = 0.3;
    let at = Point::new(300.0, 40.0);
    let point = camera.point(at);
    camera.zoom(2.0, at);
    assert_eq!(camera.zoom, 2.0);
    near(camera.project(point), at);
    camera.zoom(100.0, at);
    assert_eq!(camera.zoom, 8.0);
    near(camera.project(point), at);
    camera.zoom(0.0001, at);
    assert_eq!(camera.zoom, 0.5);
    camera.zoom = 1.0;
    assert_eq!(camera.range(2.0..=3.0).zoom, 2.0);
}

#[test]
fn a_flat_camera_fits_what_it_is_given() {
    let mut camera = PanZoom::default();
    for rotation in [0.0, 0.7] {
        camera.rotation = rotation;
        let seen = camera
            .fit([100.0, 50.0], [-100.0, 450.0], SIZE)
            .on_screen([100.0, 50.0], [-100.0, 450.0]);
        near(
            Point::new(seen.x + seen.width / 2.0, seen.y + seen.height / 2.0),
            MIDDLE,
        );
        let fills = (seen.width - 400.0).abs() < 0.01 || (seen.height - 300.0).abs() < 0.01;
        assert!(fills && seen.width < 400.01 && seen.height < 300.01);
    }
    // No nearer than it may.
    let near_it = camera.range(0.5..=2.0).fit([0.0, 0.0], [1.0, 1.0], SIZE);
    assert_eq!(near_it.zoom, 2.0);
    near(near_it.project([0.5, 0.5]), MIDDLE);
    let one_point = near_it.range(0.1..=f64::INFINITY);
    let one_point = one_point.fit([7.0, 9.0], [7.0, 9.0], SIZE);
    assert_eq!(one_point.zoom, 2.0);
    near(one_point.project([7.0, 9.0]), MIDDLE);
    // And says what a turned view has in it.
    camera.rotation = std::f64::consts::FRAC_PI_2;
    let [min, max] = camera.shown(SIZE);
    near(
        Point::new(min[0] as f32, min[1] as f32),
        Point::new(0.0, -400.0),
    );
    near(
        Point::new(max[0] as f32, max[1] as f32),
        Point::new(300.0, 0.0),
    );
}

#[test]
fn an_exported_picture_has_what_the_view_shows_in_its_middle() {
    let mut camera = PanZoom::default().range(0.5..=2.0);
    camera.rotation = 0.4;
    camera.pan = [30.0, 10.0];
    let sheet = camera.framed(SIZE, Size::new(2000.0, 900.0));
    assert_eq!(sheet.zoom, 3.0);
    let corner = camera.point(Point::new(0.0, 0.0));
    near(sheet.project(corner), Point::new(400.0, 0.0));
    let corner = camera.point(Point::new(400.0, 300.0));
    near(sheet.project(corner), Point::new(1600.0, 900.0));
}

/// A camera of each kind, and where it starts.
trait Start: Plane + std::fmt::Debug {
    fn start() -> Self;
}

impl Start for PanZoom {
    fn start() -> Self {
        let mut camera = Self::default().range(0.1..=10.0);
        camera.rotation = 0.5;
        camera
    }
}

impl Start for [Axis; 2] {
    fn start() -> Self {
        let mut axes = [
            Axis::new(-1.0e6..=1.0e6, 2.0).closest(0.01),
            Axis::new(-1000.0..=1000.0, 0.5).closest(0.01),
        ];
        (axes[0].start, axes[1].start) = (500.0, 20.0);
        axes
    }
}

struct Played<C: 'static> {
    window: Window,
    camera: Signal<C>,
}

fn nothing() -> GpuView {
    view(|_| (), |_, (), _| ())
}

impl<C: Start> Played<C> {
    fn open() -> Self {
        let camera = Signal::new(C::start());
        let view = nothing().redraw_on(&camera);
        let view = PanZoomInput::new(&camera, &view.handle()).attach(view);
        let size = (SIZE.width as u32, SIZE.height as u32);
        let window = Window::without_gpu(view, intui::light(), size);
        Self { window, camera }
    }

    /// Where what was at `at` went, and back to the start.
    fn went(&mut self, at: Point) -> Point {
        self.window.frame();
        self.window.tree.assert_no_leaked_pointer_state();
        // `Plane` says what is at a place: the two axes of the picture give the
        // place of a position.
        let (start, camera) = (C::start(), self.camera.get());
        let [x, y] = start.point(at);
        let origin = camera.point(Point::new(0.0, 0.0));
        let (right, down) = (
            camera.point(Point::new(1.0, 0.0)),
            camera.point(Point::new(0.0, 1.0)),
        );
        let (a, b) = (right[0] - origin[0], down[0] - origin[0]);
        let (c, d) = (right[1] - origin[1], down[1] - origin[1]);
        let (x, y) = (x - origin[0], y - origin[1]);
        let by = a * d - b * c;
        let to = Point::new(((x * d - y * b) / by) as f32, ((y * a - x * c) / by) as f32);
        self.camera.set(start);
        self.window.tree.advance_time(Duration::from_secs(1));
        self.window.frame();
        to
    }

    /// How many times larger it all is, across as down.
    fn larger(&self) -> f32 {
        let span = |camera: C, to: Point| {
            let [a, b] = [Point::new(0.0, 0.0), to].map(|at| camera.point(at));
            (a[0] - b[0]).hypot(a[1] - b[1])
        };
        let [across, down] = [Point::new(1.0, 0.0), Point::new(0.0, 1.0)]
            .map(|to| (span(C::start(), to) / span(self.camera.get(), to)) as f32);
        assert!((across - down).abs() < 0.001, "{across} {down}");
        across
    }

    fn wheel(&mut self, delta: ScrollDelta, modifiers: Modifiers) {
        let scroll = WidgetEvent::scroll(delta, modifiers);
        self.window.tree.dispatch_event(scroll);
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.window.tree.press_key(key, modifiers);
    }
}

fn a_drag_moves<C: Start>() {
    let mut played = Played::<C>::open();
    let to = Point::new(MIDDLE.x + 60.0, MIDDLE.y - 30.0);
    let on_the_way =
        [0.3, 0.6, 1.0].map(|part| Point::new(MIDDLE.x + 60.0 * part, MIDDLE.y - 30.0 * part));
    for button in [
        PointerButton::Primary,
        PointerButton::Secondary,
        PointerButton::Middle,
    ] {
        let tree = &mut played.window.tree;
        tree.pointer_down_button(MIDDLE, button);
        for at in on_the_way {
            tree.pointer_move(at);
        }
        tree.pointer_up_button(to, button);
        near(played.went(MIDDLE), to);
    }

    let tree = &mut played.window.tree;
    tree.pen_down(MIDDLE, 0.5, (0.0, 0.0));
    for at in on_the_way {
        tree.pen_move(at, 0.5, (0.0, 0.0));
    }
    tree.pen_up(to, 0.0, (0.0, 0.0));
    let went = played.went(MIDDLE);
    assert!(
        went.x > MIDDLE.x + 40.0 && went.y < MIDDLE.y - 15.0,
        "{went:?}"
    );

    let tree = &mut played.window.tree;
    let finger = tree.new_contact();
    tree.touch_down(finger, MIDDLE);
    for at in on_the_way {
        tree.touch_move(finger, at);
    }
    tree.touch_up(finger, to);
    let went = played.went(MIDDLE);
    assert!(
        went.x > MIDDLE.x + 40.0 && went.y < MIDDLE.y - 15.0,
        "{went:?}"
    );
}

#[test]
fn a_drag_moves_the_picture_with_a_mouse_a_pen_and_a_finger() {
    a_drag_moves::<PanZoom>();
    a_drag_moves::<[Axis; 2]>();
}

fn the_wheel<C: Start>() {
    let mut played = Played::<C>::open();
    let at = Point::new(320.0, 90.0);
    let tree = &mut played.window.tree;
    tree.dispatch_event(WidgetEvent::pointer_move(at));
    let notch = ScrollDelta::Lines { x: 0.0, y: 1.0 };
    played.wheel(notch, Modifiers::NONE);
    near(played.went(at), Point::new(320.0, 50.0));
    played.wheel(notch, Modifiers::SHIFT);
    near(played.went(at), Point::new(280.0, 90.0));
    played.wheel(ScrollDelta::Pixels { x: 3.0, y: -7.0 }, Modifiers::NONE);
    near(played.went(at), Point::new(317.0, 97.0));
    played.wheel(ScrollDelta::Lines { x: 0.0, y: -1.0 }, Modifiers::CTRL);
    assert!((played.larger() - 1.15).abs() < 0.001);
    near(played.went(at), at);
}

#[test]
fn the_wheel_scrolls_and_zooms_at_the_pointer() {
    the_wheel::<PanZoom>();
    the_wheel::<[Axis; 2]>();
}

fn two_fingers<C: Start>() {
    let mut played = Played::<C>::open();
    let pair = |x: f32, half: f32| [-half, half].map(|by| Point::new(x + by, MIDDLE.y));
    let [a0, b0] = pair(MIDDLE.x, 30.0);
    let [a1, b1] = pair(MIDDLE.x + 40.0, 90.0);
    played.window.tree.pinch(a0, b0, a1, b1, 8);
    assert!(played.larger() > 2.0, "{}", played.larger());
    let went = played.went(MIDDLE);
    // One of them moves it alone until both are known to.
    assert!((went.x - MIDDLE.x - 40.0).abs() < 15.0, "{went:?}");
    assert!((went.y - MIDDLE.y).abs() < 0.1, "{went:?}");

    // The one that stays takes the picture with it, from where it is.
    let tree = &mut played.window.tree;
    let [a, b] = [tree.new_contact(), tree.new_contact()];
    tree.touch_down(a, a0);
    tree.touch_down(b, b0);
    for step in 1..=5 {
        tree.touch_move(b, Point::new(b0.x + 10.0 * step as f32, b0.y));
    }
    tree.touch_up(b, Point::new(b0.x + 50.0, b0.y));
    let [x, y] = played.camera.get().point(a0);
    let to = Point::new(100.0, 100.0);
    played.window.tree.touch_move(a, to);
    let [there_x, there_y] = played.camera.get().point(to);
    assert!((x - there_x).hypot(y - there_y) < 0.1);
    played.window.tree.touch_up(a, to);
}

#[test]
fn two_fingers_zoom_and_move() {
    two_fingers::<PanZoom>();
    two_fingers::<[Axis; 2]>();
}

fn the_keys<C: Start>() {
    let mut played = Played::<C>::open();
    played.press(Key::Tab, Modifiers::NONE);
    let accelerator = Modifiers::COMMAND;
    for (key, to) in [
        (Key::ArrowRight, Point::new(150.0, 150.0)),
        (Key::ArrowLeft, Point::new(250.0, 150.0)),
        (Key::ArrowDown, Point::new(200.0, 112.5)),
        (Key::ArrowUp, Point::new(200.0, 187.5)),
    ] {
        played.press(key, Modifiers::NONE);
        assert_eq!(played.camera.get(), C::start(), "left to what it is on");
        played.press(key, accelerator);
        near(played.went(MIDDLE), to);
    }
    played.press(Key::Character('+'), Modifiers::NONE);
    assert!((played.larger() - 1.15).abs() < 0.001);
    near(played.went(MIDDLE), MIDDLE);
    played.press(Key::Character('-'), Modifiers::NONE);
    assert!((played.larger() - 1.0 / 1.15).abs() < 0.001);
    played.went(MIDDLE);
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::SUPER] {
        played.press(Key::Character('+'), modifiers);
        assert_eq!(played.camera.get(), C::start(), "{modifiers:?}");
    }
}

#[test]
fn the_keys_scroll_and_zoom_and_leave_the_arrows_alone() {
    the_keys::<PanZoom>();
    the_keys::<[Axis; 2]>();
}

/// A view that redraws for its camera stays idle where the camera cannot go
/// further.
#[test]
fn a_camera_at_its_limits_is_not_written_again() {
    let mut played = Played::<PanZoom>::open();
    let writes = Rc::new(Cell::new(0));
    let counted = writes.clone();
    let _watch = played
        .camera
        .observe(move |_| counted.set(counted.get() + 1));
    played.press(Key::Tab, Modifiers::NONE);
    for _ in 0..40 {
        played.press(Key::Character('+'), Modifiers::NONE);
    }
    assert_eq!(played.camera.get().zoom, 10.0);
    // 1.15 to the 17th is the first above 10.
    assert_eq!(writes.get(), 17);

    // Nor where its plane is turned and the pointer is anywhere.
    let mut camera = played.camera.get();
    (camera.pan, camera.rotation) = ([13.7, -42.3], 0.37);
    let before = camera;
    camera.zoom(1.15, Point::new(317.0, 93.0));
    assert_eq!(camera, before);
}

/// What a right button does to a view that has a menu: a click opens it, and a
/// drag moves the picture.
fn the_right_button_has_two_uses(attach: impl Fn(GpuView) -> WidgetWithHandlers<GpuView>) {
    let asked = Rc::new(Cell::new(0));
    let asking = asked.clone();
    let view = attach(nothing()).context_menu(move |_, _| {
        asking.set(asking.get() + 1);
        None
    });
    let size = (SIZE.width as u32, SIZE.height as u32);
    let mut window = Window::without_gpu(view, intui::light(), size);
    let (button, to) = (PointerButton::Secondary, Point::new(260.0, 150.0));
    window.tree.pointer_down_button(MIDDLE, button);
    window.tree.pointer_move(Point::new(230.0, 150.0));
    window.tree.pointer_move(to);
    window.tree.pointer_up_button(to, button);
    assert_eq!(asked.get(), 0, "a drag");
    window.tree.pointer_down_button(MIDDLE, button);
    assert_eq!(asked.get(), 0, "it may be a drag");
    window.tree.pointer_up_button(MIDDLE, button);
    assert_eq!(asked.get(), 1, "a click");
}

#[test]
fn a_click_of_the_right_button_opens_the_menu_and_a_drag_does_not() {
    the_right_button_has_two_uses(|view| {
        let camera = Signal::new(PanZoom::default());
        PanZoomInput::new(&camera, &view.handle()).attach(view)
    });
    the_right_button_has_two_uses(|view| {
        let camera = Signal::new(Orbit::new([0.0; 3], 10.0));
        OrbitInput::new(&camera, &view.handle()).attach(view)
    });
}
