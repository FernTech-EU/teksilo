// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The composites built on the text field submit the characters typed in the frame they came in.

use crate::primitives::text_input_field::TextInputField;
use crate::primitives::text_input_field::state::{SharedState, sync_cursor_signals};
use std::cell::RefCell;
use std::rc::Rc;
use teksilo_canvas::SizeProposal;
use teksilo_core::accesskit::{Action, ActionData};
use teksilo_core::event::{Key, Modifiers, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_platform::clipboard::{ClipboardHandle, MemoryClipboard};
use teksilo_text::text_document::MoveMode;

/// What the callbacks under test saw, in the order they ran.
#[derive(Clone, Default)]
struct Log(Rc<RefCell<Vec<String>>>);

impl Log {
    fn push(&self, entry: String) {
        self.0.borrow_mut().push(entry);
    }

    fn seen(&self) -> Vec<String> {
        self.0.borrow().clone()
    }
}

const WIDTH: f32 = 300.0;
const HEIGHT: f32 = 80.0;

struct Harness {
    tree: WidgetTree,
    root: WidgetId,
    /// The node that holds focus: the field, or the one inside a composite.
    field: WidgetId,
    clipboard: ClipboardHandle,
}

impl Harness {
    /// `widget` mounted with a clipboard, its first focusable node focused.
    fn mount(widget: impl Widget + 'static) -> Self {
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
        let root = tree.add(widget);
        tree.layout(SizeProposal::exact(WIDTH, HEIGHT));
        let field = tree.first_focusable_descendant(root).unwrap_or(root);
        tree.focus(field);
        let mut h = Self {
            tree,
            root,
            field,
            clipboard,
        };
        h.frame();
        h.frame();
        h
    }

    fn frame(&mut self) {
        self.tree.request_frame();
        self.tree
            .tick_animations(std::time::Duration::from_millis(16));
        self.tree.layout(SizeProposal::exact(WIDTH, HEIGHT));
    }

    /// Typing, with no frame after it: the characters are still waiting.
    fn type_now(&mut self, text: &str) {
        self.tree.type_text(self.field, text);
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.tree.press_key(key, modifiers);
    }

    fn state(&self) -> SharedState {
        self.tree
            .widget_as_any(self.field)
            .and_then(|w| w.downcast_ref::<TextInputField>())
            .map(|field| field.state().clone())
            .expect("a built TextInputField")
    }

    /// The document's text, after the frame that inserts anything still
    /// waiting.
    fn text_after_frame(&mut self) -> String {
        self.frame();
        self.frame();
        self.state()
            .borrow()
            .document
            .to_plain_text()
            .unwrap_or_default()
    }

    /// `(anchor, position)` of the caret.
    fn caret(&self) -> (usize, usize) {
        let state = self.state();
        let st = state.borrow();
        (st.cursor.anchor(), st.cursor.position())
    }

    /// Select `anchor..position` (a caret when they are equal).
    fn select(&mut self, anchor: usize, position: usize) {
        let state = self.state();
        {
            let st = state.borrow();
            st.cursor.set_position(anchor, MoveMode::MoveAnchor);
            st.cursor.set_position(position, MoveMode::KeepAnchor);
        }
        sync_cursor_signals(&state);
    }

    /// The last Tab stop of the tree: the node beside the field.
    fn last_stop(&self) -> WidgetId {
        *self
            .tree
            .tab_stops_within(self.root)
            .last()
            .expect("a Tab stop")
    }

    fn access(&mut self, action: Action, value: &str) {
        self.tree.dispatch_event(WidgetEvent::AccessAction {
            action,
            target: Some(self.field),
            target_node: teksilo_core::accessibility::widget_id_to_node_id(self.field),
            data: Some(ActionData::Value(value.into())),
        });
    }
}

/// A focused `TextInputField` holding `text`, made by `make`, with the caret
/// at its end.
fn field(
    text: &str,
    make: impl FnOnce(TextInputField, Signal<String>) -> TextInputField,
) -> Harness {
    let signal = Signal::new(text.to_string());
    let mut h = Harness::mount(make(TextInputField::new(signal.clone()), signal));
    let end = text.chars().count();
    h.select(end, end);
    h
}

/// A field whose `on_submit` writes what the bound signal holds into `log`.
fn submitting(text: &str, log: &Log) -> Harness {
    let log = log.clone();
    field(text, move |field, signal| {
        field.on_submit_fn(move |_| log.push(format!("submit {}", signal.get())))
    })
}

#[test]
fn a_password_field_submits_the_characters_typed_in_its_frame() {
    let log = Log::default();
    let seen = log.clone();
    let password = Signal::new(String::new());
    let read = password.clone();
    let mut h = Harness::mount(
        crate::password_field::PasswordField::new(password)
            .on_submit_fn(move |_| seen.push(format!("submit {}", read.get()))),
    );
    h.type_now("hunter2");
    h.press(Key::Enter, Modifiers::NONE);
    assert_eq!(log.seen(), vec!["submit hunter2".to_string()]);
}

#[test]
fn a_search_field_submits_the_characters_typed_in_its_frame() {
    let log = Log::default();
    let seen = log.clone();
    let query = Signal::new(String::new());
    let read = query.clone();
    let mut h = Harness::mount(
        crate::search_field::SearchField::new(query)
            .on_submit_fn(move |_| seen.push(format!("submit {}", read.get()))),
    );
    h.type_now("rust");
    h.press(Key::Enter, Modifiers::NONE);
    assert_eq!(log.seen(), vec!["submit rust".to_string()]);
}
