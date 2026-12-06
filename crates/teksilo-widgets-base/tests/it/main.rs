// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-widgets-base`, linked into one binary.
//! Run one file's tests with
//! `cargo test -p teksilo-widgets-base --test it <name>::`.
//!
//! The allocation probes are not here: they install a counting global
//! allocator, which is binary-wide, so they live in `tests/alloc_probes/`.

mod child_opt_accepts_ids;
mod deferred_widget_reveal;
mod locale_parity;
mod menu_safe_triangle;
mod menu_submenu_focus;
