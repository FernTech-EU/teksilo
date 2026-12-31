// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Real controls in an `AnchorLayer`: a field keeps what is being typed when
//! its point goes away, and a combo box opens its list beside itself wherever
//! its point is.

use std::time::Duration;

use teksilo_canvas::{Point, Rect, Size, SizeProposal};
use teksilo_core::WidgetId;
use teksilo_core::event::{Key, Modifiers, PointerButton};
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_core::widget_builder::WidgetBuilder;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;
use teksilo_tokens::{PointerKind, SurfaceRole};
use teksilo_widgets::primitives::{FixedSize, RectWidget, ZStack};
use teksilo_widgets::{
    Anchor, AnchorItem, AnchorLayer, AnchorOutside, Button, ComboBox, MenuItem, MenuList, TextInput,
};

const WINDOW: SizeProposal = SizeProposal {
    width: Some(800.0),
    height: Some(600.0),
};

struct Stage {
    tree: WidgetTree,
    layer: WidgetId,
    /// The control's own tab stop.
    control: WidgetId,
    point: Signal<Anchor>,
}

/// `control`, 160 by 32, over a picture, centred on `at`.
fn stage(control: impl Widget + 'static, at: Anchor, outside: AnchorOutside) -> Stage {
    let point = Signal::new(at);
    let read = point.clone();
    let mut tree = WidgetTree::new();
    let layer = tree.add(
        AnchorLayer::new().track(&point).item(
            AnchorItem::new(
                FixedSize::new()
                    .width(160.0_f32)
                    .height(32.0_f32)
                    .child(control),
                move |_: Size| read.get(),
            )
            .outside(outside),
        ),
    );
    tree.add(
        ZStack::new()
            .child(RectWidget::new().background(SurfaceRole::Sunken))
            .child(layer),
    );
    tree.layout(WINDOW);
    let control = tree.tab_stops_within(layer)[0];
    Stage {
        tree,
        layer,
        control,
        point,
    }
}

fn at(x: f32, y: f32) -> Anchor {
    Anchor::At(Point::new(x, y))
}

impl Stage {
    fn move_to(&mut self, anchor: Anchor) {
        self.point.set(anchor);
        self.tree.layout(WINDOW);
    }

    fn click(&mut self, point: Point) {
        self.tree.tap_with(PointerKind::Mouse, point);
        self.settle();
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            self.tree.request_frame();
            self.tree.tick_animations(Duration::from_millis(16));
            self.tree.layout(WINDOW);
        }
        let _ = self.tree.render();
    }

    /// The list under the control: its box, relative to the control's.
    fn list_offset(&self) -> (f32, f32) {
        let open = self.tree.active_overlays();
        assert_eq!(open.len(), 1, "one list is open");
        let list = self.tree.overlay_content_bounds(open[0]).expect("placed");
        let control = self.tree.bounds(self.control);
        (list.x - control.x, list.y - control.bottom())
    }
}

#[test]
fn a_field_keeps_its_focus_and_its_text_when_its_point_goes_away() {
    let text = Signal::new(String::new());
    for (away, outside) in [
        (Anchor::Hidden, AnchorOutside::Clamp),
        (at(5000.0, 5000.0), AnchorOutside::Hide),
    ] {
        text.set(String::new());
        let field = TextInput::new(text.clone());
        let mut stage = stage(field, at(400.0, 300.0), outside);
        stage.tree.focus(stage.control);
        stage.tree.type_text(stage.control, "12");
        stage.move_to(away);
        stage.settle();
        assert_eq!(stage.tree.focused(), Some(stage.control), "{away:?}");
        stage.tree.type_text(stage.control, "34");
        stage.settle();
        assert_eq!(text.get(), "1234", "{away:?}");
        let bounds = stage.tree.bounds(stage.control);
        let window = Rect::new(0.0, 0.0, 800.0, 600.0);
        assert!(
            window.contains(bounds.origin()) && bounds.right() <= 800.0 && bounds.bottom() <= 600.0,
            "{away:?}: {bounds:?} is in the layer"
        );

        // Left, it goes; and comes back with its text.
        stage.tree.clear_focus();
        stage.tree.layout(WINDOW);
        assert!(stage.tree.tab_stops_within(stage.layer).is_empty());
        stage.move_to(at(400.0, 300.0));
        assert_eq!(stage.tree.tab_stops_within(stage.layer), [stage.control]);
        stage.tree.focus(stage.control);
        stage.tree.type_text(stage.control, "5");
        stage.settle();
        assert!(text.get().contains("1234"), "{away:?}: {}", text.get());
    }
}

#[test]
fn a_field_keeps_its_caret_while_the_items_around_it_come_and_go() {
    let texts: Vec<_> = (0..4).map(|_| Signal::new(String::new())).collect();
    let keys = Signal::new(vec![0, 1, 2]);
    let (mut tree, fields) = (WidgetTree::new(), texts.clone());
    let layer = tree.add(AnchorLayer::new().items(&keys, move |&key: &usize| {
        AnchorItem::new(TextInput::new(fields[key].clone()), move |_| {
            at(400.0, 100.0 + 100.0 * key as f32)
        })
    }));
    tree.layout(WINDOW);
    let field = tree.tab_stops_within(layer)[1];
    tree.focus(field);
    tree.type_text(field, "ac");
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    for (now, place) in [
        (vec![0, 1, 2, 3], 1),
        (vec![3, 2, 1, 0], 2),
        (vec![1, 3], 0),
    ] {
        keys.set(now);
        tree.layout(WINDOW);
        assert_eq!(tree.tab_stops_within(layer)[place], field);
        assert_eq!(tree.focused(), Some(field));
    }
    tree.type_text(field, "b");
    tree.layout(WINDOW);
    assert_eq!(texts[1].get(), "abc");
}

fn combo(anchor: Anchor) -> Stage {
    let choice = Signal::new(Some("One".to_string()));
    let combo = ComboBox::new(["One", "Two", "Three"], choice);
    stage(combo, anchor, AnchorOutside::Hide)
}

#[test]
fn a_combo_box_opens_its_list_under_itself_and_the_list_follows_it() {
    let mut offsets = Vec::new();
    for anchor in [at(120.0, 60.0), at(500.0, 200.0)] {
        let mut stage = combo(anchor);
        stage.click(stage.tree.bounds(stage.control).center());
        offsets.push(stage.list_offset());
        stage.move_to(at(300.0, 150.0));
        offsets.push(stage.list_offset());
    }
    let (x, y) = offsets[0];
    assert!(
        x.abs() < 1.0 && (0.0..12.0).contains(&y),
        "just under the box: {offsets:?}"
    );
    assert!(
        offsets.iter().all(|offset| *offset == offsets[0]),
        "{offsets:?}"
    );
}

/// The box keeps the focus while its list is open, so it stays.
#[test]
fn a_combo_box_whose_list_is_open_is_not_taken_away() {
    let mut stage = combo(at(400.0, 300.0));
    stage.click(stage.tree.bounds(stage.control).center());
    stage.move_to(Anchor::Hidden);
    assert!(stage.tree.is_active(stage.control));
    assert_eq!(stage.tree.active_overlays().len(), 1);
}

/// A context menu takes the focus from the item it was opened on, and the item
/// stays under it until it closes.
#[test]
fn an_item_whose_menu_is_open_is_not_taken_away() {
    for (away, outside) in [
        (Anchor::Hidden, AnchorOutside::Clamp),
        (at(5000.0, 5000.0), AnchorOutside::Hide),
    ] {
        let button = Button::new(lit!("Item")).context_menu(|_, _| {
            Some(Box::new(
                MenuList::new().item(MenuItem::new(lit!("Remove")).on_activate_fn(|_| {})),
            ) as Box<dyn Widget>)
        });
        let mut stage = stage(button, at(400.0, 300.0), outside);
        let middle = stage.tree.bounds(stage.control).center();
        stage
            .tree
            .pointer_down_button(middle, PointerButton::Secondary);
        stage
            .tree
            .pointer_up_button(middle, PointerButton::Secondary);
        stage.settle();
        assert_eq!(stage.tree.active_overlays().len(), 1, "the menu is open");
        assert_ne!(stage.tree.focused(), Some(stage.control));

        stage.move_to(away);
        assert!(stage.tree.is_active(stage.control), "{away:?}");

        stage.tree.press_key(Key::Escape, Modifiers::NONE);
        stage.settle();
        stage.tree.clear_focus();
        stage.settle();
        assert!(stage.tree.active_overlays().is_empty());
        assert!(!stage.tree.is_active(stage.control), "{away:?}");
    }
}
