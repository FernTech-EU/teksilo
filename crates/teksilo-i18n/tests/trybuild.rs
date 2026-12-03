// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Trybuild UI tests for the `tr!` proc macro.
//!
//! Each test case under `tests/ui/pass/` is expected to compile
//! successfully; each case under `tests/ui/fail/` is expected to emit
//! a compile error matching its sibling `.stderr` file.
//!
//! Because every test case would otherwise need its own `locales/`
//! directory next to the .rs source, we instead point the proc macro
//! at a single shared fixture via the `TEKSILO_I18N_SOURCE_PATH`
//! environment variable (an override supported by
//! [`teksilo_i18n_macros::tr`] since Phase C). Setting the env var here
//! propagates to the child `cargo` processes that trybuild spawns.

#[test]
// The fixtures' diagnostics come from the macro and rustc, not from the OS, so
// one platform proves them. On macOS and Windows this test rebuilt the whole
// dependency graph for nothing new (9 and 11 minutes of CI for `teksi_trybuild`,
// run 46886210589). Still runnable there with `--ignored`.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "compile-fail output does not depend on the OS; CI runs this on Linux"
)]
fn ui() {
    // Point the proc macro at the shared fixture for every test case.
    // The path is made absolute so it survives trybuild's temp-dir
    // cargo invocations. `std::env::set_var` mutates the current
    // process's environment; child processes (trybuild's cargo calls)
    // inherit it on spawn.
    let fixture =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/ui/locales/en-US.ftl");
    // SAFETY: single-threaded test entry; no other thread observes env.
    unsafe {
        std::env::set_var("TEKSILO_I18N_SOURCE_PATH", fixture);
    }

    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/*.rs");
    t.compile_fail("tests/ui/fail/*.rs");
}
