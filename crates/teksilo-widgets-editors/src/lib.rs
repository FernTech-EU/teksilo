// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::manual_find,
    clippy::redundant_guards,
    clippy::needless_range_loop,
    clippy::explicit_counter_loop,
    clippy::if_same_then_else,
    dead_code
)]

//! The multi-line document editors of the Teksilo widget library:
//! `RichTextEditor` (and its read-only viewer), `CodeEditor`,
//! `PlainTextEditor` and `LogView`, the editors' rebindable shortcuts, and
//! the rich text editor recipe.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::rich_text::RichTextEditor`,
//! `teksilo_widgets::CodeEditor`, ...). Items marked `#[doc(hidden)]` are
//! shared with the other `teksilo-widgets-*` crates and are not part of any
//! API.

// The modules of the base and of the text crate this crate's editors use,
// under their old names (migration scaffolding, as in teksilo-widgets'
// `common`).
// `scroll_area` and the text crate's primitives are named by tests and doc
// links only, `keystroke_format` by tests only.
#[cfg(test)]
pub(crate) use teksilo_widgets_base::keystroke_format;
#[cfg(any(test, doc))]
pub(crate) use teksilo_widgets_base::scroll_area;
pub(crate) use teksilo_widgets_base::{menu_item, menu_list, scroll_bar, text_base_direction};
pub(crate) use teksilo_widgets_text::edit_source;

/// The base's primitives and the text crate's, under the path this crate's
/// modules name them by (migration scaffolding, as above).
pub(crate) mod primitives {
    pub(crate) use teksilo_widgets_base::primitives::*;
    #[cfg(any(test, doc))]
    pub(crate) use teksilo_widgets_text::primitives::*;
}

pub mod code_editor;
pub(crate) mod common;
pub mod editor_shortcuts;
pub mod rich_text;
pub mod styles;

/// This crate's translatable strings, one Fluent source per locale: the
/// messages its editors name with `tr_widget!`. Not registered on their own:
/// `teksilo_widgets::framework_locales()` puts them in the framework bundle
/// beside the other widget crates' sources for the same locale.
///
/// The same 24 locales as every widget crate, `en-US` (the source language)
/// first; `tests/it/locale_parity.rs` keeps every translation's message ids
/// and placeables identical to `en-US.ftl`.
// Used by teksilo-widgets.
#[doc(hidden)]
pub const LOCALES: &[(&str, &str)] = &[
    ("en-US", include_str!("../locales/en-US.ftl")),
    ("ar-SA", include_str!("../locales/ar-SA.ftl")),
    ("cs-CZ", include_str!("../locales/cs-CZ.ftl")),
    ("da-DK", include_str!("../locales/da-DK.ftl")),
    ("de-DE", include_str!("../locales/de-DE.ftl")),
    ("el-GR", include_str!("../locales/el-GR.ftl")),
    ("eo", include_str!("../locales/eo.ftl")),
    ("es-ES", include_str!("../locales/es-ES.ftl")),
    ("fi-FI", include_str!("../locales/fi-FI.ftl")),
    ("fr-FR", include_str!("../locales/fr-FR.ftl")),
    ("he-IL", include_str!("../locales/he-IL.ftl")),
    ("hu-HU", include_str!("../locales/hu-HU.ftl")),
    ("it-IT", include_str!("../locales/it-IT.ftl")),
    ("ja-JP", include_str!("../locales/ja-JP.ftl")),
    ("ko-KR", include_str!("../locales/ko-KR.ftl")),
    ("nb-NO", include_str!("../locales/nb-NO.ftl")),
    ("nl-NL", include_str!("../locales/nl-NL.ftl")),
    ("pl-PL", include_str!("../locales/pl-PL.ftl")),
    ("pt-PT", include_str!("../locales/pt-PT.ftl")),
    ("ro-RO", include_str!("../locales/ro-RO.ftl")),
    ("ru-RU", include_str!("../locales/ru-RU.ftl")),
    ("sv-SE", include_str!("../locales/sv-SE.ftl")),
    ("tr-TR", include_str!("../locales/tr-TR.ftl")),
    ("uk-UA", include_str!("../locales/uk-UA.ftl")),
];
