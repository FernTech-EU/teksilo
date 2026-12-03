// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Structural invariants over the framework bundle,
//! [`teksilo_widgets::framework_locales`]: every widget crate's sources for a
//! locale, side by side. The checks themselves are
//! `teksilo_widgets_testkit::locale_parity`; each `teksilo-widgets-*` crate
//! runs them over its own `locales/` too.

use teksilo_widgets_testkit::locale_parity as parity;

fn locales() -> Vec<(&'static str, String)> {
    parity::concatenated(teksilo_widgets::framework_locales())
}

/// Every registered locale is valid Fluent.
///
/// A `.ftl` that fails to parse is not a loud failure at runtime: `fluent-bundle`
/// keeps the entries it managed to read and drops the rest, so a stray brace can
/// quietly delete half a translation.
#[test]
fn every_shipped_locale_parses_as_fluent() {
    parity::every_shipped_locale_parses_as_fluent(&locales());
}

/// Every translation defines exactly the messages the source does.
#[test]
fn every_locale_defines_the_same_keys_as_the_source() {
    parity::every_locale_defines_the_same_keys_as_the_source(&locales());
}

/// Every translation interpolates exactly the variables the source does.
#[test]
fn every_locale_interpolates_the_same_variables_as_the_source() {
    parity::every_locale_interpolates_the_same_variables_as_the_source(&locales());
}

/// Every `.ftl` in this crate's `locales/` is registered.
#[test]
fn every_locale_file_on_disk_is_registered() {
    let tags: Vec<&str> = teksilo_widgets::framework_locales()
        .iter()
        .map(|(tag, _)| *tag)
        .collect();
    parity::every_locale_file_on_disk_is_registered(
        concat!(env!("CARGO_MANIFEST_DIR"), "/locales"),
        &tags,
    );
}

/// Each message id belongs to one widget crate: this crate's own `locales/`
/// and each member crate's `LOCALES` define disjoint sets of ids.
#[test]
fn no_message_is_defined_by_two_widget_crates() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/locales");
    let own: Vec<(&'static str, &str)> = teksilo_widgets::framework_locales()
        .iter()
        .map(|(tag, _)| {
            let source = std::fs::read_to_string(format!("{dir}/{tag}.ftl")).expect("own source");
            (*tag, &*Box::leak(source.into_boxed_str()))
        })
        .collect();
    parity::no_message_is_defined_by_two_crates(&[
        ("teksilo-widgets", &own),
        ("teksilo-widgets-base", teksilo_widgets_base::LOCALES),
        ("teksilo-widgets-editors", teksilo_widgets_editors::LOCALES),
        (
            "teksilo-widgets-controls",
            teksilo_widgets_controls::LOCALES,
        ),
        ("teksilo-widgets-fields", teksilo_widgets_fields::LOCALES),
        ("teksilo-widgets-pickers", teksilo_widgets_pickers::LOCALES),
        (
            "teksilo-widgets-collections",
            teksilo_widgets_collections::LOCALES,
        ),
        (
            "teksilo-widgets-containers",
            teksilo_widgets_containers::LOCALES,
        ),
        ("teksilo-widgets-dialogs", teksilo_widgets_dialogs::LOCALES),
    ]);
}
