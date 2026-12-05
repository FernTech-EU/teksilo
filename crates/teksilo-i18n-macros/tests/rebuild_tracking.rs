// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Cargo rebuilds a crate that calls `tr!` when one of its `.ftl` files
//! changes, and the crate does not carry the files' contents.
//!
//! The first expansion that reads a file in a crate emits its one tracking
//! `include_bytes!`, and no later call does (see the macro crate's module
//! doc). That rests on rustc expanding every macro on every compile,
//! incremental or not, which only a real build can show. So this test
//! writes a small crate under `CARGO_TARGET_TMPDIR`, with a path dependency
//! on this workspace's `teksilo-i18n` and a directory of two `.ftl` files,
//! and drives cargo on it:
//!
//! 1. a clean build of the fixture, whose crate roots forbid `dead_code`
//!    and `unused` and deny warnings, draws no diagnostic, lists both files
//!    in the dep-info of the library and of the binary, and the rlib holds
//!    no copy of them;
//! 2. a build with no change is fresh;
//! 3. an edit to a `.rs` file without a `tr!` call (an incremental rebuild)
//!    still lists both files, so the macros were expanded again;
//! 4. an edit to either `.ftl` file rebuilds the library and the binary.
//!
//! It is a binary of its own because it runs cargo, which is slow and
//! spawns many processes. Its target directory persists between runs, so
//! only the first run compiles `teksilo-i18n`'s dependencies; the fixture
//! itself is cleaned each time. It builds `--offline` with a copy of the
//! workspace's `Cargo.lock`, so it needs no network once the workspace's
//! own dependencies are downloaded.

use std::path::PathBuf;
use std::process::Command;

const PACKAGE: &str = "teksilo-i18n-rebuild-fixture";
/// A comment in `a.ftl`. Comments reach no expansion, so any copy of it in
/// the rlib is a copy of the file.
const MARKER: &str = "rebuild-tracking-marker-5c1e0f";

struct Fixture {
    dir: PathBuf,
    target: PathBuf,
}

impl Fixture {
    fn create() -> Self {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let workspace = manifest.join("../..");
        let i18n = workspace.join("crates/teksilo-i18n");
        assert!(
            i18n.join("Cargo.toml").is_file(),
            "this test needs the workspace checkout: `{}` not found",
            i18n.display()
        );
        let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("i18n-rebuild-tracking");
        let dir = tmp.join("rebuild-fixture");
        let target = tmp.join("target");
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("remove the previous fixture");
        }
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("locales/en-US/nested")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!(
                "[package]\n\
                 name = \"{PACKAGE}\"\n\
                 version = \"0.0.0\"\n\
                 edition = \"2024\"\n\
                 publish = false\n\
                 \n\
                 [dependencies]\n\
                 teksilo-i18n = {{ path = {:?} }}\n\
                 \n\
                 # Not a member of the workspace this directory sits in.\n\
                 [workspace]\n",
                i18n.canonicalize().unwrap()
            ),
        )
        .unwrap();
        std::fs::copy(workspace.join("Cargo.lock"), dir.join("Cargo.lock"))
            .expect("copy the workspace's Cargo.lock");
        std::fs::write(
            dir.join("locales/en-US/a.ftl"),
            format!("# {MARKER}\ngreeting = Hello\n"),
        )
        .unwrap();
        std::fs::write(dir.join("locales/en-US/nested/b.ftl"), "farewell = Bye\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "#![forbid(dead_code, unused)]\n\
             #![deny(warnings)]\n\
             mod plain;\n\
             pub fn texts() -> Vec<teksilo_i18n::LocalizedString> {\n\
             \x20   vec![\n\
             \x20       teksilo_i18n::tr!(greeting()),\n\
             \x20       teksilo_i18n::tr!(farewell()),\n\
             \x20       teksilo_i18n::tr_widget!(greeting()),\n\
             \x20   ]\n\
             }\n\
             pub fn reactive() -> teksilo_i18n::Signal<String> {\n\
             \x20   teksilo_i18n::tr_signal!(greeting())\n\
             }\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/plain.rs"), "// No `tr!` call here.\n").unwrap();
        std::fs::write(
            dir.join("src/main.rs"),
            "#![forbid(dead_code, unused)]\n\
             #![deny(warnings)]\n\
             fn main() {\n    let _ = teksilo_i18n::tr!(farewell());\n}\n",
        )
        .unwrap();
        let fixture = Self { dir, target };
        let clean = fixture
            .cargo()
            .args(["clean", "-p", PACKAGE, "--target-dir"])
            .arg(&fixture.target)
            .output()
            .unwrap();
        assert!(
            clean.status.success(),
            "cargo clean: {}",
            String::from_utf8_lossy(&clean.stderr)
        );
        fixture
    }

    /// A cargo command on the fixture, with none of the variables this
    /// test process was given by cargo: they would reach the fixture's
    /// compiles (and sccache's cache keys), and `TEKSILO_I18N_*` would
    /// point the macro somewhere else.
    ///
    /// Incremental compilation is asked for by name. Cargo turns it off
    /// when the `CI` variable is set, which leaves step 3 with no session
    /// to reuse, and this test runs on CI.
    fn cargo(&self) -> Command {
        let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy();
            let keep = name == "CARGO_HOME" || name == "CARGO_MAKEFLAGS";
            if (name.starts_with("CARGO") && !keep) || name.starts_with("TEKSILO_I18N_") {
                cmd.env_remove(name.as_ref());
            }
        }
        cmd.current_dir(&self.dir).args([
            "--offline",
            "--quiet",
            "--config",
            "build.incremental=true",
        ]);
        cmd
    }

    /// Builds the fixture and says, for its library and its binary, whether
    /// cargo found them fresh (`true`) or compiled them (`false`).
    fn build(&self) -> (bool, bool) {
        let out = self
            .cargo()
            .args([
                "build",
                "--lib",
                "--bins",
                "--message-format=json",
                "--target-dir",
            ])
            .arg(&self.target)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "cargo build failed:\n{}\n{stdout}",
            String::from_utf8_lossy(&out.stderr)
        );
        // The fixture forbids `dead_code` and `unused` and denies every
        // warning, the strictest a consumer can be: the expansion must not
        // draw a single diagnostic from it.
        let diagnostics: Vec<&str> = stdout
            .lines()
            .filter(|l| l.contains("\"reason\":\"compiler-message\"") && l.contains(PACKAGE))
            .collect();
        assert!(
            diagnostics.is_empty(),
            "the expansion draws diagnostics in the fixture:\n{}",
            diagnostics.join("\n")
        );
        let fresh = |kind: &str| -> bool {
            let line = stdout
                .lines()
                .find(|l| {
                    l.contains("\"reason\":\"compiler-artifact\"")
                        && l.contains(PACKAGE)
                        && l.contains(&format!("\"kind\":[\"{kind}\"]"))
                })
                .unwrap_or_else(|| panic!("no {kind} artifact in:\n{stdout}"));
            line.contains("\"fresh\":true")
        };
        (fresh("lib"), fresh("bin"))
    }

    fn dep_info(&self, file: &str) -> String {
        let path = self.target.join("debug").join(file);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read `{}`: {e}", path.display()))
    }

    /// Both `.ftl` files are build dependencies of both targets.
    fn assert_tracks_every_ftl(&self, when: &str) {
        let lib = format!("lib{}.d", PACKAGE.replace('-', "_"));
        let bin = format!("{PACKAGE}.d");
        for d in [lib, bin] {
            let text = self.dep_info(&d);
            for ftl in ["locales/en-US/a.ftl", "locales/en-US/nested/b.ftl"] {
                assert!(
                    text.contains(&format!("rebuild-fixture/{ftl}")),
                    "{when}: `{d}` does not list `{ftl}`:\n{text}"
                );
            }
        }
    }

    fn edit(&self, relative: &str, append: &str) {
        let path = self.dir.join(relative);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str(append);
        std::fs::write(&path, text).unwrap();
    }
}

fn occurrences(haystack: &[u8], needle: &[u8]) -> usize {
    haystack
        .windows(needle.len())
        .filter(|w| *w == needle)
        .count()
}

#[test]
// What this pins is rustc's dep-info and cargo's freshness, which do not
// depend on the OS, and the first run compiles teksilo-i18n's dependency
// graph in a target directory of its own: CI pays that on Linux only, as
// for the trybuild tests. Still runnable elsewhere with `--ignored`.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "rebuild tracking does not depend on the OS; CI runs this on Linux"
)]
fn editing_an_ftl_file_rebuilds_the_crate_that_reads_it() {
    let fixture = Fixture::create();

    assert_eq!(fixture.build(), (false, false), "clean build");
    fixture.assert_tracks_every_ftl("clean build");
    let rlib = std::fs::read(
        fixture
            .target
            .join(format!("debug/lib{}.rlib", PACKAGE.replace('-', "_"))),
    )
    .unwrap();
    assert_eq!(
        occurrences(&rlib, MARKER.as_bytes()),
        0,
        "the rlib carries a copy of `a.ftl`"
    );

    assert_eq!(fixture.build(), (true, true), "build with no change");

    // The next build must be an incremental one for step 3 to mean what it
    // says: rustc reuses its session from here.
    let incremental = std::fs::read_dir(fixture.target.join("debug/incremental"))
        .expect("the dev profile compiles a path package incrementally")
        .filter_map(Result::ok)
        .any(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(&format!("{}-", PACKAGE.replace('-', "_")))
        });
    assert!(incremental, "no incremental session for the fixture");

    fixture.edit("src/plain.rs", "// An edit.\n");
    assert!(
        !fixture.build().0,
        "an edit to src/plain.rs rebuilds the lib"
    );
    fixture.assert_tracks_every_ftl("incremental rebuild");

    fixture.edit("locales/en-US/nested/b.ftl", "# An edit.\n");
    assert_eq!(fixture.build(), (false, false), "after an edit to b.ftl");

    fixture.edit("locales/en-US/a.ftl", "# An edit.\n");
    assert_eq!(fixture.build(), (false, false), "after an edit to a.ftl");
    fixture.assert_tracks_every_ftl("after the edits");
}
