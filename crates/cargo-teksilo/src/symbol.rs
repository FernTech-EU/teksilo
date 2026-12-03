// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The exact public API of a teksilo type, for the version *this* app pins.
//!
//! Two paths, in preference order:
//!
//! 1. **A reachable checkout.** If the resolved crates sit inside a teksilo
//!    repository that ships `tools/extract_widget_api.py`, run *that*
//!    extractor. It is authoritative — version-matched by construction, and
//!    never staler than the sources beside it.
//! 2. **A staged monorepo.** Otherwise the crates came from the registry (or
//!    git), where there is no `tools/` above them. Build a throwaway directory
//!    shaped like the framework repo, put the embedded extractor in its
//!    `tools/`, point `crates/<name>` at each resolved source, and run it
//!    there. Same curated output, no checkout required.
//!
//! Both paths read the **resolved** sources, so the answer is always for the
//! version the app actually depends on rather than the newest one that exists.
//!
//! ## Two details that look like style and are not
//!
//! The extractor derives its repository root from `Path(__file__).resolve()`.
//! So the tool is **copied** into the staging directory, never symlinked — a
//! symlinked tool resolves its root back to wherever the original lives and
//! then looks for `crates/` *there*, quietly extracting from the wrong tree or
//! finding nothing at all.
//!
//! Crate sources are symlinked rather than copied, because copying
//! `teksilo-widgets` alone means 356 files on every invocation. On Windows,
//! though, creating a directory symlink requires Developer Mode or elevation,
//! so a failure there falls back to copying just the `src/` subtree — the only
//! part the extractor reads.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::guard::{self, Verdict};
use crate::resolve::{self, Resolution, ResolvedCrate};

/// The extractor, embedded so the tool works with no checkout.
///
/// Byte-identical to `tools/extract_widget_api.py`; CI enforces that, which is
/// what replaced the manual `cp` this copy used to depend on.
const EMBEDDED_EXTRACTOR: &str = include_str!("../embedded/extract_widget_api.py");

#[derive(Debug, thiserror::Error)]
pub enum SymbolError {
    #[error(transparent)]
    Resolve(#[from] resolve::ResolveError),

    #[error("{0}")]
    Refused(String),

    #[error(
        "no Python 3 interpreter found on PATH.\n\
         The API extractor is a Python script; install Python 3 and try again."
    )]
    NoPython,

    /// Staging the throwaway repo, or launching the interpreter, failed.
    #[error("could not run the API extractor: {0}")]
    Io(#[from] std::io::Error),
}

/// Run a symbol lookup with `args` (the extractor's own CLI: names, `--list`,
/// `-f json`, `--crate data`, …), from the app directory `dir`.
pub fn run(dir: &Path, args: &[String]) -> Result<i32, SymbolError> {
    let resolution = resolve::resolve_with_sources(dir)?;

    let verdict = guard::check(&resolution.version);
    if !verdict.may_answer() {
        let Verdict::Refuse { app, tool } = &verdict else {
            unreachable!()
        };
        return Err(SymbolError::Refused(guard::refusal_text(
            app,
            tool,
            "symbol lookup",
            guard::readable_sources(&resolution).as_deref(),
        )));
    }
    if let Some(note) = verdict.note() {
        crate::output::provenance(note);
    }

    let python = find_python().ok_or(SymbolError::NoPython)?;

    if let Some(root) = resolution.checkout_root() {
        let tool = root.join("tools").join("extract_widget_api.py");
        return exec_extractor(&python, &tool, args, &root);
    }

    let stage = tempfile::Builder::new()
        .prefix("cargo-teksilo-")
        .tempdir()?;
    let tool = stage_monorepo(stage.path(), &resolution)?;
    exec_extractor(&python, &tool, args, stage.path())
}

/// Build the throwaway repo shape and return the path of the staged tool.
fn stage_monorepo(stage: &Path, resolution: &Resolution) -> Result<PathBuf, SymbolError> {
    let tools = stage.join("tools");
    let crates = stage.join("crates");
    std::fs::create_dir_all(&tools)?;
    std::fs::create_dir_all(&crates)?;

    // COPY, never symlink — see the module docs.
    let tool = tools.join("extract_widget_api.py");
    std::fs::write(&tool, EMBEDDED_EXTRACTOR)?;

    for c in resolution.crates.values() {
        if !c.has_src() {
            continue;
        }
        link_or_copy_crate(c, &crates.join(&c.name))?;
    }
    Ok(tool)
}

/// Point `dest` at the crate's source, cheaply where the platform allows.
fn link_or_copy_crate(c: &ResolvedCrate, dest: &Path) -> Result<(), SymbolError> {
    if symlink_dir(&c.dir, dest).is_ok() {
        return Ok(());
    }
    // Windows without Developer Mode, or a filesystem that refuses links.
    // The extractor only ever reads `src/`, so that is all that is copied.
    std::fs::create_dir_all(dest)?;
    copy_tree(&c.src(), &dest.join("src"))?;
    Ok(())
}

#[cfg(unix)]
fn symlink_dir(src: &Path, dest: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(src, dest)
}

#[cfg(windows)]
fn symlink_dir(src: &Path, dest: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(src, dest)
}

#[cfg(not(any(unix, windows)))]
fn symlink_dir(_src: &Path, _dest: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other(
        "symlinks unsupported on this platform",
    ))
}

fn copy_tree(src: &Path, dest: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dest.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn exec_extractor(
    python: &Path,
    tool: &Path,
    args: &[String],
    cwd: &Path,
) -> Result<i32, SymbolError> {
    let mut command = Command::new(python);
    command.arg(tool).args(args).current_dir(cwd);
    // Extractor notes are diagnostics; errors must remain visible in quiet mode.
    if !crate::output::verbose() {
        command.env("TEKSILO_EXTRACTOR_QUIET", "1");
    }
    let status = command.status()?;
    Ok(status.code().unwrap_or(1))
}

/// A Python 3 interpreter, by the names it goes by on each platform.
///
/// `pub(crate)` so `status` can report the interpreter beside the search
/// encoder. `symbol` is the one subcommand with an out-of-tree runtime
/// dependency, and before `status` reported it the only way to discover
/// that was to run `symbol` on a machine without Python and read the error.
pub(crate) fn find_python() -> Option<PathBuf> {
    for name in ["python3", "python"] {
        if let Some(p) = which(name)
            && is_python3(&p)
        {
            return Some(p);
        }
    }
    None
}

fn is_python3(python: &Path) -> bool {
    Command::new(python)
        .args([
            "-c",
            "import sys; sys.exit(0 if sys.version_info[0] == 3 else 1)",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Minimal PATH search — avoids a dependency for one well-defined job.
pub(crate) fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT".into())
            .split(';')
            .map(|e| e.to_ascii_lowercase())
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fake_crate(root: &Path, name: &str, files: &[(&str, &str)]) -> ResolvedCrate {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        for (rel, body) in files {
            let p = dir.join("src").join(rel);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(p, body).unwrap();
        }
        ResolvedCrate {
            name: name.into(),
            version: "0.12.1".into(),
            dir,
        }
    }

    fn resolution_of(crates: Vec<ResolvedCrate>) -> Resolution {
        let mut map = BTreeMap::new();
        for c in crates {
            map.insert(c.name.clone(), c);
        }
        Resolution {
            crates: map,
            version: "0.12.1".into(),
            enabled_by: None,
        }
    }

    #[test]
    fn named_lookup_works_in_a_stage_without_widgets() {
        let Some(python) = find_python() else {
            return;
        };
        let source = tempfile::tempdir().unwrap();
        std::fs::create_dir(source.path().join("src")).unwrap();
        std::fs::write(source.path().join("src/lib.rs"), "pub mod example;").unwrap();
        std::fs::write(source.path().join("src/example.rs"), "pub struct Example;").unwrap();
        let c = ResolvedCrate {
            name: "teksilo-data".into(),
            version: guard::TOOL_VERSION.into(),
            dir: source.path().to_path_buf(),
        };
        let resolution = Resolution {
            crates: [(c.name.clone(), c)].into_iter().collect(),
            version: guard::TOOL_VERSION.into(),
            enabled_by: None,
        };
        let stage = tempfile::tempdir().unwrap();
        let tool = stage_monorepo(stage.path(), &resolution).unwrap();
        for args in [vec!["Example"], vec!["--crate", "data", "Example"]] {
            let output = Command::new(&python)
                .arg(&tool)
                .args(args)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains("Example"));
        }
    }

    #[test]
    fn staging_puts_a_real_copy_of_the_tool_in_place() {
        // Load-bearing: the extractor resolves its repo root from __file__, so a
        // symlinked tool would look for crates/ next to the ORIGINAL and extract
        // from the wrong tree.
        let src = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir().unwrap();
        let c = fake_crate(
            src.path(),
            "teksilo-widgets",
            &[("lib.rs", "pub struct Button;")],
        );
        let tool = stage_monorepo(stage.path(), &resolution_of(vec![c])).unwrap();

        assert!(tool.is_file());
        let meta = std::fs::symlink_metadata(&tool).unwrap();
        assert!(
            !meta.file_type().is_symlink(),
            "the tool must be copied, not linked"
        );
        assert_eq!(std::fs::read_to_string(&tool).unwrap(), EMBEDDED_EXTRACTOR);
    }

    #[test]
    fn staging_exposes_every_resolved_crate_source() {
        let src = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir().unwrap();
        let r = resolution_of(vec![
            fake_crate(
                src.path(),
                "teksilo-widgets",
                &[("lib.rs", "pub struct Button;")],
            ),
            fake_crate(
                src.path(),
                "teksilo-data",
                &[("lib.rs", "pub struct ListModel;")],
            ),
        ]);
        stage_monorepo(stage.path(), &r).unwrap();

        for name in ["teksilo-widgets", "teksilo-data"] {
            let lib = stage
                .path()
                .join("crates")
                .join(name)
                .join("src")
                .join("lib.rs");
            assert!(lib.is_file(), "{name} source not reachable at {lib:?}");
        }
        let body = std::fs::read_to_string(stage.path().join("crates/teksilo-widgets/src/lib.rs"))
            .unwrap();
        assert_eq!(body, "pub struct Button;");
    }

    /// A facade and one member crate at the same version, as a consumer's
    /// lock resolves `teksilo-widgets` once it is split.
    fn facade_with_a_member(root: &Path) -> Vec<ResolvedCrate> {
        vec![
            fake_crate(
                root,
                "teksilo-widgets",
                &[(
                    "lib.rs",
                    "#[doc(inline)]\npub use teksilo_widgets_controls::button;\npub use button::Button;\n",
                )],
            ),
            fake_crate(
                root,
                "teksilo-widgets-controls",
                &[
                    ("lib.rs", "pub mod button;\n"),
                    (
                        "button.rs",
                        "//! A push button.\n\n/// A button.\npub struct Button;\n\nimpl Widget for Button {}\n",
                    ),
                ],
            ),
        ]
    }

    fn assert_facade_answer(python: &Path, tool: &Path, stage: &Path) {
        let output = Command::new(python)
            .arg(tool)
            .arg("Button")
            .current_dir(stage)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        // Found in the member, imported through the facade.
        assert!(
            text.contains("crates/teksilo-widgets-controls/src/button.rs"),
            "{text}"
        );
        assert!(text.contains("use teksilo_widgets::Button;"), "{text}");
        assert!(!text.contains("teksilo_widgets_controls::"), "{text}");
    }

    #[test]
    fn a_facade_and_its_member_crates_answer_as_one_crate() {
        let Some(python) = find_python() else {
            return;
        };
        let src = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir().unwrap();
        let tool = stage_monorepo(
            stage.path(),
            &resolution_of(facade_with_a_member(src.path())),
        )
        .unwrap();
        assert_facade_answer(&python, &tool, stage.path());

        // The copy fallback stages `src/` only, with no manifest: the members
        // are still found, from the facade's source.
        let copied = tempfile::tempdir().unwrap();
        let tool = copied.path().join("tools").join("extract_widget_api.py");
        std::fs::create_dir_all(tool.parent().unwrap()).unwrap();
        std::fs::write(&tool, EMBEDDED_EXTRACTOR).unwrap();
        for c in facade_with_a_member(src.path()) {
            copy_tree(
                &c.src(),
                &copied.path().join("crates").join(&c.name).join("src"),
            )
            .unwrap();
        }
        assert_facade_answer(&python, &tool, copied.path());
    }

    /// A consumer names `teksilo` only; `teksilo-widgets-base` is reached
    /// through `teksilo-widgets`, two dependencies down, past a crate that is
    /// not teksilo's. It must still be resolved and staged, or a lookup of a
    /// type it defines finds nothing although the facade re-exports it.
    #[test]
    fn a_member_crate_reached_only_through_the_facade_is_staged() {
        let src = tempfile::tempdir().unwrap();
        let umbrella = fake_crate(
            src.path(),
            "teksilo",
            &[("lib.rs", "pub use teksilo_widgets as widgets;\n")],
        );
        let facade = fake_crate(
            src.path(),
            "teksilo-widgets",
            &[(
                "lib.rs",
                "#[doc(inline)]\npub use teksilo_widgets_base::card;\npub use card::Card;\n",
            )],
        );
        let base = fake_crate(
            src.path(),
            "teksilo-widgets-base",
            &[
                ("lib.rs", "pub mod card;\n"),
                (
                    "card.rs",
                    "//! A card.\n\n/// A surface with a header.\npub struct Card;\n\nimpl Widget for Card {}\n",
                ),
            ],
        );
        let package = |id: &str, c: &ResolvedCrate| {
            serde_json::json!({
                "id": id, "name": c.name, "version": c.version,
                "manifest_path": c.dir.join("Cargo.toml"),
            })
        };
        let meta = serde_json::json!({
            "packages": [
                {"id": "app", "name": "app", "version": "0.1.0", "manifest_path": "/app/Cargo.toml"},
                package("umbrella", &umbrella),
                package("facade", &facade),
                {"id": "log", "name": "log", "version": "0.4.0", "manifest_path": "/reg/log/Cargo.toml"},
                package("base", &base),
            ],
            "workspace_members": ["app"],
            "resolve": {"root": "app", "nodes": [
                {"id": "app", "dependencies": ["umbrella"]},
                {"id": "umbrella", "dependencies": ["facade"]},
                {"id": "facade", "dependencies": ["log"]},
                {"id": "log", "dependencies": ["base"]},
                {"id": "base", "dependencies": []},
            ]},
        });
        let resolution = resolve::resolution_from_metadata(&meta).unwrap();
        assert!(
            resolution.get("teksilo-widgets-base").is_some(),
            "{:?}",
            resolution.crates.keys().collect::<Vec<_>>()
        );
        let stage = tempfile::tempdir().unwrap();
        let tool = stage_monorepo(stage.path(), &resolution).unwrap();
        assert!(
            stage
                .path()
                .join("crates/teksilo-widgets-base/src/card.rs")
                .is_file()
        );

        let Some(python) = find_python() else {
            return;
        };
        let output = Command::new(&python)
            .arg(&tool)
            .arg("Card")
            .current_dir(stage.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            text.contains("crates/teksilo-widgets-base/src/card.rs"),
            "{text}"
        );
        // Through the umbrella the app names, never through the member.
        assert!(text.contains("use teksilo::widgets::Card;"), "{text}");
        assert!(!text.contains("teksilo_widgets_base::"), "{text}");
    }

    /// This checkout's own widget crates, staged as a consumer's lock
    /// resolves them: a base widget, a widget of another member crate and a
    /// recipe style are each found in the member that defines it and imported
    /// through the facade, as the published crates will answer.
    #[test]
    fn the_checkouts_member_crates_answer_through_the_facade() {
        let Some(python) = find_python() else {
            return;
        };
        let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut resolved = vec![];
        for entry in std::fs::read_dir(crates_dir).unwrap() {
            let dir = entry.unwrap().path();
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            let library = name == "teksilo-widgets"
                || (name.starts_with("teksilo-widgets-")
                    && name != "teksilo-widgets-previewer"
                    && name != "teksilo-widgets-testkit");
            if library {
                resolved.push(ResolvedCrate {
                    name,
                    version: guard::TOOL_VERSION.into(),
                    dir,
                });
            }
        }
        assert_eq!(resolved.len(), 10, "the facade and its nine members");
        let stage = tempfile::tempdir().unwrap();
        let tool = stage_monorepo(stage.path(), &resolution_of(resolved)).unwrap();
        for (name, member_file, import) in [
            (
                "Card",
                "crates/teksilo-widgets-base/src/card.rs",
                "use teksilo_widgets::Card;",
            ),
            (
                "Splitter",
                "crates/teksilo-widgets-containers/src/splitter.rs",
                "use teksilo_widgets::Splitter;",
            ),
            (
                "RecipeButtonStyle",
                "crates/teksilo-widgets-controls/src/styles/recipe_button_style.rs",
                "use teksilo_widgets::styles::RecipeButtonStyle;",
            ),
        ] {
            let output = Command::new(&python)
                .arg(&tool)
                .arg(name)
                .current_dir(stage.path())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(text.contains(member_file), "{name}: {text}");
            assert!(text.contains(import), "{name}: {text}");
            // An import a reader copies never names a member crate.
            for line in text.lines().filter(|l| l.contains("Import:")) {
                assert!(!line.contains("teksilo_widgets_"), "{name}: {line}");
            }
        }
    }

    #[test]
    fn a_crate_with_no_source_on_disk_is_skipped_not_fatal() {
        let stage = tempfile::tempdir().unwrap();
        let ghost = ResolvedCrate {
            name: "teksilo-ghost".into(),
            version: "0.12.1".into(),
            dir: PathBuf::from("/nonexistent/teksilo-ghost"),
        };
        stage_monorepo(stage.path(), &resolution_of(vec![ghost])).unwrap();
        assert!(!stage.path().join("crates/teksilo-ghost").exists());
    }

    #[test]
    fn the_copy_fallback_reproduces_the_source_tree() {
        // The Windows-without-Developer-Mode path, exercised everywhere.
        let src = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        let c = fake_crate(
            src.path(),
            "teksilo-widgets",
            &[
                ("lib.rs", "pub struct Button;"),
                ("primitives/stack.rs", "pub struct HStack;"),
            ],
        );
        copy_tree(&c.src(), &dest.path().join("src")).unwrap();
        assert!(dest.path().join("src/lib.rs").is_file());
        assert!(dest.path().join("src/primitives/stack.rs").is_file());
    }

    #[test]
    fn the_embedded_extractor_is_the_real_tool() {
        assert!(EMBEDDED_EXTRACTOR.contains("CRATE_SPECS"));
        assert!(EMBEDDED_EXTRACTOR.contains("SPDX-License-Identifier"));
        assert!(
            EMBEDDED_EXTRACTOR.len() > 50_000,
            "suspiciously small extractor"
        );
    }

    #[test]
    fn python3_is_discoverable_in_this_environment() {
        // Not a property of the code so much as a precondition for the tool to
        // work at all; worth failing loudly in CI if it stops holding.
        assert!(find_python().is_some(), "no python3 on PATH");
    }
}
