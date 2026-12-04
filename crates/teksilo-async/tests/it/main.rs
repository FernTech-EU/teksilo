// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of teksilo-async, one binary: run it as
//! `cargo test -p teksilo-async --test it`, and narrow to one file with the
//! module name as a filter (`executor::`).

mod executor;
mod headless_completion;
