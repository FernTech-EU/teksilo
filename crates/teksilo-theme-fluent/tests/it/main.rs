// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-theme-fluent` that ship with the crate, linked into
//! one binary.
//!
//! Each module was a `tests/<name>.rs` binary of its own; one binary links the
//! crate once instead of once per file. Run one file's tests with
//! `cargo test -p teksilo-theme-fluent --test it <name>::`.
//!
//! Nothing here needs a dev-dependency the published package lacks. The one
//! test that does, `preset_metrics`, is in `tests/repo/`, a binary of its own
//! that the `exclude` list in `Cargo.toml` leaves out of the package: as a
//! module of this binary it would stop it compiling from the package.

mod high_contrast;
mod mount;
mod row_hit;
mod slider_rtl;
mod slider_vertical;
mod text_input_min_height;
