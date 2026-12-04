// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Trybuild UI tests for the `tr!` proc macro: the flat layout, then the
//! nested directory layout (architecture §12.2.3).
//!
//! Each test case under `tests/ui/pass/` and `tests/ui_nested/pass/` is
//! expected to compile successfully; each case under `tests/ui/fail/` is
//! expected to emit a compile error matching its sibling `.stderr` file.
//!
//! Because every test case would otherwise need its own `locales/`
//! directory next to the .rs source, we instead point the proc macro at a
//! shared fixture through an environment variable
//! ([`teksilo_i18n_macros::tr`] reads `TEKSILO_I18N_SOURCE_PATH` for a file,
//! `TEKSILO_I18N_SOURCE_DIR` for a directory). Setting it here propagates to
//! the child `cargo` processes that trybuild spawns.
//!
//! The two layouts need different variables, and a process has one
//! environment, so this binary holds exactly one test, which runs the flat
//! cases to completion (a `trybuild::TestCases` runs its cases when it is
//! dropped), and only then switches the variables for the nested cases. There
//! is no other test in this process and no other thread reading the
//! environment, so the order is the structure of the code, not a convention.
//! A second test added here would break that: put it in `tests/it/`.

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
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    // Flat layout: point the proc macro at the shared fixture file for every
    // case. The path is made absolute so it survives trybuild's temp-dir
    // cargo invocations; child processes inherit the environment on spawn.
    // SAFETY: this binary has this one test, so no other thread observes env.
    unsafe {
        std::env::remove_var("TEKSILO_I18N_SOURCE_DIR");
        std::env::set_var(
            "TEKSILO_I18N_SOURCE_PATH",
            manifest.join("tests/ui/locales/en-US.ftl"),
        );
    }
    let flat = trybuild::TestCases::new();
    flat.pass("tests/ui/pass/*.rs");
    flat.compile_fail("tests/ui/fail/*.rs");
    // The cases run here, before the variables change.
    drop(flat);

    // Nested layout: clear the file-mode override so
    // `TEKSILO_I18N_SOURCE_DIR` alone wins in `resolve_source`'s precedence
    // check. Must be set before trybuild spawns its child cargo processes.
    // SAFETY: as above.
    unsafe {
        std::env::remove_var("TEKSILO_I18N_SOURCE_PATH");
        std::env::set_var(
            "TEKSILO_I18N_SOURCE_DIR",
            manifest.join("tests/nested_fixture"),
        );
    }
    let nested = trybuild::TestCases::new();
    nested.pass("tests/ui_nested/pass/*.rs");
    drop(nested);
}
