// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Where the widget crates' sources are, for the tests that read them.
//!
//! `teksilo-widgets` is being split into `teksilo-widgets-*` crates behind it
//! (`tools/widgets_split_paths.tsv` says which file goes where). A test that
//! scans "the widget sources" must keep scanning all of them wherever they
//! sit, so it asks here instead of reading its own crate's `src/`: every
//! sibling directory of this crate named `teksilo-widgets` or
//! `teksilo-widgets-*` that holds a library (`src/lib.rs`). That leaves the
//! previewer binary out, and finds the same roots whichever of these crates
//! the test ends up in.

use std::path::{Path, PathBuf};

/// The `crates/` directory of the workspace.
pub fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("a widget crate sits in crates/")
        .to_path_buf()
}

/// The `src/` directory of every widget library crate, sorted.
pub fn source_roots() -> Vec<PathBuf> {
    let dir = crates_dir();
    let mut roots: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{} is unreadable: {e}", dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n == "teksilo-widgets" || n.starts_with("teksilo-widgets-"))
        })
        .map(|path| path.join("src"))
        .filter(|src| src.join("lib.rs").is_file())
        .collect();
    roots.sort();
    assert!(
        roots.contains(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src")),
        "the widget crate running this test is not among {roots:?}"
    );
    roots
}

#[test]
fn the_roots_are_the_widget_libraries() {
    let roots = source_roots();
    let names: Vec<String> = roots
        .iter()
        .map(|r| {
            r.parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert!(names.iter().any(|n| n == "teksilo-widgets"), "{names:?}");
    assert!(
        !names.iter().any(|n| n == "teksilo-widgets-previewer"),
        "a binary is not a widget library: {names:?}"
    );
}
