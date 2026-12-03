// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of teksilo-canvas, one binary: run it as
//! `cargo test -p teksilo-canvas --test it`, and narrow to one file with the
//! module name as a filter (`prop_live_mips::`).

mod decode_fixtures;
mod live_diff_writer_cost;
mod prop_image_geometry;
mod prop_live_diff_writer;
mod prop_live_mips;
