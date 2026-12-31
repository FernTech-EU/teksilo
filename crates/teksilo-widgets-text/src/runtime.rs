// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The editor runtime: what the other widget crates use of this one's
//! internals. Not part of any API (the module is `#[doc(hidden)]` and may
//! change in any release); it is the plumbing between the widget crates.
//!
//! `TextInputField`, `RichTextEditor`, `CodeEditor` (with `PlainTextEditor`
//! and `LogView`) are different widgets over the same machinery: the
//! composition an input method shows, the platform input system's writes,
//! batches and journal, the reports to `on_text_inserted` and `on_change`,
//! the caret blink and the debounce of the change signals, and the paint pass
//! of a laid-out document. That machinery is defined in this crate, beside
//! the field, and the editors (`rich_text`, `code_editor`, in
//! teksilo-widgets-editors) take it from here.
//!
//! Each submodule below lists, by name, the items of one internal module that
//! another crate uses; nothing else of that module is reachable from outside
//! this crate. teksilo-widgets-editors re-imports each submodule under the
//! name of the internal module (`common::composition`, `rich_text::paint`,
//! ...), so the editors' paths did not change when the field moved here, nor
//! when they moved out of teksilo-widgets. teksilo-widgets re-imports
//! `editor_runtime` the same way (`message_box` names its `TabKey`).
//!
//! # What keeps the boundary sound
//!
//! The types with state of their own ([`composition::Composition`],
//! [`input_editor::InputSystemState`], [`editor_runtime::CaretBlink`],
//! [`editor_runtime::Debounce`], [`document_offsets::DocumentUtf16`],
//! [`notices::Notices`], [`pending_arrivals::PendingArrivals`]) are used
//! through their methods only: their fields stay private to this crate, so
//! a surface cannot put one in a state its methods would not. In particular
//! the input system's journal and batch are not reachable on their own:
//! [`input_editor::InputSystemState`] answers for them, and the document
//! events a batch holds are released only through
//! [`input_editor::EndedBatch::release`], which releases them as the input
//! system's writes, as the journal requires. A write is lent its parts
//! through [`input_editor::Writing::new`].
//!
//! The types with public fields are plain values with no invariant: the
//! arguments of one call ([`paint::PaintParams`]) and what a call hands back
//! ([`input_editor::Underline`], [`input_editor::Deferred`],
//! [`editor_runtime::ScrollMetrics`], [`paint::SelectedImageRect`]).
//!
//! # Reached at their own paths
//!
//! Some items the other crates use belong to this crate's public types and
//! modules, so they are `#[doc(hidden)]` there rather than listed here:
//!
//! - for `TextInput`, `PasswordField`, `SpinBox` and the date and time edits
//!   (teksilo-widgets): `TextInputField::press_band` and
//!   `TextInputField::default_name` (builder options a composite sets),
//!   `TextInputField::{has_popup, auto_complete, expanded}` (the popup a
//!   `TextInput` with suggestions announces on the field's node),
//!   `TextInputField::text_as_typed`, and
//!   `styles::recipe_text_input_style::{TEXT_FIELD_PRESS_BAND,
//!   TextFieldHeights}` (the frame those composites draw around the field);
//! - for the rich text editor: `EditSource::from_ime_origin`;
//! - for tests of the widgets built on the field: `TextInputField::probe`
//!   and its `FieldProbe`, `TextInputField::suffix_shown`,
//!   `TextFieldHandle::blink_probe`, and
//!   [`editor_runtime::CaretBlink::backdate_stillness`].

/// The composition an input method shows in a surface, and the relayout a
/// composition flip asks for. Used by the rich text and code editors.
pub mod composition {
    pub use crate::common::composition::{
        Composition, FlipRelayout, flip_relayout, position_after_commit, shows_transient_edits,
    };
}

/// The end of a document and its UTF-16 index. Used by the rich text and code
/// editors.
pub mod document_offsets {
    pub use crate::common::document_offsets::{DocumentUtf16, document_end};
}

/// Caret blink, the debounce of the change signals, the scroll metrics a
/// surface publishes, and the editor policies (public, re-exported by
/// `rich_text` and `code_editor` under their public names). Used by the rich
/// text and code editors.
pub mod editor_runtime {
    pub use crate::common::editor_runtime::{
        AccessibilityRole, CaretBlink, CaretPolicy, CommandFilter, Debounce, EDITOR_PRESET,
        EditorCommand, PolicyBundle, READ_ONLY_PRESET, ScrollMetrics, TabKey, tab_escape_chords,
    };
}

/// What a surface keeps for the platform's input system, and the writes the
/// input system makes through it (`TextInputEditor`). Used by the rich text
/// and code editors.
pub mod input_editor {
    pub use crate::common::input_batch::Deferred;
    pub use crate::common::input_editor::{
        EndedBatch, InputSystemState, Underline, Writing, composition_underlines, end, mark,
        preedit_underlines, replace,
    };
}

/// The input trace (`TEKSILO_TEXT_INPUT_TRACE`). Used by the rich text
/// editor.
pub mod input_trace {
    pub use crate::common::input_trace::{trace, traced_history_step};
}

/// The reports to `on_text_inserted` and `on_change`, queued under the
/// surface's borrow and delivered after it. Used by the rich text and code
/// editors.
pub mod notices {
    pub use crate::common::notices::{Notice, NoticeSource, Notices, deliver};
}

/// The insertions a frame batches before reporting them. Used by the rich
/// text editor.
pub mod pending_arrivals {
    pub use crate::common::pending_arrivals::PendingArrivals;
}

/// Noticing that a surface has moved in the window, to publish its handles and
/// its input-method area again. Used by the rich text and code editors.
pub mod surface_place {
    pub use crate::common::surface_place::{PlaceWatch, SurfacePlace};
}

/// A forward word step that stops at the next word's start (Windows and
/// Linux). Used by the rich text and code editors.
pub mod word_step {
    pub use crate::common::word_step::move_cursor;
}

/// The paint pass of a laid-out document, and the geometry of an image's
/// resize handles. Used by the rich text and code editors and the log view.
pub mod paint {
    pub use crate::text_paint::paint::{
        PaintParams, RESIZE_CORNERS, RESIZE_HANDLE_SIZE, SelectedImageRect, paint_frame,
    };
}

/// The decoded images a surface's paint pass draws. Used by the rich text and
/// code editors.
pub mod image_cache {
    pub use crate::text_paint::image_cache::{ImageCache, ImageResolver};
}
