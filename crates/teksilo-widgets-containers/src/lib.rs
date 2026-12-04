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

//! The layout containers and window chrome of the Teksilo widget library:
//! `TabWidget` and `TabBar`, `DockingLayout`, `Splitter`, `ToolBox`,
//! `Toolbar`, `MenuBar`, `TitleBar`, `StatusBar`, `GroupBox` and
//! `GroupHeader`, and their recipe styles. They are built from the base layer
//! of `teksilo-widgets-base`, the controls of `teksilo-widgets-controls` and
//! the data views of `teksilo-widgets-collections`.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::tab_widget::TabWidget`, `teksilo_widgets::Splitter`,
//! ...). Items marked `#[doc(hidden)]` are shared with the other
//! `teksilo-widgets-*` crates and are not part of any API.

// The modules of the base, of the controls and of the collections this
// crate's containers use, under their old names (migration scaffolding, as in
// teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::{
    accordion, animations, menu, menu_context, menu_item, menu_list, panel, scroll_area, tooltip,
};
/// The base's primitives, under the path this crate's modules name them by
/// (migration scaffolding, as above), and for the tests the text crate's text
/// field, which two of them place in a title bar and a menu bar.
pub(crate) mod primitives {
    pub(crate) use teksilo_widgets_base::primitives::*;
    #[cfg(test)]
    pub(crate) use teksilo_widgets_text::primitives::TextInputField;
}
pub(crate) use teksilo_widgets_collections::{drag_preview, list_source, list_view};
pub(crate) use teksilo_widgets_controls::{
    button, checkbox, drop_target, icon_button, popover_widget,
};
// Named by tests only: the title bar's modal scrim, the combo box and the
// fields the toolbar's tests place in a toolbar or a list row.
#[cfg(test)]
pub(crate) use teksilo_widgets_base::modal;
#[cfg(test)]
pub(crate) use teksilo_widgets_collections::combo_box;
#[cfg(test)]
pub(crate) use teksilo_widgets_fields::{spin_box, text_input};

pub(crate) mod common;
pub mod docking;
pub mod group_box;
pub mod group_header;
pub mod menu_bar;
// The catalog entries of this crate's widgets. Used by teksilo-widgets.
#[cfg(feature = "preview")]
#[doc(hidden)]
pub mod preview_catalog;
pub mod splitter;
pub mod status_bar;
pub mod styles;
pub mod tab_widget;
pub mod title_bar;
pub mod tool_box;
pub mod toolbar;

/// This crate's translatable strings, one Fluent source per locale: the
/// messages its data views name with `tr_widget!`. Not registered on their own:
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

/// [`LOCALES`] with those of the base, of the controls, of the fields and of
/// the collections, in the shape `I18nConfig::framework_locales` takes, for
/// the tests of this crate, whose containers hold the base's menus and
/// tooltips, the controls, the fields and the data views, and name their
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
                        let controls = source_of(teksilo_widgets_controls::LOCALES, tag);
                        let fields = source_of(teksilo_widgets_fields::LOCALES, tag);
                        let collections = source_of(teksilo_widgets_collections::LOCALES, tag);
                        (tag, vec![base, controls, fields, collections, own])
                    })
                    .collect()
            })
            .iter()
            .map(|(tag, sources)| (*tag, sources.as_slice()))
            .collect()
    })
}
