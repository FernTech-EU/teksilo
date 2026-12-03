// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A `GroupHeader` as a section caption inside a `MenuList`.

use crate::group_header::GroupHeader;
use crate::menu_item::MenuItem;
use crate::menu_list::MenuList;
use std::cell::Cell as StdCell;
use std::rc::Rc as StdRc;
use teksilo_canvas::SizeProposal;
use teksilo_core::event::{Key, Modifiers};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;

fn light_tree() -> WidgetTree {
    WidgetTree::new().with_theme(teksilo_core::presets::intui::light())
}

#[test]
fn header_does_not_interfere_with_navigation() {
    let fired = StdRc::new(StdCell::new(None));
    let mut tree = light_tree();
    let menu_id = {
        let mut menu = MenuList::new();
        for (i, label) in ["Save", "Open", "Quit"].iter().enumerate() {
            let fired_for_this = fired.clone();
            menu = menu.item(
                MenuItem::new(lit!(*label)).on_activate_fn(move |_| fired_for_this.set(Some(i))),
            );
            if i == 0 {
                // A non-navigable section caption between item 0 and item 1.
                menu = menu.header(GroupHeader::new(lit!("Recent")));
            }
        }
        tree.add(menu)
    };
    tree.layout(SizeProposal::with_width(300.0));
    tree.focus(menu_id);
    // Type-ahead resolves "Open" at item index 1 — the header occupies no
    // slot in the item/label index space, exactly like a separator.
    tree.press_key(Key::O, Modifiers::NONE);
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert_eq!(fired.get(), Some(1));
}
