// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the pointer, the keyboard and the menus do on the scan.

use std::cell::Cell;
use std::rc::Rc;

use teksilo::core::event::{EventResponse, WidgetEvent};
use teksilo::core::widget_builder::ContextMenuTrigger;
use teksilo::gpu::kit::{Flight, Orbit, OrbitInput};
use teksilo::gpu::{GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::widgets::{MenuItem, MenuList};

use crate::document::{Document, Measure, position};

/// How far from a point of the scan the pointer may be, in logical points.
const REACH: f32 = 6.0;

/// Brings the camera somewhere, and then the point of the scan that is shown to
/// the middle of the view: for the keyboard, or if one is shown already. `Clone`
/// shares it.
#[derive(Clone)]
struct Trip {
    flight: Flight,
    /// And whether it is for the keyboard.
    end: Rc<Cell<Option<(Orbit, bool)>>>,
}

impl Trip {
    fn new(doc: &Document, view: &GpuViewHandle, ctx: &mut BuildContext) -> Self {
        let flight = Flight::new(&doc.camera, ctx).motion(ctx.animate().slow().ease_in_out());
        let end = Rc::new(Cell::new(None));
        let (on, view, arrival) = (doc.clone(), view.clone(), end.clone());
        ctx.effect(&doc.camera, move |camera| {
            if let Some((end, keyboard)) = arrival.get()
                && end == *camera
            {
                arrival.set(None);
                if keyboard || on.under.get().is_some() {
                    on.point_at(middle(&on, &view));
                }
            }
        });
        Self { flight, end }
    }

    fn to(&self, camera: Orbit, keyboard: bool) {
        self.end.set(Some((camera, keyboard)));
        self.flight.to(camera);
    }
}

/// The point in the middle of the view, which is the keyboard's pointer.
fn middle(doc: &Document, view: &GpuViewHandle) -> Option<[f64; 3]> {
    let size = view.size();
    doc.pick(Point::new(size.width / 2.0, size.height / 2.0), REACH, size)
}

/// `Clone` shares it.
#[derive(Clone)]
pub struct Editor {
    pub doc: Document,
    pub view: GpuViewHandle,
    pub objects: AccessObjects,
    trip: Trip,
    widget: Rc<Cell<Option<WidgetId>>>,
}

impl Editor {
    pub fn new(doc: &Document, view: &GpuViewHandle, ctx: &mut BuildContext) -> Self {
        let trip = Trip::new(doc, view, ctx);
        let (on, to, size) = (doc.clone(), trip.clone(), view.clone());
        // They offer nothing but a click.
        let objects = doc.objects().on_action(move |key, _click, _| {
            on.select(key as u32);
            if let Some(measure) = on.selected() {
                to.to(on.before(&measure, size.size()), true);
            }
        });
        Self {
            doc: doc.clone(),
            view: view.clone(),
            objects,
            trip,
            widget: Rc::default(),
        }
    }

    #[cfg(test)]
    pub fn widget(&self) -> Option<WidgetId> {
        self.widget.get()
    }

    // ── The camera ──

    pub fn whole(&self, keyboard: bool) {
        self.trip.to(self.doc.whole(self.view.size()), keyboard);
    }

    pub fn go_to(&self, measure: &Measure) {
        self.trip
            .to(self.doc.before(measure, self.view.size()), false);
    }

    // ── The measures ──

    /// Put an end of a measure where there is a point of the scan.
    fn put(&self, end: Option<[f64; 3]>, ctx: &mut EventContext) {
        let Some(end) = end else {
            ctx.announce("No point of the scan there");
            return;
        };
        match self.doc.put(end) {
            Some(measure) => ctx.announce(format!("{}, {}", measure.length(), measure.parts())),
            None => ctx.announce(format!("First end at {}", position(end))),
        }
    }

    /// Give up the measure that has one end.
    fn cancel(&self, ctx: &mut EventContext) -> bool {
        let pending = self.doc.first.get().is_some();
        if pending {
            self.doc.first.set(None);
            ctx.announce("Measure given up");
        }
        pending
    }

    /// The next command is about the measure the keyboard is on, if it is on one.
    fn select_current(&self) {
        if let Some(key) = self.objects.current().get() {
            self.doc.select(key as u32);
        }
    }

    pub fn remove(&self, ctx: &mut EventContext) {
        self.select_current();
        let Some(gone) = self.doc.remove() else {
            return;
        };
        // The keyboard stays in the picture, on what is selected now.
        let inside = self.objects.current();
        if inside.get().is_some() {
            inside.set(self.doc.selected().map(|measure| measure.key.into()));
        }
        ctx.announce(format!("{} removed", gone.name()));
    }

    fn middle(&self) -> Option<[f64; 3]> {
        middle(&self.doc, &self.view)
    }

    // ── The pointer ──

    fn tap(&self, tap: &TapEvent, ctx: &mut EventContext) {
        let size = self.view.size();
        let written = self.doc.written_at(tap.position, size);
        if let (None, Some(key)) = (self.doc.first.get(), written) {
            self.doc.select(key);
            return;
        }
        let reach = if tap.pointer.kind.is_coarse() {
            20.0
        } else {
            REACH
        };
        self.put(self.doc.pick(tap.position, reach, size), ctx);
    }

    fn row(
        &self,
        name: &'static str,
        run: impl Fn(&Self, &mut EventContext) + 'static,
    ) -> MenuItem {
        let editor = self.clone();
        MenuItem::new(lit!(name)).on_activate_fn(move |ctx| run(&editor, ctx))
    }

    fn menu(&self, at: Point, ctx: &mut EventContext) -> Option<Box<dyn Widget>> {
        let size = self.view.size();
        let mut end = self.middle();
        if ctx.context_menu_trigger() == Some(ContextMenuTrigger::Pointer) {
            // A menu is opened at a point of the window.
            let at = ctx.to_local(at)?;
            end = self.doc.pick(at, REACH, size);
            if let Some(key) = self.doc.written_at(at, size) {
                self.doc.select(key);
            }
        } else {
            self.select_current();
        }
        let mut menu = MenuList::new();
        if end.is_some() {
            let name = match self.doc.first.get() {
                Some(_) => "Measure to here",
                None => "Measure from here",
            };
            menu = menu.item(self.row(name, move |on, ctx| on.put(end, ctx)));
        }
        if let Some(measure) = self.doc.selected() {
            menu = menu
                .item(self.row("Go to the measure", move |on, _| on.go_to(&measure)))
                .item(self.row("Remove the measure", |on, ctx| on.remove(ctx)));
        }
        Some(Box::new(
            menu.item(self.row("Whole scan", |on, _| on.whole(false))),
        ))
    }

    // ── The keyboard ──

    fn key(&self, event: &WidgetEvent, ctx: &mut EventContext) -> EventResponse {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return EventResponse::Ignored;
        };
        if modifiers.command() || modifiers.alt() {
            return EventResponse::Ignored;
        }
        match key {
            Key::Escape if self.cancel(ctx) => {}
            Key::F => self.whole(true),
            Key::M => self.put(self.middle(), ctx),
            Key::Delete | Key::Backspace => self.remove(ctx),
            _ => return EventResponse::Ignored,
        }
        EventResponse::Handled
    }

    // ── The widget ──

    /// The picture, with all that is done on it.
    pub fn mount(&self, view: GpuView, ctx: &mut BuildContext) -> WidgetId {
        let [under, enter, tap, hover, leave, key, blur, menu] = [(); 8].map(|()| self.clone());
        let input = OrbitInput::new(&self.doc.camera, &self.view)
            .zoom_to(move |at, size| under.doc.pick(at, REACH, size))
            .objects(&self.objects, move || {
                let doc = &enter.doc;
                let first = || doc.measures.with_item(0, Measure::clone);
                doc.selected().or_else(first).map(|m| m.key.into())
            });
        let id = ctx.add(
            input
                .attach(view)
                .access_description(lit!(
                    "Arrows turn the scan. M puts an end of a measure on the point in the middle \
                     of the view, Escape gives it up. Enter goes into the measures, where arrows \
                     move from one to another and Delete removes one, and Escape comes back. F \
                     shows the whole scan."
                ))
                .on_tap(move |event, ctx| tap.tap(event, ctx))
                .on_pointer_event(move |event, _| {
                    if let WidgetEvent::PointerMove {
                        position, pointer, ..
                    } = event
                        && pointer.kind.hovers()
                        // A drag is not about what it passes over.
                        && pointer.buttons.is_empty()
                    {
                        let on = hover.doc.pick(*position, REACH, hover.view.size());
                        hover.doc.point_at(on);
                    }
                    EventResponse::Ignored
                })
                .on_hover(move |over, _| {
                    if !over {
                        leave.doc.point_at(None);
                    }
                })
                .on_key(move |event, ctx| {
                    let camera = key.doc.camera.get();
                    let handled = match input.key(event, ctx) {
                        EventResponse::Ignored => key.key(event, ctx),
                        handled => handled,
                    };
                    if key.doc.camera.get() != camera {
                        key.doc.point_at(key.middle());
                    }
                    handled
                })
                .on_focus(move |gained, ctx| {
                    if !gained && !ctx.focus_lost_to_own_menu() {
                        blur.objects.current().set(None);
                    }
                })
                .context_menu(move |at, ctx| menu.menu(at, ctx)),
        );
        self.widget.set(Some(id));
        id
    }
}
