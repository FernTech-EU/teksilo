// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of teksilo-teksu-guard, one binary: run it as
//! `cargo test -p teksilo-teksu-guard --test it`, and narrow to one file with the
//! module name as a filter (`builder_method_drift::`).

mod builder_method_drift;
mod exprchild;
mod handler_merge;
mod teksu_lowering;
