// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The composites built on the text field forward its arrivals and its Writing Tools opt-out.

use crate::edit_source::EditSource;
use crate::primitives::text_input_field::TextInputField;
use crate::primitives::text_input_field::state::{SharedState, sync_cursor_signals};
use std::cell::RefCell;
use std::rc::Rc;
use teksilo_canvas::SizeProposal;
use teksilo_core::accesskit::{Action, ActionData};
use teksilo_core::event::{ImeOrigin, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_platform::clipboard::{ClipboardHandle, MemoryClipboard};

/// Everything a field reports, for assertions.
#[derive(Clone, Default)]
struct Arrivals(Rc<RefCell<Vec<(EditSource, usize)>>>);

impl Arrivals {
    fn seen(&self) -> Vec<(EditSource, usize)> {
        self.0.borrow().clone()
    }

    fn recorder(&self) -> impl Fn(EditSource, usize) + 'static {
        let seen = self.0.clone();
        move |source, chars| seen.borrow_mut().push((source, chars))
    }
}

struct Field {
    tree: WidgetTree,
    /// The focusable `TextInputField`, the node events reach.
    field: WidgetId,
    text: Signal<String>,
    clipboard: ClipboardHandle,
    arrivals: Arrivals,
}

impl Field {
    /// A focused `TextInputField` holding `text`, made by `make`, reporting
    /// its arrivals.
    fn new(text: &str, make: impl FnOnce(TextInputField) -> TextInputField) -> Self {
        let signal = Signal::new(text.to_string());
        let arrivals = Arrivals::default();
        let field = make(TextInputField::new(signal.clone())).on_text_inserted(arrivals.recorder());
        Self::mount(field, signal, arrivals)
    }

    /// A focused composite built on the field, already reporting to
    /// `arrivals`.
    fn mount(widget: impl Widget + 'static, text: Signal<String>, arrivals: Arrivals) -> Self {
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
        tree.layout(SizeProposal::exact(300.0, 40.0));
        // A bare field is its own focusable node; a composite holds one.
        let field = tree.first_focusable_descendant(root).unwrap_or(root);
        tree.focus(field);
        let mut f = Self {
            tree,
            field,
            text,
            clipboard,
            arrivals,
        };
        f.frame();
        f
    }

    fn frame(&mut self) {
        self.tree.request_frame();
        self.tree
            .tick_animations(std::time::Duration::from_millis(16));
        self.tree.layout(SizeProposal::exact(300.0, 40.0));
    }

    fn settle(&mut self) {
        self.frame();
        self.frame();
    }

    fn type_text(&mut self, text: &str) {
        self.tree.type_text(self.field, text);
        self.settle();
    }

    fn commit(
        &mut self,
        text: &str,
        origin: ImeOrigin,
        replacement: Option<std::ops::Range<usize>>,
    ) {
        self.tree.dispatch_event(WidgetEvent::ImeCommit {
            text: text.to_string(),
            origin,
            replacement,
        });
        self.settle();
    }

    fn access(&mut self, action: Action, value: &str) {
        self.tree.dispatch_event(WidgetEvent::AccessAction {
            action,
            target: Some(self.field),
            target_node: teksilo_core::accessibility::widget_id_to_node_id(self.field),
            data: Some(ActionData::Value(value.into())),
        });
        self.settle();
    }

    /// Put the caret at `at`, with nothing selected.
    fn caret_at(&mut self, at: usize) {
        let state = self.state();
        {
            let st = state.borrow();
            st.cursor
                .set_position(at, teksilo_text::text_document::MoveMode::MoveAnchor);
        }
        sync_cursor_signals(&state);
    }

    fn state(&self) -> SharedState {
        self.tree
            .widget_as_any(self.field)
            .and_then(|w| w.downcast_ref::<TextInputField>())
            .map(|field| field.state().clone())
            .expect("a built TextInputField")
    }

    fn writing_tools_allowed(&self) -> bool {
        self.state().borrow().writing_tools_allowed()
    }
}

#[test]
fn text_input_forwards_its_arrivals() {
    let text = Signal::new(String::new());
    let arrivals = Arrivals::default();
    let input =
        crate::text_input::TextInput::new(text.clone()).on_text_inserted(arrivals.recorder());
    let mut f = Field::mount(input, text, arrivals);
    f.type_text("ab");
    assert_eq!(f.text.get(), "ab");
    assert_eq!(f.arrivals.seen(), vec![(EditSource::Keyboard, 2)]);
}

#[test]
fn search_field_forwards_its_arrivals() {
    let text = Signal::new(String::new());
    let arrivals = Arrivals::default();
    let search =
        crate::search_field::SearchField::new(text.clone()).on_text_inserted(arrivals.recorder());
    let mut f = Field::mount(search, text, arrivals);
    f.type_text("q");
    assert_eq!(f.arrivals.seen(), vec![(EditSource::Keyboard, 1)]);
}

#[test]
fn password_field_forwards_its_arrivals() {
    let text = Signal::new(String::new());
    let arrivals = Arrivals::default();
    let password = crate::password_field::PasswordField::new(text.clone())
        .on_text_inserted(arrivals.recorder());
    let mut f = Field::mount(password, text, arrivals);
    f.type_text("pw");
    assert_eq!(
        f.arrivals.seen(),
        vec![(EditSource::Keyboard, 2)],
        "counted like any field, and only counted"
    );
}

#[test]
fn text_input_and_search_field_forward_writing_tools() {
    let text = Signal::new(String::new());
    let input = crate::text_input::TextInput::new(text.clone()).writing_tools(false);
    let f = Field::mount(input, text, Arrivals::default());
    assert!(!f.writing_tools_allowed());

    let text = Signal::new(String::new());
    let search = crate::search_field::SearchField::new(text.clone()).writing_tools(false);
    let g = Field::mount(search, text, Arrivals::default());
    assert!(!g.writing_tools_allowed());
}

#[test]
fn a_password_field_keeps_writing_tools_out() {
    let text = Signal::new(String::new());
    let password = crate::password_field::PasswordField::new(text.clone());
    let f = Field::mount(password, text, Arrivals::default());
    assert!(
        !f.writing_tools_allowed(),
        "a secure field, whatever is set"
    );
}
