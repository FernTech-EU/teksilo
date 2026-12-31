// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Keyboard dispatch: navigation, IME composition, and basic editing.
//!
//! Every branch is gated by the policy's command filter before it touches a
//! cursor, so a read-only viewer needs no `if read_only` anywhere — the filter
//! rejects the command and the key falls through to whatever else wants it.
//!
//! The code-flavoured *semantics* — auto-indent, smart Tab, comment toggling,
//! line duplication and movement, bracket handling — are not here. They arrive
//! in their own module, because they are the part that reads
//! [`CodeConfig`](super::CodeConfig) and this part must stay true for any
//! configuration, including none.
//!
//! # Multi-caret
//!
//! Navigation moves every caret. Two rules make that safe rather than
//! surprising:
//!
//! - Edits apply back-to-front (see `frame_loop::insert_at_every_caret`), so an
//!   insertion cannot invalidate the carets not yet handled.
//! - Carets that land on the same position after a move are merged. Without
//!   that, pressing Home with two carets on one line silently leaves two carets
//!   stacked at column 0, and the next keystroke types every character twice.

use teksilo_core::event::{EventResponse, Key, WidgetEvent};
use teksilo_core::shortcut::StandardEdit;

use crate::common::composition::position_after_commit;
use crate::editor_shortcuts::CodeShortcut;
use teksilo_core::widget::EventContext;
use teksilo_i18n::tr_widget;
use teksilo_text::CursorAffinity;
use teksilo_text::text_document::{MoveMode, MoveOperation, SelectionType, TextDocument};

use super::clipboard;
use super::completion::{self, Trigger};
use super::motion;
use super::policy::CodeCommand;
use super::semantics;
use super::state::{CodeEditorState, SharedState};
use super::sync_cursor_signals;
use crate::common::editor_runtime::CaretPolicy;
use crate::common::text_nav::{CaretStep, LineStep, caret_step, deletes_word, line_step};
use crate::common::word_step;
use crate::common::wrapped_caret::{affinity_after_step, is_soft_wrap};

/// What the dispatch decided, so the epilogue knows what to preserve.
#[derive(Copy, Clone, PartialEq, Eq)]
enum KeyAction {
    /// Handled; the sticky vertical column is now meaningless.
    ClearPreferredX,
    /// Handled; keep the sticky column (vertical motion).
    KeepPreferredX,
    /// Not ours.
    Unhandled,
}

pub(super) fn handle_key(
    state: &SharedState,
    event: &WidgetEvent,
    ctx: &mut EventContext,
) -> EventResponse {
    if let WidgetEvent::ImeComposition {
        text, replacement, ..
    } = event
    {
        return handle_ime_composition(state, ctx, text, replacement.as_ref());
    }
    if let WidgetEvent::ImeCommit {
        text, replacement, ..
    } = event
    {
        // The commit of a composition takes its place; text with no
        // composition before it is batched like typing, or replaces the
        // range the input system named.
        let composing = {
            let mut guard = state.borrow_mut();
            let st = &mut *guard;
            st.composition.reconcile(&st.document);
            st.composition.is_held(&st.document)
        };
        if let Some(range) = replacement {
            if composing {
                // A range the commit names is read against the text without
                // the composition.
                let mut guard = state.borrow_mut();
                let st = &mut *guard;
                st.composition.cancel(&st.document);
            }
            return replace_from_input_system(state, ctx, text, range.clone());
        }
        if composing {
            return commit_composition(state, ctx, text);
        }
        return push_pending_chars(state, ctx, text);
    }

    let WidgetEvent::KeyDown {
        key,
        modifiers,
        text,
        ..
    } = event
    else {
        return EventResponse::Ignored;
    };

    // A key after a composition's empty update, where its commit would have
    // been: the input method cancelled it.
    if settle_cancelled_composition(&mut state.borrow_mut()) {
        ctx.request_frame();
    }
    // A key the text service passed on while the composition it writes is
    // open ends that composition first, its text kept, as a native edit
    // control's does.
    super::input_document::finish_written_composition(state, ctx);

    let shift = modifiers.shift();
    // The platform accelerator — ⌘ on macOS, Ctrl elsewhere — so one chord
    // table serves every platform.
    let ctrl = modifiers.command();
    let alt = modifiers.alt();

    // A key that types text joins the batch the frame inserts, so a burst of
    // typing stays one insertion. Any other key acts on the text as typed: the
    // batch goes in first, at every caret, and is laid out, because Home, End,
    // the vertical moves and the pages read the lines from the layout.
    let types_text = !ctrl
        && text
            .as_deref()
            .is_some_and(|t| t.chars().any(|c| !c.is_control()));
    if !types_text && !state.borrow().pending_chars.is_empty() {
        super::frame_loop::catch_up_layout(&mut state.borrow_mut());
    }
    let mode = if shift {
        MoveMode::KeepAnchor
    } else {
        MoveMode::MoveAnchor
    };

    // Ctrl+Space always requests completion, open or not. Physical Control is
    // accepted here on every platform: ⌘Space belongs to Spotlight and never
    // reaches an app, so the accelerator form alone would leave forced
    // completion unreachable on macOS.
    if (ctrl || modifiers.ctrl()) && matches!(key, Key::Space) {
        completion::react(state, ctx, Trigger::Forced);
        return EventResponse::Handled;
    }

    // Tab indents here, so Tab cannot also be the way out; Ctrl+Tab and
    // Ctrl+Shift+Tab are (WCAG 2.1.2). Left unhandled, they reach the tree's
    // own Tab handling, which moves focus on or back. Physical Control as well
    // as the accelerator: ⌘⇥ is the macOS application switcher and never
    // arrives, so ⌃⇥ is the chord there too. The same rule as `RichTextEditor`'s
    // `tab_escape` and `TableView`'s cell grid; [`tab_escape_hint`] tells a
    // reader about it.
    if matches!(key, Key::Tab) && (ctrl || modifiers.ctrl()) {
        return EventResponse::Ignored;
    }

    // While the completion popup is open it owns navigation, accept, and
    // dismiss; other keys fall through to ordinary editing and re-filter it
    // afterwards. The editor keeps focus throughout — the popup is a detached
    // overlay, so these keys never reach it by bubbling; the editor drives it.
    if state.borrow().completion.is_open() {
        match key {
            Key::ArrowDown if !ctrl && !alt => {
                completion::move_selection(state, 1);
                ctx.request_frame();
                return EventResponse::Handled;
            }
            Key::ArrowUp if !ctrl && !alt => {
                completion::move_selection(state, -1);
                ctx.request_frame();
                return EventResponse::Handled;
            }
            Key::PageDown => {
                completion::move_selection(state, 5);
                ctx.request_frame();
                return EventResponse::Handled;
            }
            Key::PageUp => {
                completion::move_selection(state, -5);
                ctx.request_frame();
                return EventResponse::Handled;
            }
            // `modifiers.ctrl()` as well as the accelerator: a ⌃-modified Tab
            // belongs to focus navigation on every platform, macOS included, so
            // the popup must not swallow it.
            Key::Enter | Key::Tab if !shift && !ctrl && !modifiers.ctrl() => {
                completion::accept_selected(state, ctx);
                return EventResponse::Handled;
            }
            Key::Escape => {
                completion::dismiss_suppress(state, ctx);
                return EventResponse::Handled;
            }
            _ => {}
        }
    }

    let action = {
        let mut st = state.borrow_mut();
        let filter = st.policy.command_filter;

        match key {
            // --- Code semantics (config-driven) ---
            //
            // Placed first so the Alt / Ctrl+Alt arrow chords are claimed here
            // before the plain-navigation arrows below would swallow them. Each
            // is gated by its own command so a read-only viewer rejects the
            // mutating ones and the chord falls through — Alt+Up in a viewer is
            // just Up, which the navigation arm then handles.
            Key::ArrowUp if ctrl && alt && filter.accepts(CodeCommand::AddCaretAbove) => {
                semantics::add_caret_above(&mut st);
                KeyAction::KeepPreferredX
            }
            Key::ArrowDown if ctrl && alt && filter.accepts(CodeCommand::AddCaretBelow) => {
                semantics::add_caret_below(&mut st);
                KeyAction::KeepPreferredX
            }
            Key::ArrowUp if alt && filter.accepts(CodeCommand::MoveLineUp) => {
                semantics::move_lines(&mut st, semantics::MoveDir::Up);
                KeyAction::ClearPreferredX
            }
            Key::ArrowDown if alt && filter.accepts(CodeCommand::MoveLineDown) => {
                semantics::move_lines(&mut st, semantics::MoveDir::Down);
                KeyAction::ClearPreferredX
            }
            Key::Tab if !shift && st.tab_consumed(false) => {
                semantics::indent_or_tab(&mut st);
                KeyAction::ClearPreferredX
            }
            Key::Tab if shift && st.tab_consumed(true) => {
                semantics::dedent(&mut st);
                KeyAction::ClearPreferredX
            }
            // Comment and duplicate are the `code.*` actions
            // (`run_code_shortcut`), not keys, so the user can rebind them.

            // Select-all, the clipboard and undo / redo are not keys here:
            // they arrive as the `edit.*` actions `run_standard_edit` serves,
            // so the user can rebind them.

            // --- Horizontal ---
            // The motion comes from `common::text_nav`, not from a bare "is
            // the accelerator held?": on macOS word-jump is ⌥←/→ and ⌘←/→
            // reaches the line edge, which no single boolean can say.
            Key::ArrowLeft if filter.accepts(horizontal_command(caret_step(*modifiers), false)) => {
                match caret_step(*modifiers) {
                    CaretStep::LineEdge => smart_home(&mut st, mode),
                    CaretStep::Word => step_every_caret(&mut st, MoveOperation::WordLeft, mode),
                    CaretStep::Character => step_every_caret(&mut st, MoveOperation::Left, mode),
                }
                KeyAction::ClearPreferredX
            }
            Key::ArrowRight if filter.accepts(horizontal_command(caret_step(*modifiers), true)) => {
                let op = match caret_step(*modifiers) {
                    CaretStep::LineEdge => None,
                    CaretStep::Word => Some(MoveOperation::WordRight),
                    CaretStep::Character => Some(MoveOperation::Right),
                };
                match op {
                    Some(op) => step_every_caret(&mut st, op, mode),
                    None => motion::move_to_line_end(&mut st, mode),
                }
                KeyAction::ClearPreferredX
            }

            // --- Vertical ---
            // ⌘↑/↓ reaches the document edges on macOS. ⌥↑/↓ stays on
            // move-line here rather than becoming a paragraph motion: that is
            // the binding every code editor ships, on macOS too, and it is
            // matched below.
            Key::ArrowUp
                if matches!(line_step(*modifiers), LineStep::Document)
                    && filter.accepts(CodeCommand::MoveDocStart) =>
            {
                st.clear_extra_carets();
                st.cursor.move_position(MoveOperation::Start, mode, 1);
                KeyAction::ClearPreferredX
            }
            Key::ArrowDown
                if matches!(line_step(*modifiers), LineStep::Document)
                    && filter.accepts(CodeCommand::MoveDocEnd) =>
            {
                st.clear_extra_carets();
                st.cursor.move_position(MoveOperation::End, mode, 1);
                KeyAction::ClearPreferredX
            }
            Key::ArrowUp if filter.accepts(CodeCommand::MoveUp) => {
                motion::move_vertically(&mut st, -1, false, mode);
                KeyAction::KeepPreferredX
            }
            Key::ArrowDown if filter.accepts(CodeCommand::MoveDown) => {
                motion::move_vertically(&mut st, 1, false, mode);
                KeyAction::KeepPreferredX
            }
            Key::PageUp if filter.accepts(CodeCommand::PageUp) => {
                motion::move_vertically(&mut st, -1, true, mode);
                KeyAction::KeepPreferredX
            }
            Key::PageDown if filter.accepts(CodeCommand::PageDown) => {
                motion::move_vertically(&mut st, 1, true, mode);
                KeyAction::KeepPreferredX
            }

            // --- Line / document edges ---
            Key::Home if ctrl && filter.accepts(CodeCommand::MoveDocStart) => {
                st.clear_extra_carets();
                st.cursor.move_position(MoveOperation::Start, mode, 1);
                KeyAction::ClearPreferredX
            }
            Key::Home if filter.accepts(CodeCommand::MoveLineStart) => {
                smart_home(&mut st, mode);
                KeyAction::ClearPreferredX
            }
            Key::End if ctrl && filter.accepts(CodeCommand::MoveDocEnd) => {
                st.clear_extra_carets();
                st.cursor.move_position(MoveOperation::End, mode, 1);
                KeyAction::ClearPreferredX
            }
            Key::End if filter.accepts(CodeCommand::MoveLineEnd) => {
                motion::move_to_line_end(&mut st, mode);
                KeyAction::ClearPreferredX
            }

            // --- Carets ---
            Key::Escape => {
                // Only claim Escape when there is something to collapse;
                // otherwise it must reach the dialog or popover that wants it.
                if st.clear_extra_carets() {
                    KeyAction::ClearPreferredX
                } else {
                    KeyAction::Unhandled
                }
            }

            // --- Deletion ---
            Key::Backspace if filter.accepts(CodeCommand::DeletePrev) => {
                // Backspace between an empty auto-closed pair (`(|)`) deletes
                // both in one keystroke; otherwise the ordinary delete runs.
                // Never on a word-delete, which is a different verb.
                let word = deletes_word(*modifiers);
                if !word && semantics::try_pair_backspace(&mut st) {
                    KeyAction::ClearPreferredX
                } else {
                    delete_at_every_caret(&mut st, Direction::Backward, word);
                    KeyAction::ClearPreferredX
                }
            }
            Key::Delete if filter.accepts(CodeCommand::DeleteNext) => {
                delete_at_every_caret(&mut st, Direction::Forward, deletes_word(*modifiers));
                KeyAction::ClearPreferredX
            }

            // --- Newline ---
            //
            // Routed through the semantics layer, which carries the line's
            // indentation and opens a bracket block where the caret sits between
            // a pair. With neither configured it is a plain break, so this is
            // correct with no config at all.
            Key::Enter if filter.accepts(CodeCommand::InsertNewline) => {
                semantics::newline(&mut st);
                KeyAction::ClearPreferredX
            }

            // --- Printable input ---
            _ => {
                if ctrl {
                    // A Ctrl-chord we do not know is somebody else's shortcut.
                    KeyAction::Unhandled
                } else if let Some(t) = text.as_deref() {
                    if filter.accepts(CodeCommand::InsertChar) {
                        // Strip control characters: a Tab or newline arriving as
                        // `text` must go through its own handler, not be typed
                        // in literally.
                        let clean: String = t.chars().filter(|c| !c.is_control()).collect();
                        if clean.is_empty() {
                            KeyAction::Unhandled
                        } else if semantics::wants_bracket_handling(&st, &clean) {
                            // A configured bracket with auto-closing on takes the
                            // document-aware path (auto-close / type-over /
                            // surround); everything else stays on the batched
                            // fast path, so plain typing pays nothing.
                            let ch = clean.chars().next().expect("non-empty");
                            semantics::type_bracket_char(&mut st, ch);
                            KeyAction::ClearPreferredX
                        } else {
                            st.pending_chars.push_str(&clean);
                            KeyAction::ClearPreferredX
                        }
                    } else {
                        KeyAction::Unhandled
                    }
                } else {
                    KeyAction::Unhandled
                }
            }
        }
    };

    let response = finish_key_action(state, ctx, action);

    // Re-evaluate completion after a handled edit or move. `react` is a no-op
    // without a provider, and only *typing* (or Ctrl+Space, handled above) opens
    // a closed popup — an edit or move merely updates or dismisses an open one.
    if action != KeyAction::Unhandled
        && let Some(trigger) = completion_trigger(key, ctrl)
    {
        completion::react(state, ctx, trigger);
    }

    response
}

/// Whether one of the standard edit commands has anything to act on in the
/// editor now, which is what greys its menu rows: a command the policy's
/// filter accepts, and for Copy, Cut and Select All some text (with no
/// selection, Copy and Cut take the caret's line), for Undo and Redo some
/// history that way. Never asked by a dispatch, which runs
/// [`run_standard_edit`] whatever this answers. `true` while the state is
/// borrowed, the answer from before there was a question.
pub(super) fn standard_edit_available(state: &SharedState, command: StandardEdit) -> bool {
    let Ok(st) = state.try_borrow() else {
        return true;
    };
    let filter = st.policy.command_filter;
    let has_text = st.document.character_count() > 0;
    match command {
        StandardEdit::Copy => filter.accepts(CodeCommand::Copy) && has_text,
        StandardEdit::Cut => filter.accepts(CodeCommand::Cut) && has_text,
        StandardEdit::Paste | StandardEdit::PastePlain => filter.accepts(CodeCommand::Paste),
        StandardEdit::SelectAll => filter.accepts(CodeCommand::SelectAll) && has_text,
        StandardEdit::Undo => filter.accepts(CodeCommand::Undo) && st.document.can_undo(),
        StandardEdit::Redo => filter.accepts(CodeCommand::Redo) && st.document.can_redo(),
        _ => false,
    }
}

/// Whether the editor declines a standard edit command now, which passes the
/// intent on to an ancestor's action and then to the plain key: a command
/// the policy's filter rejects (Cut, Paste, Undo and Redo in a read-only
/// viewer), and with `empty_history_passes_on` (the tree's
/// [`TextSurfaces::set_empty_history_passes_on`](teksilo_core::text_surface::TextSurfaces::set_empty_history_passes_on))
/// Undo with nothing to undo and Redo with nothing to redo.
/// [`run_standard_edit`] declines exactly these, and a menu row asks this to
/// know whether the editor is where its command stops. `false` while the
/// state is borrowed.
pub(super) fn standard_edit_passes_on(
    state: &SharedState,
    command: StandardEdit,
    empty_history_passes_on: bool,
) -> bool {
    state
        .try_borrow()
        .is_ok_and(|st| declines(&st, command, empty_history_passes_on))
}

fn declines(st: &CodeEditorState, command: StandardEdit, empty_history_passes_on: bool) -> bool {
    let filter = st.policy.command_filter;
    let kind = match command {
        StandardEdit::SelectAll => CodeCommand::SelectAll,
        StandardEdit::Copy => CodeCommand::Copy,
        StandardEdit::Cut => CodeCommand::Cut,
        StandardEdit::Paste | StandardEdit::PastePlain => CodeCommand::Paste,
        StandardEdit::Undo => CodeCommand::Undo,
        StandardEdit::Redo => CodeCommand::Redo,
        _ => return true,
    };
    !filter.accepts(kind)
        || (empty_history_passes_on
            && match command {
                StandardEdit::Undo => !st.document.can_undo(),
                StandardEdit::Redo => !st.document.can_redo(),
                _ => false,
            })
}

/// Whether the editor takes `command` at all, from any route: what its keys
/// take, by the same rule ([`declines`], the command filter). `TextSurface::accepts`
/// answers with it, and the surface's own commands obey it, so a routed command
/// and the key agree.
pub(super) fn accepts_standard_edit(st: &CodeEditorState, command: StandardEdit) -> bool {
    !declines(st, command, false)
}

/// Run one of the standard edit commands, as its `edit.*` action does.
///
/// Returns whether it ran: it declines what [`standard_edit_passes_on`] says
/// it does, which passes the intent on.
pub(super) fn run_standard_edit(
    state: &SharedState,
    command: StandardEdit,
    empty_history_passes_on: bool,
    ctx: &mut EventContext,
) -> bool {
    // A command that edits the text ends a composition in progress first, its
    // text kept, as a click elsewhere does (see `finish_composition`). Left
    // alive, the edit would take the composition out of the text while the
    // input method still held it, and its next update would bring it back at
    // the caret. The keys, the native menu and a menu row all come here.
    if crate::common::standard_edit::edits_text(command)
        && !declines(&state.borrow(), command, false)
    {
        finish_composition(state, ctx);
    }
    {
        let mut st = state.borrow_mut();
        // After what was typed before the command in this frame.
        super::frame_loop::flush_pending_chars(&mut st);
        if declines(&st, command, empty_history_passes_on) {
            return false;
        }
        match command {
            StandardEdit::SelectAll => {
                // No escalation ladder: that is a rich-text affordance for
                // climbing out of a table cell, and there are no cells here.
                st.clear_extra_carets();
                st.cursor.select(SelectionType::Document);
            }
            // Copy is not a mutation, so a read-only viewer's filter accepts
            // it (and rejects Cut / Paste). With no selection, Copy and Cut
            // act on the whole current line — the desktop convention.
            StandardEdit::Copy => {
                clipboard::copy(&st, ctx);
            }
            StandardEdit::Cut => {
                clipboard::cut(&mut st, ctx);
            }
            // Code has no formatting to strip.
            StandardEdit::Paste | StandardEdit::PastePlain => {
                clipboard::paste(&mut st, ctx);
            }
            StandardEdit::Undo => history_step(&mut st, HistoryStep::Undo),
            StandardEdit::Redo => history_step(&mut st, HistoryStep::Redo),
            _ => return false,
        }
    }
    finish_key_action(state, ctx, KeyAction::ClearPreferredX);
    clipboard::publish_primary_selection(&mut state.borrow_mut(), ctx);
    // Every one of these changed the document or the selection, so an open
    // completion popup re-evaluates (and dismisses) as after any edit.
    completion::react(state, ctx, Trigger::Edited);
    true
}

/// What follows an edit a pointer made at the caret (a middle-click paste):
/// the same as after a paste from the keyboard.
pub(super) fn finish_edit_from_pointer(state: &SharedState, ctx: &mut EventContext) {
    finish_key_action(state, ctx, KeyAction::ClearPreferredX);
    completion::react(state, ctx, Trigger::Edited);
}

/// Which way [`history_step`] goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum HistoryStep {
    Undo,
    Redo,
}

/// Undo or redo one step, and show the caret on the line its text is on now.
///
/// Undoing text under several carets would leave them pointing at offsets the
/// undone edit invented, so the extra carets go first. With nothing to undo
/// (or redo) nothing moves, so they stay, and so does the caret's side of a
/// wrap: End on a wrapped line shows it at the end of that line, and an undo
/// that did nothing showed it at the start of the next one.
///
/// The document puts the caret back at a position, and a position on a soft
/// wrap is on two lines. The caret is put at the start of the next line, as
/// after a step or a removal ([`affinity_after_step`]): undoing a Backspace at
/// the start of a wrapped line otherwise showed the caret at the end of the
/// line above, and a reader asked for the caret's line read that line.
/// text-document keeps no affinity in its history, so an edit made at the end
/// of a wrapped line (after End) comes back at the start of the next one: the
/// same position, on the line after.
///
/// The layout is stale after the step, so it is brought up to date first.
pub(super) fn history_step(st: &mut CodeEditorState, step: HistoryStep) {
    let steps = history_has_step(&st.document, step);
    if steps {
        st.clear_extra_carets();
    }
    let _ = match step {
        HistoryStep::Undo => st.document.undo(),
        HistoryStep::Redo => st.document.redo(),
    };
    if steps {
        super::frame_loop::catch_up_layout(st);
        st.cursor_affinity = affinity_after_step(&st.engine, st.shown_caret());
    }
}

/// Whether `step` would change `document`: a step is on its stack, or text a
/// composition wrote, which every undo and redo takes out first, is there.
/// Asked before the step: after it, the stack has moved.
fn history_has_step(document: &TextDocument, step: HistoryStep) -> bool {
    document.has_transient_edits()
        || match step {
            HistoryStep::Undo => document.can_undo(),
            HistoryStep::Redo => document.can_redo(),
        }
}

/// Run one of the editor's own [`CodeShortcut`] commands, as its `code.*`
/// action does. Returns whether it ran: a command the filter rejects (both,
/// in a read-only viewer) is declined and passed on.
pub(super) fn run_code_shortcut(
    state: &SharedState,
    command: CodeShortcut,
    ctx: &mut EventContext,
) -> bool {
    // Both edit the text, so a composition in progress ends first, its text
    // kept, as for an edit command (see `run_standard_edit`).
    let runs = {
        let filter = state.borrow().policy.command_filter;
        match command {
            CodeShortcut::ToggleComment => filter.accepts(CodeCommand::ToggleLineComment),
            CodeShortcut::Duplicate => filter.accepts(CodeCommand::DuplicateSelection),
        }
    };
    if runs {
        finish_composition(state, ctx);
    }
    {
        let mut st = state.borrow_mut();
        let filter = st.policy.command_filter;
        match command {
            CodeShortcut::ToggleComment if filter.accepts(CodeCommand::ToggleLineComment) => {
                semantics::toggle_line_comment(&mut st);
            }
            CodeShortcut::Duplicate if filter.accepts(CodeCommand::DuplicateSelection) => {
                semantics::duplicate(&mut st);
            }
            _ => return false,
        }
    }
    finish_key_action(state, ctx, KeyAction::ClearPreferredX);
    // Both changed the document, so an open completion popup re-evaluates.
    completion::react(state, ctx, Trigger::Edited);
    true
}

/// The shared tail of a handled key or command: what `action` says about the
/// sticky column, then the caret-moved epilogue.
fn finish_key_action(
    state: &SharedState,
    ctx: &mut EventContext,
    action: KeyAction,
) -> EventResponse {
    match action {
        KeyAction::Unhandled => EventResponse::Ignored,
        KeyAction::ClearPreferredX => {
            state.borrow_mut().preferred_x = None;
            caret_moved(state, ctx)
        }
        KeyAction::KeepPreferredX => caret_moved(state, ctx),
    }
}

/// What a reader is told about leaving an editor that takes Tab: the two
/// chords [`handle_key`] leaves to focus traversal, named as this platform and
/// locale name keys. The accessibility walk puts it in the text node's
/// description, which AT-SPI, UIA and macOS all read; none of the three
/// adapters exports `keyboard_shortcut`. (The tree copies a node's
/// `keyboard_shortcut` into its description for that reason, but a bare
/// chord says nothing about leaving, so the editor sets prose instead and no
/// `keyboard_shortcut`.)
pub(super) fn tab_escape_hint() -> String {
    let (next, previous) = crate::common::editor_runtime::tab_escape_chords();
    tr_widget!(code_editor_tab_escape_hint(
        next = next,
        previous = previous
    ))
    .resolve_now()
}

/// How a handled key should drive completion, or `None` for keys that never do
/// (Enter/Tab when the popup is closed).
///
/// Ctrl-chords are **not** ignored: add-caret changes the selection (as do
/// the `edit.*` and `code.*` commands, which [`run_standard_edit`] and
/// [`run_code_shortcut`] re-evaluate themselves), so an open popup
/// must re-evaluate against the new state (and dismiss) — otherwise a following
/// Enter would accept a stale suggestion against the wrong range. Ctrl+Space is
/// handled earlier and never reaches here.
fn completion_trigger(key: &Key, ctrl: bool) -> Option<Trigger> {
    Some(match key {
        Key::Backspace | Key::Delete | Key::Space => Trigger::Edited,
        Key::ArrowLeft
        | Key::ArrowRight
        | Key::Home
        | Key::End
        | Key::ArrowUp
        | Key::ArrowDown
        | Key::PageUp
        | Key::PageDown => Trigger::Moved,
        // Any other Ctrl-chord that got here edited or moved; treat as an edit.
        _ if ctrl => Trigger::Edited,
        _ if key.to_char().is_some() => Trigger::Typed,
        _ => return None,
    })
}

/// The command a horizontal arrow resolves to, so the policy filter is asked
/// about the motion that will actually run — a `MoveWordLeft` veto has to bite
/// on ⌥← the same way it bites on Ctrl+←.
///
/// Split from the chord-reading so the table stays testable on any host; only
/// [`caret_step`] itself is platform-dependent.
fn horizontal_command(step: CaretStep, forward: bool) -> CodeCommand {
    match (step, forward) {
        (CaretStep::Character, false) => CodeCommand::MoveLeft,
        (CaretStep::Character, true) => CodeCommand::MoveRight,
        (CaretStep::Word, false) => CodeCommand::MoveWordLeft,
        (CaretStep::Word, true) => CodeCommand::MoveWordRight,
        (CaretStep::LineEdge, false) => CodeCommand::MoveLineStart,
        (CaretStep::LineEdge, true) => CodeCommand::MoveLineEnd,
    }
}

/// Shared tail for every handled key: reveal the caret, keep the OS IME window
/// under it, publish the signals, and ask for a frame.
fn caret_moved(state: &SharedState, ctx: &mut EventContext) -> EventResponse {
    ensure_caret_visible(state);
    sync_cursor_signals(state);
    report_ime_cursor_area(state, ctx);
    ctx.request_frame();
    EventResponse::Handled
}

// --- Caret motion ---------------------------------------------------------

/// Move every caret, then merge any that collided.
fn move_every_caret(st: &mut CodeEditorState, op: MoveOperation, mode: MoveMode) {
    word_step::move_cursor(&st.document, &st.cursor, op, mode);
    for c in &st.extra_carets {
        word_step::move_cursor(&st.document, c, op, mode);
    }
    st.merge_collided_carets();
}

/// Left or Right, by a character or a word.
///
/// A character step with a selection goes to the selection's end in that
/// direction, and no further. Forward from the end of a wrapped line, where End
/// puts the caret, crosses to the start of the next line at the same position.
/// A step that lands on a wrap is at the start of the next line, from either
/// direction, so no line's first character is skipped. Only the primary caret
/// has an affinity.
fn step_every_caret(st: &mut CodeEditorState, op: MoveOperation, mode: MoveMode) {
    let by_character = matches!(op, MoveOperation::Left | MoveOperation::Right);
    let forward = matches!(op, MoveOperation::Right);
    if by_character && mode == MoveMode::MoveAnchor {
        if st.extra_carets.is_empty()
            && !st.cursor.has_selection()
            && forward
            && st.cursor_affinity == CursorAffinity::Downstream
            && is_soft_wrap(&st.engine, st.shown_caret())
        {
            st.cursor_affinity = CursorAffinity::Upstream;
            return;
        }
        for i in 0..=st.extra_carets.len() {
            let c = caret_at(st, i);
            if c.has_selection() {
                let target = if forward {
                    c.selection_end()
                } else {
                    c.selection_start()
                };
                c.set_position(target, MoveMode::MoveAnchor);
            } else {
                c.move_position(op, mode, 1);
            }
        }
        st.merge_collided_carets();
    } else {
        move_every_caret(st, op, mode);
    }
    st.cursor_affinity = affinity_after_step(&st.engine, st.shown_caret());
}

/// Home: to the first non-whitespace character, or to column 0 if already
/// there.
///
/// The near-universal code-editor behaviour, and genuinely useful rather than
/// clever: indented code's *content* starts at the indent, so that is where the
/// caret is wanted nine times out of ten — but column 0 must stay reachable for
/// re-indenting. Needs no language knowledge, so it lives here rather than with
/// the configured semantics.
///
/// In a wrapped line Home on a continuation goes to that visual line's start.
///
/// Derived from the caret's position rather than a remembered flag.
///
/// This matters with several carets: a stored "last Home went to the indent"
/// bit is a single bit for a set of carets that can each be somewhere
/// different, so it would drive them all off whatever the *primary* happened to
/// be doing. Deriving per caret, each one toggles about its own line, and the
/// rule survives the caret being moved by anything else — a click, a
/// programmatic jump — with no flag to fall out of sync.
fn smart_home(st: &mut CodeEditorState, mode: MoveMode) {
    let count = 1 + st.extra_carets.len();
    let targets: Vec<usize> = (0..count)
        .map(|i| {
            let caret = if i == 0 {
                &st.cursor
            } else {
                &st.extra_carets[i - 1]
            };
            let shown = st.shown_selection(caret).1;
            let affinity = if i == 0 {
                st.cursor_affinity
            } else {
                CursorAffinity::Downstream
            };
            home_target(st, caret.position(), shown, affinity)
        })
        .collect();
    for (i, t) in targets.into_iter().enumerate() {
        caret_at(st, i).set_position(t, mode);
    }
    if st.engine.has_full_layout() {
        // A caret sent to the start of a wrapped line belongs to that line,
        // not to the end of the one above it.
        let pos = st.shown_caret();
        let continuation = matches!(
            st.engine.visual_line_range_at(pos, CursorAffinity::Downstream),
            Some((_, end)) if end == pos
        );
        st.cursor_affinity = if continuation {
            CursorAffinity::Upstream
        } else {
            CursorAffinity::Downstream
        };
    }
    st.merge_collided_carets();
}

/// Where Home should land a caret currently at `pos` (`shown` in the layout,
/// seen with `affinity`).
///
/// On the second or later visual line of a soft-wrapped line, at that visual
/// line's start. Otherwise at the first non-whitespace character, or at
/// column 0 if the caret is already there. A line with no indent has both in
/// the same place, so it is simply column 0.
///
/// Asks the document for the *one block* containing the line's start rather
/// than reading the whole text. One block is one line here, so the block's
/// `position` is the line start and its `text` is the line, which is all the
/// question needs.
///
/// The first version of this read `to_plain_text()` and collected the entire
/// document into a `Vec<char>`, three times per caret (the two helpers each did
/// it, and one called the other). Measured at 20k lines: 58 µs per copy → 174 µs
/// per caret per keypress, 870 µs at five carets, and worse from cold since any
/// edit invalidates the text cache — so Home right after typing paid a full
/// re-serialization of the document to find where one line started. Held Home
/// at key-repeat made that visible.
fn home_target(st: &CodeEditorState, pos: usize, shown: usize, affinity: CursorAffinity) -> usize {
    let visual_start = st
        .engine
        .has_full_layout()
        .then(|| st.engine.visual_line_range_at(shown, affinity))
        .flatten()
        .map(|(start, _)| st.document_position(start));
    // Highlights are irrelevant to counting whitespace, and asking for them
    // would make the snapshot do more work.
    let Some(block) = st
        .document
        .snapshot_block_at_position_without_highlights(visual_start.unwrap_or(pos))
    else {
        return pos;
    };
    if let Some(start) = visual_start
        && start > block.position
    {
        return start;
    }
    let line_start = block.position;
    let indent_col = leading_whitespace_columns(&block.text);
    let indent_pos = line_start + indent_col;
    if pos == indent_pos {
        line_start
    } else {
        indent_pos
    }
}

/// Count of leading whitespace characters, or 0 for a line that is entirely
/// whitespace — a blank line has no content to stop at, so Home has nowhere to
/// go but column 0.
fn leading_whitespace_columns(line: &str) -> usize {
    let indent = line.chars().take_while(|c| c.is_whitespace()).count();
    if indent == line.chars().count() {
        0
    } else {
        indent
    }
}

// --- Editing --------------------------------------------------------------

#[derive(Copy, Clone, PartialEq, Eq)]
enum Direction {
    Backward,
    Forward,
}

/// Delete at every caret, back-to-front so earlier deletions cannot invalidate
/// the carets not yet handled. One undo step for the whole batch.
fn delete_at_every_caret(st: &mut CodeEditorState, dir: Direction, by_word: bool) {
    let multi = !st.extra_carets.is_empty();
    let affinity = affinity_after_delete(st, dir, by_word);
    if multi {
        st.cursor.begin_edit_block();
    }

    let mut order: Vec<usize> = (0..=st.extra_carets.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(caret_pos(st, i)));
    for i in order {
        delete_one(st, i, dir, by_word);
    }

    if multi {
        st.cursor.end_edit_block();
    }
    st.merge_collided_carets();
    st.cursor_affinity = affinity;
}

/// The affinity the primary caret has after a removal, read from the layout
/// before it. A removal that lands on a wrap leaves the caret at the start of
/// the next line, where the text after it is, as a step does. Delete with
/// nothing selected does not move the caret, so it stays on the line it is on.
fn affinity_after_delete(st: &CodeEditorState, dir: Direction, by_word: bool) -> CursorAffinity {
    if !st.extra_carets.is_empty() {
        return CursorAffinity::Downstream;
    }
    let landing = if st.cursor.has_selection() {
        st.cursor.selection_start()
    } else {
        match (dir, by_word) {
            (Direction::Forward, _) => return st.cursor_affinity,
            (Direction::Backward, false) => st.cursor.position().saturating_sub(1),
            (Direction::Backward, true) => {
                let trial = st.cursor.clone();
                trial.move_position(MoveOperation::WordLeft, MoveMode::MoveAnchor, 1);
                trial.position()
            }
        }
    };
    affinity_after_step(&st.engine, st.shown_position(landing))
}

fn delete_one(st: &mut CodeEditorState, i: usize, dir: Direction, by_word: bool) {
    let document = st.document.clone();
    let c = caret_at(st, i);
    if by_word && !c.has_selection() {
        let op = match dir {
            Direction::Backward => MoveOperation::WordLeft,
            Direction::Forward => MoveOperation::WordRight,
        };
        word_step::move_cursor(&document, c, op, MoveMode::KeepAnchor);
    }
    if c.has_selection() {
        let _ = c.remove_selected_text();
        return;
    }
    match dir {
        Direction::Backward => {
            let _ = c.delete_previous_char();
        }
        Direction::Forward => {
            let _ = c.delete_char();
        }
    }
}

fn caret_pos(st: &CodeEditorState, i: usize) -> usize {
    if i == 0 {
        st.cursor.position()
    } else {
        st.extra_carets[i - 1].position()
    }
}

fn caret_at(st: &mut CodeEditorState, i: usize) -> &mut teksilo_text::text_document::TextCursor {
    if i == 0 {
        &mut st.cursor
    } else {
        &mut st.extra_carets[i - 1]
    }
}

// --- Scroll following -----------------------------------------------------

/// Scroll so the primary caret is on screen.
///
/// The primary only: chasing several at once is undefined (they can be pages
/// apart), and the primary is the one the user last placed.
pub(super) fn ensure_caret_visible(state: &SharedState) {
    let mut st = state.borrow_mut();
    ensure_caret_visible_locked(&mut st);
}

/// [`ensure_caret_visible`] for a caller that already holds the borrow — the
/// body's paint, which reveals the caret again after a viewport **shrink** and
/// has the state open around the relayout that shrink forced.
pub(super) fn ensure_caret_visible_locked(st: &mut CodeEditorState) {
    if !st.engine.has_full_layout() {
        return;
    }
    // Forward the current wheel-driven scroll so the correction is computed
    // relative to where the viewport actually is, not where it was at the last
    // paint.
    let current = st.scroll_y.get();
    st.engine.set_scroll_offset(current);
    // **Name the position** rather than letting the engine read its own cached
    // cursor. That cache is refreshed at paint, so inside a key handler it still
    // holds the caret from *before* the keystroke: `ensure_caret_visible` then
    // corrects against the old caret, which for a motion that leaves the
    // viewport in one step (`Ctrl+End`, `PageDown`) answers "already visible"
    // and scrolls nothing at all. The rich-text editor names its position for
    // exactly this reason; this one did not, and that is what left a
    // document-end jump showing the top of the file.
    let pos = st.shown_caret();
    let affinity = st.cursor_affinity;
    if let Some(new_off) = st.engine.ensure_position_visible(pos, affinity) {
        st.scroll_y.set_if_changed(new_off);
    }
}

// --- IME ------------------------------------------------------------------

/// Handle an in-progress composition (CJK, dead keys).
///
/// The preedit is inserted into the document so it shapes, wraps, and reads to
/// AT exactly like committed text — the alternative, an overlay, would need a
/// parallel layout path. Each update replaces the text of the one before, so
/// the document always reflects the current IME state rather than accumulating
/// every intermediate.
///
/// Every update is a transient edit, which no undo history records (see
/// [`crate::common::composition`]), so undo takes back the committed text and
/// never replays the composition keystroke by keystroke. The empty update
/// leaves the text where it is: winit sends one right before every commit too,
/// so the commit that follows decides, and anything else cancels it.
///
/// Composition is single-caret: an input method has one composition window, and
/// there is no sensible meaning for composing into several places at once.
fn handle_ime_composition(
    state: &SharedState,
    ctx: &mut EventContext,
    text: &str,
    replacement: Option<&std::ops::Range<usize>>,
) -> EventResponse {
    let filter = state.borrow().policy.command_filter;
    if !filter.accepts(CodeCommand::InsertChar) {
        return EventResponse::Ignored;
    }
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    if clean.is_empty() {
        // The empty update of a live composition waits for the next event;
        // with none live it is a no-op (see the rich text editor's, which
        // spells out the Linux flood this guards against).
        let ended = {
            let mut guard = state.borrow_mut();
            let st = &mut *guard;
            st.composition.reconcile(&st.document);
            st.composition.end(&st.document)
        };
        if !ended {
            return EventResponse::Ignored;
        }
        ctx.request_frame();
        return EventResponse::Handled;
    }
    {
        let mut guard = state.borrow_mut();
        let st = &mut *guard;
        // An update after an earlier composition's empty one, with no commit
        // in between: that composition was cancelled.
        settle_cancelled_composition(st);
        // What was typed before the composition goes in first, at every caret.
        // A recorded insertion, which would revert a live composition: there
        // is none, unless keys typed during it, and it is then started again.
        super::frame_loop::flush_pending_chars(st);
        st.composition.reconcile(&st.document);
        st.clear_extra_carets();
        if !st.composition.is_live(&st.document) {
            st.composition.begin(&st.document);
            // The first update of a composition that takes the place of text
            // already in the editor (Korean Hanja conversion): shown over that
            // text, which a cancel puts back.
            if let Some(range) = replacement {
                let end_of_text = crate::common::document_offsets::document_end(&st.document);
                let start = range.start.min(end_of_text);
                let end = range.end.min(end_of_text).max(start);
                st.cursor
                    .set_position(start, teksilo_text::text_document::MoveMode::MoveAnchor);
                st.cursor
                    .set_position(end, teksilo_text::text_document::MoveMode::KeepAnchor);
            }
        }
        st.composition.show(&st.document, &st.cursor, &clean);
        st.preferred_x = None;
        st.cursor_affinity = teksilo_text::CursorAffinity::Downstream;
        st.pending_text_changed = true;
    }
    report_ime_cursor_area(state, ctx);
    ctx.request_frame();
    EventResponse::Handled
}

/// Cancel a composition the input method ended with its empty update and did
/// not commit: the document back as it was before it, nothing recorded.
/// Called with whatever comes instead of the commit (a key, another
/// composition) and at the start of every frame. Returns whether it changed
/// the document.
pub(super) fn settle_cancelled_composition(st: &mut CodeEditorState) -> bool {
    st.composition.reconcile(&st.document);
    if !st.composition.is_ended(&st.document) {
        return false;
    }
    st.pending_text_changed = true;
    st.composition.cancel(&st.document)
}

/// The commit of a composition: the committed text takes its place, as one
/// undo step of its own (see
/// [`Composition::commit`](crate::common::composition::Composition::commit)).
/// An empty commit commits nothing: the composition ends as a cancel.
fn commit_composition(state: &SharedState, ctx: &mut EventContext, text: &str) -> EventResponse {
    {
        let mut guard = state.borrow_mut();
        let st = &mut *guard;
        if !st.policy.command_filter.accepts(CodeCommand::InsertChar) {
            // The editor stopped taking text while the composition was shown.
            st.composition.cancel(&st.document);
            return EventResponse::Ignored;
        }
        let clean: String = text.chars().filter(|c| !c.is_control()).collect();
        st.composition
            .commit(&st.document, &st.cursor, &clean, false);
        st.preferred_x = None;
        st.cursor_affinity = teksilo_text::CursorAffinity::Downstream;
        st.pending_text_changed = true;
    }
    report_ime_cursor_area(state, ctx);
    ctx.request_frame();
    EventResponse::Handled
}

/// Text the input system commits over a range it names (the accent popup
/// replacing the letter it was held on, Korean Hanja over a committed
/// syllable): the typing batched before it lands first, then the range is
/// replaced, one undo step, as a paste of code (one paragraph per line).
fn replace_from_input_system(
    state: &SharedState,
    ctx: &mut EventContext,
    text: &str,
    range: std::ops::Range<usize>,
) -> EventResponse {
    {
        let mut guard = state.borrow_mut();
        let st = &mut *guard;
        if !st.policy.command_filter.accepts(CodeCommand::InsertChar) {
            return EventResponse::Ignored;
        }
        super::frame_loop::flush_pending_chars(st);
        st.clear_extra_carets();
        let end_of_text = crate::common::document_offsets::document_end(&st.document);
        let start = range.start.min(end_of_text);
        let end = range.end.min(end_of_text).max(start);
        let clean: String = text
            .chars()
            .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
            .collect();
        st.cursor
            .set_position(start, teksilo_text::text_document::MoveMode::MoveAnchor);
        st.cursor
            .set_position(end, teksilo_text::text_document::MoveMode::KeepAnchor);
        st.cursor.begin_edit_block();
        if clean.is_empty() {
            if start < end {
                let _ = st.cursor.remove_selected_text();
            }
        } else {
            super::clipboard::insert_multiline(&st.cursor, &clean);
        }
        st.cursor.end_edit_block();
        st.preferred_x = None;
        st.cursor_affinity = teksilo_text::CursorAffinity::Downstream;
        st.pending_text_changed = true;
    }
    report_ime_cursor_area(state, ctx);
    ctx.request_frame();
    EventResponse::Handled
}

/// Before a pointer moves the caret or starts a selection (a press, a tap's
/// release, a hold, a multi-tap): the typing batched for this frame goes in
/// where it was typed and is laid out, so the press hit-tests the text with
/// it (left for the frame, it went in at the caret the press had just
/// placed), then a composition in progress ends with its text kept (see
/// [`finish_composition`]), so the input method does not go on composing at
/// the old place and commit there later. A press inside the composition's own
/// text is no different, as in the other text surfaces.
pub(super) fn settle_before_press(state: &SharedState, ctx: &mut EventContext) {
    let typed = !state.borrow().pending_chars.is_empty();
    if typed {
        super::frame_loop::catch_up_layout(&mut state.borrow_mut());
        sync_cursor_signals(state);
        ctx.request_frame();
    }
    finish_composition(state, ctx);
}

/// End the composition the input method still holds, keeping it as committed
/// text: for a press in the editor, a focus change, an edit command, and the
/// commit the framework asks for before the command of a control that takes
/// no focus. What a native text view does, rather than leave the composition
/// to be committed later at its old place (or in the next field focused), or
/// throw it away.
///
/// The platform is told first ([`EventContext::finish_ime_composition`]),
/// while the composition is still live, and answers with what the input
/// method committed for it, if anything (on Windows its commit can differ from
/// what it showed: Microsoft Pinyin commits "nihao" for "ni'hao"). That text
/// is kept, or the text the composition showed when there is none, as one
/// undo step that takes it back out. What the platform still delivers for the
/// composition (an empty update, an empty commit) arrives after this handler
/// returns and finds no composition to change. A composition the input method
/// had already ended (its empty update, no commit) is settled as the cancel it
/// was, and the platform is not told. With no composition, does nothing.
///
/// The composition is at the primary caret only (see
/// [`handle_ime_composition`]), so the other carets are left as they are.
pub(super) fn finish_composition(state: &SharedState, ctx: &mut EventContext) {
    // A composition the input system writes (a TSF text store's) ends its
    // own way, the platform told first.
    if super::input_document::finish_written_composition(state, ctx) {
        return;
    }
    let live = {
        let mut guard = state.borrow_mut();
        let st = &mut *guard;
        if settle_cancelled_composition(st) {
            false
        } else if st.composition.is_live(&st.document) {
            true
        } else {
            return;
        }
    };
    let committed = if live {
        ctx.finish_ime_composition()
    } else {
        None
    };
    {
        let mut guard = state.borrow_mut();
        let st = &mut *guard;
        if live {
            keep_composition(st, committed.as_deref());
        }
        // The press that follows hit-tests the layout: bring it up to date.
        super::frame_loop::catch_up_layout(st);
    }
    sync_cursor_signals(state);
    ctx.request_frame();
}

/// Commit the live composition where it stands, as its own commit would: as
/// `committed`, the input method's commit for it, cleaned as a commit is, or
/// as the text it showed when there is none or nothing of it is left. The
/// caret ends after the text, unless it stood outside the composition (a
/// right-click put it there before the menu took focus), where it stays,
/// moved with the composition's end.
fn keep_composition(st: &mut CodeEditorState, committed: Option<&str>) {
    let caret = (st.cursor.anchor(), st.cursor.position());
    let range = st.composition.range(&st.document);
    let outside = range.as_ref().is_some_and(|range| {
        let inside = |at: usize| range.start <= at && at <= range.end;
        !inside(caret.0) || !inside(caret.1)
    });
    let Some(shown) = st.composition.text(&st.document).map(str::to_owned) else {
        return;
    };
    let text = committed
        .map(|text| text.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|text| !text.is_empty())
        .unwrap_or(shown);
    st.composition
        .commit(&st.document, &st.cursor, &text, false);
    // A caret after the composition moves with its end, by the difference
    // between the committed text and the text shown.
    if outside && let Some(range) = range {
        let length = text.chars().count();
        let carried = |at| position_after_commit(at, &range, length);
        st.cursor
            .set_position(carried(caret.0), MoveMode::MoveAnchor);
        st.cursor
            .set_position(carried(caret.1), MoveMode::KeepAnchor);
    }
    st.preferred_x = None;
    st.cursor_affinity = teksilo_text::CursorAffinity::Downstream;
    st.pending_text_changed = true;
}

fn push_pending_chars(state: &SharedState, ctx: &mut EventContext, text: &str) -> EventResponse {
    if text.is_empty() {
        return EventResponse::Ignored;
    }
    let filter = state.borrow().policy.command_filter;
    if !filter.accepts(CodeCommand::InsertChar) {
        return EventResponse::Ignored;
    }
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    if clean.is_empty() {
        return EventResponse::Ignored;
    }
    {
        let mut st = state.borrow_mut();
        st.pending_chars.push_str(&clean);
        st.preferred_x = None;
        st.cursor_affinity = teksilo_text::CursorAffinity::Downstream;
    }
    report_ime_cursor_area(state, ctx);
    ctx.request_frame();
    EventResponse::Handled
}

/// Tell the OS where to put the IME candidate window.
///
/// Deduped against the last reported rect: re-sending an unchanged area is not
/// just waste — on some Linux IME backends (ibus/fcitx) it echoes back an empty
/// preedit, which is a self-sustaining loop.
pub(super) fn report_ime_cursor_area(state: &SharedState, ctx: &mut EventContext) {
    let rect = {
        let st = state.borrow();
        if !st.has_focus
            || st.policy.is_read_only()
            || matches!(st.policy.caret_policy, CaretPolicy::Hidden)
            || !st.engine.has_full_layout()
        {
            return;
        }
        let c = st.engine.caret_rect(st.shown_caret(), st.cursor_affinity);
        // Subtract BOTH scroll axes: `caret_rect` returns content-local
        // coordinates, and CodeEditor defaults to WrapMode::None, so horizontal
        // scroll is the everyday state — omitting scroll_x misplaces the IME
        // candidate window (and any caret-anchored popup) once scrolled right.
        st.window_space.rect_to_window(teksilo_canvas::Rect::new(
            st.viewport_origin.x + c[0] - st.scroll_x.get(),
            st.viewport_origin.y + c[1] - st.scroll_y.get(),
            c[2].max(1.0),
            c[3],
        ))
    };
    let changed = {
        let st = state.borrow();
        st.last_ime_area != Some(rect)
    };
    if !changed {
        return;
    }
    state.borrow_mut().last_ime_area = Some(rect);
    ctx.set_ime_cursor_area(rect);
}

/// A document position's rectangle in window coordinates, or
/// `None` before a layout exists — the caret's `caret_rect` (content-local)
/// shifted by the body's window origin and both scroll offsets, matching the
/// paint path. Used to anchor a caret-relative popup (completion) at a chosen
/// position, e.g. the start of the word being completed rather than the moving
/// caret.
pub(super) fn window_rect_at(st: &CodeEditorState, pos: usize) -> Option<teksilo_canvas::Rect> {
    if !st.engine.has_full_layout() {
        return None;
    }
    // `pos` is the document's; the layout may be the recorded document's.
    let c = st
        .engine
        .caret_rect(st.shown_position(pos), st.cursor_affinity);
    Some(st.window_space.rect_to_window(teksilo_canvas::Rect::new(
        st.viewport_origin.x + c[0] - st.scroll_x.get(),
        st.viewport_origin.y + c[1] - st.scroll_y.get(),
        c[2].max(1.0),
        c[3],
    )))
}

/// Drive `smart_home` from the test module without a synthetic KeyDown.
///
/// The dispatch path is exercised elsewhere; this targets the toggle rule
/// itself, which is the part with a history of being written confusingly.
#[cfg(test)]
pub(super) fn smart_home_for_test(state: &SharedState) {
    let mut st = state.borrow_mut();
    smart_home(&mut st, MoveMode::MoveAnchor);
}

#[cfg(test)]
mod motion_tests {
    use super::*;

    // The chord → motion reading is covered in `common::text_nav`; what
    // matters here is that each motion reaches the command the policy filter
    // is asked about. On a Linux host `CaretStep::LineEdge` never arises from
    // a real chord, so the mapping is only ever exercised by naming the step
    // directly — which is the point of taking one.

    #[test]
    fn every_caret_step_maps_to_its_own_command() {
        assert_eq!(
            horizontal_command(CaretStep::Character, false),
            CodeCommand::MoveLeft
        );
        assert_eq!(
            horizontal_command(CaretStep::Character, true),
            CodeCommand::MoveRight
        );
        assert_eq!(
            horizontal_command(CaretStep::Word, false),
            CodeCommand::MoveWordLeft
        );
        assert_eq!(
            horizontal_command(CaretStep::Word, true),
            CodeCommand::MoveWordRight
        );
        assert_eq!(
            horizontal_command(CaretStep::LineEdge, false),
            CodeCommand::MoveLineStart
        );
        assert_eq!(
            horizontal_command(CaretStep::LineEdge, true),
            CodeCommand::MoveLineEnd
        );
    }

    #[test]
    fn the_command_a_step_reports_is_the_one_that_runs() {
        // A policy that forbids word motion must veto ⌥← on macOS exactly as
        // it vetoes Ctrl+← elsewhere. That only holds while the filter is
        // asked about the resolved motion rather than about `MoveLeft`.
        for forward in [false, true] {
            assert_ne!(
                horizontal_command(CaretStep::Word, forward),
                horizontal_command(CaretStep::Character, forward),
                "a word motion must not be filtered as a character motion"
            );
            assert_ne!(
                horizontal_command(CaretStep::LineEdge, forward),
                horizontal_command(CaretStep::Character, forward),
            );
        }
    }
}
