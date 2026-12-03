// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The composites built on the text field answer the platform's text input system through it.

use crate::edit_source::EditSource;
use crate::primitives::text_input_field::state::{SharedState, sync_cursor_signals};
use crate::primitives::text_input_field::{TextFieldHandle, TextInputField};
use std::cell::RefCell;
use std::rc::Rc;
use teksilo_canvas::{Rect, SizeProposal};
use teksilo_core::event::{Key, Modifiers};
use teksilo_core::signal::Signal;
use teksilo_core::text_input_document::TextInputDocument;
use teksilo_core::widget::Widget;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_text::text_document::MoveMode;

const WIDTH: f32 = 300.0;
const HEIGHT: f32 = 40.0;

struct Field {
    tree: WidgetTree,
    /// The focusable `TextInputField`.
    field: WidgetId,
    text: Signal<String>,
    arrivals: Rc<RefCell<Vec<(EditSource, usize)>>>,
}

impl Field {
    /// A focused `TextInputField` holding `text`, made by `make`.
    fn new(text: &str, make: impl FnOnce(TextInputField) -> TextInputField) -> Self {
        let signal = Signal::new(text.to_string());
        let arrivals = Rc::new(RefCell::new(Vec::new()));
        let seen = arrivals.clone();
        let field = make(TextInputField::new(signal.clone()))
            .on_text_inserted(move |source, chars| seen.borrow_mut().push((source, chars)));
        Self::mount(field, signal, arrivals)
    }

    /// A focused widget built on the field.
    fn mount(
        widget: impl Widget + 'static,
        text: Signal<String>,
        arrivals: Rc<RefCell<Vec<(EditSource, usize)>>>,
    ) -> Self {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let root = tree.add(widget);
        tree.layout(SizeProposal::exact(WIDTH, HEIGHT));
        let field = tree.first_focusable_descendant(root).unwrap_or(root);
        tree.focus(field);
        let mut f = Self {
            tree,
            field,
            text,
            arrivals,
        };
        f.settle();
        f
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            self.tree.request_frame();
            self.tree
                .tick_animations(std::time::Duration::from_millis(16));
            self.tree.layout(SizeProposal::exact(WIDTH, HEIGHT));
        }
        let _ = self.tree.render();
    }

    fn state(&self) -> SharedState {
        self.tree
            .widget_as_any(self.field)
            .and_then(|w| w.downcast_ref::<TextInputField>())
            .map(|field| field.state().clone())
            .expect("a built TextInputField")
    }

    fn handle(&self) -> TextFieldHandle {
        self.tree
            .widget_as_any(self.field)
            .and_then(|w| w.downcast_ref::<TextInputField>())
            .map(TextInputField::handle)
            .expect("a built TextInputField")
    }

    /// Ask the focused widget's document, through the window's registry, the
    /// way the platform bridge does.
    fn ask<R>(&self, f: impl FnOnce(&dyn TextInputDocument) -> R) -> R {
        self.tree
            .text_surfaces()
            .with_focused_input_document(f)
            .expect("the focused field describes its document")
    }

    fn select(&mut self, anchor: usize, caret: usize) {
        let state = self.state();
        {
            let st = state.borrow();
            st.cursor.set_position(anchor, MoveMode::MoveAnchor);
            st.cursor.set_position(caret, MoveMode::KeepAnchor);
        }
        sync_cursor_signals(&state);
    }

    /// The caret area the field reports to the platform's IME after `key`
    /// moves the caret: an oracle for the caret rectangle that does not go
    /// through the code under test.
    fn reported_caret_after(&mut self, key: Key) -> Rect {
        self.tree.press_key(key, Modifiers::NONE);
        self.settle();
        self.state()
            .borrow()
            .last_ime_area
            .expect("a focused field reports its caret area")
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

#[test]
fn text_input_search_field_and_password_field_answer_through_the_field() {
    let text = Signal::new("hello".to_string());
    let input = Field::mount(
        crate::text_input::TextInput::new(text.clone()),
        text,
        Rc::default(),
    );
    assert_eq!(input.ask(|d| d.text_in(0..5)).as_deref(), Some("hello"));

    let text = Signal::new("query".to_string());
    let search = Field::mount(
        crate::search_field::SearchField::new(text.clone()),
        text,
        Rc::default(),
    );
    assert_eq!(search.ask(|d| d.text_in(0..5)).as_deref(), Some("query"));

    let text = Signal::new("secret".to_string());
    let password = Field::mount(
        crate::password_field::PasswordField::new(text.clone()),
        text,
        Rc::default(),
    );
    assert_eq!(
        password.ask(|d| (d.is_secure(), d.text_in(0..6), d.char_count())),
        (true, None, Some(6))
    );
}
