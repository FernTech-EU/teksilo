// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Test helpers shared by the Teksilo widget crates.
//!
//! A `#[cfg(test)]` item exists only in the crate under test, so a helper two
//! crates' tests both need cannot live in either of them. This crate holds
//! them, and the checks every widget crate's integration tests run over its
//! own files ([`locale_parity`]) or with a binary of their own
//! ([`counting_alloc`]). It sits below every widget crate: it depends on the framework crates
//! alone, never on a widget, and only `[dev-dependencies]` tables name it.

pub mod a11y_set_semantics;
pub mod counting_alloc;
pub mod double_click_test;
pub mod enabled_test;
pub mod focus_sink;
pub mod heard_test;
pub mod ime_ops_test;
pub mod item_focus_test_support;
pub mod locale_parity;
pub mod locale_switch_test;
pub mod press_test_support;
pub mod thumb_drag_test;

pub use focus_sink::FocusSink;
