// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The window used by hand, with the keyboard and by a screen reader, and what
//! it costs. Those that draw return early without an adapter.

use std::time::Duration;

use glam::DVec3;
use teksilo::canvas::Vec2;
use teksilo::core::accessibility::audit::logical_bounds;
use teksilo::core::accesskit::{Node, NodeId, Role, TreeUpdate};
use teksilo::core::event::{PointerButton, ScrollDelta, WidgetEvent};
use teksilo::core::window::NoopWindowOps;
use teksilo::gpu::GpuStatus;
use teksilo::gpu::kit::testing;
use teksilo::prelude::*;

use crate::MapWindow;
use crate::document::{Document, Seen, apart, middle};
use crate::editor::Editor;
use crate::graph::ROOT;

const SIZE: (u32, u32) = (1100, 720);
/// The first branch of the map, the first node under it, and the first of those
/// under that one.
const WATER: u64 = 1;
const NEEDS: u64 = 2;
const SURVEY: u64 = 3;

struct Window {
    on: testing::Window,
    doc: Document,
    editor: Editor,
    /// The widget of the picture.
    map: WidgetId,
}

impl Window {
    fn open() -> Self {
        let on = |window| testing::Window::without_gpu(window, intui::light(), SIZE);
        Self::with(|window| Some(on(window))).unwrap()
    }

    /// One that draws, `None` without an adapter.
    fn drawn() -> Option<Self> {
        Self::with(|window| testing::Window::with_gpu(window, intui::light(), SIZE))
    }

    fn with(open: impl FnOnce(MapWindow) -> Option<testing::Window>) -> Option<Self> {
        let window = MapWindow::new(Document::new());
        let (doc, editor) = (window.doc.clone(), window.editor.clone());
        let on = open(window)?;
        let editor = editor.get().expect("the window is built");
        let map = editor.widget().expect("the picture is mounted");
        Some(Self {
            on,
            doc,
            editor,
            map,
        })
    }

    fn frame(&mut self) -> TreeUpdate {
        self.on.frame()
    }

    /// Until the camera is where it goes and the objects are listed again.
    fn settle(&mut self) -> TreeUpdate {
        self.on.settle()
    }

    /// Until the full picture is drawn, which the real clock says.
    fn rest(&mut self) {
        self.settle();
        std::thread::sleep(Duration::from_millis(170));
        for _ in 0..3 {
            self.frame();
        }
    }

    /// How many pixels there are where these names are, of the text and of the
    /// plates: the light theme has dark on white, and nothing else is white.
    fn names(&mut self, keys: &[u64]) -> (usize, usize) {
        let pixels = self.on.pixels();
        let (mut ink, mut paper) = (0, 0);
        for &key in keys {
            let name = self.see(key).name.expect("large enough");
            for [r, g, b] in self.colors(&pixels, name) {
                ink += usize::from(r.max(g).max(b) < 130);
                paper += usize::from(r.min(g).min(b) > 250);
            }
        }
        (ink, paper)
    }

    /// Those of a part of the picture.
    fn colors(&self, pixels: &testing::Pixels, part: Rect) -> Vec<[u8; 3]> {
        let from = self.at(part.origin());
        let rows = 0..part.height as u32;
        rows.flat_map(|y| (0..part.width as u32).map(move |x| (x, y)))
            .map(|(x, y)| pixels.at(from.x as u32 + x, from.y as u32 + y))
            .collect()
    }

    fn size(&self) -> Size {
        self.editor.view.size()
    }

    /// Where a node is in the picture.
    fn see(&self, key: u64) -> Seen {
        self.doc.see(key, self.size()).expect("before the camera")
    }

    /// A point of the picture, in the window.
    fn at(&self, at: Point) -> Point {
        let map = self.on.tree.bounds(self.map);
        Point::new(at.x + map.x, at.y + map.y)
    }

    fn press(&mut self, key: Key) {
        self.on.tree.press_key(key, Modifiers::NONE);
        self.frame();
    }

    fn click(&mut self, at: Point, times: usize) {
        // Not the next one of the last click.
        self.on.tree.advance_time(Duration::from_secs(1));
        for _ in 0..times {
            self.on.tree.pointer_down_button(at, PointerButton::Primary);
            self.on.tree.pointer_up_button(at, PointerButton::Primary);
        }
        self.frame();
        self.on.tree.assert_no_leaked_pointer_state();
    }

    /// The name of what a screen reader is on in the picture.
    fn read(&mut self) -> Option<String> {
        let update = self.frame();
        let node = |id| &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1;
        let on = node(update.focus).active_descendant()?;
        Some(node(on).label().unwrap().to_string())
    }

    fn key_of(&self, name: &str) -> Option<u64> {
        let graph = self.doc.graph();
        graph
            .nodes()
            .find(|(_, node)| node.name == name)
            .map(|(key, _)| key)
    }
}

fn named<'a>(update: &'a TreeUpdate, role: Role, name: &str) -> &'a (NodeId, Node) {
    let mut nodes = update.nodes.iter();
    let node = nodes.find(|(_, n)| n.role() == role && n.label() == Some(name));
    node.unwrap_or_else(|| panic!("no {role:?} {name}"))
}

/// In a window of 640 by 480, the message that the map is not drawn is whole
/// and over the panel, and its button works.
#[test]
fn the_failure_is_read_in_a_small_window() {
    let mut w = Window::open();
    let failed = GpuStatus::Failed("the driver stopped".into());
    w.editor.view.status().set(failed);
    w.on.tree.layout(SizeProposal::exact(640.0, 480.0));
    w.on.tree.render();
    let map = w.on.tree.bounds(w.map);
    let update = w.on.tree.sync_accessibility();
    let (button, _) = named(&update, Role::Button, "Draw it again");
    let bounds = logical_bounds(&update);
    let message = |(id, n): &(NodeId, Node)| {
        let text = n.label().or(n.value())?;
        text.starts_with("The map is not drawn").then_some(*id)
    };
    let text = update.nodes.iter().find_map(message).expect("the message");
    for (name, id) in [("the message", text), ("its button", *button)] {
        let it = bounds[&id];
        assert!(
            it.x >= map.x && it.right() <= map.right(),
            "{name} at {it:?} is out of the map at {map:?}"
        );
    }
    let at = bounds[button].center();
    w.on.tree.pointer_down_button(at, PointerButton::Primary);
    w.on.tree.pointer_up_button(at, PointerButton::Primary);
    assert_eq!(w.on.tree.sync_accessibility().focus, *button);
}

// ── By hand ──

#[test]
fn a_click_selects_a_node_by_itself_or_by_its_name() {
    let mut w = Window::open();
    w.editor.go_to(WATER);
    w.settle();
    let water = w.see(WATER);
    w.click(w.at(water.at), 1);
    assert_eq!(w.doc.selected(), Some(WATER));
    w.click(w.at(Point::new(2.0, 2.0)), 1);
    assert_eq!(w.doc.selected(), None, "there is nothing there");
    let name = water.name.expect("it is large enough to be read");
    let end = Point::new(name.right() - 1.0, name.bottom() - 1.0);
    w.click(w.at(end), 1);
    assert_eq!(w.doc.selected(), Some(WATER));
}

/// Going to a node brings the camera where it is not behind another one.
#[test]
fn a_node_that_is_gone_to_is_the_one_in_the_middle() {
    let mut w = Window::open();
    let keys: Vec<u64> = w.doc.graph().nodes().map(|(key, _)| key).collect();
    for key in keys {
        w.editor.go_to(key);
        w.on.tree.advance_time(Duration::from_secs(1));
        let size = w.size();
        assert!(apart(w.see(key).at, middle(size)) < 1.0);
        let picked = w.doc.pick(middle(size), 0.0, size);
        assert_eq!(picked, Some(key), "before {:?}", w.doc.name(key));
        assert!(w.see(key).name.is_some(), "its name can be read");
    }
}

#[test]
fn the_user_takes_the_camera_from_where_it_was_going() {
    let mut w = Window::open();
    w.editor.go_to(SURVEY);
    w.on.tree.advance_time(Duration::from_millis(100));
    let from = w.at(Point::new(300.0, 300.0));
    w.on.tree.pointer_move(from);
    w.on.tree.pointer_down_button(from, PointerButton::Primary);
    w.on.tree.pointer_move(Point::new(from.x + 20.0, from.y));
    w.on.tree.pointer_move(Point::new(from.x + 40.0, from.y));
    let taken = w.doc.camera.get();
    w.on.tree.advance_time(Duration::from_secs(1));
    assert!(w.doc.camera.get() == taken, "it goes no further");
    w.on.tree.pointer_up_button(from, PointerButton::Primary);
    w.on.tree.assert_no_leaked_pointer_state();

    // With the wheel too, and a node that is gone to takes it from the other.
    w.editor.go_to(SURVEY);
    w.on.tree.advance_time(Duration::from_millis(100));
    w.press(Key::Character('+'));
    let taken = w.doc.camera.get();
    w.on.tree.advance_time(Duration::from_secs(1));
    assert!(w.doc.camera.get() == taken);
    w.editor.go_to(SURVEY);
    w.on.tree.advance_time(Duration::from_millis(100));
    w.editor.go_to(WATER);
    w.on.tree.advance_time(Duration::from_secs(1));
    assert!(apart(w.see(WATER).at, middle(w.size())) < 1.0);
}

/// The pointer is hidden, and its position far from the view.
#[test]
fn the_wheel_zooms_at_the_middle_during_a_drag_that_left_the_view() {
    let mut w = Window::open();
    w.editor.go_to(WATER);
    w.settle();
    w.doc.hover(Some(WATER));
    let from = w.at(middle(w.size()));
    let wheel = |w: &mut Window| {
        let lines = ScrollDelta::Lines { x: 0.0, y: -1.0 };
        w.on.tree
            .dispatch_event(WidgetEvent::scroll(lines, Modifiers::NONE));
    };
    w.on.tree.pointer_move(from);
    w.on.tree
        .pointer_down_button(from, PointerButton::Secondary);
    w.on.tree.pointer_move(Point::new(from.x + 20.0, from.y));
    w.on.tree.pointer_move(Point::new(from.x + 5000.0, from.y));
    let before = w.doc.camera.get();
    wheel(&mut w);
    let after = w.doc.camera.get();
    assert!(after.distance < before.distance);
    let size = w.size();
    let point = before.facing_target(middle(size), size);
    let kept = after.project(point, size).expect("before the camera");
    assert!(apart(kept, middle(size)) < 0.5, "{kept:?}");
    w.on.tree.pointer_up_button(from, PointerButton::Secondary);
}

#[test]
fn the_wheel_zooms_at_the_node_under_the_pointer() {
    let mut w = Window::open();
    w.editor.go_to(WATER);
    w.settle();
    let before = w.see(WATER);
    w.on.tree.pointer_move(w.at(before.at));
    w.on.tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Lines { x: 0.0, y: -3.0 },
        Modifiers::NONE,
    ));
    let after = w.see(WATER);
    assert!(after.radius > before.radius);
    assert!(apart(after.at, before.at) < 0.5);
}

/// Two fingers zoom at the node between them.
#[test]
fn a_pinch_zooms_at_the_node_between_the_fingers() {
    let mut w = Window::open();
    w.editor.go_to(WATER);
    w.settle();
    let before = w.see(WATER);
    let Point { x, y } = w.at(before.at);
    let at = |dx: f32| Point::new(x + dx, y);
    w.on.tree.pinch(at(-40.0), at(40.0), at(-80.0), at(80.0), 8);
    w.frame();
    let after = w.see(WATER);
    assert!(after.radius > before.radius * 1.5, "{before:?} {after:?}");
    assert!(apart(after.at, before.at) < 2.0);
    w.on.tree.assert_no_leaked_pointer_state();
}

/// The camera is never held by a change of the map.
#[test]
fn nodes_come_and_go_while_the_camera_moves() {
    let mut w = Window::open();
    let from = w.at(Point::new(300.0, 300.0));
    w.on.tree.pointer_move(from);
    w.on.tree.pointer_down_button(from, PointerButton::Primary);
    // Far enough to be a drag.
    w.on.tree.pointer_move(Point::new(from.x - 9.0, from.y));
    let mut last = w.doc.camera.get();
    let mut added = Vec::new();
    for step in 1..=20 {
        w.on.tree
            .pointer_move(Point::new(from.x + step as f32 * 9.0, from.y));
        let camera = w.doc.camera.get();
        assert!(camera != last, "step {step}");
        last = camera;
        if step % 4 == 0 {
            w.doc.remove(added.remove(0));
        } else {
            added.push(w.doc.add(WATER, "Passing"));
        }
        w.frame();
    }
    w.on.tree.pointer_up_button(from, PointerButton::Primary);
    w.on.tree.assert_no_leaked_pointer_state();
    assert_eq!(w.doc.graph().len(), 1000 + added.len());
    assert!(w.doc.camera.get() == last);
}

// ── The field of a name ──

#[test]
fn a_node_is_renamed_where_it_is() {
    let mut w = Window::open();
    w.editor.go_to(WATER);
    w.settle();
    let mut camera = w.doc.camera.get();
    camera.pan(Vec2::new(-200.0, 100.0), w.size());
    w.doc.camera.set(camera);
    w.frame();
    w.click(w.at(w.see(WATER).at), 2);
    w.on.tree.run_mount_actions(&mut NoopWindowOps);
    // It is there and has the focus from the start, and goes with its node.
    let field = w.on.tree.focused().expect("the field has the focus");
    assert_ne!(field, w.map);
    let mut places = Vec::new();
    for _ in 0..4 {
        let bounds = w.on.tree.bounds(field);
        let node = w.see(WATER);
        let under = w.at(Point::new(node.at.x, node.at.y + node.radius));
        let middle = bounds.x + bounds.width / 2.0;
        assert!((middle - under.x).abs() < 4.0, "{bounds:?} {under:?}");
        assert!(bounds.y >= under.y && bounds.y < under.y + 12.0);
        places.push((bounds.x, bounds.y));
        w.on.tree.advance_time(Duration::from_millis(100));
        w.frame();
    }
    places.dedup();
    assert!(places.len() > 2, "the camera comes");

    // What was there is selected: it is typed over.
    w.on.tree.type_text(field, "Rain");
    w.press(Key::Enter);
    w.settle();
    assert_eq!(w.doc.name(WATER).as_deref(), Some("Rain"));
    assert!(w.doc.renaming.get().is_empty());
    assert_eq!(w.on.tree.focused(), Some(w.map));
}

#[test]
fn a_node_that_is_added_and_refused_goes_and_its_name_is_kept_by_leaving() {
    let mut w = Window::open();
    w.doc.selection.select(NEEDS);
    w.on.tree.focus(w.map);
    w.press(Key::N);
    w.settle();
    assert_eq!(w.doc.graph().len(), 1001);
    w.press(Key::Escape);
    w.settle();
    assert_eq!(w.doc.graph().len(), 1000);
    assert_eq!(w.doc.selected(), Some(NEEDS), "where it was added");
    assert_eq!(w.on.tree.focused(), Some(w.map));

    w.press(Key::N);
    w.settle();
    let field = w.on.tree.focused().unwrap();
    w.on.tree.type_text(field, "Wells");
    // A click in the picture takes the focus from the field.
    w.click(w.at(Point::new(2.0, 2.0)), 1);
    w.settle();
    let wells = w.key_of("Wells").expect("kept");
    assert_eq!(w.doc.graph().node(wells).unwrap().parent, Some(NEEDS));

    // No name is a refusal.
    w.press(Key::N);
    w.settle();
    assert_eq!(w.doc.graph().len(), 1002);
    let field = w.on.tree.focused().unwrap();
    w.on.tree.type_text(field, " ");
    w.press(Key::Enter);
    w.settle();
    assert_eq!(w.doc.graph().len(), 1001);

    // Refusing a name does not remove a node that was there.
    w.editor.rename(wells);
    w.settle();
    w.press(Key::Escape);
    w.settle();
    assert_eq!(w.doc.name(wells).as_deref(), Some("Wells"));
}

#[test]
fn removing_a_node_closes_the_field_of_one_under_it() {
    let mut w = Window::open();
    w.editor.rename(SURVEY);
    w.settle();
    w.doc.remove(WATER);
    w.settle();
    assert!(w.doc.renaming.get().is_empty());
    assert_eq!(w.doc.selected(), Some(ROOT));
    assert_eq!(w.doc.graph().len(), 889);
    assert_eq!(w.doc.remove(ROOT), 0, "the middle of the map stays");
}

/// The field had the focus: it goes to the map, and not nowhere.
#[test]
fn removing_the_node_being_renamed_gives_the_focus_to_the_map() {
    let mut w = Window::open();
    w.editor.rename(SURVEY);
    w.settle();
    assert_ne!(w.on.tree.focused(), Some(w.map));
    let editor = w.editor.clone();
    w.on.tree
        .run_with_event_context(&mut NoopWindowOps, |ctx| editor.remove(SURVEY, ctx));
    w.settle();
    assert!(w.doc.renaming.get().is_empty());
    assert_eq!(w.on.tree.focused(), Some(w.map));
}

// ── The outline ──

#[test]
fn the_outline_opens_on_what_is_selected_in_the_picture() {
    let mut w = Window::open();
    assert_eq!(w.doc.outline.flat_index_of(&SURVEY), None);
    w.doc.selection.select(SURVEY);
    let update = w.settle();
    let (id, row) = named(&update, Role::TreeItem, "Survey");
    assert_eq!(row.is_selected(), Some(true));
    let row = logical_bounds(&update)[id];
    assert!(row.y > 0.0 && row.bottom() < SIZE.1 as f32, "{row:?}");
    let (outline, _) = named(&update, Role::Tree, "Outline");
    let outline = logical_bounds(&update)[outline];
    assert_eq!((outline.y, outline.height), (0.0, SIZE.1 as f32));

    // And it says what the picture does.
    w.doc.rename(SURVEY, "Wells".into());
    let update = w.settle();
    named(&update, Role::TreeItem, "Wells");
    w.doc.remove(SURVEY);
    let update = w.settle();
    let (_, row) = named(&update, Role::TreeItem, "Needs");
    assert_eq!(row.is_selected(), Some(true));
}

// ── The keyboard and a screen reader ──

#[test]
fn enter_goes_into_the_map_and_escape_gives_the_camera_back() {
    let mut w = Window::open();
    w.settle();
    w.on.tree.focus(w.map);
    assert_eq!(w.read(), None, "the arrows have the camera");
    let camera = w.doc.camera.get();
    w.press(Key::ArrowLeft);
    assert!(w.doc.camera.get() != camera);
    w.press(Key::ArrowRight);

    w.doc.selection.select(WATER);
    w.settle();
    w.press(Key::Enter);
    assert_eq!(w.read().as_deref(), Some("Water"));
    let camera = w.doc.camera.get();
    w.press(Key::ArrowDown);
    w.press(Key::ArrowLeft);
    let next = w.read().expect("still in the map");
    assert!(w.doc.camera.get() == camera, "the arrows move in the map");
    w.press(Key::Enter);
    w.settle();
    assert!(w.doc.camera.get() != camera, "it is gone to");
    let selected = w.doc.selected().and_then(|key| w.doc.name(key));
    assert_eq!(w.read(), Some(next.clone()));
    assert_eq!(selected, Some(next));

    w.press(Key::Escape);
    assert_eq!(w.read(), None);
    let camera = w.doc.camera.get();
    w.press(Key::ArrowUp);
    assert!(w.doc.camera.get() != camera, "it is given back");
}

/// Of a thousand, those that can be read: coming nearer gives others.
#[test]
fn a_screen_reader_has_the_nodes_whose_name_shows() {
    let mut w = Window::open();
    let objects = |update: &TreeUpdate| {
        let options = update.nodes.iter();
        let options = options.filter(|(_, n)| n.role() == Role::ListBoxOption);
        options.map(|(id, _)| *id).collect::<Vec<_>>()
    };
    let update = w.settle();
    let first = objects(&update);
    assert!(first.len() > 50 && first.len() < 200, "{}", first.len());
    let (_, water) = named(&update, Role::ListBoxOption, "Water");
    assert_eq!(
        water.description(),
        Some("In A city to live in, 10 nodes under it")
    );
    assert_eq!(water.is_selected(), Some(false));

    w.editor.go_to(NEEDS);
    let update = w.settle();
    let (_, needs) = named(&update, Role::ListBoxOption, "Needs");
    assert_eq!(needs.is_selected(), Some(true));
    let near = objects(&update);
    assert!(near.iter().any(|id| !first.contains(id)));

    w.doc.remove(NEEDS);
    let update = w.settle();
    let left = objects(&update);
    assert!(near.iter().any(|id| !left.contains(id)), "it went");
}

/// Zooming out until nothing can be read, or turning away: the keyboard stays.
#[test]
fn the_node_the_keyboard_is_on_stays_whatever_the_camera_does() {
    let mut w = Window::open();
    w.editor.go_to(SURVEY);
    w.settle();
    w.on.tree.focus(w.map);
    w.press(Key::Enter);
    let near = w.doc.camera.get();
    let mut far = near;
    far.distance *= 20.0;
    let mut away = near;
    away.pan(Vec2::new(5000.0, 0.0), w.size());
    for camera in [far, away] {
        w.doc.camera.set(camera);
        let update = w.settle();
        assert_eq!(w.read().as_deref(), Some("Survey"));
        let shown = w.see(SURVEY);
        assert!(shown.name.is_none() || shown.at.x > w.size().width);
        let (id, _) = named(&update, Role::ListBoxOption, "Survey");
        let bounds = logical_bounds(&update)[id];
        let map = w.on.tree.bounds(w.map);
        assert!(bounds.x >= map.x && bounds.right() <= map.right() + 0.1);
    }
    w.press(Key::Escape);
    assert_eq!(w.read(), None);
}

/// A name is under its node, which may be out of the view.
#[test]
fn a_name_that_hangs_into_the_view_is_picked_and_read() {
    let mut w = Window::open();
    w.editor.go_to(WATER);
    w.settle();
    let water = w.see(WATER);
    let mut camera = w.doc.camera.get();
    // Until the node is just above the top.
    let up = -(water.at.y + water.radius + 1.0);
    camera.pan(Vec2::new(0.0, up), w.size());
    w.doc.camera.set(camera);
    let update = w.settle();
    let water = w.see(WATER);
    assert!(water.at.y + water.radius < 0.0, "{water:?}");
    let name = water.name.expect("it can be read");
    assert!(name.y > 0.0);
    let on = Point::new(name.x + 2.0, name.bottom() - 2.0);
    assert_eq!(w.doc.pick(on, 0.0, w.size()), Some(WATER));
    named(&update, Role::ListBoxOption, "Water");
}

#[test]
fn delete_removes_a_node_and_stays_in_the_map() {
    let mut w = Window::open();
    w.editor.go_to(SURVEY);
    w.settle();
    w.on.tree.focus(w.map);
    w.press(Key::Enter);
    assert_eq!(w.read().as_deref(), Some("Survey"));
    w.press(Key::Delete);
    w.settle();
    assert_eq!(w.doc.graph().len(), 999);
    assert_eq!(w.read().as_deref(), Some("Needs"), "what it was under");
}

// ── What is drawn ──

/// The text is in the picture: it has the depth of its node.
#[test]
fn a_nearer_node_hides_a_name() {
    let Some(mut w) = Window::drawn() else {
        return;
    };
    w.editor.go_to(WATER);
    w.doc.selection.clear();
    w.rest();
    let (ink, paper) = w.names(&[WATER]);
    assert!(ink > 20 && paper > 200, "the name is drawn: {ink} {paper}");

    // From the other side, the root is before it.
    let mut camera = w.doc.camera.get();
    let out = DVec3::from(camera.target).normalize();
    camera.yaw = (-out.y).atan2(-out.x);
    camera.pitch = -out.z.asin();
    w.doc.camera.set(camera);
    w.rest();
    let water = w.see(WATER);
    let root = w.see(ROOT);
    assert!(apart(root.at, water.at) < 1.0, "one behind the other");
    let name = water.name.expect("large enough");
    assert!(
        name.bottom() < root.at.y + root.radius,
        "all of it is behind"
    );
    let pixels = w.on.pixels();
    let with = w.colors(&pixels, name);
    w.doc.rename(WATER, String::new());
    w.rest();
    let pixels = w.on.pixels();
    assert!(with == w.colors(&pixels, name), "nothing of it shows");
}

#[test]
fn the_picture_is_lighter_while_the_camera_moves() {
    let Some(mut w) = Window::drawn() else {
        return;
    };
    let doc = w.doc.clone();
    let size = w.size();
    // One that is read at rest, and not by much.
    let seen = doc.seen(size);
    let small = seen.iter().filter_map(|seen| {
        let name = seen.name?;
        let alone = doc.pick(Point::new(name.x + 3.0, name.y + 3.0), 0.0, size) == Some(seen.key);
        (alone && name.height < 12.5).then_some(seen.key)
    });
    let small: Vec<u64> = small.collect();
    let (_, full) = w.names(&small);
    assert!(full > 1000, "{full} in {} names", small.len());

    let renders = w.editor.view.renders();
    let mut camera = doc.camera.get();
    camera.orbit(Vec2::new(0.02, 0.0));
    doc.camera.set(camera);
    let (_, moving) = w.names(&small);
    assert!(moving * 4 < full, "{moving} of {full}");
    w.rest();
    let (_, still) = w.names(&small);
    assert!(still * 10 > full * 9, "{still} of {full}");
    let renders = w.editor.view.renders() - renders;
    assert_eq!(renders, 2, "one while it moved, one once it was still");
    for _ in 0..5 {
        w.frame();
    }
    let after = w.editor.view.renders();
    w.rest();
    assert_eq!(w.editor.view.renders(), after, "nothing at rest");
}

/// A new name is on the sheet by itself, though the map has more names than the
/// sheet has cells.
#[test]
fn every_name_that_shows_is_on_the_sheet() {
    let Some(mut w) = Window::drawn() else {
        return;
    };
    let doc = w.doc.clone();
    let keys: Vec<u64> = doc.graph().nodes().map(|(key, _)| key).collect();
    for key in keys {
        doc.rename(key, format!("No. {key}"));
    }
    for key in [ROOT, WATER, SURVEY, 500, 999] {
        w.editor.go_to(key);
        w.rest();
        let shown = doc.seen(w.size());
        let shown: Vec<_> = shown.iter().filter(|seen| seen.name.is_some()).collect();
        // Without width, it is not there.
        let drawn = |seen: &&Seen| seen.name.is_some_and(|name| name.width > 0.0);
        let missing = shown.iter().filter(|seen| !drawn(seen)).count();
        assert_eq!(missing, 0, "of {}", shown.len());
        assert!(shown.iter().any(|seen| seen.key == key));

        // The reader has the bounds of the names as they are once drawn.
        let update = w.on.tree.sync_accessibility();
        let (id, _) = named(&update, Role::ListBoxOption, &format!("No. {key}"));
        let read = logical_bounds(&update)[id];
        let name = w.see(key).bounds();
        assert!(
            name.width > 8.0 && (read.width - name.width).abs() < 0.1,
            "{key}: {read:?} {name:?}"
        );
    }
}

/// `cargo test -p mind-map-3d --release -- --ignored --nocapture`
#[test]
#[ignore = "a measure, for a release build on a real GPU"]
fn what_a_step_of_the_camera_and_a_new_node_cost_the_window() {
    let Some(mut w) = Window::drawn() else {
        return;
    };
    let doc = w.doc.clone();
    let mut measure = |what: &str, step: &dyn Fn()| {
        let mut times: Vec<Duration> = (0..200)
            .map(|_| {
                step();
                w.on.timed_frame()
            })
            .collect();
        times.sort();
        println!("{what}: {:?}, 95th {:?}", times[100], times[190]);
        times[100]
    };
    let orbit = measure("a step of the camera", &|| {
        let mut camera = doc.camera.get();
        camera.orbit(Vec2::new(1.0, 0.0));
        doc.camera.set(camera);
    });
    let add = measure("a new node", &|| {
        doc.add(ROOT, "More");
    });
    assert!(orbit < Duration::from_millis(2));
    assert!(add < Duration::from_millis(8));
}
