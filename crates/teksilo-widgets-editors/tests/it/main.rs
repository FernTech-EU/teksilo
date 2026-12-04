// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-widgets-editors`, linked into one
//! binary. Run one file's tests with
//! `cargo test -p teksilo-widgets-editors --test it <name>::`.
//!
//! The allocation probes are not here: they install a counting global
//! allocator, which is binary-wide, so they live in `tests/alloc_probes/`.

mod edit_command_availability;
mod editor_freeze_repro;
mod empty_history_passes_on;
mod locale_parity;
mod rich_text_structure_a11y;
mod text_surface_filters;
mod text_surface_registry;
