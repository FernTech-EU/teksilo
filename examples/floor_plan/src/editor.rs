// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The scene over the drawing: what is picked and the notes are in it, and
//! nothing else. Its camera is the camera of the drawing.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use teksilo::canvas::Transform2D;
use teksilo::core::accesskit::{Action, Role};
use teksilo::core::event::{EventResponse, WidgetEvent};
use teksilo::gpu::GpuView;
use teksilo::prelude::*;
use teksilo::text_document::TextDocument;
use teksilo::tokens::Easing;
use teksilo::widgets::rich_text::RichTextEditor;
use teksilo::widgets::{Expand, IconButton, TextWidget, ZStack};
use teksilo_scene::{
    CardMode, ChangeVerdict, DragMode, ItemFlags, ItemId, RectItem, SceneCard, SceneModel,
    SceneSelection, SceneSelectionMode, SceneView, TransformConfig, TransformHandleSet,
};

use crate::plan::{self, NUMBERS, Plan, STREETS, Wall, touches};

/// What the view shows of the plan: the signals of the scene's own view, which
/// the wheel, the hand and two fingers move.
#[derive(Clone)]
pub struct Camera {
    pub pan_x: Signal<f32>,
    pub pan_y: Signal<f32>,
    pub zoom: Signal<f32>,
    pub rotation: Signal<f32>,
    /// Of the view, in logical points.
    pub size: Signal<Size>,
}

const ZOOMS: std::ops::RangeInclusive<f32> = 0.005..=20.0;

impl Camera {
    /// From the plan to a picture that shows what the view does, as large as it
    /// fits in the middle of it.
    pub fn to_picture(&self, width: f32, height: f32) -> Transform2D {
        let view = self.size.get();
        let (view_w, view_h) = (view.width.max(1.0), view.height.max(1.0));
        let k = (width / view_w).min(height / view_h);
        let zoom = self.zoom.get() * k;
        Transform2D::rotate(self.rotation.get())
            .then(&Transform2D::scale(zoom, zoom))
            .then(&Transform2D::translate(
                self.pan_x.get() * k + (width - view_w * k) / 2.0,
                self.pan_y.get() * k + (height - view_h * k) / 2.0,
            ))
    }

    /// From the plan to the view, in logical points.
    pub fn to_view(&self) -> Transform2D {
        let Size { width, height } = self.size.get();
        self.to_picture(width, height)
    }

    /// The part of the plan the view shows.
    pub fn shown(&self) -> Rect {
        let Size { width, height } = self.size.get();
        let view = Rect::new(0.0, 0.0, width, height);
        let back = self.to_view().inverse();
        back.map_or(Rect::ZERO, |back| back.apply_rect(view))
    }

    fn jump(&self, pan: Point, zoom: f32, rotation: f32) {
        for (signal, value) in [
            (&self.pan_x, pan.x),
            (&self.pan_y, pan.y),
            (&self.zoom, zoom),
            (&self.rotation, rotation),
        ] {
            // The second one is for now; the first one ends what the wheel may
            // have begun.
            signal.animate_to(value, Duration::ZERO, Easing::Linear);
            signal.set(value);
        }
    }

    /// Show a part of the plan, with a little around it.
    pub fn look_at(&self, area: Rect) {
        let Size { width, height } = self.size.get();
        let zoom = (width / area.width).min(height / area.height) * 0.94;
        let zoom = zoom.clamp(*ZOOMS.start(), *ZOOMS.end());
        let pan = Point::new(
            width / 2.0 - (area.x + area.width / 2.0) * zoom,
            height / 2.0 - (area.y + area.height / 2.0) * zoom,
        );
        self.jump(pan, zoom, 0.0);
    }

    /// Zoom around the middle of the view.
    pub fn zoom_by(&self, factor: f32) {
        let zoom = self.zoom.get();
        let to = (zoom * factor).clamp(*ZOOMS.start(), *ZOOMS.end());
        let Size { width, height } = self.size.get();
        let pan = |pan: f32, size: f32| size / 2.0 - (size / 2.0 - pan) * to / zoom;
        let to_pan = Point::new(pan(self.pan_x.get(), width), pan(self.pan_y.get(), height));
        self.jump(to_pan, to, self.rotation.get());
    }

    /// Go a quarter of the view that way.
    fn go(&self, towards: Key) {
        let Size { width, height } = self.size.get();
        let (x, y) = match towards {
            Key::ArrowLeft => (width / 4.0, 0.0),
            Key::ArrowRight => (-width / 4.0, 0.0),
            Key::ArrowUp => (0.0, height / 4.0),
            _ => (0.0, -height / 4.0),
        };
        let pan = Point::new(self.pan_x.get() + x, self.pan_y.get() + y);
        self.jump(pan, self.zoom.get(), self.rotation.get());
    }
}

/// A click whose wall the GPU has to find.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Ask {
    /// Another one for each click.
    pub count: u64,
    /// In the plan.
    pub at: Point,
    /// Whether it adds to what is picked.
    pub adds: bool,
}

struct Note {
    doc: TextDocument,
    mode: Signal<CardMode>,
}

/// The text of a note, which takes the keyboard once it is on the screen.
#[derive(Debug)]
struct NewNote {
    text: Option<RichTextEditor>,
    child: Option<WidgetId>,
}

impl Widget for NewNote {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        if let Some(text) = self.text.take() {
            let id = ctx.add(text);
            self.child = Some(id);
            ctx.run_after_mount(move |ctx| ctx.request_focus_into(id));
        }
        self.children()
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        let text = self
            .child
            .and_then(|id| ctx.child_layout_response(id, proposal));
        text.unwrap_or_else(|| Size::ZERO.into())
    }

    fn children(&self) -> Vec<WidgetId> {
        self.child.into_iter().collect()
    }
}

/// What the keyboard goes through, which depends on how much the view shows.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Level {
    Walls,
    Houses,
    Streets,
}

/// More than that in the view, and nobody goes through them one by one.
const SPOKEN: usize = 250;
/// Above the keys of the walls, which are their places in the plan.
const HOUSE_KEYS: u64 = 1 << 32;
const STREET_KEYS: u64 = 1 << 33;

/// The plan and what the handlers of the view share. `Clone` shares it.
#[derive(Clone)]
pub struct Editor {
    pub plan: Plan,
    pub camera: Camera,
    pub model: SceneModel,
    pub selection: SceneSelection,
    pub ask: Signal<Ask>,
    /// The first click whose answer still counts. The user may have done
    /// something else before the GPU answered.
    awaited: Rc<Cell<u64>>,
    /// What the keyboard is on in the drawing.
    pub current: Signal<Option<u64>>,
    /// Set while the drawing is for a printer.
    pub paper: Rc<Cell<bool>>,
    /// The walls that are in the scene.
    picked: Rc<RefCell<BTreeMap<ItemId, usize>>>,
    drawing: Rc<Cell<Option<WidgetId>>>,
    pub scene: Rc<Cell<Option<WidgetId>>>,
}

impl Editor {
    pub fn new(plan: Plan) -> Self {
        let model = SceneModel::new();
        model.set_zoom_range(Some(ZOOMS));
        // Whole units, which are 2 cm: the two ends of a wall, so that one that
        // is moved keeps its length.
        model.set_geometry_constraint(|change| {
            let mut frame = change.proposed;
            let Rect {
                x,
                y,
                width,
                height,
            } = frame.rect;
            let (left, top) = (x.round(), y.round());
            let (right, bottom) = ((x + width).round(), (y + height).round());
            frame.rect = Rect::new(left, top, (right - left).max(1.0), (bottom - top).max(1.0));
            ChangeVerdict::Adjust(frame)
        });
        Self {
            plan,
            camera: Camera {
                pan_x: Signal::new_animated(40.0),
                pan_y: Signal::new_animated(40.0),
                zoom: Signal::new_animated(0.8),
                rotation: Signal::new_animated(0.0),
                size: Signal::new(Size::ZERO),
            },
            model,
            selection: SceneSelection::new(SceneSelectionMode::Multi),
            ask: Signal::new(Ask::default()),
            awaited: Rc::default(),
            current: Signal::new(None),
            paper: Rc::default(),
            picked: Rc::default(),
            drawing: Rc::default(),
            scene: Rc::default(),
        }
    }

    // ── What is picked ──

    /// The answer of the GPU to a click.
    pub fn answered(&self, ask: Ask, wall: Option<usize>) {
        if ask.count >= self.awaited.get() {
            self.picked(wall, ask.adds);
        }
    }

    /// Whatever was clicked before does not matter any more.
    fn forget_the_asks(&self) {
        self.awaited.set(self.ask.get().count + 1);
    }

    /// What a click found.
    pub fn picked(&self, wall: Option<usize>, adds: bool) {
        match wall {
            Some(wall) => self.pick(wall, adds),
            None if !adds => self.selection.clear(),
            None => {}
        }
    }

    /// Take a wall out of the drawing and put it in the scene, which knows how
    /// to move and resize it.
    fn pick(&self, wall: usize, adds: bool) {
        if self.plan.is_lifted(wall) {
            return;
        }
        let Wall { rect, kind } = self.plan.wall(wall);
        let item = RectItem::new(Rect::new(0.0, 0.0, rect.width, rect.height))
            .fill(SurfaceRole::Accent)
            .label(lit!(kind.name()))
            .draggable(true);
        let id = self.model.add_item(item, Point::new(rect.x, rect.y));
        self.model.set_flag(id, ItemFlags::IS_RESIZABLE, true);
        self.picked.borrow_mut().insert(id, wall);
        self.plan.lift(wall);
        if adds {
            self.selection.extend([id]);
        } else {
            self.selection.select_one(id);
        }
    }

    /// Give back to the drawing the walls that are no longer picked.
    fn put_back(&self) {
        let left: Vec<(ItemId, usize)> = {
            let picked = self.picked.borrow();
            let left = picked
                .iter()
                .filter(|(id, _)| !self.selection.is_selected(**id));
            left.map(|(id, wall)| (*id, *wall)).collect()
        };
        for (id, wall) in left {
            self.picked.borrow_mut().remove(&id);
            if let Some(rect) = self.model.scene_rect(id) {
                self.plan.put_back(wall, rect);
            }
            self.model.remove(id);
        }
    }

    /// Where a wall is now, be it in the drawing or in the scene.
    fn wall(&self, wall: usize) -> Wall {
        let picked = self.picked.borrow();
        let item = picked.iter().find(|(_, w)| **w == wall);
        let rect = item.and_then(|(id, _)| self.model.scene_rect(*id));
        let it = self.plan.wall(wall);
        Wall {
            rect: rect.unwrap_or(it.rect),
            ..it
        }
    }

    /// The selection in words, for the bottom of the window.
    pub fn says(&self, resized: Option<Rect>) -> String {
        let picked = self.picked.borrow();
        let mut walls = picked.values();
        match (walls.next(), walls.count()) {
            (None, _) => "Click a wall to change it".into(),
            (Some(&wall), 0) => {
                let it = self.wall(wall);
                let rect = resized.unwrap_or(it.rect);
                Wall { rect, ..it }.says()
            }
            (Some(_), others) => format!("{} walls", others + 1),
        }
    }

    // ── The pointer ──

    fn tapped(&self, tap: &TapEvent, at: Point) {
        let adds = tap.modifiers.command() || tap.modifiers.shift();
        if !adds {
            self.forget_the_asks();
        }
        match self.model.item_at_scaled(at, self.camera.zoom.get()) {
            Some(item) if adds => self.selection.toggle(item),
            Some(item) => self.selection.select_one(item),
            None => self.ask.set(Ask {
                count: self.ask.get().count + 1,
                at,
                adds,
            }),
        }
    }

    // ── The keyboard ──

    fn key(&self, objects: &AccessObjects, event: &WidgetEvent, ctx: &mut EventContext) -> bool {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return false;
        };
        let arrow = matches!(
            key,
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
        );
        if arrow && *modifiers == Modifiers::COMMAND {
            self.camera.go(*key);
            return true;
        }
        let from = self.current.get();
        if objects.handle_key(event, ctx) {
            // Nothing farther that way in the view.
            if arrow && from.is_some() && self.current.get() == from {
                self.camera.go(*key);
            }
            return true;
        }
        if modifiers.command() || modifiers.alt() {
            return false;
        }
        match key {
            Key::Character('+' | '=') => self.camera.zoom_by(1.5),
            Key::Character('-') => self.camera.zoom_by(1.0 / 1.5),
            _ => return false,
        }
        true
    }

    /// Out of the scene, back to the drawing, then out of its objects.
    fn escape(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::KeyDown {
            key: Key::Escape, ..
        } = event
        else {
            return EventResponse::Ignored;
        };
        self.forget_the_asks();
        if self.selection.count() > 0 {
            let back = match self.picked.borrow().values().collect::<Vec<_>>()[..] {
                [] => None,
                [&wall] => Some(format!("{} put back", self.plan.wall(wall).kind.name())),
                [..] => Some("Walls put back".to_string()),
            };
            self.selection.clear();
            if let Some(back) = back {
                ctx.announce(back);
            }
            if let Some(drawing) = self.drawing.get() {
                ctx.request_focus(drawing);
            }
        } else if self.current.get().is_some() {
            self.current.set(None);
        } else {
            return EventResponse::Ignored;
        }
        EventResponse::Handled
    }

    // ── For a screen reader and the keyboard ──

    pub fn level(&self) -> Level {
        let shown = self.camera.shown();
        let houses: Vec<usize> = self.plan.houses_in(shown).take(SPOKEN + 1).collect();
        if houses.len() > SPOKEN {
            return Level::Streets;
        }
        let walls = self.plan.walls();
        let walls = houses.iter().flat_map(|&house| {
            let walls = &walls[self.plan.houses()[house].walls.clone()];
            walls.iter().filter(|wall| touches(wall.rect, shown))
        });
        if walls.count() > SPOKEN {
            Level::Houses
        } else {
            Level::Walls
        }
    }

    /// Where an object is, in the plan.
    pub fn rect_of(&self, key: u64) -> Rect {
        if key >= STREET_KEYS {
            self.plan.street_rect((key - STREET_KEYS) as usize)
        } else if key >= HOUSE_KEYS {
            self.plan.house_rect((key - HOUSE_KEYS) as usize)
        } else {
            self.wall(key as usize).rect
        }
    }

    fn list(&self) -> Vec<AccessObject> {
        let (shown, to_view) = (self.camera.shown(), self.camera.to_view());
        let object = |key: u64, role, name: String| {
            AccessObject::new(key, role, name).bounds(to_view.apply_rect(self.rect_of(key)))
        };
        let group = |key, name, enter: &str| {
            object(key, Role::ListItem, name)
                .description(enter)
                .action(Action::Click)
        };
        match self.level() {
            Level::Streets => (0..STREETS)
                .filter(|&street| touches(self.plan.street_rect(street), shown))
                .map(|street| {
                    let name = format!("Street {}, {NUMBERS} houses", street + 1);
                    group(STREET_KEYS + street as u64, name, "Enter shows its houses")
                })
                .collect(),
            Level::Houses => self
                .plan
                .houses_in(shown)
                .map(|house| {
                    let name = plan::address(house);
                    group(HOUSE_KEYS + house as u64, name, "Enter shows its walls")
                })
                .collect(),
            Level::Walls => {
                let mut objects = Vec::new();
                for house in self.plan.houses_in(shown) {
                    let key = HOUSE_KEYS + house as u64;
                    let name = plan::address(house);
                    objects.push(AccessObject::new(key, Role::ListBox, name));
                    for wall in self.plan.houses()[house].walls.clone() {
                        let it = self.wall(wall);
                        if touches(it.rect, shown) {
                            objects.push(
                                object(wall as u64, Role::ListBoxOption, it.kind.name().into())
                                    .value(it.size())
                                    .within(key)
                                    .selected(self.plan.is_lifted(wall))
                                    .action(Action::Click),
                            );
                        }
                    }
                }
                objects
            }
        }
    }

    /// Enter: into a street or a house, or into the scene with a wall.
    fn open(&self, key: u64, ctx: &mut EventContext) {
        if key >= STREET_KEYS {
            // Houses wide enough to be told apart.
            let street = self.rect_of(key);
            self.camera
                .look_at(Rect::new(0.0, street.y, street.height * 8.0, street.height));
            let first = (key - STREET_KEYS) as usize * NUMBERS;
            self.current.set(Some(HOUSE_KEYS + first as u64));
        } else if key >= HOUSE_KEYS {
            self.camera.look_at(self.rect_of(key));
            let walls = &self.plan.houses()[(key - HOUSE_KEYS) as usize].walls;
            self.current.set(Some(walls.start as u64));
        } else {
            self.pick(key as usize, false);
            if let Some(scene) = self.scene.get() {
                ctx.request_focus(scene);
            }
            ctx.announce(format!(
                "{} picked. Alt with an arrow moves it, T goes to its handles, Escape puts it \
                 back.",
                self.wall(key as usize).kind.name()
            ));
        }
    }

    // ── The notes ──

    /// A note in the middle of the view, ready to be written.
    pub fn add_note(&self) {
        const SIZE: Size = Size {
            width: 220.0,
            height: 180.0,
        };
        let shown = self.camera.shown();
        let at = Rect::new(
            (shown.x + (shown.width - SIZE.width) / 2.0).round(),
            (shown.y + (shown.height - SIZE.height) / 2.0).round(),
            SIZE.width,
            SIZE.height,
        );
        let note = Note {
            doc: TextDocument::new(),
            mode: Signal::new(CardMode::Editing),
        };
        let id = self.model.add_widget_item(note, at);
        for flag in [ItemFlags::IS_DRAGGABLE, ItemFlags::IS_RESIZABLE] {
            self.model.set_flag(id, flag, true);
        }
        self.forget_the_asks();
        self.selection.select_one(id);
    }

    fn note(&self, note: &Note, id: ItemId) -> Box<dyn Widget> {
        let (model, selection) = (self.model.clone(), self.selection.clone());
        let remove = IconButton::clear()
            .tooltip(lit!("Remove the note"))
            .on_activate_fn(move |_| {
                selection.clear();
                model.remove(id);
            });
        let text = RichTextEditor::editor(note.doc.clone()).background(SurfaceRole::Main);
        Box::new(
            SceneCard::new(self.model.clone(), id)
                .selection(self.selection.clone())
                .mode(note.mode.clone())
                .label(lit!("Note"))
                .header(TextWidget::new(lit!("Note")).style(TextStyleRole::BodyBold))
                .header_trailing(remove)
                .body(NewNote {
                    text: Some(text),
                    child: None,
                }),
        )
    }

    // ── The widgets ──

    /// The scene over the plan, and the frame around what is being changed.
    fn scene_view(&self, hand: &Signal<DragMode>) -> (SceneView, Signal<Option<Rect>>) {
        let camera = &self.camera;
        let notes = self.clone();
        let view = SceneView::with_model(self.model.clone())
            .a11y_label(lit!("Picked walls and notes"))
            .view_state(
                camera.pan_x.clone(),
                camera.pan_y.clone(),
                camera.zoom.clone(),
                camera.rotation.clone(),
            )
            .drag_mode(hand.clone())
            .selection_mode(SceneSelectionMode::Multi)
            .selection_model(self.selection.clone())
            // Near its edges, for a wall is thin.
            .transform_controller(
                TransformConfig::new()
                    .handles(TransformHandleSet::MOVE | TransformHandleSet::EDGES)
                    .padding(2.0)
                    .min_size(1.0, 1.0),
            )
            .delegate_typed::<Note>(move |note, id| notes.note(note, id));
        let resized = view
            .transform_session_signal()
            .map(|session| session.as_ref().map(|session| session.frame.rect));
        (view, resized)
    }

    /// The drawing with the scene over it. Returns also what the bottom of the
    /// window says.
    pub fn attach(&self, drawing: GpuView, ctx: &mut BuildContext) -> (WidgetId, Signal<String>) {
        let back = self.clone();
        ctx.effect(&self.selection.selection_signal(), move |_| back.put_back());

        let (listed, opens) = (self.clone(), self.clone());
        let objects = AccessObjects::new(move |_| listed.list())
            .follow(&self.camera.pan_x)
            .follow(&self.camera.pan_y)
            .follow(&self.camera.zoom)
            .follow(&self.camera.rotation)
            .update_on(self.plan.version())
            .on_action(move |key, _click, ctx| opens.open(key, ctx));
        // One signal for both: the drawing shows it.
        let (from, to) = (objects.current(), self.current.clone());
        ctx.effect(&from, move |key| {
            to.set_if_changed(*key);
        });
        let (from, to) = (self.current.clone(), objects.current());
        ctx.effect(&from, move |key| {
            to.set_if_changed(*key);
        });

        let hand = Signal::new(DragMode::ScrollHandDrag);
        let (view, resized) = self.scene_view(&hand);
        let (size, to) = (view.viewport_size_signal(), self.camera.size.clone());
        ctx.effect(&size, move |size| {
            to.set_if_changed(*size);
        });
        let said = self.clone();
        let says = self
            .selection
            .selection_signal()
            .zip3(&resized, &self.model.item_change_signal())
            .map(move |(_, resized, _)| said.says(*resized));

        let keys = self.clone();
        let drawing = ctx.add(
            drawing
                .access_objects(&objects)
                .access_description(lit!(format!(
                    "Arrows go from wall to wall. Enter picks one, to move it or resize it, and \
                     goes into a house or a street. Plus and minus zoom, {} with an arrow \
                     scrolls.",
                    if cfg!(target_os = "macos") {
                        "Command"
                    } else {
                        "Ctrl"
                    }
                )))
                .on_key(move |event, ctx| {
                    if keys.key(&objects, event, ctx) {
                        EventResponse::Handled
                    } else {
                        EventResponse::Ignored
                    }
                }),
        );
        self.drawing.set(Some(drawing));

        // What is under a click is in the coordinates of the scene's view.
        let to_view = view.view_transform_signal();
        let to_plan = move |at| to_view.get().inverse().map(|back| back.apply_point(at));
        let (taps, tapped_at) = (self.clone(), to_plan.clone());
        let presses = self.clone();
        let scene = ctx.add(
            view.on_tap(move |tap, _| {
                if let Some(at) = tapped_at(tap.position) {
                    taps.tapped(tap, at);
                }
            })
            // The hand pans from anywhere, a picked wall included: what a drag
            // does depends on where it starts.
            .on_pointer_event(move |event, _| {
                if let WidgetEvent::PointerDown { position, .. } = event
                    && let Some(at) = to_plan(*position)
                {
                    let item = presses.model.item_at_scaled(at, presses.camera.zoom.get());
                    hand.set(match item {
                        Some(_) => DragMode::RubberBand,
                        None => DragMode::ScrollHandDrag,
                    });
                }
                EventResponse::Ignored
            }),
        );
        self.scene.set(Some(scene));
        let escapes = self.clone();
        let both = ZStack::new()
            .child(drawing)
            .child(scene)
            .on_key(move |event, ctx| escapes.escape(event, ctx));
        (ctx.add(Expand::new().child(both)), says)
    }
}
