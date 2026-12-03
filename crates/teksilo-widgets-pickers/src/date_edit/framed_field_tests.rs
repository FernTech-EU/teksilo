// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The composites that frame a `TextInputField` (the date, time and colour
//! editors among them), checked together.

use crate::text_input::TextInput;
use teksilo_canvas::SizeProposal;
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_core::widget_tree::WidgetTree;

/// Every `TextInputField` under `root`, by type name.
fn text_fields(
    tree: &WidgetTree,
    root: teksilo_core::widget_id::WidgetId,
) -> Vec<teksilo_core::widget_id::WidgetId> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if tree
            .widget_type_name(id)
            .is_some_and(|n| n.ends_with("TextInputField"))
        {
            found.push(id);
        }
        stack.extend(tree.children(id).iter().copied());
    }
    found
}

/// Each composite that frames a `TextInputField` in the 4 dp vertical padding
/// hands that padding to the field: a mouse press above or below the line
/// resolves to the field, which then takes it as a press on the line.
#[test]
fn every_framed_field_claims_the_padding_around_its_line() {
    use crate::{
        date_edit::DateEdit, date_range_edit::DateRangeEdit, date_time_edit::DateTimeEdit,
        file_picker_field::FilePickerField, hex_color_input::HexColorInput,
        password_field::PasswordField, search_field::SearchField, spin_box::SpinBox,
        time_edit::TimeEdit,
    };
    use teksilo_canvas::Point;

    fn check(name: &str, widget: impl Widget + 'static) {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let root = tree.add(widget);
        tree.layout(SizeProposal::exact(400.0, 60.0));
        let _ = tree.render();
        let fields = text_fields(&tree, root);
        assert!(!fields.is_empty(), "{name}: no text field was built");
        for field in fields {
            let b = tree.bounds(field);
            for (label, y) in [("above", b.y - 2.0), ("below", b.y + b.height + 2.0)] {
                let at = Point::new(b.x + b.width / 2.0, y);
                assert_eq!(
                    tree.hit_test(at),
                    Some(field),
                    "{name}: a press {label} the line does not reach the field"
                );
            }
        }
    }

    check("TextInput", TextInput::new(Signal::new("abc".to_string())));
    check(
        "SearchField",
        SearchField::new(Signal::new("abc".to_string())),
    );
    check(
        "FilePickerField",
        FilePickerField::new(Signal::new("abc".to_string())),
    );
    check(
        "PasswordField",
        PasswordField::new(Signal::new("abc".to_string())),
    );
    check("SpinBox", SpinBox::new(Signal::new(5_i32), 0, 10));
    check("DateEdit", DateEdit::new(Signal::new(None)));
    check("TimeEdit", TimeEdit::new(Signal::new(None)));
    check("DateRangeEdit", DateRangeEdit::new(Signal::new(None)));
    check("DateTimeEdit", DateTimeEdit::new(Signal::new(None)));
    check(
        "HexColorInput",
        HexColorInput::new(Signal::new(teksilo_tokens::Color::from_rgb(0.1, 0.2, 0.3))),
    );
}
