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

//! The text-entry controls of the Teksilo widget library: `TextInput`,
//! `PasswordField`, `SearchField`, `SpinBox`, `FilePickerField` and
//! `TextScaleControl`, with the search field and spin box recipe styles. They
//! are built from the text field engine of `teksilo-widgets-text` and the
//! buttons of `teksilo-widgets-controls`.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::text_input::TextInput`, `teksilo_widgets::SpinBox`,
//! ...). Items marked `#[doc(hidden)]` are shared with the other
//! `teksilo-widgets-*` crates and are not part of any API.

// The modules of the base, of the text crate and of the controls this crate's
// fields use, under their old names (migration scaffolding, as in
// teksilo-widgets' `common`). `accordion` is named by tests only.
#[cfg(test)]
pub(crate) use teksilo_widgets_base::accordion;
pub(crate) use teksilo_widgets_base::{text_base_direction, tooltip};
pub(crate) use teksilo_widgets_controls::{button, icon_button};
pub(crate) use teksilo_widgets_text::edit_source;

/// The base's primitives and the text crate's, under the path this crate's
/// modules name them by (migration scaffolding, as above).
pub(crate) mod primitives {
    pub(crate) use teksilo_widgets_base::primitives::*;
    pub(crate) use teksilo_widgets_text::primitives::*;
}

/// The base's shared internals, under the path this crate's modules name them
/// by (migration scaffolding, as above).
pub(crate) mod common {
    pub(crate) use teksilo_widgets_base::common::{interaction, range_nav};
}

pub mod file_picker_field;
pub mod password_field;
// The catalog entries of this crate's widgets. Used by teksilo-widgets.
#[cfg(feature = "preview")]
#[doc(hidden)]
pub mod preview_catalog;
pub mod search_field;
pub mod spin_box;
pub mod styles;
pub mod text_input;
pub mod text_scale_control;

/// This crate's translatable strings, one Fluent source per locale: the
/// messages its fields name with `tr_widget!`. Not registered on their own:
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

/// [`LOCALES`] with those of the base and of the controls, in the shape
/// `I18nConfig::framework_locales` takes, for the tests of this crate, whose
/// fields sit in the base's widgets (tooltips, menus), embed the controls'
/// buttons and name their messages too. The text crate has no message.
#[cfg(test)]
pub(crate) fn test_locales() -> &'static [(&'static str, &'static [&'static str])] {
    use std::sync::OnceLock;
    static BUNDLE: OnceLock<Vec<(&str, Vec<&str>)>> = OnceLock::new();
    static SLICES: OnceLock<Vec<(&str, &[&str])>> = OnceLock::new();
    fn source_of(locales: &[(&'static str, &'static str)], tag: &str) -> &'static str {
        locales
            .iter()
            .find(|entry| entry.0 == tag)
            .map(|entry| entry.1)
            .expect("every widget crate has every locale")
    }
    SLICES.get_or_init(|| {
        BUNDLE
            .get_or_init(|| {
                LOCALES
                    .iter()
                    .map(|&(tag, own)| {
                        let base = source_of(teksilo_widgets_base::LOCALES, tag);
                        let controls = source_of(teksilo_widgets_controls::LOCALES, tag);
                        (tag, vec![base, controls, own])
                    })
                    .collect()
            })
            .iter()
            .map(|(tag, sources)| (*tag, sources.as_slice()))
            .collect()
    })
}
