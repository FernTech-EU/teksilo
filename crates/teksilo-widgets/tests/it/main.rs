// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-widgets`, linked into one binary.
//!
//! Each module was a `tests/<name>.rs` binary of its own; one binary links
//! the crate once instead of once per file. Run one file's tests with
//! `cargo test -p teksilo-widgets --test it <name>::`.
//!
//! The allocation probes are not here: they install a counting global
//! allocator, which is binary-wide, so they live in `tests/alloc_probes/`.

mod accumulator_plurals;
mod anchored_widgets;
mod aria_ordinal_conventions;
mod composite_touch;
mod density_projection;
mod density_projection_gaps;
mod inventory_paths;
mod locale_parity;
mod non_drag_alternatives;
mod touch_menus_and_reveal;
mod widget_crates;
