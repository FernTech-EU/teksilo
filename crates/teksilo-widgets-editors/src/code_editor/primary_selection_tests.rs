// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The primary selection in the code editor and the log view: what the user
//! selects is given to it, and a middle click pastes it where the editor
//! takes a paste.

use std::rc::Rc;

use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
use teksilo_core::widget::Widget;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_platform::clipboard::{ClipboardHandle, MemoryClipboard};
use teksilo_text::CursorAffinity;
use teksilo_text::text_document::TextDocument;

use super::state::SharedState;
use super::{CodeEditor, LogView};

fn viewport() -> SizeProposal {
    SizeProposal::exact(400.0, 300.0)
}

struct Surface {
    tree: WidgetTree,
    state: SharedState,
    clipboard: ClipboardHandle,
}

impl Surface {
    fn mount(widget: impl Widget + 'static, state: SharedState) -> Self {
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
            .expect("the surface is focusable");
        tree.focus(focusable);
        let mut surface = Self {
            tree,
            state,
            clipboard,
        };
        surface.settle();
        surface
    }

    fn editor(text: &str) -> (Self, TextDocument) {
        let doc = TextDocument::new();
        doc.set_plain_text(text).unwrap();
        let widget = CodeEditor::new(doc.clone());
        let state = widget.state.clone();
        (Self::mount(widget, state), doc)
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
}

#[test]
fn a_drag_gives_what_it_selected_to_the_primary_selection_on_release() {
    let (mut e, _) = Surface::editor("let alpha = 1;\nlet beta = 2;");
    e.clipboard.set_text("copied").unwrap();
    e.drag(4, 9);
    assert_eq!(e.primary(), "alpha");
    assert_eq!(e.clipboard.get_text().unwrap(), "copied");
}

#[test]
fn a_double_click_gives_the_word_and_a_triple_click_the_line() {
    let (mut e, _) = Surface::editor("let alpha = 1;\nlet beta = 2;");
    let at = e.at(6);
    for _ in 0..2 {
        e.tree.pointer_down_button(at, PointerButton::Primary);
        e.tree.pointer_up_button(at, PointerButton::Primary);
    }
    assert_eq!(e.primary(), "alpha");
    e.tree.pointer_down_button(at, PointerButton::Primary);
    e.tree.pointer_up_button(at, PointerButton::Primary);
    assert_eq!(e.primary(), "let alpha = 1;");
}

#[test]
fn a_selecting_key_gives_the_selection_when_it_is_released() {
    let (mut e, _) = Surface::editor("alpha beta");
    e.tree.press_key(Key::Home, Modifiers::COMMAND);
    // Held: three repeats, then the release.
    for _ in 0..3 {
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
    assert_eq!(e.primary(), "alp");
}

#[test]
fn select_all_gives_the_whole_text() {
    let (mut e, _) = Surface::editor("one\ntwo");
    e.tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(e.primary(), "one\ntwo");
}

#[test]
fn copying_with_nothing_selected_takes_the_line_and_the_primary_selection_does_not() {
    let (mut e, _) = Surface::editor("one\ntwo");
    e.clipboard.set_primary_text("before").unwrap();
    e.tree.press_key(Key::C, Modifiers::COMMAND);
    assert_eq!(e.clipboard.get_text().unwrap(), "one");
    assert_eq!(e.primary(), "before");
}

#[test]
fn a_desktop_that_switched_the_middle_click_paste_off_gets_no_paste() {
    let (mut e, doc) = Surface::editor("let x = 1;\nlet y = 2;");
    e.clipboard.set_middle_click_paste(false);
    e.clipboard.set_primary_text("mut ").unwrap();
    e.middle_click(15);
    assert_eq!(doc.to_plain_text().unwrap(), "let x = 1;\nlet y = 2;");
    e.clipboard.set_middle_click_paste(true);
    e.middle_click(15);
    assert_eq!(doc.to_plain_text().unwrap(), "let x = 1;\nlet mut y = 2;");
}

#[test]
fn a_middle_click_pastes_the_primary_selection_where_it_lands() {
    let (mut e, doc) = Surface::editor("let x = 1;\nlet y = 2;");
    e.clipboard.set_text("copied").unwrap();
    e.clipboard.set_primary_text("mut ").unwrap();
    e.middle_click(15);
    assert_eq!(doc.to_plain_text().unwrap(), "let x = 1;\nlet mut y = 2;");
    // One undo step takes the whole paste back.
    e.tree.press_key(Key::Z, Modifiers::COMMAND);
    e.settle();
    assert_eq!(doc.to_plain_text().unwrap(), "let x = 1;\nlet y = 2;");
}

#[test]
fn a_log_gives_its_selection_and_takes_no_middle_click_paste() {
    let log = LogView::new();
    let handle = log.handle();
    let state = log.state.clone();
    let mut l = Surface::mount(log, state);
    handle.append_line("first line");
    handle.append_line("second line");
    l.settle();
    l.clipboard.set_primary_text("pasted").unwrap();
    l.middle_click(3);
    let text = l.state.borrow().document.to_plain_text().unwrap();
    assert!(!text.contains("pasted"), "{text}");
    l.drag(0, 5);
    assert_eq!(l.primary(), "first");
}
