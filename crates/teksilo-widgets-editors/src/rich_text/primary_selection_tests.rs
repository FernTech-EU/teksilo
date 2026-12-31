// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The primary selection in the rich text editor: what the user selects is
//! given to it as text, and a middle click pastes it as text.

use std::rc::Rc;

use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_platform::clipboard::{ClipboardHandle, MemoryClipboard};
use teksilo_text::CursorAffinity;
use teksilo_text::text_document::TextDocument;

use super::RichTextEditor;
use super::state::SharedState;

fn viewport() -> SizeProposal {
    SizeProposal::exact(400.0, 300.0)
}

struct Editor {
    tree: WidgetTree,
    state: SharedState,
    doc: TextDocument,
    clipboard: ClipboardHandle,
}

impl Editor {
    fn editable(markdown: &str) -> Self {
        Self::new(markdown, RichTextEditor::editor)
    }

    fn new(markdown: &str, make: impl FnOnce(TextDocument) -> RichTextEditor) -> Self {
        let doc = TextDocument::new();
        doc.set_markdown(markdown).unwrap().wait().unwrap();
        let widget = make(doc.clone());
        let state = widget.state.clone();
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let clipboard = ClipboardHandle::new(MemoryClipboard::with_primary_selection());
        let mut registry: std::collections::HashMap<std::any::TypeId, Box<dyn std::any::Any>> =
            std::collections::HashMap::new();
        registry.insert(
            std::any::TypeId::of::<ClipboardHandle>(),
            Box::new(clipboard.clone()),
        );
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(registry),
        ));
        let root = tree.add(widget);
        tree.layout(viewport());
        let _ = tree.render();
        let focusable = tree
            .first_focusable_descendant(root)
            .expect("the editor is focusable");
        tree.focus(focusable);
        let mut editor = Self {
            tree,
            state,
            doc,
            clipboard,
        };
        editor.settle();
        editor
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            self.tree.request_frame();
            self.tree
                .tick_animations(std::time::Duration::from_millis(16));
            self.tree.layout(viewport());
        }
        let _ = self.tree.render();
    }

    /// The window point inside the character cell after `offset`.
    fn at(&self, offset: usize) -> Point {
        let st = self.state.borrow();
        let [x, y, _, h] = st.engine.caret_rect(offset, CursorAffinity::Downstream);
        Point::new(
            st.viewport_origin.x + x + 1.0,
            st.viewport_origin.y + y + h * 0.5,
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
        self.settle();
    }

    fn primary(&self) -> String {
        self.clipboard.get_primary_text().unwrap_or_default()
    }

    fn text(&self) -> String {
        self.doc.to_plain_text().unwrap()
    }
}

#[test]
fn a_drag_gives_the_selected_text_on_release_and_leaves_the_clipboard() {
    let mut e = Editor::editable("Hello **bold** world");
    e.clipboard.set_text("copied").unwrap();
    e.drag(6, 10);
    assert_eq!(e.primary(), "bold");
    assert_eq!(e.clipboard.get_text().unwrap(), "copied");
    assert!(!e.clipboard.has_html());
}

#[test]
fn a_double_click_gives_the_word_and_a_triple_click_the_paragraph() {
    let mut e = Editor::editable("Hello world\n\nSecond paragraph");
    let at = e.at(8);
    for _ in 0..2 {
        e.tree.pointer_down_button(at, PointerButton::Primary);
        e.tree.pointer_up_button(at, PointerButton::Primary);
    }
    assert_eq!(e.primary(), "world");
    e.tree.pointer_down_button(at, PointerButton::Primary);
    e.tree.pointer_up_button(at, PointerButton::Primary);
    assert_eq!(e.primary(), "Hello world");
}

#[test]
fn a_selecting_key_gives_the_selection_when_it_is_released() {
    let mut e = Editor::editable("Hello world");
    e.tree.press_key(Key::Home, Modifiers::COMMAND);
    for _ in 0..5 {
        e.tree.dispatch_event(WidgetEvent::KeyDown {
            key: Key::ArrowRight,
            modifiers: Modifiers::SHIFT,
            text: None,
        });
    }
    assert_eq!(e.primary(), "", "not at every repeat");
    e.tree.dispatch_event(WidgetEvent::KeyUp {
        key: Key::ArrowRight,
        modifiers: Modifiers::SHIFT,
    });
    assert_eq!(e.primary(), "Hello");
}

#[test]
fn select_all_gives_the_whole_text() {
    let mut e = Editor::editable("Hello world");
    e.tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(e.primary(), "Hello world");
}

#[test]
fn a_desktop_that_switched_the_middle_click_paste_off_gets_no_paste() {
    let mut e = Editor::editable("Hello world");
    e.clipboard.set_middle_click_paste(false);
    e.clipboard.set_primary_text("big ").unwrap();
    e.middle_click(6);
    assert_eq!(e.text(), "Hello world");
    e.clipboard.set_middle_click_paste(true);
    e.middle_click(6);
    assert_eq!(e.text(), "Hello big world");
}

#[test]
fn a_middle_click_pastes_the_primary_selection_as_text_where_it_lands() {
    let mut e = Editor::editable("Hello world");
    e.clipboard.set_html("<b>copied</b>", "copied").unwrap();
    e.clipboard.set_primary_text("big\nwide ").unwrap();
    e.middle_click(6);
    assert_eq!(e.text(), "Hello big\nwide world");
    // One undo step takes the whole paste back.
    e.tree.press_key(Key::Z, Modifiers::COMMAND);
    e.settle();
    assert_eq!(e.text(), "Hello world");
}

#[test]
fn a_read_only_viewer_gives_its_selection_and_takes_no_middle_click_paste() {
    let mut e = Editor::new("Hello world", RichTextEditor::read_only);
    e.clipboard.set_primary_text("pasted").unwrap();
    e.middle_click(6);
    assert_eq!(e.text(), "Hello world");
    e.drag(0, 5);
    assert_eq!(e.primary(), "Hello");
}
