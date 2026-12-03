// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Structural invariants over this crate's translations,
//! [`teksilo_widgets_collections::LOCALES`]: the checks of
//! `teksilo_widgets_testkit::locale_parity`.

use teksilo_widgets_testkit::locale_parity as parity;

fn locales() -> Vec<(&'static str, String)> {
    teksilo_widgets_collections::LOCALES
        .iter()
        .map(|(tag, source)| (*tag, (*source).to_owned()))
        .collect()
}

/// Every locale is valid Fluent.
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

/// Every `.ftl` in `locales/` is in `LOCALES`.
#[test]
fn every_locale_file_on_disk_is_registered() {
    let tags: Vec<&str> = teksilo_widgets_collections::LOCALES
        .iter()
        .map(|(tag, _)| *tag)
        .collect();
    parity::every_locale_file_on_disk_is_registered(
        concat!(env!("CARGO_MANIFEST_DIR"), "/locales"),
        &tags,
    );
}
