// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A `ColorSwatch` in a `Button` slot.

use crate::button::Button;
use teksilo_canvas::SizeProposal;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;

#[test]
fn hidden_slot_marks_swatch_node_as_at_hidden() {
    // ColorSwatch declares `Role::ColorWell`. Dropped raw into a
    // Button slot it would appear as a redundant ColorWell child
    // under the Button's node. `.access_hidden(true)` is the
    // documented escape hatch — confirm the swatch's AT node
    // carries the hidden flag (AT readers skip nodes flagged
    // hidden, even though the node still exists in the tree).
    use crate::color_picker::ColorSwatch;
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_core::accesskit::Role;
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_tokens::Color;
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        Button::new(lit!("Pick"))
            .leading(ColorSwatch::new(Color::RED).access_hidden(true))
            .on_activate_fn(|_| {}),
    );
    tree.layout(SizeProposal::exact(300.0, 80.0));
    let target = widget_id_to_node_id(id);
    let update = tree.sync_accessibility();
    let (_, btn_node) = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == target)
        .expect("button node");
    assert_eq!(btn_node.role(), Role::Button);
    let color_well_visible = update
        .nodes
        .iter()
        .any(|(_, n)| n.role() == Role::ColorWell && !n.is_hidden());
    assert!(
        !color_well_visible,
        "hidden swatch should not emit a non-hidden ColorWell node",
    );
}
