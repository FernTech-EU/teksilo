// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The allocation probes of `teksilo-widgets`, linked into one binary.
//!
//! Each probe counts the work a gesture does by what the test's own thread
//! asks the allocator for, so they need a counting global allocator, and a
//! binary has one: that is why they are not modules of `tests/it/`, whose
//! tests would otherwise all pay for the counting. The allocator is
//! `teksilo_widgets_testkit::counting_alloc`, installed below; every test here
//! starts with `counting_alloc::serial`, so the probes run one at a time.

#[global_allocator]
static ALLOCATOR: teksilo_widgets_testkit::counting_alloc::CountingAllocator =
    teksilo_widgets_testkit::counting_alloc::CountingAllocator;

mod grid_view_keyed_selection_cost;
mod rich_text_quote_probe_cost;
mod rich_text_selection_paint_cost;
