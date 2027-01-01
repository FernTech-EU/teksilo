// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the pointer, the keyboard, the menu and a screen reader do in the view.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use teksilo::core::PanAxes;
use teksilo::core::event::{EventResponse, PointerButton, ScrollDelta, WidgetEvent};
use teksilo::core::gesture::{DragPhase, PinchPhase};
use teksilo::core::widget_builder::ContextMenuTrigger;
use teksilo::gpu::GpuView;
use teksilo::prelude::*;
use teksilo::tokens::DragActivation;
use teksilo::widgets::{
    Anchor, AnchorItem, AnchorLayer, AnchorPlacement, FixedSize, MenuItem, MenuList, TextInput,
};

use crate::axes::{Axes, clock};
use crate::document::{Document, Part};
use crate::model::{Clip, Edit, TRACKS};

/// How thick the ends of a clip are to the pointer, in logical points.
const REACH: f32 = 6.0;
const COARSE_REACH: f32 = 16.0;

/// What a drag does, from its press to its release.
enum Drag {
    /// Of the view: this sample and this distance from the first track stay
    /// under the pointer.
    Pan { sample: f64, y: f64 },
    /// Of the selection, by this part of this clip, pressed at this sample and
    /// on this track.
    Clips {
        part: Part,
        held: Clip,
        sample: f64,
        track: i32,
    },
    /// From this sample and this distance from the first track, `before` having
    /// been selected, which it may add to.
    Select {
        sample: f64,
        y: f64,
        before: BTreeSet<u64>,
        adds: bool,
    },
}

/// The document and what the handlers of the view share. `Clone` shares it.
#[derive(Clone)]
pub struct Editor {
    pub doc: Document,
    pub objects: AccessObjects,
    drag: Rc<RefCell<Option<Drag>>>,
    /// The modifiers of the press a drag began with.
    pressed_with: Rc<Cell<Modifiers>>,
    /// The view itself, which takes the focus back.
    view: Rc<Cell<Option<WidgetId>>>,
}

impl Editor {
    pub fn new(doc: Document) -> Self {
        let zoom_on = doc.clone();
        let objects = doc.objects();
        let current = objects.current();
        // Zoomed out, an object is a whole track: going into it zooms in.
        let objects = objects.on_action(move |key, _click, _| {
            if let Some(track) = Document::track_of(key) {
                current.set(zoom_on.open_track(track));
            } else {
                zoom_on.select(BTreeSet::from([key]));
            }
        });
        Self {
            doc,
            objects,
            drag: Rc::default(),
            pressed_with: Rc::new(Cell::new(Modifiers::NONE)),
            view: Rc::default(),
        }
    }

    // ── The pointer ──

    fn reach(ctx: &EventContext) -> f32 {
        if ctx.pointer_kind().is_coarse() {
            COARSE_REACH
        } else {
            REACH
        }
    }

    fn pointer(&self, event: &WidgetEvent, ctx: &mut EventContext) {
        match event {
            WidgetEvent::PointerDown {
                position,
                modifiers,
                ..
            } => {
                self.pressed_with.set(*modifiers);
                // A finger scrolls the view, except from a clip it has selected.
                let hit = self.doc.hit(*position, Self::reach(ctx));
                if hit.is_some_and(|(clip, _)| self.doc.selected.get().contains(&clip.key)) {
                    ctx.set_drag_activation(DragActivation::Immediate);
                }
            }
            WidgetEvent::PointerMove {
                position, pointer, ..
            } if pointer.kind.hovers() && self.drag.borrow().is_none() => {
                match self.doc.hit(*position, Self::reach(ctx)) {
                    Some((_, Part::Body)) => ctx.set_cursor(CursorIcon::Grab),
                    Some(_) => ctx.set_cursor(CursorIcon::ColResize),
                    None => ctx.release_cursor(),
                }
            }
            _ => {}
        }
    }

    fn dragged(&self, phase: DragPhase, ctx: &mut EventContext) {
        match phase {
            DragPhase::Started {
                position, button, ..
            } => {
                let drag = self.grab(position, button, Self::reach(ctx));
                *self.drag.borrow_mut() = Some(drag);
            }
            DragPhase::Moved { position, .. } => self.drag_to(position),
            DragPhase::Ended { .. } => {
                if let Some(clips) = self.doc.dragged.get() {
                    self.doc.dragged.set(None);
                    self.doc.change(&clips);
                }
                self.stop_dragging();
            }
            _ => self.cancel_drag(),
        }
    }

    fn grab(&self, at: Point, button: PointerButton, reach: f32) -> Drag {
        let axes = self.doc.axes.get();
        let (sample, y) = (axes.sample(at.x), f64::from(at.y) + axes.top);
        if button != PointerButton::Primary {
            return Drag::Pan { sample, y };
        }
        let adds = self.pressed_with.get().command() || self.pressed_with.get().shift();
        match self.doc.hit(at, reach) {
            Some((held, part)) => {
                let mut selected = self.doc.selected.get();
                if !selected.contains(&held.key) {
                    if !adds {
                        selected.clear();
                    }
                    selected.insert(held.key);
                    self.doc.select(selected);
                }
                Drag::Clips {
                    part,
                    held,
                    sample,
                    track: axes.track(at.y),
                }
            }
            None => Drag::Select {
                sample,
                y,
                before: self.doc.selected.get(),
                adds,
            },
        }
    }

    fn drag_to(&self, at: Point) {
        let doc = &self.doc;
        let axes = doc.axes.get();
        match &*self.drag.borrow() {
            Some(Drag::Pan { sample, y }) => doc.look(Axes {
                start: sample - f64::from(at.x) * axes.per_point,
                top: y - f64::from(at.y),
                ..axes
            }),
            Some(Drag::Clips {
                part,
                held,
                sample,
                track,
            }) => {
                let keys = doc.selected.get();
                // Whole samples, which an `f64` adds and compares exactly.
                let by = (axes.sample(at.x) - sample).round();
                let stuck = |edge: i64| doc.stuck(edge as f64 + by, &keys) - edge as f64;
                let nearest = |a: f64, b: f64| {
                    if (a - by).abs() <= (b - by).abs() {
                        a
                    } else {
                        b
                    }
                };
                let edit = match part {
                    Part::Start => Edit::Start {
                        by: stuck(held.start) as i64,
                    },
                    Part::End => Edit::End {
                        by: stuck(held.end()) as i64,
                    },
                    Part::Body => {
                        let (start, end) = (stuck(held.start), stuck(held.end()));
                        // The one that does stick, if only one does.
                        let to = match (start == by, end == by) {
                            (true, _) => end,
                            (_, true) => start,
                            _ => nearest(start, end),
                        };
                        Edit::Move {
                            by: to as i64,
                            tracks: axes.track(at.y) - track,
                        }
                    }
                };
                let still = matches!(
                    edit,
                    Edit::Move { by: 0, tracks: 0 } | Edit::Start { by: 0 } | Edit::End { by: 0 }
                );
                // Where there is no room, the clips wait at the last place that
                // had some.
                if still {
                    doc.dragged.set(None);
                } else if let Some(clips) = doc.edited(&keys, edit) {
                    doc.dragged.set(Some(Rc::new(clips)));
                }
            }
            Some(Drag::Select {
                sample,
                y,
                before,
                adds,
            }) => {
                let (x, y) = (axes.x(*sample), (y - axes.top) as f32);
                let area = Rect::new(x.min(at.x), y.min(at.y), (x - at.x).abs(), (y - at.y).abs());
                doc.marquee.set(Some(area));
                let mut selected = doc.touching(area);
                if *adds {
                    selected.extend(before);
                }
                doc.select(selected);
            }
            None => {}
        }
    }

    fn stop_dragging(&self) -> Option<Drag> {
        self.doc.dragged.set(None);
        self.doc.marquee.set(None);
        self.drag.borrow_mut().take()
    }

    fn cancel_drag(&self) {
        if let Some(Drag::Select { before, .. }) = self.stop_dragging() {
            self.doc.select(before);
        }
    }

    fn tapped(&self, tap: &TapEvent, ctx: &mut EventContext) {
        let hit = self.doc.hit(tap.position, Self::reach(ctx));
        // The second of two clicks. A handler of its own for the double click
        // would take the first one away from this one.
        if tap.count == 2
            && let Some((clip, _)) = &hit
        {
            self.doc.select(BTreeSet::from([clip.key]));
            self.objects.current().set(Some(clip.key));
            self.rename();
            return;
        }
        let mut selected = BTreeSet::new();
        if tap.modifiers.command() || tap.modifiers.shift() {
            selected = self.doc.selected.get();
        }
        if let Some((clip, _)) = &hit
            && !selected.remove(&clip.key)
        {
            selected.insert(clip.key);
        }
        self.doc.select(selected);
    }

    fn scrolled(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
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
            ScrollDelta::Lines { x, y } => (x * 40.0, y * 40.0),
            ScrollDelta::Pixels { x, y } => (*x, *y),
        };
        if modifiers.ctrl() {
            // A wheel says no position, since it goes to what the pointer is
            // over.
            let at = window_position
                .or_else(|| ctx.tree_pointer_position())
                .and_then(|p| ctx.to_local(p));
            let x = at.map_or(self.doc.size.get().width / 2.0, |at| at.x);
            self.doc.zoom(1.15_f64.powf(f64::from(-y / 40.0)), x);
            return EventResponse::Handled;
        }
        if modifiers.shift() && x == 0.0 {
            (x, y) = (y, 0.0);
        }
        self.doc.pan(-x, -y);
        EventResponse::Handled
    }

    // ── The keyboard ──

    /// The clips a command is about: the selection when the keyboard is in it or
    /// nowhere, else the clip it is on.
    fn target(&self) -> BTreeSet<u64> {
        let selected = self.doc.selected.get();
        match self.current_clip() {
            Some(clip) if !selected.contains(&clip.key) => BTreeSet::from([clip.key]),
            _ => selected,
        }
    }

    fn current_clip(&self) -> Option<Clip> {
        self.objects
            .current()
            .get()
            .and_then(|key| self.doc.clip(key))
    }

    /// Change the target, show it and say it.
    fn edit(&self, edit: Edit, ctx: &mut EventContext) {
        let keys = self.target();
        if keys.is_empty() {
            return;
        }
        self.doc.select(keys.clone());
        let Some(clips) = self.doc.edited(&keys, edit) else {
            ctx.announce("No room");
            return;
        };
        self.doc.change(&clips);
        let about = self.current_clip();
        let clip = about.as_ref().unwrap_or(&clips[0]);
        self.doc.reveal(clip);
        let step = self.doc.axes.get().grid();
        let said = match edit {
            Edit::Move { by: 0, .. } => format!("On {}", TRACKS[clip.track]),
            Edit::Move { .. } | Edit::Start { .. } => {
                format!("Starts at {}", clock(clip.start as f64, step))
            }
            Edit::End { .. } => format!("Ends at {}", clock(clip.end() as f64, step)),
        };
        ctx.announce(said);
    }

    fn rename(&self) {
        let clip = self.current_clip().map(|clip| clip.key);
        let clip = clip.or_else(|| self.doc.selected.get().first().copied());
        if let Some(clip) = clip.and_then(|key| self.doc.clip(key)) {
            self.doc.reveal(&clip);
            self.doc.renaming.set(vec![clip.key]);
        }
    }

    /// An arrow with Alt: a step of the grid, or a track. With Shift too, it
    /// trims: left and right move the end, up and down the start.
    fn edit_of(&self, key: Key, trims: bool) -> Option<Edit> {
        let step = self.doc.axes.get().grid();
        Some(match (key, trims) {
            (Key::ArrowLeft, false) => Edit::Move {
                by: -step,
                tracks: 0,
            },
            (Key::ArrowRight, false) => Edit::Move {
                by: step,
                tracks: 0,
            },
            (Key::ArrowUp, false) => Edit::Move { by: 0, tracks: -1 },
            (Key::ArrowDown, false) => Edit::Move { by: 0, tracks: 1 },
            (Key::ArrowLeft, true) => Edit::End { by: -step },
            (Key::ArrowRight, true) => Edit::End { by: step },
            (Key::ArrowUp, true) => Edit::Start { by: -step },
            (Key::ArrowDown, true) => Edit::Start { by: step },
            _ => return None,
        })
    }

    fn key(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return EventResponse::Ignored;
        };
        let current = self.objects.current();
        if modifiers.alt() && !modifiers.ctrl() && !modifiers.super_key() {
            let Some(edit) = self.edit_of(*key, modifiers.shift()) else {
                return EventResponse::Ignored;
            };
            self.edit(edit, ctx);
            return EventResponse::Handled;
        }
        // What the hand does with the right button, and with Shift and a click.
        if *modifiers == Modifiers::COMMAND {
            let size = self.doc.size.get();
            let (x, y) = match key {
                Key::ArrowLeft => (size.width / 8.0, 0.0),
                Key::ArrowRight => (-size.width / 8.0, 0.0),
                Key::ArrowUp => (0.0, self.doc.axes.get().lane as f32),
                Key::ArrowDown => (0.0, -self.doc.axes.get().lane as f32),
                _ => (0.0, 0.0),
            };
            if (x, y) != (0.0, 0.0) {
                self.doc.pan(x, y);
                return EventResponse::Handled;
            }
        }
        if *modifiers == Modifiers::CTRL
            && *key == Key::Space
            && let Some(clip) = self.current_clip()
        {
            let mut selected = self.doc.selected.get();
            if !selected.remove(&clip.key) {
                selected.insert(clip.key);
            }
            self.doc.select(selected);
            return EventResponse::Handled;
        }
        // From a clip, the arrows go along its track and from track to track
        // through the whole hour. Anything else is a matter of what shows.
        if *modifiers == Modifiers::NONE
            && matches!(
                key,
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
            )
            && let Some(from) = self.current_clip()
        {
            if let Some(next) = self.doc.beside(from.key, *key) {
                self.doc.reveal(&next);
                current.set(Some(next.key));
            }
            return EventResponse::Handled;
        }
        if self.objects.handle_key(event, ctx) {
            return EventResponse::Handled;
        }
        if modifiers.command() || modifiers.alt() {
            return EventResponse::Ignored;
        }
        match key {
            Key::Character('+' | '=') => self.doc.zoom_here(1.5),
            Key::Character('-') => self.doc.zoom_here(1.0 / 1.5),
            Key::F2 => self.rename(),
            Key::Escape if self.drag.borrow().is_some() => self.cancel_drag(),
            Key::Escape if current.get().is_some() => current.set(None),
            Key::Escape if !self.doc.selected.get().is_empty() => {
                self.doc.select(BTreeSet::new());
            }
            _ => return EventResponse::Ignored,
        }
        EventResponse::Handled
    }

    // ── The menu ──

    fn menu(&self, at: Point, ctx: &mut EventContext) -> Option<Box<dyn Widget>> {
        if ctx.context_menu_trigger() == Some(ContextMenuTrigger::Pointer) {
            // A menu is opened at a point of the window.
            let hit = ctx.to_local(at).and_then(|at| self.doc.hit(at, 0.0));
            let key = hit.map(|(clip, _)| clip.key);
            // The menu is about the clip under the pointer from here on.
            self.objects.current().set(key);
        }
        let target = self.target();
        let mut menu = MenuList::new();
        if self.current_clip().is_some() || !target.is_empty() {
            let editor = self.clone();
            menu = menu
                .item(
                    MenuItem::new(lit!("Rename"))
                        .shortcut_label("F2")
                        .on_activate_fn(move |_| editor.rename()),
                )
                .separator();
            let steps = [
                ("Move earlier", "Alt+Left", Key::ArrowLeft, false),
                ("Move later", "Alt+Right", Key::ArrowRight, false),
                ("Move to the track above", "Alt+Up", Key::ArrowUp, false),
                ("Move to the track below", "Alt+Down", Key::ArrowDown, false),
                ("Start earlier", "Alt+Shift+Up", Key::ArrowUp, true),
                ("Start later", "Alt+Shift+Down", Key::ArrowDown, true),
                ("End earlier", "Alt+Shift+Left", Key::ArrowLeft, true),
                ("End later", "Alt+Shift+Right", Key::ArrowRight, true),
            ];
            for (n, (name, keys, key, trims)) in steps.into_iter().enumerate() {
                let edit = self.edit_of(key, trims)?;
                let editor = self.clone();
                menu = menu.item(
                    MenuItem::new(lit!(name))
                        .shortcut_label(keys)
                        .enabled(self.doc.edited(&target, edit).is_some())
                        .on_activate_fn(move |ctx| editor.edit(edit, ctx)),
                );
                if n == 3 {
                    menu = menu.separator();
                }
            }
            menu = menu.separator();
        }
        let (closer, farther, all) = (self.doc.clone(), self.doc.clone(), self.doc.clone());
        Some(Box::new(
            menu.item(
                MenuItem::new(lit!("Zoom in"))
                    .shortcut_label("+")
                    .on_activate_fn(move |_| closer.zoom_here(1.5)),
            )
            .item(
                MenuItem::new(lit!("Zoom out"))
                    .shortcut_label("-")
                    .on_activate_fn(move |_| farther.zoom_here(1.0 / 1.5)),
            )
            .item(
                MenuItem::new(lit!("Show the whole hour")).on_activate_fn(move |_| all.show_all()),
            ),
        ))
    }

    // ── The widgets ──

    /// The picture with all of the above.
    pub fn attach(&self, view: GpuView, ctx: &mut BuildContext) -> WidgetId {
        let on = || self.clone();
        let (pointer, drag, tap, scroll) = (on(), on(), on(), on());
        let (pinch, key, menu) = (on(), on(), on());
        let id = ctx.add(
            view.access_objects(&self.objects)
                .access_description(lit!(format!(
                    "Arrows go from clip to clip. Enter or Space selects one, Ctrl and Space \
                     adds it. Alt with an arrow moves it, Alt and Shift with an arrow trims it, \
                     F2 renames it. The menu edits too. {} with an arrow scrolls.",
                    if cfg!(target_os = "macos") {
                        "Command"
                    } else {
                        "Ctrl"
                    }
                )))
                .scroll_container(PanAxes::BOTH)
                .context_menu(move |at, ctx| menu.menu(at, ctx))
                .context_menu_on_release()
                .on_pointer_event(move |event, ctx| {
                    pointer.pointer(event, ctx);
                    EventResponse::Ignored
                })
                .on_drag(move |phase, ctx| drag.dragged(phase, ctx))
                .on_tap(move |event, ctx| tap.tapped(event, ctx))
                .on_scroll(move |event, ctx| scroll.scrolled(event, ctx))
                .on_pinch(move |phase, _| {
                    if let PinchPhase::Changed { center, scale, .. } = phase {
                        pinch.doc.zoom(f64::from(scale), center.x);
                    }
                })
                .on_key(move |event, ctx| key.key(event, ctx)),
        );
        self.view.set(Some(id));
        id
    }

    /// The field over the clip being renamed.
    pub fn rename_layer(&self) -> AnchorLayer {
        let editor = self.clone();
        AnchorLayer::new()
            .track(&self.doc.axes)
            .items(&self.doc.renaming, move |&key| {
                let clip = editor.doc.clip(key).expect("a clip keeps its key");
                let field = Rename::new(editor.clone(), &clip);
                let doc = editor.doc.clone();
                AnchorItem::new(field, move |_| {
                    doc.clip(key).map_or(Anchor::Hidden, |clip| {
                        let rect = doc.rect(&clip);
                        Anchor::At(Point::new(rect.x, rect.y + rect.height / 2.0))
                    })
                })
                .placement(AnchorPlacement::Trailing { gap: 4.0 })
            })
    }
}

/// A field with the name of a clip, focused when it comes.
struct Rename {
    editor: Editor,
    key: u64,
    text: Signal<String>,
    field: Option<WidgetId>,
}

impl Rename {
    fn new(editor: Editor, clip: &Clip) -> Self {
        Self {
            editor,
            key: clip.key,
            text: Signal::new(clip.name.clone()),
            field: None,
        }
    }
}

impl std::fmt::Debug for Rename {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rename").field("key", &self.key).finish()
    }
}

impl Widget for Rename {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let field = *self.field.get_or_insert_with(|| {
            let (doc, key, text) = (self.editor.doc.clone(), self.key, self.text.clone());
            // Enter and leaving the field keep the name. Escape does not.
            let keep = move || {
                if doc.renaming.get().contains(&key) {
                    doc.renaming.set(Vec::new());
                    let name = text.get().trim().to_string();
                    if !name.is_empty()
                        && let Some(clip) = doc.clip(key)
                        && clip.name != name
                    {
                        doc.change(&[Clip { name, ..clip }]);
                    }
                }
            };
            let (submit, leave) = (keep.clone(), keep);
            let (submitted, escaped) = (self.editor.clone(), self.editor.clone());
            let input = TextInput::new(self.text.clone())
                .label(lit!("Clip name"))
                .on_submit_fn(move |ctx| {
                    submit();
                    submitted.focus(ctx);
                })
                .on_blur_fn(move |_| leave());
            let text = input.handle();
            let id = ctx.add(FixedSize::new().width(180.0).child(input).on_key_preview(
                move |event, ctx| {
                    let WidgetEvent::KeyDown {
                        key: Key::Escape, ..
                    } = event
                    else {
                        return EventResponse::Ignored;
                    };
                    escaped.doc.renaming.set(Vec::new());
                    escaped.focus(ctx);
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

impl Editor {
    fn focus(&self, ctx: &mut EventContext) {
        if let Some(view) = self.view.get() {
            ctx.request_focus(view);
        }
    }
}

impl Document {
    /// Zoom until the clips of `track` can be told apart, and give the first
    /// one there.
    pub fn open_track(&self, track: usize) -> Option<u64> {
        let mut first: Option<Clip> = None;
        self.each_shown(|clip| {
            let at = self.axes.get().start;
            if clip.track == track
                && clip.end() as f64 > at
                && first.as_ref().is_none_or(|f| clip.start < f.start)
            {
                first = Some(clip.clone());
            }
        });
        let first = first?;
        let axes = self.axes.get();
        let mut per_point = axes.per_point.min(crate::model::RATE / 5.0);
        loop {
            self.look(Axes {
                start: first.start as f64,
                per_point,
                ..axes
            });
            self.reveal(&first);
            // A very large window shows too many of them yet.
            if !self.crowded() {
                return Some(first.key);
            }
            per_point /= 2.0;
        }
    }
}
