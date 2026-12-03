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

mod accessibility_info_values;
mod accumulator_plurals;
mod aria_ordinal_conventions;
mod child_opt_accepts_ids;
mod commit_before_a_command;
mod composite_touch;
mod data_view_drag;
mod data_view_selection;
mod density_projection;
mod density_projection_gaps;
mod disabled_ancestor;
mod edit_command_availability;
mod editor_freeze_repro;
mod empty_history_passes_on;
mod focus_requests;
mod inventory_paths;
mod keyed_list_selection_prune_cost;
mod labelled_controls_in_a_row;
mod locale_parity;
mod menu_safe_triangle;
mod menu_submenu_focus;
mod menus;
mod non_drag_alternatives;
mod one_commit_images;
mod rich_text_structure_a11y;
mod row_context_menus;
mod scrollables_touch;
mod table_reader;
mod text_surface_filters;
mod text_surface_registry;
mod touch_menus_and_reveal;
mod tree_table_reader;
mod widget_crates;
