// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Shared mutable state for a single `TextInput` instance.
//!
//! Mirrors the `Rc<RefCell<State>>` pattern from
//! `rich_text::state` but stripped down
//! for single-line plain-text editing: no scroll bars, no rich
//! formatting, no table/cell state, no image cache.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use teksilo_canvas::Point;
use teksilo_core::signal::{Prop, Signal};
use teksilo_core::widget::EventContext;
use teksilo_core::widget_id::WidgetId;
use teksilo_text::text_document::{
    DocumentEvent, FlowElementSnapshot, FlowSnapshot, FragmentContent, Subscription, TextCursor,
    TextDocument, TextFormat,
};
use teksilo_text::{EmbeddedInterRegistrar, RichTextEngine, WrapMode};
use teksilo_tokens::{HAlignment, TextStyle};

use super::{AtRevealPolicy, EchoMode};
use crate::common::composition::Composition;
use crate::common::document_offsets::DocumentUtf16;
use crate::common::editor_runtime::{CaretBlink, Debounce};
use crate::common::notices::{Notice, NoticeSource, Notices};
use crate::common::pending_arrivals::PendingArrivals;
use crate::edit_source::EditSource;
use crate::text_paint::image_cache::ImageCache;

/// Type-erased action closure, identical to the one in `button.rs`.
pub(crate) type CommandFactory = Box<dyn Fn(&mut EventContext)>;

/// Per-character input-filter predicate. Returning `false` rejects the
/// character before it enters the document. Applied uniformly to
/// keyboard input, IME commits, and clipboard paste so a filtered
/// field cannot receive disallowed characters through any path.
pub(crate) type CharFilter = Rc<dyn Fn(char) -> bool>;

/// Handler for an assistive technology's whole-value write. Handed the string
/// the technology set, so a host whose text only *projects* a typed value can
/// parse it directly instead of re-reading a bound signal the field has not
/// synced yet.
/// A composite's hook for an assistive technology's whole-value write.
///
/// Returns whether the host **accepted** the string. A `SpinBox` handed
/// `"twelve"` reverts its display and returns `false`, and the field reports
/// the action unhandled rather than telling the technology a write it refused
/// succeeded.
pub(crate) type AccessSetValue = Rc<dyn Fn(&str, &mut EventContext) -> bool>;

/// The application's arrivals callback: where some text came from, and how
/// many characters it was. See `TextInputField::on_text_inserted`.
pub(crate) type TextInserted = Rc<dyn Fn(EditSource, usize)>;

pub(crate) type SharedState = Rc<RefCell<TextInputState>>;

/// Drag-select session lifecycle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum DragState {
    Idle,
    Selecting,
}

/// What `ensure_caret_visible_h` keeps the caret in view with. See
/// [`TextInputState::caret_follow`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CaretFollow {
    /// The width the editable text may use: the field's, less its suffix.
    pub text_viewport_width: f32,
    /// How far the caret stays from either edge, at the field's density.
    pub margin: f32,
    /// Whether the field reads right to left, for an aligned short text.
    pub rtl: bool,
}

pub(crate) struct TextInputState {
    pub document: TextDocument,
    /// The document's UTF-16 index, for the platform's text input system,
    /// which counts in UTF-16. See [`crate::common::document_offsets`].
    pub utf16: DocumentUtf16,
    pub engine: RichTextEngine,
    pub cursor: TextCursor,

    // ── Reactive signals ────────────────────────────────────────────
    /// Current text content, kept in sync with the document by the
    /// frame-tick effect. Placeholder visibility and clear-button
    /// visibility bind to this.
    pub text_signal: Signal<String>,
    pub cursor_position: Signal<usize>,
    pub cursor_anchor: Signal<usize>,
    pub has_selection: Signal<bool>,
    pub caret_visible: Signal<bool>,
    pub can_undo: Signal<bool>,
    pub can_redo: Signal<bool>,

    // ── Frame infrastructure ────────────────────────────────────────
    pub frame_request: Option<Rc<Cell<bool>>>,
    pub frame_wake_at: Option<Rc<Cell<Option<std::time::Instant>>>>,
    /// Wall-clock of the last caret blink toggle.
    /// Caret blink phase — shared with the other text surfaces, see
    /// [`common::editor_runtime::CaretBlink`](crate::common::editor_runtime::CaretBlink).
    pub blink: CaretBlink,

    // ── Horizontal scroll ───────────────────────────────────────────
    /// Pixel offset applied via canvas translation when text overflows
    /// the viewport width. Managed by `ensure_caret_visible_h`.
    pub scroll_x: f32,
    /// What the last paint kept the caret in view with. Only paint has the
    /// theme and the layout direction, and an input method's composition has
    /// to scroll its caret into view before it reports where the caret is
    /// (`keyboard::handle_ime_composition`). `None` before the first paint.
    pub caret_follow: Option<CaretFollow>,
    pub viewport_width: f32,
    /// Height of the field's own box. Written by [`sync_viewport`](Self::sync_viewport)
    /// alongside the origin, and needed because the touch affordances are
    /// clamped into the surface's *rectangle*: a handle placed against a
    /// zero-height viewport is nudged out of existence.
    ///
    /// [`sync_viewport`]: Self::sync_viewport
    pub viewport_height: f32,
    /// The box's top-left, in the space the field is laid out in: the
    /// window's, unless something above the field carries a transform. What
    /// goes to the platform or to an overlay passes through
    /// [`window_space`](Self::window_space).
    pub viewport_origin: Point,
    /// From that space to the window's.
    pub window_space: teksilo_core::window_space::WindowSpace,

    // ── Pending chars (batched per frame) ────────────────────────────
    pub pending_chars: String,
    /// How many of [`pending_chars`](Self::pending_chars) came down each input
    /// route, reported when the batch is inserted. See
    /// [`apply_pending_chars`](Self::apply_pending_chars).
    pub pending_arrivals: PendingArrivals,
    pub pending_text_changed: bool,
    /// Text update deferred from tick() to avoid RefCell double-borrow.
    /// The frame-tick effect reads and applies this after dropping the
    /// mutable borrow on state.
    pub deferred_text_update: Option<String>,

    // ── Debounce ────────────────────────────────────────────────────
    /// Coalescing window — shared with the other text surfaces, see
    /// [`common::editor_runtime::Debounce`](crate::common::editor_runtime::Debounce).
    pub debounce: Debounce,
    pub pending_undo_redo: Option<(bool, bool)>,

    // ── Document event subscription ─────────────────────────────────
    pub event_queue: Arc<Mutex<VecDeque<DocumentEvent>>>,
    pub _event_subscription: Subscription,

    // ── Input state ─────────────────────────────────────────────────
    pub has_focus: bool,
    /// Focus is lent to the field's own context menu
    /// (`EventContext::focus_lost_to_own_menu`): `has_focus` is false, yet
    /// the edit goes on. A reveal-while-typing field stays revealed, so the
    /// menu's Copy, enabled while it was, still copies, and the focus gain
    /// that ends the loan keeps [`committed_text`](Self::committed_text).
    pub lent_to_menu: bool,
    /// The observable twin of [`has_focus`](Self::has_focus).
    ///
    /// The bool is what the widget's own drawing and key handling read; this is
    /// what an *outside* observer needs — an application routing Undo to
    /// whichever text surface holds the caret cannot poll a `bool` behind a
    /// `RefCell` every frame. Same shape and same purpose as
    /// `RichTextEditor`'s `focus_signal`.
    pub focus_signal: Signal<bool>,
    /// Whether the host window is currently active (`focused AND not
    /// occluded`). Mirrored from `BuildContext::window_active_signal` by an
    /// effect in `TextInputField::build` (the frame-loop `tick` has no
    /// context). Gates the caret alongside `has_focus` — the caret hides in an
    /// inactive window. Starts `true` to match the tree's initial value.
    pub window_active: bool,
    /// The selection tint last handed to the engine, so "what is this field
    /// painting its selection in" is answerable without reaching into the
    /// engine (whose `flow` keeps no getter). Both axes that decide it —
    /// `window_active` and `has_focus` — change independently, and each has to
    /// re-apply; see `field_selection_color`.
    pub selection_tint: [f32; 4],
    pub drag_state: DragState,
    /// The selection (anchor, caret) last given to the primary selection, so
    /// a key that leaves it as it is does not copy it again. `None` once the
    /// selection is empty.
    pub primary_published: Option<(usize, usize)>,
    pub needs_full_layout: bool,
    pub content_dirty: bool,
    /// The logical `font_scale` last handed to the engines: the global text
    /// scale (`ctx.text_scale`) times the [`text_style`](Self::text_style)'s
    /// size over the engine's own base size. Tracked so the engine is only
    /// re-scaled (and a relayout forced) when that product actually changes.
    pub applied_font_scale: f32,
    /// The size, in logical pixels, the engine shapes at when its font scale
    /// is `1.0` — the default size of the font service it shapes through.
    /// [`text_style`](Self::text_style) is honoured by scaling from it.
    pub engine_base_size: f32,
    /// The text style set with `TextInputField::text_style`, resolved against
    /// the theme's (unscaled) typography. `None` — the default — shapes in the
    /// engine's own default font, which is what every field did before the
    /// style could be chosen.
    pub text_style: Option<TextStyle>,
    /// Where the text sits in a viewport wider than it. `None` starts it at
    /// the start edge of its resolved direction; see
    /// `TextInputField::text_alignment`.
    pub text_alignment: Option<HAlignment>,
    /// The direction the text reads in, resolved from the field's
    /// `base_direction`, its text, its content language and the window's
    /// direction by `TextInputField::sync_direction`. Decides where an
    /// unaligned text starts, what leading and trailing mean, and the
    /// direction a screen reader is told.
    pub resolved_direction: teksilo_core::environment::LayoutDirection,
    /// How far below the top of the field the text line starts, in logical
    /// pixels. Zero unless a [`text_style`](Self::text_style) is set, in which
    /// case `paint` centres the shaped line in the field's height. Every
    /// conversion between the engine's space and the field's adds it.
    pub text_offset_y: f32,
    /// Empty image cache kept to satisfy paint_frame's API. TextInput
    /// never has inline images.
    pub image_cache: ImageCache,

    // ── Configuration (copied from TextInput at build time) ─────────
    pub max_length: Option<usize>,
    pub read_only: bool,
    pub on_submit: Option<Rc<CommandFactory>>,
    /// Called after an assistive technology sets the field's whole value,
    /// with the string it set.
    ///
    /// `None` for a field whose bound `Signal<String>` **is** the value: the
    /// write has already landed and there is nothing to derive. A host whose
    /// text is a *projection* of a typed value — `SpinBox`, the date and time
    /// editors — installs one, because otherwise the typed value stays stale
    /// behind a string nothing ever parses.
    ///
    /// The string is passed rather than read back from the bound signal
    /// because the document→signal sync is deferred to the next frame tick:
    /// a host reading the signal here would parse the text from *before* this
    /// edit and revert.
    pub on_access_set_value: Option<AccessSetValue>,
    /// The application's arrivals callback, fired where text lands. Only ever
    /// called through [`report_inserted_chars`](Self::report_inserted_chars)
    /// and [`apply_pending_chars`](Self::apply_pending_chars), neither of
    /// which reports zero characters.
    pub on_text_inserted: Option<TextInserted>,
    /// The reports for [`Self::on_text_inserted`] not delivered yet: queued
    /// here under the borrow, run by
    /// [`notices::deliver`](crate::common::notices::deliver) once it is released.
    pub notices: Notices,
    /// Whether the application lets the system's Writing Tools act on the
    /// field. Read through [`writing_tools_allowed`](Self::writing_tools_allowed),
    /// which also answers for a secure field.
    pub writing_tools: Prop<bool>,
    /// The app's blur callback: fired exactly once per focus-loss, AFTER
    /// the caret has been hidden, scroll reset and the field committed
    /// ([`on_commit`](Self::on_commit)); the selection is deliberately
    /// **preserved**, so a context menu opened over the field still has a
    /// range to act on. Never fired while the field keeps focus.
    pub on_blur: Option<Rc<CommandFactory>>,
    /// The field's own commit: the validator, then the composite's parse
    /// (SpinBox-style widgets parse, clamp and reformat here). Run on a
    /// focus-loss, and while the field keeps focus when a click on a
    /// control that takes no focus is about to run a command; a focus-loss
    /// right after such a commit, with the text unchanged, does not run it
    /// again ([`committed_text`](Self::committed_text)).
    pub on_commit: Option<Rc<CommandFactory>>,
    /// The text as a commit made while the field kept focus left it, until
    /// the field next loses or gains focus. A focus-loss finding the same
    /// text commits nothing more.
    pub committed_text: Option<String>,
    /// Per-character input-filter predicate. `None` admits every
    /// non-control character; `Some(f)` additionally requires `f(c)
    /// == true`. Applied to keyboard input, IME commits, and paste.
    pub char_filter: Option<CharFilter>,
    pub placeholder: String,

    // ── Non-editable suffix ─────────────────────────────────────────
    /// Fixed trailing string rendered flush-right inside the border,
    /// the cursor can never enter it. Empty string = no suffix.
    pub suffix: String,
    /// Independent engine holding the suffix's own single-block flow.
    /// Shares the app's `SharedTypesetter` with the main engine so
    /// glyphs land in the same atlas. `None` until the first paint
    /// that sees a non-empty suffix, which is when we can count on
    /// `SharedTypesetter` being available via `app_state`.
    pub suffix_engine: Option<RichTextEngine>,
    /// Cached logical width of the suffix in pixels, filled when
    /// `suffix_engine` is laid out. Drives both the reduced text
    /// viewport (so text scrolls behind a fixed suffix) and the
    /// suffix paint origin.
    pub suffix_width: f32,

    // ── Secure / password masking ───────────────────────────────────
    /// When `true`, this is a secure (password) field: glyphs are
    /// masked per `echo_mode` unless currently revealed.
    pub secure: bool,
    /// How a secure field echoes characters. Ignored when `secure` is
    /// `false`.
    pub echo_mode: EchoMode,
    /// Replacement glyph for `Masked` / `RevealWhileTyping` modes
    /// (default `'•'`). Applied at the engine layer so plaintext never
    /// reaches the shaper or glyph atlas while masked.
    pub echo_char: char,
    /// External reveal toggle, shared with the eye button. `Some(true)`
    /// shows plaintext regardless of `echo_mode`; `None` is a secure
    /// field with no reveal affordance.
    pub revealed: Option<Signal<bool>>,
    /// How a revealed secure field reports to assistive technology.
    pub at_reveal_policy: AtRevealPolicy,
    /// Whether copy / cut are permitted. Plain fields default `true`;
    /// secure fields default `false` (still copyable when revealed).
    pub allow_copy: bool,
    /// Empty document used as the layout source for `NoEcho` masking so
    /// nothing — not even length — is shown. The real `document` stays
    /// the source of truth for editing.
    pub empty_doc: TextDocument,

    /// The field widget's own id, used as anchor for overlays (e.g.
    /// the autocomplete popup) and for downstream tests that snapshot
    /// AT trees keyed by widget id.
    pub field_widget_id: Option<WidgetId>,

    // ── IME composition (preedit) ────────────────────────────────────
    /// The input method's composition, shown in `document` as transient
    /// edits, which no undo history records. Its range is the document's to
    /// say (`TextDocument::transient_range`): any recorded write reverts it.
    /// Secure masking / echo applies to it like any other content, so a
    /// password composition shows as bullets. See [`Composition`].
    pub composition: Composition,
    /// What the platform's input system writes through and reads back: the
    /// journal of the document's changes, the batch of its writes, the
    /// styled stretches of its composition. See `common::input_editor`.
    pub input_system: crate::common::input_editor::InputSystemState,
    /// Last IME candidate-window rectangle reported to the platform. Reporting
    /// is deduped against this: re-sending an unchanged area is wasted work and,
    /// on some winit IME backends (ibus / fcitx), echoes back a fresh empty
    /// `Ime::Preedit`, a self-sustaining feedback loop. Cleared on blur so a
    /// refocus re-seeds the (per-window) OS area a sibling field may have moved.
    pub last_ime_area: Option<teksilo_canvas::Rect>,

    // ── What assistive technology was shown ─────────────────────────
    /// What the last accessibility walk that published this field's runs put
    /// in them. Written only by that walk, never by a name probe.
    pub at_published: Cell<AtPublished>,
    /// Bound at `AccessibilityOnly`; the frame tick bumps it to re-walk the
    /// field after a walk that withheld its runs.
    pub at_republish: Signal<u64>,
}

/// What a field's runs carried in the last accessibility walk that
/// published them.
///
/// A secure field revealed under [`AtRevealPolicy::SwapRole`] publishes its
/// plaintext, and masked, its mask. The AT-SPI adapter reports the change
/// between two published texts as the old text deleted and the new inserted
/// (`accesskit_atspi_common` `adapter.rs`, `emit_text_change_if_needed_parent`),
/// so going straight from one to the other put the password on the bus: as
/// inserted text on a reveal, as deleted text on a hide. The walk that reveals
/// or hides it therefore publishes no runs at all, which the adapter does not
/// diff, and the new text follows on the next frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AtPublished {
    /// No walk has published the field's runs yet.
    Nothing,
    /// The plaintext.
    Plaintext,
    /// The mask.
    Mask,
    /// No runs: the walk that revealed or hid a secure field.
    Withheld,
}

/// Configuration bundle passed from `TextInput::build()` to
/// `TextInputState::new()`. Grouped into a struct to keep the public
/// constructor stable as new hooks are added (SpinBox needs three
/// extra fields over plain TextInput, and a positional argument
/// constructor would have grown to eight or nine parameters).
pub(crate) struct TextInputConfig {
    pub initial_text: String,
    pub max_length: Option<usize>,
    pub read_only: bool,
    pub on_submit: Option<Rc<CommandFactory>>,
    /// Called after an assistive technology sets the field's whole value,
    /// with the string it set.
    ///
    /// `None` for a field whose bound `Signal<String>` **is** the value: the
    /// write has already landed and there is nothing to derive. A host whose
    /// text is a *projection* of a typed value — `SpinBox`, the date and time
    /// editors — installs one, because otherwise the typed value stays stale
    /// behind a string nothing ever parses.
    ///
    /// The string is passed rather than read back from the bound signal
    /// because the document→signal sync is deferred to the next frame tick:
    /// a host reading the signal here would parse the text from *before* this
    /// edit and revert.
    pub on_access_set_value: Option<AccessSetValue>,
    pub on_text_inserted: Option<TextInserted>,
    pub writing_tools: Prop<bool>,
    pub on_blur: Option<Rc<CommandFactory>>,
    pub on_commit: Option<Rc<CommandFactory>>,
    pub char_filter: Option<CharFilter>,
    pub placeholder: String,
    pub suffix: String,
    pub secure: bool,
    pub echo_mode: EchoMode,
    pub echo_char: char,
    pub revealed: Option<Signal<bool>>,
    pub at_reveal_policy: AtRevealPolicy,
    pub allow_copy: bool,
    /// Handed in rather than minted here, so a [`TextFieldHandle`] taken before
    /// the widget is built observes the same signal the built widget writes.
    ///
    /// [`TextFieldHandle`]: crate::primitives::TextFieldHandle
    pub focus_signal: Signal<bool>,
}

impl NoticeSource for TextInputState {
    const WIDGET: &'static str = "TextInputField";

    fn notices(&self) -> &Notices {
        &self.notices
    }

    fn frame_request(&self) -> Option<&Rc<Cell<bool>>> {
        self.frame_request.as_ref()
    }

    fn on_text_inserted(&self) -> Option<Rc<dyn Fn(EditSource, usize)>> {
        self.on_text_inserted.clone()
    }

    fn on_change(&self) -> Option<Rc<dyn Fn()>> {
        None
    }
}

impl TextInputState {
    pub fn new(config: TextInputConfig) -> SharedState {
        let TextInputConfig {
            initial_text,
            max_length,
            read_only,
            on_submit,
            on_access_set_value,
            on_text_inserted,
            writing_tools,
            on_blur,
            on_commit,
            char_filter,
            placeholder,
            suffix,
            secure,
            echo_mode,
            echo_char,
            revealed,
            at_reveal_policy,
            allow_copy,
            focus_signal,
        } = config;
        let document = TextDocument::new();
        if !initial_text.is_empty() {
            let _ = document.set_plain_text(&initial_text);
        }
        let cursor = document.cursor();

        let mut engine = private_engine();
        engine.set_wrap_mode(WrapMode::None);

        let event_queue = Arc::new(Mutex::new(VecDeque::<DocumentEvent>::new()));
        let subscription = {
            let queue = event_queue.clone();
            document.on_change(move |event| {
                if let Ok(mut q) = queue.lock() {
                    q.push_back(event);
                }
            })
        };

        let initial_can_undo = document.can_undo();
        let initial_can_redo = document.can_redo();
        let utf16 = DocumentUtf16::watching(&document);
        let input_system = crate::common::input_editor::InputSystemState::watching(&document);

        Rc::new(RefCell::new(Self {
            document,
            utf16,
            engine,
            cursor,
            text_signal: Signal::new(initial_text.clone()),
            cursor_position: Signal::new(0),
            cursor_anchor: Signal::new(0),
            has_selection: Signal::new(false),
            caret_visible: Signal::new(true),
            can_undo: Signal::new(initial_can_undo),
            can_redo: Signal::new(initial_can_redo),
            frame_request: None,
            frame_wake_at: None,
            blink: CaretBlink::new(),
            scroll_x: 0.0,
            caret_follow: None,
            viewport_width: 0.0,
            viewport_height: 0.0,
            viewport_origin: Point::ZERO,
            window_space: teksilo_core::window_space::WindowSpace::default(),
            pending_chars: String::new(),
            pending_arrivals: PendingArrivals::default(),
            pending_text_changed: false,
            deferred_text_update: None,
            debounce: Debounce::new(), // starts expired so the first tick flushes
            pending_undo_redo: None,
            event_queue,
            _event_subscription: subscription,
            has_focus: false,
            lent_to_menu: false,
            focus_signal,
            window_active: true,
            selection_tint: [0.0; 4],
            drag_state: DragState::Idle,
            primary_published: None,
            needs_full_layout: true,
            content_dirty: true,
            applied_font_scale: 1.0,
            engine_base_size: PRIVATE_ENGINE_BASE_SIZE,
            text_style: None,
            text_alignment: None,
            resolved_direction: teksilo_core::environment::LayoutDirection::LeftToRight,
            text_offset_y: 0.0,
            image_cache: ImageCache::new(),
            max_length,
            read_only,
            on_submit,
            on_access_set_value,
            on_text_inserted,
            notices: Notices::default(),
            writing_tools,
            on_blur,
            on_commit,
            committed_text: None,
            char_filter,
            placeholder,
            suffix,
            secure,
            echo_mode,
            echo_char,
            revealed,
            at_reveal_policy,
            allow_copy,
            empty_doc: TextDocument::new(),
            suffix_engine: None,
            suffix_width: 0.0,
            field_widget_id: None,
            composition: Composition::default(),
            input_system,
            last_ime_area: None,
            at_published: Cell::new(AtPublished::Nothing),
            at_republish: Signal::new(0),
        }))
    }

    /// Whether the configured `char_filter` (if any) admits this
    /// character. `None` admits every character; inverted so callers
    /// can write `if !st.char_filter_admits(c) { skip }`.
    pub fn char_filter_admits(&self, c: char) -> bool {
        self.char_filter.as_ref().is_none_or(|f| f(c))
    }

    /// Insert the keystrokes batched since the last frame at the caret.
    ///
    /// Typing queues characters and the frame tick inserts them, so between
    /// a keystroke and the next tick the document lags what the user has
    /// typed. The tick calls this, and so does anything that has to read the
    /// text as typed before the tick comes round.
    ///
    /// The batch is reported to the application's arrivals callback here, per
    /// input route, as it lands.
    pub fn apply_pending_chars(&mut self) {
        if self.pending_chars.is_empty() {
            return;
        }
        let batch = std::mem::take(&mut self.pending_chars);
        self.input_system.typing(&self.document, &self.cursor, || {
            self.cursor.insert_text(&batch).is_ok()
        });
        self.pending_text_changed = true;
        let mut arrivals = std::mem::take(&mut self.pending_arrivals);
        arrivals.flush(|source, chars| self.queue_inserted(source, chars));
    }

    /// Tell the application that `chars` characters just landed through
    /// `source`. Call it beside the insertion, with the count of what was
    /// inserted after filtering and truncation, not of what was offered.
    ///
    /// Zero reports nothing: there is no such thing as zero characters
    /// arriving.
    pub fn report_inserted_chars(&self, source: EditSource, chars: usize) {
        if chars == 0 || self.input_system.defer_arrival(source, chars) {
            return;
        }
        self.queue_inserted(source, chars);
    }

    /// Queue an arrival for the application's callback, delivered once the
    /// state is no longer borrowed (see [`crate::common::notices`]).
    fn queue_inserted(&self, source: EditSource, chars: usize) {
        if self.on_text_inserted.is_some() {
            self.notices.push(
                Notice::TextInserted(source, chars),
                self.frame_request.as_ref(),
            );
        }
    }

    /// Whether the system's Writing Tools may act on the field now: read its
    /// text and replace it. `false` when the application turned them off with
    /// `TextInputField::writing_tools`, and always `false` for a secure field,
    /// whose text must not leave it, whatever the application set.
    ///
    /// The question a platform bridge asks before letting a Writing Tools
    /// session start; the field's own editing does not depend on it.
    pub(crate) fn writing_tools_allowed(&self) -> bool {
        !self.secure && self.writing_tools.get()
    }

    // ── Secure-field masking ────────────────────────────────────────

    /// Whether plaintext is currently shown despite `secure` — the
    /// reveal toggle is on, or `RevealWhileTyping` is active and the
    /// field is focused. Always `true` for non-secure fields.
    pub fn reveal_active(&self) -> bool {
        if !self.secure {
            return true;
        }
        let toggled = self.revealed.as_ref().is_some_and(|s| s.get());
        toggled
            || (self.echo_mode == EchoMode::RevealWhileTyping
                && (self.has_focus || self.lent_to_menu))
    }

    /// Whether the displayed glyphs should be masked right now.
    pub fn should_mask(&self) -> bool {
        self.secure && !self.reveal_active()
    }

    /// Whether copy / cut of the field's text is currently permitted.
    /// Plain fields always allow it; secure fields allow it only when
    /// the developer opted in (`allow_copy`) or the text is currently
    /// revealed.
    pub fn copy_allowed(&self) -> bool {
        !self.secure || self.allow_copy || self.reveal_active()
    }

    /// Whether this surface's caret geometry means anything.
    ///
    /// `false` for exactly one state: a secure field masking with
    /// [`EchoMode::NoEcho`], where [`layout_full_masked`](Self::layout_full_masked)
    /// lays out an **empty** source so that not even the length shows. Every
    /// offset then hit-tests to zero and every caret rectangle is the same
    /// rectangle, so an affordance hung off one marks nothing — which is why
    /// the touch controller raises none at all on such a field rather than
    /// stacking three handles at the start of an empty line.
    pub fn caret_geometry_is_meaningful(&self) -> bool {
        !(self.echo_mode == EchoMode::NoEcho && self.should_mask())
    }

    /// Apply the global accessibility text scale to the shaping engine(s).
    ///
    /// `scale` is `ctx.text_scale` (combined user×OS factor). The engines'
    /// logical `font_scale` is that factor times the
    /// [`text_style`](Self::text_style)'s size over
    /// [`engine_base_size`](Self::engine_base_size) — the factor alone when no
    /// style is set. When the product changes, the value text grows or shrinks
    /// (advances + line height + content height), a full relayout is forced,
    /// and the suffix engine is re-laid out at the new scale so its width stays
    /// correct. Cheap no-op when nothing changed.
    pub fn apply_font_scale(&mut self, scale: f32) {
        let target = scale * self.style_size_factor();
        if (self.applied_font_scale - target).abs() <= f32::EPSILON {
            return;
        }
        self.applied_font_scale = target;
        self.engine.set_font_scale(target);
        self.needs_full_layout = true;
        if let Some(engine) = self.suffix_engine.as_mut() {
            engine.set_font_scale(target);
        }
        if !self.suffix.is_empty() {
            self.relayout_suffix_engine();
        }
    }

    /// The text style's size as a multiple of the engine's base size; `1.0`
    /// without a style.
    fn style_size_factor(&self) -> f32 {
        match &self.text_style {
            Some(style) if self.engine_base_size > 0.0 => style.size / self.engine_base_size,
            _ => 1.0,
        }
    }

    /// Lay the suffix engine out again from [`suffix`](Self::suffix), in the
    /// field's text style, and cache its width.
    pub fn relayout_suffix_engine(&mut self) {
        let Some(engine) = self.suffix_engine.as_mut() else {
            return;
        };
        let doc = TextDocument::new();
        let _ = doc.set_plain_text(&self.suffix);
        let mut flow = doc.snapshot_flow();
        if let Some(style) = &self.text_style {
            fill_text_style(&mut flow, style);
        }
        engine.layout_full(&flow);
        self.suffix_width = engine.max_content_width();
    }

    /// Adopt `bounds` as the field's viewport — the single writer of
    /// `viewport_origin` / `viewport_width`.
    ///
    /// Called from BOTH `TextInputField::place_children` (the authority — layout
    /// runs first) and `TextInputField::paint` (an idempotent echo). `viewport_width`
    /// is itself the change detector for `needs_full_layout`, so writing it
    /// without also raising that flag would blind the detector and silently drop
    /// the re-layout a resize is supposed to trigger. Keep the two welded here.
    ///
    /// Returns `true` if the width actually changed.
    pub fn sync_viewport(&mut self, bounds: teksilo_canvas::Rect) -> bool {
        self.viewport_origin = teksilo_canvas::Point::new(bounds.x, bounds.y);
        // Not welded to the width: nothing re-layouts on a height change (the
        // field is one line tall and the engine is told its own viewport
        // separately), and the touch affordances only need to read it back.
        self.viewport_height = bounds.height;
        let changed = (self.viewport_width - bounds.width).abs() > 0.5;
        if changed {
            self.viewport_width = bounds.width;
            self.needs_full_layout = true;
        }
        changed
    }

    /// Run a full layout, applying secure masking. Installs the echo
    /// char on the engine (or clears it), and for `NoEcho` while masked
    /// lays out an empty source so nothing — not even length — is
    /// shown. The real `document` is never mutated: masking is
    /// display-only, so caret / selection / hit-test (all char-indexed)
    /// stay aligned because one echo char is emitted per source char.
    ///
    /// A [`text_style`](Self::text_style)'s family and weight are filled onto
    /// the disposable layout snapshot here, never onto the document.
    pub fn layout_full_masked(&mut self) {
        let masked = self.should_mask();
        let echo = if masked && self.echo_mode != EchoMode::NoEcho {
            Some(self.echo_char)
        } else {
            None
        };
        if self.engine.echo_char() != echo {
            self.engine.set_echo_char(echo);
        }
        let mut flow = if masked && self.echo_mode == EchoMode::NoEcho {
            self.empty_doc.snapshot_flow()
        } else {
            self.document.snapshot_flow()
        };
        if let Some(style) = &self.text_style {
            fill_text_style(&mut flow, style);
        }
        self.engine.layout_full(&flow);
    }

    /// Drain the local event queue. Returns `true` if any events
    /// were processed (the frame loop should re-layout).
    pub fn drain_events(&mut self) -> bool {
        let drained: Vec<DocumentEvent> = {
            let mut q = self.event_queue.lock().expect("event queue mutex poisoned");
            q.drain(..).collect()
        };
        // A recorded write since the last drain (an undo, a paste, the
        // application writing the bound text) reverted the composition, if one
        // was shown.
        self.composition.reconcile(&self.document);

        let mut had_events = false;
        for event in drained {
            had_events = true;
            match event {
                DocumentEvent::ContentsChanged { .. }
                | DocumentEvent::DocumentReset
                | DocumentEvent::FlowElementsInserted { .. }
                | DocumentEvent::FlowElementsRemoved { .. }
                | DocumentEvent::BlockCountChanged(_) => {
                    self.pending_text_changed = true;
                    self.needs_full_layout = true;
                }
                DocumentEvent::FormatChanged { .. }
                // text_input_field never installs a SyntaxHighlighter, so this
                // cannot arrive in practice; handle conservatively (full
                // relayout) for exhaustiveness and shared-document safety.
                | DocumentEvent::HighlightPaintChanged { .. } => {
                    self.needs_full_layout = true;
                }
                DocumentEvent::UndoRedoChanged { can_undo, can_redo } => {
                    self.pending_undo_redo = Some((can_undo, can_redo));
                }
                // `TextInserted` is attribution, not layout: it says which
                // channel some text arrived through, alongside the
                // `ContentsChanged` that already told this state everything it
                // needs in order to relay out. Reacting to it as well would
                // relayout twice for one edit.
                DocumentEvent::TextInserted { .. }
                | DocumentEvent::ModificationChanged(_)
                | DocumentEvent::LongOperationProgress { .. }
                | DocumentEvent::LongOperationFinished { .. } => {}
            }
        }

        if had_events {
            self.content_dirty = true;
        }

        had_events
    }
}

/// The size the private engine's default font is registered at. The engine is
/// built with an explicit registrar rather than `RichTextEngine::private_default`
/// so this number is the field's own, not a private constant of the registrar.
pub(crate) const PRIVATE_ENGINE_BASE_SIZE: f32 = 14.0;

/// The engine a field shapes with until `build` finds the app's shared
/// typesetter — and for good under a headless test.
pub(crate) fn private_engine() -> RichTextEngine {
    RichTextEngine::private_with_registrar(&EmbeddedInterRegistrar::with_size(
        PRIVATE_ENGINE_BASE_SIZE,
    ))
}

/// Fill a text style's family and weight onto every text fragment of a layout
/// snapshot that does not name its own.
///
/// The size is not filled here: a fragment carries an integer point size, and a
/// style's size is a float that the global text scale multiplies anyway. It
/// reaches the engine as its logical font scale instead (see
/// [`TextInputState::apply_font_scale`]).
///
/// A block with no fragment — an empty field — is given an empty one carrying
/// the style, the way `teksilo_text`'s editor typography defaults do it, so the
/// empty line is measured in the face its first character will use and the
/// caret does not change height on the first keystroke.
pub(crate) fn fill_text_style(flow: &mut FlowSnapshot, style: &TextStyle) {
    let fill = |format: &mut TextFormat| {
        if format.font_family.is_none() {
            format.font_family = Some(style.family.clone());
        }
        if format.font_weight.is_none() {
            format.font_weight = Some(u32::from(style.weight.0));
        }
    };
    for element in &mut flow.elements {
        let FlowElementSnapshot::Block(block) = element else {
            // A single-line field holds one plain paragraph: no table, no frame.
            continue;
        };
        if block.fragments.is_empty() {
            let mut format = TextFormat::default();
            fill(&mut format);
            block.fragments.push(FragmentContent::Text {
                text: String::new(),
                format,
                offset: 0,
                length: 0,
                element_id: 0,
                word_starts: Vec::new(),
            });
            continue;
        }
        for fragment in &mut block.fragments {
            if let FragmentContent::Text { format, .. } = fragment {
                fill(format);
            }
        }
    }
}

/// Sync the cursor position and selection signals from the current
/// cursor state. Called after any keyboard or mouse action that moves
/// the caret.
pub(crate) fn sync_cursor_signals(state: &SharedState) {
    // The signal writes run under a **shared** borrow, deliberately: an
    // observer downstream of `cursor_position` may read this state back (a
    // composite's caret mirror does), and a mutable borrow held across the
    // notification would turn that read into a panic.
    {
        let st = state.borrow();
        publish_cursor_signals(&st);
    }
    // Reset blink phase so the caret pops on immediately after movement.
    let mut st = state.borrow_mut();
    st.blink.restart();
    st.caret_visible.set(true);
}

/// [`sync_cursor_signals`] for a caller that already holds the borrow.
///
/// The touch controller reaches this surface through a `&mut TextInputState` —
/// its [`TextHitSource`](teksilo_core::text_touch::TextHitSource) is
/// implemented over the state itself, not over the `Rc` — so every selection it
/// writes has to publish from inside the borrow it is already holding.
pub(crate) fn sync_cursor_signals_in(st: &mut TextInputState) {
    publish_cursor_signals(st);
    st.blink.restart();
    st.caret_visible.set(true);
}

/// Write the caret, anchor and has-selection signals from the live cursor,
/// each only when it changed.
///
/// The caret and anchor are bound at `AccessibilityOnly`, so a write here is
/// what re-walks the field's node for a reader; an unconditional write would
/// re-walk it on every frame. No blink restart, unlike
/// [`sync_cursor_signals`]: the frame tick calls this, and a caret that
/// restarted its blink every frame would never blink.
pub(crate) fn publish_cursor_signals(st: &TextInputState) {
    let pos = st.cursor.position();
    let anchor = st.cursor.anchor();
    let has_sel = st.cursor.has_selection();
    if st.cursor_position.get() != pos {
        st.cursor_position.set(pos);
    }
    if st.cursor_anchor.get() != anchor {
        st.cursor_anchor.set(anchor);
    }
    if st.has_selection.get() != has_sel {
        st.has_selection.set(has_sel);
    }
}

#[cfg(test)]
mod secure_tests {
    use super::*;

    fn cfg(
        secure: bool,
        echo_mode: EchoMode,
        revealed: Option<Signal<bool>>,
        allow_copy: bool,
    ) -> TextInputConfig {
        TextInputConfig {
            initial_text: "abc".to_string(),
            max_length: None,
            read_only: false,
            on_submit: None,
            on_access_set_value: None,
            on_text_inserted: None,
            writing_tools: Prop::Static(true),
            on_blur: None,
            on_commit: None,
            char_filter: None,
            placeholder: String::new(),
            suffix: String::new(),
            secure,
            echo_mode,
            echo_char: '\u{2022}',
            revealed,
            at_reveal_policy: AtRevealPolicy::SwapRole,
            allow_copy,
            focus_signal: Signal::new(false),
        }
    }

    #[test]
    fn plain_field_never_masks_and_allows_copy() {
        let st = TextInputState::new(cfg(false, EchoMode::Masked, None, true));
        let st = st.borrow();
        assert!(!st.should_mask());
        assert!(st.reveal_active());
        assert!(st.copy_allowed());
    }

    #[test]
    fn masked_secure_field_masks_and_blocks_copy() {
        let st = TextInputState::new(cfg(true, EchoMode::Masked, None, false));
        let st = st.borrow();
        assert!(st.should_mask());
        assert!(!st.reveal_active());
        assert!(!st.copy_allowed(), "masked secure field must block copy");
    }

    #[test]
    fn revealed_secure_field_unmasks_and_allows_copy() {
        let revealed = Signal::new(true);
        let st = TextInputState::new(cfg(true, EchoMode::Masked, Some(revealed), false));
        let st = st.borrow();
        assert!(!st.should_mask());
        assert!(st.copy_allowed(), "copy allowed once revealed");
    }

    #[test]
    fn allow_copy_opt_in_permits_copy_while_masked() {
        let st = TextInputState::new(cfg(true, EchoMode::Masked, None, true));
        let st = st.borrow();
        assert!(st.should_mask(), "still visually masked");
        assert!(st.copy_allowed(), "developer opted into copy");
    }

    #[test]
    fn reveal_while_typing_unmasks_only_when_focused() {
        let st = TextInputState::new(cfg(true, EchoMode::RevealWhileTyping, None, false));
        assert!(st.borrow().should_mask(), "masked when unfocused");
        {
            let mut st = st.borrow_mut();
            st.has_focus = true;
            st.focus_signal.set(true);
        }
        let s = st.borrow();
        assert!(!s.should_mask(), "revealed while focused");
        assert!(s.copy_allowed(), "copy allowed while revealed by typing");
    }
}
