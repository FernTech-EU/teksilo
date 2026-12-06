// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `EventContext::ensure_widget_visible` aimed at a dormant node.
//!
//! A handler that shows a hidden branch and asks to reveal a widget inside it
//! used to have the request drained at once, against the bounds the dormant
//! target had (stale, or never laid out), so nothing useful scrolled. These
//! tests pin the deferred request that replaced that: held while the target is
//! dormant, settled at the end of the next layout pass with fresh bounds, the
//! same contract as a focus request (see `focus_request_tests`).
//!
//! The scroll container here is a recording stand-in; the end-to-end test with
//! a real `ScrollArea` inside a real `Switcher` lives in `teksilo-widgets-base`
//! (`tests/it/deferred_widget_reveal.rs`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use teksilo_canvas::{Point, Rect, SizeProposal};

use crate::event::{EventResponse, WidgetEvent};
use crate::signal::Signal;
use crate::test_widgets::{FillWidget, StackWidget};
use crate::widget_builder::WidgetBuilder;
use crate::widget_id::WidgetId;
use crate::widget_tree::WidgetTree;

/// A clipping container that places its one child `offset` below its own top,
/// outside its viewport, so a reveal of that child has a reason to dispatch
/// `ScrollIntoView`.
#[derive(Debug)]
struct Below {
    child: WidgetId,
    offset: f32,
}

impl crate::widget::Widget for Below {
    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &crate::widget::LayoutContext,
    ) -> crate::widget::LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [crate::widget::WidgetPlacement],
        _ctx: &crate::widget::LayoutContext,
    ) {
        for c in children.iter_mut() {
            c.origin = Point::new(bounds.x, bounds.y + self.offset);
            c.size = teksilo_canvas::Size::new(bounds.width, 20.0);
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        vec![self.child]
    }
}

fn size() -> SizeProposal {
    SizeProposal::exact(400.0, 300.0)
}

/// What a handler asks to reveal: a target and its margin, or a list of them.
type Requests = Rc<RefCell<Vec<(WidgetId, f32)>>>;

/// A `visible_when(shown)` branch holding a clipping `scroller` whose child
/// `target` sits 500 px below the viewport, and an inert `go` node whose tap
/// shows the branch (when `show_on_tap`) and then makes every request in
/// `requests`. The scroller records each `ScrollIntoView` it receives.
struct Fixture {
    tree: WidgetTree,
    go: WidgetId,
    /// A second widget in the branch, outside the clipping scroller.
    other: WidgetId,
    target: WidgetId,
    shown: Signal<bool>,
    requests: Requests,
    received: Rc<RefCell<Vec<(Rect, f32)>>>,
}

fn fixture(show_on_tap: bool, start_shown: bool) -> Fixture {
    let shown = Signal::new(start_shown);
    let requests: Requests = Rc::new(RefCell::new(Vec::new()));
    let received: Rc<RefCell<Vec<(Rect, f32)>>> = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new();
    let target = tree.add(FillWidget::new());
    let scroller = {
        let received = received.clone();
        tree.add(
            Below {
                child: target,
                offset: 500.0,
            }
            .on_scroll(move |ev, _ctx| match ev {
                WidgetEvent::ScrollIntoView {
                    target_bounds,
                    margin,
                    ..
                } => {
                    received.borrow_mut().push((*target_bounds, *margin));
                    EventResponse::Handled
                }
                _ => EventResponse::Ignored,
            })
            .clips_children(true),
        )
    };
    let other = tree.add(FillWidget::new());
    let branch = tree.add(StackWidget::new().child(scroller).child(other));
    tree.visible_when(branch, shown.clone());
    let go = {
        let (shown, requests) = (shown.clone(), requests.clone());
        tree.add(FillWidget::new().on_tap(move |_, ctx| {
            if show_on_tap {
                shown.set(true);
            }
            for &(id, margin) in requests.borrow().iter() {
                ctx.ensure_widget_visible_with_margin(id, margin);
            }
        }))
    };
    tree.add(StackWidget::new().child(branch).child(go));
    tree.layout(size());
    assert_eq!(
        tree.is_active(target),
        start_shown,
        "fixture: the branch starts as asked"
    );
    requests.borrow_mut().push((target, 0.0));
    Fixture {
        tree,
        go,
        other,
        target,
        shown,
        requests,
        received,
    }
}

/// The handler shows the branch and asks for its widget: nothing is revealed
/// against the dormant bounds, and the pass that wakes the branch reveals the
/// widget against the bounds it has just been given. Without the deferral the
/// drain read the never-laid-out bounds, judged them inside the never-laid-out
/// viewport and dispatched nothing at all.
#[test]
fn a_reveal_into_a_branch_the_handler_shows_lands_after_the_layout() {
    let mut f = fixture(true, false);
    f.tree.click(f.go);
    assert!(
        f.received.borrow().is_empty(),
        "a dormant target is never revealed against its stale bounds"
    );
    assert!(f.tree.has_pending_widget_reveal());
    f.tree.layout(size());
    assert!(f.tree.is_active(f.target));
    let fresh = f.tree.bounds(f.target);
    assert!(fresh.y >= 500.0, "fixture: laid out below the viewport");
    assert_eq!(
        *f.received.borrow(),
        vec![(fresh, 0.0)],
        "revealed once, with the bounds the waking pass gave it"
    );
    assert!(!f.tree.has_pending_widget_reveal(), "settled by the pass");
}

/// A target that stays dormant drops the request at the end of the pass, and
/// showing it later reveals nothing. The pass here has nothing to lay out, so
/// this also covers the settle on the pass's idle early return.
#[test]
fn a_reveal_whose_target_stays_dormant_is_dropped() {
    let mut f = fixture(false, false);
    f.tree.click(f.go);
    assert!(f.tree.has_pending_widget_reveal());
    f.tree.layout(size());
    assert!(!f.tree.has_pending_widget_reveal(), "dropped by the pass");
    f.shown.set(true);
    f.tree.layout(size());
    assert!(f.tree.is_active(f.target));
    assert!(
        f.received.borrow().is_empty(),
        "a stale reveal does not come back when its target finally wakes"
    );
}

/// An active target is revealed as the handler returns, before any layout, and
/// nothing is held for the pass.
#[test]
fn a_reveal_of_an_active_target_is_immediate() {
    let mut f = fixture(false, true);
    let bounds = f.tree.bounds(f.target);
    f.tree.click(f.go);
    assert_eq!(*f.received.borrow(), vec![(bounds, 0.0)]);
    assert!(!f.tree.has_pending_widget_reveal());
    f.tree.layout(size());
    assert_eq!(f.received.borrow().len(), 1, "not revealed a second time");
}

/// A later request for the same dormant target replaces the earlier one: one
/// reveal, with the later margin.
#[test]
fn a_later_reveal_of_the_same_target_replaces_the_held_one() {
    let mut f = fixture(true, false);
    f.requests.borrow_mut().push((f.target, 7.0));
    f.tree.click(f.go);
    f.tree.layout(size());
    let fresh = f.tree.bounds(f.target);
    assert_eq!(*f.received.borrow(), vec![(fresh, 7.0)]);
}

/// Requests for distinct dormant targets all wait; each is settled on its own.
#[test]
fn several_dormant_targets_wait_together() {
    let mut f = fixture(true, false);
    // `other` has no scroll container to reveal it, so its request settles
    // without a dispatch and must not disturb the target's.
    assert!(!f.tree.is_active(f.other));
    f.requests.borrow_mut().insert(0, (f.other, 3.0));
    f.tree.click(f.go);
    f.tree.layout(size());
    let fresh = f.tree.bounds(f.target);
    assert_eq!(*f.received.borrow(), vec![(fresh, 0.0)]);
    assert!(!f.tree.has_pending_widget_reveal());
}

/// An id that is not in the tree stays a no-op: nothing is held, nothing
/// scrolls.
#[test]
fn a_reveal_of_a_missing_widget_is_a_no_op() {
    let mut f = fixture(true, false);
    let gone = f.tree.add(FillWidget::new());
    f.tree.destroy_subtree(gone);
    *f.requests.borrow_mut() = vec![(gone, 0.0)];
    f.tree.click(f.go);
    assert!(!f.tree.has_pending_widget_reveal());
    f.tree.layout(size());
    assert!(f.received.borrow().is_empty());
}

/// A held target destroyed before the pass takes its request with it.
#[test]
fn a_destroyed_target_drops_the_held_reveal() {
    let mut f = fixture(true, false);
    f.tree.click(f.go);
    f.tree.destroy_subtree(f.target);
    f.tree.layout(size());
    assert!(f.received.borrow().is_empty());
    assert!(!f.tree.has_pending_widget_reveal());
}

/// A handler that both focuses and reveals the dormant target: the focus lands
/// and the reveal is still answered in the same pass, after it.
#[test]
fn a_reveal_and_a_focus_request_settle_in_the_same_pass() {
    let shown = Signal::new(false);
    let order: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new();
    let target = {
        let order = order.clone();
        tree.add(FillWidget::new().focusable().on_focus(move |gained, _| {
            if gained {
                order.borrow_mut().push("focus");
            }
        }))
    };
    let scroller = {
        let order = order.clone();
        tree.add(
            Below {
                child: target,
                offset: 500.0,
            }
            .on_scroll(move |ev, _ctx| match ev {
                WidgetEvent::ScrollIntoView { .. } => {
                    order.borrow_mut().push("scroll");
                    EventResponse::Handled
                }
                _ => EventResponse::Ignored,
            })
            .clips_children(true),
        )
    };
    let branch = tree.add(StackWidget::new().child(scroller));
    tree.visible_when(branch, shown.clone());
    let asked = Rc::new(Cell::new(false));
    let go = {
        let (shown, asked) = (shown.clone(), asked.clone());
        tree.add(FillWidget::new().on_tap(move |_, ctx| {
            shown.set(true);
            ctx.request_focus(target);
            ctx.ensure_widget_visible(target);
            asked.set(true);
        }))
    };
    tree.add(StackWidget::new().child(branch).child(go));
    tree.layout(size());
    tree.click(go);
    assert!(asked.get());
    assert!(order.borrow().is_empty(), "both wait for the page");
    tree.layout(size());
    assert_eq!(tree.focused(), Some(target));
    // Focus reveals the node it lands on (programmatic focus scrolls), then
    // the held reveal is asked in turn; this recording container does not
    // scroll, so both reach it.
    assert_eq!(*order.borrow(), vec!["focus", "scroll", "scroll"]);
    assert!(!tree.has_pending_widget_reveal());
}

/// A handler that only asks for a hidden widget, and dirties nothing, still
/// gets the pass that decides the request right after it: the post-dispatch
/// sweep lays a window out when `needs_structural_layout` says so. Without
/// that, the tree stayed idle, the request outlived the handler, and the pass
/// that later showed the branch for an unrelated reason scrolled to it.
#[test]
fn a_held_reveal_asks_for_the_pass_that_decides_it() {
    let mut f = fixture(false, false);
    f.tree.layout(size());
    assert!(!f.tree.needs_structural_layout(), "fixture: settled");
    f.tree.click(f.go);
    assert!(
        f.tree.needs_structural_layout(),
        "a held reveal needs the next pass at once"
    );
    // What `teksilo_app::cross_window::sweep_window` does after every event.
    if f.tree.needs_structural_layout() {
        f.tree.layout(size());
    }
    assert!(!f.tree.has_pending_widget_reveal(), "decided by that pass");
    assert!(!f.tree.needs_structural_layout());
    // Much later, something else shows the branch.
    f.shown.set(true);
    f.tree.layout(size());
    assert!(f.tree.is_active(f.target));
    assert!(
        f.received.borrow().is_empty(),
        "the stale request must not scroll when the branch shows later"
    );
}

/// A clipping container that places each child at its own offset below its
/// top, outside its viewport, and records every `ScrollIntoView` it receives.
#[derive(Debug)]
struct Rows {
    kids: Vec<(WidgetId, f32)>,
}

impl crate::widget::Widget for Rows {
    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &crate::widget::LayoutContext,
    ) -> crate::widget::LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [crate::widget::WidgetPlacement],
        _ctx: &crate::widget::LayoutContext,
    ) {
        for c in children.iter_mut() {
            if let Some(&(_, offset)) = self.kids.iter().find(|(id, _)| *id == c.id) {
                c.origin = Point::new(bounds.x, bounds.y + offset);
                c.size = teksilo_canvas::Size::new(bounds.width, 20.0);
            }
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        self.kids.iter().map(|&(id, _)| id).collect()
    }
}

/// Two targets in one scroll container, asked for in one handler: the first
/// on a branch the handler shows, the second already on screen's content.
/// They must land in the order asked, or the earlier request, settled after
/// the pass, undoes the later one. The second used to be revealed as the
/// handler returned and the first only after the pass.
#[test]
fn reveals_in_one_container_land_in_the_order_asked() {
    let shown = Signal::new(false);
    let received: Rc<RefCell<Vec<Rect>>> = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new();
    let first = tree.add(FillWidget::new());
    let branch = tree.add(StackWidget::new().child(first));
    tree.visible_when(branch, shown.clone());
    let second = tree.add(FillWidget::new());
    let scroller = {
        let received = received.clone();
        tree.add(
            Rows {
                kids: vec![(branch, 500.0), (second, 900.0)],
            }
            .on_scroll(move |ev, _ctx| match ev {
                WidgetEvent::ScrollIntoView { target_bounds, .. } => {
                    received.borrow_mut().push(*target_bounds);
                    EventResponse::Handled
                }
                _ => EventResponse::Ignored,
            })
            .clips_children(true),
        )
    };
    let go = {
        let shown = shown.clone();
        tree.add(FillWidget::new().on_tap(move |_, ctx| {
            shown.set(true);
            ctx.ensure_widget_visible(first);
            ctx.ensure_widget_visible(second);
        }))
    };
    tree.add(StackWidget::new().child(scroller).child(go));
    tree.layout(size());
    assert!(tree.is_active(second) && !tree.is_active(first), "fixture");

    tree.click(go);
    assert!(
        received.borrow().is_empty(),
        "the active target waits behind the held one"
    );
    tree.layout(size());
    let (first_bounds, second_bounds) = (tree.bounds(first), tree.bounds(second));
    assert_ne!(first_bounds, second_bounds, "fixture: distinct rows");
    assert_eq!(*received.borrow(), vec![first_bounds, second_bounds]);
    assert!(!tree.has_pending_widget_reveal());
}

/// A clipping container that culls: it parks its one child, keeps writing that
/// child's position on every pass (as `SceneView` does for a card outside its
/// retention region) and records every `ScrollIntoView` it receives.
#[derive(Debug)]
struct ParkingBelow {
    child: WidgetId,
}

impl crate::widget::Widget for ParkingBelow {
    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &crate::widget::LayoutContext,
    ) -> crate::widget::LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [crate::widget::WidgetPlacement],
        _ctx: &crate::widget::LayoutContext,
    ) {
        for c in children.iter_mut() {
            c.origin = Point::new(bounds.x, bounds.y + 500.0);
            c.size = teksilo_canvas::Size::ZERO;
            c.dormant = true;
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        vec![self.child]
    }

    fn culls_children(&self) -> bool {
        true
    }
}

/// A culling parent with one parked child, which holds a `visible_when(false)`
/// leaf, and a `go` node whose tap reveals whatever `requests` names.
fn culled_fixture() -> (
    WidgetTree,
    WidgetId,
    WidgetId,
    WidgetId,
    Requests,
    Rc<RefCell<Vec<Rect>>>,
) {
    let received: Rc<RefCell<Vec<Rect>>> = Rc::new(RefCell::new(Vec::new()));
    let requests: Requests = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new();
    let hidden = tree.add(FillWidget::new());
    tree.visible_when(hidden, Signal::new(false));
    let card = tree.add(StackWidget::new().child(hidden));
    let culler = {
        let received = received.clone();
        tree.add(
            ParkingBelow { child: card }
                .on_scroll(move |ev, _ctx| match ev {
                    WidgetEvent::ScrollIntoView { target_bounds, .. } => {
                        received.borrow_mut().push(*target_bounds);
                        EventResponse::Handled
                    }
                    _ => EventResponse::Ignored,
                })
                .clips_children(true),
        )
    };
    let go = {
        let requests = requests.clone();
        tree.add(FillWidget::new().on_tap(move |_, ctx| {
            for &(id, margin) in requests.borrow().iter() {
                ctx.ensure_widget_visible_with_margin(id, margin);
            }
        }))
    };
    tree.add(StackWidget::new().child(culler).child(go));
    tree.layout(size());
    tree.layout(size());
    assert!(!tree.is_active(card), "fixture: the culler parked the card");
    (tree, go, card, hidden, requests, received)
}

/// A child a culling parent parked keeps the position its parent writes, so
/// it is revealed at once, from those bounds: that reveal is what moves the
/// camera that wakes it. Held for the next pass instead, it met a pass that
/// parked it again and was dropped, and the camera never moved.
#[test]
fn a_reveal_of_a_child_a_culling_parent_parked_is_immediate() {
    let (mut tree, go, card, _hidden, requests, received) = culled_fixture();
    requests.borrow_mut().push((card, 0.0));
    let bounds = tree.bounds(card);
    assert!(bounds.y >= 500.0, "fixture: the parked position is kept");
    tree.click(go);
    assert_eq!(*received.borrow(), vec![bounds]);
    assert!(!tree.has_pending_widget_reveal());
}

/// A hidden branch inside a parked card is still a hidden branch: its bounds
/// are nobody's, so the request is held, and dropped by the pass that leaves
/// it hidden.
#[test]
fn a_hidden_branch_inside_a_parked_card_still_waits() {
    let (mut tree, go, _card, hidden, requests, received) = culled_fixture();
    requests.borrow_mut().push((hidden, 0.0));
    tree.click(go);
    assert!(received.borrow().is_empty());
    assert!(tree.has_pending_widget_reveal());
    tree.layout(size());
    assert!(received.borrow().is_empty());
    assert!(!tree.has_pending_widget_reveal());
}
