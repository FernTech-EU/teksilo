// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-widgets-collections`, linked into one
//! binary. Run one file's tests with
//! `cargo test -p teksilo-widgets-collections --test it <name>::`.
//!
//! The allocation probes are not here: they install a counting global
//! allocator, which is binary-wide, so they live in `tests/alloc_probes/`.

mod data_view_drag;
mod data_view_selection;
mod disabled_ancestor;
mod keyed_list_selection_prune_cost;
mod locale_parity;
mod row_context_menus;
mod scrollables_touch;
mod table_reader;
mod tree_table_reader;
