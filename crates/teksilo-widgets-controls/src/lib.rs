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

//! The self-contained interactive controls of the Teksilo widget library:
//! buttons (plain, icon, command link, split, popover), check boxes, radio
//! buttons and tiles, toggles, sliders, segmented controls, links, badges,
//! avatars, progress bars and spinners, breadcrumbs, banners, drop zones and
//! drop targets, with their recipe styles.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::button::Button`, `teksilo_widgets::Toggle`, ...). Items
//! marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
//! crates and are not part of any API.

// The modules of the base this crate's controls use, under their old names
// (migration scaffolding, as in teksilo-widgets' `common`).
// `scroll_area` is named by tests only.
#[cfg(test)]
pub(crate) use teksilo_widgets_base::scroll_area;
pub(crate) use teksilo_widgets_base::{
    card, menu_item, menu_list, overlay_trigger, popover_caret, primitives, severity_badge, shadow,
    tooltip,
};

/// The base's shared internals, under the path this crate's modules name them
/// by (migration scaffolding, as above).
pub(crate) mod common {
    pub(crate) use teksilo_widgets_base::common::{
        conformance_box, interaction, item_focus, range_nav,
    };
}

pub mod avatar;
pub mod badge;
pub mod banner;
pub mod breadcrumb;
pub mod button;
pub mod checkbox;
pub mod command_link_button;
pub mod drop_target;
pub mod drop_zone;
pub mod icon_button;
pub mod link;
pub mod popover_widget;
// The catalog entries of this crate's widgets, and the sample row of buttons
// the base's Card entry shows. Used by teksilo-widgets.
#[cfg(feature = "preview")]
#[doc(hidden)]
pub mod preview_catalog;
pub mod progress_bar;
pub mod radio_button;
pub mod radio_group;
pub mod radio_tile;
pub mod radio_tile_group;
pub mod segmented_control;
pub mod slider;
pub mod spinner;
pub mod split_button;
pub mod styles;
pub mod toggle;

/// This crate's translatable strings, one Fluent source per locale: the
/// messages its controls name with `tr_widget!`. Not registered on their own:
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

/// [`LOCALES`] with the base's, in the shape `I18nConfig::framework_locales`
/// takes, for the tests of this crate, whose controls sit in the base's
/// widgets (tooltips, menus) and name their messages too.
#[cfg(test)]
pub(crate) fn test_locales() -> &'static [(&'static str, &'static [&'static str])] {
    use std::sync::OnceLock;
    static BUNDLE: OnceLock<Vec<(&str, Vec<&str>)>> = OnceLock::new();
    static SLICES: OnceLock<Vec<(&str, &[&str])>> = OnceLock::new();
    SLICES.get_or_init(|| {
        BUNDLE
            .get_or_init(|| {
                LOCALES
                    .iter()
                    .map(|&(tag, own)| {
                        let base = teksilo_widgets_base::LOCALES
                            .iter()
                            .find(|entry| entry.0 == tag)
                            .map(|entry| entry.1)
                            .expect("the base has every locale");
                        (tag, vec![base, own])
                    })
                    .collect()
            })
            .iter()
            .map(|(tag, sources)| (*tag, sources.as_slice()))
            .collect()
    })
}
