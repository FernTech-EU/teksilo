// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::{Canvas, DrawCommand, Point, Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::accesskit::Role;
use teksilo_core::build_context::BuildContext;
use teksilo_core::environment::LayoutDirection;
use teksilo_core::event::{Modifiers, PointerButton, ScrollDelta, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, LayoutResponse, PaintContext, Widget};
use teksilo_core::widget_builder::{HandlerSet, WidgetBuilder};
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;

use super::{Anchor, AnchorItem, AnchorLayer, AnchorOutside, AnchorPlacement};
use crate::primitives::{FixedSize, ZStack};

const LAYER: SizeProposal = SizeProposal {
    width: Some(400.0),
    height: Some(300.0),
};

/// What happened to a [`Tag`].
#[derive(Debug, Default)]
struct Log {
    builds: Cell<u32>,
    paints: Cell<u32>,
    taps: Cell<u32>,
}

/// A focusable leaf of 80 by 20 named `name`.
#[derive(Debug)]
struct Tag {
    name: &'static str,
    log: Rc<Log>,
}

impl Widget for Tag {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.log.builds.set(self.log.builds.get() + 1);
        let log = self.log.clone();
        ctx.apply_self_handlers(
            HandlerSet::new()
                .focusable(true)
                .on_tap(move |_, _| log.taps.set(log.taps.get() + 1)),
        );
        Vec::new()
    }

    fn layout_response(&self, _proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        Size::new(80.0, 20.0).into()
    }

    fn paint(&self, _bounds: Rect, _canvas: &mut Canvas, _ctx: &PaintContext) {
        self.log.paints.set(self.log.paints.get() + 1);
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_role(Role::Button);
        builder.set_name(self.name.to_string());
    }
}

/// A layer of 400 by 300 with one [`Tag`] whose point is a signal.
struct Stage {
    tree: WidgetTree,
    layer: WidgetId,
    tag: WidgetId,
    log: Rc<Log>,
    point: Signal<Anchor>,
}

fn stage(at: Anchor, placement: AnchorPlacement, outside: AnchorOutside) -> Stage {
    let point = Signal::new(at);
    let log = Rc::new(Log::default());
    let mut tree = WidgetTree::new();
    let tag = tree.add(Tag {
        name: "tag",
        log: log.clone(),
    });
    let read = point.clone();
    let layer = tree.add(
        AnchorLayer::new().track(&point).item(
            AnchorItem::new(tag, move |_| read.get())
                .placement(placement)
                .outside(outside),
        ),
    );
    tree.layout(LAYER);
    Stage {
        tree,
        layer,
        tag,
        log,
        point,
    }
}

fn at(x: f32, y: f32) -> Anchor {
    Anchor::At(Point::new(x, y))
}

impl Stage {
    fn move_to(&mut self, anchor: Anchor) {
        self.point.set(anchor);
        self.tree.layout(LAYER);
    }

    fn origin(&self) -> (f32, f32) {
        let bounds = self.tree.bounds(self.tag);
        (bounds.x, bounds.y)
    }

    fn names_heard(&mut self) -> Vec<String> {
        self.tree
            .sync_accessibility()
            .nodes
            .iter()
            .filter_map(|(_, node)| node.label().map(str::to_string))
            .collect()
    }

    /// Whether the tag can be seen, pressed, reached with Tab and heard. The
    /// four must agree.
    fn is_there(&mut self) -> bool {
        let middle = self.tree.bounds(self.tag).center();
        let paints = self.log.paints.get();
        self.tree.invalidate_all_paints();
        let _ = self.tree.render();
        let painted = self.log.paints.get() > paints;
        let hit = self.tree.hit_test(middle) == Some(self.tag);
        let reached = self.tree.tab_stops_within(self.layer).contains(&self.tag);
        let heard = self.names_heard().iter().any(|name| name == "tag");
        assert_eq!(
            [painted, hit, reached, heard],
            [painted; 4],
            "painted, hit, reached by Tab, heard"
        );
        painted
    }
}

#[test]
fn an_item_stands_on_the_side_of_its_point_it_was_given() {
    for (placement, ltr, rtl) in [
        (AnchorPlacement::Center, (160.0, 90.0), (160.0, 90.0)),
        (
            AnchorPlacement::Above { gap: 6.0 },
            (160.0, 74.0),
            (160.0, 74.0),
        ),
        (
            AnchorPlacement::Below { gap: 6.0 },
            (160.0, 106.0),
            (160.0, 106.0),
        ),
        (
            AnchorPlacement::Leading { gap: 6.0 },
            (114.0, 90.0),
            (206.0, 90.0),
        ),
        (
            AnchorPlacement::Trailing { gap: 6.0 },
            (206.0, 90.0),
            (114.0, 90.0),
        ),
    ] {
        let mut stage = stage(at(200.0, 100.0), placement, AnchorOutside::Clamp);
        assert_eq!(stage.origin(), ltr, "{placement:?}");
        stage
            .tree
            .set_layout_direction(LayoutDirection::RightToLeft);
        stage.tree.layout(LAYER);
        assert_eq!(stage.origin(), rtl, "{placement:?}, right to left");
    }
}

#[test]
fn points_are_in_the_layers_own_coordinates() {
    let mut tree = WidgetTree::new();
    let tag = tree.add(FixedSize::new().width(20.0_f32).height(20.0_f32));
    let seen = Rc::new(Cell::new(Size::ZERO));
    let saw = seen.clone();
    let layer = tree.add(AnchorLayer::new().item(AnchorItem::new(tag, move |view| {
        saw.set(view);
        at(50.0, 40.0)
    })));
    let framed = tree.add(
        FixedSize::new()
            .width(200.0_f32)
            .height(100.0_f32)
            .child(layer),
    );
    // Centred in the window, so the layer starts at (100, 100).
    tree.add(ZStack::new().child(framed));
    tree.layout(LAYER);
    assert_eq!(tree.bounds(layer).origin(), Point::new(100.0, 100.0));
    assert_eq!(seen.get(), Size::new(200.0, 100.0));
    assert_eq!(tree.bounds(tag).origin(), Point::new(140.0, 130.0));
}

#[test]
fn a_tracked_signal_moves_the_item_and_never_rebuilds_it() {
    let mut stage = stage(
        at(200.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Clamp,
    );
    stage.tree.focus(stage.tag);
    for x in [210.0, 220.0, 230.0] {
        stage.move_to(at(x, 100.0));
        assert_eq!(stage.origin(), (x - 40.0, 90.0));
    }
    assert_eq!(stage.log.builds.get(), 1);
    assert_eq!(stage.tree.focused(), Some(stage.tag));
}

#[test]
fn every_tracked_signal_counts() {
    let (x, y) = (Signal::new(100.0_f32), Signal::new(100.0_f32));
    let (read_x, read_y) = (x.clone(), y.clone());
    let mut tree = WidgetTree::new();
    let tag = tree.add(FixedSize::new().width(20.0_f32).height(20.0_f32));
    tree.add(
        AnchorLayer::new()
            .track(&x)
            .track(&y)
            .item(AnchorItem::new(tag, move |_| {
                at(read_x.get(), read_y.get())
            })),
    );
    tree.layout(LAYER);
    x.set(150.0);
    tree.layout(LAYER);
    assert_eq!(tree.bounds(tag).origin(), Point::new(140.0, 90.0));
    y.set(180.0);
    tree.layout(LAYER);
    assert_eq!(tree.bounds(tag).origin(), Point::new(140.0, 170.0));
}

#[test]
fn a_clamped_item_waits_at_the_nearest_edge() {
    let mut stage = stage(
        at(-500.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Clamp,
    );
    assert_eq!(stage.origin(), (0.0, 90.0));
    assert!(stage.is_there());
    stage.move_to(at(900.0, 900.0));
    assert_eq!(stage.origin(), (320.0, 280.0));
    assert!(stage.is_there());
}

#[test]
fn an_item_larger_than_the_layer_shows_its_top_and_its_leading_edge() {
    let mut tree = WidgetTree::new();
    let wide = tree.add(FixedSize::new().width(500.0_f32).height(350.0_f32));
    tree.add(AnchorLayer::new().item(AnchorItem::new(wide, |view| at(view.width, view.height))));
    tree.layout(LAYER);
    assert_eq!(tree.bounds(wide).origin(), Point::new(0.0, 0.0));
    tree.set_layout_direction(LayoutDirection::RightToLeft);
    tree.layout(LAYER);
    assert_eq!(tree.bounds(wide).origin(), Point::new(-100.0, 0.0));
}

#[test]
fn an_item_is_parked_once_it_has_left_a_layer_that_hides_it() {
    let mut stage = stage(
        at(200.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Hide,
    );
    assert!(stage.is_there());
    // Cut by the edge, but its middle still shows.
    stage.move_to(at(10.0, 100.0));
    assert_eq!(stage.origin(), (-30.0, 90.0));
    assert!(stage.is_there());
    stage.move_to(at(-41.0, 100.0));
    assert!(!stage.is_there());
    // Parked, not destroyed.
    stage.move_to(at(200.0, 100.0));
    assert!(stage.is_there());
    assert_eq!(stage.origin(), (160.0, 90.0));
    assert_eq!(stage.log.builds.get(), 1);
}

#[test]
fn a_hidden_item_is_parked_until_its_point_comes_back() {
    for outside in [AnchorOutside::Clamp, AnchorOutside::Hide] {
        let mut stage = stage(Anchor::Hidden, AnchorPlacement::Center, outside);
        assert!(!stage.is_there(), "hidden from the start");
        stage.move_to(at(200.0, 100.0));
        assert!(stage.is_there());
        stage.move_to(Anchor::Hidden);
        assert!(!stage.is_there());
        stage.move_to(at(f32::NAN, 100.0));
        assert!(!stage.is_there(), "a point that is not a number");
    }
}

#[test]
fn an_item_with_the_focus_stays_inside_when_its_point_leaves() {
    let mut stage = stage(
        at(200.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Hide,
    );
    stage.tree.focus(stage.tag);
    stage.move_to(at(900.0, 100.0));
    assert_eq!(stage.tree.focused(), Some(stage.tag));
    assert_eq!(stage.origin(), (320.0, 90.0));
    assert!(stage.is_there());
    // Once the focus goes, so does the item.
    stage.tree.clear_focus();
    stage.tree.layout(LAYER);
    assert!(!stage.is_there());
}

#[test]
fn an_item_with_the_focus_keeps_its_last_place_when_its_point_is_hidden() {
    for (last, kept) in [
        (at(200.0, 100.0), (160.0, 90.0)),
        // Its last point was half out: the item is held inside.
        (at(390.0, 100.0), (320.0, 90.0)),
    ] {
        let mut stage = stage(last, AnchorPlacement::Center, AnchorOutside::Hide);
        stage.tree.focus(stage.tag);
        stage.move_to(Anchor::Hidden);
        assert_eq!(stage.tree.focused(), Some(stage.tag));
        assert_eq!(stage.origin(), kept);
        assert!(stage.is_there());
    }
}

#[test]
fn an_item_under_a_pressed_pointer_is_not_taken_away() {
    let mut stage = stage(
        at(200.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Hide,
    );
    let press = Point::new(200.0, 100.0);
    stage
        .tree
        .pointer_down_button(press, PointerButton::Primary);
    // The press may give the focus too; this is about the pointer alone.
    stage.tree.clear_focus();
    stage.move_to(Anchor::Hidden);
    assert!(stage.tree.is_active(stage.tag));
    stage.tree.pointer_up_button(press, PointerButton::Primary);
    assert_eq!(stage.log.taps.get(), 1, "the click arrived");
    stage.tree.clear_focus();
    stage.tree.layout(LAYER);
    assert!(!stage.tree.is_active(stage.tag));
}

#[test]
fn a_press_on_an_item_cut_by_the_edge_does_not_move_it() {
    let mut stage = stage(
        at(-10.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Hide,
    );
    let press = Point::new(5.0, 100.0);
    stage
        .tree
        .pointer_down_button(press, PointerButton::Primary);
    stage.tree.layout(LAYER);
    assert_eq!(stage.origin(), (-50.0, 90.0));
    stage.tree.pointer_up_button(press, PointerButton::Primary);
    assert_eq!(stage.log.taps.get(), 1);
}

#[test]
fn a_press_and_a_wheel_turn_beside_the_items_reach_what_is_underneath() {
    let taps = Rc::new(Cell::new(0));
    let turns = Rc::new(Cell::new(0));
    let (tapped, turned) = (taps.clone(), turns.clone());
    let log = Rc::new(Log::default());
    let mut tree = WidgetTree::new();
    tree.add(
        ZStack::new()
            .child(
                Picture
                    .on_tap(move |_, _| tapped.set(tapped.get() + 1))
                    .on_scroll(move |_, _| {
                        turned.set(turned.get() + 1);
                        teksilo_core::event::EventResponse::Handled
                    }),
            )
            .child(AnchorLayer::new().item(AnchorItem::new(
                Tag {
                    name: "tag",
                    log: log.clone(),
                },
                |_| at(200.0, 100.0),
            ))),
    );
    tree.layout(LAYER);
    let mut press = |x: f32, y: f32| {
        let point = Point::new(x, y);
        tree.pointer_down_button(point, PointerButton::Primary);
        tree.pointer_up_button(point, PointerButton::Primary);
        tree.dispatch_event(WidgetEvent::scroll_at(
            ScrollDelta::Lines { x: 0.0, y: 1.0 },
            Modifiers::empty(),
            point,
        ));
    };
    press(50.0, 250.0);
    assert_eq!((taps.get(), turns.get(), log.taps.get()), (1, 1, 0));
    press(200.0, 100.0);
    assert_eq!((taps.get(), turns.get(), log.taps.get()), (1, 1, 1));
}

/// Fills what it is given and asks for 300 by 200 otherwise.
#[derive(Debug)]
struct Picture;

impl Widget for Picture {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(300.0, 200.0).into()
    }
}

#[test]
fn the_layer_fills_what_it_is_given_and_leaves_an_open_size_to_the_picture() {
    let build = |tree: &mut WidgetTree| {
        let picture = tree.add(Picture);
        // Wider and taller than the picture asks for: a label does not decide
        // the size either.
        let label = tree.add(FixedSize::new().width(350.0_f32).height(250.0_f32));
        let layer = tree.add(AnchorLayer::new().item(AnchorItem::new(label, |_| at(0.0, 0.0))));
        tree.add(ZStack::new().child(picture).child(layer));
        (picture, layer)
    };
    let mut tree = WidgetTree::new();
    let (picture, layer) = build(&mut tree);
    tree.layout(LAYER);
    assert_eq!(tree.bounds(layer), Rect::new(0.0, 0.0, 400.0, 300.0));
    tree.layout(SizeProposal::unspecified());
    assert_eq!(tree.bounds(layer), Rect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(tree.bounds(picture), tree.bounds(layer));
}

/// Wraps like a paragraph: 600 dp of text in lines of 16.
#[derive(Debug)]
struct Paragraph;

impl Widget for Paragraph {
    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        let width = proposal.width.unwrap_or(600.0).min(600.0);
        Size::new(width, (600.0 / width).ceil() * 16.0).into()
    }
}

#[test]
fn an_item_wider_than_the_layer_wraps_to_it() {
    let shown = Signal::new(false);
    let read = shown.clone();
    let mut tree = WidgetTree::new();
    let text = tree.add(Paragraph);
    tree.add(
        AnchorLayer::new()
            .track(&shown)
            .item(AnchorItem::new(text, move |_| {
                if read.get() {
                    at(200.0, 150.0)
                } else {
                    Anchor::Hidden
                }
            })),
    );
    tree.layout(LAYER);
    // Woken in this pass, so measured while it is still parked.
    shown.set(true);
    tree.layout(LAYER);
    assert_eq!(tree.bounds(text), Rect::new(0.0, 134.0, 400.0, 32.0));
}

#[test]
fn the_layer_clips_its_items() {
    let mut stage = stage(
        at(10.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Hide,
    );
    let frame = stage.tree.render();
    let clip = DrawCommand::SetClip(Rect::new(0.0, 0.0, 400.0, 300.0));
    assert!(frame.draw_order.contains(&clip), "{:?}", frame.draw_order);
}

#[test]
fn items_are_stacked_read_and_reached_in_the_order_they_were_added() {
    let mut tree = WidgetTree::new();
    let mut tag = |name| {
        tree.add(Tag {
            name,
            log: Rc::new(Log::default()),
        })
    };
    // The first one added stands to the right of the last one.
    let (first, second, third) = (tag("first"), tag("second"), tag("third"));
    let layer = tree.add(
        AnchorLayer::new()
            .item(AnchorItem::new(first, |_| at(220.0, 100.0)))
            .item(AnchorItem::new(second, |_| at(200.0, 100.0)))
            .item(AnchorItem::new(third, |_| at(180.0, 100.0))),
    );
    tree.layout(LAYER);
    assert_eq!(tree.hit_test(Point::new(200.0, 100.0)), Some(third));
    assert_eq!(tree.tab_stops_within(layer), [first, second, third]);
    let update = tree.sync_accessibility();
    let heard: Vec<_> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .filter(|name| ["first", "second", "third"].contains(name))
        .collect();
    assert_eq!(heard, ["first", "second", "third"]);
}

#[test]
fn the_layer_adds_no_accessibility_node() {
    let mut stage = stage(
        at(200.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Clamp,
    );
    let layer = teksilo_core::accessibility::widget_id_to_node_id(stage.layer);
    let update = stage.tree.sync_accessibility();
    assert!(update.nodes.iter().all(|(id, _)| *id != layer));
    let tag = teksilo_core::accessibility::widget_id_to_node_id(stage.tag);
    assert!(update.nodes.iter().any(|(id, _)| *id == tag));
}

/// A rebuild of the layer itself: a density switch rebuilds the roots.
#[test]
fn a_rebuilt_layer_keeps_its_items() {
    let mut stage = stage(
        at(200.0, 100.0),
        AnchorPlacement::Center,
        AnchorOutside::Clamp,
    );
    stage.tree.focus(stage.tag);
    stage.tree.arena_mark_needs_rebuild_for_testing(stage.layer);
    stage.tree.layout(LAYER);
    assert!(stage.is_there());
    assert_eq!(stage.log.builds.get(), 1);
    assert_eq!(stage.tree.focused(), Some(stage.tag));
    stage.move_to(at(220.0, 100.0));
    assert_eq!(stage.origin(), (180.0, 90.0));
}

/// A layer whose tags, named by their keys, all stand on one point, between
/// two that do not change.
struct Keyed {
    tree: WidgetTree,
    layer: WidgetId,
    keys: Signal<Vec<&'static str>>,
    log: Rc<Log>,
}

fn keyed(names: &[&'static str]) -> Keyed {
    let (keys, log) = (Signal::new(names.to_vec()), Rc::new(Log::default()));
    let tag = |name, log: &Rc<Log>| {
        let log = log.clone();
        AnchorItem::new(Tag { name, log }, |_| at(200.0, 100.0))
    };
    let (mut tree, made) = (WidgetTree::new(), log.clone());
    let layer = tree.add(
        AnchorLayer::new()
            .item(tag("under", &log))
            .items(&keys, move |name| tag(name, &made))
            .item(tag("over", &log)),
    );
    tree.layout(LAYER);
    Keyed {
        tree,
        layer,
        keys,
        log,
    }
}

impl Keyed {
    fn set(&mut self, names: &[&'static str]) {
        self.keys.set(names.to_vec());
        self.tree.layout(LAYER);
    }

    /// The tags in Tab order, which must be the order they are heard in.
    fn order(&mut self) -> Vec<String> {
        let stops = self.tree.tab_stops_within(self.layer);
        let update = self.tree.sync_accessibility();
        let node = |id: &WidgetId| teksilo_core::accessibility::widget_id_to_node_id(*id);
        let name = |id: &WidgetId| {
            let found = update.nodes.iter().find(|(n, _)| *n == node(id));
            found.and_then(|(_, n)| n.label()).unwrap().to_string()
        };
        stops.iter().map(name).collect()
    }
}

#[test]
fn items_come_and_go_with_their_keys_and_the_others_stay() {
    let mut keyed = keyed(&["a", "b", "c"]);
    assert_eq!(keyed.order(), ["under", "a", "b", "c", "over"]);
    let b = keyed.tree.tab_stops_within(keyed.layer)[2];
    keyed.tree.focus(b);
    keyed.set(&["d", "c", "b"]);
    assert_eq!(keyed.order(), ["under", "d", "c", "b", "over"]);
    assert_eq!(keyed.tree.tab_stops_within(keyed.layer)[3], b);
    assert_eq!(keyed.tree.focused(), Some(b));
    assert_eq!(keyed.log.builds.get(), 6, "six tags, each built once");
    assert_eq!(keyed.tree.tab_stops_within(keyed.layer).len(), 5);
}

#[test]
fn the_last_key_is_on_top() {
    let point = Point::new(200.0, 100.0);
    let (mut tree, keys) = (WidgetTree::new(), Signal::new(vec!["a", "b"]));
    let log = Rc::new(Log::default());
    let layer = tree.add(AnchorLayer::new().items(&keys, move |name| {
        let log = log.clone();
        AnchorItem::new(Tag { name, log }, |_| at(200.0, 100.0))
    }));
    tree.layout(LAYER);
    let [a, b] = tree.tab_stops_within(layer)[..] else {
        panic!("two tags");
    };
    assert_eq!(tree.hit_test(point), Some(b));
    keys.set(vec!["b", "a"]);
    tree.layout(LAYER);
    assert_eq!(tree.hit_test(point), Some(a));
}

#[test]
fn an_item_whose_key_goes_while_it_is_used_goes_with_it() {
    let mut keyed = keyed(&["a", "b"]);
    let b = keyed.tree.tab_stops_within(keyed.layer)[2];
    let press = Point::new(200.0, 100.0);
    keyed.tree.focus(b);
    keyed
        .tree
        .pointer_down_button(press, PointerButton::Primary);
    keyed.set(&["a"]);
    assert_eq!(keyed.order(), ["under", "a", "b", "over"], "still pressed");
    keyed.tree.pointer_up_button(press, PointerButton::Primary);
    keyed.tree.layout(LAYER);
    assert_ne!(keyed.tree.focused(), Some(b));
    assert_eq!(keyed.order(), ["under", "a", "over"]);
    keyed.tree.assert_no_leaked_pointer_state();
}

#[test]
fn fifty_changes_of_keys_leave_nothing_behind() {
    let mut keyed = keyed(&["a", "b", "c"]);
    let before = keyed.tree.widget_count();
    for _ in 0..25 {
        keyed.set(&["c", "d", "e", "f"]);
        keyed.set(&["a", "b", "c"]);
    }
    assert_eq!(keyed.tree.widget_count(), before);
}

#[test]
#[cfg_attr(debug_assertions, should_panic(expected = "a key is there twice"))]
fn a_key_that_is_there_twice_is_reported_and_counts_once() {
    let mut keyed = keyed(&["a", "b", "a"]);
    assert_eq!(keyed.order(), ["under", "a", "b", "over"]);
}
