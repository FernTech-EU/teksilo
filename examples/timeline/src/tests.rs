// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The window used by hand, with the keyboard and by a screen reader, and what
//! it costs. Those that draw return early without an adapter.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use teksilo::core::WidgetTree;
use teksilo::core::accesskit::{Action, NodeId, Role, TreeUpdate};
use teksilo::core::event::{PointerButton, ScrollDelta, WidgetEvent};
use teksilo::gpu::wgpu;
use teksilo::prelude::*;
use teksilo_render::Renderer;
use teksilo_render::test_support::require_test_renderer;

use crate::TimelineWindow;
use crate::axes::Axes;
use crate::document::Document;
use crate::model::{CLIPS, Clip, LENGTH, RATE, TRACKS};

const SIZE: (u32, u32) = (1100, 720);
/// Where the view is in the window.
const VIEW: Point = Point { x: 150.0, y: 68.0 };

struct Window {
    tree: WidgetTree,
    doc: Document,
}

impl Window {
    fn open() -> Self {
        let doc = Document::new();
        let mut tree = WidgetTree::new();
        tree.add(TimelineWindow::new(doc.clone()));
        let mut window = Self { tree, doc };
        // The simulated clock from the start, never the real one.
        window.tree.advance_time(Duration::from_millis(1));
        window.frame();
        // Whole points, so that a distance on the screen is one in samples.
        window.doc.snap.set(false);
        window.frame();
        window
    }

    fn frame(&mut self) -> TreeUpdate {
        let (width, height) = SIZE;
        self.tree
            .layout(SizeProposal::exact(width as f32, height as f32));
        self.tree.render();
        self.tree.sync_accessibility()
    }

    fn clip(&self, key: u64) -> Clip {
        self.doc.clip(key).unwrap()
    }

    /// A point of a clip in the window, a part of its width from its start.
    fn on(&self, key: u64, part: f32) -> Point {
        let rect = self.doc.rect(&self.clip(key));
        Point::new(
            VIEW.x + rect.x + rect.width * part,
            VIEW.y + rect.y + rect.height / 2.0,
        )
    }

    /// What the view does by itself once it is still.
    fn settle(&mut self) -> TreeUpdate {
        self.frame();
        self.tree
            .run_mount_actions(&mut teksilo::core::window::NoopWindowOps);
        self.tree.advance_time(Duration::from_millis(200));
        self.frame()
    }

    fn samples(&self, points: f64) -> i64 {
        (points * self.doc.axes.get().per_point) as i64
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.tree.press_key(key, modifiers);
        self.frame();
    }

    fn drag(&mut self, from: Point, by: (f32, f32), button: PointerButton) {
        self.tree.pointer_down_button(from, button);
        for part in [0.5, 1.0] {
            self.tree
                .pointer_move(Point::new(from.x + by.0 * part, from.y + by.1 * part));
        }
        self.frame();
        self.tree
            .pointer_up_button(Point::new(from.x + by.0, from.y + by.1), button);
        self.frame();
        self.tree.assert_no_leaked_pointer_state();
    }

    fn selected(&self) -> Vec<u64> {
        self.doc.selected.get().into_iter().collect()
    }

    /// The name of the clip a screen reader is on.
    fn read(&mut self) -> Option<String> {
        let update = self.frame();
        let node = |id| &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1;
        let on = node(update.focus).active_descendant()?;
        Some(node(on).label().unwrap().to_string())
    }

    fn heard_since(&mut self, seq: u64) -> Vec<String> {
        for _ in 0..4 {
            self.frame();
            self.tree.advance_time(Duration::from_millis(100));
        }
        let said = self.tree.announcements_since(seq);
        said.into_iter().map(|a| a.text).collect()
    }
}

/// A few samples off: a drag goes by points of an `f32`.
fn near(a: i64, b: i64) -> bool {
    (a - b).abs() < RATE as i64 / 20
}

const LEFT: PointerButton = PointerButton::Primary;
const RIGHT: PointerButton = PointerButton::Secondary;
const ALT: Modifiers = Modifiers::ALT;

#[test]
fn a_drag_moves_the_clip_and_an_end_trims_it() {
    let mut w = Window::open();
    let before = w.clip(1);
    w.drag(w.on(1, 0.5), (30.0, 0.0), LEFT);
    let moved = w.clip(1);
    assert!(near(moved.start, before.start + w.samples(30.0)));
    assert_eq!(moved.length, before.length);
    assert_eq!(w.selected(), [1]);

    let rect = w.doc.rect(&moved);
    w.drag(w.on(1, 1.0 - 2.0 / rect.width), (-20.0, 0.0), LEFT);
    let shorter = w.clip(1);
    assert_eq!(shorter.start, moved.start);
    assert!(near(shorter.length, moved.length - w.samples(20.0)));

    w.drag(w.on(1, 2.0 / rect.width), (10.0, 0.0), LEFT);
    let later = w.clip(1);
    assert_eq!(later.end(), shorter.end());
    assert!(near(later.start, shorter.start + w.samples(10.0)));
}

#[test]
fn a_dragged_clip_sticks_to_the_grid_and_to_the_others() {
    let mut w = Window::open();
    w.doc.snap.set(true);
    let grid = w.doc.axes.get().grid();
    let (first, second) = (w.clip(0), w.clip(1));
    // Three points too far to touch it.
    let gap = (second.start - first.end()) as f64 / w.doc.axes.get().per_point;
    w.drag(w.on(1, 0.5), (3.0 - gap as f32, 0.0), LEFT);
    let start = w.clip(1).start;
    assert!(start == first.end() || start % grid == 0, "{start}");
    assert!(start >= first.end());
}

#[test]
fn a_clip_never_lands_on_another() {
    let mut w = Window::open();
    let before = w.clip(1);
    let onto = w.on(0, 0.5).x - w.on(1, 0.5).x;
    w.drag(w.on(1, 0.5), (onto, 0.0), LEFT);
    assert!(w.clip(1).start >= w.clip(0).end());
    assert_eq!(w.clip(1).track, before.track);
}

#[test]
fn a_drag_cancelled_or_given_up_changes_nothing() {
    let mut w = Window::open();
    let before = w.clip(1);
    let version = w.doc.version.get();
    let at = w.on(1, 0.5);
    w.tree.pointer_down_button(at, LEFT);
    w.tree.pointer_move(Point::new(at.x + 20.0, at.y));
    w.tree.pointer_move(Point::new(at.x + 40.0, at.y));
    assert!(w.doc.dragged.get().is_some(), "it shows where it would go");
    w.press(Key::Escape, Modifiers::NONE);
    assert!(w.doc.dragged.get().is_none());
    w.tree.pointer_move(Point::new(at.x + 60.0, at.y));
    w.tree
        .pointer_up_button(Point::new(at.x + 60.0, at.y), LEFT);
    w.tree.assert_no_leaked_pointer_state();
    assert_eq!(w.clip(1), before);
    assert_eq!(w.doc.version.get(), version);
}

#[test]
fn a_rectangle_selects_what_it_touches_and_goes_away() {
    let mut w = Window::open();
    // From between two clips of the first track to the second track's first.
    let from = Point::new(w.on(0, 1.0).x + 20.0, w.on(0, 0.5).y);
    let to = w.on(85, 0.5);
    assert_eq!(w.clip(85).track, 1);
    w.drag(from, (to.x - from.x, to.y - from.y), LEFT);
    assert!(w.selected().contains(&85), "{:?}", w.selected());
    assert!(w.doc.marquee.get().is_none());

    // Along one track, without going up or down.
    let along = w.on(2, 0.5).x - from.x;
    w.drag(from, (along, 0.0), LEFT);
    assert_eq!(w.selected(), [1, 2]);

    // Given up, it leaves what was selected.
    w.tree.pointer_down_button(from, LEFT);
    w.tree.pointer_move(Point::new(from.x + 10.0, to.y));
    w.tree.pointer_move(to);
    assert!(w.selected().contains(&85));
    w.press(Key::Escape, Modifiers::NONE);
    assert_eq!(w.selected(), [1, 2]);
    w.tree.pointer_up_button(to, LEFT);
    assert_eq!(w.selected(), [1, 2]);

    // A click on nothing selects nothing; with Shift a click adds.
    w.tree.pointer_down_button(from, LEFT);
    w.tree.pointer_up_button(from, LEFT);
    assert_eq!(w.selected(), [0_u64; 0]);
    for (key, modifiers) in [(0, Modifiers::NONE), (1, Modifiers::SHIFT)] {
        let at = w.on(key, 0.5);
        w.tree
            .dispatch_event(WidgetEvent::pointer_down(at, LEFT, modifiers));
        w.tree
            .dispatch_event(WidgetEvent::pointer_up(at, LEFT, modifiers));
    }
    assert_eq!(w.selected(), [0, 1]);

    // Two clicks rename, the first one having selected.
    w.tree.advance_time(Duration::from_secs(1));
    for _ in 0..2 {
        let at = w.on(2, 0.5);
        w.tree.pointer_down_button(at, LEFT);
        w.tree.pointer_up_button(at, LEFT);
        assert_eq!(w.selected(), [2]);
    }
    assert_eq!(w.doc.renaming.get(), [2]);
}

#[test]
fn several_clips_move_together() {
    let mut w = Window::open();
    w.doc.select(BTreeSet::from([0, 1, 2]));
    let before = [0, 1, 2].map(|key| w.clip(key).start);
    w.drag(w.on(1, 0.5), (15.0, 0.0), LEFT);
    let by = [0, 1, 2].map(|key| w.clip(key).start - before[key as usize]);
    assert!(by[0] > 0 && by[0] == by[1] && by[1] == by[2], "{by:?}");
}

#[test]
fn the_right_button_pans_and_its_click_opens_the_menu_of_the_clip() {
    let mut w = Window::open();
    let before = w.doc.axes.get();
    let at = w.on(2, 0.5);
    w.drag(at, (-100.0, -50.0), RIGHT);
    let after = w.doc.axes.get();
    assert!(near(
        after.start as i64,
        before.start as i64 + w.samples(100.0)
    ));
    assert_eq!(after.top, 50.0);
    assert!(w.tree.active_overlays().is_empty());
    assert_eq!(w.selected(), [0_u64; 0], "panning selects nothing");

    // Back to where the first track shows.
    w.drag(at, (0.0, 50.0), RIGHT);
    let at = w.on(2, 0.5);
    w.tree.pointer_down_button(at, RIGHT);
    w.tree.pointer_up_button(at, RIGHT);
    assert_eq!(w.tree.active_overlays().len(), 1);
    let update = w.frame();
    let rows = items(&update);
    assert!(rows.contains(&"Rename".to_string()), "{rows:?}");
}

fn items(update: &TreeUpdate) -> Vec<String> {
    update
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::MenuItem)
        .filter_map(|(_, n)| n.label().map(str::to_string))
        .collect()
}

#[test]
fn a_wheel_scrolls_and_zooms_at_the_pointer() {
    let mut w = Window::open();
    let at = w.on(2, 0.5);
    let wheel = |w: &mut Window, y, modifiers| {
        w.tree.dispatch_event(WidgetEvent::pointer_move(at));
        w.tree.dispatch_event(WidgetEvent::scroll(
            ScrollDelta::Lines { x: 0.0, y },
            modifiers,
        ));
        w.frame();
    };
    wheel(&mut w, 1.0, Modifiers::NONE);
    assert_eq!(w.doc.axes.get().top, 40.0);
    wheel(&mut w, 1.0, Modifiers::SHIFT);
    assert!(w.doc.axes.get().start > 0.0);
    let under = |axes: Axes| axes.sample(at.x - VIEW.x);
    let before = w.doc.axes.get();
    wheel(&mut w, -3.0, Modifiers::CTRL);
    let after = w.doc.axes.get();
    assert!(after.per_point < before.per_point);
    assert!((under(after) - under(before)).abs() < 1.0);
}

#[test]
fn a_finger_scrolls_the_view_and_moves_only_what_is_selected() {
    let mut w = Window::open();
    let before = w.clip(1);
    let swipe = |w: &mut Window, by: f32| {
        let at = w.on(1, 0.5);
        let finger = w.tree.new_contact();
        w.tree.touch_down(finger, at);
        for step in 1..=6 {
            let x = at.x + by * step as f32 / 6.0;
            w.tree.touch_move(finger, Point::new(x, at.y));
        }
        w.tree.touch_up(finger, Point::new(at.x + by, at.y));
        w.tree.advance_time(Duration::from_secs(5));
        w.frame();
        w.tree.assert_no_leaked_pointer_state();
    };
    swipe(&mut w, -60.0);
    assert!(w.doc.axes.get().start > 0.0);
    assert_eq!(w.clip(1), before);

    w.doc.select(BTreeSet::from([1]));
    let axes = w.doc.axes.get();
    swipe(&mut w, 30.0);
    assert_eq!(w.doc.axes.get(), axes);
    assert!(w.clip(1).start > before.start);
}

#[test]
fn the_keyboard_goes_from_clip_to_clip_through_the_whole_hour() {
    let mut w = Window::open();
    while w.read().is_none() {
        w.press(Key::Tab, Modifiers::NONE);
        w.press(Key::Home, Modifiers::NONE);
    }
    assert_eq!(w.read().as_deref(), Some("Kick 1"));
    w.press(Key::Enter, Modifiers::NONE);
    assert_eq!(w.selected(), [0]);
    for _ in 0..8 {
        w.press(Key::ArrowRight, Modifiers::NONE);
    }
    assert_eq!(w.read().as_deref(), Some("Kick 9"));
    assert!(w.doc.axes.get().start > 0.0, "the view follows");
    for _ in 0..TRACKS.len() - 1 {
        w.press(Key::ArrowDown, Modifiers::NONE);
    }
    let last = w.read().unwrap();
    assert!(last.starts_with("Effects"), "{last}");
    w.press(Key::Escape, Modifiers::NONE);
    assert_eq!(w.read(), None);
    w.press(Key::Escape, Modifiers::NONE);
    assert_eq!(w.selected(), [0_u64; 0]);
}

#[test]
fn the_keyboard_adds_to_the_selection_and_scrolls() {
    let mut w = Window::open();
    focus_on(&mut w, 1);
    w.press(Key::Enter, Modifiers::NONE);
    w.press(Key::ArrowRight, Modifiers::NONE);
    w.press(Key::Space, Modifiers::CTRL);
    assert_eq!(w.selected(), [1, 2]);
    w.press(Key::Space, Modifiers::CTRL);
    assert_eq!(w.selected(), [1]);
    for (key, back) in [
        (Key::ArrowRight, Key::ArrowLeft),
        (Key::ArrowDown, Key::ArrowUp),
    ] {
        let axes = w.doc.axes.get();
        w.press(key, Modifiers::COMMAND);
        assert_ne!(w.doc.axes.get(), axes);
        w.press(back, Modifiers::COMMAND);
        assert_eq!(w.doc.axes.get(), axes);
    }
}

/// At the closest, and at the end of the hour: half a sample is one.
#[test]
fn a_drag_goes_by_whole_samples() {
    let mut w = Window::open();
    let key = (0..CLIPS as u64)
        .filter(|&key| w.clip(key).track == 0)
        .max()
        .unwrap();
    let clip = w.clip(key);
    w.doc.look(Axes {
        start: clip.end() as f64 - 5.0,
        per_point: 1.0 / 40.0,
        ..w.doc.axes.get()
    });
    w.frame();
    w.drag(
        Point::new(VIEW.x + 100.0, w.on(key, 0.5).y),
        (65.0, 0.0),
        LEFT,
    );
    assert_eq!(w.clip(key).start, clip.start + 2);

    // One end sticks, the other one has nothing near.
    w.doc.snap.set(true);
    w.doc.playhead.set((w.clip(key).end() + 4) as f64);
    w.frame();
    w.drag(
        Point::new(VIEW.x + 100.0, w.on(key, 0.5).y),
        (155.0, 0.0),
        LEFT,
    );
    assert_eq!(w.clip(key).end() as f64, w.doc.playhead.get());
}

#[test]
fn alt_and_an_arrow_edit_and_say_it() {
    let mut w = Window::open();
    focus_on(&mut w, 1);
    let before = w.clip(1);
    let grid = w.doc.axes.get().grid();
    w.press(Key::ArrowRight, ALT);
    assert_eq!(w.clip(1).start, before.start + grid);
    assert_eq!(w.selected(), [1]);
    let said = w.heard_since(0);
    assert!(said[0].starts_with("Starts at 0:"), "{said:?}");

    w.press(Key::ArrowLeft, ALT | Modifiers::SHIFT);
    assert_eq!(w.clip(1).end(), before.end());
    w.press(Key::ArrowDown, ALT | Modifiers::SHIFT);
    assert_eq!(w.clip(1).start, before.start + 2 * grid);

    let seq = w.tree.announcements_since(0).last().unwrap().seq;
    w.press(Key::ArrowUp, ALT);
    assert_eq!(w.clip(1).track, 0);
    assert_eq!(w.heard_since(seq).last().unwrap(), "No room");
}

/// The keyboard on a clip, as a click with the menu leaves it.
fn focus_on(w: &mut Window, key: u64) {
    let update = w.frame();
    let (id, _) = find(&update, Role::ListBoxOption, &w.clip(key).name);
    ask(w, id, Action::Focus);
    w.frame();
    assert_eq!(w.read(), Some(w.clip(key).name));
}

fn find<'a>(
    update: &'a TreeUpdate,
    role: Role,
    name: &str,
) -> (NodeId, &'a teksilo::core::accesskit::Node) {
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == role && n.label() == Some(name))
        .unwrap_or_else(|| panic!("no {role:?} {name}"));
    (*id, node)
}

fn ask(w: &mut Window, id: NodeId, action: Action) {
    let mut ops = teksilo::core::window::NoopWindowOps;
    assert!(w.tree.dispatch_access_action(id, action, None, &mut ops));
}

#[test]
fn a_name_is_changed_in_place_and_escape_keeps_the_old_one() {
    let mut w = Window::open();
    focus_on(&mut w, 1);
    let view = w.tree.focused();
    for (keys, name) in [(Key::Escape, "Kick 2"), (Key::Enter, "Verse")] {
        w.press(Key::F2, Modifiers::NONE);
        w.settle();
        assert_ne!(w.tree.focused(), view, "the field has the focus");
        let field = w.tree.focused().unwrap();
        w.tree.type_text(field, "Verse");
        w.press(keys, Modifiers::NONE);
        assert_eq!(w.clip(1).name, name);
        assert!(w.doc.renaming.get().is_empty());
        assert_eq!(w.tree.focused(), view);
    }
}

#[test]
fn too_many_clips_are_read_as_tracks_and_enter_opens_one() {
    let mut w = Window::open();
    let update = w.frame();
    let (_, clip) = find(&update, Role::ListBoxOption, "Kick 2");
    assert!(clip.value().unwrap().contains("seconds"), "{clip:?}");
    assert_eq!(clip.is_selected(), Some(false));

    w.doc.show_all();
    let update = w.settle();
    let none = |role| update.nodes.iter().all(|(_, n)| n.role() != role);
    assert!(none(Role::ListBoxOption));
    let (id, _) = find(&update, Role::ListItem, "Snare, 84 clips");
    ask(&mut w, id, Action::Focus);
    assert_eq!(w.read().as_deref(), Some("Snare, 84 clips"));
    w.press(Key::Enter, Modifiers::NONE);
    w.settle();
    assert_eq!(w.read().as_deref(), Some("Snare 1"));

    // However large the window is.
    let doc = Document::new();
    doc.size.set(Size::new(12_000.0, 1600.0));
    doc.show_all();
    assert!(doc.crowded());
    assert!(
        doc.open_track(3)
            .is_some_and(|key| doc.clip(key).unwrap().track == 3)
    );
    assert!(!doc.crowded());
}

#[test]
fn a_reader_hears_where_a_dragged_clip_is_once_it_is_still() {
    let mut w = Window::open();
    let value = |update: &TreeUpdate| {
        let (_, clip) = find(update, Role::ListBoxOption, "Kick 2");
        clip.value().unwrap().to_string()
    };
    let before = value(&w.settle());
    let at = w.on(1, 0.5);
    w.tree.pointer_down_button(at, LEFT);
    w.tree.pointer_move(Point::new(at.x + 20.0, at.y));
    w.tree.pointer_move(Point::new(at.x + 40.0, at.y));
    assert_ne!(value(&w.settle()), before);
    w.press(Key::Escape, Modifiers::NONE);
    assert_eq!(value(&w.settle()), before);
}

#[test]
fn playing_moves_the_playhead_turns_the_page_and_says_where_it_stops() {
    let mut w = Window::open();
    let update = w.frame();
    let (play, _) = find(&update, Role::Button, "Play");
    ask(&mut w, play, Action::Click);
    w.frame();
    let walks = w.tree.a11y_walk_generation();
    for _ in 0..50 {
        w.tree.frame_tick().set(0.5);
        w.frame();
    }
    let at = w.doc.playhead.get() / RATE;
    assert!((25.0..26.0).contains(&at), "{at}");
    assert_eq!(
        w.tree.a11y_walk_generation(),
        walks,
        "no reader is disturbed"
    );
    let axes = w.doc.axes.get();
    for _ in 0..400 {
        w.tree.frame_tick().set(0.5);
    }
    assert!(w.doc.axes.get().start > axes.start, "the page turns");
    let update = w.frame();
    let (pause, _) = find(&update, Role::Button, "Pause");
    ask(&mut w, pause, Action::Click);
    let said = w.heard_since(0);
    assert!(said[0].starts_with("Stopped at 3:4"), "{said:?}");
}

#[test]
fn the_ruler_is_a_slider() {
    let mut w = Window::open();
    let update = w.frame();
    let (id, node) = find(&update, Role::Slider, "Playhead");
    assert_eq!(node.value(), Some("0:00"));
    let step = w.doc.axes.get().grid() as f64;
    ask(&mut w, id, Action::Increment);
    assert_eq!(w.doc.playhead.get(), step);
    let update = w.frame();
    let (_, node) = find(&update, Role::Slider, "Playhead");
    assert_eq!(node.numeric_value(), Some(step / RATE));
    w.tree.pointer_down_button(Point::new(450.0, 54.0), LEFT);
    w.tree.pointer_up_button(Point::new(450.0, 54.0), LEFT);
    assert!(near(w.doc.playhead.get() as i64, w.samples(300.0)));
}

#[test]
fn the_scroll_bars_and_the_view_say_the_same() {
    let mut w = Window::open();
    // The bar under the view: a press past its thumb turns a page.
    let at = Point::new(900.0, 714.0);
    w.tree.pointer_down_button(at, LEFT);
    w.tree.pointer_up_button(at, LEFT);
    w.tree.advance_time(Duration::from_secs(1));
    w.frame();
    let start = w.doc.axes.get().start;
    assert!(start > 0.0);
    // Near the end of the hour, where an `f32` of seconds loses samples, the
    // bar does not pull the view.
    let axes = Axes {
        start: LENGTH as f64 - 2e7 + 0.4,
        ..w.doc.axes.get()
    };
    w.doc.look(axes);
    w.frame();
    assert_eq!(axes.within(w.doc.size.get()), axes, "it is on the hour");
    assert_eq!(w.doc.axes.get(), axes);
}

#[test]
fn larger_text_makes_higher_tracks() {
    let mut w = Window::open();
    let lane = w.doc.axes.get().lane;
    w.tree.set_user_text_scale(1.5);
    w.frame();
    assert_eq!(w.doc.axes.get().lane, lane + 9.0);
}

/// What the picture costs, drawn by the window's own renderer.
struct Drawn {
    window: Window,
    renderer: Renderer,
    target: wgpu::TextureView,
    device: wgpu::Device,
}

impl Drawn {
    fn open() -> Option<Self> {
        let (renderer, device, _) = pollster::block_on(require_test_renderer("timeline"))?;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: SIZE.0,
                height: SIZE.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mut drawn = Self {
            window: Window::open(),
            renderer,
            target: texture.create_view(&Default::default()),
            device,
        };
        // Until the sounds are all on the GPU.
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let before = drawn.renders();
            std::thread::sleep(Duration::from_millis(300));
            drawn.frame();
            if before > 0 && drawn.renders() == before {
                return Some(drawn);
            }
            assert!(Instant::now() < end, "it never comes to rest");
        }
    }

    /// One frame. Returns the time of the window's thread in it.
    fn frame(&mut self) -> Duration {
        let (width, height) = SIZE;
        let began = Instant::now();
        let tree = &mut self.window.tree;
        tree.layout(SizeProposal::exact(width as f32, height as f32));
        let frame = tree.render();
        self.renderer
            .render(&frame, &self.target, 1.0, width, height, [0.0; 4]);
        tree.refresh_accessibility();
        let took = began.elapsed();
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        took
    }

    fn renders(&self) -> u64 {
        self.window.doc.view.get().map_or(0, |view| view.renders())
    }
}

#[test]
fn the_renderer_runs_for_the_picture_alone() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let doc = drawn.window.doc.clone();
    let renders = drawn.renders();
    for _ in 0..5 {
        drawn.frame();
    }
    assert_eq!(drawn.renders(), renders, "at rest");
    doc.playing.set(true);
    for _ in 0..20 {
        drawn.window.tree.frame_tick().set(0.05);
        drawn.frame();
    }
    assert!(doc.playhead.get() > 0.0);
    assert_eq!(drawn.renders(), renders, "playing");
    doc.playing.set(false);
    drawn.frame();

    let walks = drawn.window.tree.a11y_walk_generation();
    for _ in 0..20 {
        doc.pan(-7.0, 0.0);
        drawn.frame();
    }
    assert_eq!(drawn.renders(), renders + 20, "once for each step");
    assert_eq!(drawn.window.tree.a11y_walk_generation(), walks);
}

/// `cargo test -p timeline --release -- --ignored --nocapture`
#[test]
#[ignore = "a measure, for a release build on a real GPU"]
fn a_step_of_the_view_costs_the_window_less_than_two_milliseconds() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let doc = drawn.window.doc.clone();
    let median = |drawn: &mut Drawn, step: &dyn Fn(usize)| {
        let mut times: Vec<Duration> = (0..200)
            .map(|n| {
                step(n);
                drawn.frame()
            })
            .collect();
        times.sort();
        (times[100], times[190])
    };
    doc.show_all();
    drawn.frame();
    // A hair closer than the whole hour, so that there is where to go: all the
    // clips of the tracks that fit still show.
    doc.zoom(1.002, 0.0);
    let pan = median(&mut drawn, &|n| {
        doc.pan(if n % 2 == 0 { -1.0 } else { 1.0 }, 0.0);
    });
    let zoom = median(&mut drawn, &|n| {
        doc.zoom(if n % 2 == 0 { 1.001 } else { 1.0 / 1.001 }, 400.0);
    });
    doc.zoom(20.0, 400.0);
    let near = median(&mut drawn, &|n| {
        doc.pan(if n % 2 == 0 { -5.0 } else { 5.0 }, 0.0);
    });
    println!("{CLIPS} clips, median and 95th: pan {pan:?}, zoom {zoom:?}, near {near:?}");
    for (time, _) in [pan, zoom, near] {
        assert!(time < Duration::from_millis(2));
    }
}
