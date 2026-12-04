// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The scaling probes of `teksilo-scene`, linked into one binary of their own.
//!
//! Each gate here compares wall-clock medians taken on a small and a large
//! scene (tens of thousands of items), so the probes must not share a
//! process with the functional tests in `tests/it/`: the two arms of a ratio
//! would be measured under different load. Read the tables quiet, one test
//! at a time:
//! `cargo test -p teksilo-scene --release --test perf perf:: -- --nocapture --test-threads=1`,
//! or one file with `<name>::` as the filter.

mod heavyweight_retention_probe;
mod layout_scaling_probe;
mod mutation_scaling_probe;
mod pan_scaling_probe;
mod selection_roots_scaling_probe;
mod transform_scaling_probe;
