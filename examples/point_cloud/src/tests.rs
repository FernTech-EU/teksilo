// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The window used by hand, with the keyboard and by a screen reader, and what
//! it costs. Those that draw return early without an adapter.

use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use teksilo::canvas::Vec2;
use teksilo::core::accesskit::{Node, Role, TreeUpdate};
use teksilo::core::event::{PointerButton, ScrollDelta, WidgetEvent};
use teksilo::core::event_source::EventSource;
use teksilo::gpu::kit::testing;
use teksilo::prelude::*;

use crate::ScanWindow;
use crate::document::{Document, apart};
use crate::editor::Editor;
use crate::scan::{Dot, HIGHEST, SITE, Scanner, Tile, nearest, scan};

const SIZE: (u32, u32) = (1100, 720);
/// The top of the tower, which nothing hides.
const TOP: [f64; 2] = [62.0, 68.5];

struct Window {
    on: testing::Window,
    doc: Document,
    editor: Editor,
    /// The widget of the picture.
    picture: WidgetId,
}

impl Window {
    /// With a scan of this many points.
    fn open(points: usize) -> Self {
        let on = |window| testing::Window::without_gpu(window, intui::dark(), SIZE);
        Self::with(points, |window| Some(on(window))).unwrap()
    }

    /// One that draws, `None` without an adapter.
    fn drawn(points: usize) -> Option<Self> {
        Self::with(points, |window| {
            testing::Window::with_gpu(window, intui::dark(), SIZE)
        })
    }

    fn with(
        points: usize,
        open: impl FnOnce(ScanWindow) -> Option<testing::Window>,
    ) -> Option<Self> {
        let window = ScanWindow::new(Document::new(), false);
        let (doc, editor) = (window.doc.clone(), window.editor.clone());
        let on = open(window)?;
        scan(points).for_each(|tile| doc.add_tile(Arc::new(tile)));
        let editor = editor.get().expect("the window is built");
        let picture = editor.widget().expect("the picture is mounted");
        let mut window = Self {
            on,
            doc,
            editor,
            picture,
        };
        window.on.settle();
        Some(window)
    }

    fn size(&self) -> Size {
        self.editor.view.size()
    }

    /// A point of the picture, in the window.
    fn at(&self, at: Point) -> Point {
        let picture = self.on.tree.bounds(self.picture);
        Point::new(at.x + picture.x, at.y + picture.y)
    }

    /// The pixels of the picture.
    fn picture(&mut self) -> Vec<[u8; 3]> {
        let pixels = self.on.pixels();
        let from = self.at(Point::new(0.0, 0.0));
        let of_row = |y| (from.x.ceil() as u32..SIZE.0).map(move |x| (x, y));
        let all = (from.y.ceil() as u32..SIZE.1).flat_map(of_row);
        all.map(|(x, y)| pixels.at(x, y)).collect()
    }

    fn click(&mut self, at: Point) {
        // Not the second one of a double click.
        self.on.tree.advance_time(Duration::from_secs(1));
        let at = self.at(at);
        self.on.tree.pointer_move(at);
        self.on.tree.pointer_down_button(at, PointerButton::Primary);
        self.on.tree.pointer_up_button(at, PointerButton::Primary);
        self.on.settle();
        self.on.tree.assert_no_leaked_pointer_state();
    }

    fn press(&mut self, key: Key) {
        self.on.tree.press_key(key, Modifiers::NONE);
        self.on.settle();
    }

    /// Where the highest point of the tower is, and that point.
    fn top(&self) -> (Point, [f64; 3]) {
        let mut top = [0.0; 3];
        for tile in &*self.doc.tiles() {
            for dot in &tile.dots {
                if tile.origin[2] + f64::from(dot.at[2]) > top[2] {
                    top = [0, 1, 2].map(|n| tile.origin[n] + f64::from(dot.at[n]));
                }
            }
        }
        let at = self.doc.camera.get().project(top, self.size());
        (at.expect("before the camera"), top)
    }

    /// The name and the value of what a screen reader is on in the picture.
    fn read(&mut self) -> Option<(String, String)> {
        let update = self.on.frame();
        let node = |id| &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1;
        let on = node(node(update.focus).active_descendant()?);
        Some((on.label()?.to_string(), on.description()?.to_string()))
    }
}

fn options(update: &TreeUpdate) -> Vec<&Node> {
    let of_list = update.nodes.iter().map(|(_, node)| node);
    let options = of_list.filter(|n| n.role() == Role::ListBoxOption);
    options.filter(|n| has(n, "Measure")).collect()
}

/// A point a meter above the ground.
fn of_site(x: f64, y: f64) -> [f64; 3] {
    [SITE[0] + x, SITE[1] + y, SITE[2] + 1.0]
}

fn has(node: &Node, text: &str) -> bool {
    node.label().is_some_and(|label| label.contains(text))
}

// ── The scan ──

#[test]
fn a_scan_has_its_points_where_it_says() {
    let tiles: Vec<Tile> = scan(50_000).collect();
    let count: usize = tiles.iter().map(|tile| tile.dots.len()).sum();
    assert!((49_900..=50_000).contains(&count), "{count}");
    for dot in tiles.iter().flat_map(|tile| &tile.dots) {
        assert!(dot.at[2] > -5.0 && dot.at[2] < HIGHEST + 2.0, "{dot:?}");
        assert!(dot.light > 0.0 && dot.light <= 1.0, "{dot:?}");
    }
    let all = tiles.iter().flat_map(|tile| {
        let [x, y] = [0, 1].map(|n| tile.origin[n] - SITE[n]);
        let on_site = move |dot: &Dot| [x + f64::from(dot.at[0]), y + f64::from(dot.at[1])];
        tile.dots.iter().map(move |dot| (dot.at[2], on_site(dot)))
    });
    let (_, [x, y]) = all.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    assert!((x - TOP[0]).hypot(y - TOP[1]) < 1.0, "{x} {y}");
}

/// The boxes of the tiles spare points that do not count, and no other.
#[test]
fn the_nearest_point_is_the_one_of_all_the_points() {
    let w = Window::open(30_000);
    let (camera, size) = (w.doc.camera.get(), w.size());
    let (mut found, mut none) = (0, 0);
    for n in 0..120 {
        let at = Point::new((n % 12) as f32 * 69.0 + 20.0, (n / 12) as f32 * 71.0 + 10.0);
        let (ray, reach) = (camera.ray(at, size), 0.008_f64);
        let picked = nearest(&w.doc.tiles(), &ray, reach as f32);
        // Those in the cone, and how far along the ray.
        let mut first = f64::INFINITY;
        for tile in &*w.doc.tiles() {
            for dot in &tile.dots {
                let to: [f64; 3] =
                    std::array::from_fn(|n| tile.origin[n] + f64::from(dot.at[n]) - ray.from[n]);
                let along: f64 = (0..3).map(|n| to[n] * ray.direction[n]).sum();
                let beside = (to.iter().map(|v| v * v).sum::<f64>() - along * along).max(0.0);
                if along > 0.0 && beside.sqrt() <= reach * along {
                    first = first.min(along);
                }
            }
        }
        match picked {
            Some(at) => {
                let along = apart([ray.from, at]);
                // One of the same surface, nearer to the middle.
                assert!(
                    along >= first - 0.01 && along <= first * 1.011,
                    "{along} {first}"
                );
                found += 1;
            }
            None => {
                assert!(first.is_infinite(), "{first} is missed");
                none += 1;
            }
        }
    }
    assert!(found > 40 && none > 5, "{found} {none}");
}

#[test]
fn the_thread_gives_the_tiles_and_stops_when_nothing_listens() {
    let (send, tiles) = mpsc::channel();
    let give = move |tile: Arc<Tile>| {
        let _ = send.send(tile);
    };
    let scanner = Scanner { points: 20_000 };
    let listening = scanner.subscribe((), Arc::new(give.clone()));
    let first = tiles.recv_timeout(Duration::from_secs(20)).unwrap();
    assert!(!first.dots.is_empty());
    // The 63 others, and no more.
    for n in 1..64 {
        let next = tiles.recv_timeout(Duration::from_secs(20));
        assert!(next.is_ok(), "{n}");
    }
    drop(listening);

    // Large enough that it is not over before it is stopped.
    let (send, tiles) = mpsc::channel();
    let give = move |tile: Arc<Tile>| {
        let _ = send.send(tile);
    };
    let scanner = Scanner { points: 2_000_000 };
    let listening = scanner.subscribe((), Arc::new(give));
    tiles.recv_timeout(Duration::from_secs(20)).unwrap();
    drop(listening);
    // The thread drops its sender as it ends.
    assert!(tiles.iter().count() < 60);
}

// ── By hand ──

#[test]
fn two_clicks_measure_between_two_points_of_the_scan() {
    let mut w = Window::open(100_000);
    let (at, top) = w.top();
    w.click(at);
    let first = w.doc.first.get().expect("one end is put");
    assert!(apart([first, top]) < 1.0, "{first:?} {top:?}");
    assert_eq!(w.doc.measures.len(), 0);

    // On the ground.
    let ground = Point::new(at.x + 120.0, at.y + 300.0);
    w.on.tree.pointer_move(w.at(ground));
    let under = w.doc.under.get().expect("the point under the pointer");
    w.click(ground);
    let measure = w.doc.selected().expect("it is selected");
    assert_eq!(measure.ends, [first, under]);
    assert_eq!(w.doc.first.get(), None);
    let [a, b] = measure.ends;
    let (flat, up) = ((a[0] - b[0]).hypot(a[1] - b[1]), (a[2] - b[2]).abs());
    assert!((apart(measure.ends) - flat.hypot(up)).abs() < 1e-6);
    assert!(up > 25.0, "from the top of the tower: {up}");

    // Nothing is there: nothing is put.
    w.click(Point::new(5.0, 5.0));
    assert_eq!(w.doc.first.get(), None);
    w.click(at);
    w.press(Key::Escape);
    assert_eq!(w.doc.first.get(), None, "given up");
    assert_eq!(w.doc.measures.len(), 1);
}

/// An `f32` of these coordinates counts by half a meter.
#[test]
fn a_centimeter_is_measured_in_the_national_grid() {
    let doc = Document::new();
    let at = [SITE[0] + 80.123, SITE[1] + 80.456, SITE[2] + 3.0];
    doc.put(at);
    let measure = doc.put([at[0] + 0.01, at[1], at[2]]).unwrap();
    assert_eq!(measure.length(), "0.01 m");
    for tile in scan(20_000) {
        let counted = tile.dots.iter().flat_map(|dot| dot.at);
        assert!(counted.map(f32::abs).fold(0.0, f32::max) < 64.0);
    }
}

#[test]
fn the_wheel_zooms_at_the_point_under_the_pointer() {
    let mut w = Window::open(100_000);
    let (at, top) = w.top();
    w.on.tree.pointer_move(w.at(at));
    let before = w.doc.camera.get();
    let lines = ScrollDelta::Lines { x: 0.0, y: -3.0 };
    w.on.tree
        .dispatch_event(WidgetEvent::scroll(lines, Modifiers::NONE));
    let after = w.doc.camera.get();
    assert!(after.distance < before.distance);
    let now = after.project(top, w.size()).unwrap();
    assert!((now.x - at.x).hypot(now.y - at.y) < 2.0, "{now:?} {at:?}");
}

#[test]
fn a_click_on_a_length_selects_its_measure() {
    // The width of a text is known once it is drawn.
    let Some(mut w) = Window::drawn(50_000) else {
        return;
    };
    for y in [30.0, 110.0] {
        w.doc.put(of_site(50.0, y));
        w.doc.put(of_site(90.0, y));
    }
    w.on.settle();
    let (first, size) = (w.doc.all().remove(0), w.size());
    assert_ne!(w.doc.selected(), Some(first.clone()));
    let at = w.doc.camera.get().project(first.middle(), size).unwrap();
    w.click(Point::new(at.x + 15.0, at.y));
    assert_eq!(w.doc.selected(), Some(first.clone()));
    assert_eq!(w.doc.first.get(), None, "and puts no end");
    // As far as it goes for a user who asked for text twice as large.
    w.doc.selection.clear();
    w.on.tree.set_user_text_scale(2.0);
    w.on.settle();
    w.click(Point::new(at.x + 38.0, at.y));
    assert_eq!(w.doc.selected(), Some(first.clone()));
    w.on.tree.set_user_text_scale(1.0);
    w.on.settle();
    // Beside it, the scan is there.
    w.click(Point::new(at.x, at.y + 30.0));
    assert!(w.doc.first.get().is_some());
    // The second end may be behind a length.
    w.click(at);
    assert_eq!(w.doc.measures.len(), 3);
}

#[test]
fn of_lengths_over_one_another_a_click_takes_the_one_that_is_seen() {
    let Some(mut w) = Window::drawn(20_000) else {
        return;
    };
    let size = w.size();
    let camera = w.doc.camera.get();
    let ray = camera.ray(Point::new(420.0, 300.0), size);
    // Nearer, farther, nearer: neither the first nor the last of the list.
    for along in [150.0, 80.0, 120.0] {
        let [x, y, z] = ray.at(along);
        w.doc.put([x - 1.0, y, z]);
        w.doc.put([x + 1.0, y, z]);
    }
    w.on.settle();
    w.click(Point::new(420.0, 300.0));
    assert_eq!(w.doc.selected().map(|measure| measure.key), Some(2));
}

// ── The keyboard and a screen reader ──

#[test]
fn the_whole_scan_is_in_the_view_from_everywhere() {
    let w = Window::open(20_000);
    for size in [w.size(), Size::new(1040.0, 960.0), Size::new(340.0, 300.0)] {
        for turn in 0..12 {
            let mut camera = w.doc.whole(size);
            camera.yaw += f64::from(turn) * 0.55;
            for (x, y) in [(0.0, 0.0), (160.0, 0.0), (0.0, 160.0), (160.0, 160.0)] {
                let at = camera.project([SITE[0] + x, SITE[1] + y, SITE[2]], size);
                let at = at.expect("before the camera");
                let inside = Rect::new(0.0, 0.0, size.width, size.height).contains(at);
                assert!(inside, "{at:?} in {size:?}, turned {turn}");
            }
        }
    }
}

/// What is shown as the point under the pointer is not one of another view.
#[test]
fn the_point_shown_is_in_the_middle_after_a_flight() {
    let mut w = Window::open(100_000);
    w.on.tree.focus(w.picture);
    for _ in 0..6 {
        w.press(Key::ArrowLeft);
    }
    w.press(Key::M);
    w.press(Key::ArrowUp);
    w.press(Key::M);
    for keys in [&[Key::F][..], &[Key::Enter, Key::Enter]] {
        let (camera, under) = (w.doc.camera.get(), w.doc.under.get());
        assert!(under.is_some());
        keys.iter().for_each(|key| w.press(*key));
        w.on.tree.advance_time(Duration::from_secs(1));
        assert!(w.doc.camera.get() != camera);
        let size = w.size();
        let middle = Point::new(size.width / 2.0, size.height / 2.0);
        assert_eq!(w.doc.under.get(), w.doc.pick(middle, 6.0, size));
        assert_ne!(w.doc.under.get(), under);
    }
    // With the pointer elsewhere there is none to show.
    w.doc.point_at(None);
    w.editor.go_to(&w.doc.selected().unwrap());
    w.on.tree.advance_time(Duration::from_secs(1));
    w.editor.whole(false);
    w.on.tree.advance_time(Duration::from_secs(1));
    assert_eq!(w.doc.under.get(), None);
    // The keyboard has its own, without a pointer that came before.
    w.press(Key::F);
    w.on.tree.advance_time(Duration::from_secs(1));
    assert!(w.doc.under.get().is_some());
}

#[test]
fn the_keyboard_measures_travels_and_removes() {
    let mut w = Window::open(100_000);
    w.on.tree.focus(w.picture);
    for _ in 0..2 {
        w.press(Key::M);
        assert!(w.doc.first.get().is_some());
        w.press(Key::ArrowLeft);
        let under = w.doc.under.get();
        assert!(under.is_some(), "what M is about to take is shown");
        w.press(Key::M);
        assert_eq!(w.doc.selected().map(|m| m.ends[1]), under);
    }
    assert_eq!(w.doc.measures.len(), 2);
    assert_eq!(w.read(), None, "the arrows have the camera");

    w.press(Key::Enter);
    let (name, said) = w.read().expect("inside");
    assert_eq!(name, "Measure 2");
    let measure = w.doc.selected().unwrap();
    // No reader on Linux or macOS says the value of an object.
    assert!(said.contains(&measure.parts()), "{said}");
    w.press(Key::PageUp);
    assert_eq!(w.read().unwrap().0, "Measure 1");
    // The one the keyboard is on, which is not the selected one.
    w.press(Key::Delete);
    let left = w.doc.all();
    assert_eq!(left, [measure]);
    assert_eq!(w.read().unwrap().0, "Measure 2");
    let camera = w.doc.camera.get();
    w.press(Key::Enter);
    w.on.tree.advance_time(Duration::from_secs(1));
    assert!(w.doc.camera.get() != camera, "it is gone to");
    w.press(Key::Delete);
    assert_eq!((w.doc.measures.len(), w.read()), (0, None));
    w.press(Key::Delete);
}

#[test]
fn a_screen_reader_has_the_measures_of_the_picture() {
    let mut w = Window::open(50_000);
    assert!(options(&w.on.settle()).is_empty());
    let (at, _) = w.top();
    w.click(at);
    w.click(Point::new(at.x + 120.0, at.y + 300.0));
    let update = w.on.settle();
    let options = options(&update);
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].is_selected(), Some(true));
    assert!(options[0].bounds().is_some());
}

// ── What is drawn ──

/// A tile a picture, then nothing.
#[test]
fn the_scan_is_drawn_as_it_comes_and_the_window_rests() {
    let Some(mut w) = Window::drawn(60_000) else {
        return;
    };
    let size = w.size();
    for _ in 0..70 {
        w.on.frame();
    }
    let renders = w.editor.view.renders();
    w.on.settle();
    assert_eq!(w.editor.view.renders(), renders, "at rest");

    // Everywhere the application finds a point, there is one.
    let pixels = w.on.pixels();
    let dark = w.at(Point::new(5.0, 5.0));
    let dark = pixels.at(dark.x as u32, dark.y as u32);
    let mut seen = 0;
    for n in 0..200 {
        let at = Point::new((n % 20) as f32 * 40.0 + 10.0, (n / 20) as f32 * 70.0 + 20.0);
        let Some(point) = w.doc.pick(at, 6.0, size) else {
            continue;
        };
        let on = w.doc.camera.get().project(point, size).unwrap();
        // One cut by the edge of the view may have no pixel.
        if on.x < 2.0 || on.y < 2.0 || on.x > size.width - 2.0 || on.y > size.height - 2.0 {
            continue;
        }
        let on = w.at(on);
        assert_ne!(pixels.at(on.x as u32, on.y as u32), dark, "{on:?}");
        seen += 1;
    }
    assert!(seen > 80, "{seen}");
}

#[test]
fn the_picture_is_lighter_while_the_camera_moves() {
    let Some(mut w) = Window::drawn(150_000) else {
        return;
    };
    for _ in 0..70 {
        w.on.frame();
    }
    // From far, where the points are dense.
    let mut camera = w.doc.camera.get();
    camera.distance = 800.0;
    w.doc.camera.set(camera);
    w.on.frame();
    let moving = w.picture();
    let renders = w.editor.view.renders();
    std::thread::sleep(Duration::from_millis(170));
    for _ in 0..3 {
        w.on.frame();
    }
    let still = w.picture();
    assert_eq!(w.editor.view.renders() - renders, 1);
    let differ = moving.iter().zip(&still).filter(|(a, b)| a != b).count();
    assert!(differ > 5_000, "the same points: {differ}");
    // Fewer, and no hole for it.
    let [moving, still] = [moving, still].map(|picture| {
        let covered = picture.iter().filter(|at| at.iter().any(|v| *v > 60));
        covered.count() as f32
    });
    assert!((0.95..1.05).contains(&(moving / still)), "{moving} {still}");
}

/// A point that is left out is missed where they are far apart.
#[test]
fn the_picture_has_all_its_points_seen_from_near() {
    let Some(mut w) = Window::drawn(150_000) else {
        return;
    };
    for _ in 0..70 {
        w.on.frame();
    }
    for (distance, pitch) in [(190.0, 0.55), (30.0, 0.2), (12.0, 1.2), (3.0, 0.1)] {
        let mut camera = w.doc.camera.get();
        (camera.distance, camera.pitch) = (distance, pitch);
        w.doc.camera.set(camera);
        w.on.frame();
        let moving = w.picture();
        std::thread::sleep(Duration::from_millis(170));
        for _ in 0..3 {
            w.on.frame();
        }
        assert!(moving == w.picture(), "from {distance} m");
    }
}

/// The tiles that are not drawn have no point in the view.
#[test]
fn a_tile_that_does_not_show_has_no_point_in_the_view() {
    let w = Window::open(30_000);
    let size = w.size();
    let (mut shown, mut not) = (0, 0);
    for n in 0..60 {
        let mut camera = w.doc.camera.get();
        (camera.yaw, camera.pitch) = (f64::from(n) * 0.7, 0.05 + f64::from(n % 5) * 0.3);
        camera.distance = [2.0, 20.0, 90.0][n as usize % 3];
        camera.target[0] += f64::from(n % 7) * 15.0 - 45.0;
        for tile in &*w.doc.tiles() {
            let inside = tile.dots.iter().any(|dot| {
                let at: [f64; 3] = std::array::from_fn(|n| tile.origin[n] + f64::from(dot.at[n]));
                camera.project(at, size).is_some_and(|at| {
                    (0.0..size.width).contains(&at.x) && (0.0..size.height).contains(&at.y)
                })
            });
            match tile.shows(&camera, size) {
                true => shown += 1,
                false => {
                    assert!(!inside, "a tile is missing");
                    not += 1;
                }
            }
        }
    }
    assert!(shown > 500 && not > 1000, "{shown} {not}");
}

#[test]
fn the_picture_shows_which_measure_the_keyboard_is_on() {
    let Some(mut w) = Window::drawn(20_000) else {
        return;
    };
    for y in [30.0, 110.0] {
        w.doc.put(of_site(50.0, y));
        w.doc.put(of_site(90.0, y));
    }
    w.on.tree.focus(w.picture);
    for _ in 0..70 {
        w.on.frame();
    }
    // How much of the picture changes around each length.
    let changes = |w: &mut Window, keys: &[Key]| {
        let before = w.on.pixels();
        keys.iter().for_each(|key| w.press(*key));
        let after = w.on.pixels();
        let camera = w.doc.camera.get();
        let measures = w.doc.all();
        measures
            .iter()
            .map(|measure| {
                let at = w.at(camera.project(measure.middle(), w.size()).unwrap());
                let near = (0..80).flat_map(|x| (0..30).map(move |y| (x, y)));
                let (x, y) = (at.x as u32 - 40, at.y as u32 - 15);
                let differ =
                    |(h, v): &(u32, u32)| before.at(x + h, y + v) != after.at(x + h, y + v);
                near.filter(differ).count()
            })
            .collect::<Vec<_>>()
    };
    // The selected one, then the other, and neither.
    let on = changes(&mut w, &[Key::Enter]);
    assert!(on[0] == 0 && on[1] > 20, "{on:?}");
    let on = changes(&mut w, &[Key::PageUp]);
    assert!(on[0] > 20 && on[1] > 20, "{on:?}");
    let on = changes(&mut w, &[Key::Escape]);
    assert!(on[0] > 20 && on[1] == 0, "{on:?}");
}

/// `cargo test -p point-cloud --release -- --ignored --nocapture`
#[test]
#[ignore = "a measure, for a release build on a real GPU"]
fn what_five_million_points_cost_the_window() {
    let Some(mut w) = Window::drawn(5_000_000) else {
        return;
    };
    let mut tiles: Vec<Duration> = (0..70).map(|_| w.on.timed_frame()).collect();
    tiles.sort();
    println!(
        "a picture with a new tile: {:?}, at most {:?}",
        tiles[35], tiles[69]
    );

    let (doc, size) = (w.doc.clone(), w.size());
    let mut measure = |what: &str, step: &dyn Fn(usize)| {
        // On the thread of the window, and with the GPU.
        let mut times: [Vec<Duration>; 2] = Default::default();
        for n in 0..100 {
            step(n);
            let began = Instant::now();
            times[0].push(w.on.timed_frame());
            times[1].push(began.elapsed());
        }
        times.iter_mut().for_each(|times| times.sort());
        let [thread, all] = times.map(|times| times[50]);
        println!("{what}: {thread:?}, with the GPU {all:?}");
        thread
    };
    let moving = measure("a step of the camera", &|_| {
        let mut camera = doc.camera.get();
        camera.orbit(Vec2::new(1.0, 0.0));
        doc.camera.set(camera);
    });
    for distance in [80.0, 40.0, 10.0] {
        measure(&format!("a step, from {distance} m"), &|n| {
            let mut camera = doc.camera.get();
            (camera.distance, camera.pitch) = (distance, 0.15);
            camera.orbit(Vec2::new(0.01 * n as f32, 0.0));
            doc.camera.set(camera);
        });
    }
    // Most of these are still.
    doc.camera.set(Document::new().camera.get());
    measure("the full picture", &|n| {
        doc.under.set(Some([SITE[0], SITE[1], n as f64]));
    });
    let started = Instant::now();
    for n in 0..100 {
        doc.pick(Point::new(n as f32 * 8.0, 360.0), 6.0, size);
    }
    let pick = started.elapsed() / 100;
    println!("the point under the pointer: {pick:?}");
    assert!(moving < Duration::from_millis(8));
    assert!(pick < Duration::from_millis(8));
}
