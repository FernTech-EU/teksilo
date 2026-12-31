// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-scene`, linked into one binary.
//!
//! Each module was a `tests/<name>.rs` binary of its own; one binary links
//! the crate once instead of once per file. Run one file's tests with
//! `cargo test -p teksilo-scene --test it <name>::`.
//!
//! The scaling probes are not here: their gates compare wall-clock medians
//! of a small and a large scene, which a few hundred tests running beside
//! them on the same cores would skew, so they live in `tests/perf/`.
//!
//! Proptest keeps the regression seeds of `tests/it/<name>.rs` in
//! `tests/proptest-regressions/<name>.txt`: with a `main.rs` beside the
//! module, that is where its default `SourceParallel` persistence looks.

mod common;

mod at_bounds;
mod constraint_frame_validation;
mod constraint_lifetime;
mod deferred_change_fanout;
mod heavyweight_editing_probe;
mod ink_layer;
mod minimap_a11y;
mod minimap_clip;
mod observer_reentrancy_probe;
mod overlays_in_a_scene;
mod prop_selection_modes;
mod reversible_mutation;
mod salvage_heavyweight;
mod scene_card;
mod scene_card_reveal;
mod size_policy;
mod target_conformance;
mod veto_scaling_probe;
mod z_order_contract;
