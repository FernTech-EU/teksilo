// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The window used by hand, with the keyboard and by a screen reader, and what
//! it costs. Those that draw return early without an adapter.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use teksilo::core::WidgetTree;
use teksilo::core::accessibility::audit::logical_bounds;
use teksilo::core::accesskit::{Node, NodeId, Role, TreeUpdate};
use teksilo::core::event::{PointerButton, ScrollDelta, WidgetEvent};
use teksilo::core::event_source::TreeAppContext;
use teksilo::core::window::NoopWindowOps;
use teksilo::gpu::{GpuImage, GpuViewHandle, wgpu};
use teksilo::prelude::*;
use teksilo_render::Renderer;
use teksilo_render::gpu_reclaim::gpu_turn;
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};
use teksilo_text::SharedTypesetter;

use crate::editor::{Editor, Level};
use crate::plan::{Kind, NUMBERS, Plan, STREETS, Wall, touches};
use crate::{PlanWindow, print, write_png};

const SIZE: (u32, u32) = (1100, 720);

struct Window {
    tree: WidgetTree,
    editor: Editor,
    typesetter: SharedTypesetter,
    view: GpuViewHandle,
}

impl Window {
    fn open() -> Self {
        let editor = Editor::new(Plan::new());
        let window = PlanWindow::new(editor.clone());
        let view = window.view.clone();
        let typesetter = SharedTypesetter::new_with_default_font();
        let mut tree = WidgetTree::new()
            .with_theme(intui::light())
            .with_text_backend(typesetter.as_text_backend());
        // The text of the notes, as the event loop gives it.
        let mut state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        state.insert(
            TypeId::of::<SharedTypesetter>(),
            Box::new(typesetter.clone()),
        );
        tree.set_app_context(Rc::new(TreeAppContext::empty().with_app_state(state)));
        tree.add(window);
        // The simulated clock from the start, never the real one.
        tree.advance_time(Duration::from_millis(1));
        let size = SizeProposal::exact(SIZE.0 as f32, SIZE.1 as f32);
        tree.layout(size);
        let mut window = Self {
            tree,
            editor,
            typesetter,
            view: view.get().expect("the window is built").clone(),
        };
        window.frame();
        window
    }

    fn frame(&mut self) -> TreeUpdate {
        let size = SizeProposal::exact(SIZE.0 as f32, SIZE.1 as f32);
        self.tree.layout(size);
        self.tree.render();
        self.tree.sync_accessibility()
    }

    /// What the view does by itself once it is still.
    fn settle(&mut self) -> TreeUpdate {
        self.frame();
        self.tree.run_mount_actions(&mut NoopWindowOps);
        self.tree.advance_time(Duration::from_millis(200));
        self.frame()
    }

    /// A point of the plan, in the window.
    fn at(&self, x: f32, y: f32) -> Point {
        let view = self.tree.bounds(self.editor.scene.get().unwrap());
        let at = self.editor.camera.to_view().apply_point(Point::new(x, y));
        Point::new(at.x + view.x, at.y + view.y)
    }

    fn middle(&self, wall: usize) -> Point {
        let Rect {
            x,
            y,
            width,
            height,
        } = self.editor.plan.wall(wall).rect;
        self.at(x + width / 2.0, y + height / 2.0)
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.tree.press_key(key, modifiers);
        self.frame();
    }

    fn click(&mut self, at: Point, modifiers: Modifiers) {
        // Not the second one of a double click.
        self.tree.advance_time(Duration::from_secs(1));
        let left = PointerButton::Primary;
        self.tree
            .dispatch_event(WidgetEvent::pointer_down(at, left, modifiers));
        self.tree
            .dispatch_event(WidgetEvent::pointer_up(at, left, modifiers));
        self.frame();
        self.tree.assert_no_leaked_pointer_state();
    }

    fn drag(&mut self, from: Point, by: (f32, f32)) {
        self.tree.pointer_move(from);
        self.tree.pointer_down_button(from, PointerButton::Primary);
        for part in [0.25, 0.5, 0.75, 1.0] {
            let at = Point::new(from.x + by.0 * part, from.y + by.1 * part);
            self.tree.pointer_move(at);
            self.frame();
        }
        let to = Point::new(from.x + by.0, from.y + by.1);
        self.tree.pointer_up_button(to, PointerButton::Primary);
        self.frame();
        self.tree.assert_no_leaked_pointer_state();
    }

    /// The name of what a screen reader is on in the drawing.
    fn read(&mut self) -> Option<String> {
        let update = self.frame();
        let node = |id| &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1;
        let on = node(update.focus).active_descendant()?;
        Some(node(on).label().unwrap().to_string())
    }

    /// The keyboard to the drawing, and to its first object.
    fn enter_the_drawing(&mut self) {
        for _ in 0..30 {
            self.press(Key::Tab, Modifiers::NONE);
            self.press(Key::Home, Modifiers::NONE);
            if self.read().is_some() {
                return;
            }
        }
        panic!("no Tab stop has objects");
    }
}

fn named<'a>(update: &'a TreeUpdate, role: Role, name: &str) -> &'a (NodeId, Node) {
    let mut nodes = update.nodes.iter();
    let node = nodes.find(|(_, n)| n.role() == role && n.label() == Some(name));
    node.unwrap_or_else(|| panic!("no {role:?} {name}"))
}

/// The first wall of a kind in a house.
fn wall(plan: &Plan, house: usize, kind: Kind) -> usize {
    let mut walls = plan.houses()[house].walls.clone();
    walls.find(|&w| plan.wall(w).kind == kind).unwrap()
}

// ── The plan ──

#[test]
fn a_hundred_thousand_walls_and_the_houses_of_an_area() {
    let plan = Plan::new();
    assert!(plan.walls().len() > 100_000, "{}", plan.walls().len());
    assert_eq!(plan.houses().len(), STREETS * NUMBERS);
    let all = plan.extent();
    for area in [
        Rect::new(-50.0, -50.0, 60.0, 60.0),
        Rect::new(3000.0, 600.0, 1500.0, 2000.0),
        Rect::new(all.right() - 10.0, all.bottom() - 10.0, 500.0, 500.0),
        Rect::new(all.right() + 10.0, 0.0, 500.0, 500.0),
        all,
    ] {
        let found: Vec<usize> = plan.houses_in(area).collect();
        let houses = 0..plan.houses().len();
        let expected: Vec<usize> = houses
            .filter(|&h| touches(plan.house_rect(h), area))
            .collect();
        assert_eq!(found, expected, "{area:?}");
    }
}

#[test]
fn a_wall_is_in_its_house() {
    let plan = Plan::new();
    for (house, it) in plan.houses().iter().enumerate().step_by(7) {
        let rect = plan.house_rect(house);
        for wall in it.walls.clone() {
            assert!(touches(plan.wall(wall).rect, rect), "{wall} of {house}");
        }
    }
}

/// The sheet has a place for each length that is on the plan, and gives up
/// those that are no longer.
#[test]
fn a_full_sheet_forgets_the_lengths_that_are_gone() {
    let plan = Plan::new();
    let Wall { rect, .. } = plan.wall(0);
    for width in 0..400 {
        plan.lift(0);
        let width = 201.0 + width as f32;
        plan.put_back(0, Rect { width, ..rect });
        let length = plan.wall(0).length();
        assert!(plan.lengths().contains(&length), "{length}");
        assert!(plan.lengths().len() <= crate::plan::LENGTHS);
    }
    let lengths = plan.lengths();
    for wall in plan.walls().iter() {
        assert!(lengths.contains(&wall.length()));
    }
}

// ── By hand ──

#[test]
fn a_picked_wall_is_in_the_scene_and_moves_by_whole_units() {
    let mut w = Window::open();
    let plan = w.editor.plan.clone();
    let window = wall(&plan, 0, Kind::Window);
    let before = plan.wall(window).rect;
    w.editor.picked(Some(window), false);
    w.settle();
    assert!(plan.is_lifted(window));
    assert_eq!(w.editor.model.len(), 1);

    // By the middle of the wall, which is its frame too: it is thin.
    let from = w.middle(window);
    w.drag(from, (20.0, 12.0));
    w.press(Key::Escape, Modifiers::NONE);
    assert!(!plan.is_lifted(window));
    assert_eq!(w.editor.model.len(), 0);
    let after = plan.wall(window).rect;
    // 20 points at a zoom of 0.8.
    let moved = Rect::new(
        before.x + 25.0,
        before.y + 15.0,
        before.width,
        before.height,
    );
    assert_eq!(after, moved);
}

#[test]
fn an_edge_resizes_it_and_its_length_has_a_label() {
    let mut w = Window::open();
    let plan = w.editor.plan.clone();
    let window = wall(&plan, 0, Kind::Window);
    let before = plan.wall(window).rect;
    w.editor.picked(Some(window), false);
    w.settle();
    let y = before.y + before.height / 2.0;
    let edge = w.at(before.right() + 2.0, y);
    w.drag(edge, (16.0, 0.0));
    w.press(Key::Escape, Modifiers::NONE);
    let after = plan.wall(window);
    let wider = Rect {
        width: before.width + 20.0,
        ..before
    };
    assert_eq!(after.rect, wider);
    assert!(plan.lengths().contains(&after.length()));
}

#[test]
fn shift_adds_a_wall_and_a_click_on_nothing_puts_them_back() {
    let mut w = Window::open();
    let plan = w.editor.plan.clone();
    let (a, b) = (wall(&plan, 0, Kind::Window), wall(&plan, 0, Kind::Door));
    w.editor.picked(Some(a), false);
    w.editor.picked(Some(b), true);
    w.settle();
    assert!(plan.is_lifted(a) && plan.is_lifted(b));
    // One that is picked is in the scene, which answers the click by itself.
    let asked = w.editor.ask.get().count;
    w.click(w.middle(a), Modifiers::SHIFT);
    assert!(!plan.is_lifted(a) && plan.is_lifted(b));
    w.editor.picked(Some(a), false);
    assert!(plan.is_lifted(a) && !plan.is_lifted(b));
    assert_eq!(w.editor.ask.get().count, asked);

    // Nothing of the scene is there: the GPU is asked.
    w.click(w.at(-20.0, 200.0), Modifiers::NONE);
    let ask = w.editor.ask.get();
    assert_eq!((ask.count, ask.adds), (asked + 1, false));
    assert!((ask.at.x + 20.0).abs() < 0.1 && (ask.at.y - 200.0).abs() < 0.1);
    w.editor.picked(None, true);
    assert!(plan.is_lifted(a), "added to, it stays");
    w.editor.picked(None, false);
    assert!(!plan.is_lifted(a));
}

/// The GPU answers a few frames later, and the user has not waited.
#[test]
fn an_answer_that_comes_too_late_picks_nothing() {
    let mut w = Window::open();
    let plan = w.editor.plan.clone();
    let [window, door] = [Kind::Window, Kind::Door].map(|kind| wall(&plan, 0, kind));
    let ask = |w: &mut Window, wall, keys| {
        w.click(w.middle(wall), keys);
        w.editor.ask.get()
    };

    let first = ask(&mut w, window, Modifiers::NONE);
    w.press(Key::Escape, Modifiers::NONE);
    w.editor.answered(first, Some(window));
    assert!(!plan.is_lifted(window), "put back before it was picked");

    let first = ask(&mut w, window, Modifiers::NONE);
    let second = ask(&mut w, door, Modifiers::NONE);
    w.editor.answered(second, Some(door));
    w.editor.answered(first, Some(window));
    assert!(plan.is_lifted(door) && !plan.is_lifted(window));

    w.editor.selection.clear();
    let first = ask(&mut w, window, Modifiers::NONE);
    let second = ask(&mut w, door, Modifiers::SHIFT);
    w.editor.answered(first, Some(window));
    w.editor.answered(second, Some(door));
    assert!(plan.is_lifted(door) && plan.is_lifted(window), "both");
}

#[test]
fn a_drag_on_the_drawing_pans_and_the_wheel_zooms_at_the_pointer() {
    let mut w = Window::open();
    let camera = w.editor.camera.clone();
    let before = (camera.pan_x.get(), camera.pan_y.get());
    w.drag(w.at(300.0, 300.0), (-50.0, -30.0));
    w.tree.advance_time(Duration::from_secs(5));
    assert!(camera.pan_x.get() < before.0 && camera.pan_y.get() < before.1);
    assert_eq!(w.editor.model.len(), 0);

    let (zoom, at) = (camera.zoom.get(), w.at(300.0, 300.0));
    w.tree.dispatch_event(WidgetEvent::pointer_move(at));
    w.tree.dispatch_event(WidgetEvent::scroll_at(
        ScrollDelta::Lines { x: 0.0, y: -1.0 },
        Modifiers::CTRL,
        at,
    ));
    w.tree.advance_time(Duration::from_secs(5));
    assert!(
        camera.zoom.get() > zoom,
        "{} is not over {zoom}",
        camera.zoom.get()
    );
    let (now, still) = (w.at(300.0, 300.0), 0.1);
    assert!(
        (now.x - at.x).abs() < still && (now.y - at.y).abs() < still,
        "{now:?} {at:?}"
    );
}

// ── Notes ──

#[test]
fn a_note_is_written_where_it_appears_and_removed_by_its_button() {
    let mut w = Window::open();
    w.editor.add_note();
    w.settle();
    w.settle();
    let field = w.tree.focused().expect("the note has the focus");
    w.tree.type_text(field, "Too narrow");
    let update = w.settle();
    let written = update.nodes.iter().any(|(_, n)| {
        n.role() == Role::TextRun && n.value().is_some_and(|v| v.contains("Too narrow"))
    });
    assert!(written, "the text is in the note");

    let (button, _) = named(&update, Role::Button, "Remove the note");
    let Rect {
        x,
        y,
        width,
        height,
    } = logical_bounds(&update)[button];
    w.click(
        Point::new(x + width / 2.0, y + height / 2.0),
        Modifiers::NONE,
    );
    assert_eq!(w.editor.model.len(), 0);
}

// ── The keyboard and a screen reader ──

#[test]
fn enter_goes_into_a_street_a_house_and_a_wall_and_escape_comes_back() {
    let mut w = Window::open();
    w.editor.camera.look_at(w.editor.plan.extent());
    w.settle();
    assert_eq!(w.editor.level(), Level::Streets);
    w.enter_the_drawing();
    assert_eq!(w.read().as_deref(), Some("Street 1, 96 houses"));
    w.press(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(w.read().as_deref(), Some("Street 2, 96 houses"));
    w.press(Key::Enter, Modifiers::NONE);
    w.settle();
    assert_eq!(w.editor.level(), Level::Houses);
    assert_eq!(w.read().as_deref(), Some("Street 2, number 1"));
    w.press(Key::ArrowRight, Modifiers::NONE);
    w.press(Key::Enter, Modifiers::NONE);
    w.settle();
    assert_eq!(w.editor.level(), Level::Walls);
    assert_eq!(w.read().as_deref(), Some("Bearing wall"));

    let drawing = w.tree.focused();
    let plan = w.editor.plan.clone();
    let wall = w.editor.current.get().unwrap() as usize;
    let before = plan.wall(wall).rect;
    w.press(Key::Enter, Modifiers::NONE);
    w.settle();
    assert!(plan.is_lifted(wall));
    assert_eq!(w.tree.focused(), w.editor.scene.get());
    w.press(Key::ArrowDown, Modifiers::ALT);
    w.press(Key::Escape, Modifiers::NONE);
    w.settle();
    assert_eq!(w.tree.focused(), drawing);
    assert_eq!(plan.wall(wall).rect.y, before.y + 1.0);
    assert_eq!(w.read().as_deref(), Some("Bearing wall"), "where it was");
    w.press(Key::Escape, Modifiers::NONE);
    assert_eq!(w.read(), None);
}

#[test]
fn the_objects_are_where_the_walls_are_and_say_their_size() {
    let mut w = Window::open();
    let plan = w.editor.plan.clone();
    let window = wall(&plan, 0, Kind::Window);
    w.editor.camera.look_at(plan.house_rect(0));
    let update = w.settle();
    let (_, node) = named(&update, Role::ListBoxOption, "Window");
    assert_eq!(node.value(), Some("1.50 m by 0.30 m"));
    assert_eq!(node.is_selected(), Some(false));
    w.editor.picked(Some(window), false);
    let update = w.settle();
    let (_, node) = named(&update, Role::ListBoxOption, "Window");
    assert_eq!(node.is_selected(), Some(true));
}

#[test]
fn an_arrow_at_the_edge_of_the_view_scrolls() {
    let mut w = Window::open();
    w.enter_the_drawing();
    let pan = w.editor.camera.pan_y.get();
    for _ in 0..40 {
        w.press(Key::ArrowDown, Modifiers::NONE);
        w.settle();
    }
    assert!(w.editor.camera.pan_y.get() < pan);
    assert!(w.read().is_some(), "it is still on something");
}

#[test]
fn plus_and_minus_zoom_and_command_scrolls() {
    let mut w = Window::open();
    w.enter_the_drawing();
    let camera = w.editor.camera.clone();
    let before = (camera.zoom.get(), camera.pan_x.get(), camera.pan_y.get());
    w.press(Key::Character('+'), Modifiers::NONE);
    assert!((camera.zoom.get() - before.0 * 1.5).abs() < 1e-3);
    w.press(Key::Character('-'), Modifiers::NONE);
    assert!((camera.zoom.get() - before.0).abs() < 1e-3);
    assert!((camera.pan_x.get() - before.1).abs() < 0.1);
    w.press(Key::ArrowRight, Modifiers::COMMAND);
    assert!(camera.pan_x.get() < before.1 - 100.0);
    w.press(Key::ArrowLeft, Modifiers::COMMAND);
    assert!((camera.pan_x.get() - before.1).abs() < 0.1);
}

// ── What is drawn ──

struct Drawn {
    window: Window,
    renderer: Renderer,
    atlas: u64,
    texture: wgpu::Texture,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Drawn {
    fn open() -> Option<Self> {
        let (renderer, device, queue) = pollster::block_on(require_test_renderer("floor plan"))?;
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
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mut drawn = Self {
            window: Window::open(),
            renderer,
            atlas: 0,
            texture,
            device,
            queue,
        };
        for _ in 0..3 {
            drawn.frame();
        }
        Some(drawn)
    }

    /// One frame. Returns the time of the window's thread in it.
    fn frame(&mut self) -> Duration {
        let (width, height) = SIZE;
        let began = Instant::now();
        let tree = &mut self.window.tree;
        tree.layout(SizeProposal::exact(width as f32, height as f32));
        let frame = tree.render();
        let atlas = self.window.typesetter.bridge().borrow_mut();
        let atlas = { atlas }.atlas_info(self.atlas);
        if !atlas.pixels.is_empty() {
            self.renderer
                .upload_atlas(atlas.width, atlas.height, &atlas.pixels);
            self.atlas = atlas.version;
        }
        let target = self.texture.create_view(&Default::default());
        self.renderer
            .render(&frame, &target, 1.0, width, height, [0.0; 4]);
        tree.refresh_accessibility();
        let took = began.elapsed();
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        took
    }

    /// Turn the event loop until the answer of the GPU is there.
    fn turn_until(&self, done: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(60);
        while !done() {
            assert!(Instant::now() < end, "no answer");
            gpu_turn(Instant::now());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn export(&self, width: u32, height: u32) -> GpuImage {
        let image = Rc::new(RefCell::new(None));
        let to = image.clone();
        print(
            &self.window.editor,
            &self.window.view,
            (width, height),
            move |given| *to.borrow_mut() = Some(given.expect("an image")),
        );
        self.turn_until(|| image.borrow().is_some());
        image.take().unwrap()
    }

    fn pixels(&mut self) -> Vec<u8> {
        self.frame();
        read_texture_rgba(&self.device, &self.queue, &self.texture, SIZE.0, SIZE.1)
    }

    /// The color of the window at a point of the plan.
    fn color(&self, pixels: &[u8], x: f32, y: f32) -> [u8; 3] {
        let at = self.window.at(x, y);
        let at = (at.y as u32 * SIZE.0 + at.x as u32) as usize * 4;
        [pixels[at], pixels[at + 1], pixels[at + 2]]
    }
}

#[test]
fn a_click_picks_the_wall_the_gpu_finds() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let plan = drawn.window.editor.plan.clone();
    let partition = wall(&plan, 0, Kind::Partition);
    let at = drawn.window.middle(partition);
    // Four pixels beside it: a thin wall is taken from a little further.
    for off in [0.0, 4.0] {
        let at = Point::new(at.x, at.y + off);
        drawn.window.click(at, Modifiers::NONE);
        drawn.frame();
        drawn.turn_until(|| plan.is_lifted(partition));
        drawn.window.editor.selection.clear();
        assert!(!plan.is_lifted(partition));
    }
    // In the middle of a room there is none.
    let other = wall(&plan, 0, Kind::Window);
    drawn.window.editor.picked(Some(other), false);
    drawn.frame();
    let room = drawn.window.at(80.0, 90.0);
    drawn.window.click(room, Modifiers::NONE);
    drawn.frame();
    drawn.turn_until(|| !plan.is_lifted(other));
}

/// The corner that goes in of the living room, which is the kitchen's.
#[test]
fn each_room_has_its_own_floor() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let camera = drawn.window.editor.camera.clone();
    camera.look_at(drawn.window.editor.plan.house_rect(0));
    let pixels = drawn.pixels();
    let hue = |x: f32, y: f32| {
        // Between the lines of the pattern and the names: what most are.
        let mut colors: HashMap<[u8; 3], u32> = HashMap::new();
        for dx in 0..20 {
            for dy in 0..20 {
                let (x, y) = (x + dx as f32 * 0.5, y + dy as f32 * 0.5);
                *colors.entry(drawn.color(&pixels, x, y)).or_default() += 1;
            }
        }
        colors.into_iter().max_by_key(|(_, n)| *n).unwrap().0
    };
    let (living, kitchen) = (hue(300.0, 210.0), hue(150.0, 290.0));
    let (left_of_it, garden) = (hue(30.0, 200.0), hue(100.0, 440.0));
    assert_eq!(living, left_of_it, "one room on both sides of the corner");
    assert_ne!(living, kitchen);
    assert!(living[0] > living[2], "wood: {living:?}");
    assert!(kitchen[2] > kitchen[0], "tiles: {kitchen:?}");
    assert!(garden[1] > garden[0] && garden[1] > garden[2], "{garden:?}");
}

#[test]
fn a_lifted_wall_is_drawn_once_and_by_the_scene() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let plan = drawn.window.editor.plan.clone();
    let bearing = wall(&plan, 0, Kind::Bearing);
    let Rect { x, y, .. } = plan.wall(bearing).rect;
    let before = drawn.pixels();
    let ink = drawn.color(&before, x + 8.0, y + 8.0);
    drawn.window.editor.picked(Some(bearing), false);
    let after = drawn.pixels();
    let accent = drawn.color(&after, x + 8.0, y + 8.0);
    assert_ne!(ink, accent);
    drawn.window.editor.selection.clear();
    let again = drawn.pixels();
    assert_eq!(drawn.color(&again, x + 8.0, y + 8.0), ink);
}

#[test]
fn the_sheet_of_paper_is_black_on_white_whatever_the_theme() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let light = drawn.export(1000, 700);
    drawn.window.tree.set_theme(intui::dark());
    drawn.window.enter_the_drawing();
    drawn.frame();
    assert!(drawn.window.editor.current.get().is_some());
    let dark = drawn.export(1000, 700);
    assert!(light == dark, "nor what the keyboard is on");
    assert_eq!(&light.rgba[..4], [255; 4], "the street");
    let black = light.rgba.as_chunks::<4>().0.iter();
    let black = black.filter(|[r, g, b, _]| r.max(g).max(b) < &30).count();
    assert!(black > 1000, "{black}");

    let path = std::env::temp_dir().join(format!("floor-plan-{}.png", std::process::id()));
    write_png(&path, &light).unwrap();
    let file = std::io::BufReader::new(std::fs::File::open(&path).unwrap());
    let reader = png::Decoder::new(file).read_info().unwrap();
    assert_eq!(reader.info().pixel_dims.unwrap().xppu, 11811);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn the_renderer_runs_for_the_picture_alone() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let camera = drawn.window.editor.camera.clone();
    drawn.window.settle();
    drawn.frame();
    let renders = drawn.window.view.renders();
    for _ in 0..5 {
        drawn.frame();
    }
    assert_eq!(drawn.window.view.renders(), renders, "at rest");
    for _ in 0..20 {
        camera.pan_x.set(camera.pan_x.get() - 3.0);
        drawn.frame();
    }
    assert_eq!(drawn.window.view.renders(), renders + 20, "once a step");
}

/// `cargo test -p floor-plan --release -- --ignored --nocapture`
#[test]
#[ignore = "a measure, for a release build on a real GPU"]
fn what_a_step_of_the_view_and_a_sheet_of_paper_cost_the_window() {
    let Some(mut drawn) = Drawn::open() else {
        return;
    };
    let editor = drawn.window.editor.clone();
    let camera = editor.camera.clone();
    let walls = editor.plan.walls().len();
    for (name, area) in [
        ("whole plan", editor.plan.extent()),
        ("one house", editor.plan.house_rect(1000)),
    ] {
        camera.look_at(area);
        drawn.window.settle();
        drawn.frame();
        let mut times: Vec<Duration> = (0..200)
            .map(|n| {
                let by = if n % 2 == 0 { 3.0 } else { -3.0 };
                camera.pan_x.set(camera.pan_x.get() + by);
                drawn.frame()
            })
            .collect();
        times.sort();
        println!(
            "{name}, {walls} walls: {:?}, 95th {:?}",
            times[100], times[190]
        );
        assert!(times[100] < Duration::from_millis(2));
    }

    camera.look_at(editor.plan.extent());
    drawn.frame();
    let began = Instant::now();
    let image = Rc::new(RefCell::new(None));
    let to = image.clone();
    print(&editor, &drawn.window.view, crate::A1, move |given| {
        *to.borrow_mut() = Some(given.expect("an image"));
    });
    let call = began.elapsed();
    let mut longest = call;
    while image.borrow().is_none() {
        let turn = Instant::now();
        gpu_turn(turn);
        longest = longest.max(turn.elapsed());
        std::thread::sleep(Duration::from_millis(1));
    }
    println!(
        "A1: the call {call:?}, the image after {:?}, the longest turn {longest:?}",
        began.elapsed()
    );
    assert!(began.elapsed() < Duration::from_millis(500));
    assert!(longest < Duration::from_millis(100));
}
