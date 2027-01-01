// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use accesskit::{Action, Node, NodeId, Role, TreeUpdate};
use teksilo_canvas::{Point, Rect, Size, SizeProposal};

use super::*;
use crate::accessibility::{audit, widget_id_to_node_id};
use crate::event::{EventResponse, Key, Modifiers};
use crate::test_widgets::{FillWidget, StackWidget};
use crate::widget::Widget;
use crate::widget_builder::WidgetBuilder;
use crate::widget_tree::WidgetTree;
use crate::window::NoopWindowOps;

const VIEW: Size = Size {
    width: 400.0,
    height: 300.0,
};

fn at(key: u64, x: f32, y: f32) -> AccessObject {
    AccessObject::new(key, Role::ListItem, format!("Clip {key}"))
        .bounds(Rect::new(x, y, 40.0, 20.0))
}

fn row(n: u64) -> Vec<AccessObject> {
    (0..n).map(|k| at(k, k as f32 * 50.0, 0.0)).collect()
}

fn fixed(objects: Vec<AccessObject>) -> AccessObjects {
    AccessObjects::new(move |_| objects.clone())
}

fn lay_out(tree: &mut WidgetTree) {
    tree.layout(SizeProposal::exact(VIEW.width, VIEW.height));
}

/// A picture with `objects`, whose keys are theirs.
fn picture(objects: &AccessObjects) -> (WidgetTree, WidgetId) {
    let mut tree = WidgetTree::new();
    let keys = objects.clone();
    let id = tree.add(
        FillWidget::new()
            .access_label_literal("Picture")
            .access_objects(objects)
            .on_key(move |event, ctx| {
                if keys.handle_key(event, ctx) {
                    EventResponse::Handled
                } else {
                    EventResponse::Ignored
                }
            }),
    );
    lay_out(&mut tree);
    (tree, id)
}

fn node(update: &TreeUpdate, id: NodeId) -> &Node {
    &update
        .nodes
        .iter()
        .find(|(n, _)| *n == id)
        .unwrap_or_else(|| panic!("no node {id:?}"))
        .1
}

fn object_id(widget: WidgetId, key: u64) -> NodeId {
    synthetic_node_id(widget, key, SyntheticKind::PictureObject)
}

fn ask(tree: &mut WidgetTree, node: NodeId, action: Action) -> bool {
    tree.dispatch_access_action(node, action, None, &mut NoopWindowOps)
}

fn press(tree: &mut WidgetTree, key: Key) {
    tree.press_key(key, Modifiers::NONE);
}

#[test]
fn a_value_nothing_else_would_say_goes_in_front_of_the_description() {
    let plain = AccessObject::new(1, Role::ListItem, "Clip");
    let valued = plain.clone().value("4 s");
    let both = valued.clone().description("Muted");
    let said = |o: &AccessObject, read| o.said_after_its_name(read);
    assert_eq!(said(&plain, false), None);
    assert_eq!(said(&valued, false).as_deref(), Some("4 s"));
    assert_eq!(said(&valued, true), None);
    assert_eq!(said(&both, false).as_deref(), Some("4 s. Muted"));
    assert_eq!(said(&both, true).as_deref(), Some("Muted"));
}

#[test]
fn a_reader_finds_each_object_with_what_it_says() {
    let objects = fixed(vec![
        at(7, 10.0, 20.0)
            .value("4 s")
            .description("Muted")
            .selected(true)
            .action(Action::Click),
        at(8, 60.0, 20.0).selected(false).expanded(false),
        AccessObject::new(9, Role::ListItem, "Away")
            .disabled(true)
            .action(Action::Click),
    ]);
    let mut tree = WidgetTree::new();
    let picture = tree.add(
        FillWidget::new()
            .access_label_literal("Timeline")
            .access_objects(&objects),
    );
    tree.add(Inset(picture));
    lay_out(&mut tree);
    let update = tree.sync_accessibility();

    let view = node(&update, widget_id_to_node_id(picture));
    assert_eq!(view.role(), Role::Group);
    assert_eq!(view.label(), Some("Timeline"));
    let ids = [7, 8, 9].map(|k| object_id(picture, k));
    assert_eq!(view.children(), ids);
    assert_eq!(view.size_of_set(), Some(3));

    let first = node(&update, ids[0]);
    assert_eq!(first.role(), Role::ListItem);
    assert_eq!(first.label(), Some("Clip 7"));
    assert_eq!(first.value(), Some("4 s"));
    // Elsewhere no reader would say the value, so the description has it.
    let said = if cfg!(target_os = "windows") {
        "Muted"
    } else {
        "4 s. Muted"
    };
    assert_eq!(first.description(), Some(said));
    assert_eq!(first.is_selected(), Some(true));
    assert_eq!(first.is_expanded(), None);
    // AccessKit counts from zero.
    assert_eq!(first.position_in_set(), Some(0));
    assert!(first.supports_action(Action::Click) && first.supports_action(Action::Focus));
    let second = node(&update, ids[1]);
    assert_eq!(second.is_selected(), Some(false));
    assert_eq!(second.is_expanded(), Some(false));
    assert!(!second.supports_action(Action::Click));
    let away = node(&update, ids[2]);
    assert!(away.is_disabled() && !away.supports_action(Action::Click));
    assert_eq!(away.is_selected(), None);

    let bounds = audit::logical_bounds(&update);
    assert_eq!(bounds[&ids[0]], Rect::new(40.0, 50.0, 40.0, 20.0));
    assert_eq!(bounds[&ids[1]], Rect::new(90.0, 50.0, 40.0, 20.0));
    assert!(!bounds.contains_key(&ids[2]));

    let filtered = audit::nodes_in_filtered_tree(&update);
    assert!(ids.iter().all(|id| filtered.contains(id)));
    assert!(audit::duplicate_label_leaks(&update).is_empty());
    assert!(audit::focusable_nodes_hidden(&update).is_empty());
}

/// Puts its child 30 dp in from each edge.
#[derive(Debug)]
struct Inset(WidgetId);

impl Widget for Inset {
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
        for child in children {
            child.origin = Point::new(bounds.x + 30.0, bounds.y + 30.0);
            child.size = Size::new(bounds.width - 60.0, bounds.height - 60.0);
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        vec![self.0]
    }
}

#[test]
fn the_list_is_asked_for_the_size_of_the_widget() {
    let asked = Rc::new(Cell::new(Size::ZERO));
    let seen = asked.clone();
    let objects = AccessObjects::new(move |view| {
        seen.set(view);
        Vec::new()
    });
    let (mut tree, _) = picture(&objects);
    tree.sync_accessibility();
    assert_eq!(asked.get(), VIEW);
}

#[test]
fn an_object_is_put_in_another_wherever_it_is_in_the_list() {
    let objects = fixed(vec![
        at(1, 0.0, 0.0).within(10),
        AccessObject::new(10, Role::Group, "Track"),
        at(2, 50.0, 0.0).within(10),
        AccessObject::new(11, Role::Group, "Empty track"),
    ]);
    let (mut tree, id) = picture(&objects);
    let update = tree.sync_accessibility();
    let [clip, other, track, empty] = [1, 2, 10, 11].map(|k| object_id(id, k));
    assert_eq!(
        node(&update, widget_id_to_node_id(id)).children(),
        [track, empty]
    );
    assert_eq!(node(&update, track).children(), [clip, other]);
    assert_eq!(node(&update, track).size_of_set(), Some(2));
    assert_eq!(node(&update, track).position_in_set(), Some(0));
    assert_eq!(node(&update, other).position_in_set(), Some(1));
    assert!(node(&update, empty).children().is_empty());
}

#[test]
fn objects_of_several_roles_get_no_position() {
    let objects = fixed(vec![
        at(1, 0.0, 0.0),
        AccessObject::new(2, Role::Button, "Play"),
    ]);
    let (mut tree, id) = picture(&objects);
    let update = tree.sync_accessibility();
    assert_eq!(node(&update, widget_id_to_node_id(id)).size_of_set(), None);
    assert_eq!(node(&update, object_id(id, 1)).position_in_set(), None);
}

#[test]
#[cfg_attr(debug_assertions, should_panic(expected = "is inside it"))]
fn objects_inside_each_other_go_under_the_widget() {
    let list = [
        at(1, 0.0, 0.0).within(2),
        at(2, 0.0, 0.0).within(1),
        at(3, 0.0, 0.0).within(1),
    ];
    let (roots, inside) = arrange(&list);
    assert_eq!(roots, [0, 1, 2]);
    assert!(inside.iter().all(Vec::is_empty));
}

#[test]
#[cfg_attr(debug_assertions, should_panic(expected = "have the key 4"))]
fn the_first_of_two_objects_with_one_key_wins() {
    let (mut tree, id) = picture(&fixed(vec![at(4, 0.0, 0.0), at(4, 50.0, 0.0)]));
    let update = tree.sync_accessibility();
    assert_eq!(
        node(&update, widget_id_to_node_id(id)).children(),
        [object_id(id, 4)]
    );
}

#[test]
fn the_words_of_the_application_win() {
    let objects = fixed(row(2));
    let mut tree = WidgetTree::new();
    let id = tree.add(
        FillWidget::new()
            .access_role(Role::List)
            .access_customize(|b| b.set_description("Mine"))
            .access_objects(&objects),
    );
    lay_out(&mut tree);
    let update = tree.sync_accessibility();
    let view = node(&update, widget_id_to_node_id(id));
    assert_eq!(view.role(), Role::List);
    assert_eq!(view.description(), Some("Mine"));
    assert_eq!(view.children().len(), 2);
}

// ----- What is asked of an object -----------------------------------------

/// What `on_action` was asked, and the picture.
type Asked = Rc<RefCell<Vec<(u64, Action)>>>;

fn listening(objects: AccessObjects) -> (AccessObjects, Asked) {
    let asked = Asked::default();
    let log = asked.clone();
    (
        objects.on_action(move |key, action, _| log.borrow_mut().push((key, action))),
        asked,
    )
}

#[test]
fn an_action_reaches_the_application_with_the_key() {
    let (objects, asked) = listening(fixed(vec![
        at(1, 0.0, 0.0),
        at(2, 50.0, 0.0).action(Action::Click),
    ]));
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    assert!(ask(&mut tree, object_id(id, 2), Action::Click));
    assert_eq!(*asked.borrow(), [(2, Action::Click)]);
    assert_eq!(objects.current().get(), Some(2));
    // One it was not given, and an object that is not there.
    assert!(!ask(&mut tree, object_id(id, 1), Action::Click));
    assert!(!ask(&mut tree, object_id(id, 5), Action::Click));
    assert_eq!(asked.borrow().len(), 1);
}

#[test]
fn an_object_that_left_or_was_disabled_since_is_not_acted_on() {
    let list = Rc::new(RefCell::new(vec![
        at(1, 0.0, 0.0).action(Action::Click),
        at(2, 50.0, 0.0).action(Action::Click),
    ]));
    let shared = list.clone();
    let (objects, asked) = listening(AccessObjects::new(move |_| shared.borrow().clone()));
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    *list.borrow_mut() = vec![at(2, 50.0, 0.0).action(Action::Click).disabled(true)];
    assert!(!ask(&mut tree, object_id(id, 1), Action::Click));
    assert!(!ask(&mut tree, object_id(id, 2), Action::Click));
    assert!(asked.borrow().is_empty());
}

#[test]
fn an_action_may_come_back_to_the_objects() {
    let slot: Rc<RefCell<Option<AccessObjects>>> = Rc::default();
    let runs = Rc::new(Cell::new(0));
    let (inside, count) = (slot.clone(), runs.clone());
    let objects =
        fixed(vec![at(1, 0.0, 0.0).action(Action::Click)]).on_action(move |key, action, ctx| {
            count.set(count.get() + 1);
            let objects = inside.borrow().clone().unwrap();
            assert!(!objects.act(key, action, ctx), "it is already running");
        });
    *slot.borrow_mut() = Some(objects.clone());
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    assert!(ask(&mut tree, object_id(id, 1), Action::Click));
    assert!(ask(&mut tree, object_id(id, 1), Action::Click));
    assert_eq!(runs.get(), 2);
    slot.borrow_mut().take();
}

// ----- Focus --------------------------------------------------------------

#[test]
fn a_picture_with_objects_takes_focus_unless_told_otherwise() {
    let objects = fixed(row(1));
    let mut tree = WidgetTree::new();
    let plain = tree.add(FillWidget::new().access_objects(&objects));
    let before =
        tree.add(WidgetBuilder::focusable(FillWidget::new(), false).access_objects(&fixed(row(1))));
    let after = tree.add(
        FillWidget::new()
            .access_objects(&fixed(row(1)))
            .focusable(false),
    );
    for (id, takes) in [(plain, true), (before, false), (after, false)] {
        assert_eq!(tree.arena.get(id).unwrap().is_focusable(), takes);
    }
    lay_out(&mut tree);
    let update = tree.sync_accessibility();
    let offers = |id| {
        let node = node(&update, object_id(id, 0));
        node.supports_action(Action::Focus)
    };
    assert!(offers(plain));
    assert!(!offers(before) && !offers(after));
}

#[test]
fn the_current_object_is_where_the_reader_is() {
    let objects = fixed(row(3));
    let (mut tree, id) = picture(&objects);
    tree.focus(id);
    let update = tree.sync_accessibility();
    let view = widget_id_to_node_id(id);
    assert_eq!(update.focus, view);
    assert_eq!(node(&update, view).active_descendant(), None);

    assert!(ask(&mut tree, object_id(id, 1), Action::Focus));
    assert_eq!(objects.current().get(), Some(1));
    let update = tree.sync_accessibility();
    assert_eq!(update.focus, view);
    assert_eq!(
        node(&update, view).active_descendant(),
        Some(object_id(id, 1))
    );
}

#[test]
fn asking_to_focus_an_object_focuses_the_picture() {
    let (mut tree, id) = picture(&fixed(row(3)));
    tree.sync_accessibility();
    assert_eq!(tree.focused(), None);
    assert!(ask(&mut tree, object_id(id, 2), Action::Focus));
    assert_eq!(tree.focused(), Some(id));
}

#[test]
fn an_object_that_leaves_stops_being_current() {
    let list = Rc::new(RefCell::new(row(3)));
    let version = Signal::new(0);
    let shared = list.clone();
    let objects = AccessObjects::new(move |_| shared.borrow().clone()).update_on(&version);
    let (mut tree, _) = picture(&objects);
    objects.current().set(Some(2));
    tree.sync_accessibility();
    assert_eq!(objects.current().get(), Some(2));

    // Out of the view, still in the list.
    list.borrow_mut()[2].bounds = None;
    version.set(1);
    tree.sync_accessibility();
    assert_eq!(objects.current().get(), Some(2));

    list.borrow_mut().pop();
    version.set(2);
    tree.sync_accessibility();
    assert_eq!(objects.current().get(), None);
    let walks = tree.a11y_walk_generation();
    tree.sync_accessibility();
    assert_eq!(tree.a11y_walk_generation(), walks, "no second walk for it");
}

// ----- When it is published -----------------------------------------------

/// One frame of the event loop.
fn frame(tree: &mut WidgetTree, after: Duration) {
    tree.advance_time(after);
    lay_out(tree);
    tree.sync_accessibility();
}

fn following() -> (WidgetTree, WidgetId, Signal<f32>) {
    let camera = Signal::new(0.0_f32);
    let shift = camera.clone();
    let objects = AccessObjects::new(move |_| vec![at(1, shift.get(), 0.0)]).follow(&camera);
    let (mut tree, id) = picture(&objects);
    frame(&mut tree, Duration::ZERO);
    frame(&mut tree, SETTLE);
    (tree, id, camera)
}

#[test]
fn a_camera_costs_nothing_until_it_settles_then_one_walk() {
    let (mut tree, id, camera) = following();
    let walks = tree.a11y_walk_generation();
    for step in 1..=100 {
        camera.set(step as f32);
        frame(&mut tree, Duration::from_millis(16));
    }
    assert_eq!(tree.a11y_walk_generation(), walks);
    frame(&mut tree, SETTLE - Duration::from_millis(1));
    assert_eq!(tree.a11y_walk_generation(), walks);
    frame(&mut tree, Duration::from_millis(1));
    assert_eq!(tree.a11y_walk_generation(), walks + 1);
    let bounds = audit::logical_bounds(&tree.sync_accessibility());
    assert_eq!(bounds[&object_id(id, 1)].x, 100.0);
    for _ in 0..10 {
        frame(&mut tree, SETTLE);
    }
    assert_eq!(tree.a11y_walk_generation(), walks + 1);
}

#[test]
fn a_camera_that_stops_wakes_the_window_by_itself() {
    let camera = Signal::new(0.0_f32);
    let objects = fixed(row(1)).follow(&camera);
    let (mut tree, _) = picture(&objects);
    tree.sync_accessibility();
    assert_eq!(tree.wake_at_handle().get(), None);
    let walks = tree.a11y_walk_generation();
    let moved = Instant::now();
    camera.set(1.0);
    let wake = tree.wake_at_handle().get().expect("a wake");
    assert!(wake >= moved + SETTLE);

    // Something else spends the wake before it is due: it is asked for again.
    tree.sync_accessibility();
    tree.wake_at_handle().set(None);
    tree.sync_accessibility();
    assert_eq!(tree.a11y_walk_generation(), walks);
    assert_eq!(tree.wake_at_handle().get(), Some(wake));

    std::thread::sleep(wake.saturating_duration_since(Instant::now()));
    lay_out(&mut tree);
    tree.sync_accessibility();
    assert_eq!(tree.a11y_walk_generation(), walks + 1);
    assert_eq!(tree.wake_at_handle().get(), None);
}

#[test]
fn a_change_of_what_they_are_is_published_at_the_next_frame() {
    let version = Signal::new(0_u32);
    let shown = version.clone();
    let objects = AccessObjects::new(move |_| row(shown.get().into())).update_on(&version);
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    let walks = tree.a11y_walk_generation();
    version.set(2);
    assert!(
        tree.frame_tick_requested.get(),
        "nothing else asks for a frame"
    );
    let update = tree.sync_accessibility();
    assert_eq!(tree.a11y_walk_generation(), walks + 1);
    assert_eq!(node(&update, widget_id_to_node_id(id)).children().len(), 2);
}

#[test]
fn a_walk_made_for_another_reason_publishes_what_was_waiting() {
    let (mut tree, _, camera) = following();
    camera.set(5.0);
    frame(&mut tree, Duration::ZERO);
    tree.request_accessibility_update();
    frame(&mut tree, Duration::ZERO);
    let walks = tree.a11y_walk_generation();
    frame(&mut tree, SETTLE * 2);
    assert_eq!(tree.a11y_walk_generation(), walks);
}

#[test]
fn a_look_at_the_tree_does_not_count_as_publishing() {
    let (mut tree, _, camera) = following();
    let walks = tree.a11y_walk_generation();
    camera.set(5.0);
    frame(&mut tree, Duration::ZERO);
    tree.accessibility_tree_snapshot();
    frame(&mut tree, SETTLE);
    assert_eq!(tree.a11y_walk_generation(), walks + 1);
}

#[test]
fn a_new_size_is_published_too() {
    let objects = AccessObjects::new(|view| {
        vec![
            AccessObject::new(1, Role::ListItem, "All").bounds(Rect::new(
                0.0,
                0.0,
                view.width,
                view.height,
            )),
        ]
    });
    let (mut tree, id) = picture(&objects);
    frame(&mut tree, Duration::ZERO);
    tree.layout(SizeProposal::exact(200.0, 100.0));
    let bounds = audit::logical_bounds(&tree.sync_accessibility());
    assert_eq!(bounds[&object_id(id, 1)].width, 200.0);
}

#[test]
fn a_hidden_picture_asks_for_nothing_and_publishes_when_shown() {
    let shown = Signal::new(true);
    let camera = Signal::new(0.0_f32);
    let version = Signal::new(0_u32);
    let (x, n) = (camera.clone(), version.clone());
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let objects = AccessObjects::new(move |_| {
        count.set(count.get() + 1);
        vec![at(1, x.get() + n.get() as f32, 0.0)]
    })
    .follow(&camera)
    .update_on(&version);
    let mut tree = WidgetTree::new();
    let id = tree.add(
        FillWidget::new()
            .access_objects(&objects)
            .visible_when(shown.clone()),
    );
    tree.add(StackWidget::new().child(id));
    lay_out(&mut tree);
    tree.sync_accessibility();

    shown.set(false);
    lay_out(&mut tree);
    tree.sync_accessibility();
    tree.frame_tick_requested.set(false);
    tree.wake_at_handle().set(None);
    let (walks, asked) = (tree.a11y_walk_generation(), calls.get());
    camera.set(30.0);
    version.set(4);
    tree.sync_accessibility();
    assert_eq!(tree.wake_at_handle().get(), None);
    assert!(!tree.frame_tick_requested.get());
    assert_eq!((tree.a11y_walk_generation(), calls.get()), (walks, asked));

    shown.set(true);
    lay_out(&mut tree);
    let bounds = audit::logical_bounds(&tree.sync_accessibility());
    assert_eq!(bounds[&object_id(id, 1)].x, 34.0);
}

#[test]
fn a_picture_that_is_gone_is_forgotten() {
    let camera = Signal::new(0.0_f32);
    let objects = fixed(row(1)).follow(&camera);
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    tree.destroy_subtree(id);
    camera.set(1.0);
    let update = tree.sync_accessibility();
    assert!(update.nodes.iter().all(|(n, _)| *n != object_id(id, 0)));
}

#[test]
fn a_picture_that_is_gone_wakes_its_window_no_more() {
    let camera = Signal::new(0.0_f32);
    let objects = fixed(row(1)).follow(&camera);
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    tree.destroy_subtree(id);
    tree.sync_accessibility();
    assert!(objects.inner.link.borrow().is_none());
    // The objects of a widget that took them from it stay its own.
    let next = tree.add(FillWidget::new().access_objects(&objects));
    objects.detach(id);
    assert!(objects.inner.link.borrow().is_some());
    objects.detach(next);
    assert!(objects.inner.link.borrow().is_none());
}

#[test]
fn a_picture_no_reader_sees_costs_one_walk_and_keeps_its_keys() {
    use crate::widget_builder::AccessSubtreeMode;
    for mode in [AccessSubtreeMode::Exclude, AccessSubtreeMode::Merge] {
        let camera = Signal::new(0.0_f32);
        let sizes: Rc<RefCell<Vec<Size>>> = Rc::default();
        let asked = sizes.clone();
        let objects = AccessObjects::new(move |size| {
            asked.borrow_mut().push(size);
            row(2)
        })
        .follow(&camera);
        let (mut tree, id) = picture(&objects);
        tree.add(StackWidget::new().child(id).access_subtree(mode));
        frame(&mut tree, Duration::ZERO);
        frame(&mut tree, SETTLE);
        sizes.borrow_mut().clear();

        let walks = tree.a11y_walk_generation();
        camera.set(1.0);
        frame(&mut tree, Duration::ZERO);
        for _ in 0..10 {
            frame(&mut tree, SETTLE);
        }
        assert_eq!(tree.a11y_walk_generation(), walks + 1, "{mode:?}");

        tree.focus(id);
        press(&mut tree, Key::End);
        assert_eq!(objects.current().get(), Some(1), "{mode:?}");
        let size = tree.bounds(id).size();
        assert!(size.width > 0.0);
        assert!(sizes.borrow().iter().all(|s| *s == size), "{mode:?}");
        frame(&mut tree, Duration::ZERO);
        assert_eq!(objects.current().get(), Some(1), "{mode:?}");
    }
}

// ----- The keyboard -------------------------------------------------------

fn travelling(list: Vec<AccessObject>) -> (WidgetTree, WidgetId, AccessObjects, Asked) {
    let (objects, asked) = listening(fixed(list));
    let (mut tree, id) = picture(&objects);
    tree.sync_accessibility();
    tree.focus(id);
    (tree, id, objects, asked)
}

#[test]
fn the_arrows_travel_on_the_screen_and_stay_at_the_edge() {
    let (mut tree, _, objects, _) = travelling(vec![
        at(1, 0.0, 0.0),
        at(2, 50.0, 0.0),
        at(3, 0.0, 50.0),
        at(4, 50.0, 50.0),
    ]);
    for (key, lands) in [
        (Key::ArrowRight, 1),
        (Key::ArrowRight, 2),
        (Key::ArrowRight, 2),
        (Key::ArrowDown, 4),
        (Key::ArrowLeft, 3),
        (Key::ArrowUp, 1),
        (Key::End, 4),
        (Key::Home, 1),
    ] {
        press(&mut tree, key);
        assert_eq!(objects.current().get(), Some(lands), "{key:?}");
    }
}

#[test]
fn the_arrows_pass_over_what_is_out_of_view_or_holds_others() {
    let (mut tree, _, objects, _) = travelling(vec![
        AccessObject::new(1, Role::Group, "Track").bounds(Rect::new(0.0, 0.0, 400.0, 20.0)),
        at(2, 0.0, 0.0).within(1),
        AccessObject::new(3, Role::ListItem, "Away").within(1),
        at(4, 50.0, 0.0).within(1),
    ]);
    press(&mut tree, Key::ArrowRight);
    assert_eq!(objects.current().get(), Some(2));
    press(&mut tree, Key::ArrowRight);
    assert_eq!(objects.current().get(), Some(4));
    press(&mut tree, Key::Home);
    assert_eq!(objects.current().get(), Some(1));
    // From one out of the view, the first that can be stopped on.
    objects.current().set(Some(3));
    press(&mut tree, Key::ArrowLeft);
    assert_eq!(objects.current().get(), Some(2));
}

#[test]
fn enter_and_space_click_and_the_menu_key_asks_for_a_menu() {
    let (mut tree, _, objects, asked) = travelling(vec![
        at(1, 0.0, 0.0)
            .action(Action::Click)
            .action(Action::ShowContextMenu),
        at(2, 50.0, 0.0),
    ]);
    press(&mut tree, Key::Enter);
    assert!(asked.borrow().is_empty(), "nothing is current");
    objects.current().set(Some(1));
    press(&mut tree, Key::Enter);
    press(&mut tree, Key::Space);
    press(&mut tree, Key::ContextMenu);
    tree.press_key(Key::F10, Modifiers::SHIFT);
    let menu = (1, Action::ShowContextMenu);
    let click = (1, Action::Click);
    assert_eq!(*asked.borrow(), [click, click, menu, menu]);
}

#[test]
fn a_key_that_is_not_for_the_objects_is_left() {
    let objects = fixed(vec![at(1, 0.0, 0.0)]);
    let mut tree = WidgetTree::new();
    let taken = Rc::new(RefCell::new(Vec::new()));
    let (keys, log) = (objects.clone(), taken.clone());
    let id = tree.add(
        FillWidget::new()
            .access_objects(&objects)
            .on_key(move |event, ctx| {
                if let WidgetEvent::KeyDown { .. } = event {
                    log.borrow_mut().push(keys.handle_key(event, ctx));
                }
                EventResponse::Handled
            }),
    );
    lay_out(&mut tree);
    tree.focus(id);
    objects.current().set(Some(1));
    // Not offered, held with a modifier, not a key of travel.
    press(&mut tree, Key::Enter);
    tree.press_key(Key::ArrowLeft, Modifiers::CTRL);
    press(&mut tree, Key::Escape);
    press(&mut tree, Key::ArrowLeft);
    assert_eq!(*taken.borrow(), [false, false, false, true]);

    let empty = fixed(Vec::new());
    let (mut tree, id) = picture(&empty);
    tree.focus(id);
    press(&mut tree, Key::ArrowLeft);
    assert_eq!(empty.current().get(), None);
}

#[test]
fn the_page_keys_go_through_the_list_and_miss_nothing() {
    let (mut tree, _, objects, _) = travelling(vec![
        AccessObject::new(1, Role::Group, "Track"),
        at(2, 0.0, 0.0).within(1),
        AccessObject::new(3, Role::ListItem, "Away").within(1),
        at(4, 50.0, 0.0).within(1),
    ]);
    let mut passed = Vec::new();
    for key in [[Key::PageDown; 5], [Key::PageUp; 5]].concat() {
        press(&mut tree, key);
        passed.push(objects.current().get().unwrap());
    }
    assert_eq!(passed, [1, 2, 3, 4, 4, 3, 2, 1, 1, 1]);
}

#[test]
fn no_key_stops_on_a_list_and_a_reader_cannot_focus_it() {
    let (mut tree, view, objects, _) = travelling(vec![
        AccessObject::new(9, Role::ListBox, "Clips"),
        at(1, 0.0, 0.0).within(9),
        at(2, 50.0, 0.0).within(9),
    ]);
    let mut passed = Vec::new();
    for key in [Key::Home, Key::PageUp, Key::End, Key::PageDown] {
        press(&mut tree, key);
        passed.push(objects.current().get().unwrap());
    }
    assert_eq!(passed, [1, 1, 2, 2]);
    let update = tree.sync_accessibility();
    let focusable = |key| node(&update, object_id(view, key)).supports_action(Action::Focus);
    assert_eq!([9, 1].map(focusable), [false, true]);
    // It has no bounds of its own: it is around what is in it.
    let bounds = audit::logical_bounds(&update);
    assert_eq!(bounds[&object_id(view, 9)], Rect::new(0.0, 0.0, 90.0, 20.0));
}

#[test]
fn an_arrow_goes_aside_rather_than_nowhere() {
    let (mut tree, _, objects, _) = travelling(vec![at(1, 0.0, 100.0), at(2, 300.0, 60.0)]);
    objects.current().set(Some(1));
    press(&mut tree, Key::ArrowUp);
    assert_eq!(objects.current().get(), Some(2));
}

/// Two fences of one line, where a camera at 0.8 puts them: an `f32` loses some
/// of the half of their height once it is added to their place.
#[test]
fn an_arrow_does_not_leave_a_row_for_another_object_of_it() {
    let fence =
        |key, x: f32| at(key, 0.0, 0.0).bounds(Rect::new(x, 557.600_04, 318.4, 2.399_963_4));
    let (mut tree, _, objects, _) = travelling(vec![fence(1, 40.8), fence(2, 360.8)]);
    objects.current().set(Some(1));
    for key in [Key::ArrowDown, Key::ArrowUp] {
        press(&mut tree, key);
        assert_eq!(objects.current().get(), Some(1), "{key:?}");
    }
    press(&mut tree, Key::ArrowRight);
    assert_eq!(objects.current().get(), Some(2));
}

/// An arrow never goes the other way, and from any object they reach all the
/// others but in a few pictures (11 in 4000 of this kind). The page keys are
/// there for those.
#[test]
fn the_arrows_reach_the_objects() {
    let mut unreached = 0;
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n) as f32
    };
    for round in 0..400 {
        let count = 1 + round % 14;
        let stops: Vec<(u64, Rect)> = (0..count)
            .map(|k| {
                (
                    k,
                    Rect::new(
                        random(12) * 10.0,
                        random(12) * 10.0,
                        5.0 + random(6) * 10.0,
                        5.0 + random(6) * 10.0,
                    ),
                )
            })
            .collect();
        for start in 0..count as usize {
            let mut seen = vec![false; stops.len()];
            let mut todo = vec![start];
            while let Some(here) = todo.pop() {
                if std::mem::replace(&mut seen[here], true) {
                    continue;
                }
                for towards in [Towards::Left, Towards::Right, Towards::Up, Towards::Down] {
                    if let Some(next) = nearest(stops[here], &stops, towards) {
                        let (a, b) = (stops[here].1.center(), stops[next as usize].1.center());
                        assert!(match towards {
                            Towards::Left => b.x <= a.x,
                            Towards::Right => b.x >= a.x,
                            Towards::Up => b.y <= a.y,
                            Towards::Down => b.y >= a.y,
                        });
                        todo.push(next as usize);
                    }
                }
            }
            unreached += seen.iter().filter(|s| !**s).count();
        }
    }
    // Of about 28 000 pairs.
    assert!(unreached < 100, "{unreached}");
}

// ----- The context menu ---------------------------------------------------

fn with_menu() -> (WidgetTree, WidgetId, AccessObjects, Rc<RefCell<Vec<Point>>>) {
    let objects = fixed(vec![at(1, 100.0, 40.0), at(2, 380.0, 280.0)]);
    let opened: Rc<RefCell<Vec<Point>>> = Rc::default();
    let log = opened.clone();
    let mut tree = WidgetTree::new();
    let id = tree.add(
        FillWidget::new()
            .access_objects(&objects)
            .context_menu(move |point, _| {
                log.borrow_mut().push(point);
                None
            }),
    );
    lay_out(&mut tree);
    tree.focus(id);
    tree.sync_accessibility();
    (tree, id, objects, opened)
}

#[test]
fn the_menu_key_opens_on_the_current_object() {
    let (mut tree, _, objects, opened) = with_menu();
    press(&mut tree, Key::ContextMenu);
    objects.current().set(Some(1));
    press(&mut tree, Key::ContextMenu);
    // Half of it is out of the view: the middle of the rest.
    objects.current().set(Some(2));
    press(&mut tree, Key::ContextMenu);
    assert_eq!(
        *opened.borrow(),
        [
            Point::new(200.0, 150.0),
            Point::new(120.0, 50.0),
            Point::new(390.0, 290.0)
        ]
    );
}

#[test]
fn a_reader_opens_the_menu_on_the_object_it_names() {
    let (mut tree, id, objects, opened) = with_menu();
    let update = tree.sync_accessibility();
    assert!(node(&update, object_id(id, 1)).supports_action(Action::ShowContextMenu));
    ask(&mut tree, object_id(id, 1), Action::ShowContextMenu);
    assert_eq!(*opened.borrow(), [Point::new(120.0, 50.0)]);
    assert_eq!(objects.current().get(), Some(1));
}

#[test]
fn a_list_offers_no_menu_and_never_becomes_the_current_object() {
    let objects = fixed(vec![
        AccessObject::new(9, Role::ListBox, "Clips").action(Action::Click),
        at(1, 0.0, 0.0).within(9),
    ]);
    let mut tree = WidgetTree::new();
    let id = tree.add(
        FillWidget::new()
            .access_objects(&objects)
            .context_menu(|_, _| None),
    );
    lay_out(&mut tree);
    let update = tree.sync_accessibility();
    let offers = |key| node(&update, object_id(id, key)).supports_action(Action::ShowContextMenu);
    assert_eq!([9, 1].map(offers), [false, true]);
    for action in [Action::Click, Action::ShowContextMenu, Action::Focus] {
        ask(&mut tree, object_id(id, 9), action);
        assert_eq!(objects.current().get(), None, "{action:?}");
    }
}

#[test]
fn the_menu_of_the_widget_is_the_one_of_an_object_that_offers_one() {
    let (objects, asked) = listening(fixed(vec![
        at(1, 100.0, 40.0).action(Action::ShowContextMenu),
    ]));
    let opened: Rc<Cell<u32>> = Rc::default();
    let count = opened.clone();
    let mut tree = WidgetTree::new();
    let keys = objects.clone();
    let id = tree.add(
        FillWidget::new()
            .access_objects(&objects)
            .on_key(move |event, ctx| {
                if keys.handle_key(event, ctx) {
                    EventResponse::Handled
                } else {
                    EventResponse::Ignored
                }
            })
            .context_menu(move |_, _| {
                count.set(count.get() + 1);
                Some(Box::new(FillWidget::new()) as Box<dyn Widget>)
            }),
    );
    lay_out(&mut tree);
    tree.focus(id);
    tree.sync_accessibility();
    assert!(ask(&mut tree, object_id(id, 1), Action::ShowContextMenu));
    assert_eq!((opened.get(), asked.borrow().len()), (1, 0));
    press(&mut tree, Key::Escape);
    tree.focus(id);
    press(&mut tree, Key::ContextMenu);
    assert_eq!((opened.get(), asked.borrow().len()), (2, 0));
}
