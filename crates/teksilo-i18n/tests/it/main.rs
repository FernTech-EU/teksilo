// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of teksilo-i18n, one binary: run it as
//! `cargo test -p teksilo-i18n --test it`, and narrow to one file with the
//! module name as a filter (`format_integration::`).
//!
//! The trybuild UI tests are the other binary, `tests/trybuild.rs`: they set
//! process-wide environment variables the proc macro reads.
//!
//! Several modules install an `I18nManager` on the test thread's thread-local
//! (`teksilo_i18n::thread_local`). It is per thread, and every test that needs
//! a known state calls `thread_local::clear()` first, so the modules share
//! nothing even when libtest runs them all on one thread
//! (`--test-threads=1`).

mod compile_in_additive;
mod compile_in_locales;
mod format_integration;
mod number_symbols;
mod runtime_override_dir;
mod tr_macro;
