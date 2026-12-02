// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The inline suggestion: text an application shows after the caret, never in
//! the document, accepted with Tab and dismissed with Escape. See
//! `inline_suggestion`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use accesskit_consumer::Tree;
use teksilo_canvas::SizeProposal;
use teksilo_core::accesskit::{AutoComplete, Role};
use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_text::text_document::{FindOptions, TextDocument};

use super::inline_suggestion::PaintedSuggestion;
use super::state::SharedState;
use super::{EditorHandle, InlineSuggestion, RichTextEditor};

const ANNOUNCEMENT: &str = "Suggestion available, Tab to accept";

fn nautilus() -> InlineSuggestion {
    InlineSuggestion::new("tilus", ANNOUNCEMENT)
}

/// An editor in a tree, focused, with what its suggestion callbacks heard.
struct Fixture {
    doc: TextDocument,
    handle: EditorHandle,
    state: SharedState,
    tree: WidgetTree,
    accepted: Rc<RefCell<Vec<String>>>,
    dismissed: Rc<RefCell<Vec<String>>>,
    /// The application's own frame tick, when the test has one.
    _app_tick: Option<teksilo_core::signal::ObserverHandle>,
}

impl Fixture {
    fn plain(text: &str) -> Self {
        let doc = TextDocument::new();
        doc.set_plain_text(text).unwrap();
        Self::over(doc, RichTextEditor::editor, |editor| editor)
    }

    fn markdown(markdown: &str) -> Self {
        let doc = TextDocument::new();
        doc.set_markdown(markdown).unwrap().wait().unwrap();
        Self::over(doc, RichTextEditor::editor, |editor| editor)
    }

    fn over(
        doc: TextDocument,
        make: fn(TextDocument) -> RichTextEditor,
        dress: impl FnOnce(RichTextEditor) -> RichTextEditor,
    ) -> Self {
        Self::with_app_tick(doc, make, dress, None)
    }

    /// `app_tick` runs on every frame tick, ahead of the editor's own, as the
    /// tick of an application wrapping the editor does.
    fn with_app_tick(
        doc: TextDocument,
        make: fn(TextDocument) -> RichTextEditor,
        dress: impl FnOnce(RichTextEditor) -> RichTextEditor,
        app_tick: Option<Box<dyn Fn(&EditorHandle)>>,
    ) -> Self {
        let accepted = Rc::new(RefCell::new(Vec::new()));
        let dismissed = Rc::new(RefCell::new(Vec::new()));
        // The test's own callbacks after the fixture's, which they replace.
        let editor = dress(
            make(doc.clone())
                .on_inline_suggestion_accepted({
                    let accepted = accepted.clone();
                    move |suggestion, _| accepted.borrow_mut().push(suggestion.text().to_string())
                })
                .on_inline_suggestion_dismissed({
                    let dismissed = dismissed.clone();
                    move |suggestion, _| dismissed.borrow_mut().push(suggestion.text().to_string())
                }),
        );
        let handle = editor.handle();
        let state = editor.state.clone();
        let mut tree = WidgetTree::new();
        let app_tick = app_tick.map(|tick| {
            let handle = handle.clone();
            tree.frame_tick().observe(move |_| tick(&handle))
        });
        tree.add(editor);
        tree.layout(SizeProposal::exact(400.0, 300.0));
        let _ = tree.render();
        tree.dispatch_event(WidgetEvent::pointer_down(
            teksilo_canvas::Point::new(20.0, 20.0),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_up(
            teksilo_canvas::Point::new(20.0, 20.0),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        let mut fixture = Self {
            doc,
            handle,
            state,
            tree,
            accepted,
            dismissed,
            _app_tick: app_tick,
        };
        fixture.frame();
        fixture
    }

    /// One frame as the application runs it: the frame tick, layout, paint.
    fn frame(&mut self) {
        self.tree.request_frame();
        self.tree
            .tick_animations(std::time::Duration::from_millis(16));
        self.tree.layout(SizeProposal::exact(400.0, 300.0));
        let _ = self.tree.render();
    }

    fn caret_at(&mut self, position: usize) {
        self.handle.select_range(position, position);
        self.frame();
    }

    fn caret_after(&mut self, text: &str) -> usize {
        let found = self
            .doc
            .find(text, 0, &FindOptions::default())
            .unwrap()
            .expect("the text is in the document");
        let at = found.position + found.length;
        self.caret_at(at);
        at
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.tree.dispatch_event(WidgetEvent::KeyDown {
            key,
            modifiers,
            text: None,
        });
    }

    fn type_char(&mut self, ch: char) {
        self.tree.dispatch_event(WidgetEvent::KeyDown {
            key: Key::A,
            modifiers: Modifiers::NONE,
            text: Some(ch.to_string()),
        });
    }

    /// The list indent of the paragraph holding `text`, or `None` outside a
    /// list.
    fn list_indent(&self, text: &str) -> Option<u32> {
        let found = self.doc.find(text, 0, &FindOptions::default()).ok()??;
        self.doc
            .block_at_position(found.position)
            .and_then(|block| block.list())
            .map(|list| list.indent() as u32)
    }

    fn painted(&self) -> Option<PaintedSuggestion> {
        self.state.borrow().inline_suggestion.painted.clone()
    }

    fn text(&self) -> String {
        self.doc.to_plain_text().unwrap_or_default()
    }

    /// How many times a reader has been told `message` so far.
    fn heard(&mut self, message: &str) -> usize {
        for _ in 0..4 {
            self.tree.layout(SizeProposal::exact(400.0, 300.0));
            let _ = self.tree.sync_accessibility();
        }
        self.tree
            .announcements_since(0)
            .iter()
            .filter(|announcement| announcement.text == message)
            .count()
    }
}

#[test]
fn a_suggestion_is_set_queried_and_cleared() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    assert!(f.handle.set_inline_suggestion(nautilus().italic(true)));
    assert_eq!(f.handle.inline_suggestion(), Some(nautilus().italic(true)));
    assert!(f.handle.inline_suggestion_shown());
    f.frame();
    assert_eq!(f.painted().map(|p| p.text), Some("tilus".to_string()));

    f.handle.clear_inline_suggestion();
    assert_eq!(f.handle.inline_suggestion(), None);
    assert!(!f.handle.inline_suggestion_shown());
    f.frame();
    assert_eq!(f.painted(), None);
    assert_eq!(f.text(), "Nau");
}

#[test]
fn the_suggestion_is_drawn_after_the_caret_dim_and_italic() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus().italic(true));
    f.frame();
    let painted = f.painted().expect("drawn");
    let dim = f.tree.theme().colors.text_secondary.to_array();
    assert_eq!(
        painted.color, dim,
        "the placeholder's secondary text colour"
    );
    assert!(painted.italic);
    assert_eq!(painted.glyphs, 5, "one glyph a letter");

    let caret = {
        let st = f.state.borrow();
        st.engine.caret_rect(3, st.cursor_affinity)
    };
    assert!(
        (painted.placement.x - caret[0]).abs() < 0.01,
        "the run starts at the caret"
    );

    // The frame carries the run's glyphs in the dim colour, all after the caret
    // and on its line, and the document's own glyphs in another colour.
    let frame = f.tree.render();
    let origin = f.state.borrow().viewport_origin;
    let run: Vec<_> = frame.glyphs.iter().filter(|g| g.color == dim).collect();
    assert_eq!(run.len(), 5);
    for glyph in &run {
        assert!(glyph.screen[0] >= origin.x + caret[0] - 1.0);
        let top = origin.y + painted.placement.y;
        assert!(glyph.screen[1] >= top - 1.0);
        assert!(glyph.screen[1] + glyph.screen[3] <= top + painted.placement.height + 1.0);
    }
    assert!(
        frame.glyphs.iter().filter(|g| g.color != dim).count() >= 3,
        "Nau is drawn in the text colour"
    );
}

#[test]
fn an_upright_suggestion_is_drawn_upright() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert_eq!(f.painted().map(|p| p.italic), Some(false));
}

#[test]
fn moving_the_caret_clears_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.key(Key::ArrowLeft, Modifiers::NONE);
    f.frame();
    assert_eq!(f.painted(), None);
    assert_eq!(f.handle.inline_suggestion(), None);
    // Coming back does not bring it back: it belonged to that moment.
    f.key(Key::ArrowRight, Modifiers::NONE);
    f.frame();
    assert_eq!(f.handle.inline_suggestion(), None);
}

#[test]
fn a_selection_clears_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.key(Key::ArrowLeft, Modifiers::SHIFT);
    f.frame();
    assert_eq!(f.painted(), None);
    assert_eq!(f.handle.inline_suggestion(), None);
}

#[test]
fn a_change_of_the_text_clears_it_unless_it_is_set_again() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    // A letter that is not the suggestion's next one.
    f.type_char('x');
    f.frame();
    assert_eq!(f.text(), "Naux");
    assert_eq!(f.painted(), None);
    assert_eq!(f.handle.inline_suggestion(), None);
}

#[test]
fn a_change_made_elsewhere_clears_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.handle.replace_range(0, 0, "Le ");
    f.frame();
    assert_eq!(f.handle.inline_suggestion(), None);
    assert_eq!(f.painted(), None);
}

#[test]
fn renewed_from_on_change_it_never_leaves_the_screen_and_is_announced_once() {
    let renew = Rc::new(Cell::new(true));
    let weak: Rc<RefCell<Option<super::WeakEditorHandle>>> = Rc::new(RefCell::new(None));
    let doc = TextDocument::new();
    doc.set_plain_text("Nau").unwrap();
    let mut f = Fixture::over(doc, RichTextEditor::editor, {
        let renew = renew.clone();
        let weak = weak.clone();
        move |editor| {
            *weak.borrow_mut() = Some(editor.handle().downgrade());
            editor.on_change(move || {
                // What an application matching the word before the caret does.
                let Some(handle) = weak.borrow().as_ref().and_then(|w| w.upgrade()) else {
                    return;
                };
                if !renew.get() {
                    return;
                }
                let text = handle.to_plain_text();
                let typed = text.strip_prefix("Nau").unwrap_or("");
                if let Some(rest) = "tilus".strip_prefix(typed) {
                    handle.set_inline_suggestion(InlineSuggestion::new(rest, ANNOUNCEMENT));
                }
            })
        }
    });
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert_eq!(f.heard(ANNOUNCEMENT), 1, "announced as it appears");

    for (letter, left) in [('t', "ilus"), ('i', "lus"), ('l', "us")] {
        f.type_char(letter);
        f.frame();
        assert_eq!(
            f.painted().map(|p| p.text),
            Some(left.to_string()),
            "drawn in the very frame of the letter"
        );
    }
    assert_eq!(f.heard(ANNOUNCEMENT), 1, "renewed, not announced again");
    assert_eq!(f.text(), "Nautil");

    // A letter the application has no suggestion for: it does not renew, and
    // the suggestion goes in that same frame.
    renew.set(false);
    f.type_char('x');
    f.frame();
    assert_eq!(f.painted(), None);
}

/// An application that renews the suggestion from a frame tick of its own,
/// which runs before the editor's: it sees each letter one tick late, and the
/// suggestion stays on screen meanwhile.
#[test]
fn renewed_from_a_frame_tick_ahead_of_the_editors_it_stays_on_screen() {
    let renew = Rc::new(Cell::new(true));
    let ticks_late = Rc::new(Cell::new(0_u32));
    let doc = TextDocument::new();
    doc.set_plain_text("Nau").unwrap();
    let app_tick: Box<dyn Fn(&EditorHandle)> = Box::new({
        let renew = renew.clone();
        let doc = doc.clone();
        let seen = Cell::new(doc.content_revision());
        let ticks_late = ticks_late.clone();
        move |handle: &EditorHandle| {
            let revision = doc.content_revision();
            if revision == seen.replace(revision) || !renew.get() {
                return;
            }
            // The suggestion it is about to replace was still standing.
            if handle.inline_suggestion().is_some() {
                ticks_late.set(ticks_late.get() + 1);
            }
            let text = handle.to_plain_text();
            let typed = text.strip_prefix("Nau").unwrap_or("");
            if let Some(rest) = "tilus".strip_prefix(typed) {
                handle.set_inline_suggestion(InlineSuggestion::new(rest, ANNOUNCEMENT));
            }
        }
    });
    let mut f =
        Fixture::with_app_tick(doc, RichTextEditor::editor, |editor| editor, Some(app_tick));
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert_eq!(f.heard(ANNOUNCEMENT), 1);

    for (letter, left) in [('t', "ilus"), ('i', "lus")] {
        f.type_char(letter);
        f.frame();
        assert_eq!(f.painted().map(|p| p.text), Some(left.to_string()));
    }
    assert_eq!(
        ticks_late.get(),
        2,
        "each renewal found the rest still standing"
    );
    assert_eq!(f.heard(ANNOUNCEMENT), 1, "renewed, not announced again");
}

/// Letters typed into the suggestion keep the rest of it until the end of the
/// editor's next frame, and no longer when the application does not set it
/// again.
#[test]
fn a_letter_typed_into_it_keeps_the_rest_for_one_more_frame_only() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();

    f.type_char('t');
    // One frame tick and its paint: the letter goes in, the rest is drawn.
    f.tree.request_frame();
    f.tree.tick_animations(std::time::Duration::from_millis(16));
    let _ = f.tree.render();
    assert_eq!(f.text(), "Naut");
    assert_eq!(f.painted().map(|p| p.text), Some("ilus".to_string()));
    assert_eq!(
        f.handle.inline_suggestion().map(|s| s.text().to_string()),
        Some("ilus".to_string())
    );
    // The next frame tick, with nobody setting it again, takes it away.
    f.frame();
    assert_eq!(f.painted(), None);
    assert_eq!(f.handle.inline_suggestion(), None);
}

#[test]
fn a_suggestion_lost_and_set_again_later_is_announced_again() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert_eq!(f.heard(ANNOUNCEMENT), 1);
    f.key(Key::ArrowLeft, Modifiers::NONE);
    f.frame();
    f.frame();
    f.key(Key::ArrowRight, Modifiers::NONE);
    f.frame();
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert_eq!(f.heard(ANNOUNCEMENT), 2);
}

#[test]
fn tab_accepts_and_leaves_the_insertion_to_the_application() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    assert_eq!(*f.accepted.borrow(), vec!["tilus".to_string()]);
    assert_eq!(
        f.text(),
        "Nau",
        "no tab typed, nothing inserted by the editor"
    );
    assert_eq!(f.handle.inline_suggestion(), None);
    assert_eq!(f.painted(), None);
    assert!(f.dismissed.borrow().is_empty());
}

#[test]
fn the_application_inserts_on_accept_and_nothing_else_is_announced() {
    let weak: Rc<RefCell<Option<super::WeakEditorHandle>>> = Rc::new(RefCell::new(None));
    let doc = TextDocument::new();
    doc.set_plain_text("Nau").unwrap();
    let mut f = Fixture::over(doc, RichTextEditor::editor, {
        let weak = weak.clone();
        move |editor| {
            *weak.borrow_mut() = Some(editor.handle().downgrade());
            editor.on_inline_suggestion_accepted(move |suggestion, _| {
                if let Some(handle) = weak.borrow().as_ref().and_then(|w| w.upgrade()) {
                    handle.insert_text(suggestion.text());
                }
            })
        }
    });
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert_eq!(f.heard(ANNOUNCEMENT), 1);
    let before = f.tree.announcements_since(0).len();
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    assert_eq!(f.text(), "Nautilus");
    assert_eq!(f.handle.cursor_position(), 8);
    assert_eq!(f.heard(ANNOUNCEMENT), 1);
    assert!(
        f.tree.announcements_since(0)[before..]
            .iter()
            .all(|a| !a.text.contains("tilus") && a.text != ANNOUNCEMENT),
        "accepting announces nothing of its own"
    );
}

#[test]
fn tab_accepts_in_a_list_item_instead_of_indenting_it() {
    let mut f = Fixture::markdown("- Nau");
    let at = f.caret_after("Nau");
    let before = f.list_indent("Nau");
    assert!(before.is_some());
    assert!(f.handle.set_inline_suggestion(nautilus()));
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    assert_eq!(*f.accepted.borrow(), vec!["tilus".to_string()]);
    assert_eq!(f.list_indent("Nau"), before, "not indented");
    assert_eq!(f.handle.cursor_position(), at);
}

#[test]
fn without_a_suggestion_tab_does_its_own_jobs() {
    // A tab in a paragraph.
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    assert_eq!(f.text(), "Nau\t");
    assert!(f.accepted.borrow().is_empty());

    // A level of indent in a list.
    let mut f = Fixture::markdown("- Nau");
    f.caret_after("Nau");
    let before = f.list_indent("Nau");
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    assert!(f.list_indent("Nau") > before, "indented one level");

    // The next cell of a table.
    let mut f = Fixture::markdown("| Nau | b |\n|---|---|\n| c | d |");
    f.caret_after("Nau");
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    let b = f
        .doc
        .find("b", 0, &FindOptions::default())
        .unwrap()
        .unwrap();
    let caret = f.handle.cursor_position();
    assert!(
        caret >= b.position && caret <= b.position + 1,
        "caret in the next cell"
    );
}

#[test]
fn escape_dismisses_and_does_nothing_else() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.key(Key::Escape, Modifiers::NONE);
    f.frame();
    assert_eq!(*f.dismissed.borrow(), vec!["tilus".to_string()]);
    assert!(f.accepted.borrow().is_empty());
    assert_eq!(f.handle.inline_suggestion(), None);
    assert_eq!(f.text(), "Nau");
    assert_eq!(f.handle.cursor_position(), 3);
}

#[test]
fn ctrl_tab_is_left_to_focus_navigation() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.key(Key::Tab, Modifiers::CTRL);
    assert!(f.accepted.borrow().is_empty());
    assert_eq!(f.text(), "Nau");
}

#[test]
fn it_is_never_in_the_document_search_accessibility_text_clipboard_or_history() {
    let mut f = Fixture::plain("Nau");
    let clipboard = super::tests::ctx_with_memory_clipboard(&mut f.tree);
    f.caret_at(3);
    let could_undo = f.doc.can_undo();
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    assert!(f.painted().is_some());

    assert_eq!(f.text(), "Nau");
    assert_eq!(f.handle.to_djot().trim(), "Nau");
    assert!(
        f.doc
            .find("tilus", 0, &FindOptions::default())
            .unwrap()
            .is_none()
    );
    assert_eq!(f.doc.can_undo(), could_undo, "no step in the history");

    // The editor's node reads the document's text only, and tells a reader the
    // field completes inline.
    let update = f.tree.sync_accessibility();
    let tree = Tree::new(update, true);
    let state = tree.state();
    let mut stack = vec![state.root()];
    let mut editor_text = None;
    while let Some(node) = stack.pop() {
        if node.role() == Role::MultilineTextInput {
            assert_eq!(node.data().auto_complete(), Some(AutoComplete::Inline));
            editor_text = Some(node.document_range().text());
        }
        for text in [node.label(), node.value()].into_iter().flatten() {
            assert!(!text.contains("tilus"), "{text:?} holds the suggestion");
        }
        stack.extend(node.children());
    }
    assert_eq!(editor_text.as_deref().map(str::trim_end), Some("Nau"));

    // Copying copies the document. (A selection takes the suggestion away
    // anyway.)
    f.key(Key::A, Modifiers::COMMAND);
    f.key(Key::C, Modifiers::COMMAND);
    assert_eq!(clipboard.get_text().unwrap_or_default(), "Nau");
}

#[test]
fn a_read_only_editor_never_shows_one() {
    let doc = TextDocument::new();
    doc.set_plain_text("Nau").unwrap();
    let mut f = Fixture::over(doc, RichTextEditor::read_only, |editor| editor);
    f.caret_at(3);
    assert!(!f.handle.set_inline_suggestion(nautilus()));
    assert_eq!(f.handle.inline_suggestion(), None);
    f.frame();
    assert_eq!(f.painted(), None);
}

#[test]
fn an_editor_turned_read_only_drops_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.handle
        .set_command_filter(super::policy::CommandFilter::ReadOnly);
    f.frame();
    assert_eq!(f.painted(), None);
    assert_eq!(f.handle.inline_suggestion(), None);
}

#[test]
fn losing_focus_clears_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.tree.clear_focus();
    f.frame();
    assert_eq!(f.painted(), None);
    assert_eq!(f.handle.inline_suggestion(), None);
}

#[test]
fn an_input_method_starting_to_compose_clears_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    f.tree.dispatch_event(WidgetEvent::ImeComposition {
        text: "か".to_string(),
        cursor: None,
        replacement: None,
    });
    assert_eq!(f.handle.inline_suggestion(), None);
    f.frame();
    assert_eq!(f.painted(), None);
}

#[test]
fn not_shown_where_text_follows_the_caret_and_the_caller_is_told() {
    let mut f = Fixture::plain("Nau and more");
    f.caret_after("Nau");
    assert!(!f.handle.set_inline_suggestion(nautilus()));
    assert!(!f.handle.inline_suggestion_shown());
    f.frame();
    assert_eq!(f.painted(), None);
    // Kept, though: Tab does what it does without one.
    f.key(Key::Tab, Modifiers::NONE);
    f.frame();
    assert!(f.accepted.borrow().is_empty());
    assert_eq!(f.text(), "Nau\t and more");
}

#[test]
fn shown_where_only_spaces_follow_the_caret() {
    let mut f = Fixture::plain("Nau  ");
    f.caret_after("Nau");
    assert!(f.handle.set_inline_suggestion(nautilus()));
}

#[test]
fn not_shown_where_it_does_not_fit() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    let long = "tilus ".repeat(40);
    assert!(
        !f.handle
            .set_inline_suggestion(InlineSuggestion::new(long, ANNOUNCEMENT))
    );
    f.frame();
    assert_eq!(f.painted(), None);
}

#[test]
fn not_shown_in_right_to_left_text_or_in_a_table() {
    let mut f = Fixture::plain("שלום");
    f.caret_at(4);
    assert!(!f.handle.set_inline_suggestion(nautilus()));

    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    assert!(
        !f.handle
            .set_inline_suggestion(InlineSuggestion::new("שלום", ANNOUNCEMENT))
    );

    let mut f = Fixture::markdown("| Nau | b |\n|---|---|\n| c | d |");
    f.caret_after("Nau");
    assert!(!f.handle.set_inline_suggestion(nautilus()));
}

#[test]
fn a_line_break_in_a_suggestion_is_refused() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    assert!(
        !f.handle
            .set_inline_suggestion(InlineSuggestion::new("ti\nlus", ANNOUNCEMENT))
    );
    f.frame();
    assert_eq!(f.painted(), None);
}

#[test]
fn a_click_on_it_leaves_the_caret_and_the_suggestion_where_they_are() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    let placement = f.painted().expect("drawn").placement;
    let origin = f.state.borrow().viewport_origin;
    let at = teksilo_canvas::Point::new(
        origin.x + placement.x + placement.width / 2.0,
        origin.y + placement.y + placement.height / 2.0,
    );
    f.tree.dispatch_event(WidgetEvent::pointer_down(
        at,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    f.tree.dispatch_event(WidgetEvent::pointer_up(
        at,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    f.frame();
    assert_eq!(f.handle.cursor_position(), 3);
    assert!(f.accepted.borrow().is_empty(), "a click never accepts it");
    assert_eq!(f.painted().map(|p| p.text), Some("tilus".to_string()));
}

#[test]
fn a_click_elsewhere_moves_the_caret_and_clears_it() {
    let mut f = Fixture::plain("Nau");
    f.caret_at(3);
    f.handle.set_inline_suggestion(nautilus());
    f.frame();
    let origin = f.state.borrow().viewport_origin;
    let at = teksilo_canvas::Point::new(origin.x + 1.0, origin.y + 5.0);
    f.tree.dispatch_event(WidgetEvent::pointer_down(
        at,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    f.tree.dispatch_event(WidgetEvent::pointer_up(
        at,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    f.frame();
    assert_eq!(f.handle.cursor_position(), 0);
    assert_eq!(f.painted(), None);
    assert!(f.accepted.borrow().is_empty());
}
