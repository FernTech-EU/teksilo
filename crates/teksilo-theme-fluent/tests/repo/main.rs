// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-theme-fluent` that need something the published
//! package does not have, linked into one binary.
//!
//! `preset_metrics` reuses `teksilo_target_conformance::in_tappable_row`, and
//! that crate is a path-only dev-dependency of `publish = false`, which cargo
//! strips from the published manifest. The `exclude` list in `Cargo.toml`
//! leaves this whole directory out of the package, so this target does not
//! exist there, while `tests/it/` keeps every test that needs nothing beyond
//! the package. Run it with `cargo test -p teksilo-theme-fluent --test repo`.

mod preset_metrics;
