// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A `DeadZone` around an `IconButton` inside a draggable ancestor.

use crate::icon_button::IconButton;
use crate::primitives::{DeadZone, IconWidget};
use std::cell::Cell;
use std::rc::Rc;
use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
use teksilo_core::widget_builder::WidgetBuilder;
use teksilo_core::widget_tree::WidgetTree;

#[test]
fn dead_zone_blocks_ancestor_drag_but_lets_the_button_click() {
    // A draggable ancestor with a DeadZone-wrapped button inside it: a
    // jittery press on the button activates it WITHOUT starting the
    // ancestor's drag.
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let dragged = Rc::new(Cell::new(false));
    let clicked = Rc::new(Cell::new(false));
    let d = dragged.clone();
    let c = clicked.clone();
    let button =
        tree.add(IconButton::new(IconWidget::checkmark(16.0)).on_activate_fn(move |_| c.set(true)));
    let dead = tree.add(DeadZone::new().child(button));
    let ancestor = tree.add(crate::primitives::HStack::new().child(dead).on_drag(
        move |phase, _ctx| {
            if let teksilo_core::gesture::DragPhase::Started { .. } = phase {
                d.set(true);
            }
        },
    ));
    tree.layout(SizeProposal::exact(120.0, 60.0));

    let b = tree.bounds(button);
    let (cx, cy) = (b.x + b.width / 2.0, b.y + b.height / 2.0);
    // Clean click activates the button.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(cx, cy),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(cx, cy),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert!(
        clicked.get(),
        "the button inside the dead zone still activates"
    );

    // A jittery press (down + several small moves + up) must NOT drag the
    // ancestor.
    tree.pointer_down_button(Point::new(cx, cy), PointerButton::Primary);
    for i in 1..=10 {
        tree.pointer_move(Point::new(cx + (i as f32) * 3.0, cy + 1.0));
    }
    tree.pointer_up_button(Point::new(cx + 30.0, cy + 1.0), PointerButton::Primary);
    assert!(
        !dragged.get(),
        "a jittery press on the dead-zone button must not start the ancestor drag"
    );
    let _ = ancestor;
}
