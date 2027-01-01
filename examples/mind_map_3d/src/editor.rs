// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the pointer, the keyboard and the menus do on the map, and the field
//! that renames a node where it is.

use std::cell::Cell;
use std::rc::Rc;

use teksilo::core::event::{EventResponse, WidgetEvent};
use teksilo::core::widget_builder::ContextMenuTrigger;
use teksilo::gpu::kit::{Flight, OrbitInput};
use teksilo::gpu::{GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::widgets::{
    Anchor, AnchorItem, AnchorLayer, AnchorPlacement, FixedSize, MenuItem, MenuList, TextInput,
};

use crate::document::{Document, apart, middle};
use crate::graph::ROOT;

/// Between a node and its field, in logical points.
const GAP: f32 = 4.0;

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

impl Editor {
    pub fn new(doc: &Document, view: &GpuViewHandle, ctx: &mut BuildContext) -> Self {
        let flight = Flight::new(&doc.camera, ctx).motion(ctx.animate().slow().ease_in_out());
        let (on, to, size) = (doc.clone(), flight.clone(), view.clone());
        // They offer nothing but a click.
        let objects = doc.objects().on_action(move |key, _click, _| {
            on.selection.select(key);
            to.to(on.before(key, size.size()));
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

    // ── The camera ──

    pub fn whole(&self) {
        self.flight.to(self.doc.whole(self.view.size()));
    }

    /// Select a node and go before it.
    pub fn go_to(&self, key: u64) {
        self.doc.selection.select(key);
        self.flight.to(self.doc.before(key, self.view.size()));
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

    fn tap(&self, tap: &TapEvent) {
        let reach = if tap.pointer.kind.is_coarse() {
            20.0
        } else {
            3.0
        };
        let on = self.doc.pick(tap.position, reach, self.view.size());
        match on {
            Some(key) if tap.count == 2 => self.rename(key),
            Some(key) => self.doc.selection.select(key),
            None => self.doc.selection.clear(),
        }
    }

    fn menu(&self, at: Point, ctx: &mut EventContext) -> Option<Box<dyn Widget>> {
        if ctx.context_menu_trigger() == Some(ContextMenuTrigger::Pointer) {
            // A menu is opened at a point of the window.
            let at = ctx.to_local(at)?;
            if let Some(key) = self.doc.pick(at, 3.0, self.view.size()) {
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

    /// What the camera and the objects leave.
    fn key(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return EventResponse::Ignored;
        };
        if modifiers.command() || modifiers.alt() {
            return EventResponse::Ignored;
        }
        match (key, self.target()) {
            (Key::F, _) => self.whole(),
            (Key::Insert | Key::N, _) => self.add(),
            (Key::F2, Some(node)) => self.rename(node),
            (Key::Delete | Key::Backspace, Some(node)) => self.remove(node, ctx),
            _ => return EventResponse::Ignored,
        }
        EventResponse::Handled
    }

    /// Where the keyboard goes into the map: on the selected node where it can
    /// be read, or on the one nearest the middle of the view.
    fn entrance(&self) -> Option<u64> {
        let size = self.view.size();
        let mut seen = self.doc.seen(size);
        seen.retain(|seen| seen.name.is_some());
        let selected = self.doc.selected();
        let on = seen.iter().find(|seen| Some(seen.key) == selected);
        let nearest = || {
            let from_middle = |at: Point| apart(at, middle(size));
            seen.iter()
                .min_by(|a, b| from_middle(a.at).total_cmp(&from_middle(b.at)))
        };
        on.or_else(nearest).map(|seen| seen.key)
    }

    // ── The widgets ──

    /// The picture, with all that is done on it.
    pub fn mount(&self, view: GpuView, ctx: &mut BuildContext) -> WidgetId {
        let [under, enter, tap, hover, leave, key, blur, menu] = [(); 8].map(|()| self.clone());
        let input = OrbitInput::new(&self.doc.camera, &self.view)
            .zoom_to(move |at, size| {
                // The smallest nodes are drawn a little larger than they are.
                let node = under.doc.pick(at, 1.0, size)?;
                let graph = under.doc.graph();
                graph.node(node).map(|node| node.at.as_dvec3().to_array())
            })
            .objects(&self.objects, move || enter.entrance());
        let id = ctx.add(
            input
                .attach(view)
                .access_description(lit!(
                    "Arrows turn the map. Enter goes into it, where arrows move from node to \
                     node, Enter or Space goes before one and Escape comes back. N adds a node, \
                     F2 renames one, Delete removes one and all under it, F shows the whole map."
                ))
                .on_tap(move |event, _| tap.tap(event))
                .on_pointer_event(move |event, _| {
                    if let WidgetEvent::PointerMove {
                        position, pointer, ..
                    } = event
                        && pointer.kind.hovers()
                        // A drag is not about what it passes over.
                        && pointer.buttons.is_empty()
                    {
                        let on = hover.doc.pick(*position, 3.0, hover.view.size());
                        hover.doc.hover(on);
                    }
                    EventResponse::Ignored
                })
                .on_hover(move |over, _| {
                    if !over {
                        leave.doc.hover(None);
                    }
                })
                .on_key(move |event, ctx| match input.key(event, ctx) {
                    EventResponse::Ignored => key.key(event, ctx),
                    handled => handled,
                })
                .on_focus(move |gained, ctx| {
                    // The field of a node comes back where it was opened.
                    let away = !ctx.focus_lost_to_own_menu() && blur.doc.renaming.get().is_empty();
                    if !gained && away {
                        blur.objects.current().set(None);
                    }
                })
                .context_menu(move |at, ctx| menu.menu(at, ctx)),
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
                    let seen = doc.see(key, size);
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
