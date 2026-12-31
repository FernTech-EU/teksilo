// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `TextInputField` — editable single-line text surface primitive.
//!
//! This is the raw editing primitive that powers the styled
//! `TextInput` composite and any
//! other widget that needs inline editable text — `SpinBox` being
//! the primary second consumer.
//!
//! Unlike `TextInput`, `TextInputField` paints no frame, no
//! placeholder overlay, no validation border, and hosts no trailing
//! slots: it is the focusable text area only. Compose it yourself
//! with `RectWidget`, `Padding`, icons, clear buttons, etc. to
//! build a styled control. Focus indication is the composite's
//! responsibility — the Int UI convention is to thicken the
//! enclosing frame's border to `focus_ring_width` and recolor it
//! to the accent focus-ring color.
//!
//! Features:
//! - Bound `Signal<String>` for two-way text binding.
//! - Full keyboard editing (arrow keys, Home/End, Backspace/Delete,
//!   Ctrl+X/C/V, Ctrl+A, Ctrl+Z/Y), IME commit, and pointer caret
//!   positioning and drag-select.
//! - Optional per-character input filter
//!   ([`TextInputField::char_filter`]), max-length cap
//!   ([`TextInputField::max_length`]), and read-only mode
//!   ([`TextInputField::read_only`]).
//! - Commit hooks: Enter fires
//!   [`on_submit_fn`](TextInputField::on_submit_fn) and focus loss
//!   fires [`on_blur_fn`](TextInputField::on_blur_fn), only on a real
//!   focus loss. [`on_commit_fn`](TextInputField::on_commit_fn) runs once per
//!   edit, on whichever of a no-focus command and a blur comes first. The [validator](TextInputField::validator) runs on focus
//!   loss and also when a click on a control that takes no focus (a toolbar
//!   button) is about to run its command, so the command sees the value
//!   committed.
//! - Non-editable trailing
//!   [`suffix`](TextInputField::suffix), rendered flush-right inside
//!   the field's bounds (Qt's `QSpinBox::suffix`). Caret cannot
//!   enter it; clicks past the text end clamp to the last
//!   character.
//! - Appearance: [`text_style`](TextInputField::text_style) shapes the
//!   text in a `TextStyleRole` or a `TextStyle` (size, family, weight) and
//!   sizes the field to one line of it;
//!   [`text_alignment`](TextInputField::text_alignment) places a text
//!   narrower than the field at its start, centre or end;
//!   [`text_color`](TextInputField::text_color) colours the text and the
//!   caret, from a colour, a role or a signal.
//! - Direction: [`base_direction`](TextInputField::base_direction) is the
//!   direction the text reads in, by default its own (its first strongly
//!   directional character, else the declared `content_language`, else the
//!   window's). An unaligned text starts at the start edge of that
//!   direction, and the arrows move the caret the way they point.
//! - Right-click context menu (Cut / Copy / Paste / Select All).
//! - AccessKit `Role::TextInput` with value, selection, and
//!   character/word boundary metadata.
//!
//! # Example
//!
//! ```ignore
//! let text = ctx.signal(String::new());
//! ctx.add(
//!     TextInputField::new(text.clone())
//!         .placeholder("Enter a name…")
//!         .char_filter(|c| !c.is_ascii_digit())
//!         .on_submit_fn(|ctx| ctx.send_intent(MyIntent::Save)),
//! );
//! ```

mod input_document;
mod input_editor;
mod keyboard;
pub mod mask;
mod mouse;
pub(crate) mod state;
pub(crate) mod touch;
pub mod validator;
mod widget_impl;

use std::rc::Rc;
use teksilo_i18n::LocalizedString;

use crate::common::standard_edit;
use teksilo_canvas::{Canvas, Point, Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::accessibility::text_runs::{
    RetainedText, TextRunEmission, TextRunSource, push_text_runs,
};
use teksilo_core::build_context::BuildContext;
use teksilo_core::color_prop::{ColorProp, TextStyleProp};
use teksilo_core::event::EventResponse;
use teksilo_core::shortcut::StandardEdit;
use teksilo_core::signal::{Prop, Signal};
use teksilo_core::widget::{
    CursorIcon, EventContext, LayoutContext, PaintContext, Widget, WidgetPlacement,
};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;
use teksilo_text::text_document::SelectionType;
use teksilo_text::{CursorAffinity, CursorDisplay, RichTextEngine, SharedTypesetter};
use teksilo_tokens::{HAlignment, InputTokens, TextStyle, TypographyTokens};

use crate::common::interaction::InteractionState;
use crate::edit_source::EditSource;
use crate::menu_item::MenuItem;
use crate::menu_list::{MenuList, MenuSeparator};
use crate::text_paint::paint::{PaintParams, paint_frame};

use self::state::{
    AtPublished, CaretFollow, SharedState, TextInputConfig, TextInputState, TextInserted,
    publish_cursor_signals, sync_cursor_signals,
};
pub(crate) use self::state::{CharFilter, CommandFactory};

// `doc(no_inline)`: listed as re-exports of `mask` and `validator`, also
// where teksilo-widgets inlines this module, which would otherwise give each
// a second page here.
#[doc(no_inline)]
pub use self::mask::{InputMask, MaskClass, MaskError, MaskPosition};
#[doc(no_inline)]
pub use self::validator::{ValidationFeedback, ValidationOutcome, ValidatorFn};

// The caret blink period and the debounce window are shared with every other
// text surface — see `common::editor_runtime`. They used to be re-declared
// here as private constants ("same as RichTextEditor", said the comment),
// which is exactly the kind of duplication that drifts silently: two carets
// blinking at different rates is invisible to tests and obvious to users.
use crate::common::editor_runtime::CaretPolicy;
use teksilo_core::styles::density::spacing;

/// Horizontal scroll margin in pixels. The caret stays at least this
/// far from the left/right edge of the viewport.
const SCROLL_MARGIN: f32 = 4.0;

/// [`SCROLL_MARGIN`] scaled by the density's `spacing_factor`
/// (1.00 / 1.15 / 1.30).
fn scroll_margin(tokens: &InputTokens) -> f32 {
    spacing(SCROLL_MARGIN, tokens)
}

/// Default text-area height when the caller does not override it
/// via [`TextInputField::text_height`]. Sits close to the Int UI
/// `TEXT_FIELD_HEIGHT` recipe constant (in
/// `crate::styles::recipe_text_input_style`) minus its border and
/// vertical padding — the 18 dp the `TextInput` composite passes —
/// so a bare `TextInputField` added to a tree without its composite
/// still looks right.
const DEFAULT_TEXT_HEIGHT: f32 = 20.0;

/// The semantic purpose of a text field, surfaced to assistive technology as
/// a specialised AccessKit role (WCAG 1.3.5 Identify Input Purpose / EN 301 549).
///
/// This is the in-framework-achievable part of SC 1.3.5: a screen reader
/// announces "email, edit text" instead of a generic "edit text". The FULL
/// HTML `autocomplete`-token vocabulary (`given-name`, `postal-code`,
/// `cc-number`, …) that drives OS/browser autofill has **no representation in
/// AccessKit 0.24** and therefore cannot be exposed from Teksilo — see
/// `docs/a11y/a11y_issues.md`. Password entry is configured via
/// [`TextInputField::secure`], not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputPurpose {
    /// Ordinary free text (`Role::TextInput`).
    #[default]
    Normal,
    /// Email address (`Role::EmailInput`).
    Email,
    /// Telephone number (`Role::PhoneNumberInput`).
    Phone,
    /// URL (`Role::UrlInput`).
    Url,
    /// Numeric entry — e.g. a quantity or code (`Role::NumberInput`).
    Number,
    /// Search query (`Role::SearchInput`).
    Search,
}

impl InputPurpose {
    /// The AccessKit role for a non-secure field with this purpose.
    pub(crate) fn to_role(self) -> teksilo_core::accesskit::Role {
        use teksilo_core::accesskit::Role;
        match self {
            InputPurpose::Normal => Role::TextInput,
            InputPurpose::Email => Role::EmailInput,
            InputPurpose::Phone => Role::PhoneNumberInput,
            InputPurpose::Url => Role::UrlInput,
            InputPurpose::Number => Role::NumberInput,
            InputPurpose::Search => Role::SearchInput,
        }
    }
}

/// How a secure ([`TextInputField::secure`]) field echoes typed
/// characters. Mirrors Qt's `QLineEdit::EchoMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EchoMode {
    /// Replace every character with the echo glyph (default `'•'`).
    /// The plaintext stays in the bound `Signal<String>` but never
    /// reaches the text engine while masked.
    #[default]
    Masked,
    /// Show nothing at all — not even the length. The caret stays at
    /// the start. Qt's `NoEcho`.
    NoEcho,
    /// Show plaintext while the field is focused (being edited) and
    /// re-mask on blur. Qt's `PasswordEchoOnEdit`.
    RevealWhileTyping,
}

/// How a *revealed* secure field reports to assistive technology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AtRevealPolicy {
    /// When revealed, expose the field as a normal `Role::TextInput`
    /// carrying the plaintext value — matching what is visibly on
    /// screen and the web `type=password ↔ type=text` swap. When
    /// masked, it reverts to `Role::PasswordInput`. (Default.)
    #[default]
    SwapRole,
    /// Always report `Role::PasswordInput` and never expose plaintext
    /// to assistive tech, even while visually revealed. Higher
    /// confidentiality at the cost of consistency with the screen.
    AlwaysProtected,
}

/// Editable single-line text surface primitive.
///
/// See the [module docs](self) for the full feature list and a
/// compositional example.
pub struct TextInputField {
    // ── Configuration (builder methods, consumed in build) ───────────
    text: Signal<String>,
    /// Enabled state, static or reactive; forwarded to the arena at build
    /// time.
    enabled: Prop<bool>,
    read_only: bool,
    max_length: Option<usize>,
    placeholder: String,
    on_submit: Option<CommandFactory>,
    on_access_set_value: Option<super::text_input_field::state::AccessSetValue>,
    /// See [`on_text_inserted`](Self::on_text_inserted). Kept as an `Rc` and
    /// cloned into the state, so a rebuild keeps reporting.
    on_text_inserted: Option<TextInserted>,
    /// See [`writing_tools`](Self::writing_tools).
    writing_tools: Prop<bool>,
    on_blur: Option<CommandFactory>,
    on_commit: Option<CommandFactory>,
    char_filter: Option<CharFilter>,
    /// Fixed trailing label rendered inside the field's border.
    /// Accepts both plain strings and `Signal<String>` — when bound,
    /// the field re-measures the suffix and relayouts each time the
    /// signal fires, so composites like `SpinBox` can derive the
    /// suffix from the widget state (e.g. hide it while
    /// `special_value_text` is active).
    suffix: Prop<String>,
    text_height: Option<f32>,
    /// See [`press_band`](Self::press_band).
    press_band: teksilo_canvas::EdgeInsets,
    /// See [`default_name`](Self::default_name).
    default_name: Option<LocalizedString>,
    /// See [`text_style`](Self::text_style). `None` shapes in the engine's
    /// default font, as every field did before the style could be chosen.
    text_style: Option<TextStyleProp>,
    /// See [`text_alignment`](Self::text_alignment).
    text_alignment: Option<HAlignment>,
    /// See [`base_direction`](Self::base_direction).
    base_direction: Prop<crate::text_base_direction::TextBaseDirection>,
    /// See [`text_color`](Self::text_color). `None` paints the theme's
    /// primary text colour.
    text_color: Option<ColorProp>,
    external_interaction: Option<Signal<InteractionState>>,

    /// Optional input mask. When set, the field auto-derives a
    /// placeholder template (`__/__/____` for `99/99/9999`) and
    /// rejects non-fitting characters via a position-aware filter
    /// composed with the user's `char_filter`. See [`InputMask`] for
    /// the grammar.
    mask: Option<InputMask>,
    /// Visible char used for unfilled editable positions in the mask
    /// template. Defaults to the `TEXT_FIELD_MASK_PLACEHOLDER_CHAR`
    /// recipe constant (in `crate::styles::recipe_text_input_style`,
    /// `_`).
    mask_placeholder_override: Option<char>,
    /// Validator closure called on every commit (Enter, Tab-out,
    /// blur). Returns a [`ValidationOutcome`] that drives
    /// [`feedback`](Self::validation_feedback_signal).
    validator: Option<ValidatorFn>,
    /// Published feedback signal. Composites bind to this to render
    /// the inline validation strip below the field.
    feedback: Signal<ValidationFeedback>,

    // ── Secure / password masking (set via `secure`) ────────────────
    secure: bool,
    echo_mode: EchoMode,
    echo_char: char,
    revealed: Option<Signal<bool>>,
    at_reveal_policy: AtRevealPolicy,
    allow_copy: bool,

    /// Semantic purpose → specialised AT role (WCAG 1.3.5). Ignored while the
    /// field is `secure` (password role wins).
    input_purpose: InputPurpose,

    /// ARIA combobox wiring — see [`active_descendant`](Self::active_descendant).
    active_descendant: Option<Signal<Option<WidgetId>>>,
    /// The listbox this field drives, if any — see
    /// [`controls`](Self::controls).
    controls: Option<Signal<Option<WidgetId>>>,
    /// The rest of the ARIA combobox wiring, for a field that opens a popup of
    /// its own (a `SearchField` with suggestions). See `has_popup`.
    has_popup: Option<teksilo_core::accesskit::HasPopup>,
    auto_complete: Option<teksilo_core::accesskit::AutoComplete>,
    expanded: Option<Signal<bool>>,

    // ── Internal (set during build) ─────────────────────────────────
    state: Option<SharedState>,
    /// Interaction signal actually used at runtime. Either the one
    /// supplied by a wrapping composite via
    /// [`TextInputField::interaction_signal`] or a fresh one owned
    /// by the field. Read by the focus handler to repaint a
    /// parent's focus ring / border on gain/loss.
    interaction: Signal<InteractionState>,
    /// Mirror of the inner state's `cursor_position` for external
    /// readers. Wired in `build()` via a `ctx.effect`. Composing
    /// widgets that need the caret (e.g. `DateEdit` for segment
    /// stepping) read this via [`TextInputField::caret_position`].
    caret_position: Signal<usize>,
    /// Late-bound handle to the inner `SharedState`, populated in
    /// `build()`. Lets composing widgets capture a `caret_setter`
    /// closure BEFORE the field is moved into the tree, then call
    /// it later to programmatically reposition the caret. Required
    /// because the inner state doesn't exist before `build()` runs,
    /// but the composing widget loses ownership of `self` once it
    /// hands the field to `ctx.add(...)`.
    state_slot: std::rc::Rc<std::cell::RefCell<Option<SharedState>>>,
    /// Minted with the widget, not with its state, so a [`TextFieldHandle`]
    /// taken before `build` observes the signal the built widget writes.
    focus_signal: Signal<bool>,
    /// Touch selection: the controller, and the ids of the two overlays it
    /// raises. Minted with the widget rather than in `build` so the handle
    /// survives a rebuild even though the controller inside it is replaced.
    /// See [`touch`].
    pub(crate) touch: Rc<touch::FieldTouch>,
    /// Natural intrinsic width in logical pixels, cached during
    /// `build()`. When an [`InputMask`] is set, this measures the
    /// mask's worst-case filled template (e.g. `00/00/0000`, plus a
    /// safety `M`) in the theme body font and adds a small caret
    /// slack — so a date / time / phone field reports a width that
    /// matches its content envelope instead of the generic 200 dp
    /// fallback. Composing widgets like `DateEdit` rely on this so
    /// their unconstrained natural width tracks the format pattern.
    natural_width: f32,
    /// What the field's text measured, kept for the accessibility pass.
    ///
    /// A reader reviewing the field by character, word or line needs
    /// per-character extents, and the editing engine's own layout is not
    /// reachable from `accessibility()`. Written by `place_children` — the
    /// first pass that knows the final width — and again by `paint`, because
    /// a keystroke dirties the field at `RepaintOnly` / `AccessibilityOnly`
    /// and never relayouts: geometry taken from `place_children` alone would
    /// be one edit stale for as long as anyone is typing.
    retained: Rc<std::cell::RefCell<Option<RetainedText>>>,
}

impl std::fmt::Debug for TextInputField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextInputField")
            .field("placeholder", &self.placeholder)
            .field("enabled", &self.enabled.get())
            .field("read_only", &self.read_only)
            .finish_non_exhaustive()
    }
}

impl TextInputField {
    /// Construct a new field bound to `text`.
    pub fn new(text: Signal<String>) -> Self {
        let state_slot: std::rc::Rc<std::cell::RefCell<Option<SharedState>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        Self {
            text,
            enabled: Prop::Static(true),
            read_only: false,
            max_length: None,
            placeholder: String::new(),
            on_submit: None,
            on_access_set_value: None,
            on_text_inserted: None,
            writing_tools: Prop::Static(true),
            on_blur: None,
            on_commit: None,
            char_filter: None,
            suffix: Prop::Static(String::new()),
            text_height: None,
            press_band: teksilo_canvas::EdgeInsets::ZERO,
            default_name: None,
            text_style: None,
            text_alignment: None,
            base_direction: Prop::Static(crate::text_base_direction::TextBaseDirection::Auto),
            text_color: None,
            external_interaction: None,
            mask: None,
            mask_placeholder_override: None,
            validator: None,
            feedback: Signal::new(ValidationFeedback::Pristine),
            secure: false,
            echo_mode: EchoMode::Masked,
            echo_char: '\u{2022}',
            revealed: None,
            at_reveal_policy: AtRevealPolicy::SwapRole,
            allow_copy: true,
            input_purpose: InputPurpose::Normal,
            active_descendant: None,
            controls: None,
            has_popup: None,
            auto_complete: None,
            expanded: None,
            state: None,
            interaction: Signal::new(InteractionState::Idle),
            caret_position: Signal::new(0),
            state_slot: state_slot.clone(),
            focus_signal: Signal::new(false),
            touch: touch::FieldTouch::new(state_slot),
            natural_width: 200.0,
            retained: Rc::new(std::cell::RefCell::new(None)),
        }
    }

    /// Declarative placeholder string. The field itself paints
    /// nothing for placeholder — that visual is the composite
    /// parent's responsibility (`TextInput` overlays a
    /// `TextWidget`). The string is still stored here and published
    /// via AccessKit's `placeholder` property so screen readers
    /// announce it.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Set the enabled state, statically or reactively. Disabled blocks
    /// input and AccessKit interaction. Forwarded to the arena at build
    /// time.
    pub fn enabled(mut self, enabled: impl Into<Prop<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }

    /// Mark the field read-only. Caret and selection still work;
    /// inserts, deletes, paste, undo/redo, and cut are all no-ops.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Hard cap on document length in `char`s (grapheme count is
    /// approximated — each `char` counts as one unit, matching
    /// `String::chars().count()`). Characters typed in the current frame
    /// and not inserted yet count too.
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = Some(max_length);
        self
    }

    /// Closure fired on `Enter`. Unlike `on_blur_fn`, this does
    /// not move focus — the field stays focused and the caret
    /// stays where it was.
    ///
    /// The bound `Signal<String>` holds every character typed before the
    /// `Enter` when it runs, those typed in the same frame included.
    pub fn on_submit_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self {
        self.on_submit = Some(Box::new(f));
        self
    }

    /// Handle an assistive technology's whole-value write, given the string it
    /// set.
    ///
    /// Leave it unset for a field whose bound `Signal<String>` **is** the
    /// value: the write has already landed and there is nothing to derive.
    ///
    /// Install one for a field whose text is a *projection* of a typed value,
    /// as `SpinBox` and the date and time editors are. There the string is
    /// only a display of the real value, so without this an
    /// `Action::SetValue` resolved against the inner text node changes what is
    /// shown, leaves the typed value stale until the next blur, and never
    /// fires the host's change callback — an assistive technology or an
    /// automation client sees a success and the wrong value. The composite's
    /// own node handles `SetValue` properly; this closes the same door on the
    /// text node beneath it.
    ///
    /// The string is handed over rather than read back from the bound signal
    /// because the document→signal sync is deferred to the next frame tick, so
    /// a host reading the signal here would parse the text from *before* this
    /// edit and revert.
    pub fn on_access_set_value(
        mut self,
        f: impl Fn(&str, &mut EventContext) -> bool + 'static,
    ) -> Self {
        self.on_access_set_value = Some(std::rc::Rc::new(f));
        self
    }

    /// Install a callback fired **where text lands** in the field, with the
    /// [`EditSource`] it came through and how many characters it was.
    ///
    /// Counts only, never content, so it is as safe on a password field as on
    /// any other. The count is of what actually landed: after the single-line
    /// strip, the [`char_filter`](Self::char_filter) and the
    /// [`max_length`](Self::max_length) truncation, so characters a filter
    /// refused were never written and are not reported.
    ///
    /// Fires for text arriving through:
    ///
    /// - the keyboard ([`EditSource::Keyboard`]), once per batched run of
    ///   typed characters;
    /// - the platform's text input system: an IME composition's settled
    ///   result, the emoji viewer and AutoFill ([`EditSource::Ime`]),
    ///   dictation ([`EditSource::Dictation`]) and Writing Tools
    ///   ([`EditSource::WritingTools`]), never for an intermediate
    ///   composition state;
    /// - a paste ([`EditSource::Clipboard`]);
    /// - an assistive technology, through AccessKit's `SetValue` and
    ///   `ReplaceSelectedText` ([`EditSource::Accessibility`]).
    ///
    /// It does **not** fire when the application writes the bound
    /// `Signal<String>`, nor for undo or redo: none of those is text arriving.
    ///
    /// The field is free while the callback runs: it is called once the field
    /// has finished with the event, frame or handle call that inserted the
    /// text, so it may read the field through its [`TextFieldHandle`]
    /// ([`text`](TextFieldHandle::text) holds the new text; the bound signal
    /// catches up at the frame) and write the bound signal, which reports
    /// nothing. Text it inserts through the handle (a paste) is reported to it
    /// again after it returns, never from inside it.
    ///
    /// Replaces any prior callback on this field.
    pub fn on_text_inserted(mut self, f: impl Fn(EditSource, usize) + 'static) -> Self {
        self.on_text_inserted = Some(Rc::new(f));
        self
    }

    /// Whether the system's Writing Tools may act on this field: on macOS,
    /// whether they may read its text and replace it with what they produce.
    /// Other platforms have no such feature, and there this changes nothing.
    ///
    /// Defaults to `true`. Pass `false`, or a `Signal<bool>` the application
    /// flips, for a field whose text must stay what the user wrote. A
    /// [`secure`](Self::secure) field never lets them in, whatever this says.
    ///
    /// Text Writing Tools do write arrives as [`EditSource::WritingTools`] in
    /// [`on_text_inserted`](Self::on_text_inserted).
    pub fn writing_tools(mut self, allowed: impl Into<Prop<bool>>) -> Self {
        self.writing_tools = allowed.into();
        self
    }

    /// Closure fired once per focus-loss, after selection/scroll
    /// have been reset and the [validator](Self::validator) has run.
    ///
    /// Only a real focus loss fires it. A click on a control built with
    /// `focus_on_click(false)` (a toolbar button, a menu bar title) blurs
    /// nothing: the field commits for it (its validator runs, and a
    /// composite such as `SpinBox` parses its text) while keeping focus,
    /// and this closure waits for focus to leave. Nor does the field's own
    /// context menu fire it when it takes focus: the menu holds focus only on
    /// loan
    /// ([`EventContext::focus_lost_to_own_menu`](teksilo_core::widget::EventContext::focus_lost_to_own_menu)).
    pub fn on_blur_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self {
        self.on_blur = Some(Box::new(f));
        self
    }

    /// Editing is finished, commit: run once per edit, after the
    /// [validator](Self::validator) and before the app's
    /// [`on_blur_fn`](Self::on_blur_fn). Use it for what must happen when the
    /// user is done with the text, such as saving it or parsing it into a
    /// value.
    ///
    /// It runs at the first of two moments. While the field keeps focus, it
    /// runs before the command of a click on a control that takes no focus
    /// (`focus_on_click(false)`: a toolbar button, a menu bar title), so that
    /// command sees the value (AppKit's `commitEditing`). On a real blur it
    /// runs unless such a click already ran it and nothing was typed since.
    /// The field's own context menu taking focus is no blur: focus comes back
    /// when it closes, and a move from the menu to anywhere else passes
    /// through the field first, which commits then.
    /// `on_blur_fn` means focus left and waits for a real blur; a composite
    /// such as `SpinBox` commits its parse through this same hook.
    pub fn on_commit_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self {
        self.on_commit = Some(Box::new(f));
        self
    }

    /// Per-character input-filter predicate. Applied uniformly to
    /// keyboard input, IME commits, and clipboard paste so a filtered
    /// field cannot receive disallowed characters through any path.
    /// Composes with `max_length` and the built-in control/newline
    /// strip (filter runs after the strip). Whole-string validity
    /// (e.g. "at most one decimal point") is a commit-time concern
    /// for the [validator](Self::validator).
    pub fn char_filter(mut self, f: impl Fn(char) -> bool + 'static) -> Self {
        self.char_filter = Some(Rc::new(f));
        self
    }

    /// Static non-editable trailing string rendered flush-right
    /// inside the field's bounds (Qt's `QSpinBox::suffix`). The
    /// caret cannot enter the suffix; clicks past the text end
    /// position the caret at the last editable character.
    ///
    /// Accepts a static `String`/`&str` or a reactive `Signal<String>` /
    /// `Prop<String>`; when bound, the field re-measures the suffix glyphs
    /// and relayouts the editable text viewport each time the signal fires.
    /// Typical use: a `SpinBox` with `special_value_text` binds an empty
    /// string to the suffix whenever the value equals `min`, and the
    /// configured unit string otherwise.
    pub fn suffix(mut self, text: impl Into<Prop<String>>) -> Self {
        self.suffix = text.into();
        self
    }

    /// Override the intrinsic text-area height. The field is a
    /// pure leaf with no theme lookup of its own; by default it
    /// reports `DEFAULT_TEXT_HEIGHT`. A wrapping composite like
    /// `TextInput` passes the `TEXT_FIELD_HEIGHT` recipe constant
    /// (in `crate::styles::recipe_text_input_style`) minus
    /// border + padding here so the visuals line up with the
    /// rest of the form.
    ///
    /// Wins over the line height a [`text_style`](Self::text_style) would
    /// derive: a composite that passes both asked for this height.
    pub fn text_height(mut self, height: f32) -> Self {
        self.text_height = Some(height);
        self
    }

    /// The frame's padding around this field, which a press claims for the
    /// field: a press there is a press on the text line, with its y put on the
    /// line, as a native line edit takes it.
    ///
    /// A composite that frames the field in a `Padding` passes the padding's
    /// insets here, and the field then wins every press the padding owns, for
    /// every kind of pointer, with focus, drag selection and multi-click all
    /// the field's own. It is a hit-only declaration (`Widget::hit_outset`):
    /// no layout or paint moves. The insets must not exceed the padding, since
    /// an outset never leaves the parent that owns it.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn press_band(mut self, band: teksilo_canvas::EdgeInsets) -> Self {
        self.press_band = band;
        self
    }

    /// The name the field is read by when nothing names it: a composite's
    /// built-in default ("Date", "Time"). Unlike an `access_label`, it gives
    /// way to a `labelled_by` relation, such as a `FormLayout` row label
    /// (see `AccessNodeBuilder::set_default_name`).
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn default_name(mut self, name: Option<LocalizedString>) -> Self {
        self.default_name = name;
        self
    }

    /// The style the text is shaped in: its size, family and weight.
    ///
    /// Accepts a [`TextStyleRole`](teksilo_tokens::TextStyleRole), resolved
    /// against the theme's typography and re-resolved when the theme changes,
    /// or a fixed [`TextStyle`]. The global text scale multiplies the size
    /// either way, as it does for every text in the tree.
    ///
    /// The style also sets the field's height: unless
    /// [`text_height`](Self::text_height) overrides it, the text area is one
    /// line of `size × line_height` tall, and the shaped line is centred in it.
    /// An 11 px style makes a short field, a 20 px one a tall field.
    ///
    /// The family resolves through the app's font registry like any other
    /// text: a family that is not registered falls back to the default face,
    /// with a warning on the console. The weight is honoured when the family
    /// has that weight (a variable face covers every weight). The style's
    /// `letter_spacing` is not applied to the editable text, and its
    /// `line_height` sizes the field without spacing the glyphs.
    ///
    /// Unset, the field shapes in the text engine's default font at its
    /// default size, exactly as before this setting existed.
    pub fn text_style(mut self, style: impl Into<TextStyleProp>) -> Self {
        self.text_style = Some(style.into());
        self
    }

    /// Where the text sits when it is narrower than the field.
    ///
    /// [`HAlignment::Leading`] puts it at the start of the field — the left
    /// edge in a left-to-right layout, the right edge in a right-to-left one —
    /// [`HAlignment::Center`] in the middle and [`HAlignment::Trailing`] at
    /// the end. Text wider than the field scrolls horizontally to follow the
    /// caret, as an unaligned field does. The caret, a click, the selection,
    /// the IME candidate window, the touch handles and the character extents a
    /// screen reader is given all follow the placement.
    ///
    /// Leading and trailing are those of the text's own direction (see
    /// [`base_direction`](Self::base_direction)), not the window's: in a
    /// right-to-left window, a Latin text aligned to its leading edge sits on
    /// the left.
    ///
    /// Unset, the text starts at the start edge of its own direction: the
    /// left for a left-to-right text, the right for a right-to-left one.
    pub fn text_alignment(mut self, alignment: HAlignment) -> Self {
        self.text_alignment = Some(alignment);
        self
    }

    /// The direction the text reads in, which decides where it starts, where
    /// an empty field puts its caret and which way a screen reader is told it
    /// runs. Accepts a [`TextBaseDirection`](crate::text_base_direction::TextBaseDirection) or a
    /// signal of one.
    ///
    /// [`Auto`](crate::text_base_direction::TextBaseDirection::Auto), the default, follows the
    /// text: its first strongly directional character, else the language
    /// declared with
    /// [`content_language`](teksilo_core::widget_builder::WidgetBuilder::content_language)
    /// on or above the field, else the window's direction. So an Arabic text
    /// reads right to left in a left-to-right window, and an empty field
    /// declared Arabic opens with its caret on the right. See
    /// [`text_base_direction`](crate::text_base_direction).
    ///
    /// The direction is given to the editing engine and nothing is written to
    /// the text: undo, the clipboard and the value are unaffected.
    pub fn base_direction(
        mut self,
        direction: impl Into<Prop<crate::text_base_direction::TextBaseDirection>>,
    ) -> Self {
        self.base_direction = direction.into();
        self
    }

    /// The colour of the text and of the caret.
    ///
    /// Accepts a [`Color`](teksilo_tokens::Color), a theme role, a
    /// `Signal<Color>` or a `Signal<TextRole>`, resolved against the theme
    /// every time the field paints, so a role follows the theme and a signal
    /// repaints the field when it changes. A disabled field paints the theme's
    /// disabled text colour whatever is set here, unless the colour is wrapped
    /// in [`ColorProp::undimmed`].
    ///
    /// A different colour at rest and while editing is a signal of the
    /// field's focus, which [`handle`](Self::handle) exposes before the field
    /// is built:
    ///
    /// ```ignore
    /// let field = TextInputField::new(text);
    /// let focused = field.handle().focused_signal();
    /// let field = field.text_color(focused.map(|f| {
    ///     if *f { TextRole::Primary } else { TextRole::Secondary }
    /// }));
    /// ```
    ///
    /// Unset, the text is the theme's primary text colour.
    pub fn text_color(mut self, color: impl Into<ColorProp>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// Bind an externally-owned `InteractionState` signal. The
    /// field writes `Focused` on focus gain and `Idle` on loss;
    /// other states (`Hovered`, `Pressed`, `Disabled`) are the
    /// composite's responsibility. When unset, the field owns a
    /// private signal that observers can still read via
    /// [`interaction`](TextInputField::interaction), but composites
    /// that drive a focus ring or border color usually want to
    /// push their own.
    pub fn interaction_signal(mut self, signal: Signal<InteractionState>) -> Self {
        self.external_interaction = Some(signal);
        self
    }

    /// Set an input mask (Qt grammar). Constrains accepted characters
    /// per position, auto-derives the empty-state template
    /// (`__/__/____` for `99/99/9999`), and routes typed chars
    /// through the mask's class filter.
    ///
    /// Composes with [`char_filter`](Self::char_filter): a char must
    /// pass *both* the mask's per-position class AND the user's
    /// `char_filter` to be accepted.
    ///
    /// On parse error (only the trailing-backslash case in practice),
    /// the mask is silently dropped — the field falls back to its
    /// no-mask behaviour rather than panicking.
    pub fn input_mask(mut self, mask: impl AsRef<str>) -> Self {
        match InputMask::parse(mask.as_ref()) {
            Ok(m) => self.mask = Some(m),
            Err(_) => self.mask = None,
        }
        self
    }

    /// Override the visible character used for unfilled editable mask
    /// positions. Default: the `TEXT_FIELD_MASK_PLACEHOLDER_CHAR`
    /// recipe constant (in `crate::styles::recipe_text_input_style`,
    /// `_`).
    pub fn mask_placeholder(mut self, c: char) -> Self {
        self.mask_placeholder_override = Some(c);
        self
    }

    /// Install a validator. The closure runs on every commit (Enter,
    /// Tab-out, focus loss) and returns a [`ValidationOutcome`] that
    /// drives [`validation_feedback_signal`](Self::validation_feedback_signal).
    ///
    /// **Does not run per-keystroke** — that's [`char_filter`](Self::char_filter)'s
    /// job. Mixing per-keystroke text rewriting with validation
    /// produces caret-jump bugs and is explicitly out of scope.
    pub fn validator(mut self, f: impl Fn(&str) -> ValidationOutcome + 'static) -> Self {
        self.validator = Some(Rc::new(f));
        self
    }

    /// Turn this into a secure (password) field with the given
    /// [`EchoMode`]. Masking happens at the text-engine layer (one echo
    /// glyph per source `char`), so the plaintext never reaches the
    /// shaper or glyph atlas while masked, and caret / selection /
    /// hit-test stay correct. Also defaults `allow_copy` to `false` and
    /// declares the focused node an `ImePurpose::Password` surface: on
    /// Windows and X11 the OS input method is off while it has focus, as in a
    /// native password field; on Wayland and macOS the input method is told
    /// the purpose, and a preedit is masked on screen and hidden from AT.
    /// Pair with [`revealed`](Self::revealed) for a reveal toggle.
    pub fn secure(mut self, echo_mode: EchoMode) -> Self {
        self.secure = true;
        self.echo_mode = echo_mode;
        self.allow_copy = false;
        self
    }

    /// Declare the field's semantic [`InputPurpose`] (WCAG 1.3.5), which
    /// selects a specialised AccessKit role (`EmailInput`, `PhoneNumberInput`,
    /// …) so screen readers announce the field's kind. Ignored while `secure`
    /// (the password role wins). Does not change IME behaviour — winit's
    /// `ImePurpose` has no email/number/url variants — nor drive OS autofill,
    /// which AccessKit cannot express (see `docs/a11y/a11y_issues.md`).
    pub fn input_purpose(mut self, purpose: InputPurpose) -> Self {
        self.input_purpose = purpose;
        self
    }

    /// Publish `active_descendant` pointing at the row a *separate* list is
    /// currently highlighting — the ARIA combobox pattern.
    ///
    /// Keyboard focus stays in this field while arrow keys move a highlight
    /// through a listbox elsewhere in the tree (a command palette, a
    /// type-ahead picker, a suggestion popup). Assistive technology follows
    /// the focused node's active descendant, so the announcement has to be
    /// published **here**, on the node that actually holds focus — not on the
    /// composite ancestor that owns the list. Without it the arrow keys move a
    /// highlight that is announced to nobody.
    ///
    /// Bound at `AccessibilityOnly`, so moving the highlight re-walks the AT
    /// tree without a rebuild or a repaint. Pair with [`controls`](Self::controls).
    pub fn active_descendant(mut self, active: Signal<Option<WidgetId>>) -> Self {
        self.active_descendant = Some(active);
        self
    }

    /// Publish a `controls` relation to the listbox this field drives, so an
    /// AT client can navigate from the input to the list it is filtering.
    /// The companion of [`active_descendant`](Self::active_descendant).
    pub fn controls(mut self, listbox: Signal<Option<WidgetId>>) -> Self {
        self.controls = Some(listbox);
        self
    }

    /// Say that this field opens a popup of the given kind (a suggestion
    /// list). Published on this node because it is the one that holds focus,
    /// which is where a screen reader reads a combobox's popup state.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn has_popup(mut self, popup: teksilo_core::accesskit::HasPopup) -> Self {
        self.has_popup = Some(popup);
        self
    }

    /// Say how the popup completes what is typed (`AutoComplete::List`: it
    /// lists completions).
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn auto_complete(mut self, mode: teksilo_core::accesskit::AutoComplete) -> Self {
        self.auto_complete = Some(mode);
        self
    }

    /// Whether the popup is open, published as an explicit `expanded` value,
    /// `false` included, so closing it leaves no stale `expanded = true`.
    /// Bound at `AccessibilityOnly`.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn expanded(mut self, open: Signal<bool>) -> Self {
        self.expanded = Some(open);
        self
    }

    /// Override the masking glyph (default `'•'`, U+2022). Any
    /// uniform-width character works; the engine emits exactly one per
    /// source `char`.
    pub fn echo_char(mut self, c: char) -> Self {
        self.echo_char = c;
        self
    }

    /// Bind the reveal toggle. When the signal is `true` the field
    /// shows plaintext regardless of [`EchoMode`]; when `false` it
    /// masks. Shared with the eye `IconButton::visibility_toggle`.
    pub fn revealed(mut self, revealed: Signal<bool>) -> Self {
        self.revealed = Some(revealed);
        self
    }

    /// How a *revealed* secure field reports to assistive tech. Default
    /// [`AtRevealPolicy::SwapRole`].
    pub fn at_reveal_policy(mut self, policy: AtRevealPolicy) -> Self {
        self.at_reveal_policy = policy;
        self
    }

    /// Permit (or forbid) copy / cut. Plain fields default `true`;
    /// [`secure`](Self::secure) flips the default to `false`. Even when
    /// `false`, copy is allowed while the field is revealed.
    pub fn allow_copy(mut self, allow: bool) -> Self {
        self.allow_copy = allow;
        self
    }

    /// Reactive handle on the published [`ValidationFeedback`] state.
    /// Composites bind to this to render the inline feedback strip
    /// below the field. Always present; reads `Pristine` until the
    /// first commit (or forever if no validator is installed).
    pub fn validation_feedback_signal(&self) -> Signal<ValidationFeedback> {
        self.feedback.clone()
    }

    /// The `Signal<String>` this field is bound to.
    pub fn text(&self) -> Signal<String> {
        self.text.clone()
    }

    /// Adopt an existing handle instead of minting one.
    ///
    /// For a composing widget — `TextInput` wraps this field — that must hand
    /// out a handle of its own **before** it builds the field it will delegate
    /// to. Sharing the slot and the focus signal makes the wrapper's handle and
    /// the field's the same handle, rather than two that agree by accident.
    pub fn share_handle(mut self, handle: &TextFieldHandle) -> Self {
        self.state_slot = handle.slot.clone();
        self.focus_signal = handle.focus_signal.clone();
        self
    }

    /// A live handle on this field, valid before and after `build`.
    ///
    /// The counterpart of `RichTextEditor::handle`, and the reason it exists:
    /// an application that routes Undo, Cut, Copy, Paste and Select All to
    /// "whichever text surface holds the caret" has to be able to *drive* every
    /// such surface, not only the rich editors. Without this, a menu built for
    /// those commands can only grey them out over a rename field or a search
    /// box while the field's own key handling still works — a menu that lies
    /// about what the keyboard can do.
    ///
    /// Like `caret_setter`, the handle reaches its state through the slot the
    /// widget late-populates, so it may be taken while the tree is being
    /// described and used once it is live.
    pub fn handle(&self) -> TextFieldHandle {
        TextFieldHandle {
            slot: self.state_slot.clone(),
            focus_signal: self.focus_signal.clone(),
        }
    }

    /// The interaction signal this field writes on focus changes.
    /// Call before inserting the field into the tree.
    pub fn interaction(&self) -> Signal<InteractionState> {
        self.interaction.clone()
    }

    /// Reactive caret position in the field's text (in `usize` char
    /// offsets). Updates after every keyboard or pointer action that
    /// moves the cursor. Used by composing widgets that need to know
    /// where the caret is — e.g. `DateEdit` reads this to figure out
    /// which date segment Up/Down should step.
    pub fn caret_position(&self) -> Signal<usize> {
        self.caret_position.clone()
    }

    /// Returns a callable that programmatically sets the caret
    /// position (in char offsets) on the field. Capture this on the
    /// builder BEFORE `ctx.add(...)` consumes the field; call it
    /// after a programmatic text rewrite to restore the caret to the
    /// right column instead of leaving it at the document end (the
    /// default behaviour of `cursor.insert_text`).
    ///
    /// The returned closure becomes a no-op until `build()` runs;
    /// after build it walks the field's inner state and moves the
    /// document cursor to `position`, clamped to the document
    /// length. Used by `DateEdit` / `TimeEdit` segment-stepping to
    /// keep the caret within its current segment after Up/Down.
    pub fn caret_setter(&self) -> std::rc::Rc<dyn Fn(usize)> {
        let slot = self.state_slot.clone();
        std::rc::Rc::new(move |position: usize| {
            if let Some(state) = slot.borrow().as_ref() {
                let st = state.borrow();
                st.cursor
                    .set_position(position, teksilo_text::text_document::MoveMode::MoveAnchor);
                let actual = st.cursor.position();
                if st.cursor_position.get() != actual {
                    st.cursor_position.set(actual);
                }
            }
        })
    }
}

impl TextInputField {
    /// Shape the field's text once more and keep the geometry.
    ///
    /// The whole line is measured with no width cap: the field scrolls
    /// rather than ellipsizes, so every character has an extent even while
    /// it sits outside the viewport, and `accessibility` slides the result
    /// by the scroll offset.
    fn retain_text_geometry(
        &self,
        bounds: Rect,
        style: &TextStyle,
        backend: &Rc<std::cell::RefCell<dyn teksilo_canvas::TextBackend>>,
        base_direction: teksilo_core::accesskit::TextDirection,
    ) {
        let Some(state) = self.state.as_ref() else {
            return;
        };
        let text = {
            let st = state.borrow();
            let text = st.document.to_plain_text().unwrap_or_default();
            if !st.should_mask() {
                text
            } else if st.echo_mode == EchoMode::NoEcho {
                String::new()
            } else {
                // Masking happens inside the editing engine precisely so the
                // secret never reaches the shaper or the glyph atlas; measuring
                // it here would put it there. Measure what is painted instead,
                // the mask, which is also the text a masked field's runs carry.
                st.echo_char.to_string().repeat(text.chars().count())
            }
        };
        let layout = backend.borrow_mut().layout_single_line(&text, style, None);
        *self.retained.borrow_mut() = Some(RetainedText {
            text,
            geometry: layout.geometry.clone(),
            bounds,
            base_direction,
        });
    }

    /// The style the field's text is measured in for the accessibility pass,
    /// at the scale the tree is laid out at. `typography` is the layout or
    /// paint context's, which the global text scale has already been applied
    /// to; a fixed style is scaled here to match.
    ///
    /// Without a style this is the body style, as it has always been.
    fn measured_style(&self, typography: &TypographyTokens, text_scale: f32) -> TextStyle {
        match &self.text_style {
            None => typography.body.clone(),
            Some(TextStyleProp::Role(role)) => role.resolve(typography),
            Some(TextStyleProp::Static(style)) => TextStyle {
                size: style.size * text_scale,
                ..style.clone()
            },
        }
    }

    /// The text area's height at a text scale of 1: the explicit
    /// [`text_height`](Self::text_height), else one line of the resolved
    /// [`text_style`](Self::text_style), else the default.
    fn base_text_height(&self) -> f32 {
        if let Some(height) = self.text_height {
            return height;
        }
        self.state
            .as_ref()
            .and_then(|state| state.borrow().text_style.as_ref().map(line_height_of))
            .unwrap_or(DEFAULT_TEXT_HEIGHT)
    }

    /// Borrow the shared state. Panics if called before `build()`
    /// has run — the state is allocated in `build()` from the
    /// builder config.
    pub(crate) fn state(&self) -> &SharedState {
        self.state
            .as_ref()
            .expect("TextInputField::state called before build")
    }

    /// The suffix the field lays out and paints now, for the tests of the
    /// widgets that drive it.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn suffix_shown(&self) -> String {
        self.state().borrow().suffix.clone()
    }

    /// The built field's state, for the tests of the widgets that drive it
    /// ([`FieldProbe`]). Panics if called before `build()` has run.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn probe(&self) -> FieldProbe {
        FieldProbe(self.state().clone())
    }
}

/// What the tests of a widget built on the field read and set inside it: the
/// cursor, the text, the caret's place on screen. Not for widget code, which
/// goes through [`TextFieldHandle`].
// Runtime API (`crate::runtime`): used by teksilo-widgets' tests.
#[doc(hidden)]
pub struct FieldProbe(SharedState);

impl FieldProbe {
    /// Move the cursor to `anchor..position` (a caret when they are equal)
    /// without publishing it: the signals keep the old selection until
    /// [`sync_cursor_signals`](Self::sync_cursor_signals).
    pub fn set_cursor(&self, anchor: usize, position: usize) {
        use teksilo_text::text_document::MoveMode;
        let st = self.0.borrow();
        st.cursor.set_position(anchor, MoveMode::MoveAnchor);
        if position != anchor {
            st.cursor.set_position(position, MoveMode::KeepAnchor);
        }
    }

    /// Publish the cursor, as the field does after it moves the caret.
    pub fn sync_cursor_signals(&self) {
        state::sync_cursor_signals(&self.0);
    }

    /// `(anchor, position)` of the cursor.
    pub fn cursor(&self) -> (usize, usize) {
        let st = self.0.borrow();
        (st.cursor.anchor(), st.cursor.position())
    }

    /// The document's text.
    pub fn document_text(&self) -> String {
        self.0.borrow().document.to_plain_text().unwrap_or_default()
    }

    /// The caret area the field last reported to the platform's input method.
    pub fn last_ime_area(&self) -> Option<Rect> {
        self.0.borrow().last_ime_area
    }

    /// Whether the field lets the platform's writing tools at its text.
    pub fn writing_tools_allowed(&self) -> bool {
        self.0.borrow().writing_tools_allowed()
    }

    /// The caret before character `offset`, in window coordinates.
    pub fn caret_rect(&self, offset: usize) -> Rect {
        let st = self.0.borrow();
        let caret = st.engine.caret_rect(offset, CursorAffinity::Downstream);
        Rect::new(
            st.viewport_origin.x + caret[0] - st.scroll_x,
            st.viewport_origin.y + st.text_offset_y + caret[1],
            caret[2],
            caret[3],
        )
    }
}

/// One line of `style`, in logical pixels: its size times its line height.
pub(crate) fn line_height_of(style: &TextStyle) -> f32 {
    style.size * style.line_height
}

impl TextInputField {
    /// Resolve the field's direction for `language` and the window's
    /// direction, hand the editing engine the language and the directions it
    /// lays out with, and keep the resolved direction for placement and for
    /// the screen reader. A change forces the engine to lay out again.
    ///
    /// Run from layout and from paint: typing changes the text, and with it
    /// an `Auto` direction, without a layout pass.
    fn sync_direction(
        &self,
        st: &mut TextInputState,
        language: Option<&teksilo_core::language::LanguageTag>,
        window: teksilo_core::environment::LayoutDirection,
    ) {
        use crate::text_base_direction::{neutral_direction, to_engine};
        let base = self.base_direction.get();
        let engine_language = language.map(|tag| tag.as_str());
        let engine_direction = base.for_engine();
        let engine_neutral = to_engine(neutral_direction(language, window));
        if st.engine.default_language() != engine_language
            || st.engine.default_direction() != engine_direction
            || st.engine.neutral_direction() != engine_neutral
        {
            st.engine.set_default_language(engine_language);
            st.engine.set_default_direction(engine_direction);
            st.engine.set_neutral_direction(engine_neutral);
            st.needs_full_layout = true;
        }
        // The text the engine lays out: a mask is neutral, and a field with
        // no echo lays out nothing.
        let text = if st.should_mask() {
            String::new()
        } else {
            st.document.to_plain_text().unwrap_or_default()
        };
        st.resolved_direction = base.resolve(&text, language, window);
    }
}

/// Adjust `scroll_x` so the caret stays within the visible viewport.
///
/// `follow.text_viewport_width` is the portion of the viewport reserved for
/// editable text, i.e. `viewport_width - suffix_width`. Callers pass
/// the reduced width explicitly so the scroll never slides text
/// behind the non-editable suffix.
///
/// Paint runs it with what it has just measured and keeps that in
/// [`TextInputState::caret_follow`]; an input method's composition runs it
/// again with the kept values before it reports where the caret is.
///
/// With a [`text_alignment`](TextInputField::text_alignment) set, a text
/// that fits is placed by a *negative* scroll: every conversion between the
/// engine's space and the field's already subtracts `scroll_x` — paint, the
/// caret, hit-testing, the selection, the IME area, the touch handles, the
/// reader's character extents — so moving the text this way moves all of them
/// with it, and none can be forgotten. A text that overflows scrolls exactly as
/// an unaligned one does.
fn ensure_caret_visible_h(st: &mut TextInputState, follow: CaretFollow) {
    if !st.engine.has_full_layout() || follow.text_viewport_width <= 0.0 {
        return;
    }
    let pos = st.cursor.position();
    // Single-line input: no wrap, affinity is a no-op.
    let caret = st.engine.caret_rect(pos, CursorAffinity::Downstream);
    let caret_x = caret[0];
    let caret_w = caret[2].max(1.0);
    let vw = follow.text_viewport_width;

    // An unaligned text starts at the start edge of its own direction, which
    // for a right-to-left text is the right.
    let alignment = st
        .text_alignment
        .or(follow.rtl.then_some(HAlignment::Leading));
    if let Some(alignment) = alignment {
        // The caret's width is part of the run, or a trailing-aligned caret at
        // the end of the text would sit one pixel outside the clip.
        let run = st.engine.max_content_width() + caret_w;
        if run <= vw {
            st.scroll_x = -alignment.resolve(run, vw, follow.rtl);
            return;
        }
        // Overflowing: whatever offset placed a short text is not a scroll.
        st.scroll_x = st.scroll_x.max(0.0);
    }

    let margin = follow.margin;
    if caret_x - st.scroll_x < margin {
        st.scroll_x = (caret_x - margin).max(0.0);
    } else if caret_x + caret_w - st.scroll_x > vw - margin {
        st.scroll_x = caret_x + caret_w - vw + margin;
    }
}

/// Update the cached suffix text and re-run layout on the suffix
/// engine. Called from `build()` for the initial value and from
/// the reactive effect when the bound suffix signal fires.
fn relayout_suffix(state: &SharedState, new_text: &str) {
    let mut st = state.borrow_mut();
    st.suffix = new_text.to_string();
    if new_text.is_empty() {
        st.suffix_width = 0.0;
        // Leave the engine in place (cheap to reuse) but don't
        // lay out — paint skips the suffix when width is zero.
        return;
    }
    // No engine allocated (pure-static path that started empty and never
    // became non-empty) makes this a no-op — `build()` allocates the engine
    // eagerly for every bound suffix, so a late signal flip never reaches
    // that case.
    st.relayout_suffix_engine();
}

/// Paint glyphs from a pre-laid-out suffix `RenderFrame` at a fixed
/// origin. Decorations, selection rectangles, and caret are ignored —
/// the suffix is plain non-editable text, so only the glyph pass is
/// needed. Kept inline (rather than reusing `paint_frame`) to avoid
/// the `TextDocument` / `ImageCache` parameters `paint_frame`
/// requires for inline images the suffix never contains.
fn paint_suffix_glyphs(canvas: &mut Canvas, frame: &teksilo_text::RenderFrame, origin: Point) {
    use teksilo_canvas::GlyphQuad as CanvasGlyphQuad;
    for g in frame.glyphs.iter() {
        let quad = CanvasGlyphQuad {
            screen: [
                g.screen[0] + origin.x,
                g.screen[1] + origin.y,
                g.screen[2],
                g.screen[3],
            ],
            atlas: g.atlas,
            color: g.color,
            is_color: g.is_color,
        };
        canvas.draw_glyph_quad(quad);
    }
}

/// The band a selection is painted in. Two axes decide it, and they do *not*
/// decide it the same way:
///
/// | field focus | window | band |
/// | --- | --- | --- |
/// | focused | active | vivid `selection_bg_active` |
/// | focused | inactive | muted `selection_bg_inactive` |
/// | not focused | either | nothing — fully transparent |
///
/// **An entry that does not hold focus paints no selection**, which is what
/// every native single-line field does. A Win32 edit control hides the
/// selection on focus-out unless it was created with `ES_NOHIDESEL`, and
/// WinForms spells the same default `TextBoxBase.HideSelection = true`.
/// `QLineEdit::focusOutEvent` goes further and calls `deselect()` outright for
/// every focus reason except `ActiveWindowFocusReason` and `PopupFocusReason`.
/// On macOS an `NSTextField` that stops being first responder has its shared
/// field editor detached, so there is no selection left to draw. GTK's entry is
/// the one toolkit that keeps a defocused selection lit, and that has been
/// filed against it as a papercut rather than defended as a design.
///
/// The *window* axis is the one where dimming, not hiding, is correct — and
/// the same three toolkits say so: Qt's carve-out for `ActiveWindowFocusReason`
/// exists precisely so a focused field keeps its selection when the window goes
/// to the background, and AppKit renders it there in
/// `unemphasizedSelectedTextBackgroundColor`. Losing the window is not the same
/// event as losing the caret.
///
/// Multi-line editors (`RichTextEditor`, `CodeEditor`, `LogView`) are
/// deliberately **not** on this rule: `QTextEdit` / `NSTextView` / every code
/// editor keep a visible selection in a blurred view, because there the
/// selection is a region of a document the user is working with rather than a
/// transient edit state.
///
/// The selection *state* survives blur either way — the `on_focus(false)` arm
/// spells out why (the right-click Copy path needs it) — this decides only what
/// is drawn.
fn field_selection_color(
    colors: &teksilo_tokens::ColorTokens,
    window_active: bool,
    has_focus: bool,
) -> [f32; 4] {
    match (has_focus, window_active) {
        (false, _) => [0.0; 4],
        (true, true) => colors.selection_bg_active.to_array(),
        (true, false) => colors.selection_bg_inactive.to_array(),
    }
}

/// The first steps of [`tick`]: insert the typing batched for this frame,
/// drain the document's events and lay the text out again if they changed it,
/// so that the engine describes the field as it is now. Returns whether any
/// document event was drained.
///
/// An input method's composition runs it too, before it tells the platform
/// where the composition is (`keyboard::handle_ime_composition`): the preedit
/// has just gone into the document, and until the text is laid out again the
/// caret's offset after it is read off the text as it stood without it.
fn catch_up_layout(state: &mut TextInputState) -> bool {
    state.apply_pending_chars();

    let had_events = state.drain_events();

    if state.needs_full_layout && state.viewport_width > 0.0 {
        state.layout_full_masked();
        state.needs_full_layout = false;
        state.content_dirty = true;
    }

    had_events
}

/// Before a callback that reads the field's text runs (`on_submit`, the
/// validator, `on_commit`, `on_blur`): insert the typing batched for this
/// frame, write the text to the bound signal, and report the arrivals, all of
/// which the frame tick would otherwise do only after the callback. Call it
/// with the state not borrowed.
///
/// The bound signal is written here rather than left to the tick because the
/// callbacks read it: a key handled in the same frame as an edit (typing, a
/// Backspace) would hand them the text from before that edit.
fn settle_before_callback(state: &SharedState) {
    let publish = {
        let mut st = state.borrow_mut();
        st.apply_pending_chars();
        let text = st.document.to_plain_text().unwrap_or_default();
        (st.text_signal.get() != text).then(|| (st.text_signal.clone(), text))
    };
    if let Some((signal, text)) = publish {
        signal.set(text);
    }
    crate::common::notices::deliver(state);
}

/// Simplified frame-loop tick for single-line text input.
fn tick(state: &mut TextInputState, delta: f32) -> bool {
    // A composition the input method ended with its empty update and did not
    // commit before this frame was cancelled; the text it took the place of
    // goes back.
    keyboard::settle_cancelled_composition(state);
    let had_events = catch_up_layout(state);

    // Blink only when focused AND the host window is active — the caret hides
    // in an inactive window (the universal desktop convention). The shared
    // blink machine's inactive arm then turns it off, since `!caret_active`
    // now also covers the window-inactive case.
    let caret_active = state.has_focus && state.window_active;
    let caret_visible = state.caret_visible.clone();
    let wake = state.frame_wake_at.clone();
    // A single-line field always blinks (no read-only/static presets), so it
    // hands the shared machine a fixed `Blinking` policy.
    state.blink.tick(
        CaretPolicy::Blinking,
        caret_active,
        &caret_visible,
        wake.as_ref(),
    );

    if state.pending_text_changed {
        let new_text = state.document.to_plain_text().unwrap_or_default();
        if state.text_signal.get() != new_text {
            state.deferred_text_update = Some(new_text);
        }
    }

    if state.debounce.tick(delta) {
        if state.pending_text_changed {
            state.pending_text_changed = false;
        }
        if let Some((cu, cr)) = state.pending_undo_redo.take() {
            if state.can_undo.get() != cu {
                state.can_undo.set(cu);
            }
            if state.can_redo.get() != cr {
                state.can_redo.set(cr);
            }
        }
    }
    let debounce_work = state.pending_text_changed || state.pending_undo_redo.is_some();

    had_events || debounce_work
}

/// Handle AccessKit actions (SetValue, SetTextSelection, Focus).
fn handle_access_action(
    state: &SharedState,
    action: teksilo_core::accesskit::Action,
    data: Option<teksilo_core::accesskit::ActionData>,
    ctx: &mut EventContext,
) -> EventResponse {
    use teksilo_core::accesskit::{Action, ActionData};

    // What was typed in this frame goes in before the action reads or writes
    // the text. A selection carries its own offsets across it instead.
    if action != Action::SetTextSelection {
        state.borrow_mut().apply_pending_chars();
    }

    match (action, data) {
        (Action::SetTextSelection, Some(ActionData::SetTextSelection(sel))) => {
            let mut st = state.borrow_mut();
            // What was typed in this frame goes in where it was typed; the
            // reader's positions are in the text it was shown, without it.
            let mut ends = [sel.anchor.character_index, sel.focus.character_index];
            keyboard::apply_pending_chars_keeping(&mut st, &mut ends);
            let [anchor, focus] = ends;
            st.cursor
                .set_position(anchor, teksilo_text::text_document::MoveMode::MoveAnchor);
            st.cursor
                .set_position(focus, teksilo_text::text_document::MoveMode::KeepAnchor);
            drop(st);
            sync_cursor_signals(state);
            ctx.request_frame();
            EventResponse::Handled
        }
        // Both write arms are gated on the field being editable. The node
        // advertises neither action while `read_only` is set, but an adapter
        // dispatches what the technology asks for rather than what the node
        // offered — AT-SPI publishes `EditableText` off the interface set, not
        // off the action list — so a read-only `SpinBox`, `DateEdit`,
        // `TimeEdit`, `DateTimeEdit` or `DateRangeEdit` had its value rewritten
        // by anything that tried. Refusing here is the only place that covers
        // every host at once, and it reports the refusal instead of a silent
        // no-op.
        (Action::SetValue | Action::ReplaceSelectedText, _) if state.borrow().read_only => {
            EventResponse::Ignored
        }
        (Action::SetValue, Some(ActionData::Value(value))) => {
            // Snapshot the document before overwriting it. A host that refuses
            // the string has to be able to put the field back, and it cannot do
            // it from its own side: its revert writes the bound
            // `Signal<String>`, which still holds the *pre-edit* display at
            // this point (the document→signal sync is deferred to the next
            // frame tick), so the write is a no-op and the rejected string is
            // what the deferred sync then publishes.
            let before = {
                let st = state.borrow();
                st.document.to_plain_text().unwrap_or_default()
            };
            let st = state.borrow();
            st.cursor.select(SelectionType::Document);
            let _ = st.cursor.insert_text(value.as_ref());
            // A composite whose text only *projects* a typed value handles the
            // write itself, because an assistive technology's `SetValue` is a
            // finished edit, not a keystroke: without it a `SpinBox` would
            // show the new number, keep the old value until the next blur, and
            // never fire `on_value_changed`. It is handed the string, not left
            // to read the bound signal, which this edit has not synced yet.
            let host = st.on_access_set_value.clone();
            drop(st);
            sync_cursor_signals(state);
            ctx.request_frame();
            // The host owns the verdict: it parses, clamps and — on a string it
            // cannot read — reverts the display to the value the composite
            // still holds. Reporting `Handled` regardless told the technology a
            // write had landed when the field had just thrown it away, so
            // Orca's value entry and macOS's `setAccessibilityValue:` both read
            // back success on `"twelve"`.
            match host {
                Some(host) if !host(value.as_ref(), ctx) => {
                    // Refused, so the field must not keep the refused string:
                    // reporting `Ignored` over a document still showing it is
                    // the same lie the other way round.
                    let st = state.borrow();
                    st.cursor.select(SelectionType::Document);
                    let _ = st.cursor.insert_text(&before);
                    drop(st);
                    sync_cursor_signals(state);
                    EventResponse::Ignored
                }
                _ => {
                    // Reported once the host has kept it: a string it refused
                    // and reverted never landed. Reported as itself, never as
                    // typing: for some people an assistive technology's write
                    // *is* typing, and folding it into `Keyboard` would erase
                    // how they work.
                    state
                        .borrow()
                        .report_inserted_chars(EditSource::Accessibility, value.chars().count());
                    EventResponse::Handled
                }
            }
        }
        (Action::ReplaceSelectedText, Some(ActionData::Value(value))) => {
            // Insert at the caret, replacing the active selection (if
            // any) — NOT the whole document like `SetValue`. This is the
            // AT-SPI (Linux) / UIA (Windows) braille-keyboard and
            // dictation insertion path; macOS routes insertion through
            // `SetValue` instead, so this never fires there. We advertise
            // the action in `accessibility()`, so we must service it.
            let st = state.borrow();
            let _ = st.cursor.insert_text(value.as_ref());
            // Same reason as `SetValue` above.
            st.report_inserted_chars(EditSource::Accessibility, value.chars().count());
            drop(st);
            sync_cursor_signals(state);
            ctx.request_frame();
            EventResponse::Handled
        }
        (Action::Focus, _) => {
            if let Some(id) = state.borrow().field_widget_id {
                ctx.request_focus(id);
            }
            EventResponse::Handled
        }
        _ => EventResponse::Ignored,
    }
}

/// Build a fresh right-click context menu widget. Called from the
/// `.context_menu(...)` factory on every right-click, so each open
/// reads live `has_selection` / `is_empty` state when computing each
/// item's enabled flag.
fn build_context_menu_widget(state: &SharedState) -> Box<dyn Widget> {
    let st = state.borrow();
    let has_selection = st.cursor.has_selection();
    let doc_non_empty = !st.document.to_plain_text().unwrap_or_default().is_empty();
    // Secure fields suppress Cut / Copy while masked (still allowed when
    // revealed or when the developer opted in via `allow_copy`).
    let copy_allowed = st.copy_allowed();
    drop(st);

    Box::new(
        MenuList::new()
            .item(menu_row_cut(state).enabled(has_selection && copy_allowed))
            .item(menu_row_copy(state).enabled(has_selection && copy_allowed))
            .item(menu_row_paste(state))
            .item(MenuSeparator)
            .item(menu_row_select_all(state).enabled(doc_non_empty)),
    )
}

// The four command rows, shared by the right-click menu above and the touch
// selection toolbar in `touch.rs`. One implementation of each command, reached
// two ways — the menu decides enablement from a snapshot taken as it opens, the
// toolbar decides *visibility* from the controller's derived
// `ClipboardActions`, and neither owns the command itself.

pub(crate) fn menu_row_cut(state: &SharedState) -> MenuItem {
    let state = state.clone();
    MenuItem::new(standard_edit::menu_label(StandardEdit::Cut))
        .for_shortcut(StandardEdit::Cut.id())
        .on_activate_fn(move |ctx| {
            {
                let mut st = state.borrow_mut();
                keyboard::clipboard_cut(&mut st, ctx);
            }
            sync_cursor_signals(&state);
            ctx.request_frame();
        })
}

pub(crate) fn menu_row_copy(state: &SharedState) -> MenuItem {
    let state = state.clone();
    MenuItem::new(standard_edit::menu_label(StandardEdit::Copy))
        .for_shortcut(StandardEdit::Copy.id())
        .on_activate_fn(move |ctx| {
            let mut st = state.borrow_mut();
            keyboard::clipboard_copy(&mut st, ctx);
        })
}

pub(crate) fn menu_row_paste(state: &SharedState) -> MenuItem {
    let state = state.clone();
    MenuItem::new(standard_edit::menu_label(StandardEdit::Paste))
        .for_shortcut(StandardEdit::Paste.id())
        .on_activate_fn(move |ctx| {
            {
                let mut st = state.borrow_mut();
                keyboard::clipboard_paste(&mut st, ctx);
            }
            sync_cursor_signals(&state);
            ctx.request_frame();
        })
}

pub(crate) fn menu_row_select_all(state: &SharedState) -> MenuItem {
    let state = state.clone();
    MenuItem::new(standard_edit::menu_label(StandardEdit::SelectAll))
        .for_shortcut(StandardEdit::SelectAll.id())
        .on_activate_fn(move |ctx| {
            {
                let st = state.borrow();
                st.cursor.select(SelectionType::Document);
            }
            sync_cursor_signals(&state);
            ctx.request_frame();
        })
}

/// Run the validator on the bound text and update the feedback signal.
///
/// On `Corrected`, also writes the corrected text back to the bound
/// signal — the field's external→internal sync effect picks this up
/// and rewrites the document in the next frame. On `Invalid`, the
/// text is left as-typed; composites that want a "revert on invalid"
/// behaviour observe the feedback signal and rewrite the text from
/// their own source of truth (e.g., `DateEdit` reformats from its
/// `Signal<Option<Date>>`).
fn run_validator_and_apply(
    validator: &ValidatorFn,
    bound_text: &Signal<String>,
    feedback: &Signal<ValidationFeedback>,
) {
    let raw = bound_text.get();
    match validator(&raw) {
        ValidationOutcome::Valid => {
            feedback.set(ValidationFeedback::Valid);
        }
        ValidationOutcome::Corrected { corrected, message } => {
            // Write the corrected text first so observers of the
            // bound signal see the new value before the feedback
            // signal flips. Composites that bind to BOTH signals
            // (rare) will see a consistent pair: text + correction
            // notice describing the change.
            if bound_text.get() != corrected {
                bound_text.set(corrected);
            }
            feedback.set(ValidationFeedback::Corrected {
                message,
                since: std::time::Instant::now(),
            });
        }
        ValidationOutcome::Invalid { message } => {
            feedback.set(ValidationFeedback::Invalid { message });
        }
    }
}

/// Build the worst-case-glyph version of an [`InputMask`] for
/// natural-width measurement: every editable slot holds the widest
/// plausible character its class can accept, and every fixed slot
/// holds its literal. Used by `build()` to size the field's
/// intrinsic envelope so a fully-typed value never overflows the
/// reported natural width.
///
/// Per-class worst-case glyph (Inter and most UI sans-serifs):
/// - `Digit` → `0` (tabular figures are constant-width, but `0` is
///   representative for fonts that aren't)
/// - `Letter` / `Alphanumeric` / `Any` → `M` (widest cap glyph)
/// - `HexDigit` → `0`
fn worst_case_template(mask: &InputMask) -> String {
    let mut s = String::with_capacity(mask.len());
    for pos in mask.positions() {
        match pos {
            MaskPosition::Editable { class, .. } => {
                s.push(match class {
                    MaskClass::Digit | MaskClass::HexDigit => '0',
                    MaskClass::Letter | MaskClass::Alphanumeric | MaskClass::Any => 'M',
                });
            }
            MaskPosition::Fixed(c) => s.push(*c),
        }
    }
    s
}

/// Measure the advance width of `text` in logical pixels using the
/// app-wide `SharedTypesetter` (the same backend the field paints
/// with). Falls back to a per-character-class heuristic when no
/// typesetter is installed (headless tests) so the caller still gets
/// a non-zero width and any natural-width / cap logic behaves
/// reasonably even there. The fallback weights match Inter's body
/// proportions closely enough that the difference between an
/// underscore and a wide cap glyph (`M`) shows up in headless tests
/// — important for verifying the worst-case-glyph mask measurement
/// without booting a typesetter.
fn measure_width_px(ctx: &mut BuildContext, text: &str, style: &TextStyle) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    if let Some(ts) = ctx.app_state::<SharedTypesetter>() {
        let backend = ts.as_text_backend();
        let layout = backend.borrow_mut().layout_single_line(text, style, None);
        return layout.width;
    }
    let em = style.size;
    text.chars()
        .map(|c| match c {
            ' ' => 0.30,
            '_' => 0.45,
            ':' | '.' | ',' | ';' | '/' | '|' | '!' | 'i' | 'l' | 'I' => 0.30,
            '0'..='9' => 0.55,
            'M' | 'W' | 'm' | 'w' => 0.85,
            'A'..='Z' => 0.65,
            'a'..='z' => 0.50,
            _ => 0.55,
        })
        .map(|w: f32| w * em)
        .sum()
}

#[cfg(test)]
mod text_run_tests {
    use super::*;
    use std::cell::RefCell;
    use teksilo_canvas::{MockTextBackend, SizeProposal};
    use teksilo_core::accesskit::Role;
    use teksilo_core::signal::Signal;
    use teksilo_core::widget_id::WidgetId;
    use teksilo_core::widget_tree::WidgetTree;
    use teksilo_text::text_document::MoveMode;

    fn tree_with_mock_backend() -> WidgetTree {
        WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light())
            .with_text_backend(Rc::new(RefCell::new(MockTextBackend::new())))
    }

    fn state_of(tree: &WidgetTree, id: WidgetId) -> SharedState {
        tree.widget_as_any(id)
            .and_then(|w| w.downcast_ref::<TextInputField>())
            .map(|field| field.state().clone())
            .expect("a built TextInputField")
    }

    #[test]
    fn a_caret_past_255_chars_lands_in_the_second_chunk() {
        // `accesskit_consumer` probes a position's character index as a `u8`,
        // so the emitter splits a long line into 255-character runs. The
        // field still speaks in document character offsets, and a caret at
        // 260 has to resolve to the run that holds it — reporting it against
        // the first run would put the caret 255 characters behind the text.
        let mut tree = tree_with_mock_backend();
        let id = tree.add(TextInputField::new(Signal::new("a".repeat(300))));
        tree.layout(SizeProposal::exact(200.0, 20.0));

        state_of(&tree, id)
            .borrow_mut()
            .cursor
            .set_position(260, MoveMode::MoveAnchor);

        let update = tree.sync_accessibility();
        let (_, input) = update
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::TextInput)
            .expect("the field reports a text-input node");
        let runs = input.children();
        assert_eq!(runs.len(), 2, "300 characters split at the 255 cap");

        let selection = input
            .text_selection()
            .expect("the field exposes its caret to assistive technology");
        assert_eq!(selection.focus.node, runs[1]);
        assert_eq!(selection.focus.character_index, 5);
    }

    #[test]
    fn a_protected_field_emits_its_mask_and_never_the_secret() {
        // A masked field shows a reader what it shows a sighted user: one
        // mask character per character of the secret. The runs carry that
        // mask, which is what gives the node a Text interface on AT-SPI and
        // lets a reader hear each keystroke; nothing in the node or its runs
        // may carry the plaintext.
        let mut tree = tree_with_mock_backend();
        let _id = tree
            .add(TextInputField::new(Signal::new("hunter2".to_string())).secure(EchoMode::Masked));
        tree.layout(SizeProposal::exact(200.0, 20.0));

        let update = tree.sync_accessibility();
        let (_, field) = update
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::PasswordInput)
            .expect("a masked field reports Role::PasswordInput");
        assert_eq!(field.value(), Some("•••••••"));
        let runs: Vec<_> = update
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == Role::TextRun)
            .collect();
        assert_eq!(runs.len(), 1, "the mask is one run");
        assert!(
            field.children().contains(&runs[0].0),
            "the run hangs off the field, where a text change can reach a reader"
        );
        assert_eq!(runs[0].1.value(), Some("•••••••"));
        for (_, node) in &update.nodes {
            for text in [node.value(), node.label()].into_iter().flatten() {
                assert!(!text.contains("hunter"), "the secret leaked: {text:?}");
            }
        }
        assert!(
            field.text_selection().is_some(),
            "the caret is reported against the mask, one character per character"
        );
    }

    #[test]
    fn a_no_echo_field_emits_one_empty_run_and_no_value() {
        let mut tree = tree_with_mock_backend();
        let _id = tree
            .add(TextInputField::new(Signal::new("hunter2".to_string())).secure(EchoMode::NoEcho));
        tree.layout(SizeProposal::exact(200.0, 20.0));

        let update = tree.sync_accessibility();
        let (_, field) = update
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::PasswordInput)
            .expect("a NoEcho field reports Role::PasswordInput");
        assert_eq!(field.value(), None, "NoEcho hides even the length");
        let runs: Vec<_> = update
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == Role::TextRun)
            .collect();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].1.value(), Some(""));
    }
}

#[cfg(test)]
mod window_active_tests;

/// **The appearance knobs** — text style, alignment, colour — read back from
/// the engine and the painted frame.
#[cfg(test)]
mod appearance_tests;

/// **What a screen reader is told as the field is edited**, read through
/// `accesskit_consumer` the way the AT-SPI adapter reads it: caret moves,
/// selections, the first character typed into an empty field, and a masked
/// field's echo.
#[cfg(test)]
mod reader_tests;

/// **Pointer editing, both devices.** The mouse half is a baseline the touch
/// work needed before it could change `mouse.rs`: nothing in this stack
/// dispatched a press-move-release pair or a multi-click at a field, so
/// "the suite still passes" was satisfiable with drag-select broken.
#[cfg(test)]
mod pointer_tests;

/// Copy on selection and middle-click paste, on a clipboard with a primary
/// selection and on one without.
#[cfg(test)]
mod primary_selection_tests;

/// **A key the platform decorates with control text must still bubble.**
///
/// These dispatch `KeyDown` with the `text` a real keyboard carries. Every
/// synthetic helper in the workspace sends `text: None`, which skips the branch
/// under test entirely — so a test written with `press_key` passes on the bug.
#[cfg(test)]
mod key_text_bubbling_tests;

/// **The keyboard's route to the context menu acts where the caret is.** Read
/// as a screen reader reads the field, through the platform adapter.
#[cfg(test)]
mod context_menu_tests;

/// **Clipboard, undo and select-all follow the user's bindings**: they come
/// through the rebindable `edit.*` shortcuts, not a chord table of the field's
/// own.
#[cfg(test)]
mod standard_edit_tests;

/// **Only Tab selects the text**: a programmatic, assistive or restored
/// focus leaves it as it was.
#[cfg(test)]
mod focus_origin_tests;

/// **Where the text came from**: each arrival reported by its route and
/// counted as it landed, the input system's replacements, and whether Writing
/// Tools may act on the field.
#[cfg(test)]
mod arrival_tests;

/// **What the platform's text input system reads**: the selection, the text
/// (none from a secure field), the composition, where a range is drawn and
/// the UTF-16 offsets, through the window's registry.
#[cfg(test)]
mod input_document_tests;
#[cfg(test)]
mod input_editor_tests;

/// **A composition that takes the place of text, and one a press or a focus
/// change ends**: Hanja conversion, a cancel that puts the text back, and the
/// text a composition showed kept in place when the user clicks away.
#[cfg(test)]
mod composition_tests;

/// **A key, a command or a commit in the same frame as typing acts after
/// it**: the typing waiting for the frame goes in first, and the callbacks
/// read the bound signal with it.
#[cfg(test)]
mod same_frame_tests;

/// A live handle on a [`TextInputField`] — its text-editing commands, for a
/// caller outside the widget.
///
/// Every method is a no-op before the field is built (and after it is
/// destroyed), which is the honest answer rather than a panic: a menu row bound
/// to a field that is no longer on screen should do nothing, not crash.
#[derive(Clone)]
pub struct TextFieldHandle {
    slot: std::rc::Rc<std::cell::RefCell<Option<SharedState>>>,
    focus_signal: Signal<bool>,
}

impl std::fmt::Debug for TextFieldHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextFieldHandle")
            .field("live", &self.slot.borrow().is_some())
            .field("focused", &self.focus_signal.get())
            .finish()
    }
}

impl TextFieldHandle {
    /// A handle not yet attached to any field — for a composing widget that
    /// hands one out before building the field it will delegate to. Every
    /// method answers "nothing" until [`TextInputField::share_handle`] binds it.
    pub fn detached() -> Self {
        Self {
            slot: std::rc::Rc::new(std::cell::RefCell::new(None)),
            focus_signal: Signal::new(false),
        }
    }

    /// The built field's caret flag, and a way to move the start of its
    /// caret's stillness into the past, for the blink tests in `common`.
    /// `None` before the field is built.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn blink_probe(&self) -> Option<(Signal<bool>, Box<dyn Fn(std::time::Duration)>)> {
        let state = self.slot.borrow().clone()?;
        let caret = state.borrow().caret_visible.clone();
        let backdate: Box<dyn Fn(std::time::Duration)> =
            Box::new(move |by| state.borrow_mut().blink.backdate_stillness(by));
        Some((caret, backdate))
    }

    /// `true` while this field holds the keyboard focus. Observable, so a
    /// router can follow the caret without polling.
    pub fn focused_signal(&self) -> Signal<bool> {
        self.focus_signal.clone()
    }

    /// Is the widget built and still alive?
    pub fn is_live(&self) -> bool {
        self.slot.borrow().is_some()
    }

    /// Run `f` on the field as typed: the typing batched for this frame goes
    /// in first, so a read sees it and a command acts after it.
    fn with<R>(&self, f: impl FnOnce(&mut TextInputState) -> R) -> Option<R> {
        let state = self.slot.borrow().as_ref()?.clone();
        let result = {
            let mut st = state.borrow_mut();
            st.apply_pending_chars();
            f(&mut st)
        };
        // A paste or a select-all through the handle may have reported text.
        crate::common::notices::deliver(&state);
        Some(result)
    }

    /// The field's current text, the characters typed in this frame
    /// included.
    pub fn text(&self) -> String {
        self.with(|st| st.document.to_plain_text().unwrap_or_default())
            .unwrap_or_default()
    }

    /// The field's text with every keystroke in it, including those the
    /// frame tick has not inserted yet, which this inserts first.
    ///
    /// For a composite that acts on what was typed from inside a key
    /// handler: two keys delivered in one batch reach it before any frame
    /// runs, and reading the bound signal, which follows at the frame, would
    /// act on the text as it stood before the first of them. Unlike
    /// [`text`](Self::text), it answers rather than panics while the field
    /// is borrowed.
    ///
    /// `None` when the field is not built, or when its state is borrowed by
    /// a caller further up the stack. Such a caller is the field itself,
    /// mid-edit, so there is nothing settled to read; the answer is "not
    /// now" rather than a panic.
    // Runtime API (`crate::runtime`): used by teksilo-widgets.
    #[doc(hidden)]
    pub fn text_as_typed(&self) -> Option<String> {
        let slot = self.slot.try_borrow().ok()?;
        let state = slot.as_ref()?;
        let mut st = state.try_borrow_mut().ok()?;
        st.apply_pending_chars();
        Some(st.document.to_plain_text().unwrap_or_default())
    }

    /// Is any text selected right now?
    pub fn has_selection(&self) -> bool {
        self.with(|st| st.cursor.has_selection()).unwrap_or(false)
    }

    /// May this field's content be copied at all? A password field says no —
    /// see [`TextInputField::allow_copy`].
    pub fn allows_copy(&self) -> bool {
        self.with(|st| st.allow_copy).unwrap_or(false)
    }

    /// Is the field refusing edits? Cut and Paste are meaningless when it is.
    pub fn is_read_only(&self) -> bool {
        self.with(|st| st.read_only).unwrap_or(true)
    }

    /// Select the whole field.
    pub fn select_all(&self) {
        self.with(|st| st.cursor.select(SelectionType::Document));
    }

    /// Copy the selection to the clipboard.
    pub fn copy(&self, ctx: &EventContext) {
        self.with(|st| keyboard::clipboard_copy(st, ctx));
    }

    /// Cut the selection to the clipboard.
    pub fn cut(&self, ctx: &EventContext) {
        self.with(|st| keyboard::clipboard_cut(st, ctx));
    }

    /// Paste over the selection.
    pub fn paste(&self, ctx: &EventContext) {
        self.with(|st| keyboard::clipboard_paste(st, ctx));
    }

    /// Undo this field's own last edit.
    pub fn undo(&self) {
        self.with(|st| {
            let _ = st.document.undo();
        });
    }

    /// Redo this field's own last undone edit.
    pub fn redo(&self) {
        self.with(|st| {
            let _ = st.document.redo();
        });
    }

    /// Is there anything to undo? Debounced like the editor's twin.
    pub fn can_undo(&self) -> Signal<bool> {
        self.with(|st| st.can_undo.clone())
            .unwrap_or_else(|| Signal::new(false))
    }

    /// Is there anything to redo?
    pub fn can_redo(&self) -> Signal<bool> {
        self.with(|st| st.can_redo.clone())
            .unwrap_or_else(|| Signal::new(false))
    }
}

// ── The framework's uniform view of a text-editing widget ────────────────────

impl teksilo_core::text_surface::TextSurface for TextFieldHandle {
    fn can_undo(&self) -> bool {
        TextFieldHandle::can_undo(self).get()
    }

    fn can_redo(&self) -> bool {
        TextFieldHandle::can_redo(self).get()
    }

    fn undo(&self) {
        if self.accepts(StandardEdit::Undo) {
            TextFieldHandle::undo(self);
        }
    }

    fn redo(&self) {
        if self.accepts(StandardEdit::Redo) {
            TextFieldHandle::redo(self);
        }
    }

    fn has_selection(&self) -> bool {
        TextFieldHandle::has_selection(self)
    }

    fn is_read_only(&self) -> bool {
        TextFieldHandle::is_read_only(self)
    }

    fn allows_copy(&self) -> bool {
        TextFieldHandle::allows_copy(self)
    }

    /// What the field's keys take: nothing that writes into a read-only
    /// field, no cut or copy of a masked password. The handle's own methods
    /// stay as they are, for a host writing on its own account. `false` once
    /// the field is gone; `true` while it is busy with its own state, as the
    /// menu-row queries answer.
    fn accepts(&self, command: StandardEdit) -> bool {
        let slot = self.slot.borrow();
        let Some(state) = slot.as_ref() else {
            return false;
        };
        state
            .try_borrow()
            .map_or(true, |st| keyboard::accepts_standard_edit(&st, command))
    }

    fn cut(&self, ctx: &teksilo_core::widget::EventContext<'_>) {
        if self.accepts(StandardEdit::Cut) {
            TextFieldHandle::cut(self, ctx);
        }
    }

    fn copy(&self, ctx: &teksilo_core::widget::EventContext<'_>) {
        if self.accepts(StandardEdit::Copy) {
            TextFieldHandle::copy(self, ctx);
        }
    }

    fn paste(&self, ctx: &teksilo_core::widget::EventContext<'_>) {
        if self.accepts(StandardEdit::Paste) {
            TextFieldHandle::paste(self, ctx);
        }
    }

    /// A one-line field carries no formatting to strip, so the plain paste
    /// *is* the paste. Answering "nothing" here would make Edit ▸ Paste without
    /// formatting silently dead over a rename box.
    fn paste_plain(&self, ctx: &teksilo_core::widget::EventContext<'_>) {
        if self.accepts(StandardEdit::PastePlain) {
            TextFieldHandle::paste(self, ctx);
        }
    }

    fn select_all(&self) {
        if self.accepts(StandardEdit::SelectAll) {
            TextFieldHandle::select_all(self);
        }
    }

    /// The field answers for its document; see the `input_document` module.
    fn input_document(&self) -> Option<&dyn teksilo_core::text_input_document::TextInputDocument> {
        Some(self)
    }

    /// The field takes the input system's writes while it takes text and
    /// keeps it to itself: not read-only, not secure. See the `input_editor`
    /// module.
    fn input_editor(&self) -> Option<&dyn teksilo_core::text_input_document::TextInputEditor> {
        let state = self.shared_state()?;
        let st = state.try_borrow().ok()?;
        (!st.read_only && !st.secure).then_some(self as _)
    }
}

#[cfg(test)]
mod scroll_bar_tests;
