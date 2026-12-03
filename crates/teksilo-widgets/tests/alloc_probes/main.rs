// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The allocation probes of `teksilo-widgets`, linked into one binary.
//!
//! Each probe counts the work a gesture does by what the test's own thread
//! asks the allocator for, so they need a counting global allocator, and a
//! binary has one: that is why they are not modules of `tests/it/`, whose
//! tests would otherwise all pay for the counting. The allocator is
//! [`counting_alloc`]; every test here starts with
//! [`counting_alloc::serial`], so the probes run one at a time.

mod counting_alloc;

mod grid_view_keyed_selection_cost;
mod rich_text_quote_probe_cost;
mod rich_text_selection_paint_cost;
mod static_image_repaint_cost;
