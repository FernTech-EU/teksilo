// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of teksilo-data, one binary: run it as
//! `cargo test -p teksilo-data --test it`, and narrow to one file with the
//! module name as a filter (`prop_sort_filter::`).

mod lazy_windowed_source;
mod prop_list_and_selection;
mod prop_sort_filter;
mod prop_tree_checked;
mod prop_tree_slice;
