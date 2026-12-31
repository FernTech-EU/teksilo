// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The primary selection in a field: what the user selects is given to it,
//! and a middle click pastes it, on a platform that has one.

use std::rc::Rc;

use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_platform::clipboard::{ClipboardHandle, MemoryClipboard};
use teksilo_text::CursorAffinity;

use super::state::SharedState;
use super::{EchoMode, TextInputField};

fn viewport() -> SizeProposal {
    SizeProposal::exact(400.0, 100.0)
}

struct Field {
    tree: WidgetTree,
    state: SharedState,
    text: Signal<String>,
    clipboard: ClipboardHandle,
}

impl Field {
    fn new(text: &str, make: impl FnOnce(TextInputField) -> TextInputField) -> Self {
        Self::on(MemoryClipboard::with_primary_selection(), text, make)
    }

    fn on(
        clipboard: MemoryClipboard,
        text: &str,
        make: impl FnOnce(TextInputField) -> TextInputField,
    ) -> Self {
        let text = Signal::new(text.to_string());
        let field = make(TextInputField::new(text.clone()));
        let state_slot = field.state_slot.clone();
        let clipboard = ClipboardHandle::new(clipboard);
        let mut registry: std::collections::HashMap<std::any::TypeId, Box<dyn std::any::Any>> =
            std::collections::HashMap::new();
        registry.insert(
            std::any::TypeId::of::<ClipboardHandle>(),
            Box::new(clipboard.clone()),
        );
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(registry),
        ));
        let root = tree.add(field);
        tree.layout(viewport());
        let _ = tree.render();
        let focusable = tree
            .first_focusable_descendant(root)
            .expect("the field is focusable");
        tree.focus(focusable);
        tree.layout(viewport());
        let _ = tree.render();
        let state = state_slot.borrow().clone().expect("the field was built");
        Self {
            tree,
            state,
            text,
            clipboard,
        }
    }

    /// The window point of the caret boundary before character `offset`.
    fn at(&self, offset: usize) -> Point {
        let st = self.state.borrow();
        Point::new(
            st.viewport_origin.x + st.engine.caret_rect(offset, CursorAffinity::Downstream)[0]
                - st.scroll_x,
            st.viewport_origin.y + 4.0,
        )
    }

    fn drag(&mut self, from: usize, to: usize) {
        let (from, to) = (self.at(from), self.at(to));
        self.tree.pointer_down_button(from, PointerButton::Primary);
        self.tree.dispatch_event(WidgetEvent::pointer_move(to));
        self.tree.pointer_up_button(to, PointerButton::Primary);
    }

    fn middle_click(&mut self, offset: usize) {
        let at = self.at(offset);
        self.tree.pointer_down_button(at, PointerButton::Middle);
        self.tree.pointer_up_button(at, PointerButton::Middle);
        self.tree.layout(viewport());
        let _ = self.tree.render();
    }

    fn primary(&self) -> String {
        self.clipboard.get_primary_text().unwrap_or_default()
    }
}

#[test]
fn a_drag_gives_what_it_selected_to_the_primary_selection_on_release() {
    let mut f = Field::new("hello world", |f| f);
    f.clipboard.set_text("copied").unwrap();
    f.drag(6, 11);
    assert_eq!(f.primary(), "world");
    assert_eq!(
        f.clipboard.get_text().unwrap(),
        "copied",
        "the clipboard is not the primary selection"
    );
}

#[test]
fn a_double_click_gives_the_word() {
    let mut f = Field::new("hello world", |f| f);
    let at = f.at(8);
    for _ in 0..2 {
        f.tree.pointer_down_button(at, PointerButton::Primary);
        f.tree.pointer_up_button(at, PointerButton::Primary);
    }
    assert_eq!(f.primary(), "world");
}

#[test]
fn a_selecting_key_gives_the_selection_and_a_plain_one_leaves_it() {
    let mut f = Field::new("hello", |f| f);
    f.tree.press_key(Key::Home, Modifiers::NONE);
    f.tree.press_key(Key::ArrowRight, Modifiers::SHIFT);
    f.tree.press_key(Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(f.primary(), "he");
    // The selection collapses; what was selected stays the primary selection.
    f.tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(f.primary(), "he");
}

#[test]
fn select_all_gives_the_whole_text() {
    let mut f = Field::new("hello", |f| f);
    f.tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(f.primary(), "hello");
}

#[test]
fn a_middle_click_pastes_the_primary_selection_where_it_lands() {
    let mut f = Field::new("hello world", |f| f);
    f.clipboard.set_text("copied").unwrap();
    f.clipboard.set_primary_text("big ").unwrap();
    f.middle_click(6);
    assert_eq!(f.text.get(), "hello big world");
    assert_eq!(f.state.borrow().cursor.position(), 10);
}

#[test]
fn a_desktop_that_switched_the_middle_click_paste_off_still_gets_the_selection() {
    // GNOME's `gtk-enable-primary-paste`, off: no paste, and the click is
    // not taken; what is selected is the primary selection all the same.
    let mut f = Field::new("hello world", |f| f);
    f.clipboard.set_middle_click_paste(false);
    f.clipboard.set_primary_text("big ").unwrap();
    f.middle_click(6);
    assert_eq!(f.text.get(), "hello world");
    f.drag(0, 5);
    assert_eq!(f.primary(), "hello");
    // The user switches it back on.
    f.clipboard.set_middle_click_paste(true);
    f.middle_click(11);
    assert_eq!(f.text.get(), "hello worldhello");
}

#[test]
fn a_middle_click_pastes_only_what_a_single_line_keeps() {
    let mut f = Field::new("", |f| f);
    f.clipboard.set_primary_text("one\ntwo\t!").unwrap();
    f.middle_click(0);
    assert_eq!(f.text.get(), "onetwo!");
}

#[test]
fn a_read_only_field_takes_no_middle_click_paste_and_still_gives_its_selection() {
    let mut f = Field::new("hello world", |f| f.read_only(true));
    f.clipboard.set_primary_text("big ").unwrap();
    f.middle_click(6);
    assert_eq!(f.text.get(), "hello world");
    f.drag(0, 5);
    assert_eq!(f.primary(), "hello");
}

#[test]
fn a_masked_password_never_reaches_the_primary_selection() {
    let mut f = Field::new("secret", |f| f.secure(EchoMode::Masked));
    f.clipboard.set_primary_text("before").unwrap();
    f.drag(0, 6);
    f.tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(f.primary(), "before");
}

#[test]
fn without_a_primary_selection_a_middle_click_and_a_selection_do_nothing() {
    // macOS, Windows, or a compositor without the protocol.
    let mut f = Field::on(MemoryClipboard::new(), "hello world", |f| f);
    f.clipboard.set_text("copied").unwrap();
    f.drag(0, 5);
    f.middle_click(8);
    assert_eq!(f.text.get(), "hello world");
    assert_eq!(f.clipboard.get_text().unwrap(), "copied");
    assert!(f.clipboard.get_primary_text().is_err());
}
