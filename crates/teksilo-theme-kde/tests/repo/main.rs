// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-theme-kde` that read files only the
//! repository has, linked into one binary.
//!
//! They read the golden vectors under `tools/kde_golden/vectors` or
//! `engineering/docs/density-projection-gaps.md`, neither of which is in
//! the published package. The `exclude` list in `Cargo.toml` leaves this
//! whole directory out of the package, so this target does not exist there,
//! while `tests/it/` keeps every test that needs nothing beyond the package.
//! Run one file's tests with `cargo test -p teksilo-theme-kde --test repo
//! <name>::`.
//!
//! `breeze_reference` renders through the production wgpu renderer on the
//! process's one shared offscreen device
//! (`teksilo_render::test_support`), which a test in any binary may share;
//! on a host with no adapter each of its tests returns early, unless
//! `TEKSILO_TEST_REQUIRE_ADAPTER` asks for one.
//!
//! Proptest keeps the regression seeds of `tests/repo/<name>.rs` in
//! `tests/proptest-regressions/<name>.txt`: with a `main.rs` beside the
//! module, that is where its default `SourceParallel` persistence looks.

mod breeze_reference;
mod contrast;
mod density_gaps;
mod mount;
mod preset_metrics;
