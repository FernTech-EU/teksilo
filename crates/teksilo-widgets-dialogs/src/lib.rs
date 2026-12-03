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

//! The modal and transient surfaces and the ready-made application panels of
//! the Teksilo widget library: `Dialog`, `MessageBox`, `InputDialog`,
//! `Stepper` and `Wizard`, `Snackbar`, toasts with the notification log and
//! its bell button, `CommandPalette`, `ShortcutSettings`, `PrivacySettings`
//! (feature `telemetry`), `ThemeSwitcher` and `LanguageSwitcher`, and their
//! recipe styles. They are built from the base layer of
//! `teksilo-widgets-base`, the text and editor crates, the controls of
//! `teksilo-widgets-controls`, the fields of `teksilo-widgets-fields` and the
//! data views of `teksilo-widgets-collections`.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::message_box::MessageBox`, `teksilo_widgets::Toast`,
//! ...). Items marked `#[doc(hidden)]` are shared with the other
//! `teksilo-widgets-*` crates and are not part of any API.

// The modules of the lower crates this crate's dialogs use, under their old
// names (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::{
    accordion, keystroke_format, modal, overlay_trigger, panel, scroll_area, severity_badge,
    tooltip,
};
pub(crate) use teksilo_widgets_collections::{combo_box, list_view, standard_item};
pub(crate) use teksilo_widgets_controls::{
    badge, button, checkbox, icon_button, link, popover_widget, spinner,
};
// The privacy settings' consent toggles.
#[cfg(feature = "telemetry")]
pub(crate) use teksilo_widgets_controls::toggle;
// Named by doc links only.
#[cfg(doc)]
pub(crate) use teksilo_widgets_collections::grid_view;
#[cfg(doc)]
pub(crate) use teksilo_widgets_controls::banner;
pub(crate) use teksilo_widgets_editors::{editor_shortcuts, rich_text};
pub(crate) use teksilo_widgets_fields::{search_field, text_input};
/// The base's primitives, under the path this crate's modules name them by
/// (migration scaffolding, as above).
pub(crate) mod primitives {
    pub(crate) use teksilo_widgets_base::primitives::*;
}
/// The editor runtime of the text crate, under the path the message box names
/// its `TabKey` by (migration scaffolding, as above).
pub(crate) mod common {
    pub(crate) use teksilo_widgets_text::runtime::editor_runtime;
}

pub mod command_palette;
pub mod dialog;
pub mod input_dialog;
pub mod language_switcher;
pub mod message_box;
pub mod notification;
// The catalog entries of this crate's widgets. Used by teksilo-widgets.
#[cfg(feature = "preview")]
#[doc(hidden)]
pub mod preview_catalog;
#[cfg(feature = "telemetry")]
pub mod privacy_settings;
pub mod shortcut_settings;
pub mod snackbar;
pub mod stepper;
pub mod styles;
pub mod theme_switcher;
pub mod toast;

/// This crate's translatable strings, one Fluent source per locale: the
/// messages its dialogs and panels name with `tr_widget!`. Not registered on
/// their own: `teksilo_widgets::framework_locales()` puts them in the framework
/// bundle beside the other widget crates' sources for the same locale.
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

/// [`LOCALES`] with those of the base, of the editors, of the controls, of the
/// fields and of the collections, in the shape
/// `I18nConfig::framework_locales` takes, for the tests of this crate, whose
/// dialogs hold the base's menus and tooltips, the message box's details
/// editor, the controls, the fields and the data views, and name their
/// messages too. The text crate has no message.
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
                        let editors = source_of(teksilo_widgets_editors::LOCALES, tag);
                        let controls = source_of(teksilo_widgets_controls::LOCALES, tag);
                        let fields = source_of(teksilo_widgets_fields::LOCALES, tag);
                        let collections = source_of(teksilo_widgets_collections::LOCALES, tag);
                        (tag, vec![base, editors, controls, fields, collections, own])
                    })
                    .collect()
            })
            .iter()
            .map(|(tag, sources)| (*tag, sources.as_slice()))
            .collect()
    })
}
