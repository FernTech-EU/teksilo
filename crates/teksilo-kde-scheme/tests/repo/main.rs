// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-kde-scheme` that read files only the
//! repository has, linked into one binary.
//!
//! They read the LGPL Breeze fixtures under `tests/fixtures/`, the golden
//! vectors under `tools/kde_golden/vectors` or the repository's source tree,
//! none of which is in the published package. The `exclude` list in
//! `Cargo.toml` leaves this whole directory out of the package, so this
//! target does not exist there, while `tests/it/` keeps every test that
//! needs nothing beyond the package. Run one file's tests with
//! `cargo test -p teksilo-kde-scheme --test repo <name>::`.

mod breeze_files;
mod clean_room_vocabulary;
mod golden_accent;
mod golden_math;
mod golden_resolve;
