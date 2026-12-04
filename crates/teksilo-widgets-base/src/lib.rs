#![allow(
// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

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

//! The base layer of the Teksilo widget library: what every widget is built
//! from. Layout and rendering primitives, scrolling, the animation wrappers,
//! surfaces (panel, card, popover surface, the modal scrim), the tooltip
//! system, popup menus and the application menu model.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::primitives::HStack`, `teksilo_widgets::tooltip`, ...).
//! Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
//! crates and are not part of any API.

pub mod accordion;
pub mod animations;
pub mod card;
pub mod common;
pub mod focus_scope;
pub mod keystroke_format;
pub mod menu;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod menu_context;
pub mod menu_item;
pub mod menu_list;
// Used by teksilo-widgets, teksilo-widgets-pickers (`ok_label`, `cancel_label`)
// and teksilo-app (`ModalScrim`).
#[doc(hidden)]
pub mod modal;
pub mod overlay_trigger;
pub mod panel;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod popover_caret;
pub mod popover_surface;
// The catalog entries of this crate's widgets, and the helpers the other
// widget crates' entries share. Used by teksilo-widgets.
#[cfg(feature = "preview")]
#[doc(hidden)]
pub mod preview_catalog;
pub mod primitives;
pub mod scroll_area;
pub mod scroll_bar;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod severity_badge;
pub mod shadow;
pub mod styles;
pub mod text_base_direction;
pub mod tooltip;

/// This crate's translatable strings, one Fluent source per locale: the
/// messages its widgets name with `tr_widget!`. Not registered on their own:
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

/// [`LOCALES`] in the shape `I18nConfig::framework_locales` takes, for the
/// tests of this crate, which register only the base's messages.
#[cfg(test)]
pub(crate) fn test_locales() -> &'static [(&'static str, &'static [&'static str])] {
    use std::sync::OnceLock;
    static BUNDLE: OnceLock<Vec<(&str, &[&str])>> = OnceLock::new();
    BUNDLE.get_or_init(|| {
        LOCALES
            .iter()
            .map(|entry| (entry.0, std::slice::from_ref(&entry.1)))
            .collect()
    })
}

#[cfg(test)]
mod layout_integration_tests;
