// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The "Slot convention" example of `IconButton`'s documentation, compiled
//! against the real `TextInput`.
//!
//! That example lives in `crates/teksilo-widgets-controls/src/icon_button.rs`,
//! a crate below this one, so its doctest can only compile against a hidden
//! stand-in for `TextInput`. This test is its twin: the same code, with the
//! real `TextInput` and `IconButton`, so a change to `TextInput::new` or
//! `TextInput::trailing_slot` that the page would no longer match fails here.
//! Change the two together.

use teksilo_canvas::SizeProposal;
use teksilo_core::Intent;
use teksilo_core::signal::Signal;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_widgets_base::primitives::HStack;
use teksilo_widgets_controls::icon_button::IconButton;
use teksilo_widgets_fields::text_input::TextInput;

#[test]
fn the_documented_slot_example_builds_and_lays_out() {
    let value = Signal::new(String::new());
    // The example, line for line (and as the page formats it).
    #[rustfmt::skip]
    let _w = TextInput::new(value)
        .trailing_slot(HStack::new().spacing(0.0)
            .child(IconButton::clear().embedded().on_activate_fn(|ctx| ctx.send_intent(Intent::new("app.clear"))))
            .child(IconButton::browse().embedded().on_activate_fn(|ctx| ctx.send_intent(Intent::new("app.browse"))))
        );

    let mut tree = WidgetTree::new();
    let field = tree.add(_w);
    tree.layout(SizeProposal::exact(320.0, 60.0));
    let bounds = tree.bounds(field);
    assert!(
        bounds.width > 0.0 && bounds.height > 0.0,
        "the field with its two slot buttons lays out: {bounds:?}"
    );
}
