// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the pointer, the keyboard and the menus do on the map, and the field
//! that renames a node where it is.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use glam::{Vec2, Vec3};
use teksilo::core::animation_builder::AnimationSpec;
use teksilo::core::event::{EventResponse, PointerButton, ScrollDelta, WidgetEvent};
use teksilo::core::gesture::{DragPhase, PinchPhase};
use teksilo::core::widget_builder::ContextMenuTrigger;
use teksilo::core::{LongPressRole, TouchAction};
use teksilo::gpu::{GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::widgets::{
    Anchor, AnchorItem, AnchorLayer, AnchorPlacement, FixedSize, MenuItem, MenuList, TextInput,
};

use crate::camera::Camera;
use crate::document::{Document, GAP};
use crate::graph::{ROOT, reach};

/// `Clone` shares it.
#[derive(Clone)]
pub struct Editor {
    pub doc: Document,
    pub view: GpuViewHandle,
    pub objects: AccessObjects,
    flight: Flight,
    /// The widget of the view, for the focus.
    widget: Rc<Cell<Option<WidgetId>>>,
    /// A node that was just added: it goes if it is given no name.
    fresh: Rc<Cell<Option<u64>>>,
}

/// Brings the camera somewhere in one slow movement, or at once for a user who asked
/// for less motion.
#[derive(Clone)]
struct Flight {
    doc: Document,
    view: GpuViewHandle,
    /// From where to where, until it is over or the user takes the camera.
    route: Rc<RefCell<Option<(Camera, Camera)>>>,
    progress: Signal<f32>,
    motion: AnimationSpec,
}

impl Flight {
    fn new(doc: &Document, view: &GpuViewHandle, ctx: &mut BuildContext) -> Self {
        let flight = Self {
            doc: doc.clone(),
            view: view.clone(),
            route: Rc::default(),
            progress: ctx.animated_signal(1.0),
            motion: ctx.animate().slow().ease_in_out(),
        };
        let (camera, route) = (doc.camera.clone(), flight.route.clone());
        ctx.effect(&flight.progress, move |t| {
            let Some((from, to)) = *route.borrow() else {
                return;
            };
            camera.set(from.lerp(&to, *t));
        });
        flight
    }

    fn to(&self, to: Camera) {
        *self.route.borrow_mut() = None;
        self.progress.set(0.0);
        *self.route.borrow_mut() = Some((self.doc.camera.get(), to));
        self.motion.to_or_snap(&self.progress, 1.0);
    }

    fn whole(&self) {
        let radius = self.doc.graph().radius();
        let camera = self.doc.camera.get();
        self.to(camera.fit(Vec3::ZERO, radius, size_of(&self.view)));
    }

    /// In front of a node, close enough to read what is under it.
    fn before(&self, key: u64) {
        if key == ROOT {
            return self.whole();
        }
        let graph = self.doc.graph();
        let Some(node) = graph.node(key) else { return };
        let radius = (reach(node.depth - 1) * 0.8).max(40.0);
        let camera = self.doc.camera.get();
        let to = camera.fit(node.at, radius, size_of(&self.view));
        let from = graph.clear_side(key, to.distance);
        drop(graph);
        self.to(Camera {
            yaw: from.y.atan2(from.x),
            pitch: from.z.asin(),
            ..to
        });
    }
}

fn vec(p: Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}

fn size_of(view: &GpuViewHandle) -> Vec2 {
    let size = view.size();
    Vec2::new(size.width.max(1.0), size.height.max(1.0))
}

impl Editor {
    pub fn new(doc: &Document, view: &GpuViewHandle, ctx: &mut BuildContext) -> Self {
        let flight = Flight::new(doc, view, ctx);
        let (selection, to) = (doc.selection.clone(), flight.clone());
        // They offer nothing but a click.
        let objects = doc.objects().on_action(move |key, _click, _| {
            selection.select(key);
            to.before(key);
        });
        Self {
            doc: doc.clone(),
            view: view.clone(),
            objects,
            flight,
            widget: Rc::default(),
            fresh: Rc::default(),
        }
    }

    fn size(&self) -> Vec2 {
        size_of(&self.view)
    }

    // ── The camera ──

    /// The user moves the camera, whatever it was going to.
    fn move_camera(&self, change: impl FnOnce(&mut Camera)) {
        *self.flight.route.borrow_mut() = None;
        let mut camera = self.doc.camera.get();
        change(&mut camera);
        self.doc.camera.set(camera);
    }

    /// Come nearer to what is under `at`, or go away from it.
    fn zoom(&self, factor: f32, at: Vec2) {
        let size = self.size();
        let under = self.doc.pick(at, 0.0, size);
        let node = under.and_then(|key| self.doc.graph().node(key).map(|node| node.at));
        let point = node.unwrap_or_else(|| self.doc.camera.get().facing_target(at, size));
        self.move_camera(|camera| camera.zoom(factor, point));
    }

    pub fn whole(&self) {
        self.flight.whole();
    }

    /// Select a node and go before it.
    pub fn go_to(&self, key: u64) {
        self.doc.selection.select(key);
        self.flight.before(key);
    }

    // ── The nodes ──

    /// The node the next command is about: where the keyboard is, or the
    /// selected one.
    pub fn target(&self) -> Option<u64> {
        self.objects.current().get().or(self.doc.selected())
    }

    /// Add a node under the target, or under the root, and ask for its name.
    pub fn add(&self) {
        let key = self.doc.add(self.target().unwrap_or(ROOT), "New node");
        self.fresh.set(Some(key));
        self.rename(key);
    }

    /// Open the field of a node, which goes with it while the camera comes.
    pub fn rename(&self, key: u64) {
        self.go_to(key);
        self.doc.renaming.set(vec![key]);
    }

    pub fn remove(&self, key: u64, ctx: &mut EventContext) {
        let Some(name) = self.doc.name(key) else {
            return;
        };
        let inside = self.objects.current();
        let renaming = !self.doc.renaming.get().is_empty();
        let gone = self.doc.remove(key);
        // A field that went with its node had the focus.
        if renaming && self.doc.renaming.get().is_empty() {
            self.focus(ctx);
        }
        // The keyboard stays in the map, on what is selected now.
        if inside.get().is_some() {
            inside.set(self.doc.selected());
        }
        match gone {
            0 => ctx.announce(format!("{name} is the middle of the map, it stays")),
            1 => ctx.announce(format!("{name} removed")),
            n => ctx.announce(format!("{name} removed, with {} nodes under it", n - 1)),
        }
    }

    /// Close the field. `name` is what was typed, `None` when it was refused.
    fn named(&self, key: u64, name: Option<String>) {
        // Enter closes it, then its blur says so again.
        if !self.doc.renaming.get().contains(&key) {
            return;
        }
        self.doc.renaming.set(Vec::new());
        let fresh = self.fresh.take() == Some(key);
        match name.filter(|name| !name.is_empty()) {
            Some(name) => self.doc.rename(key, name),
            None if fresh => {
                self.doc.remove(key);
            }
            None => {}
        }
        // A node that went is not where the keyboard is.
        let current = self.objects.current();
        if current.get().is_some() {
            current.set(self.doc.selected());
        }
    }

    #[cfg(test)]
    pub fn widget(&self) -> Option<WidgetId> {
        self.widget.get()
    }

    fn focus(&self, ctx: &mut EventContext) {
        if let Some(widget) = self.widget.get() {
            ctx.request_focus(widget);
        }
    }

    // ── The pointer ──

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
            ScrollDelta::Pixels { y, .. } => y / 40.0,
        };
        // A wheel says no position, since it goes to what the pointer is over;
        // a touch scroll says one. During a drag the pointer may be out of the view.
        let size = self.size();
        let inside = |p: &Point| Rect::new(0.0, 0.0, size.x, size.y).contains(*p);
        let at = window_position
            .or_else(|| ctx.tree_pointer_position())
            .and_then(|p| ctx.to_local(p))
            .filter(inside)
            .map_or(size * 0.5, vec);
        self.zoom(1.15_f32.powf(-lines), at);
        EventResponse::Handled
    }

    fn tap(&self, tap: &TapEvent) {
        let reach = if tap.pointer.kind.is_coarse() {
            20.0
        } else {
            3.0
        };
        let on = self.doc.pick(vec(tap.position), reach, self.size());
        match on {
            Some(key) if tap.count == 2 => self.rename(key),
            Some(key) => self.doc.selection.select(key),
            None => self.doc.selection.clear(),
        }
    }

    fn menu(&self, at: Point, ctx: &mut EventContext) -> Option<Box<dyn Widget>> {
        if ctx.context_menu_trigger() == Some(ContextMenuTrigger::Pointer) {
            // A menu is opened at a point of the window.
            let at = ctx.to_local(at).map(vec)?;
            if let Some(key) = self.doc.pick(at, 3.0, self.size()) {
                self.doc.selection.select(key);
            }
        }
        let mut menu = MenuList::new();
        if let Some(key) = self.target() {
            let row = |name: &'static str, run: fn(&Self, u64, &mut EventContext)| {
                let editor = self.clone();
                MenuItem::new(lit!(name)).on_activate_fn(move |ctx| run(&editor, key, ctx))
            };
            menu = menu
                .item(row("Add a node", |editor, _, _| editor.add()))
                .item(row("Rename", |editor, key, _| editor.rename(key)))
                .item(row("Remove", |editor, key, ctx| editor.remove(key, ctx)))
                .item(row("Go there", |editor, key, _| editor.go_to(key)))
                .separator();
        }
        let editor = self.clone();
        let whole = MenuItem::new(lit!("Whole map")).on_activate_fn(move |_| editor.whole());
        Some(Box::new(menu.item(whole)))
    }

    // ── The keyboard ──

    fn key(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return EventResponse::Ignored;
        };
        let current = self.objects.current();
        match (key, current.get()) {
            (Key::Enter, None) => current.set(self.entrance()),
            (Key::Escape, Some(_)) => current.set(None),
            // Where the keyboard is in the map, the arrows travel in it.
            (_, Some(_)) if self.objects.handle_key(event, ctx) => {}
            _ if modifiers.command() || modifiers.alt() => return EventResponse::Ignored,
            _ => return self.camera_key(*key, ctx),
        }
        EventResponse::Handled
    }

    /// Where the keyboard goes into the map: on the selected node where it can
    /// be read, or on the one nearest the middle of the view.
    fn entrance(&self) -> Option<u64> {
        let size = self.size();
        let mut seen = self.doc.seen(size);
        seen.retain(|seen| seen.name.is_some());
        let selected = self.doc.selected();
        let on = seen.iter().find(|seen| Some(seen.key) == selected);
        let middle = || {
            let from_middle = |at: Vec2| at.distance(size * 0.5);
            seen.iter()
                .min_by(|a, b| from_middle(a.at).total_cmp(&from_middle(b.at)))
        };
        on.or_else(middle).map(|seen| seen.key)
    }

    fn camera_key(&self, key: Key, ctx: &mut EventContext) -> EventResponse {
        let middle = self.size() * 0.5;
        match key {
            Key::ArrowLeft => self.move_camera(|c| c.orbit(-15.0, 0.0)),
            Key::ArrowRight => self.move_camera(|c| c.orbit(15.0, 0.0)),
            Key::ArrowUp => self.move_camera(|c| c.orbit(0.0, -15.0)),
            Key::ArrowDown => self.move_camera(|c| c.orbit(0.0, 15.0)),
            Key::Character('+' | '=') => self.zoom(1.15, middle),
            Key::Character('-') => self.zoom(1.0 / 1.15, middle),
            Key::F => self.whole(),
            Key::Insert | Key::N => self.add(),
            Key::F2 | Key::Delete | Key::Backspace => match self.target() {
                Some(node) if key == Key::F2 => self.rename(node),
                Some(node) => self.remove(node, ctx),
                None => return EventResponse::Ignored,
            },
            _ => return EventResponse::Ignored,
        }
        EventResponse::Handled
    }

    // ── The widgets ──

    /// The picture, with all that is done on it.
    pub fn mount(&self, view: GpuView, ctx: &mut BuildContext) -> WidgetId {
        let [drag, wheel, pinch, tap, hover, leave, key, blur, menu] =
            [(); 9].map(|()| self.clone());
        let mut panning = false;
        // The objects make it take focus.
        let id = ctx.add(
            view.access_objects(&self.objects)
                .access_description(lit!(
                    "Arrows turn the map. Enter goes into it, where arrows move from node to \
                     node, Enter or Space goes before one and Escape comes back. N adds a node, \
                     F2 renames one, Delete removes one and all under it, F shows the whole map."
                ))
                .touch_action(TouchAction::NONE)
                .long_press_role(LongPressRole::ContextMenu)
                .on_drag(move |phase, _| match phase {
                    DragPhase::Started { button, .. } => {
                        panning = button != PointerButton::Primary;
                    }
                    DragPhase::Moved { delta, .. } => drag.move_camera(|camera| {
                        if panning {
                            camera.pan(Vec2::new(delta.x, delta.y), drag.size().y);
                        } else {
                            camera.orbit(delta.x, delta.y);
                        }
                    }),
                    _ => {}
                })
                .endless_drag()
                .on_scroll(move |event, ctx| wheel.wheel(event, ctx))
                .on_pinch(move |phase, _| {
                    if let PinchPhase::Changed { center, scale, .. } = phase {
                        pinch.zoom(scale, vec(center));
                    }
                })
                .on_tap(move |event, _| tap.tap(event))
                .on_pointer_event(move |event, _| {
                    if let WidgetEvent::PointerMove {
                        position, pointer, ..
                    } = event
                        && pointer.kind.hovers()
                        // A drag is not about what it passes over.
                        && pointer.buttons.is_empty()
                    {
                        let on = hover.doc.pick(vec(*position), 3.0, hover.size());
                        hover.doc.hover(on);
                    }
                    EventResponse::Ignored
                })
                .on_hover(move |over, _| {
                    if !over {
                        leave.doc.hover(None);
                    }
                })
                .on_key(move |event, ctx| key.key(event, ctx))
                .on_focus(move |gained, ctx| {
                    // The field of a node comes back where it was opened.
                    let away = !ctx.focus_lost_to_own_menu() && blur.doc.renaming.get().is_empty();
                    if !gained && away {
                        blur.objects.current().set(None);
                    }
                })
                .context_menu(move |at, ctx| menu.menu(at, ctx))
                .context_menu_on_release(),
        );
        self.widget.set(Some(id));
        id
    }

    /// The field under the node being renamed, in the place of its name.
    pub fn field_layer(&self) -> AnchorLayer {
        let editor = self.clone();
        AnchorLayer::new()
            .track(&self.doc.camera)
            .track(&self.doc.version)
            .items(&self.doc.renaming, move |&key| {
                let doc = editor.doc.clone();
                AnchorItem::new(NameField::new(editor.clone(), key), move |size| {
                    let seen = doc.see(key, Vec2::new(size.width, size.height));
                    seen.map_or(Anchor::Hidden, |seen| {
                        Anchor::At(Point::new(seen.at.x, seen.at.y + seen.radius))
                    })
                })
                .placement(AnchorPlacement::Below { gap: GAP })
            })
    }
}

/// A field with the name of a node, focused when it comes.
struct NameField {
    editor: Editor,
    key: u64,
    text: Signal<String>,
    field: Option<WidgetId>,
}

impl NameField {
    fn new(editor: Editor, key: u64) -> Self {
        let text = Signal::new(editor.doc.name(key).unwrap_or_default());
        Self {
            editor,
            key,
            text,
            field: None,
        }
    }
}

impl std::fmt::Debug for NameField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NameField").field("key", &self.key).finish()
    }
}

impl Widget for NameField {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let field = *self.field.get_or_insert_with(|| {
            let (key, text) = (self.key, self.text.clone());
            // Enter and leaving the field keep the name. Escape does not.
            let keep = move |editor: &Editor| {
                editor.named(key, Some(text.get().trim().to_string()));
            };
            let keep_on_blur = keep.clone();
            let [submit, leave, escape] = [(); 3].map(|()| self.editor.clone());
            let input = TextInput::new(self.text.clone())
                .label(lit!("Node name"))
                .on_submit_fn(move |ctx| {
                    keep(&submit);
                    submit.focus(ctx);
                })
                .on_blur_fn(move |_| keep_on_blur(&leave));
            let text = input.handle();
            let id = ctx.add(FixedSize::new().width(180.0).child(input).on_key_preview(
                move |event, ctx| {
                    let WidgetEvent::KeyDown {
                        key: Key::Escape, ..
                    } = event
                    else {
                        return EventResponse::Ignored;
                    };
                    escape.named(key, None);
                    escape.focus(ctx);
                    EventResponse::Handled
                },
            ));
            text.select_all();
            ctx.run_after_mount(move |ctx| ctx.request_focus_into(id));
            id
        });
        vec![field]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.field
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn children(&self) -> Vec<WidgetId> {
        self.field.into_iter().collect()
    }
}
