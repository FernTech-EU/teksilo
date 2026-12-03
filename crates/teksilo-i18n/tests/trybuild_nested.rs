// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Trybuild UI test for the nested directory layout (architecture
//! §12.2.3). A separate test binary from `tests/trybuild.rs` because
//! each sets a different `TEKSILO_I18N_SOURCE_*` env var and we rely on
//! per-process env isolation — cargo runs each `tests/*.rs` as its
//! own binary, so env vars set in one don't leak into the other.

#[test]
// The fixtures' diagnostics come from the macro and rustc, not from the OS, so
// one platform proves them. On macOS and Windows this test rebuilt the whole
// dependency graph for nothing new (9 and 11 minutes of CI for `teksi_trybuild`,
// run 46886210589). Still runnable there with `--ignored`.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "compile-fail output does not depend on the OS; CI runs this on Linux"
)]
fn ui_nested() {
    // Point the proc macro at the nested fixture for every test case
    // in this binary. Must be set before trybuild spawns child cargo
    // processes, which inherit the parent env.
    let fixture_dir =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/nested_fixture");
    // SAFETY: single-threaded test entry; no other thread observes env.
    unsafe {
        // Clear the file-mode override so `TEKSILO_I18N_SOURCE_DIR`
        // alone wins in `resolve_source`'s precedence check.
        std::env::remove_var("TEKSILO_I18N_SOURCE_PATH");
        std::env::set_var("TEKSILO_I18N_SOURCE_DIR", fixture_dir);
    }

    let t = trybuild::TestCases::new();
    t.pass("tests/ui_nested/pass/*.rs");
}
