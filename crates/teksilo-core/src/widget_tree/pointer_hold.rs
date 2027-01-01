// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A drag the edge of the screen does not stop: when the system pointer is
//! held for it, and when it is given back.
//!
//! A node says `.endless_drag()`. When a mouse drag starts on it, the tree
//! asks the platform to hold the pointer ([`WindowOps::hold_pointer`]); the
//! event loop then dispatches the raw movements as ordinary moves, so nothing
//! else here knows about it.
//!
//! There is one place where the pointer is taken and given back:
//! [`settle_endless_drag`](WidgetTree::settle_endless_drag), at the end of
//! every dispatch. It compares what is held with the one fact that says
//! whether the drag goes on, the **capture** the drag took when it started.
//! Every way a drag ends gives that capture back (the release, the cancel
//! funnel, the node destroyed), so none of them has to know that a pointer
//! was held.

use super::WidgetTree;
use crate::event::{ButtonMask, WidgetEvent};
use crate::pointer::{CancelReason, PointerId};
use crate::widget_id::WidgetId;
use crate::window::WindowOps;

/// A drag under way on a node that asked for `.endless_drag()`.
#[derive(Debug, Clone, Copy)]
pub(super) struct EndlessDrag {
    /// The pointer that drags.
    pointer: PointerId,
    /// The node it drags on, which holds its capture.
    node: WidgetId,
    hold: Hold,
    /// The other buttons that went down while the pointer was held.
    unheard: ButtonMask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hold {
    /// The drag has just started: the platform is asked when the dispatch
    /// that started it is over.
    Wanted,
    /// The platform holds the pointer. An overlay from this mark on was shown
    /// since.
    Held { overlays_from: u64 },
    /// An ordinary drag: a finger, a pen, or a system that refused.
    Ordinary,
}

impl WidgetTree {
    /// A drag has started on `node`, which asked for `.endless_drag()`.
    pub(super) fn note_endless_drag(&mut self, node: WidgetId) {
        let pointer = self.current_input.pointer;
        self.endless_drag = Some(EndlessDrag {
            pointer: pointer.id,
            node,
            hold: if pointer.kind == teksilo_tokens::PointerKind::Mouse {
                Hold::Wanted
            } else {
                Hold::Ordinary
            },
            unheard: ButtonMask::NONE,
        });
    }

    /// Whether `event` is another button that goes down, or comes up again,
    /// while the pointer is held: nothing hears it. The pointer is hidden, so
    /// the user points at nothing with it, and what lies under its position
    /// would take the focus or open its menu.
    pub(super) fn is_unheard_button(&mut self, event: &WidgetEvent) -> bool {
        let (WidgetEvent::PointerDown { button, .. } | WidgetEvent::PointerUp { button, .. }) =
            event
        else {
            return false;
        };
        if !self.holds_pointer() {
            return false;
        }
        let current = self.current_pointer_id();
        let Some(drag) = self.endless_drag.as_mut().filter(|d| d.pointer == current) else {
            return false;
        };
        if matches!(event, WidgetEvent::PointerDown { .. }) {
            drag.unheard |= ButtonMask::from(*button);
            return true;
        }
        drag.unheard.contains(*button)
    }

    /// Whether `drag` still goes on: its node has the pointer's capture, and
    /// it has not become a drag and drop, which the user follows with the
    /// pointer.
    fn endless_drag_goes_on(&self, drag: &EndlessDrag) -> bool {
        self.active_drag.is_none() && self.captured_by(drag.pointer) == Some(drag.node)
    }

    /// Whether the system pointer is held for a drag that still goes on.
    ///
    /// The event loop reads it after each turn: a drag that a teardown with
    /// no [`WindowOps`] of its own has ended is over here at once, and the
    /// loop gives the pointer back.
    // Used by teksilo-app (the event loop's pointer hold).
    #[doc(hidden)]
    pub fn holds_pointer(&self) -> bool {
        self.endless_drag.as_ref().is_some_and(|drag| {
            matches!(drag.hold, Hold::Held { .. }) && self.endless_drag_goes_on(drag)
        })
    }

    /// Take or give back the system pointer, as the drag under way asks.
    ///
    /// Runs at the end of every dispatch, so a press whose drag started and
    /// ended within one sample never asks for anything, and the handler that
    /// starts a drag and drop or opens a dialog from `DragPhase::Started`
    /// keeps its pointer. The event loop also calls it once per turn while the
    /// pointer is held, for what happens outside a dispatch (an overlay shown
    /// by a timer).
    // Used by teksilo-app (the event loop's pointer hold).
    #[doc(hidden)]
    pub fn settle_endless_drag(&mut self, ops: &mut dyn WindowOps) {
        let Some(drag) = self.endless_drag else {
            return;
        };
        if !self.endless_drag_goes_on(&drag) {
            self.endless_drag = None;
            if matches!(drag.hold, Hold::Held { .. }) {
                ops.hold_pointer(false);
            }
            return;
        }
        match drag.hold {
            Hold::Ordinary => {}
            Hold::Wanted => {
                let hold = if ops.hold_pointer(true) {
                    Hold::Held {
                        overlays_from: self.overlay_manager.shown_mark(),
                    }
                } else {
                    Hold::Ordinary
                };
                self.endless_drag = Some(EndlessDrag { hold, ..drag });
            }
            Hold::Held { overlays_from } => {
                if self
                    .overlay_manager
                    .input_overlay_shown_since(overlays_from)
                {
                    // Something opened that the user is meant to act on, and
                    // the pointer is hidden. The cancel ends in this function
                    // again, with the capture gone.
                    self.cancel_pointer(drag.pointer, CancelReason::ModalOpened, ops);
                }
            }
        }
    }

    /// Cancel the drag under way on an `.endless_drag()` node, for Escape.
    /// `false` when there is none, and the key goes on.
    ///
    /// Held or not: the same drag must not answer the key on one system and
    /// ignore it on another.
    pub(super) fn cancel_endless_drag_on_escape(&mut self, ops: &mut dyn WindowOps) -> bool {
        let Some(drag) = self.endless_drag else {
            return false;
        };
        if !self.endless_drag_goes_on(&drag) {
            return false;
        }
        self.cancel_pointer(drag.pointer, CancelReason::Deactivated, ops);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{EventResponse, Key, Modifiers, PointerButton};
    use crate::gesture::DragPhase;
    use crate::overlay::{DismissBehavior, OverlayPlacement, OverlayRequest};
    use crate::test_widgets::FillWidget;
    use crate::widget::{LayoutContext, LayoutResponse, Widget, WidgetPlacement};
    use crate::widget_builder::WidgetBuilder;
    use crate::window::{TeksiloWindowId, WindowConfig, WindowState};
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use teksilo_canvas::{Point, Rect, Size, SizeProposal};

    /// Two halves, side by side.
    #[derive(Debug)]
    struct Halves;

    impl Widget for Halves {
        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }
        fn place_children(
            &self,
            bounds: Rect,
            _proposal: SizeProposal,
            children: &mut [WidgetPlacement],
            _ctx: &LayoutContext,
        ) {
            let width = bounds.width / 2.0;
            for (i, child) in children.iter_mut().enumerate() {
                child.origin = Point::new(bounds.x + width * i as f32, bounds.y);
                child.size = Size::new(width, bounds.height);
            }
        }
    }

    /// A platform that holds the pointer, or refuses to, and remembers what
    /// it was asked.
    struct Platform {
        allows: bool,
        asked: Vec<bool>,
    }

    impl Platform {
        fn new(allows: bool) -> Self {
            Self {
                allows,
                asked: Vec::new(),
            }
        }
    }

    impl WindowOps for Platform {
        fn open_window(&mut self, _config: WindowConfig) -> TeksiloWindowId {
            unreachable!("no test here opens a window")
        }
        fn find_window(&self, _string_id: &str) -> Option<TeksiloWindowId> {
            None
        }
        fn window_state(&self, _id: TeksiloWindowId) -> Option<WindowState> {
            None
        }
        fn windows(&self) -> Vec<WindowState> {
            Vec::new()
        }
        fn focus_window(&mut self, _id: TeksiloWindowId) {}
        fn close_window_by_id(&mut self, _id: TeksiloWindowId) {}
        fn hold_pointer(&mut self, hold: bool) -> bool {
            self.asked.push(hold);
            self.allows && hold
        }
    }

    type Phases = Rc<RefCell<Vec<DragPhase>>>;

    struct Scene {
        tree: WidgetTree,
        phases: Phases,
        /// Why the press was taken back, each time it was.
        cancels: Rc<RefCell<Vec<CancelReason>>>,
        /// The widget dragged on, the left half.
        view: WidgetId,
        /// A neighbour that would be hovered, the right half.
        hovered: Rc<RefCell<Vec<bool>>>,
        neighbour: WidgetId,
        /// How many buttons went down on it.
        pressed: Rc<Cell<u32>>,
    }

    fn scene(endless: bool) -> Scene {
        let phases = Phases::default();
        let cancels = Rc::new(RefCell::new(Vec::new()));
        let hovered = Rc::new(RefCell::new(Vec::new()));
        let mut tree = WidgetTree::new();
        let root = tree.add(Halves);
        let (log, revoked) = (phases.clone(), cancels.clone());
        let dragged = FillWidget::new()
            .on_drag(move |phase, _ctx| log.borrow_mut().push(phase))
            .on_pointer_cancel(move |_pointer, reason, _ctx| revoked.borrow_mut().push(reason))
            .focusable(true);
        let view = if endless {
            tree.add_child(root, dragged.endless_drag())
        } else {
            tree.add_child(root, dragged)
        };
        let pressed = Rc::new(Cell::new(0));
        let (log, count) = (hovered.clone(), pressed.clone());
        let neighbour = tree.add_child(
            root,
            FillWidget::new()
                .on_hover(move |inside, _ctx| log.borrow_mut().push(inside))
                .on_pointer_event(move |event, _ctx| {
                    if matches!(event, WidgetEvent::PointerDown { .. }) {
                        count.set(count.get() + 1);
                    }
                    EventResponse::Ignored
                })
                .focusable(true),
        );
        tree.layout(SizeProposal::exact(200.0, 200.0));
        Scene {
            tree,
            phases,
            cancels,
            view,
            hovered,
            neighbour,
            pressed,
        }
    }

    impl Scene {
        fn inside(&self) -> Point {
            let b = self.tree.bounds(self.view);
            Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
        }
        fn send(&mut self, event: WidgetEvent, ops: &mut Platform) {
            self.tree.dispatch_event_with_ops(event, ops);
        }
        fn press(&mut self, ops: &mut Platform) {
            let at = self.inside();
            self.send(
                WidgetEvent::pointer_down(at, PointerButton::Primary, Modifiers::NONE),
                ops,
            );
        }
        /// To `dx`, `dy` from the press.
        fn drag(&mut self, dx: f32, dy: f32, ops: &mut Platform) {
            let at = self.inside();
            self.send(
                WidgetEvent::pointer_move(Point::new(at.x + dx, at.y + dy)),
                ops,
            );
        }
        fn release(&mut self, dx: f32, dy: f32, ops: &mut Platform) {
            let at = self.inside();
            self.send(
                WidgetEvent::pointer_up(
                    Point::new(at.x + dx, at.y + dy),
                    PointerButton::Primary,
                    Modifiers::NONE,
                ),
                ops,
            );
        }
        fn start(&mut self, ops: &mut Platform) {
            self.press(ops);
            self.drag(20.0, 0.0, ops);
        }
        /// The press was taken back once, and the drag was told so, once and
        /// last.
        fn cancelled(&self, expected: CancelReason) -> bool {
            let phases = self.phases.borrow();
            let told = |p: &DragPhase| matches!(p, DragPhase::Cancelled { .. });
            *self.cancels.borrow() == [expected]
                && phases.iter().filter(|p| told(p)).count() == 1
                && matches!(phases.last(),
                    Some(DragPhase::Cancelled { reason, .. }) if *reason == expected)
        }
    }

    #[test]
    fn a_drag_holds_the_pointer_until_the_release() {
        let mut s = scene(true);
        let mut ops = Platform::new(true);
        s.press(&mut ops);
        assert!(ops.asked.is_empty(), "a press alone holds nothing");
        s.drag(20.0, 0.0, &mut ops);
        assert_eq!(ops.asked, [true]);
        assert!(s.tree.holds_pointer());

        // Far past the window, over where the neighbour would be and back.
        for dx in [500.0, 5000.0, -3000.0] {
            s.drag(dx, 90.0, &mut ops);
        }
        assert_eq!(ops.asked, [true], "asked once");
        let travelled: f32 = s
            .phases
            .borrow()
            .iter()
            .filter_map(|p| match p {
                DragPhase::Moved { delta, .. } => Some(delta.x),
                _ => None,
            })
            .sum();
        assert_eq!(travelled, -3020.0, "every movement reached the handler");

        s.release(-3000.0, 90.0, &mut ops);
        assert_eq!(ops.asked, [true, false]);
        assert!(!s.tree.holds_pointer());
        assert!(matches!(
            s.phases.borrow().last(),
            Some(DragPhase::Ended { .. })
        ));
    }

    #[test]
    fn nothing_else_is_hovered_while_the_pointer_is_held() {
        let mut s = scene(true);
        let mut ops = Platform::new(true);
        s.start(&mut ops);
        // The neighbour is the other half of the window: cross all of it.
        for step in -10..=10 {
            s.drag(step as f32 * 20.0, step as f32 * 20.0, &mut ops);
            // A layout in the middle of a drag derives hover again from where
            // the pointer is, when nothing is hovered.
            s.tree.set_hovered(None);
            s.tree.arena.mark_all_dirty();
            s.tree.layout(SizeProposal::exact(200.0, 200.0));
        }
        assert!(s.hovered.borrow().is_empty(), "{:?}", s.hovered.borrow());
    }

    #[test]
    fn an_ordinary_widget_and_a_system_that_refuses_keep_an_ordinary_drag() {
        let mut s = scene(false);
        let mut ops = Platform::new(true);
        s.start(&mut ops);
        s.release(20.0, 0.0, &mut ops);
        assert!(ops.asked.is_empty());

        let mut s = scene(true);
        let mut ops = Platform::new(false);
        s.start(&mut ops);
        s.drag(40.0, 0.0, &mut ops);
        assert!(!s.tree.holds_pointer());
        s.release(40.0, 0.0, &mut ops);
        assert_eq!(ops.asked, [true], "asked once, and nothing to give back");
        assert!(matches!(
            s.phases.borrow().last(),
            Some(DragPhase::Ended { .. })
        ));
    }

    #[test]
    fn a_finger_and_a_pen_hold_nothing() {
        use crate::pointer::{EventTime, PointerInfo, PointerPhase, PointerSample};
        use teksilo_tokens::{PenKind, PointerKind};
        for kind in [PointerKind::Touch, PointerKind::Pen(PenKind::Pen)] {
            let mut s = scene(true);
            let mut ops = Platform::new(true);
            let at = s.inside();
            let pointer = PointerInfo {
                kind,
                ..PointerInfo::touch(s.tree.new_contact(), EventTime::ZERO)
            };
            for (phase, dx) in [
                (PointerPhase::Down, 0.0),
                (PointerPhase::Move, 60.0),
                (PointerPhase::Move, 90.0),
            ] {
                s.tree.dispatch_pointer_with_ops(
                    PointerSample {
                        pointer,
                        phase,
                        position: Point::new(at.x + dx, at.y),
                        button: None,
                        modifiers: Modifiers::NONE,
                        coalesced: Vec::new(),
                    },
                    &mut ops,
                );
            }
            assert!(
                matches!(s.phases.borrow().last(), Some(DragPhase::Moved { .. })),
                "{kind:?} does drag: {:?}",
                s.phases.borrow()
            );
            assert!(ops.asked.is_empty());
        }
    }

    /// The hidden pointer is over the neighbour, as far as positions go.
    #[test]
    fn another_button_is_not_heard_while_the_pointer_is_held() {
        for allows in [true, false] {
            let mut s = scene(true);
            let at = s.tree.bounds(s.neighbour);
            let at = Point::new(at.x + 5.0, at.y + 5.0);
            let mut ops = Platform::new(allows);
            s.start(&mut ops);
            let press = |button| WidgetEvent::pointer_down(at, button, Modifiers::NONE);
            let release = |button| WidgetEvent::pointer_up(at, button, Modifiers::NONE);
            s.send(WidgetEvent::pointer_move(at), &mut ops);
            s.send(press(PointerButton::Middle), &mut ops);
            if !allows {
                assert_eq!(s.pressed.get(), 1, "the user sees what is pressed");
                continue;
            }
            assert_eq!(s.pressed.get(), 0);
            s.send(release(PointerButton::Middle), &mut ops);
            assert!(s.tree.holds_pointer(), "the drag goes on");
            assert_ne!(s.tree.focused(), Some(s.neighbour));
            s.send(release(PointerButton::Primary), &mut ops);
            assert!(!s.tree.holds_pointer());
            assert!(matches!(
                s.phases.borrow().last(),
                Some(DragPhase::Ended { .. })
            ));
            s.tree.assert_no_leaked_pointer_state();
        }
    }

    #[test]
    fn escape_cancels_the_drag_held_or_not() {
        for allows in [true, false] {
            let mut s = scene(true);
            let mut ops = Platform::new(allows);
            s.start(&mut ops);
            s.send(
                WidgetEvent::KeyDown {
                    key: Key::Escape,
                    modifiers: Modifiers::NONE,
                    text: None,
                },
                &mut ops,
            );
            assert!(s.cancelled(CancelReason::Deactivated));
            assert!(!s.tree.holds_pointer());
            let expected: &[bool] = if allows { &[true, false] } else { &[true] };
            assert_eq!(ops.asked, expected);

            // The button is still down: what follows is nobody's drag.
            let heard = s.phases.borrow().len();
            s.drag(60.0, 0.0, &mut ops);
            s.release(60.0, 0.0, &mut ops);
            assert_eq!(s.phases.borrow().len(), heard);
            assert_eq!(ops.asked, expected);
            s.tree.assert_no_leaked_pointer_state();
        }
    }

    #[test]
    fn a_window_that_loses_the_focus_gives_the_pointer_back() {
        let mut s = scene(true);
        let mut ops = Platform::new(true);
        s.start(&mut ops);
        s.tree.set_window_active_with_ops(false, &mut ops);
        assert!(s.cancelled(CancelReason::WindowDeactivated));
        assert_eq!(ops.asked, [true, false]);
    }

    #[test]
    fn a_widget_that_leaves_gives_the_pointer_back() {
        let mut s = scene(true);
        let mut ops = Platform::new(true);
        s.start(&mut ops);
        s.tree.destroy_subtree_for_testing(s.view);
        assert!(
            !s.tree.holds_pointer(),
            "the loop reads this after the turn"
        );
        s.tree.settle_endless_drag(&mut ops);
        assert_eq!(ops.asked, [true, false]);
    }

    fn overlay(s: &mut Scene, placement: OverlayPlacement, dismiss: DismissBehavior) {
        let content = s.tree.add(FillWidget::new());
        s.tree
            .show_overlay(OverlayRequest::new(content, s.view, placement, dismiss));
    }

    #[test]
    fn a_menu_or_a_dialog_that_opens_ends_the_drag_and_a_tooltip_does_not() {
        for menu in [true, false] {
            let placement = if menu {
                OverlayPlacement::Below
            } else {
                OverlayPlacement::Centered
            };
            let mut s = scene(true);
            let mut ops = Platform::new(true);
            s.start(&mut ops);
            overlay(&mut s, placement, DismissBehavior::EscapeOrClickOutside);
            // What the loop does once per turn.
            s.tree.settle_endless_drag(&mut ops);
            assert!(s.cancelled(CancelReason::ModalOpened));
            // A dialog ends every press as it opens, outside any dispatch:
            // no platform is at hand, and the loop reads that it is over.
            assert!(!s.tree.holds_pointer());
            if menu {
                assert_eq!(ops.asked, [true, false]);
            }
        }

        let mut s = scene(true);
        let mut ops = Platform::new(true);
        // Open before the drag: a panel beside the view.
        overlay(&mut s, OverlayPlacement::Below, DismissBehavior::EscapeKey);
        s.start(&mut ops);
        overlay(
            &mut s,
            OverlayPlacement::Below,
            DismissBehavior::PointerLeave {
                delay: std::time::Duration::ZERO,
            },
        );
        s.tree.settle_endless_drag(&mut ops);
        assert!(s.tree.holds_pointer());
        assert_eq!(ops.asked, [true]);
    }
}
