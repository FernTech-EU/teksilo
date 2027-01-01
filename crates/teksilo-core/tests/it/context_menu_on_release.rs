// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A context menu and a drag on one button:
//! [`context_menu_on_release`](teksilo_core::WidgetBuilder::context_menu_on_release).
//!
//! [`arbitration_matrix`](crate::arbitration_matrix) presses the primary
//! button; these are the presses of the secondary one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::common::{Leaf, Stack};
use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::event::{ButtonMask, EventResponse, PointerButton, WidgetEvent};
use teksilo_core::gesture::DragPhase;
use teksilo_core::pointer::{CancelReason, EventTime, PointerInfo};
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_core::widget_builder::{ContextMenuTrigger, WidgetBuilder};
use teksilo_core::widget_tree::WidgetTree;

const AT: Point = Point { x: 100.0, y: 80.0 };
/// Less than a drag, for a mouse.
const NEAR: Point = Point { x: 102.0, y: 81.0 };
const FAR: Point = Point { x: 160.0, y: 80.0 };

/// Where each menu opened, and which one.
type Opened = Rc<RefCell<Vec<(&'static str, Point)>>>;

fn menu(
    name: &'static str,
    opened: &Opened,
) -> impl Fn(Point, &mut teksilo_core::widget::EventContext) -> Option<Box<dyn Widget>> + 'static {
    let opened = opened.clone();
    move |point, ctx| {
        if ctx.context_menu_trigger() == Some(ContextMenuTrigger::Pointer) {
            opened.borrow_mut().push((name, point));
        }
        Some(Box::new(Leaf::new()))
    }
}

struct Fixture {
    tree: WidgetTree,
    opened: Opened,
    drags: Rc<Cell<usize>>,
}

/// A view that drags with any button and has a menu.
fn view(on_release: bool) -> Fixture {
    let opened = Opened::default();
    let drags = Rc::new(Cell::new(0));
    let seen = drags.clone();
    let mut tree = WidgetTree::new();
    let view = Leaf::new()
        .on_drag(move |phase, _| {
            if matches!(phase, DragPhase::Started { .. }) {
                seen.set(seen.get() + 1);
            }
        })
        .context_menu(menu("view", &opened));
    tree.add(if on_release {
        view.context_menu_on_release()
    } else {
        view
    });
    tree.layout(SizeProposal::exact(400.0, 300.0));
    Fixture {
        tree,
        opened,
        drags,
    }
}

fn release(tree: &mut WidgetTree, at: Point) {
    tree.pointer_up_button(at, PointerButton::Secondary);
    tree.assert_no_leaked_pointer_state();
}

impl Fixture {
    fn down(&mut self) {
        self.tree.pointer_down_button(AT, PointerButton::Secondary);
    }

    fn up(&mut self, at: Point) {
        release(&mut self.tree, at);
    }

    fn opened(&self) -> Vec<(&'static str, Point)> {
        self.opened.borrow().clone()
    }
}

#[test]
fn a_click_opens_the_menu_where_it_is_released() {
    let mut f = view(true);
    f.down();
    assert!(f.opened().is_empty());
    f.tree.pointer_move(NEAR);
    f.up(NEAR);
    assert_eq!(f.opened(), [("view", NEAR)]);
    assert_eq!(f.tree.active_overlays().len(), 1);
    assert_eq!(f.drags.get(), 0);
}

#[test]
fn a_drag_opens_none_and_drags() {
    let mut f = view(true);
    f.down();
    f.tree.pointer_move(FAR);
    f.up(FAR);
    assert!(f.opened().is_empty());
    assert_eq!(f.drags.get(), 1);
}

#[test]
fn going_away_and_coming_back_is_not_a_click() {
    // With no drag handler to win the press either.
    let opened = Opened::default();
    let mut tree = WidgetTree::new();
    tree.add(
        Leaf::new()
            .context_menu(menu("view", &opened))
            .context_menu_on_release(),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.pointer_down_button(AT, PointerButton::Secondary);
    tree.pointer_move(FAR);
    tree.pointer_move(AT);
    release(&mut tree, AT);
    assert!(opened.borrow().is_empty());
    // A release that is itself the first sign of a move.
    tree.pointer_down_button(AT, PointerButton::Secondary);
    release(&mut tree, FAR);
    assert!(opened.borrow().is_empty());
}

#[test]
fn a_cancelled_press_opens_none() {
    let mut f = view(true);
    f.down();
    f.tree.dispatch_event(WidgetEvent::PointerCancel {
        window_position: Some(AT),
        reason: CancelReason::Platform,
        pointer: PointerInfo::mouse(EventTime::ZERO),
    });
    f.up(AT);
    assert!(f.opened().is_empty());
}

#[test]
fn a_tap_handler_that_takes_the_button_has_the_click() {
    let opened = Opened::default();
    let taps = Rc::new(Cell::new(0));
    let count = taps.clone();
    let mut tree = WidgetTree::new();
    tree.add(
        Leaf::new()
            .on_tap(move |_, _| count.set(count.get() + 1))
            .accept_tap_buttons(ButtonMask::PRIMARY | ButtonMask::SECONDARY)
            .context_menu(menu("view", &opened))
            .context_menu_on_release(),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.pointer_down_button(AT, PointerButton::Secondary);
    release(&mut tree, AT);
    assert_eq!(taps.get(), 1);
    assert!(opened.borrow().is_empty());
}

#[test]
fn a_widget_that_only_captures_the_press_still_has_its_menu() {
    let opened = Opened::default();
    let mut tree = WidgetTree::new();
    tree.add(
        Leaf::new()
            .on_pointer_event(|event, ctx| {
                if matches!(event, WidgetEvent::PointerDown { .. }) {
                    ctx.capture_pointer();
                }
                EventResponse::Handled
            })
            .context_menu(menu("view", &opened))
            .context_menu_on_release(),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.pointer_down_button(AT, PointerButton::Secondary);
    release(&mut tree, AT);
    assert_eq!(*opened.borrow(), [("view", AT)]);
}

#[test]
fn a_release_of_another_button_opens_none() {
    let mut f = view(true);
    f.down();
    f.tree.pointer_up_button(AT, PointerButton::Middle);
    assert!(f.opened().is_empty());
}

#[test]
fn without_it_the_menu_opens_at_the_press() {
    let mut f = view(false);
    f.down();
    assert_eq!(f.opened(), [("view", AT)]);
    f.up(AT);
    assert_eq!(f.opened().len(), 1);
}

#[test]
fn the_closest_menu_decides_for_the_ones_above() {
    for (inner_waits, outer_waits) in [(true, false), (false, true)] {
        // The inner one declines, so that both are asked, inside out.
        let asked = Opened::default();
        let mut tree = WidgetTree::new();
        let log = asked.clone();
        let inner = Leaf::new().context_menu(move |point, _| {
            log.borrow_mut().push(("inner", point));
            None
        });
        let inner = tree.add(if inner_waits {
            inner.context_menu_on_release()
        } else {
            inner
        });
        let outer = Stack::new()
            .child(inner)
            .context_menu(menu("outer", &asked));
        tree.add(if outer_waits {
            outer.context_menu_on_release()
        } else {
            outer
        });
        tree.layout(SizeProposal::exact(400.0, 300.0));
        tree.pointer_down_button(AT, PointerButton::Secondary);
        let both = [("inner", AT), ("outer", AT)];
        assert_eq!(asked.borrow().len(), if inner_waits { 0 } else { 2 });
        release(&mut tree, AT);
        assert_eq!(*asked.borrow(), both, "{inner_waits} {outer_waits}");
    }
}

#[test]
fn a_view_that_is_hidden_under_the_press_opens_none() {
    let shown = Signal::new(true);
    let opened = Opened::default();
    let mut tree = WidgetTree::new();
    let view = tree.add(
        Leaf::new()
            .context_menu(menu("view", &opened))
            .context_menu_on_release()
            .visible_when(shown.clone()),
    );
    tree.add(Stack::new().child(view));
    let size = SizeProposal::exact(400.0, 300.0);
    tree.layout(size);
    tree.pointer_down_button(AT, PointerButton::Secondary);
    shown.set(false);
    tree.layout(size);
    release(&mut tree, AT);
    assert!(opened.borrow().is_empty());
}

#[test]
fn a_pen_does_as_a_mouse() {
    use teksilo_core::event::Modifiers;
    use teksilo_tokens::{PenKind, PointerKind};
    for (to, opens) in [(AT, 1), (FAR, 0)] {
        let mut f = view(true);
        let mut pen = PointerInfo::mouse(EventTime::ZERO);
        pen.id = f.tree.new_contact();
        pen.kind = PointerKind::Pen(PenKind::Pen);
        let with = |mut event: WidgetEvent| {
            match &mut event {
                WidgetEvent::PointerDown { pointer, .. }
                | WidgetEvent::PointerMove { pointer, .. }
                | WidgetEvent::PointerUp { pointer, .. } => *pointer = pen,
                _ => unreachable!(),
            }
            event
        };
        let button = PointerButton::Secondary;
        f.tree
            .dispatch_event(with(WidgetEvent::pointer_down(AT, button, Modifiers::NONE)));
        assert!(f.opened().is_empty());
        f.tree.dispatch_event(with(WidgetEvent::pointer_move(to)));
        f.tree
            .dispatch_event(with(WidgetEvent::pointer_up(to, button, Modifiers::NONE)));
        assert_eq!(f.opened().len(), opens);
        f.tree.assert_no_leaked_pointer_state();
    }
}

#[test]
fn a_held_finger_opens_the_menu_as_ever() {
    let opened = [false, true].map(|on_release| {
        let opened = Opened::default();
        let mut tree = WidgetTree::new();
        let view = Leaf::new().context_menu(menu("view", &opened));
        tree.add(if on_release {
            view.context_menu_on_release()
        } else {
            view
        });
        tree.layout(SizeProposal::exact(400.0, 300.0));
        let finger = tree.new_contact();
        tree.touch_down(finger, AT);
        tree.advance_time(std::time::Duration::from_millis(600));
        let held = tree.active_overlays().len();
        tree.touch_up(finger, AT);
        tree.assert_no_leaked_pointer_state();
        (held, tree.active_overlays().len())
    });
    assert_eq!(opened[0], opened[1]);
    assert_eq!(opened[1].1, 1);
}
