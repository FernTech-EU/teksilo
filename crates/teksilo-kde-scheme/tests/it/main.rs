// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-kde-scheme` that ship with the crate,
//! linked into one binary.
//!
//! Each module was a `tests/<name>.rs` binary of its own; one binary links
//! the crate once instead of once per file. Run one file's tests with
//! `cargo test -p teksilo-kde-scheme --test it <name>::`.
//!
//! Nothing here reads a file outside the published package. The tests that
//! read the vendored Breeze fixtures, the golden vectors under
//! `tools/kde_golden` or the repository's source tree are in `tests/repo/`,
//! a binary of their own that the `exclude` list in `Cargo.toml` leaves out
//! of the package: as modules of this binary they would stop it compiling
//! from the package.
//!
//! Proptest keeps the regression seeds of `tests/it/<name>.rs` in
//! `tests/proptest-regressions/<name>.txt`: with a `main.rs` beside the
//! module, that is where its default `SourceParallel` persistence looks.

mod accent;
mod cascade;
mod desktop;
mod grammar;
mod math;
mod palette;
mod prop_config;
mod prop_math;
mod scheme;
mod values;
