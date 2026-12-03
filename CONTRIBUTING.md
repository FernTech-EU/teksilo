<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Contributing to Teksilo

Thank you for your interest in contributing to Teksilo! This document provides guidelines and information for contributors.

## Code of Conduct

Please be respectful and constructive in all interactions. We aim to maintain a welcoming environment for everyone.

## Authorship and review

Teksilo is built under the following seven rules. They apply to your contributions too.

1. Direct human communication is written by humans. PR messages, issues, posts, replies: no AI drafting, no AI polish. Common decency.

2. Documentation may be drafted by AI; every line is reviewed by a human. API examples must compile against the current API. Claims are checked, not skimmed.

3. Code, including tests, may be written by AI; every line is reviewed by a human. "Reviewed" means the reviewer understands the change well enough to defend it without the AI in the room. Vibe coding is forbidden. Plausible-looking code is not reviewed code.

4. Architecture and public API are human. AI implements within them; it does not design them. The load-bearing surface is specified by a human: the `Widget` trait, `Signal`/`Prop`, the event model, anything downstream apps depend on.

5. Authors and reviewers, both human, are the voluntary bottleneck. Final responsibility rests with them, not the AI. They may use any tool to help, AI included; what is missed lands on them regardless. They take their time; high-speed AI output is not a reason for high-speed work.

6. The human who signs the work owns it, AI or not. Provenance is not disclosed in commits or PR text.

7. No AI has ever been condemned by judges. Only humans and companies have. Stay sharp.

## How to Contribute

### Reporting Issues

- Check existing issues before creating a new one
- Provide a clear description of the problem
- Include steps to reproduce, expected behavior, and actual behavior
- Mention your environment (OS, Rust version, etc.)

### Suggesting Features

- Open an issue describing the feature and its use case
- Explain why this would be valuable for Teksilo users
- Be open to discussion about alternative approaches

### Submitting Code

1. Fork the repository
2. Create a feature branch from `main`
3. Make your changes
4. Ensure your code follows the project's style
5. Test your changes
6. Submit a pull request

### Where widget code goes

`teksilo-widgets` is a facade: it re-exports the widgets of nine member crates
(`teksilo-widgets-base`, `-text`, `-editors`, `-controls`, `-fields`,
`-pickers`, `-collections`, `-containers`, `-dialogs`) at the paths
applications use, and defines none itself. A new widget goes into the member
crate whose widgets it resembles, and the lowest one whose dependencies cover
what it uses; a member never depends on a crate above it. Its messages go into
that crate's `locales/`, its tests into that crate, and its public module into
the facade's `lib.rs` as `#[doc(inline)] pub use`. Run a widget's tests with
`cargo test -p teksilo-widgets-<crate>`. An internal item another widget crate
needs becomes `#[doc(hidden)] pub` with a `// Used by` comment, never plain
`pub`. The details are in `.claude/CLAUDE.md`, Coding Conventions, "Widget
crates".

### Running the GPU tests

GPU tests need an adapter and return early without one. CI runs them on
lavapipe, Mesa's Vulkan rasteriser on the CPU, and fails one that cannot open
it: the tests that call `test_support::require_test_renderer`, and the
automation screenshot tests, which check `test_support::adapter_required`.
To run them the same way on a machine with a GPU (Debian and Ubuntu ship
lavapipe in `mesa-vulkan-drivers`; the manifest's name may carry an
architecture suffix):

```bash
VK_DRIVER_FILES=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json) \
WGPU_BACKEND=vulkan \
TEKSILO_TEST_REQUIRE_ADAPTER=lavapipe \
  cargo test -p teksilo-render
```

`WGPU_BACKEND=vulkan` keeps the tests off GL, which would otherwise win on
a machine with a GPU. `TEKSILO_TEST_REQUIRE_ADAPTER` takes `lavapipe` or
`any`; when the adapter does not match, the test fails and names the adapter
it found.

### Running the loom models

The off-thread wake protocols are checked with [loom](https://docs.rs/loom),
which runs every interleaving of a small model of them. Their atomics and locks
come from `teksilo_canvas::sync`, which is the standard library's in an
ordinary build and loom's under the `teksilo_loom` cfg:

```bash
RUSTFLAGS="--cfg teksilo_loom" CARGO_TARGET_DIR=target/loom \
  cargo clippy --lib --tests -p teksilo-canvas -p teksilo-platform -p teksilo-core \
    -p teksilo-terminal -- -D warnings -A deprecated
RUSTFLAGS="--cfg teksilo_loom" LOOM_MAX_PREEMPTIONS=3 \
CARGO_PROFILE_TEST_OPT_LEVEL=3 CARGO_TARGET_DIR=target/loom \
  cargo test --lib -p teksilo-canvas -p teksilo-platform -p teksilo-core \
    -p teksilo-terminal loom_
```

The packages are those the CI job "Concurrency models (loom)" lists; the
first command lints the code only that cfg compiles, which the ordinary
Clippy run never sees.

Keep the `loom_` filter: under the cfg, the facade's types panic outside a
model, so every other test would fail. The cfg is `teksilo_loom`, never a bare
`loom`, which other crates in the lockfile react to. A separate
`CARGO_TARGET_DIR` keeps the loom build from invalidating the ordinary one.

## Versions and releases

Every crate of the workspace carries the same version, and a release publishes
all of them (`release.toml`, `shared-version = true`). That is deliberate: the
crates share types (`Signal`, `Theme`, `Widget`), so an application must never
resolve two versions of `teksilo-core` in one build, and one version for all
makes that impossible. A crate whose code did not change is therefore released
again with the others.

Which number moves is decided by the public API, not by the size of the change:

- **Patch** (`0.30.3` to `0.30.4`): fixes and additions. Everything that
  compiled against the previous release still compiles. A new widget, a new
  builder method or a new feature flag is a patch.
- **Minor** (`0.30.3` to `0.31.0`): a breaking change in any published crate.
  Before 1.0 cargo treats the minor number as the breaking one, so a
  requirement `teksilo = "0.30"` never picks up `0.31.0`, and every application
  has to edit its requirement to follow. Keep these for changes that need it,
  and group them.

Breaking means that code written against the public API may stop compiling or
change meaning: an item removed or renamed, a parameter or return type changed,
a trait given a required method, a variant added to an enum that is not
`#[non_exhaustive]`, a field added to a struct that callers can build with a
literal. An item marked `#[doc(hidden)]` is not public API.

CI's `semver` job compares the public API with the last release on crates.io
(`cargo semver-checks`). Between releases a breaking change is reported as a
notice that says the next release must be a minor. On a release tag the same
finding fails the job, so a breaking change cannot be published as a patch.
Locally:

```bash
cargo install cargo-semver-checks --locked
tools/semver-check.sh                    # every published crate, about half an hour
tools/semver-check.sh -p teksilo-core    # one crate
```

A published crate that makes no stability promise opts out of the check in its
own manifest, and `tools/semver-check.sh` skips it with a note:

```toml
[package.metadata.teksilo]
semver-check = false
```

`teksilo-widgets-testkit` is the one such crate: the test helpers of the widget
crates, published only so that their packaged unit tests build.

### A release that adds crates

The Release workflow publishes with trusted publishing, which can only
publish a crate that already exists on crates.io. A release that adds crate
names (the first release with the `teksilo-widgets-*` crates adds ten) is
therefore published from a maintainer's machine with an API token, before the
tag is pushed:

```bash
# on main, gates green: bump, run the release hook, commit and tag, locally only
RUSTC_WRAPPER= cargo release <version> --workspace --execute --no-push
python3 tools/publish_crates.py --plan   # every crate at <version>; the new ones "would publish"
python3 tools/publish_crates.py          # needs `cargo login` with a token that may publish new crates
git push origin main v<version>          # the workflow finds every crate published and cuts the GitHub release
```

The script publishes every crate at `<version>` in dependency order, the
existing ones too, because a new crate depends on them at that version; it
sleeps through crates.io's limit on new names and resumes where it stopped.
It refuses to run on a commit whose version is already tagged elsewhere, so a
new crate cannot go out under the previous release's number. Then, on
crates.io, add the repository's trusted publisher to each new crate, so the
next release publishes it from the workflow.

`cargo semver-checks` does not follow a re-export from another crate: against
a release in which `teksilo-widgets` still defined its widgets, it reports
every item of the facade's member crates as removed, although no path changed.
On a patch tag the semver job can count these as breaking and fail, and the
GitHub release waits on it: release the first split as a minor.

## Developer Certificate of Origin

This project uses the [Developer Certificate of Origin (DCO)](DCO.md).

By contributing to this repository, you agree to the DCO. You **must sign off your commits** to indicate your agreement:

```bash
git commit -s -m "Your commit message"
```

This adds a `Signed-off-by: Your Name <your.email@example.com>` line to your commit, certifying that you wrote or have the right to submit the code under the project's license (MPL-2.0).

### Signing off without typing `-s`

No Git configuration adds the trailer to `git commit`: `format.signOff` applies
to `git format-patch` only, and there is no `commit.signOff`. Two things do
work.

An alias, which you still have to remember to reach for:

```bash
git config --global alias.cs "commit -s"
```

Or a `prepare-commit-msg` hook, which covers every commit you make in this
repository, `git commit --amend` included, and adds nothing when the trailer is
already there:

```bash
cat > .git/hooks/prepare-commit-msg <<'EOF'
#!/bin/sh
git interpret-trailers --if-exists doNothing --trailer \
    "Signed-off-by: $(git config user.name) <$(git config user.email)>" \
    --in-place "$1"
EOF
chmod +x .git/hooks/prepare-commit-msg
```

The hook signs off as whoever `user.name` and `user.email` resolve to, so if
this repository should use an identity other than your global one, set it
before you commit:

```bash
git config user.name "Your Name"
git config user.email "your.email@example.com"
```

Hooks are local to your clone and are not version-controlled, so each clone
needs this once.

### What if I forgot to sign off?

You can amend your last commit:

```bash
git commit --amend -s
```

For multiple commits, you may need to rebase:

```bash
git rebase --signoff HEAD~N
```

(Replace `N` with the number of commits to sign off)

## License

By contributing to Teksilo, you agree that your contributions will be licensed under the [Mozilla Public License 2.0](LICENSE).

## Questions?

If you have questions about contributing, feel free to open an issue for discussion.
