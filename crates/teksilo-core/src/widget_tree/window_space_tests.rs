// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Bounds are not window coordinates under a transform: overlays, menus and
//! drops anchored on a widget inside a panned and zoomed viewport go where the
//! widget is drawn, and an open overlay's own content is in window space
//! whatever it hangs under.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use teksilo_canvas::{Point, Rect, Size, SizeProposal, Transform2D};

use super::WidgetTree;
use crate::WidgetId;
use crate::build_context::BuildContext;
use crate::event::{EventResponse, Key, Modifiers, PointerButton, WidgetEvent};
use crate::overlay::{DismissBehavior, OverlayId, OverlayPlacement, OverlayRequest};
use crate::signal::Signal;
use crate::test_widgets::FillWidget;
use crate::widget::{LayoutContext, LayoutResponse, Widget, WidgetPlacement};
use crate::widget_builder::WidgetBuilder;
use crate::window_space::WindowSpace;

const WINDOW: SizeProposal = SizeProposal {
    width: Some(800.0),
    height: Some(600.0),
};

/// Shows its child, laid out at `at`, through a content transform: a
/// `SceneView` reduced to what matters here. Counts the times it is laid out.
#[derive(Debug)]
struct Viewport {
    child: WidgetId,
    at: Rect,
    view: Signal<Transform2D>,
    layouts: Rc<Cell<usize>>,
}

impl Widget for Viewport {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        ctx.set_content_transform(ctx.self_id(), self.view.clone());
        vec![self.child]
    }
    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn place_children(
        &self,
        _: Rect,
        _: SizeProposal,
        children: &mut [WidgetPlacement],
        _: &LayoutContext,
    ) {
        self.layouts.set(self.layouts.get() + 1);
        for child in children {
            child.origin = self.at.origin();
            child.size = self.at.size();
        }
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.child]
    }
}

/// An anchor owning its popup as an arena child, as a combo box does its list.
#[derive(Debug)]
struct Owner {
    popup: WidgetId,
    space: Rc<RefCell<Option<WindowSpace>>>,
}

impl Widget for Owner {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        *self.space.borrow_mut() = Some(ctx.window_space());
        ctx.set_dormant(self.popup);
        vec![self.popup]
    }
    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
    fn children(&self) -> Vec<WidgetId> {
        vec![self.popup]
    }
}

/// A popup 120 by 60, and the positions of the presses it receives.
#[derive(Debug)]
struct Popup;

impl Widget for Popup {
    fn layout_response(&self, _: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        Size::new(120.0, 60.0).into()
    }
    fn accessibility(&self, builder: &mut crate::accessibility::AccessNodeBuilder) {
        builder.set_role(accesskit::Role::Menu);
    }
}

struct Fixture {
    tree: WidgetTree,
    anchor: WidgetId,
    popup: WidgetId,
    view: Signal<Transform2D>,
    layouts: Rc<Cell<usize>>,
    presses: Rc<RefCell<Vec<Point>>>,
    space: WindowSpace,
}

/// The anchor at (100, 100), 200 by 32, seen through `view`.
fn fixture(view: Transform2D) -> Fixture {
    let mut tree = WidgetTree::new();
    let presses = Rc::new(RefCell::new(Vec::new()));
    let seen = presses.clone();
    let popup = tree.add(Popup.on_pointer_event(move |event, _| {
        if let WidgetEvent::PointerDown { position, .. } = event {
            seen.borrow_mut().push(*position);
        }
        EventResponse::Handled
    }));
    let space = Rc::new(RefCell::new(None));
    let anchor = tree.add(Owner {
        popup,
        space: space.clone(),
    });
    let view = Signal::new(view);
    let layouts = Rc::new(Cell::new(0));
    tree.add(Viewport {
        child: anchor,
        at: Rect::new(100.0, 100.0, 200.0, 32.0),
        view: view.clone(),
        layouts: layouts.clone(),
    });
    tree.layout(WINDOW);
    let space = space.borrow().clone().expect("the anchor was built");
    Fixture {
        tree,
        anchor,
        popup,
        view,
        layouts,
        presses,
        space,
    }
}

impl Fixture {
    fn open(&mut self, placement: OverlayPlacement) -> OverlayId {
        self.tree.activate(self.popup);
        let id = self.tree.show_overlay(OverlayRequest::new(
            self.popup,
            self.anchor,
            placement,
            DismissBehavior::Manual,
        ));
        self.tree.layout(WINDOW);
        id
    }

    fn popup_at(&self, id: OverlayId) -> Point {
        let bounds = self.tree.overlay_content_bounds(id).expect("open");
        bounds.origin()
    }
}

fn panned(x: f32, y: f32) -> Transform2D {
    Transform2D::translate(x, y)
}

/// Pan by (50, 20), then zoom 1.5 times about the window's corner.
fn zoomed() -> Transform2D {
    Transform2D::translate(50.0, 20.0).then(&Transform2D::scale(1.5, 1.5))
}

fn close(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01
}

/// The popup opens under the anchor as it is drawn, not as it is laid out.
#[test]
fn an_overlay_opens_where_its_anchor_is_drawn() {
    // The gap `Below` leaves, read in the case with no transform.
    let mut plain = fixture(Transform2D::IDENTITY);
    let id = plain.open(OverlayPlacement::Below);
    let gap = plain.popup_at(id).y - 132.0;
    assert!(close(plain.popup_at(id), Point::new(100.0, 132.0 + gap)));

    for view in [panned(300.0, 40.0), panned(-60.0, 0.0), zoomed()] {
        let mut f = fixture(view);
        let id = f.open(OverlayPlacement::Below);
        let bottom_left = view.apply_point(Point::new(100.0, 132.0));
        let expected = Point::new(bottom_left.x, bottom_left.y + gap);
        assert!(
            close(f.popup_at(id), expected),
            "through {view:?}: opened at {:?}, expected {expected:?}",
            f.popup_at(id)
        );
    }
}

/// The popup hangs below its anchor in the arena, but its bounds are window
/// coordinates: a press on it arrives where it was aimed, and its place in the
/// accessibility tree is the place it is painted.
#[test]
fn an_open_overlays_content_is_in_window_space() {
    let mut f = fixture(zoomed());
    let id = f.open(OverlayPlacement::Below);
    let bounds = f.tree.overlay_content_bounds(id).expect("open");
    let drawn = f.tree.window_bounds(f.popup);
    assert!(close(drawn.origin(), bounds.origin()) && drawn.width == bounds.width);

    let aimed = Point::new(7.0, 9.0);
    assert!(close(
        f.tree.local_to_window(f.popup, aimed),
        Point::new(bounds.x + 7.0, bounds.y + 9.0)
    ));
    f.tree.pointer_down_button(
        Point::new(bounds.x + 7.0, bounds.y + 9.0),
        PointerButton::Primary,
    );
    assert!(
        close(f.presses.borrow()[0], aimed),
        "received {:?}",
        f.presses.borrow()
    );

    let update = f.tree.accessibility_tree_snapshot();
    let at = crate::accessibility::audit::logical_bounds(&update);
    let said = at[&crate::accessibility::widget_id_to_node_id(f.popup)];
    assert!(
        close(said.origin(), bounds.origin()) && (said.width - bounds.width).abs() < 0.01,
        "assistive technology is told {said:?}, painted at {bounds:?}"
    );
}

/// Panning lays nothing out, so nothing else would move the popup.
#[test]
fn an_open_overlay_follows_an_anchor_the_view_moves() {
    let mut f = fixture(panned(0.0, 0.0));
    let id = f.open(OverlayPlacement::Below);
    let before = f.popup_at(id);
    f.view.set(panned(250.0, 30.0));
    f.tree.layout(WINDOW);
    assert!(
        close(
            f.popup_at(id),
            Point::new(before.x + 250.0, before.y + 30.0)
        ),
        "from {before:?} to {:?}",
        f.popup_at(id)
    );
}

/// An overlay placed at a point keeps it, as when a layout moves its anchor.
#[test]
fn an_overlay_at_a_point_stays_there() {
    let mut f = fixture(panned(0.0, 0.0));
    let id = f.open(OverlayPlacement::AtPointer(Point::new(320.0, 240.0)));
    let before = f.popup_at(id);
    let layouts = f.layouts.get();
    f.view.set(panned(250.0, 30.0));
    f.tree.layout(WINDOW);
    assert_eq!(f.popup_at(id), before);
    assert_eq!(f.layouts.get(), layouts, "and costs no layout");
}

/// A pan with no overlay open lays nothing out, nor does a frame with an open
/// overlay whose anchor stands still.
#[test]
fn only_a_moved_anchor_costs_a_layout() {
    let mut f = fixture(panned(0.0, 0.0));
    let layouts = f.layouts.get();
    f.view.set(panned(80.0, 0.0));
    f.tree.layout(WINDOW);
    assert_eq!(f.layouts.get(), layouts, "a pan with nothing open");

    f.open(OverlayPlacement::Below);
    let layouts = f.layouts.get();
    f.tree.layout(WINDOW);
    f.tree.layout(WINDOW);
    assert_eq!(f.layouts.get(), layouts, "an anchor standing still");
}

/// The keyboard's menu and the assistive one open on the middle of the widget
/// as drawn, and a factory turns the point into its own space with `to_local`.
#[test]
fn a_menu_asked_for_without_a_pointer_opens_on_the_widget() {
    for view in [Transform2D::IDENTITY, panned(300.0, 40.0), zoomed()] {
        for assistive in [false, true] {
            let mut tree = WidgetTree::new();
            type Asked = Rc<Cell<Option<(Point, Option<Point>)>>>;
            let asked: Asked = Asked::default();
            let seen = asked.clone();
            let target = tree.add(FillWidget::new().focusable().context_menu(
                move |position, ctx| {
                    seen.set(Some((position, ctx.to_local(position))));
                    None
                },
            ));
            tree.add(Viewport {
                child: target,
                at: Rect::new(100.0, 100.0, 200.0, 32.0),
                view: Signal::new(view),
                layouts: Rc::default(),
            });
            tree.layout(WINDOW);
            tree.focus(target);
            if assistive {
                tree.dispatch_event(WidgetEvent::AccessAction {
                    action: accesskit::Action::ShowContextMenu,
                    target: Some(target),
                    target_node: crate::accessibility::widget_id_to_node_id(target),
                    data: None,
                });
            } else {
                tree.press_key(Key::ContextMenu, Modifiers::NONE);
            }
            let (position, local) = asked.get().expect("the factory ran");
            let middle = view.apply_point(Point::new(200.0, 116.0));
            assert!(
                close(position, middle),
                "through {view:?}, assistive {assistive}: {position:?}, expected {middle:?}"
            );
            assert!(close(local.expect("a frame"), Point::new(100.0, 16.0)));
        }
    }
}

/// A finger's press lasts while the finger is on the widget as drawn.
#[test]
fn a_finger_moving_on_a_widget_of_the_view_still_taps_it() {
    for view in [Transform2D::IDENTITY, panned(300.0, 40.0), zoomed()] {
        let mut tree = WidgetTree::new();
        let taps = Rc::new(Cell::new(0));
        let seen = taps.clone();
        let target = tree.add(FillWidget::new().on_tap(move |_, _| seen.set(seen.get() + 1)));
        tree.add(Viewport {
            child: target,
            at: Rect::new(100.0, 100.0, 200.0, 32.0),
            view: Signal::new(view),
            layouts: Rc::default(),
        });
        tree.layout(WINDOW);
        let press = |tree: &mut WidgetTree, to: Point| {
            let finger = tree.new_contact();
            tree.touch_down(finger, view.apply_point(Point::new(110.0, 116.0)));
            tree.touch_move(finger, view.apply_point(to));
            let pressed = tree.is_pressed(target) && tree.press_is_inside(target);
            tree.touch_up(finger, view.apply_point(to));
            pressed
        };
        assert!(
            press(&mut tree, Point::new(290.0, 116.0)),
            "through {view:?}"
        );
        assert_eq!(taps.get(), 1, "through {view:?}");
        assert!(
            !press(&mut tree, Point::new(310.0, 116.0)),
            "through {view:?}"
        );
        assert_eq!(taps.get(), 1, "off the widget, through {view:?}");
    }
}

/// A finger's tap on a control that takes no focus commits the field being
/// edited, wherever on the control as drawn it ends.
#[test]
fn a_finger_on_a_control_of_the_view_commits_the_focused_edit() {
    for view in [Transform2D::IDENTITY, panned(300.0, 40.0), zoomed()] {
        let mut tree = WidgetTree::new();
        let commits = Rc::new(Cell::new(0));
        let seen = commits.clone();
        let handlers = crate::widget_builder::HandlerSet::new()
            .focusable(true)
            .on_commit_edit(move |_| seen.set(seen.get() + 1));
        let field = tree.add(WithHandlers(Some(handlers)));
        let control = tree.add(FillWidget::new().on_tap(|_, _| {}));
        tree.add(Viewport {
            child: control,
            at: Rect::new(100.0, 100.0, 200.0, 32.0),
            view: Signal::new(view),
            layouts: Rc::default(),
        });
        tree.layout(WINDOW);
        tree.focus(field);
        let finger = tree.new_contact();
        tree.touch_down(finger, view.apply_point(Point::new(110.0, 116.0)));
        tree.touch_up(finger, view.apply_point(Point::new(290.0, 116.0)));
        assert_eq!(commits.get(), 1, "through {view:?}");
    }
}

/// A leaf given its own handlers.
struct WithHandlers(Option<crate::widget_builder::HandlerSet>);

impl std::fmt::Debug for WithHandlers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WithHandlers")
    }
}

impl Widget for WithHandlers {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        if let Some(handlers) = self.0.take() {
            ctx.apply_self_handlers(handlers);
        }
        Vec::new()
    }
    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }
}

/// A coast has no finger behind it: it names the middle of what it scrolls, as
/// drawn.
#[test]
fn a_coast_is_placed_on_the_middle_of_what_it_scrolls() {
    let view = zoomed();
    let mut tree = WidgetTree::new();
    let coasted = Rc::new(Cell::new(None));
    let seen = coasted.clone();
    let list = tree.add(
        FillWidget::new()
            .on_scroll(move |event, _| {
                if let WidgetEvent::Scroll {
                    phase: crate::pointer::ScrollPhase::Fling,
                    window_position,
                    ..
                } = event
                {
                    seen.set(*window_position);
                }
                EventResponse::Handled
            })
            .scroll_container(crate::PanAxes::Y),
    );
    tree.add(Viewport {
        child: list,
        at: Rect::new(100.0, 100.0, 200.0, 200.0),
        view: Signal::new(view),
        layouts: Rc::default(),
    });
    tree.layout(WINDOW);
    tree.fling(
        view.apply_point(Point::new(150.0, 280.0)),
        view.apply_point(Point::new(150.0, 120.0)),
        std::time::Duration::from_millis(80),
    );
    tree.advance_time(std::time::Duration::from_millis(50));
    let got = coasted.get().expect("it coasts");
    assert!(
        close(got, view.apply_point(Point::new(200.0, 200.0))),
        "{got:?}"
    );
}

/// What covers a native view is the part of a pass-through overlay that takes
/// a press, where it is drawn.
#[test]
fn a_pass_through_overlay_covers_where_its_parts_are_drawn() {
    let mut tree = WidgetTree::new();
    let page = tree.add(FillWidget::new());
    let handle = tree.add(FillWidget::new());
    let at = Rect::new(100.0, 100.0, 20.0, 20.0);
    let content = tree.add(
        Viewport {
            child: handle,
            at,
            view: Signal::new(zoomed()),
            layouts: Rc::default(),
        }
        .event_pass_through(true),
    );
    tree.show_overlay(OverlayRequest::new(
        content,
        page,
        OverlayPlacement::FullViewport,
        DismissBehavior::Manual,
    ));
    tree.layout(WINDOW);
    assert_eq!(
        tree.overlay_rects_for_view().over_chrome,
        [zoomed().apply_rect(at)]
    );
}

/// An overlay that goes when the pointer leaves its anchor stays while the
/// pointer is on the anchor as drawn.
#[test]
fn an_overlay_stays_while_the_pointer_is_on_its_anchor() {
    let grace = std::time::Duration::from_millis(100);
    for view in [Transform2D::IDENTITY, panned(300.0, 40.0), zoomed()] {
        let mut f = fixture(view);
        f.tree.activate(f.popup);
        let id = f.tree.show_overlay(OverlayRequest::new(
            f.popup,
            f.anchor,
            OverlayPlacement::Below,
            DismissBehavior::PointerLeave { delay: grace },
        ));
        f.tree.layout(WINDOW);
        f.tree
            .pointer_move(view.apply_point(Point::new(290.0, 116.0)));
        f.tree.advance_time(grace * 3);
        assert_eq!(f.tree.active_overlays(), [id], "through {view:?}");
        f.tree
            .pointer_move(view.apply_point(Point::new(310.0, 80.0)));
        f.tree.advance_time(grace * 3);
        assert!(f.tree.active_overlays().is_empty(), "through {view:?}");
    }
}

/// A rectangle revealed from inside an open overlay reaches a scroller around
/// the view as the place it is painted.
#[test]
fn a_reveal_asked_for_in_an_overlay_leaves_it_in_window_space() {
    let asked = Rc::new(Cell::new(None));
    let seen = asked.clone();
    let mut tree = WidgetTree::new();
    let row = Rect::new(400.0, 300.0, 50.0, 10.0);
    let popup = tree.add(Popup.on_pointer_event(move |_, ctx| {
        ctx.ensure_visible_aligned(row, 0.5, crate::event::ScrollMotion::Instant);
        EventResponse::Handled
    }));
    let anchor = tree.add(Owner {
        popup,
        space: Rc::default(),
    });
    let view = tree.add(Viewport {
        child: anchor,
        at: Rect::new(100.0, 100.0, 200.0, 32.0),
        view: Signal::new(zoomed()),
        layouts: Rc::default(),
    });
    tree.add(
        crate::test_widgets::StackWidget::new()
            .child(view)
            .on_scroll(move |event, _| {
                if let WidgetEvent::ScrollIntoView { target_bounds, .. } = event {
                    seen.set(Some(*target_bounds));
                }
                EventResponse::Handled
            })
            .clips_children(true),
    );
    tree.layout(WINDOW);
    tree.activate(popup);
    let id = tree.show_overlay(OverlayRequest::new(
        popup,
        anchor,
        OverlayPlacement::Below,
        DismissBehavior::Manual,
    ));
    tree.layout(WINDOW);
    let inside = tree.overlay_content_bounds(id).expect("open").center();
    tree.pointer_down_button(inside, PointerButton::Primary);
    let got: Rect = asked.get().expect("the scroller was asked");
    assert!(
        close(got.origin(), row.origin()) && (got.width - row.width).abs() < 0.01,
        "{got:?}, expected {row:?}"
    );
}

/// A drop handler hears the point relative to its widget as drawn.
#[test]
fn a_drop_lands_in_the_targets_own_coordinates() {
    for view in [Transform2D::IDENTITY, zoomed()] {
        let mut tree = WidgetTree::new();
        let dropped = Rc::new(Cell::new(None));
        let seen = dropped.clone();
        let target = tree.add(
            FillWidget::new()
                .on_drag_hover(|_, _, _| crate::drag_state::DropFeedback::HighlightRect {
                    rect: Rect::new(0.0, 0.0, 10.0, 10.0),
                    color: teksilo_tokens::Color::WHITE,
                })
                .on_drop(move |_, position, _| {
                    seen.set(Some(position));
                    true
                }),
        );
        tree.add(Viewport {
            child: target,
            at: Rect::new(100.0, 100.0, 200.0, 32.0),
            view: Signal::new(view),
            layouts: Rc::default(),
        });
        tree.layout(WINDOW);
        let at = view.apply_point(Point::new(112.0, 107.0));
        let mut ops = crate::window::NoopWindowOps;
        let data = || crate::drag_payload::ExternalDropData {
            text: Some("x".into()),
            ..Default::default()
        };
        tree.begin_external_drag(at, data(), &mut ops);
        tree.end_external_drag(at, data(), &mut ops);
        let got = dropped.get().expect("dropped on the target");
        assert!(
            close(got, Point::new(12.0, 7.0)),
            "through {view:?}: {got:?}"
        );
    }
}

/// What a widget maps through outside a handler follows the view, and is
/// dropped with its node.
#[test]
fn a_window_space_follows_the_view() {
    let mut f = fixture(zoomed());
    let caret = Rect::new(110.0, 105.0, 1.0, 20.0);
    assert_eq!(f.space.rect_to_window(caret), zoomed().apply_rect(caret));
    f.view.set(panned(40.0, 0.0));
    f.tree.layout(WINDOW);
    assert_eq!(
        f.space.rect_to_window(caret),
        Rect::new(150.0, 105.0, 1.0, 20.0)
    );
    assert!(close(
        f.space.point_from_window(Point::new(150.0, 105.0)),
        Point::new(110.0, 105.0)
    ));

    assert!(f.tree.arena.window_spaces.contains_key(&f.anchor));
    f.tree.destroy_subtree_for_testing(f.anchor);
    assert!(f.tree.arena.window_spaces.is_empty());
}
