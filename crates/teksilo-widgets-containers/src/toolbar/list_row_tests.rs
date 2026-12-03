// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A `ListView` whose rows hold a `Toolbar`: the row's gate on the toolbar's
//! Tab stops.

use std::cell::RefCell;
use std::rc::Rc;

use crate::list_view::ListView;
use teksilo_canvas::SizeProposal;
use teksilo_core::event::{Key, Modifiers};
use teksilo_core::signal::Signal;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_data::ListModel;
use teksilo_widgets_collections::RowKeyboard;

/// Three rows, each a field and a two-item toolbar (a roving group: its
/// current item carries its own Tab-stop prop), above a button.
fn toolbar_rows() -> (
    WidgetTree,
    WidgetId,
    WidgetId,
    Rc<RefCell<Vec<(usize, WidgetId)>>>,
    SizeProposal,
) {
    use crate::{
        primitives::IconWidget,
        toolbar::{Toolbar, ToolbarAction},
    };
    let model = ListModel::from_vec((0..3usize).collect());
    let names: Vec<Signal<String>> = (0..3).map(|_| Signal::new(String::new())).collect();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let list = ListView::new(model, move |_i, item, _selected| {
        Box::new(
            crate::primitives::HStack::new()
                .child(crate::text_input::TextInput::new(names[*item].clone()))
                .child(
                    Toolbar::new()
                        .action(ToolbarAction::new(teksilo_i18n::lit!("One"), || {
                            IconWidget::checkmark(16.0)
                        }))
                        .action(ToolbarAction::new(teksilo_i18n::lit!("Two"), || {
                            IconWidget::checkmark(16.0)
                        })),
                ),
        )
    })
    .item_height(40.0)
    .row_keyboard(RowKeyboard::Actions);
    let rows = list.realized_row_ids();
    let lv = tree.add(list);
    let after = tree.add(crate::button::Button::new(teksilo_i18n::lit!("After")));
    let _root = tree.add(
        crate::primitives::VStack::new()
            .child(crate::primitives::FixedSize::new().height(200.0).child(lv))
            .child(after),
    );
    let p = SizeProposal::exact(600.0, 300.0);
    tree.layout(p);
    tree.focus(lv);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.layout(p);
    (tree, lv, after, rows, p)
}

#[test]
fn a_roving_toolbar_in_a_row_is_a_tab_stop_only_while_the_row_is_entered() {
    // The toolbar's current item carries its own Tab-stop prop, nearer than
    // anything the row could set: only the row's gate keeps it out.
    let (mut tree, lv, _after, rows, p) = toolbar_rows();
    let row = rows.borrow()[0].1;
    let toolbar = |tree: &WidgetTree| tree.children(tree.children(row)[0])[1];
    // (the toolbar's stops as the list's traversal sees them, the row's, the
    // list's). `tab_stops_within(toolbar)` alone would start below the gate.
    let stops = |tree: &WidgetTree| {
        let in_list = tree.tab_stops_within(lv);
        let own = tree.tab_stops_within(toolbar(tree));
        (
            in_list.iter().filter(|id| own.contains(id)).count(),
            tree.tab_stops_within(row).len(),
            in_list.len(),
        )
    };
    assert_eq!(stops(&tree), (0, 0, 1), "before: the list is one Tab stop");

    tree.press_key(Key::F2, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(
        stops(&tree),
        (1, 2, 3),
        "entered: the field and the toolbar"
    );

    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(p);
    let first = tree.focused();
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    tree.layout(p);
    assert_ne!(tree.focused(), first, "the toolbar's arrow moved its item");
    assert_eq!(stops(&tree), (1, 2, 3), "still one stop for the toolbar");

    tree.press_key(Key::Escape, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(tree.focused(), Some(lv));
    assert_eq!(
        stops(&tree),
        (0, 0, 1),
        "after: the list is one Tab stop again"
    );
}

#[test]
fn tab_leaves_a_list_whose_rows_hold_a_toolbar() {
    let (mut tree, lv, after, _rows, p) = toolbar_rows();
    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(tree.focused(), Some(after), "Tab from the list leaves it");

    tree.focus(lv);
    tree.layout(p);
    tree.press_key(Key::F2, Modifiers::NONE);
    tree.layout(p);
    tree.press_key(Key::Escape, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(tree.focused(), Some(lv));
    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(
        tree.focused(),
        Some(after),
        "and still after a visit to a row"
    );
}
