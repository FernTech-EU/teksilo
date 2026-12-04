// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! An edit outlives the field's own context menu.
//!
//! An application that renames a row in place ends the edit when the field
//! commits (`on_commit_fn`) or loses focus (`on_blur_fn`). The field's menu
//! (Cut, Copy, Paste, Select all) takes focus while it is open, and that loss
//! used to commit and end the edit before a row could be chosen. Focus is only
//! lent to that menu now: Escape and a row hand it back with the edit alive,
//! and a move from the menu to anywhere else still ends the edit, as a click
//! elsewhere or Tab always has.

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::accesskit::Role;
use teksilo_core::event::{Key, Modifiers, PointerButton};
use teksilo_core::signal::Signal;
use teksilo_core::widget_builder::WidgetBuilder;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_platform::clipboard::{ClipboardHandle, MemoryClipboard};
use teksilo_tokens::PointerKind;

use super::TextInput;
use teksilo_widgets_testkit::heard_test::Listener;

/// Which other Tab stops the window holds besides the field.
#[derive(Clone, Copy, PartialEq)]
enum Stops {
    /// A control before the field and one after it, then a toolbar button
    /// that takes no focus from a click.
    Around,
    /// The field alone.
    FieldOnly,
}

struct Edit {
    tree: WidgetTree,
    text: Signal<String>,
    clipboard: ClipboardHandle,
    reader: Listener,
    field: WidgetId,
    before: Option<WidgetId>,
    other: Option<WidgetId>,
    tool: Option<WidgetId>,
    enabled: Signal<bool>,
    commits: Rc<Cell<u32>>,
    blurs: Rc<Cell<u32>>,
}

impl Edit {
    /// A focused `TextInput` holding "draft", the caret at its end, counting
    /// its commits and blurs, between two other focusable controls, with a
    /// clipboard for the menu's Paste.
    fn start() -> Self {
        Self::with(Stops::Around)
    }

    fn with(stops: Stops) -> Self {
        let text = Signal::new("draft".to_string());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let clipboard = ClipboardHandle::new(MemoryClipboard::new());
        let mut registry: std::collections::HashMap<std::any::TypeId, Box<dyn std::any::Any>> =
            std::collections::HashMap::new();
        registry.insert(
            std::any::TypeId::of::<ClipboardHandle>(),
            Box::new(clipboard.clone()),
        );
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(registry),
        ));
        let (commits, blurs) = (Rc::new(Cell::new(0u32)), Rc::new(Cell::new(0u32)));
        let enabled = Signal::new(true);
        let input = TextInput::new(text.clone())
            .enabled(enabled.clone())
            .on_commit_fn({
                let commits = commits.clone();
                move |_| commits.set(commits.get() + 1)
            })
            .on_blur_fn({
                let blurs = blurs.clone();
                move |_| blurs.set(blurs.get() + 1)
            });
        let field_slot = input.field_id();
        let input = tree.add(input);
        let control = |tree: &mut WidgetTree| {
            tree.add(
                crate::primitives::FixedSize::new()
                    .width(80.0)
                    .height(30.0)
                    .child(crate::primitives::RectWidget::new().focusable(true)),
            )
        };
        let mut column = crate::primitives::VStack::new().spacing(40.0);
        let (mut before, mut other, mut tool) = (None, None, None);
        if stops == Stops::Around {
            let b = control(&mut tree);
            let o = control(&mut tree);
            let t = tree.add(
                crate::button::Button::new(teksilo_i18n::lit!("tool"))
                    .on_activate_fn(|_| {})
                    .focus_on_click(false),
            );
            column = column.child(b).child(input).child(o).child(t);
            before = Some(b);
            other = Some(o);
            tool = Some(t);
        } else {
            column = column.child(input);
        }
        tree.add(column);
        tree.layout(SizeProposal::exact(400.0, 300.0));
        let _ = tree.render();
        let field = field_slot.get().expect("the field is mounted");
        let focusable = |tree: &WidgetTree, id: Option<WidgetId>| {
            id.map(|id| {
                tree.first_focusable_descendant(id)
                    .expect("the control is focusable")
            })
        };
        let before = focusable(&tree, before);
        let other = focusable(&tree, other);
        tree.focus(field);
        tree.press_key(Key::End, Modifiers::NONE);
        let reader = Listener::attach(&mut tree);
        let mut this = Self {
            tree,
            text,
            clipboard,
            reader,
            field,
            before,
            other,
            tool,
            enabled,
            commits,
            blurs,
        };
        this.settle();
        this
    }

    /// The control after the field.
    fn other(&self) -> WidgetId {
        self.other
            .expect("this layout has a control after the field")
    }

    fn settle(&mut self) {
        self.tree.layout(SizeProposal::exact(400.0, 300.0));
        let _ = self.tree.render();
        self.tree.layout(SizeProposal::exact(400.0, 300.0));
        let _ = self.reader.heard(&mut self.tree);
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.tree.press_key(key, modifiers);
        self.settle();
    }

    fn centre(&self, id: WidgetId) -> Point {
        let b = self.tree.bounds(id);
        Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
    }

    fn right_click_field(&mut self) {
        let at = self.centre(self.field);
        self.tree.pointer_down_button(at, PointerButton::Secondary);
        self.tree.pointer_up_button(at, PointerButton::Secondary);
        self.settle();
    }

    fn menu_is_open(&self) -> bool {
        self.reader.finds(Role::MenuItem, "Paste")
    }

    /// Neither committed nor blurred, and the field has focus or its menu has.
    fn assert_alive(&self, when: &str) {
        assert_eq!(self.commits.get(), 0, "{when}: the edit was committed");
        assert_eq!(self.blurs.get(), 0, "{when}: the app was told of a blur");
    }
}

#[test]
fn the_menu_key_keeps_the_edit() {
    for (key, modifiers) in [
        (Key::ContextMenu, Modifiers::NONE),
        (Key::F10, Modifiers::SHIFT),
    ] {
        let mut e = Edit::start();
        e.press(key, modifiers);
        assert!(e.menu_is_open(), "{key:?} opens the field's menu");
        assert_ne!(e.tree.focused(), Some(e.field), "the menu has the keyboard");
        e.assert_alive(&format!("{key:?} opened the menu"));
    }
}

#[test]
fn a_right_click_keeps_the_edit() {
    let mut e = Edit::start();
    e.right_click_field();
    assert!(e.menu_is_open(), "a right-click opens the field's menu");
    e.assert_alive("a right-click opened the menu");
}

#[test]
fn escape_gives_the_field_back_with_the_edit_alive() {
    let mut e = Edit::start();
    e.press(Key::ContextMenu, Modifiers::NONE);
    e.press(Key::Escape, Modifiers::NONE);
    assert!(!e.menu_is_open(), "Escape closes the menu");
    assert_eq!(
        e.tree.focused(),
        Some(e.field),
        "focus is back in the field"
    );
    e.assert_alive("Escape closed the menu");

    e.tree.type_text(e.field, "s");
    e.settle();
    assert_eq!(e.text.get(), "drafts", "typing carries on in the field");
    e.tree.focus(e.other());
    e.settle();
    assert_eq!(
        (e.commits.get(), e.blurs.get()),
        (1, 1),
        "leaving the field afterwards ends the edit once"
    );
}

#[test]
fn a_row_of_the_menu_runs_and_the_edit_goes_on() {
    let mut e = Edit::start();
    e.clipboard
        .set_text("ed")
        .expect("the memory clipboard takes text");
    e.right_click_field();
    let paste = e
        .reader
        .widget(Role::MenuItem, "Paste")
        .expect("the menu offers Paste");
    e.tree.click(paste);
    e.settle();
    assert!(!e.menu_is_open(), "the row closes the menu");
    assert_eq!(e.text.get(), "drafted", "the row pasted into the field");
    assert_eq!(
        e.tree.focused(),
        Some(e.field),
        "focus is back in the field"
    );
    e.assert_alive("a row of the menu ran");

    e.press(Key::Tab, Modifiers::NONE);
    assert_eq!(
        (e.commits.get(), e.blurs.get()),
        (1, 1),
        "Tab from the field ends the edit once"
    );
}

/// Tab from the menu goes where Tab from the field goes, the stop after it,
/// and Shift+Tab the stop before it; either ends the edit once.
#[test]
fn tab_from_the_menu_steps_on_from_the_field_and_ends_the_edit() {
    for (modifiers, expected) in [(Modifiers::NONE, "after"), (Modifiers::SHIFT, "before")] {
        let mut e = Edit::start();
        e.press(Key::ContextMenu, Modifiers::NONE);
        e.assert_alive("the menu key opened the menu");
        e.press(Key::Tab, modifiers);
        assert!(!e.menu_is_open(), "Tab leaves no menu behind");
        let target = if expected == "after" {
            e.other
        } else {
            e.before
        };
        assert_eq!(
            e.tree.focused(),
            target,
            "Tab ({modifiers:?}) from the menu lands on the stop {expected} the field"
        );
        assert_eq!(
            (e.commits.get(), e.blurs.get()),
            (1, 1),
            "focus leaving the menu for another control ends the edit once"
        );
    }
}

/// In a window whose only stop is the field, Tab from the field's menu hands
/// the field back, as Escape does: the edit goes on, and the text is not
/// selected as on an arrival by Tab.
#[test]
fn tab_from_the_menu_of_the_only_field_gives_it_back() {
    let mut e = Edit::with(Stops::FieldOnly);
    e.press(Key::ContextMenu, Modifiers::NONE);
    e.assert_alive("the menu key opened the menu");
    e.press(Key::Tab, Modifiers::NONE);
    assert!(!e.menu_is_open(), "Tab leaves no menu behind");
    assert_eq!(
        e.tree.focused(),
        Some(e.field),
        "focus is back in the field"
    );
    e.assert_alive("Tab gave the field back");
    e.tree.type_text(e.field, "s");
    e.settle();
    assert_eq!(
        e.text.get(),
        "drafts",
        "the next key goes in at the caret: the text was not selected"
    );
}

#[test]
fn a_click_on_another_control_with_the_menu_open_ends_the_edit() {
    let mut e = Edit::start();
    e.right_click_field();
    e.assert_alive("a right-click opened the menu");
    let at = e.centre(e.other());
    e.tree.tap_with(PointerKind::Mouse, at);
    e.settle();
    assert!(!e.menu_is_open(), "the click closes the menu");
    assert_eq!(
        e.tree.focused(),
        Some(e.other()),
        "the click focuses its control"
    );
    assert_eq!(
        (e.commits.get(), e.blurs.get()),
        (1, 1),
        "the click ends the edit once"
    );
}

/// A click outside the menu on empty space closes it and gives the field
/// back, as a click on empty space never takes focus.
#[test]
fn a_click_on_empty_space_with_the_menu_open_keeps_the_edit() {
    let mut e = Edit::start();
    e.right_click_field();
    e.tree
        .tap_with(PointerKind::Mouse, Point::new(390.0, 290.0));
    e.settle();
    assert!(!e.menu_is_open(), "the click closes the menu");
    assert_eq!(
        e.tree.focused(),
        Some(e.field),
        "focus is back in the field"
    );
    e.assert_alive("a click on empty space closed the menu");
}

#[test]
fn focus_moved_away_by_the_app_with_the_menu_open_ends_the_edit() {
    let mut e = Edit::start();
    e.press(Key::ContextMenu, Modifiers::NONE);
    e.assert_alive("the menu key opened the menu");
    e.tree.focus(e.other());
    e.settle();
    assert!(!e.menu_is_open(), "the menu follows focus out");
    assert_eq!(e.tree.focused(), Some(e.other()));
    assert_eq!((e.commits.get(), e.blurs.get()), (1, 1));
}

/// A field disabled while its menu is open cannot be given focus back, and
/// still ends its edit once when the menu closes.
#[test]
fn a_field_disabled_with_its_menu_open_ends_the_edit() {
    let mut e = Edit::start();
    e.press(Key::ContextMenu, Modifiers::NONE);
    e.assert_alive("the menu key opened the menu");
    e.enabled.set(false);
    e.settle();
    e.press(Key::Escape, Modifiers::NONE);
    assert!(!e.menu_is_open(), "Escape closes the menu");
    assert_ne!(
        e.tree.focused(),
        Some(e.field),
        "a disabled field takes no focus"
    );
    assert_eq!(
        (e.commits.get(), e.blurs.get()),
        (1, 1),
        "the disabled field still ends its edit once"
    );
}

/// A commit made for a click on a control that takes no focus is not made
/// again when focus leaves through the field's menu with nothing typed since.
#[test]
fn leaving_through_the_menu_commits_nothing_twice() {
    let mut e = Edit::start();
    let tool = e.tool.expect("this layout has a toolbar button");
    let at = e.centre(tool);
    e.tree.tap_with(PointerKind::Mouse, at);
    e.settle();
    assert_eq!(e.tree.focused(), Some(e.field), "the click takes no focus");
    assert_eq!(e.commits.get(), 1, "precondition: the field committed");
    e.press(Key::ContextMenu, Modifiers::NONE);
    e.tree.focus(e.other());
    e.settle();
    assert_eq!(
        (e.commits.get(), e.blurs.get()),
        (1, 1),
        "the same text was committed twice"
    );
}

#[test]
fn a_real_blur_still_ends_the_edit() {
    let mut e = Edit::start();
    e.tree.focus(e.other());
    e.settle();
    assert_eq!((e.commits.get(), e.blurs.get()), (1, 1));
}
