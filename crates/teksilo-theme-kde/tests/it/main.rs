// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-theme-kde` that ship with the crate,
//! linked into one binary.
//!
//! Each module was a `tests/<name>.rs` binary of its own; one binary links
//! the crate once instead of once per file. Run one file's tests with
//! `cargo test -p teksilo-theme-kde --test it <name>::`.
//!
//! Nothing here reads a file outside the published package (`fonts.rs`
//! reads the crate's own `fonts/`, which is published). The tests that read
//! the golden vectors under `tools/kde_golden` or a page of
//! `engineering/docs/` are in `tests/repo/`, a binary of their own that the
//! `exclude` list in `Cargo.toml` leaves out of the package: as modules of
//! this binary they would stop it compiling from the package.

mod fonts;
mod high_contrast;
mod native;
mod row_hit;
mod text_input_min_height;
