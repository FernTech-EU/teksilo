// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The tests of teksilo-terminal that spawn real children over a PTY, one
//! binary of their own: run it as `cargo test -p teksilo-terminal --features
//! alacritty --test pty`, and narrow to one file with the module name as a
//! filter (`kill::`). It is apart from the `it` binary because `pty` aborts
//! the whole process from a watchdog thread when a write blocks, and times an
//! 8 MiB write against a one second bound, which busy tests in the same
//! process would skew. Each module is gated to Unix with the `alacritty`
//! feature, so the binary is empty without it.

mod kill;
mod pty;
