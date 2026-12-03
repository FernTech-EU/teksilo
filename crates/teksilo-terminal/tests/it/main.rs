// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The headless integration tests of teksilo-terminal, one binary: run it as
//! `cargo test -p teksilo-terminal --test it`, and narrow to one file with the
//! module name as a filter (`touch::`). The tests that spawn real children
//! over a PTY are the `pty` binary beside it.

mod touch;
mod widget;
