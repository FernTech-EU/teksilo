// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! An inline suggestion: text an application proposes after the caret, drawn
//! dim and accepted with Tab.
//!
//! The writer types "Nau", the application recognises a name it knows, and the
//! editor shows "tilus" in the secondary text colour right after the caret. Tab
//! accepts it, Escape dismisses it, anything else goes on as usual.
//!
//! ## Never part of the document
//!
//! The suggestion is drawn and nothing else. It is not in the document, so it
//! is not saved, found, exported, copied, read out as the paragraph's text or
//! recorded in the undo history. text-document's transient edits would have
//! put it in the document's readable state, beside an input method's
//! composition, and any recorded write would have taken it back; this layer
//! lives on the view only. On acceptance the editor inserts nothing itself: it
//! tells the application, which inserts the text with its own formatting and
//! undo grouping.
//!
//! ## Lifetime
//!
//! A suggestion belongs to one caret position in one state of the document. It
//! is recorded with the caret and the document's
//! [`content_revision`](teksilo_text::text_document::TextDocument::content_revision)
//! and is gone, without the application's help, once:
//!
//! - the caret moves, or a selection opens;
//! - the text changes, unless the application sets a suggestion again before
//!   the next paint (see below);
//! - the editor loses focus, is parked (a tab switched away), turns read-only,
//!   or an input method starts composing.
//!
//! Each rule is checked where the suggestion is used (the paint pass, the
//! keys, the handle's queries), so every way the caret or the text can move is
//! covered, including ones this module never hears about.
//!
//! **Renewing it without flicker.** As the writer goes on typing the name, the
//! application sets the suggestion again for each new letter. The change and
//! the new suggestion meet before anything is drawn when the application sets
//! it from [`on_change`](super::RichTextEditor::on_change) or
//! [`on_text_inserted`](super::RichTextEditor::on_text_inserted): both run in
//! the frame that inserted the typing, with the editor free, before it paints.
//! An application that works from its own frame tick instead may run before
//! the editor's tick, and see the letter a frame late. For that case a letter
//! that is the suggestion's next one keeps the rest of it on screen (type "t"
//! under "tilus", "ilus" stays) until the end of the editor's next frame, by
//! which the application has set it again. A suggestion renewed within that
//! window with the same announcement is not announced again.
//!
//! ## Where it is drawn
//!
//! See [`teksilo_text::RichTextEngine::place_inline_run`]: in the format of the
//! text before the caret, on its baseline, only where nothing but whitespace
//! follows the caret on its line, where it fits before the right edge of the
//! text, in left-to-right text, and in a paragraph of the document's own column
//! (not in a table cell or a block quotation). Anywhere else it is kept but not
//! shown, and Tab and Escape do what they always do.

use std::rc::Rc;

use teksilo_core::event::{EventResponse, Key, Modifiers};
use teksilo_core::widget::EventContext;
use teksilo_text::{InlineRunPlacement, InlineRunRefusal, TypesetterGlyphQuad};

use super::policy::EditCommandKind;
use super::state::{EditorState, SharedState};

/// Text an application proposes after the caret, drawn dim and accepted with
/// Tab. See [`EditorHandle::set_inline_suggestion`](super::EditorHandle::set_inline_suggestion).
///
/// ```ignore
/// handle.set_inline_suggestion(
///     InlineSuggestion::new("tilus", tr!(suggestion_announcement(name = "Nautilus")))
///         .italic(true),
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineSuggestion {
    text: String,
    announcement: String,
    italic: bool,
}

impl InlineSuggestion {
    /// A suggestion showing `text` after the caret, and the sentence a screen
    /// reader speaks when it appears.
    ///
    /// `text` is one line: a suggestion holding a line break or another control
    /// character is refused. `announcement` is already localised and says
    /// what the suggestion is and how to take it ("Suggestion: Nautilus. Press
    /// Tab to accept"); the editor adds no words of its own.
    pub fn new(text: impl Into<String>, announcement: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            announcement: announcement.into(),
            italic: false,
        }
    }

    /// Draw the suggestion in italics, as the application will insert it.
    /// Without it the suggestion is drawn in the format of the text before
    /// the caret, italic or not.
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// The text shown after the caret.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What a screen reader is told when the suggestion appears.
    pub fn announcement(&self) -> &str {
        &self.announcement
    }

    /// Whether the suggestion is drawn in italics.
    pub fn is_italic(&self) -> bool {
        self.italic
    }

    /// This suggestion with its first `chars` characters taken off: what is
    /// left of it once the writer has typed them.
    fn without_first(&self, chars: usize) -> Self {
        Self {
            text: self.text.chars().skip(chars).collect(),
            announcement: self.announcement.clone(),
            italic: self.italic,
        }
    }
}

/// Called with the suggestion the writer accepted or dismissed.
pub(crate) type SuggestionCallback = Rc<dyn Fn(&InlineSuggestion, &mut EventContext)>;

/// A suggestion and the state of the editor it belongs to.
#[derive(Debug, Clone)]
struct Slot {
    suggestion: InlineSuggestion,
    /// The caret it was set at.
    caret: usize,
    /// The document's content revision when it was set.
    revision: u64,
    /// The document's length when it was set, in characters.
    characters: usize,
    /// Whether an editor frame has already seen the writer's letters typed
    /// into this suggestion, with the application not having set it again:
    /// the next frame's tick drops it.
    typed_through_seen: bool,
}

/// What became of a suggestion since it was set.
enum Standing {
    /// Nothing moved.
    Fresh,
    /// The writer typed its first `n` characters, and nothing else changed.
    TypedThrough(usize),
    /// Something else moved: it is gone.
    Gone,
}

/// The suggestion state an editor carries.
#[derive(Default)]
pub(crate) struct SuggestionState {
    slot: Option<Slot>,
    /// The announcement last spoken, so that a suggestion renewed as the
    /// writer types the same name is not announced again.
    announced: Option<String>,
    /// Set when the suggestion was lost to a change, which keeps
    /// [`announced`](Self::announced) until the end of the next editor frame:
    /// a suggestion set again by then is the same one, renewed.
    announced_grace: bool,
    /// See [`super::RichTextEditor::on_inline_suggestion_accepted`].
    pub(crate) on_accepted: Option<SuggestionCallback>,
    /// See [`super::RichTextEditor::on_inline_suggestion_dismissed`].
    pub(crate) on_dismissed: Option<SuggestionCallback>,
    /// The colour the paint pass last drew with, for a placement asked for
    /// outside it (a key, a query): the placement does not depend on it.
    color: [f32; 4],
    /// Where the suggestion was drawn by the last paint, in the body's
    /// coordinates, and how: for tests.
    #[cfg(test)]
    pub(crate) painted: Option<PaintedSuggestion>,
}

impl std::fmt::Debug for SuggestionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SuggestionState")
            .field("slot", &self.slot)
            .field("announced", &self.announced)
            .finish_non_exhaustive()
    }
}

/// What the last paint drew for the suggestion.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PaintedSuggestion {
    pub(crate) text: String,
    pub(crate) italic: bool,
    pub(crate) color: [f32; 4],
    pub(crate) placement: InlineRunPlacement,
    pub(crate) glyphs: usize,
}

/// Whether the editor can show a suggestion at all: it takes typing, has the
/// focus, holds no selection and no composition.
fn can_show(st: &EditorState) -> bool {
    !st.policy.is_read_only()
        && st
            .policy
            .command_filter
            .accepts(EditCommandKind::InsertChar)
        && st.has_focus
        && !st.cursor.has_selection()
        && !st.cursor.is_cell_selection()
        && !st.composition.is_live(&st.document)
}

fn standing(st: &EditorState, slot: &Slot) -> Standing {
    if !can_show(st) {
        return Standing::Gone;
    }
    let caret = st.cursor.position();
    if st.document.content_revision() == slot.revision {
        return if caret == slot.caret {
            Standing::Fresh
        } else {
            Standing::Gone
        };
    }
    // The text changed. Still the same suggestion if all that happened is the
    // writer typing its next letters at the caret.
    let typed = caret.saturating_sub(slot.caret);
    let length = slot.suggestion.text.chars().count();
    if caret <= slot.caret
        || typed >= length
        || st.document.character_count() != slot.characters + typed
    {
        return Standing::Gone;
    }
    let prefix: String = slot.suggestion.text.chars().take(typed).collect();
    match st.document.text_at(slot.caret, typed) {
        Ok(written) if written == prefix => Standing::TypedThrough(typed),
        _ => Standing::Gone,
    }
}

/// Drop the suggestion, saying whether there was one. `renewable` keeps its
/// announcement for a renewal by the end of the next frame.
fn drop_slot(st: &mut EditorState, renewable: bool) -> bool {
    let had = drop_slot_unpainted(st, renewable);
    if had {
        st.bump_paint();
    }
    had
}

/// [`drop_slot`] from the paint pass, which is already drawing the editor
/// without it and asks for no repaint.
fn drop_slot_unpainted(st: &mut EditorState, renewable: bool) -> bool {
    let had = st.inline_suggestion.slot.take().is_some();
    if had {
        if renewable {
            st.inline_suggestion.announced_grace = true;
        } else {
            st.inline_suggestion.announced = None;
            st.inline_suggestion.announced_grace = false;
        }
        st.engine.clear_inline_run();
        // The frame whose tick ends the window for renewing it.
        if let Some(request) = &st.frame_request {
            request.set(true);
        }
    }
    had
}

/// The suggestion as it stands now, what is left of it after the letters the
/// writer typed into it, or `None`, having dropped one that is gone.
pub(crate) fn current(st: &mut EditorState) -> Option<InlineSuggestion> {
    current_with(st, drop_slot)
}

fn current_with(
    st: &mut EditorState,
    drop: fn(&mut EditorState, bool) -> bool,
) -> Option<InlineSuggestion> {
    let slot = st.inline_suggestion.slot.as_ref()?;
    match standing(st, slot) {
        Standing::Fresh => Some(slot.suggestion.clone()),
        // Until the end of the editor frame after the letter's (see `tick`).
        Standing::TypedThrough(typed) => Some(slot.suggestion.without_first(typed)),
        Standing::Gone => {
            drop(st, true);
            None
        }
    }
}

/// Drop the suggestion if it is gone, asking for the repaint that takes it off
/// the screen: for a change that brings no repaint of its own (a new command
/// filter).
pub(crate) fn revalidate(st: &mut EditorState) {
    let _ = current(st);
}

/// Set `suggestion` at the caret. Returns whether it is shown.
pub(crate) fn set(st: &mut EditorState, suggestion: InlineSuggestion) -> bool {
    if !can_show(st) || suggestion.text.is_empty() {
        drop_slot(st, false);
        return false;
    }
    let caret = st.cursor.position();
    let revision = st.document.content_revision();
    let unchanged = st.inline_suggestion.slot.as_ref().is_some_and(|slot| {
        slot.suggestion == suggestion
            && slot.caret == caret
            && slot.revision == revision
            && !slot.typed_through_seen
    });
    if !unchanged {
        st.inline_suggestion.slot = Some(Slot {
            suggestion,
            caret,
            revision,
            characters: st.document.character_count(),
            typed_through_seen: false,
        });
        st.bump_paint();
        if let Some(request) = &st.frame_request {
            request.set(true);
        }
    }
    shown(st).is_some()
}

/// Remove the suggestion, as the application asked. Returns whether there was
/// one.
pub(crate) fn clear(st: &mut EditorState) -> bool {
    drop_slot(st, false)
}

/// Remove the suggestion because an input method started composing.
pub(crate) fn composition_started(st: &mut EditorState) {
    drop_slot(st, false);
}

/// The suggestion and where it is drawn, or `None` when there is none or it
/// cannot be shown where the caret is.
pub(crate) fn shown(st: &mut EditorState) -> Option<(InlineSuggestion, InlineRunPlacement)> {
    let suggestion = current(st)?;
    let color = st.inline_suggestion.color;
    place(st, &suggestion, color)
        .ok()
        .map(|placement| (suggestion, placement))
}

fn place(
    st: &mut EditorState,
    suggestion: &InlineSuggestion,
    color: [f32; 4],
) -> Result<InlineRunPlacement, InlineRunRefusal> {
    let position = st.cursor.position();
    let affinity = st.cursor_affinity;
    let EditorState {
        ref mut engine,
        ref document,
        ..
    } = *st;
    engine.place_inline_run(
        document,
        position,
        affinity,
        &suggestion.text,
        suggestion.italic,
        color,
    )
}

/// The editor frame's part: end the window in which letters typed into the
/// suggestion keep it, and forget the last announcement once the window for
/// renewing a lost suggestion has passed. Runs after the frame's typing went in.
pub(crate) fn tick(st: &mut EditorState) {
    if st.inline_suggestion.slot.is_none() {
        if std::mem::take(&mut st.inline_suggestion.announced_grace) {
            st.inline_suggestion.announced = None;
        }
        return;
    }
    st.inline_suggestion.announced_grace = false;
    let Some(slot) = st.inline_suggestion.slot.as_ref() else {
        return;
    };
    match standing(st, slot) {
        Standing::Fresh => {}
        Standing::TypedThrough(_) => {
            if slot.typed_through_seen {
                drop_slot(st, true);
            } else if let Some(slot) = st.inline_suggestion.slot.as_mut() {
                // Shown for one more frame, which is asked for, so that an
                // application on a frame tick of its own sees the letter and
                // sets the suggestion again before it goes.
                slot.typed_through_seen = true;
                if let Some(request) = &st.frame_request {
                    request.set(true);
                }
            }
        }
        // Left for the paint pass, which a change always brings: a
        // suggestion set again before it, from `on_change`, replaces it there
        // without a frame drawn in between.
        Standing::Gone => {}
    }
}

/// The paint pass's part: the suggestion's glyphs in `color`, placed after the
/// caret, and its announcement, the first time it is drawn. `None` when there
/// is nothing to draw.
pub(crate) fn paint(st: &mut EditorState, color: [f32; 4]) -> Option<Vec<TypesetterGlyphQuad>> {
    st.inline_suggestion.color = color;
    #[cfg(test)]
    {
        st.inline_suggestion.painted = None;
    }
    let Some(suggestion) = current_with(st, drop_slot_unpainted) else {
        st.engine.clear_inline_run();
        return None;
    };
    let Ok(placement) = place(st, &suggestion, color) else {
        return None;
    };
    let glyphs = st.engine.inline_run_glyphs()?;
    if st.inline_suggestion.announced.as_deref() != Some(suggestion.announcement.as_str()) {
        st.inline_suggestion.announced = Some(suggestion.announcement.clone());
        if !suggestion.announcement.is_empty()
            && let Some(announcer) = &st.announcer
        {
            announcer.announce(suggestion.announcement.clone());
        }
    }
    #[cfg(test)]
    {
        st.inline_suggestion.painted = Some(PaintedSuggestion {
            text: suggestion.text.clone(),
            italic: suggestion.italic,
            color,
            placement,
            glyphs: glyphs.len(),
        });
    }
    #[cfg(not(test))]
    let _ = placement;
    Some(glyphs)
}

/// Tab and Escape while a suggestion is shown: Tab accepts it and Escape
/// dismisses it, both without modifiers. `None` for any other key, or when
/// no suggestion is shown, which leaves the key to do what it always does.
///
/// The keyboard reaches this only after the application's shortcuts and its
/// `on_key_preview`s have passed the key on, so a shortcut bound to Tab or
/// Escape keeps it, and Ctrl+Tab, which carries a modifier, still leaves the
/// editor.
pub(crate) fn handle_key(
    state: &SharedState,
    key: &Key,
    modifiers: Modifiers,
    ctx: &mut EventContext,
) -> Option<EventResponse> {
    let accept = match key {
        Key::Tab => true,
        Key::Escape => false,
        _ => return None,
    };
    if modifiers != Modifiers::NONE {
        return None;
    }
    let (suggestion, callback) = {
        let mut st = state.borrow_mut();
        st.inline_suggestion.slot.as_ref()?;
        // Letters typed in this frame go in first: they may have been typed
        // into the suggestion, or have taken it away.
        if !st.pending_chars.is_empty() {
            super::frame_loop::catch_up_layout(&mut st);
        }
        let (suggestion, _) = shown(&mut st)?;
        drop_slot(&mut st, false);
        let callback = if accept {
            st.inline_suggestion.on_accepted.clone()
        } else {
            st.inline_suggestion.on_dismissed.clone()
        };
        (suggestion, callback)
    };
    if let Some(callback) = callback {
        callback(&suggestion, ctx);
    }
    ctx.request_frame();
    Some(EventResponse::Handled)
}
