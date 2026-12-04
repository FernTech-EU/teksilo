// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of teksilo-fmt, one binary: run it as
//! `cargo test -p teksilo-fmt --test it`, and narrow to one file with the
//! module name as a filter (`format_block::`).

mod format_block;
mod format_file;
mod realistic;
