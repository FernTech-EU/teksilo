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

//! The data views of the Teksilo widget library: `ListView`, `TreeView`,
//! `TableView`, `TreeTableView`, `GridView` and `Repeater`, the standard rows
//! (`StandardListItem`, `StandardTreeItem`), the list-backed `ComboBox` and
//! `FontPicker`, the row infrastructure they share and their recipe styles.
//! They are built from the base layer of `teksilo-widgets-base`, the controls
//! of `teksilo-widgets-controls` and the text field of
//! `teksilo-widgets-fields`.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::table_view::TableView`, `teksilo_widgets::ListView`,
//! ...). Items marked `#[doc(hidden)]` are shared with the other
//! `teksilo-widgets-*` crates and are not part of any API.

// The modules of the base, of the controls and of the fields this crate's
// data views use, under their old names (migration scaffolding, as in
// teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::{
    keystroke_format, menu_item, menu_list, overlay_trigger, panel, scroll_area, scroll_bar,
    tooltip,
};
pub(crate) use teksilo_widgets_controls::{button, checkbox, icon_button, popover_widget};
// Named by doc links, and by a test.
#[cfg(any(test, doc))]
pub(crate) use teksilo_widgets_controls::drop_target;
// Named by doc links only.
/// The base's primitives, under the path this crate's modules name them by
/// (migration scaffolding, as above).
pub(crate) use teksilo_widgets_base::primitives;
#[cfg(doc)]
pub(crate) use teksilo_widgets_controls::drop_zone;
pub(crate) use teksilo_widgets_fields::text_input;

pub mod combo_box;
pub mod common;
pub(crate) mod data_views;
pub use data_views::{ActivateOn, Activation, DragTransferMode, RowDragData, RowKeyboard, ViewId};
// The drag preview card of a dragged row. Used by teksilo-widgets (the tab
// headers).
#[doc(hidden)]
pub mod drag_preview;
pub mod font_picker;
pub mod grid_view;
pub(crate) mod list_item_a11y;
// The type-erased list a data view reads its rows from. Used by
// teksilo-widgets (the tab bar).
#[doc(hidden)]
pub mod list_source;
pub mod list_view;
// The catalog entries of this crate's widgets. Used by teksilo-widgets.
#[cfg(feature = "preview")]
#[doc(hidden)]
pub mod preview_catalog;
pub mod repeater;
pub mod standard_item;
pub mod styles;
pub mod table_view;
pub(crate) mod tree_source;
pub use tree_source::{TreeRow, TreeRowMeta};
pub mod tree_table_view;
pub mod tree_view;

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

/// [`LOCALES`] with those of the base, of the controls and of the fields, in
/// the shape `I18nConfig::framework_locales` takes, for the tests of this
/// crate, whose data views sit in the base's widgets (tooltips, menus, scroll
/// areas), embed the controls and the fields, and name their messages too.
/// The text crate has no message.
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
                        (tag, vec![base, controls, fields, own])
                    })
                    .collect()
            })
            .iter()
            .map(|(tag, sources)| (*tag, sources.as_slice()))
            .collect()
    })
}
