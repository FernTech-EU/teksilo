// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-core`, one module per former test file,
//! as one test binary (`cargo test -p teksilo-core --test it <module>::`).
//!
//! `idle_accessibility_cost` stays a binary of its own: it installs a counting
//! global allocator, which every test of the process would pay for.

mod common;

mod arbitration_matrix;
mod context_menu_on_release;
mod dual_role_arbitration;
mod pointer_invariants;
mod prop_kinetic;
mod repaint_trigger_flood;
mod text_run_consumer;
mod text_run_invariants;
mod text_run_links;
