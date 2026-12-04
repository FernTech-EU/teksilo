// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of the umbrella crate, one binary: run it as
//! `cargo test -p teksilo --test it`, and narrow to one file with the module
//! name as a filter (`live_image::`).
//!
//! `teksi_trybuild` stays a binary of its own: it spawns cargo, rebuilds the
//! dependency graph and takes minutes, which nothing here should wait for.

mod escape_carries_a_widget;
mod live_image;
#[cfg(feature = "theme-kde")]
mod native_kde;
mod phase1_children;
#[cfg(all(feature = "web-view-headless", feature = "widgets", feature = "i18n"))]
mod webview_controls;
