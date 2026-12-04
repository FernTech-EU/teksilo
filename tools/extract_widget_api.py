#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

"""
Extract public API and inline documentation from a Teksilo crate's source files.

Every crate under `crates/` with a meaningful public Rust API is queryable
through this tool, selected with `--crate` (default `widgets`) and listed in
`CRATE_SPECS`. Each entry carries a `catalog: bool` that splits the table into
two tiers:

  * `catalog=True` — the crate ALSO gets a generated mdBook catalog (one
    Markdown page per public type, plus an index), written by `--md-dir` /
    `--catalog-all` under `docs/<md_subdir>/`. Exactly four crates are
    cataloged:

        widgets   teksilo-widgets   -> docs/widgets/           "Widget Catalog"
        data      teksilo-data      -> docs/data-collections/  "Data Collections"
        settings  teksilo-settings  -> docs/settings/          "Settings"
        scene     teksilo-scene     -> docs/scene/             "Scene"

    `--catalog-all` iterates ONLY these four, so `docs/` output stays
    byte-identical no matter how many more crates join the table below;
    `--md-dir` against a `catalog=False` crate refuses outright rather than
    silently writing pages nobody wired into the book.

  * `catalog=False` — every other entry (the framework core, tokens, canvas,
    the sibling theme presets, i18n, telemetry, the analytics adapters, the
    teksu! tooling, …). Fully queryable — `--crate <key>`, `--list`, `--all`,
    and a plain `<Name>` lookup all behave exactly like a cataloged crate —
    it just has no mdBook pages yet. Flipping the flag is the only step a
    later change needs to give one of these its own catalog.

Only `widgets` gets the widget-specific behaviour (the impl-Widget entry filter
and the `widgets-overview.md` categories); every other crate surfaces its
re-exported public types and groups by directory.

A hand-maintained `UMBRELLA_REEXPORTS` table additionally lets a bare `<Name>`
lookup that isn't in the active `--crate` fall through to the crate that
actually owns it, when that name is reachable through `teksilo::prelude::*`
(e.g. `Theme` lives in teksilo-core, not the default `widgets` crate, but
`teksilo::prelude::Theme` is how an app actually sees it).

Walks the selected crate's `src/` recursively (top-level files plus submodule
directories like `notification/`, `tab_widget/`, `primitives/`, `animations/`),
and the `src/` of every member crate when the crate is a facade over crates
split out of it (`_member_crates`), looks up the file for each requested name,
and emits:

  - The file's `//!` module header doc
  - Every `pub struct` / `pub enum` / `pub type` / `pub const` with its `///` doc
  - Every `pub fn` inside inherent `impl Foo { ... }` blocks with its `///` doc
  - Enum variants with their own `///` docs

Trait impls like `impl Widget for Foo` are skipped — they are internal plumbing,
not part of the widget's builder API.

`--list` shows only the widget(s) per file, not every exported type. A genuine
widget is a pub type that both `impl Widget` and is re-exported from the crate
root (`lib.rs`). Config enums (e.g. `IconLocation`) and internal helpers (e.g.
`HeaderCell`) are therefore filtered out of the listing — but every type remains
addressable by name (`extract_widget_api.py IconLocation` still works). The
flat, one-widget-per-file dirs (top-level, `primitives/`, `animations/`) keep a
lenient fallback so no conventional module is ever hidden.

Usage:
    python tools/extract_widget_api.py Button HStack
    python tools/extract_widget_api.py --all
    python tools/extract_widget_api.py --list
    python tools/extract_widget_api.py Button --format json
    python tools/extract_widget_api.py Button -o out.md
    python tools/extract_widget_api.py --crate scene --list
    python tools/extract_widget_api.py --crate core Theme      # queryable, not cataloged
    python tools/extract_widget_api.py --md-dir docs/widgets   # one crate
    python tools/extract_widget_api.py --catalog-all --api-dir target/doc

`--md-dir DIR` regenerates the active crate's mdBook catalog: one Markdown page
per type (deep-linking to its rustdoc module page), a grouped `index.md`, and an
in-place patch of that crate's `<!-- BEGIN/END GENERATED <DIR> -->` region of
`docs/SUMMARY.md`. Refused when the active crate has `catalog=False`.
`--catalog-all` does the same for all four `catalog=True` crates, each into its
own default directory, and ignores every `catalog=False` entry. This is what
the docs workflow runs.

The generated pages ARE committed, unlike `book/` — see the note in
`.gitignore` — so the book builds with its sidebar and pictures on any
checkout. Regenerate and commit them when a documented item changes.

Two things depend on artifacts this script does not produce:

  * `--api-dir DIR` (the built rustdoc tree, e.g. `target/doc`) makes each
    page's API link fall back to the nearest module that actually has a page,
    so a private or cfg-gated module does not 404. Run `cargo doc` first, or
    the deep links are emitted unverified.
  * A page opens with `![... preview](img/<slug>.png)` only if that file
    exists. The images come from
    `cargo run -p teksilo-widgets-previewer -- --export-docs`, which needs a
    GPU adapter and so is not part of CI; a missing image degrades to a page
    without a picture. A denser pass of the same command
    (`--density=touch`) writes `img/<slug>-touch.png` beside it, and the
    page then also carries a "Density" section showing it. The suffix table
    is `DENSITY_IMAGE_SUFFIXES` below, mirroring
    `teksilo_preview::PreviewPass::image_suffix` on the Rust side.

Each page's API deep link is emitted as the crate's **docs.rs** URL, because
the pages are committed and have to resolve for someone reading the Markdown on
GitHub, where no rustdoc tree exists. `tools/fix_book_links.py` rewrites those
back to the book-relative `../api/...` at build time, so the rendered site links
into its own rustdoc tree instead of leaving for docs.rs. `--api-base ../api`
skips the round trip and emits the book form directly.

The site's `/api/` tree is assembled by the workflow with
`cp -r target/doc book/api`. A bare local `mdbook build` does not do that, so
copy it yourself if you want those links live in a local preview.
"""

from __future__ import annotations

import argparse
import dataclasses
import difflib
import json
import re
import sys
import os
from dataclasses import dataclass, field
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parent


@dataclass(frozen=True)
class CrateSpec:
    """A crate this tool can extract public API from.

    `is_widget` selects the widget-specific behaviour (impl-Widget entry filter +
    widgets-overview.md categories); other crates surface their re-exported public
    types and group by directory.

    `catalog` gates mdBook catalog generation ONLY (`--md-dir` / `--catalog-all`).
    It has no bearing on `--crate` / `--list` / `--all` / a positional `<Name>`
    lookup, which work identically for every entry regardless of this flag —
    see the module docstring's two-tier explanation.
    """

    crate: str  # cargo package name, e.g. "teksilo-widgets"
    rustdoc: str  # rustdoc crate dir, e.g. "teksilo_widgets"
    md_subdir: str  # output dir under docs/, e.g. "widgets"
    title: str  # SUMMARY part / index title, e.g. "Widget Catalog"
    group: str  # top-level group label in the index for non-widget crates
    is_widget: bool
    catalog: bool  # True: also gets a committed mdBook catalog under docs/<md_subdir>/

    @property
    def src(self) -> Path:
        return REPO_ROOT / "crates" / self.crate / "src"

    @property
    def srcs(self) -> "tuple[Path, ...]":
        """Every source root this entry reads: its own `src/` first, then the
        `src/` of each member crate it is a facade for (`_member_crates`).
        A crate that is no facade has the one root `src`."""
        return (self.src, *(src for _pkg, src in _member_crates(self.crate)))

    @property
    def docs_rs(self) -> str:
        """Base for this crate's published rustdoc.

        The catalog pages are committed, so their API deep link has to resolve
        for someone reading the Markdown on GitHub, where no rustdoc tree
        exists. `fix_book_links.py` points it back at the book's own `/api/`
        tree at build time, so the rendered site links locally.
        """
        return f"https://docs.rs/{self.crate}/latest"

    @property
    def marker_begin(self) -> str:
        return f"<!-- BEGIN GENERATED {self.md_subdir.upper()} -->"

    @property
    def marker_end(self) -> str:
        return f"<!-- END GENERATED {self.md_subdir.upper()} -->"


# Crates under crates/ deliberately left OUT of CRATE_SPECS below. This tool
# parses inherent impls and top-level pub items out of a library's src/ tree,
# so a crate whose public surface is a binary or a proc-macro yields nothing
# useful. Each exclusion here was verified against the crate's own Cargo.toml
# (`[[bin]]` / `proc-macro = true` / `publish = false`), not guessed from its
# name.
#
# Binaries — `[[bin]]` in Cargo.toml and no src/lib.rs, so there is no library
# API to walk:
#   cargo-teksilo, cargo-teksilo-fmt, cargo-teksilo-telemetry-lint,
#   teksilo-automation-mcp, teksilo-fmt-lsp, teksilo-widgets-previewer
#
# Proc-macro crates — `[lib]` / `proc-macro = true` in Cargo.toml. Their public
# surface is macro-invocation syntax (documented in prose elsewhere), not
# struct/enum/fn declarations this tool's regexes target:
#   teksilo-i18n-macros, teksilo-macros, teksilo-telemetry-codegen
#   teksilo-resources — despite its name suggesting a plain library, its
#   Cargo.toml declares `[lib]\nproc-macro = true` (it is the `res!` macro
#   crate); verified, not assumed from the name.
#
# Internal build-time gates — `publish = false`, and each Cargo.toml says
# outright it exists only to fail this workspace's own build (drift guards /
# fixture lists), so there is no public surface meant for a downstream reader:
#   teksilo-teksu-guard, teksilo-target-conformance
#
# Architectural limitation, verified per-crate — `SKIP_FILES` (below) treats
# every crate's src/lib.rs as a pure aggregator (mod declarations + `pub use`
# re-exports) and never scans it for locally-defined pub items; that rule is
# applied uniformly, including to the four cataloged crates. teksilo-tokio and
# teksilo-async-std define their ENTIRE public surface (`TokioHandle`,
# `TeksiloAppBuilderTokioExt`, `TeksiloAppBuilderAsyncStdExt`) directly inside
# lib.rs, and neither has any other .rs file in src/ — so for these two
# specifically, nothing is left to discover:
#   teksilo-async-std, teksilo-tokio
#
# Explicitly out of scope for this step — another agent is creating it
# concurrently and it is pure data, not a documentable API surface:
#   teksilo-corpus
CRATE_SPECS: dict[str, CrateSpec] = {
    # --- Cataloged (catalog=True): also get committed mdBook pages under
    #     docs/<md_subdir>/ via --md-dir / --catalog-all. Unchanged from
    #     before this table grew — --catalog-all only ever visits these four.
    "widgets": CrateSpec("teksilo-widgets", "teksilo_widgets", "widgets", "Widget Catalog", "Widgets", True, True),
    "data": CrateSpec("teksilo-data", "teksilo_data", "data-collections", "Data Collections", "Models", False, True),
    "settings": CrateSpec("teksilo-settings", "teksilo_settings", "settings", "Settings", "Stores & services", False, True),
    "scene": CrateSpec("teksilo-scene", "teksilo_scene", "scene", "Scene", "Scene", False, True),

    # --- Queryable only (catalog=False): --crate / --list / --all / <Name> all
    #     work; --md-dir refuses (see main()). title/md_subdir/group below are
    #     placeholders — correct if a later step flips catalog=True, unused
    #     until then.

    # Framework core & foundational layers
    "core": CrateSpec("teksilo-core", "teksilo_core", "core", "Core Framework", "Framework", False, False),
    "tokens": CrateSpec("teksilo-tokens", "teksilo_tokens", "tokens", "Design Tokens", "Tokens", False, False),
    "canvas": CrateSpec("teksilo-canvas", "teksilo_canvas", "canvas", "Canvas API", "Canvas", False, False),
    "render": CrateSpec("teksilo-render", "teksilo_render", "render", "Renderer", "Rendering", False, False),
    "platform": CrateSpec("teksilo-platform", "teksilo_platform", "platform", "Platform Integration", "Platform", False, False),
    "app": CrateSpec("teksilo-app", "teksilo_app", "app", "App Runtime", "App", False, False),
    "text": CrateSpec("teksilo-text", "teksilo_text", "text", "Text Backend", "Text", False, False),

    # Feature crates built on the core
    "charts": CrateSpec("teksilo-charts", "teksilo_charts", "charts", "Charts", "Charts", False, False),
    "i18n": CrateSpec("teksilo-i18n", "teksilo_i18n", "i18n", "Internationalization", "I18n", False, False),
    "telemetry": CrateSpec("teksilo-telemetry", "teksilo_telemetry", "telemetry", "Telemetry", "Telemetry", False, False),
    "automation": CrateSpec("teksilo-automation", "teksilo_automation", "automation", "Automation Toolkit", "Automation", False, False),
    "webview": CrateSpec("teksilo-webview", "teksilo_webview", "webview", "WebView", "WebView", False, False),
    "terminal": CrateSpec("teksilo-terminal", "teksilo_terminal", "terminal", "Terminal", "Terminal", False, False),
    "inspector": CrateSpec("teksilo-inspector", "teksilo_inspector", "inspector", "Inspector", "Tooling", False, False),
    "async": CrateSpec("teksilo-async", "teksilo_async", "async", "Async Executor", "Async", False, False),

    # Analytics adapters (teksilo-telemetry consumers)
    "analytics-native": CrateSpec("teksilo-analytics-native", "teksilo_analytics_native", "analytics-native", "Analytics: Native", "Analytics", False, False),
    "analytics-otlp": CrateSpec("teksilo-analytics-otlp", "teksilo_analytics_otlp", "analytics-otlp", "Analytics: OTLP", "Analytics", False, False),
    "analytics-plausible": CrateSpec("teksilo-analytics-plausible", "teksilo_analytics_plausible", "analytics-plausible", "Analytics: Plausible", "Analytics", False, False),

    # Sibling design-language presets (tokens + Tier-3 chrome)
    "theme-fluent": CrateSpec("teksilo-theme-fluent", "teksilo_theme_fluent", "theme-fluent", "Fluent Theme", "Themes", False, False),
    "theme-macos": CrateSpec("teksilo-theme-macos", "teksilo_theme_macos", "theme-macos", "macOS Theme", "Themes", False, False),
    "theme-material3": CrateSpec("teksilo-theme-material3", "teksilo_theme_material3", "theme-material3", "Material 3 Theme", "Themes", False, False),
    "theme-kde": CrateSpec("teksilo-theme-kde", "teksilo_theme_kde", "theme-kde", "KDE Plasma Theme", "Themes", False, False),
    # The KDE colour-scheme model the KDE preset and the platform reader share
    # (`teksilo-theme-kde` re-exports it as `scheme`).
    "kde-scheme": CrateSpec("teksilo-kde-scheme", "teksilo_kde_scheme", "kde-scheme", "KDE Colour Schemes", "Themes", False, False),

    # Storybook-equivalent previewer: trait/registry crate + reusable GUI library
    "preview": CrateSpec("teksilo-preview", "teksilo_preview", "preview", "Widget Previewer Core", "Preview", False, False),
    "preview-ui": CrateSpec("teksilo-preview-ui", "teksilo_preview_ui", "preview-ui", "Previewer UI", "Preview", False, False),

    # teksu! DSL tooling shared by the proc macro and the formatter
    "fmt": CrateSpec("teksilo-fmt", "teksilo_fmt", "fmt", "teksu! Formatter", "Tooling", False, False),
    "parse": CrateSpec("teksilo-parse", "teksilo_parse", "parse", "teksu! Parser", "Tooling", False, False),

    # The umbrella crate's OWN files (its toast/webview/KDE install-hook extension
    # traits — automation_install.rs only re-exports teksilo-app's, so it does
    # not add anything new here) — distinct from the crates it merely
    # re-exports, each of which already has its own entry above.
    "teksilo": CrateSpec("teksilo", "teksilo", "umbrella", "Umbrella Crate", "Umbrella", False, False),

    # --- The two external siblings.
    #
    # Not teksilo crates and not in this workspace: `text-document` and
    # `text-typeset` are ordinary crates.io dependencies, maintained alongside
    # Teksilo and released on their own cadence. They are here because the
    # question this tool answers is "what can the app I am writing reach?", and
    # the answer includes them: `teksilo-text` re-exports `text_document`
    # wholesale (so a consumer writes `teksilo::text_document::TextDocument`)
    # plus ~20 `text_typeset` types by name (`CursorAffinity`, `HitTestResult`,
    # `RenderFrame`, `FontFaceId`, …). Before these entries, `symbol
    # TextDocument` answered "unknown type … Did you mean textwidget?" about a
    # type that is public, documented and load-bearing for every text surface
    # in the framework — the confidently-wrong answer this tool exists to stop.
    #
    # `src` resolves to `crates/<name>/src`, which does NOT exist in a
    # framework checkout — these two live outside it. That is not a problem to
    # fix but the normal case: `cargo teksilo symbol` stages the consumer's
    # *resolved* sources into exactly that layout, so the entries are live
    # where the question gets asked and inert (via `MissingCrateSource`) where
    # it does not. `--list` / `--all` / the corpus build skip them in-repo for
    # the same reason.
    "text-document": CrateSpec("text-document", "text_document", "text-document", "Rich Text Document", "Text", False, False),
    "text-typeset": CrateSpec("text-typeset", "text_typeset", "text-typeset", "Typesetter", "Text", False, False),
}

# ----------------------------------------------------------------------------
# Facades and their member crates
# ----------------------------------------------------------------------------
#
# A crate can be a facade over crates split out of it: `teksilo-widgets`
# re-exports whole modules of `teksilo-widgets-base`, `-controls`, ... with
# `#[doc(inline)] pub use teksilo_widgets_controls::button;`, and the modules
# keep the names they had in it. For a reader nothing moved: the page of
# `Button` is still `button`, its import paths still start at the facade (or
# the umbrella), and its rustdoc page is still `teksilo_widgets/button/`,
# since the facade inlines every module. So an entry reads its member crates'
# sources as if they were its own, and only the source path (the JSON `file`
# field, the `Source:` line of a lookup) says which crate a file is in.
#
# Members are found from the facade's source alone, never from a manifest: a
# `cargo teksilo symbol` stage on Windows without symlinks copies `src/` only.
# A member is a crate whose name extends the facade's (`teksilo-widgets-*`),
# whose library root the facade's `lib.rs` names in a `pub use`, whose source
# is on disk at `crates/<name>/src`, and which has no entry of its own here.
# That leaves out what shares the prefix without being part of the API: the
# previewer binary (no `lib.rs`) and the test kit (a dev-dependency, never
# re-exported). The umbrella `teksilo` is no facade in this sense: every
# crate's name extends its own, and the crates it re-exports are peers with
# entries of their own. A published version from before the split names no
# member, so its single crate reads exactly as before.
_PUB_USE_ROOT_RE = re.compile(r"\bpub\s+use\s+(?:::)?([a-z_][a-z0-9_]*)\s*::")
_MEMBER_CACHE: "dict[str, tuple[tuple[str, Path], ...]]" = {}


def _member_crates(crate: str) -> "tuple[tuple[str, Path], ...]":
    """(package name, `src/`) of each member crate of the facade `crate`,
    sorted by name; empty for a crate that is no facade."""
    if crate in _MEMBER_CACHE:
        return _MEMBER_CACHE[crate]
    found: dict[str, Path] = {}
    if crate != "teksilo":
        ident = crate.replace("-", "_")
        own = {spec.crate for spec in CRATE_SPECS.values()}
        lib = REPO_ROOT / "crates" / crate / "src" / "lib.rs"
        try:
            text = "\n".join(preprocess(lib.read_text(encoding="utf-8").splitlines()))
        except OSError:
            text = ""
        for m in _PUB_USE_ROOT_RE.finditer(text):
            dep = m.group(1)
            if not dep.startswith(ident + "_"):
                continue
            package = dep.replace("_", "-")
            src = REPO_ROOT / "crates" / package / "src"
            if package not in own and (src / "lib.rs").is_file():
                found[package] = src
    result = tuple(sorted(found.items()))
    _MEMBER_CACHE[crate] = result
    return result


def _spec_roots(spec: CrateSpec) -> "list[tuple[str, Path]]":
    """(package name, `src/`) of every crate an entry reads, itself first."""
    return [(spec.crate, spec.src), *_member_crates(spec.crate)]


# The active crate, set by `main()` from `--crate` (default: widgets).
SPEC: CrateSpec = CRATE_SPECS["widgets"]


def _src_root(fp: Path) -> Path:
    """The source root of the active entry (its own or a member's) that
    holds `fp`; its own `src` when none does."""
    for root in SPEC.srcs:
        try:
            fp.relative_to(root)
            return root
        except ValueError:
            continue
    return SPEC.src


def _rel_src(fp: Path) -> Path:
    """`fp` relative to the source root that holds it: its path inside its own
    crate. A module the facade re-exports under another path has its facade
    path from `_module_parts`."""
    return fp.relative_to(_src_root(fp))

# Back-compat aliases for the widget crate (used by widget-only helpers).
WIDGETS_SRC = CRATE_SPECS["widgets"].src
PRIMITIVES_DIR = WIDGETS_SRC / "primitives"
ANIMATIONS_DIR = WIDGETS_SRC / "animations"

# Aggregator files we never treat as a catalog entry.
SKIP_FILES = {"lib.rs", "primitives.rs", "animations.rs", "layout_integration_tests.rs", "mod.rs"}

# `lib.rs` is in SKIP_FILES because it is normally a pure aggregator — `mod`
# declarations and `pub use` re-exports — and scanning it would list every
# re-exported name a second time under the wrong file.
#
# For 9 of 39 crates that is simply false: they define public types directly in
# `lib.rs`. teksilo-webview's `WebView` — the widget the whole crate exists for
# — is one, and so are teksilo-fmt's `FmtConfig`/`FmtError`, both analytics
# adapters, and teksilo-inspector's install extension. Skipped unconditionally,
# those 14 types answered `unknown type`, which reads to an agent exactly like
# "does not exist": the failure this tool is built against.
#
# So the rule checks itself rather than being asserted. A `lib.rs` that defines
# nothing is still skipped, and the hijack the blanket skip was guarding
# against cannot happen anyway: `build_registry`'s `type_re` matches `pub
# struct|enum|type|trait` DECLARATIONS only, never `pub use`, so a scanned
# `lib.rs` claims a name only when it is the file that declares it.
LIB_RS_DEFINES_TYPES_RE = re.compile(
    r"^\s*pub\s+(?:struct|enum|trait|union)\s+[A-Z]", re.MULTILINE
)


def _lib_rs_is_pure_aggregator(path: Path) -> bool:
    """True when `path` (a crate's `lib.rs`) declares no public types of its
    own, and so is the aggregator `SKIP_FILES` assumes it to be."""
    try:
        return LIB_RS_DEFINES_TYPES_RE.search(path.read_text(errors="ignore")) is None
    except OSError:
        return True


def _is_scannable(p: Path) -> bool:
    """Whether `build_registry` should read `p` for type declarations."""
    if _is_test_file(p):
        return False
    if p.name == "lib.rs":
        return not _lib_rs_is_pure_aggregator(p)
    return p.name not in SKIP_FILES


# ----------------------------------------------------------------------------
# Umbrella re-export map
# ----------------------------------------------------------------------------
#
# `_parse_public_exports()` (below) only reads the ACTIVE crate's own lib.rs
# `pub use ...;` statements — no glob resolution, no transitive chains. So a
# name an app actually sees via `use teksilo::prelude::*;` (e.g. `Button`,
# `Theme`, `ListModel`) does not resolve as such: `Button` only works today
# because the default `--crate` happens to be `widgets`, and `Theme` (owned by
# teksilo-core) fails outright against that default with "unknown widget".
#
# This table is the fix: name -> the CRATE_SPECS key that actually owns it.
# When a positional lookup misses in the active crate, main() consults this
# map and retries against the owning crate's own registry (see
# `_resolve_across_crates`). It is HAND-MAINTAINED, built by reading
# `crates/teksilo/src/lib.rs`'s `pub mod prelude { ... }` block name by name —
# not derived programmatically, because that would require the very glob/
# transitive-`pub use` resolution `_parse_public_exports()` deliberately
# doesn't do.
#
# What breaks if this goes stale: nothing crashes. A name added to (or moved
# within) `teksilo::prelude` later, and not mirrored here, simply isn't
# redirected — a plain `<Name>` lookup against an unrelated default crate
# reports "unknown widget" for a name that is in fact real and reachable
# through the umbrella, same as before this table existed. `run_self_tests()`
# only guards the OTHER direction: every value here must still be a live
# CRATE_SPECS key, so a renamed/removed table row is caught immediately rather
# than failing silently later.
#
# Pointing at the right CRATE_SPECS key is necessary but not always
# sufficient: a small number of prelude names are re-exports of a *different*
# crate than the one that ships them to the umbrella (`ToastPriority` and
# `WebViewStyle` are Tier-3 style types actually declared in teksilo-core, not
# in teksilo-widgets / teksilo-webview which merely forward them — see those
# entries below), and `WebView` itself is declared directly in
# teksilo-webview's own lib.rs, which this tool never scans for content (the
# same SKIP_FILES rule documented above CRATE_SPECS) — so it maps to the
# right crate but the underlying lookup still fails there, exactly as it
# would for any other type defined straight in a crate's lib.rs.
#
# Two names from `teksilo::prelude` are intentionally left OUT: `TokioHandle`
# and `TeksiloAppBuilderTokioExt` (owned by teksilo-tokio) and
# `TeksiloAppBuilderAsyncStdExt` (owned by teksilo-async-std) — both source
# crates are excluded from CRATE_SPECS (see the comment above the table: their
# entire public surface lives directly in lib.rs, which this tool never scans
# for content), so there is no crate key to redirect to.
UMBRELLA_REEXPORTS: dict[str, str] = {
    # teksilo-core — widget trait, events, layout, actions/intents/shortcuts,
    # theming types, multi-window API (teksilo::prelude's two `teksilo_core::{…}`
    # blocks + the standalone dim_when_inactive / color_prop / window re-exports).
    "AccessNodeBuilder": "core",
    "AccessSubtreeMode": "core",
    "AccessibilityOverrides": "core",
    "Action": "core",
    "AnimationSpec": "core",
    "BuildContext": "core",
    "ButtonMask": "core",
    "CloseResponse": "core",
    "ColorProp": "core",
    "CursorIcon": "core",
    "DecorationsMode": "core",
    "DimWhenInactive": "core",
    "EventContext": "core",
    "EventResponse": "core",
    "ImeContext": "core",
    "ImePurpose": "core",
    "Intent": "core",
    "IntentKind": "core",
    "IntentResponse": "core",
    "IntoTeksiChild": "core",
    "IntoTeksiCondition": "core",
    "Key": "core",
    "KeyStroke": "core",
    "LayoutContext": "core",
    "LayoutResponse": "core",
    "ModalCloseBehavior": "core",
    "ModalConfig": "core",
    "ModalPresentation": "core",
    "Modifiers": "core",
    "OverscrollBehavior": "core",
    "PaintContext": "core",
    "PointerButton": "core",
    "Politeness": "core",
    "Prop": "core",
    "Shortcut": "core",
    "ShortcutRegistry": "core",
    "ShortcutScope": "core",
    "Signal": "core",
    "SizeToContent": "core",
    "TapEvent": "core",
    "TeksiBranch": "core",
    "TeksiBranch3": "core",
    "TeksiBranch4": "core",
    "TeksiloWindowId": "core",
    "TextStyleProp": "core",
    "Theme": "core",
    "ThemeAppearance": "core",
    "ThemeExtensions": "core",
    "ThemeId": "core",
    "TraversalScopePolicy": "core",
    "UserAttentionKind": "core",
    "Widget": "core",
    "WidgetBuilder": "core",
    "WidgetEvent": "core",
    "WidgetId": "core",
    "WindowCommand": "core",
    "WindowConfig": "core",
    "WindowPlacement": "core",
    "WindowRemovedCallback": "core",
    "WindowRemovedEvent": "core",
    "WindowState": "core",

    # teksilo-canvas — geometry + Canvas API
    "Canvas": "canvas",
    "EllipsisMode": "canvas",
    "Paint": "canvas",
    "Path": "canvas",
    "Point": "canvas",
    "Rect": "canvas",
    "RenderFrame": "canvas",
    "Size": "canvas",
    "SizeProposal": "canvas",
    "TextOverflow": "canvas",
    "Vec2": "canvas",

    # teksilo-tokens — color/typography tokens
    "BorderRole": "tokens",
    "Color": "tokens",
    "CornerRadius": "tokens",
    "SurfaceRole": "tokens",
    "TextRole": "tokens",
    "TextStyleRole": "tokens",

    # teksilo-app
    "TeksiloAppBuilder": "app",
    "ThemeMode": "app",

    # teksilo-settings
    "AppPaths": "settings",
    "MruEntry": "settings",
    "MruList": "settings",
    "PerWindowState": "settings",
    "SettingsBundle": "settings",
    "SettingsExt": "settings",
    "SettingsFile": "settings",
    "SettingsKey": "settings",
    "SettingsStore": "settings",
    "TEXT_SCALE_KEY": "settings",
    "WindowStateService": "settings",

    # teksilo-i18n
    "I18nConfig": "i18n",
    "LocalizedString": "i18n",
    # `LanguageIdentifier` is deliberately absent: it is `pub use
    # unic_langid::LanguageIdentifier;` — an external crate's type, not one
    # any teksilo-* crate defines, so there is no CRATE_SPECS key to point at.

    # teksilo-inspector
    "TeksiloAppBuilderInspectorExt": "inspector",

    # The umbrella crate's OWN files (toast_install.rs, webview_install.rs and
    # kde_native_install.rs): these three extension traits are teksilo's own
    # code, not a re-export of another crate. `TeksiloAppBuilderAutomationExt`,
    # by contrast, is genuinely
    # defined in teksilo-app (automation_bridge.rs) and merely re-exported
    # through automation_install.rs — see the "teksilo-app" group below.
    "TeksiloAppBuilderToastExt": "teksilo",
    "TeksiloAppBuilderWebViewExt": "teksilo",
    "TeksiloAppBuilderKdeExt": "teksilo",

    # teksilo-widgets — the toast/notification surface re-exported in prelude
    "EventContextToastExt": "widgets",
    "NotificationArchive": "widgets",
    "NotificationArchiveModel": "widgets",
    "NotificationCenterButton": "widgets",
    "NotificationEntry": "widgets",
    "NotificationLog": "widgets",
    "NotificationLogDialog": "widgets",
    "Toast": "widgets",
    "ToastAction": "widgets",
    "ToastActionStyle": "widgets",
    "ToastAudience": "widgets",
    "ToastDismissCause": "widgets",
    "ToastHandle": "widgets",
    "ToastHost": "widgets",
    "ToastInstallOptions": "widgets",
    "ToastRegistry": "widgets",
    "ToastRoute": "widgets",
    # `ToastPriority` is a Tier-3 style-config enum actually declared in
    # teksilo-core (styles/toast_style.rs) and merely re-exported through
    # teksilo-widgets — see the "teksilo-core" group above.
    "ToastPriority": "core",
    # `ToastSeverity` is deliberately absent: teksilo-widgets defines it as
    # `pub use teksilo_core::styles::BannerSeverity as ToastSeverity;` — a
    # renamed re-export. Neither crate's registry has a declaration under the
    # name `ToastSeverity` (`_parse_public_exports`/`type_re` don't resolve
    # `pub use X as Y` renames), so no crate key here would actually resolve;
    # the real, extractable name is `BannerSeverity` in teksilo-core.

    # teksilo-app — includes automation_bridge.rs's extension trait, which the
    # umbrella only forwards through automation_install.rs (see above).
    "TeksiloAppBuilderAutomationExt": "app",

    # teksilo-webview
    "WebSource": "webview",
    "WebView": "webview",
    "WebViewBackend": "webview",
    "WebViewEvent": "webview",
    "WebViewHandle": "webview",
    "WebViewId": "webview",
    "WebViewRegistry": "webview",
    # `WebViewStyle` is the Tier-3 style trait, declared in teksilo-core
    # (styles/web_view_style.rs) like every other `*Style` protocol, and
    # merely re-exported through teksilo-webview — see "teksilo-core" above.
    "WebViewStyle": "core",

    # teksilo-terminal
    "BellStyle": "terminal",
    "ColorScheme": "terminal",
    "CursorStyle": "terminal",
    "Terminal": "terminal",
    "TerminalClosePolicy": "terminal",
    "TerminalCommand": "terminal",
    "TerminalController": "terminal",
    "TerminalStyle": "terminal",

    # teksilo-platform (file_dialog submodule)
    "EventContextFileDialogExt": "platform",
    "FileDialogHandle": "platform",
    "FileDialogRequest": "platform",
    "FileDialogResult": "platform",

    # teksilo-async
    "AsyncRuntimeHandle": "async",
    "BlockingError": "async",
    "EventContextAsyncExt": "async",
    "TaskHandle": "async",
    "TeksiloAppBuilderAsyncExt": "async",
}


# ----------------------------------------------------------------------------
# Data model
# ----------------------------------------------------------------------------


@dataclass
class EnumVariant:
    name: str
    signature: str
    doc: str
    # The variant on one line, without comments or inner docs:
    # `KeyDown { key: Key, modifiers: Modifiers }`.
    shape: str = ""


@dataclass
class StructField:
    name: str
    type: str
    doc: str


@dataclass
class Item:
    kind: str  # 'struct' | 'enum' | 'trait' | 'type' | 'const' | 'fn' | 'external'
    name: str
    signature: str
    doc: str
    hidden: bool = False
    cfg: list[str] = field(default_factory=list)
    variants: list[EnumVariant] = field(default_factory=list)
    fields: list[StructField] = field(default_factory=list)
    # A struct with fields outside `fields` (private, `pub(crate)`, hidden).
    restricted_fields: bool = False
    methods: list["Item"] = field(default_factory=list)
    # For a method: the doc of the `impl` block it is written in, when that
    # block has one. Methods sharing it are printed under it, so a block like
    # `WidgetTree`'s "Simulated input" says what its methods are for.
    group: str = ""
    # A builder setter's default, as a source expression, when `new()` / `Default`
    # initialises the field it assigns with a literal or a plain path (see
    # `_apply_defaults`); empty otherwise.
    default: str = ""
    # Working data for `default`, never printed: the field a setter assigns
    # from its one argument, and the field initialisers a type's `new()` and
    # `impl Default` give (`None` when the body is not a plain struct literal).
    assigns: str = ""
    ctor_body: "tuple[str, str] | None" = None
    default_inits: "dict[str, str] | None" = None
    # The file that declares the item, when that is not the file whose entry
    # lists it: an item a `#[doc(inline)] pub use` documents at the re-export
    # (see `_inline_reexports`). Import paths are computed from it.
    source: "Path | None" = None


@dataclass
class ParsedFile:
    module_name: str
    file_path: Path
    header_doc: str
    cfg: list[str]
    items: list[Item]


# ----------------------------------------------------------------------------
# Line cleanup — blank out string/char literals and comments so we can count
# braces / parens without being fooled by characters inside literals.
# ----------------------------------------------------------------------------


class BlockCommentTracker:
    """Removes /* ... */ content (possibly multi-line), keeping line length.

    Does not try to handle nested block comments correctly for depth > 1;
    teksilo-widgets code does not use them.
    """

    def __init__(self) -> None:
        self.in_block = False

    def process(self, line: str) -> str:
        out: list[str] = []
        i = 0
        n = len(line)
        while i < n:
            if self.in_block:
                j = line.find("*/", i)
                if j < 0:
                    out.append(" " * (n - i))
                    return "".join(out)
                out.append(" " * (j + 2 - i))
                i = j + 2
                self.in_block = False
            else:
                j = line.find("/*", i)
                if j < 0:
                    out.append(line[i:])
                    return "".join(out)
                out.append(line[i:j])
                out.append("  ")
                i = j + 2
                self.in_block = True
        return "".join(out)


def strip_line_literals(line: str) -> str:
    """Return a line with string/char literals and line-comment content replaced
    by spaces, so brace/paren counting is safe."""
    out: list[str] = []
    i = 0
    n = len(line)
    while i < n:
        c = line[i]
        if c == "/" and i + 1 < n and line[i + 1] == "/":
            # Line comment — preserve leading `//` so we can still recognize
            # `///` and `//!`, but blank the rest.
            out.append("//")
            out.append(" " * (n - i - 2))
            return "".join(out)
        if c == '"':
            out.append(" ")
            i += 1
            while i < n:
                if line[i] == "\\" and i + 1 < n:
                    out.append("  ")
                    i += 2
                elif line[i] == '"':
                    out.append(" ")
                    i += 1
                    break
                else:
                    out.append(" ")
                    i += 1
            continue
        if c == "'":
            # Char literal or lifetime?  Char literals: 'x', '\n', '\u{...}'.
            m = re.match(r"'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^'\\])'", line[i:])
            if m:
                out.append(" " * len(m.group(0)))
                i += len(m.group(0))
                continue
            out.append(c)
            i += 1
            continue
        out.append(c)
        i += 1
    return "".join(out)


def preprocess(raw_lines: list[str]) -> list[str]:
    bc = BlockCommentTracker()
    return [strip_line_literals(bc.process(line)) for line in raw_lines]


# ----------------------------------------------------------------------------
# Regex helpers
# ----------------------------------------------------------------------------

DOC_OUTER = re.compile(r"^\s*///(.*)$")
DOC_INNER = re.compile(r"^\s*//!(.*)$")
ATTR_PREFIX = re.compile(r"^\s*#\[")
IMPL_PREFIX = re.compile(r"^\s*impl\b")
PUB_TRAIT = re.compile(r"^\s*pub\s+(?:unsafe\s+)?trait\s+([A-Za-z_]\w*)")
PUB_STRUCT = re.compile(r"^\s*pub\s+struct\s+([A-Za-z_]\w*)")
PUB_ENUM = re.compile(r"^\s*pub\s+enum\s+([A-Za-z_]\w*)")
PUB_TYPE = re.compile(r"^\s*pub\s+type\s+([A-Za-z_]\w*)")
PUB_CONST = re.compile(r"^\s*pub\s+(?:const|static)\s+([A-Za-z_]\w*)")
PUB_FN = re.compile(
    r"^\s*pub"  # only fully-public; `pub(crate)` etc. are excluded
    r"(?:\s+(?:async|const|unsafe|extern(?:\s+\"[^\"]*\")?))*"
    r"\s+fn\s+([A-Za-z_]\w*)"
)
# `impl ... Widget for X` — allows a path-qualified trait (`widget::Widget`),
# leading generics (`impl<T> Widget for Foo<T>`), and captures the target type
# name. `\bWidget\s+for` won't match `WidgetBuilder for` (no whitespace after
# `Widget`).
WIDGET_IMPL_RE = re.compile(r"impl\b[^{]*?\bWidget\s+for\s+([A-Za-z_]\w*)")


def _doc_text(m: re.Match[str]) -> str:
    """Strip one optional leading space from a /// or //! capture."""
    s = m.group(1)
    if s.startswith(" "):
        s = s[1:]
    return s


# ----------------------------------------------------------------------------
# Low-level scanners — all operate on (raw, cleaned) parallel line lists
# ----------------------------------------------------------------------------


def find_matching_brace(
    cleaned: list[str], start_line: int, start_col: int
) -> tuple[int, int]:
    """Given that cleaned[start_line][start_col] == '{', return (line, col) of
    the matching '}'."""
    depth = 0
    for li in range(start_line, len(cleaned)):
        line = cleaned[li]
        start = start_col if li == start_line else 0
        for ci in range(start, len(line)):
            c = line[ci]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    return li, ci
    return len(cleaned) - 1, 0


def consume_attribute(
    raw: list[str], cleaned: list[str], i: int
) -> tuple[str, int]:
    """Parse a possibly multi-line #[ ... ] attribute starting at line i.
    Return (attribute_text_joined_on_one_line, end_line_idx)."""
    depth = 0
    started = False
    for li in range(i, len(cleaned)):
        line = cleaned[li]
        for col, c in enumerate(line):
            if c == "[":
                depth += 1
                started = True
            elif c == "]":
                depth -= 1
                if started and depth == 0:
                    if li == i:
                        return raw[i][: col + 1].strip(), i
                    parts = (
                        [raw[i].strip()]
                        + [raw[j].strip() for j in range(i + 1, li)]
                        + [raw[li][: col + 1].strip()]
                    )
                    return " ".join(p for p in parts if p), li
    # Malformed — consume a single line.
    return raw[i].strip(), i


def _join_signature(raw: list[str], start: int, end_line: int, end_col: int) -> str:
    if end_line == start:
        return raw[start][:end_col].rstrip()
    parts = [raw[start]]
    parts.extend(raw[j] for j in range(start + 1, end_line))
    parts.append(raw[end_line][:end_col])
    return "\n".join(parts).rstrip()


def consume_stmt(
    raw: list[str], cleaned: list[str], i: int
) -> tuple[str, int]:
    """Consume a statement ending with `;` at brace-depth 0. Returns
    (signature_including_semicolon, end_line_idx)."""
    depth = 0
    for li in range(i, len(cleaned)):
        for col, c in enumerate(cleaned[li]):
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
            elif depth == 0 and c == ";":
                return _join_signature(raw, i, li, col + 1), li
    return raw[i].rstrip(), i


def consume_item_signature(
    raw: list[str], cleaned: list[str], i: int
) -> tuple[str, int, tuple[int, int] | None]:
    """Parse `pub struct X ...;` or `pub struct X ... { ... }` or
    `pub enum X { ... }`. Returns (signature_without_body, end_line,
    brace_open_pos_or_None). If the item is unit/tuple (ends with ;), returns
    (sig_with_trailing_semi, line_of_semi, None). Otherwise returns
    (sig_up_to_but_not_including_brace, line_of_closing_brace, (open_line,
    open_col))."""
    paren = 0
    for li in range(i, len(cleaned)):
        for col, c in enumerate(cleaned[li]):
            if c == "(":
                paren += 1
            elif c == ")":
                paren -= 1
            elif paren == 0 and c == ";":
                return _join_signature(raw, i, li, col + 1), li, None
            elif paren == 0 and c == "{":
                sig = _join_signature(raw, i, li, col)
                close_line, _ = find_matching_brace(cleaned, li, col)
                return sig, close_line, (li, col)
    return raw[i].rstrip(), i, None


def consume_fn_signature(
    raw: list[str], cleaned: list[str], i: int
) -> tuple[str, int, bool]:
    """Parse a `fn name(...) -> ... { body }` or `fn name(...) -> ... ;`
    starting at line i. Returns (signature_without_brace_or_semi, end_line,
    had_body). For had_body==True, end_line is the line of the matching `}`."""
    paren = 0
    started_paren = False
    for li in range(i, len(cleaned)):
        for col, c in enumerate(cleaned[li]):
            if c == "(":
                paren += 1
                started_paren = True
            elif c == ")":
                paren -= 1
            elif paren == 0 and started_paren and c == ";":
                return _join_signature(raw, i, li, col), li, False
            elif paren == 0 and started_paren and c == "{":
                sig = _join_signature(raw, i, li, col)
                close_line, _ = find_matching_brace(cleaned, li, col)
                return sig, close_line, True
    return raw[i].rstrip(), i, False


def consume_impl_header(
    raw: list[str], cleaned: list[str], i: int
) -> tuple[str, int, int] | None:
    """Find the `{` that opens the impl block. Return (header_text,
    open_line, open_col) or None if malformed."""
    for li in range(i, len(cleaned)):
        for col, c in enumerate(cleaned[li]):
            if c == "{":
                header = _join_signature(raw, i, li, col)
                return header, li, col
    return None


# ----------------------------------------------------------------------------
# Builder defaults — what `new()` / `Default` put in a field a setter assigns
#
# `HStack::new()` starts with `spacing: Prop::Static(0.0)`, and the setter's
# own doc rarely says so. A default is printed only where it can be read off
# the source with no judgement: the setter is `self.f = <its argument>`, and
# the constructor's struct literal gives `f` a literal or a plain path. Any
# computed value (a call, the theme, a closure) leaves the setter without one.
# ----------------------------------------------------------------------------


def _slice_lines(lines: list[str], l0: int, c0: int, l1: int, c1: int) -> str:
    if l0 == l1:
        return lines[l0][c0:c1]
    return "\n".join([lines[l0][c0:]] + lines[l0 + 1 : l1] + [lines[l1][:c1]])


def _fn_body(raw: list[str], cleaned: list[str], i: int) -> "tuple[str, str] | None":
    """The text between a `fn`'s braces, starting at line `i`, as `(cleaned,
    raw)` of equal length; `None` for a declaration without a body."""
    paren = 0
    started = False
    for li in range(i, len(cleaned)):
        for col, c in enumerate(cleaned[li]):
            if c == "(":
                paren += 1
                started = True
            elif c == ")":
                paren -= 1
            elif paren == 0 and started and c == ";":
                return None
            elif paren == 0 and started and c == "{":
                cl, cc = find_matching_brace(cleaned, li, col)
                return (
                    _slice_lines(cleaned, li, col + 1, cl, cc),
                    _slice_lines(raw, li, col + 1, cl, cc),
                )
    return None


def _split_top(text: str) -> "list[tuple[int, int]]":
    """Spans of `text` between the commas that sit outside any bracket."""
    spans: list[tuple[int, int]] = []
    depth = 0
    start = 0
    for i, c in enumerate(text):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "," and depth == 0:
            spans.append((start, i))
            start = i + 1
    spans.append((start, len(text)))
    return spans


def _unwrap_call(text: str, names: "tuple[str, ...]") -> "tuple[str, str] | None":
    """`Some(x)` -> `("Some", "x")` when the call spans all of `text`."""
    m = re.match(r"(" + "|".join(re.escape(n) for n in names) + r")\s*\(", text)
    if not m:
        return None
    depth = 0
    for i in range(m.end() - 1, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return (m.group(1), text[m.end() : i]) if i == len(text) - 1 else None
    return None


_NUMBER_RE = re.compile(r"-?\d[\d_]*(?:\.\d[\d_]*)?(?:[eE]-?\d+)?(?:f32|f64|[iu](?:8|16|32|64|128|size))?")
_PATH_RE = re.compile(r"[A-Za-z_]\w*(?:::[A-Za-z_]\w*)+")
_EMPTY_COLLECTION_RE = re.compile(
    r"(?:String|Vec|HashMap|HashSet|BTreeMap|BTreeSet|VecDeque)::new\(\)"
)


def _literal_default(expr: str) -> "str | None":
    """`expr` normalised, when it is a literal or a plain path; `None` for
    anything computed. `Some(..)`, `Prop::Static(..)` (dropped: a caller passes
    the bare value) and tuples are looked through, nothing else."""
    expr = " ".join(expr.split())
    if "//" in expr or "/*" in expr or not expr:
        return None
    if (
        _NUMBER_RE.fullmatch(expr)
        or expr in ("true", "false", "None", "()")
        or re.fullmatch(r'"[^"\\]*"', expr)
        or _EMPTY_COLLECTION_RE.fullmatch(expr)
        or re.fullmatch(r"[A-Z][A-Z0-9_]+", expr)
    ):
        return expr
    if _PATH_RE.fullmatch(expr):
        return expr if expr.rsplit("::", 1)[-1][:1].isupper() else None
    call = _unwrap_call(expr, ("Some", "Prop::Static"))
    if call:
        inner = _literal_default(call[1])
        if inner is None:
            return None
        # A caller passes the bare value to a `Prop` setter, so that is the
        # default worth printing.
        return inner if call[0] == "Prop::Static" else f"{call[0]}({inner})"
    if expr.startswith("(") and expr.endswith(")"):
        parts = [expr[1:-1][a:b] for a, b in _split_top(expr[1:-1])]
        if len(parts) > 1 and parts[-1].strip() == "":
            parts.pop()
        if len(parts) > 1:
            inner = [_literal_default(p) for p in parts]
            if all(x is not None for x in inner):
                return "(" + ", ".join(inner) + ")"  # type: ignore[arg-type]
    return None


_MASK_COMMENT_RE = re.compile(r"//[/!]?[ ]*")


def _struct_literal_inits(
    body_c: str, body_r: str
) -> "tuple[dict[str, str], bool] | None":
    """The `field: literal` pairs of a body that is exactly one struct
    literal, `Self { .. }` or `Type { .. }`, and whether it ends `..rest`.
    Fields given anything but a literal or a plain path are left out. `None`
    when the body is anything else: a `let` first, a call, a mutation."""
    c = _MASK_COMMENT_RE.sub(lambda m: " " * len(m.group()), body_c)
    lo, hi = len(c) - len(c.lstrip()), len(c.rstrip())
    m = re.match(r"(?:Self|[A-Z]\w*)\s*\{", c[lo:hi])
    if not m:
        return None
    open_i = lo + m.end() - 1
    depth = 0
    close_i = -1
    for i in range(open_i, hi):
        if c[i] == "{":
            depth += 1
        elif c[i] == "}":
            depth -= 1
            if depth == 0:
                close_i = i
                break
    if close_i != hi - 1:
        return None
    inner = c[open_i + 1 : close_i]
    inits: dict[str, str] = {}
    rest = False
    for a, b in _split_top(inner):
        part = inner[a:b]
        if not part.strip():
            continue
        if part.strip().startswith(".."):
            rest = True
            continue
        fm = re.match(r"\s*(\w+)\s*:(?!:)", part)
        if not fm:
            continue
        base = open_i + 1
        value = body_r[base + a + fm.end() : base + b]
        lit = _literal_default(value)
        if lit is not None:
            inits[fm.group(1)] = lit
        else:
            inits.setdefault(fm.group(1), "")  # set, but to something computed
    return inits, rest


def _delegates_to_default(body_c: str) -> bool:
    return re.fullmatch(r"\s*(?:Self|Default)::default\(\)\s*", body_c) is not None


def _constructor_inits(
    body_c: str, body_r: str, default_inits: "dict[str, str] | None"
) -> "dict[str, str] | None":
    """What a `new()` body initialises, or `None` when it cannot be read."""
    if _delegates_to_default(body_c):
        return default_inits
    lit = _struct_literal_inits(body_c, body_r)
    if lit is None:
        return None
    inits, rest = lit
    if rest:
        if default_inits is None:
            return None
        return {**default_inits, **inits}
    return inits


_SETTER_BODY_RE = re.compile(r"\s*self\.(\w+)\s*=\s*([^;]+);\s*self\s*", re.S)
_ARG_WRAPPERS = ("Some", "Prop::Static", "Prop::from", "Into::into", "String::from")
_ARG_SUFFIXES = (".into()", ".to_string()", ".to_owned()", ".clone()", ".into_owned()")


def _setter_field(sig: str, body_c: str) -> str:
    """The field a builder setter assigns from its one argument, or `""`.

    Only `fn f(mut self, x: T) -> Self { self.field = x; self }`, where the
    right-hand side is the argument through `.into()`, `Some(..)` or
    `Prop::Static(..)` and nothing else: a setter that negates, combines or
    picks a constant would make the field's initial value say the wrong thing
    about the setter's argument.
    """
    parts = _split_fn_signature(sig)
    if parts is None or parts[2] != "Self":
        return ""
    params = parts[1]
    spans = [params[a:b].strip() for a, b in _split_top(params)]
    if spans and spans[-1] == "":
        spans.pop()
    if len(spans) != 2 or not re.fullmatch(r"(?:mut\s+)?self", spans[0]):
        return ""
    pm = re.match(r"(?:mut\s+)?(\w+)\s*:", spans[1])
    m = _SETTER_BODY_RE.fullmatch(body_c)
    if not pm or not m:
        return ""
    arg = pm.group(1)
    rhs = " ".join(m.group(2).split())
    for _ in range(6):
        if rhs == arg:
            return m.group(1)
        call = _unwrap_call(rhs, _ARG_WRAPPERS)
        if call:
            rhs = call[1].strip()
            continue
        for suffix in _ARG_SUFFIXES:
            if rhs.endswith(suffix):
                rhs = rhs[: -len(suffix)].strip()
                break
        else:
            return ""
    return ""


def _apply_defaults(items: list[Item]) -> None:
    """Fill `Item.default` of every setter whose field `new()` or
    `Default` initialises with a literal or a plain path, unless the setter's
    own doc already says something about a default."""
    for it in items:
        if not it.methods:
            continue
        news = [m for m in it.methods if m.name == "new" and m.kind == "fn"]
        # Two `new`s are two impl blocks of one generic type, with no way to
        # say which one a reader calls.
        if len(news) > 1:
            continue
        inits: "dict[str, str] | None" = it.default_inits
        if news:
            body = news[0].ctor_body
            inits = (
                _constructor_inits(body[0], body[1], it.default_inits)
                if body
                else None
            )
        if not inits:
            continue
        for m in it.methods:
            if m.kind != "fn" or not m.assigns or m.default:
                continue
            value = inits.get(m.assigns, "")
            if value and "default" not in m.doc.lower():
                m.default = value


# ----------------------------------------------------------------------------
# impl block analysis
# ----------------------------------------------------------------------------


_HRTB_RE = re.compile(r"for\s*<[^>]*>")


def _normalize_impl_header(header: str) -> str:
    """Strip higher-ranked trait bound patterns like `for<'a>` so we can
    detect the trait-impl `for` keyword cleanly."""
    return _HRTB_RE.sub(" ", header)


def is_trait_impl(header: str) -> bool:
    return re.search(r"\bfor\b", _normalize_impl_header(header)) is not None


def extract_impl_target(header: str) -> str:
    """Return the target type name of an `impl ...` header (the thing the
    methods attach to)."""
    normalized = _normalize_impl_header(header)
    # Drop the leading `impl` keyword.
    m = re.match(r"\s*impl\b", normalized)
    if not m:
        return ""
    body = normalized[m.end() :].strip()

    # Strip leading generics <...>.
    if body.startswith("<"):
        depth = 0
        j = 0
        while j < len(body):
            if body[j] == "<":
                depth += 1
            elif body[j] == ">":
                depth -= 1
                if depth == 0:
                    j += 1
                    break
            j += 1
        body = body[j:].strip()

    if re.search(r"\bfor\b", body):
        # `Trait for Target [where ...]`
        _, _, after = body.partition(" for ")
        if not after:
            # Fallback for cases where there's no space around `for`.
            after = re.split(r"\bfor\b", body, maxsplit=1)[1]
        target_part = after.strip()
    else:
        target_part = body

    target_part = re.split(r"\bwhere\b", target_part, maxsplit=1)[0].strip()
    target_part = target_part.rstrip("{").strip()
    m2 = re.match(r"([A-Za-z_][A-Za-z0-9_]*)", target_part)
    return m2.group(1) if m2 else ""


# ----------------------------------------------------------------------------
# Per-file parser
# ----------------------------------------------------------------------------


def _declared_hidden(text: str, start: int) -> bool:
    """Whether the declaration at `start` in `text` carries `#[doc(hidden)]`
    among the attributes, comments and blank lines right above it: an
    internal shared with other crates of a split (`#[doc(hidden)] pub`),
    which rustdoc leaves out and so the catalog does too."""
    attrs: list[str] = []
    for line in reversed(text[:start].splitlines()):
        s = line.strip()
        if not s or s.startswith("//"):
            continue
        if s.startswith("#[") or s.startswith("#!["):
            attrs.append(s)
            continue
        break
    return _is_hidden(attrs)


def _is_hidden(attrs: list[str]) -> bool:
    return any(
        re.search(r"#\[\s*doc\s*\(\s*hidden\s*\)\s*\]", a) for a in attrs
    )


def _extract_cfgs(attrs: list[str]) -> list[str]:
    return [a for a in attrs if re.search(r"#\[\s*cfg\s*\(", a)]


def _split_members(
    raw: list[str], cleaned: list[str], start: int, end: int, *, angles: bool = False
) -> "list[tuple[int, int, int, str, list[str]]]":
    """Split the interior of a `{ ... }` body (lines start..=end) into its
    comma-separated members: enum variants, or struct fields.

    Returns `(first_line, end_line, end_col, doc, attributes)` per member, the
    member's text running from `first_line` to `end_col` on `end_line` (the
    separating comma excluded). `angles` also counts `<...>` as nesting, which
    a field type needs (`HashMap<K, V>`) and an enum discriminant must not
    (`A = 1 << 2`)."""
    members: "list[tuple[int, int, int, str, list[str]]]" = []
    doc: list[str] = []
    attrs: list[str] = []
    i = start
    while i <= end:
        line = raw[i]
        stripped = line.strip()

        m = DOC_OUTER.match(line)
        if m:
            doc.append(_doc_text(m))
            i += 1
            continue
        if stripped.startswith("#["):
            attr, end_i = consume_attribute(raw, cleaned, i)
            attrs.append(attr)
            i = end_i + 1
            continue
        if not stripped or stripped.startswith("//"):
            i += 1
            continue

        # Start of a member. Collect until `,` at depth 0, or end.
        depth = 0
        end_line = None
        end_col = None
        for li in range(i, end + 1):
            cln = cleaned[li]
            for col, c in enumerate(cln):
                if c in "({[":
                    depth += 1
                elif c in ")}]":
                    depth -= 1
                elif angles and c == "<":
                    depth += 1
                elif angles and c == ">" and not (col > 0 and cln[col - 1] in "-="):
                    depth -= 1
                elif depth == 0 and c == ",":
                    end_line, end_col = li, col
                    break
            if end_line is not None:
                break
        if end_line is None:
            end_line = end
            end_col = len(cleaned[end])

        members.append((i, end_line, end_col, "\n".join(doc).rstrip(), attrs))
        doc = []
        attrs = []
        i = end_line + 1
    return members


def _member_shape(raw: list[str], cleaned: list[str], start: int, end_line: int, end_col: int) -> str:
    """A member's source text on one line, without its comments, inner
    attributes or inner `///` docs: `KeyDown { key: Key, text: Option<String> }`."""
    parts: list[str] = []
    for li in range(start, end_line + 1):
        text = raw[li] if li < end_line else raw[li][:end_col]
        cut = cleaned[li].find("//")
        if cut >= 0 and cut < len(text):
            text = text[:cut]
        parts.append(text)
    shape = " ".join(parts)
    shape = re.sub(r"#\[[^\]]*\]", " ", shape)
    shape = re.sub(r"\s+", " ", shape).strip()
    shape = re.sub(r",\s*([}\)])", r" \1", shape)
    shape = re.sub(r"\(\s+", "(", shape)
    shape = re.sub(r"\s+\)", ")", shape)
    return shape


def _parse_enum_variants(
    raw: list[str], cleaned: list[str], start: int, end: int
) -> list[EnumVariant]:
    """Parse variants from cleaned[start..=end] which is the interior of the
    enum body (between `{` and `}`)."""
    variants: list[EnumVariant] = []
    for first, end_line, end_col, doc, _attrs in _split_members(raw, cleaned, start, end):
        sig = _join_signature(raw, first, end_line, end_col).strip()
        name_m = re.match(r"(\w+)", sig)
        variants.append(
            EnumVariant(
                name=name_m.group(1) if name_m else "<?>",
                signature=sig,
                doc=doc,
                shape=_member_shape(raw, cleaned, first, end_line, end_col),
            )
        )
    return variants


def _parse_struct_fields(
    raw: list[str], cleaned: list[str], start: int, end: int
) -> "tuple[list[StructField], bool]":
    """The `pub` fields of a struct body (lines start..=end), and whether it
    also has fields a caller cannot name (`pub(crate)`, private, hidden),
    which rule out building it with a struct expression."""
    fields: list[StructField] = []
    restricted = False
    for first, end_line, end_col, doc, attrs in _split_members(
        raw, cleaned, start, end, angles=True
    ):
        shape = _member_shape(raw, cleaned, first, end_line, end_col)
        m = re.match(r"pub\s+(?:r#)?(\w+)\s*:\s*(.+)$", shape)
        if not m or _is_hidden(attrs):
            restricted = True
            continue
        fields.append(StructField(name=m.group(1), type=m.group(2), doc=doc))
    return fields, restricted


def _parse_impl_body(
    raw: list[str], cleaned: list[str], start: int, end: int, *, trait: bool = False
) -> list[Item]:
    """Parse inside an inherent impl block body (between `{` and `}`). Emit
    only public associated items: `pub fn`, `pub const`, `pub type`."""
    fn_pattern = re.compile(PUB_FN.pattern.replace(r"pub", r"(?:pub\s+)?", 1).replace(r"\s+fn", r"\s*fn", 1)) if trait else PUB_FN
    const_pattern = re.compile(r"^\s*(?:const|static)\s+([A-Za-z_]\w*)") if trait else PUB_CONST
    type_pattern = re.compile(r"^\s*type\s+([A-Za-z_]\w*)") if trait else PUB_TYPE
    methods: list[Item] = []
    doc_buf: list[str] = []
    attr_buf: list[str] = []

    def clear() -> None:
        doc_buf.clear()
        attr_buf.clear()

    i = start
    while i <= end:
        line = raw[i]
        cln = cleaned[i]
        stripped = line.strip()

        m = DOC_OUTER.match(line)
        if m:
            doc_buf.append(_doc_text(m))
            i += 1
            continue
        if stripped.startswith("#["):
            attr, end_i = consume_attribute(raw, cleaned, i)
            attr_buf.append(attr)
            i = end_i + 1
            continue
        if not stripped:
            # Blank line between /// block and item would break attachment in
            # Rust. Detect by peeking ahead.
            if doc_buf or attr_buf:
                j = i + 1
                while j <= end and not raw[j].strip():
                    j += 1
                if j > end:
                    clear()
                else:
                    nxt = raw[j]
                    if not (
                        DOC_OUTER.match(nxt) or nxt.strip().startswith("#[")
                    ):
                        clear()
            i += 1
            continue

        if fn_pattern.match(line):
            name = fn_pattern.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line, had_body = consume_fn_signature(raw, cleaned, i)
            if trait:
                sig += " { /* default implementation */ }" if had_body else ";"
            method = Item(
                kind="fn",
                name=name,
                signature=sig.strip(),
                doc="\n".join(doc_buf).rstrip(),
                hidden=_is_hidden(attr_buf),
                cfg=_extract_cfgs(attr_buf),
            )
            if had_body and not trait:
                body = _fn_body(raw, cleaned, i)
                if body is not None:
                    if name == "new":
                        method.ctor_body = body
                    else:
                        method.assigns = _setter_field(sig, body[0])
            methods.append(method)
            clear()
            i = end_line + 1
            continue

        if const_pattern.match(line):
            name = const_pattern.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line = consume_stmt(raw, cleaned, i)
            methods.append(
                Item(
                    kind="const",
                    name=name,
                    signature=sig.strip(),
                    doc="\n".join(doc_buf).rstrip(),
                    hidden=_is_hidden(attr_buf),
                    cfg=_extract_cfgs(attr_buf),
                )
            )
            clear()
            i = end_line + 1
            continue

        if type_pattern.match(line):
            name = type_pattern.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line = consume_stmt(raw, cleaned, i)
            methods.append(
                Item(
                    kind="type",
                    name=name,
                    signature=sig.strip(),
                    doc="\n".join(doc_buf).rstrip(),
                    hidden=_is_hidden(attr_buf),
                    cfg=_extract_cfgs(attr_buf),
                )
            )
            clear()
            i = end_line + 1
            continue

        # Non-pub item inside impl — skip, count as body. For simplicity we
        # advance one line; brace balancing is handled by the outer caller
        # which computed `end`.
        clear()
        i += 1
    return methods


# ----------------------------------------------------------------------------
# `#[doc(inline)]` re-exports: an item documented where it is re-exported
# ----------------------------------------------------------------------------
#
# A page is a file. An item that has to be declared in one file (a lower
# module other modules build on) but belongs, for a reader, to another (the
# widget whose API it is) is re-exported there with `#[doc(inline)] pub use`,
# which is also what tells rustdoc to document it at the re-export. This tool
# follows the same attribute: the item is listed in the re-exporting file, at
# the position of the `pub use`, with its import paths computed from the file
# that declares it, and is left out of that declaring file's entry, page and
# lookups. Only a top-level statement of a scannable file counts (never a crate
# root's re-export list), only a name re-exported under its own name, and only
# an item the import resolver can find in a file this tool reads.

_DOC_INLINE_RE = re.compile(r"#\[\s*doc\s*\(\s*inline\s*\)\s*\]")


def _file_of_module(ident: str, modpath: "tuple[str, ...]") -> "Path | None":
    """The file holding a module: its own file, or the ancestor file that
    declares it inline."""
    for k in range(len(modpath), -1, -1):
        found = _module_file(ident, modpath[:k])
        if found is not None:
            return found
    return None


def _inline_reexport_targets(path: Path, stmt: str) -> "list[tuple[str, Path]]":
    """(name, declaring file) for each item a `pub use` statement in `path`
    re-exports under its own name."""
    loc = _item_location(path)
    if loc is None or "use" not in stmt:
        return []
    ident, modpath = loc
    body = stmt[stmt.index("use") + 3:].rstrip().rstrip(";")
    out: list[tuple[str, Path]] = []
    for segs, alias in _split_use_tree(body):
        hit = _resolve_use(_UseEntry(alias, segs, (ident, modpath), (), False))
        if not hit or hit[0] != "item" or hit[3] != alias:
            continue
        target = _file_of_module(hit[1], hit[2])
        if target is not None and target.resolve() != path.resolve():
            out.append((alias, target))
    return out


_DECLARED_FILES: "dict[Path, ParsedFile]" = {}


def _declared_item(target: Path, name: str) -> "Item | None":
    """The item `name` as its declaring file parses it, marked with that file
    as its source."""
    key = target.resolve()
    pf = _DECLARED_FILES.get(key)
    if pf is None:
        pf = parse_file(target, target.stem, [], keep_inlined=True)
        _DECLARED_FILES[key] = pf
    for it in pf.items:
        if it.name == name and it.kind != "external":
            return dataclasses.replace(it, source=target)
    return None


_INLINE_REEXPORTS: "dict[Path, set[str]] | None" = None
# Re-exporting file -> the names it documents that way, in file order.
_INLINE_HOMES: "dict[Path, list[str]]" = {}


def _inline_homes(path: Path) -> "list[str]":
    """The names a `#[doc(inline)]` re-export in `path` documents there."""
    _inline_reexports()
    return _INLINE_HOMES.get(path.resolve(), [])


def _inline_reexports() -> "dict[Path, set[str]]":
    """Declaring file -> the names a `#[doc(inline)]` re-export in another
    file documents, over every crate this tool reads."""
    global _INLINE_REEXPORTS
    if _INLINE_REEXPORTS is not None:
        return _INLINE_REEXPORTS
    found: dict[Path, set[str]] = {}
    for _ident, (_crate, src) in list(_imports().roots.items()):
        if not src.is_dir():
            continue
        for path in sorted(src.rglob("*.rs")):
            if not _is_scannable(path):
                continue
            try:
                text = path.read_text(encoding="utf-8")
            except OSError:
                continue
            if "doc(inline)" not in text:
                continue
            raw = text.splitlines()
            cleaned = preprocess(raw)
            attrs: list[str] = []
            i = 0
            while i < len(raw):
                line = raw[i]
                if line.startswith("#["):
                    attr, end = consume_attribute(raw, cleaned, i)
                    attrs.append(attr)
                    i = end + 1
                    continue
                if DOC_OUTER.match(line):
                    i += 1
                    continue
                if line.startswith("pub use ") and any(_DOC_INLINE_RE.search(a) for a in attrs):
                    stmt, end = consume_stmt(raw, cleaned, i)
                    for name, target in _inline_reexport_targets(path, stmt):
                        found.setdefault(target.resolve(), set()).add(name)
                        _INLINE_HOMES.setdefault(path.resolve(), []).append(name)
                    i = end + 1
                    attrs = []
                    continue
                attrs = []
                i += 1
    _INLINE_REEXPORTS = found
    return found


def parse_file(
    path: Path, module_name: str, cfg: list[str], keep_inlined: bool = False
) -> ParsedFile:
    raw = path.read_text(encoding="utf-8").splitlines()
    cleaned = preprocess(raw)
    n = len(raw)

    # --- Module header: the //! block near the top. Every file opens with two
    # `// SPDX-...` license comments (and occasionally a `#![...]` inner attr)
    # BEFORE the //! header, so skip those leading lines until the //! block
    # starts; once it starts, stop at the first non-//! non-blank line.
    header_lines: list[str] = []
    started = False
    i = 0
    while i < n:
        stripped = raw[i].strip()
        if not stripped:
            if started:
                header_lines.append("")
            i += 1
            continue
        m = DOC_INNER.match(raw[i])
        if m:
            started = True
            header_lines.append(_doc_text(m))
            i += 1
            continue
        if not started and (stripped.startswith("//") or stripped.startswith("#![")):
            # Leading license comment / inner attribute before the header.
            i += 1
            continue
        # Stop at the first real (non-//!) line once we've passed the preamble.
        break
    while header_lines and not header_lines[-1].strip():
        header_lines.pop()
    header_doc = "\n".join(header_lines)

    items: list[Item] = []
    item_by_name: dict[str, Item] = {}
    # `impl Default for X` may come before `struct X`, so these are attached
    # once every item exists.
    default_inits_by_type: dict[str, dict[str, str]] = {}

    doc_buf: list[str] = []
    attr_buf: list[str] = []

    def clear() -> None:
        doc_buf.clear()
        attr_buf.clear()

    def ensure_item(name: str) -> Item:
        it = item_by_name.get(name)
        if it is not None:
            return it
        placeholder = Item(
            kind="external", name=name, signature="", doc=""
        )
        items.append(placeholder)
        item_by_name[name] = placeholder
        return placeholder

    i = 0
    while i < n:
        line = raw[i]
        stripped = line.strip()

        # Skip //! anywhere (module header already captured).
        if DOC_INNER.match(line):
            i += 1
            continue

        m = DOC_OUTER.match(line)
        if m:
            doc_buf.append(_doc_text(m))
            i += 1
            continue

        if stripped.startswith("#["):
            attr, end_i = consume_attribute(raw, cleaned, i)
            attr_buf.append(attr)
            i = end_i + 1
            continue

        if not stripped:
            # Blank line between pending docs and an unrelated item breaks
            # attachment; detect and clear.
            if doc_buf or attr_buf:
                j = i + 1
                while j < n and not raw[j].strip():
                    j += 1
                if j >= n:
                    clear()
                else:
                    nxt = raw[j]
                    if not (DOC_OUTER.match(nxt) or nxt.strip().startswith("#[")):
                        clear()
            i += 1
            continue

        # impl block
        if IMPL_PREFIX.match(line):
            parsed = consume_impl_header(raw, cleaned, i)
            if parsed is None:
                clear()
                i += 1
                continue
            header, open_line, open_col = parsed
            close_line, _ = find_matching_brace(cleaned, open_line, open_col)

            if is_trait_impl(header):
                # Skip the whole block — internal plumbing — but read what
                # `impl Default for X` puts in each field, for the defaults
                # of X's setters.
                dm = re.match(
                    r"impl\b.*?(?<![\w:])(?:(?:std|core)::default::)?Default\s+for\s+([A-Za-z_]\w*)\b",
                    _normalize_impl_header(header).strip(),
                    re.S,
                )
                if dm:
                    for li in range(open_line + 1, close_line):
                        if re.match(r"\s*fn\s+default\s*\(", cleaned[li]):
                            body = _fn_body(raw, cleaned, li)
                            lit = _struct_literal_inits(*body) if body else None
                            if lit is not None and not lit[1]:
                                default_inits_by_type[dm.group(1)] = lit[0]
                            break
                clear()
                i = close_line + 1
                continue

            target = extract_impl_target(header)
            methods = _parse_impl_body(
                raw, cleaned, open_line + 1, close_line - 1
            )
            group = "\n".join(doc_buf).strip()
            if group:
                for m in methods:
                    m.group = group
            parent = ensure_item(target) if target else None
            if parent is not None:
                parent.methods.extend(methods)
            clear()
            i = close_line + 1
            continue

        if PUB_TRAIT.match(line):
            name = PUB_TRAIT.match(line).group(1)
            sig, end_line, open_pos = consume_item_signature(raw, cleaned, i)
            members = []
            if open_pos is not None:
                members = _parse_impl_body(raw, cleaned, open_pos[0] + 1, end_line - 1, trait=True)
            item = Item(
                kind="trait", name=name, signature=sig.strip(),
                doc="\n".join(doc_buf).rstrip(), hidden=_is_hidden(attr_buf),
                cfg=_extract_cfgs(attr_buf), methods=members,
            )
            items.append(item)
            item_by_name[name] = item
            clear()
            i = end_line + 1
            continue

        if PUB_STRUCT.match(line):
            name = PUB_STRUCT.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line, open_pos = consume_item_signature(raw, cleaned, i)
            fields: list[StructField] = []
            restricted = False
            if open_pos is not None:
                fields, restricted = _parse_struct_fields(
                    raw, cleaned, open_pos[0] + 1, end_line - 1
                )
            item = Item(
                kind="struct",
                name=name,
                signature=sig.strip(),
                doc="\n".join(doc_buf).rstrip(),
                hidden=_is_hidden(attr_buf),
                cfg=_extract_cfgs(attr_buf),
                fields=fields,
                restricted_fields=restricted,
            )
            items.append(item)
            item_by_name[name] = item
            clear()
            i = end_line + 1
            continue

        if PUB_ENUM.match(line):
            name = PUB_ENUM.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line, open_pos = consume_item_signature(raw, cleaned, i)
            variants: list[EnumVariant] = []
            if open_pos is not None:
                open_line, _oc = open_pos
                variants = _parse_enum_variants(
                    raw, cleaned, open_line + 1, end_line - 1
                )
            item = Item(
                kind="enum",
                name=name,
                signature=sig.strip(),
                doc="\n".join(doc_buf).rstrip(),
                hidden=_is_hidden(attr_buf),
                cfg=_extract_cfgs(attr_buf),
                variants=variants,
            )
            items.append(item)
            item_by_name[name] = item
            clear()
            i = end_line + 1
            continue

        if PUB_TYPE.match(line):
            name = PUB_TYPE.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line = consume_stmt(raw, cleaned, i)
            items.append(
                Item(
                    kind="type",
                    name=name,
                    signature=sig.strip(),
                    doc="\n".join(doc_buf).rstrip(),
                    hidden=_is_hidden(attr_buf),
                    cfg=_extract_cfgs(attr_buf),
                )
            )
            clear()
            i = end_line + 1
            continue

        if PUB_CONST.match(line):
            name = PUB_CONST.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line = consume_stmt(raw, cleaned, i)
            items.append(
                Item(
                    kind="const",
                    name=name,
                    signature=sig.strip(),
                    doc="\n".join(doc_buf).rstrip(),
                    hidden=_is_hidden(attr_buf),
                    cfg=_extract_cfgs(attr_buf),
                )
            )
            clear()
            i = end_line + 1
            continue

        if PUB_FN.match(line):
            name = PUB_FN.match(line).group(1)  # type: ignore[union-attr]
            sig, end_line, _had_body = consume_fn_signature(raw, cleaned, i)
            items.append(
                Item(
                    kind="fn",
                    name=name,
                    signature=sig.strip(),
                    doc="\n".join(doc_buf).rstrip(),
                    hidden=_is_hidden(attr_buf),
                    cfg=_extract_cfgs(attr_buf),
                )
            )
            clear()
            i = end_line + 1
            continue

        if (
            line.startswith("pub use ")
            and any(_DOC_INLINE_RE.search(a) for a in attr_buf)
        ):
            sig, end_line = consume_stmt(raw, cleaned, i)
            for name, target in _inline_reexport_targets(path, sig):
                item = _declared_item(target, name)
                if item is not None and name not in item_by_name:
                    items.append(item)
                    item_by_name[name] = item
            clear()
            i = end_line + 1
            continue

        # Anything else (use, mod, private items…) — drop pending metadata.
        clear()
        i += 1

    # Drop `external` placeholder items that never received any methods —
    # they're types defined elsewhere that we don't care about. Also dropped,
    # unless this parse is the one fetching them: the items a
    # `#[doc(inline)]` re-export in another file documents.
    documented_elsewhere = (
        set() if keep_inlined else _inline_reexports().get(path.resolve(), set())
    )
    items = [
        it
        for it in items
        if (it.kind != "external" or it.methods)
        and it.name not in documented_elsewhere
    ]
    for it in items:
        it.default_inits = default_inits_by_type.get(it.name)
    _apply_defaults(items)
    return ParsedFile(
        module_name=module_name,
        file_path=path,
        header_doc=header_doc,
        cfg=cfg,
        items=items,
    )


# ----------------------------------------------------------------------------
# Widget registry — discover files, build name lookup
# ----------------------------------------------------------------------------


@dataclass
class Registry:
    files: list[Path]
    cfg_by_file: dict[Path, list[str]]
    type_to_file: dict[str, Path]  # lowercased type name -> file
    module_to_file: dict[str, Path]  # lowercased file stem -> file
    type_display: dict[Path, list[str]]  # file -> all exported type names
    widget_display: dict[Path, list[str]]  # file -> just the widget type(s)
    exported: set[str] = field(default_factory=set)  # names re-exported from lib.rs


def _stem_to_camel(stem: str) -> str:
    """`date_edit` -> `DateEdit`, `button` -> `Button`."""
    return "".join(part[:1].upper() + part[1:] for part in stem.split("_") if part)


def _is_test_file(p: Path) -> bool:
    return p.name == "tests.rs" or p.name.endswith("_tests.rs")


_EXPORT_TOKEN_RE = re.compile(r"[A-Z][A-Za-z0-9_]*")


def _parse_public_exports(lib_rs: Path) -> set[str]:
    """Return every type-ish name re-exported via `pub use ...;` in lib.rs.

    The crate root lists its public surface explicitly (no `::*` globs), so the
    CamelCase / SCREAMING tokens inside each `pub use` statement are exactly the
    publicly reachable type and const names. snake_case path segments are
    lowercase and so excluded by the leading-uppercase requirement.
    """
    if not lib_rs.exists():
        return set()
    text = lib_rs.read_text(encoding="utf-8")
    exported: set[str] = set()
    for m in re.finditer(r"\bpub\s+use\b(.*?);", text, re.DOTALL):
        exported.update(_EXPORT_TOKEN_RE.findall(m.group(1)))
    return exported


def _pick_widget_names(
    stem: str,
    pub_names: list[str],
    widget_impls: set[str],
    exported: set[str],
    nested: bool,
    is_widget: bool = True,
) -> list[str]:
    """Choose which names to surface for a file in `--list` / the catalog.

    For non-widget crates a catalog entry is simply a file's re-exported public
    type(s), preferring the one matching the file stem; a file with no re-exported
    type gets no page (this drops impl-split modules like `view/gestures_impl.rs`
    and internal helpers).

    For the widget crate a genuine widget is a pub type that both `impl Widget`
    and is re-exported. Nested submodule files have no fallback (keeps helpers
    like `HeaderCell` out); top-level files keep the lenient historical fallback.
    """
    camel = _stem_to_camel(stem)
    if not is_widget:
        candidates = [n for n in pub_names if n in exported]
        if camel in candidates:
            return [camel]
        return candidates

    candidates = [n for n in pub_names if n in widget_impls and n in exported]
    if camel in candidates:
        return [camel]
    if candidates:
        return candidates
    if nested:
        return []

    # Top-level fallback — preserve historical behaviour.
    widget_pub = [n for n in pub_names if n in widget_impls]
    if camel in widget_pub:
        return [camel]
    if widget_pub:
        return widget_pub
    if camel in pub_names:
        return [camel]
    return pub_names


def _collect_cfgs_from_aggregator(aggregator: Path, base: Path) -> dict[Path, list[str]]:
    """Parse an aggregator file (lib.rs, primitives.rs) and return
    file-path -> list of #[cfg(...)] attrs attached to its `pub mod` line."""
    out: dict[Path, list[str]] = {}
    if not aggregator.exists():
        return out
    raw = aggregator.read_text(encoding="utf-8").splitlines()
    pending: list[str] = []
    for line in raw:
        s = line.strip()
        if not s or s.startswith("//"):
            continue
        if s.startswith("#["):
            if re.search(r"#\[\s*cfg\s*\(", s):
                pending.append(s)
            continue
        m = re.match(r"(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(\w+)\s*;", s)
        if m:
            name = m.group(1)
            target = base / f"{name}.rs"
            if target.exists():
                out[target.resolve()] = list(pending)
            pending = []
            continue
        # Any other statement resets pending cfgs.
        pending = []
    return out


def build_registry() -> Registry:
    src = SPEC.src
    if not src.exists():
        raise SystemExit(f"{SPEC.crate} src not found at {src}")
    roots = SPEC.srcs

    # Recursive discovery so types defined in submodule directories are found
    # too. Shallow paths sort first so the conventional top-level file wins any
    # name/module collision. The key is the module path in the facade, so files
    # spread over a facade's member crates sort exactly as they did when they
    # were all in one crate.
    files = sorted(
        (
            p
            for root in roots
            for p in root.rglob("*.rs")
            if _is_scannable(p)
        ),
        key=lambda p: (len(_module_parts(p)), "/".join(_module_parts(p)), str(p)),
    )

    cfg_by_file: dict[Path, list[str]] = {}
    for root in roots:
        cfg_by_file.update(_collect_cfgs_from_aggregator(root / "lib.rs", root))
        if SPEC.is_widget:
            cfg_by_file.update(
                _collect_cfgs_from_aggregator(root / "primitives.rs", root / "primitives")
            )
            cfg_by_file.update(
                _collect_cfgs_from_aggregator(root / "animations.rs", root / "animations")
            )

    # Nested files inherit the cfg of their top-level ancestor module
    # (e.g. color_picker/swatch.rs inherits color_picker.rs's rich-text gate).
    for fp in files:
        rel = _rel_src(fp)
        if len(rel.parts) > 1 and fp.resolve() not in cfg_by_file:
            ancestor = (_src_root(fp) / f"{rel.parts[0]}.rs").resolve()
            inherited = cfg_by_file.get(ancestor)
            if inherited:
                cfg_by_file[fp.resolve()] = list(inherited)

    # The public surface is the facade's: a member's own `lib.rs` re-exports
    # nothing an app writes.
    exported = _parse_public_exports(src / "lib.rs")

    type_to_file: dict[str, Path] = {}
    module_to_file: dict[str, Path] = {}
    type_display: dict[Path, list[str]] = {}
    widget_display: dict[Path, list[str]] = {}
    type_re = re.compile(
        r"^\s*pub\s+(?:struct|enum|type|(?:unsafe\s+)?trait)\s+([A-Za-z_]\w*)",
        re.MULTILINE,
    )

    for fp in files:
        module_to_file.setdefault(fp.stem.lower(), fp)
        text = fp.read_text(encoding="utf-8")
        elsewhere = _inline_reexports().get(fp.resolve(), set())
        names = [
            m.group(1) for m in type_re.finditer(text)
            if m.group(1) not in elsewhere and not _declared_hidden(text, m.start())
        ]
        names += [n for n in _inline_homes(fp) if n not in names]
        type_display[fp] = names
        widget_impls = (
            {m.group(1) for m in WIDGET_IMPL_RE.finditer(text)} if SPEC.is_widget else set()
        )
        # `primitives/` and `animations/` are flat one-type-per-file collections,
        # like the top-level dir, so they keep the lenient fallback. Per-widget
        # submodule dirs use strict re-export filtering to drop internal helpers.
        rel_parts = _module_parts(fp)
        lenient = len(rel_parts) == 1 or (
            len(rel_parts) == 2 and rel_parts[0] in ("primitives", "animations")
        )
        widget_display[fp] = _pick_widget_names(
            fp.stem, names, widget_impls, exported, nested=not lenient,
            is_widget=SPEC.is_widget,
        )
        for name in names:
            type_to_file.setdefault(name.lower(), fp)

    return Registry(
        files=files,
        cfg_by_file=cfg_by_file,
        type_to_file=type_to_file,
        module_to_file=module_to_file,
        type_display=type_display,
        widget_display=widget_display,
        exported=exported,
    )


def resolve_name(reg: Registry, name: str) -> Path | None:
    key = name.lower()
    if key in reg.type_to_file:
        return reg.type_to_file[key]
    if key in reg.module_to_file:
        return reg.module_to_file[key]
    return None


class MissingCrateSource(Exception):
    """A `CRATE_SPECS` entry whose `src/` is not on disk in this checkout.

    Not every entry exists everywhere. The two external siblings are the
    standing case — `text-document` / `text-typeset` are crates.io packages
    that a consumer resolves and `cargo teksilo symbol` stages beside the
    teksilo crates, while a framework checkout has no `crates/text-document/`
    at all — and a partial or feature-gated checkout is the same shape.

    This is a plain `Exception` on purpose. `build_registry()` raises
    `SystemExit` for the *active* crate, which is right when the user named it
    with `--crate`; but `SystemExit` derives from `BaseException`, so the
    `except Exception` in `_crate_owners` never caught it and one absent crate
    took down every cross-crate lookup — exactly the case its comment claimed
    to tolerate.
    """


_registry_cache: dict[str, Registry] = {}


def _registry_for(key: str) -> Registry:
    """Build (and memoize) the `Registry` for a `CRATE_SPECS` key without
    disturbing the caller's module-global `SPEC`.

    `build_registry()` reads `SPEC` for the crate's `src/` path, its
    `is_widget` flag and its aggregator files, so building a second crate's
    registry means swapping `SPEC` in and back out again — the same
    save/restore dance `run_self_tests()` already does around the `data`
    crate check.
    """
    if key in _registry_cache:
        return _registry_cache[key]
    if not CRATE_SPECS[key].src.exists():
        raise MissingCrateSource(key)
    global SPEC
    prev = SPEC
    try:
        SPEC = CRATE_SPECS[key]
        reg = build_registry()
    finally:
        SPEC = prev
    _registry_cache[key] = reg
    return reg


def _crate_owners(name: str) -> list[str]:
    """Every `CRATE_SPECS` key whose registry resolves `name`, in declaration
    order.

    Used for the last-resort sweep in `_resolve_across_crates` and to report
    the alternatives when more than one crate defines the name. Building 30
    registries is only worth it on a miss, so every caller is on an error or
    a cross-crate path; `_registry_for` memoizes, so the sweep is paid once.
    """
    owners: list[str] = []
    for key in CRATE_SPECS:
        try:
            if resolve_name(_registry_for(key), name) is not None:
                owners.append(key)
        except Exception:
            # A crate whose source is absent (a partial checkout, a
            # feature-gated path) must not take the whole lookup down: it
            # just cannot own the name.
            continue
    return owners


def _cross_crate_hints(name: str, active_key: str, n: int = 5) -> list[str]:
    """Close matches for `name` across *every* queryable crate, each tagged
    with the `--crate` flag that reaches it.

    Drawing hints from the active crate alone is how `symbol ListModel` used
    to answer "Did you mean: splittermodel, model, list_source?" — three
    teksilo-widgets names, none of them the teksilo-data type the user asked
    for, and no mention that `--crate data` exists. A name that resolves
    exactly in another crate never reaches here (the sweep in
    `_resolve_across_crates` already returned it), so these really are typo
    candidates.
    """
    pool: dict[str, str] = {}
    for key in CRATE_SPECS:
        try:
            r = _registry_for(key)
        except Exception:
            continue
        for candidate in set(r.type_to_file) | set(r.module_to_file):
            pool.setdefault(candidate, key)
    return [
        m if pool[m] == active_key else f"{m} (--crate {pool[m]})"
        for m in difflib.get_close_matches(name.lower(), list(pool), n=n)
    ]


def _resolve_across_crates(
    reg: Registry, current_key: str, name: str
) -> tuple[Path | None, str, Registry]:
    """Resolve `name` against the active crate's registry first; on a miss,
    consult `UMBRELLA_REEXPORTS` for a name reachable through
    `teksilo::prelude`; on a second miss, sweep every crate in `CRATE_SPECS`.

    Returns `(file, crate_key_used, registry_used)`. The caller needs
    `registry_used` (not just `reg`) to look up the resolved file's cfg gates
    — a file resolved in another crate's registry has its `cfg_by_file` entry
    recorded there, not in `reg`.

    The sweep is the third step rather than the first because
    `UMBRELLA_REEXPORTS` is *authoritative* where the two disagree: 81 names
    (types and modules; 11 of them types)
    are defined in more than one crate, and for those the hand-maintained
    table names the one an app actually sees. `Theme` lives in teksilo-core,
    teksilo-tokens and teksilo-inspector; only the table knows that
    `teksilo::prelude::Theme` is teksilo-core's.

    The sweep exists because the table's premise — "reachable through
    `teksilo::prelude`" — is narrower than what a consumer can reach.
    `teksilo` also re-exports its peer crates as modules (`pub use
    teksilo_data as data;`), so `teksilo::data::ListModel` is perfectly
    reachable while `ListModel` is in no prelude and so was in no table.
    Asking for it printed `unknown widget 'ListModel'` with three unrelated
    teksilo-widgets suggestions — for an agent, indistinguishable from "this
    type does not exist", which is the failure mode this whole tool is built
    against. The skill has always advertised `cargo teksilo symbol ListModel`;
    the sweep is what makes that true, for 2247 names across 30 crates rather
    than for the ~100 hand-listed ones.
    """
    owner = UMBRELLA_REEXPORTS.get(name)
    if owner is not None and owner != current_key and name.lower() not in reg.type_to_file:
        # The active crate has no *type* of this name, so any hit it gives is a
        # module that merely shares the file stem (`code_editor/widget.rs` for
        # `Widget`, `rich_text/paint.rs` for `Paint`). The table names the type
        # an app actually sees, so ask its owner first.
        try:
            owner_reg = _registry_for(owner)
        except MissingCrateSource:
            owner_reg = None
        if owner_reg is not None and name.lower() in owner_reg.type_to_file:
            return owner_reg.type_to_file[name.lower()], owner, owner_reg
    fp = resolve_name(reg, name)
    if fp is not None:
        return fp, current_key, reg
    if owner is not None and owner != current_key:
        other_reg = _registry_for(owner)
        fp = resolve_name(other_reg, name)
        if fp is not None:
            return fp, owner, other_reg
    for key in _crate_owners(name):
        if key == current_key:
            continue
        other_reg = _registry_for(key)
        fp = resolve_name(other_reg, name)
        if fp is not None:
            return fp, key, other_reg
    return None, current_key, reg


# Proc-macro crates. CRATE_SPECS leaves them out, because their public
# surface is invocation syntax rather than types; the macro index below is
# what reads them.
PROC_MACRO_CRATES = (
    "teksilo-resources",
    "teksilo-macros",
    "teksilo-i18n-macros",
    "teksilo-telemetry-codegen",
)

_MACRO_RULES = re.compile(r"^\s*macro_rules!\s*([A-Za-z_]\w*)")
_PROC_FN = re.compile(r"^\s*pub\s+fn\s+([A-Za-z_]\w*)")


@dataclass
class MacroMatch:
    crate: str
    file: Path
    item: Item
    # The crate's `//!` doc, for a proc macro whose own doc defers to it.
    crate_doc: str


def _macro_arms(raw: list[str], cleaned: list[str], open_line: int, open_col: int) -> list[str]:
    """The matchers of a `macro_rules!` body, one line each: `(base = $base:literal, ...)`."""
    close_line, close_col = find_matching_brace(cleaned, open_line, open_col)
    text_raw: list[str] = []
    text_cln: list[str] = []
    for li in range(open_line, close_line + 1):
        lo = open_col + 1 if li == open_line else 0
        hi = close_col if li == close_line else len(cleaned[li])
        text_raw.append(raw[li][lo:hi])
        text_cln.append(cleaned[li][lo:hi])
    body_raw, body = "\n".join(text_raw), "\n".join(text_cln)
    arms: list[str] = []
    depth = 0
    start = None
    i = 0
    while i < len(body):
        c = body[i]
        if c in "([{":
            if depth == 0 and start is None:
                start = i
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0 and start is not None and body[i + 1:].lstrip().startswith("=>"):
                arm = re.sub(r"\s+", " ", body_raw[start:i + 1]).strip()
                arm = re.sub(r"([(\[{]) ", r"\1", re.sub(r" ([)\]}])", r"\1", arm))
                # `(@one ...)` arms are the macro's own recursion helpers,
                # not a form a caller writes.
                if not re.match(r"[(\[{]\s*@", arm):
                    arms.append(arm)
                start = None
                # Skip the arm's expansion: past `=>` to its closing bracket.
                j = body.index("=>", i) + 2
                while j < len(body) and body[j] not in "([{":
                    j += 1
                d = 0
                while j < len(body):
                    if body[j] in "([{":
                        d += 1
                    elif body[j] in ")]}":
                        d -= 1
                        if d == 0:
                            break
                    j += 1
                i = j
        i += 1
    return arms


def _scan_macros(path: Path, crate: str, want: str) -> list[MacroMatch]:
    """The exported macros of one file named `want`."""
    raw = path.read_text(encoding="utf-8").splitlines()
    cleaned = preprocess(raw)
    found: list[MacroMatch] = []
    doc: list[str] = []
    attrs: list[str] = []
    i = 0
    while i < len(raw):
        line = raw[i]
        m = DOC_OUTER.match(line)
        if m:
            doc.append(_doc_text(m))
            i += 1
            continue
        if ATTR_PREFIX.match(line):
            attr, end = consume_attribute(raw, cleaned, i)
            attrs.append(attr)
            i = end + 1
            continue
        joined = " ".join(attrs)
        mr = _MACRO_RULES.match(line)
        pf = _PROC_FN.match(line)
        name = sig = None
        if mr and "macro_export" in joined:
            name = mr.group(1)
            col = cleaned[i].find("{", mr.end())
            arms = _macro_arms(raw, cleaned, i, col) if col >= 0 else []
            sig = "\n".join(f"{name}!{arm}" for arm in arms) or f"{name}!(...)"
        elif pf and re.search(r"#\[\s*proc_macro_derive\s*\(\s*(\w+)", joined):
            name = re.search(r"#\[\s*proc_macro_derive\s*\(\s*(\w+)", joined).group(1)
            sig = f"#[derive({name})]"
        elif pf and re.search(r"#\[\s*proc_macro_attribute\b", joined):
            name = pf.group(1)
            sig = f"#[{name}(...)]"
        elif pf and re.search(r"#\[\s*proc_macro\s*\]", joined):
            name = pf.group(1)
            sig = f"{name}!(...)"
        if name is not None and name == want and not _is_hidden(attrs):
            found.append(MacroMatch(crate, path, Item(
                kind="macro", name=name, signature=sig,
                doc="\n".join(doc).rstrip(), cfg=_extract_cfgs(attrs),
            ), ""))
        doc = []
        attrs = []
        i += 1
    return found


def _find_macros(query: str) -> "tuple[str, list[MacroMatch]]":
    """Every exported macro named like `query` (`res`, `res!`, `#[derive(IntentKind)]`):
    the proc macros of `PROC_MACRO_CRATES` and the `#[macro_export]`
    `macro_rules!` of every queryable crate, `lib.rs` included.

    The type index cannot see either: proc-macro crates are not in
    `CRATE_SPECS`, and `#[macro_export]` macros mostly live in `lib.rs`, which
    the type index treats as an aggregator. `res!` and `compile_in_locales!`,
    the two macros the skill sends an app to for icons and locales, answered
    "unknown type" until this existed.
    """
    name = query.strip()
    m = re.fullmatch(r"#\[\s*derive\s*\(\s*(\w+)\s*\)\s*\]", name)
    if m:
        name = m.group(1)
    name = name.rstrip("!").removesuffix("()").rstrip("!")
    if not re.fullmatch(r"[A-Za-z_]\w*", name):
        return name, []
    dirs: list[tuple[str, Path]] = [(c, REPO_ROOT / "crates" / c / "src") for c in PROC_MACRO_CRATES]
    dirs += [root for spec in CRATE_SPECS.values() for root in _spec_roots(spec)]
    mentions = re.compile(rf"\b{re.escape(name)}\b")
    found: list[MacroMatch] = []
    seen: set[Path] = set()
    for crate, src in dirs:
        if not src.is_dir() or src.resolve() in seen:
            continue
        seen.add(src.resolve())
        for path in sorted(src.rglob("*.rs")):
            try:
                text = path.read_text(encoding="utf-8")
            except OSError:
                continue
            if "macro" not in text or not mentions.search(text):
                continue
            for hit in _scan_macros(path, crate, name):
                if crate in PROC_MACRO_CRATES and path.name == "lib.rs":
                    hit.crate_doc = _crate_doc(raw_text=text)
                found.append(hit)
    return name, found


def _crate_doc(raw_text: str) -> str:
    """A file's leading `//!` block."""
    out: list[str] = []
    started = False
    for line in raw_text.splitlines():
        m = DOC_INNER.match(line)
        if m:
            out.append(_doc_text(m))
            started = True
        elif started and line.strip():
            break
        elif started:
            out.append("")
    return "\n".join(out).strip()


def _macro_page(match: MacroMatch) -> ParsedFile:
    """A one-macro page: a line saying which crate, the crate doc where the
    macro's own doc defers to it, then the macro."""
    kind = {
        True: "a derive macro",
    }.get(match.item.signature.startswith("#[derive"), None)
    if kind is None:
        kind = "a procedural macro" if match.crate in PROC_MACRO_CRATES else "a `macro_rules!` macro"
    header = f"`{match.item.name}` is {kind} in `{match.crate}`."
    if match.crate_doc:
        header += "\n\n" + match.crate_doc
    return ParsedFile(match.file.stem, match.file, header, match.item.cfg, [match.item])


@dataclass
class MemberMatch:
    """A method, associated item or free function found by name."""
    crate_key: str
    file: Path
    cfg: list[str]
    owner: "Item | None"  # the type or trait it belongs to; None for a free fn
    member: Item


# More owners than this and a lookup lists `Type::name` candidates instead of
# printing every one: `new` alone has hundreds.
MEMBER_MATCH_LIMIT = 8


def _find_members(query: str) -> "tuple[str, list[MemberMatch]]":
    """Every public method, associated const/type or free function named like
    `query`, across every queryable crate.

    `query` may be `name`, `name()` or `Type::name`; the last keeps only the
    members of types (or traits) called `Type`. Returns the bare name and the
    matches, the crates in `CRATE_SPECS` order.

    A type lookup that misses lands here before it reports "unknown type": an
    agent asks for `subscribe_frame_tick` or `spawn_blocking` far more often
    than it knows which of 30 crates' types carries it, and "unknown type"
    reads exactly like "does not exist". Only files whose text defines the
    name are parsed, so the miss path stays fast.
    """
    owner_name = None
    name = query.strip()
    if name.endswith("()"):
        name = name[:-2]
    if "::" in name:
        owner_name, name = name.rsplit("::", 1)
        owner_name = owner_name.rsplit("::", 1)[-1]
    if not re.fullmatch(r"[A-Za-z_]\w*", name):
        return name, []
    defines = re.compile(rf"\b(?:fn|const|type|static)\s+{re.escape(name)}\b")
    matches: list[MemberMatch] = []
    seen: set[tuple[str, str, str]] = set()
    for key in CRATE_SPECS:
        try:
            reg = _registry_for(key)
        except Exception:
            continue
        for fp in reg.files:
            try:
                if not defines.search(fp.read_text(encoding="utf-8")):
                    continue
            except OSError:
                continue
            cfg = reg.cfg_by_file.get(fp.resolve(), [])
            pf = parse_file(fp, fp.stem, cfg)
            for it in pf.items:
                if it.hidden:
                    continue
                if it.kind in ("fn", "const", "type") and it.name == name and owner_name is None:
                    found = [(None, it)]
                else:
                    found = [
                        (it, m) for m in it.methods
                        if m.name == name and not m.hidden
                        and (owner_name is None or it.name == owner_name)
                    ]
                for owner, member in found:
                    dedup = (key, owner.name if owner else "", member.signature)
                    if dedup in seen:
                        continue
                    seen.add(dedup)
                    matches.append(MemberMatch(key, fp, cfg, owner, member))
    # A trait first: `on_tap` is a `WidgetBuilder` method on every widget,
    # and the few types with an inherent `on_tap` of their own are the
    # exceptions. The sort is stable, so the crate order holds otherwise.
    matches.sort(key=lambda m: not (m.owner is not None and m.owner.kind == "trait"))
    return name, matches


def _member_page(name: str, match: MemberMatch) -> ParsedFile:
    """A one-member page in the shape the formatters already render: the
    owner reduced to this member, and a header saying where the rest is."""
    crate = CRATE_SPECS[match.crate_key].crate
    if match.owner is None:
        what = {"fn": "a free function", "const": "a constant", "type": "a type alias"}[match.member.kind]
        header = (
            f"`{name}` is {what} in `{crate}` (`--crate {match.crate_key}`), "
            f"module `{match.file.stem}`."
        )
        return ParsedFile(match.file.stem, match.file, header, match.cfg, [match.member])
    owner = match.owner
    what = "trait" if owner.kind == "trait" else "type"
    header = (
        f"`{name}` is a member of the {what} `{owner.name}` in `{crate}` "
        f"(`--crate {match.crate_key}`), not a type. Look up `{owner.name}` "
        f"for the rest of it."
    )
    reduced = Item(
        kind="external", name=owner.name, signature="", doc="",
        cfg=owner.cfg, methods=[match.member],
    )
    return ParsedFile(match.file.stem, match.file, header, match.cfg, [reduced])


@dataclass
class VariantMatch:
    """An enum variant found by name."""
    crate_key: str
    file: Path
    cfg: list[str]
    enum: Item
    variant: EnumVariant


def _find_variants(query: str) -> "tuple[str, list[VariantMatch]]":
    """Every public enum with a variant named like `query`, across every
    queryable crate. `query` may be `Variant` or `Enum::Variant`; the last
    keeps only that enum.

    This is the last fallback of a name lookup, after types, macros and
    methods: `FixedColumnCount` is a variant of `GridSizing`, and an agent
    that read it in a signature or a doc has no reason to know which enum
    carries it. Only files with a line that starts with the name are parsed.
    """
    enum_name = None
    name = query.strip()
    if "::" in name:
        enum_name, name = name.rsplit("::", 1)
        enum_name = enum_name.rsplit("::", 1)[-1]
    if not re.fullmatch(r"[A-Za-z_]\w*", name):
        return name, []
    defines = re.compile(rf"^\s*{re.escape(name)}\b", re.M)
    matches: list[VariantMatch] = []
    seen: set[tuple[str, str]] = set()
    for key in CRATE_SPECS:
        try:
            reg = _registry_for(key)
        except Exception:
            continue
        for fp in reg.files:
            try:
                if not defines.search(fp.read_text(encoding="utf-8")):
                    continue
            except OSError:
                continue
            cfg = reg.cfg_by_file.get(fp.resolve(), [])
            for it in parse_file(fp, fp.stem, cfg).items:
                if it.kind != "enum" or it.hidden:
                    continue
                if enum_name is not None and it.name != enum_name:
                    continue
                for v in it.variants:
                    if v.name == name and (key, it.name) not in seen:
                        seen.add((key, it.name))
                        matches.append(VariantMatch(key, fp, cfg, it, v))
    return name, matches


def _variant_page(name: str, match: VariantMatch) -> ParsedFile:
    """The enum a variant belongs to, under a header saying so."""
    crate = CRATE_SPECS[match.crate_key].crate
    header = (
        f"`{name}` is a variant of `{match.enum.name}` in `{crate}` "
        f"(`--crate {match.crate_key}`), not a type."
    )
    return ParsedFile(match.file.stem, match.file, header, match.cfg, [match.enum])


def _variant_candidates(matches: "list[VariantMatch]") -> str:
    shown = [
        f"{m.enum.name}::{m.variant.name} (--crate {m.crate_key})" for m in matches[:20]
    ]
    more = f", and {len(matches) - len(shown)} more" if len(matches) > len(shown) else ""
    return ", ".join(shown) + more


def _member_candidates(name: str, matches: "list[MemberMatch]") -> str:
    """The `Type::name` forms that narrow a lookup with too many owners."""
    forms = []
    for m in matches:
        form = f"{m.owner.name}::{name}" if m.owner else f"{name} (free fn, {m.file.stem})"
        tagged = f"{form} (--crate {m.crate_key})"
        if tagged not in forms:
            forms.append(tagged)
    shown = forms[:20]
    more = f", and {len(forms) - len(shown)} more" if len(forms) > len(shown) else ""
    return ", ".join(shown) + more


# ----------------------------------------------------------------------------
# Import paths — where an app writes `use` for an item
# ----------------------------------------------------------------------------
#
# rustc does not help here. For a name that is not in scope it suggests no
# path through the umbrella's re-exports, none into a crate the app does not
# depend on, and none behind a disabled feature: `ObserverHandle`, `SceneView`
# and `ColumnFlow` all answered a bare "not found in this scope". So the
# paths are computed from the sources.
#
# Module-level statements are read line by line at their module's indent,
# which rustfmt makes reliable: a file module's items sit at column 0, an
# inline `mod x { … }` block's at the next four, and deeper lines are bodies.
# Names resolve one by one through `use` entries, public or private (a
# private `use` brings a name into scope for the module's own paths, which is
# how a crate split out of a facade reaches a lower crate's module under its
# old name), and through glob imports, which re-export every public name of
# their module (`pub mod primitives { pub use teksilo_widgets_base::primitives::*; }`).
# A path an app can write goes through public entries only.

# A `cfg` predicate, tagged with the package whose source declares it: the
# same feature name means different things in different crates.
_Cond = "tuple[str, str]"


@dataclass
class _UseEntry:
    """One name a `pub use` exports. `pub use a::b::C as D;` gives alias `D`
    and path `[a, b, C]`; a `self` in braces names the module itself."""
    alias: str
    path: list[str]
    module: "tuple[str, tuple[str, ...]]"  # (crate ident, module path) it sits in
    conds: "tuple[_Cond, ...]"
    hidden: bool


@dataclass
class _ModDecl:
    public: bool
    conds: "tuple[_Cond, ...]"
    inline: bool
    path_attr: "str | None" = None


@dataclass
class _ModInfo:
    decls: "dict[str, _ModDecl]" = field(default_factory=dict)
    uses: "list[_UseEntry]" = field(default_factory=list)
    # Names a non-public `use` brings into scope: they resolve the module's
    # own paths and export nothing.
    private_uses: "list[_UseEntry]" = field(default_factory=list)
    # Glob imports, by the module path they import from (alias `*`).
    globs: "list[_UseEntry]" = field(default_factory=list)
    private_globs: "list[_UseEntry]" = field(default_factory=list)
    # Public item name -> the cfgs on the item itself.
    defines: "dict[str, tuple[_Cond, ...]]" = field(default_factory=dict)


_IMPORT_ITEM = re.compile(
    r"^pub\s+(?:unsafe\s+|async\s+|const\s+(?=(?:unsafe\s+)?fn\b))*"
    r"(?:struct|enum|trait|type|fn|const|static|union)\s+([A-Za-z_]\w*)"
)
_IMPORT_MOD = re.compile(r"^(pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*([;{])")
_IMPORT_USE = re.compile(r"^(pub(?:\s*\([^)]*\))?\s+)?use\s")
_IMPORT_MACRO_RULES = re.compile(r"^macro_rules!\s*([A-Za-z_]\w*)")
_USE_TOKEN = re.compile(r"::|[{},*]|[A-Za-z_]\w*")


class _ImportState:
    """Everything parsed so far, shared by every lookup in one run."""

    def __init__(self) -> None:
        self.roots: dict[str, tuple[str, Path]] = {}
        # Member crate ident -> its facade's ident (`_member_crates`).
        self.facade_of: dict[str, str] = {}
        for spec in CRATE_SPECS.values():
            ident = spec.crate.replace("-", "_")
            self.roots[ident] = (spec.crate, spec.src)
            for package, src in _member_crates(spec.crate):
                member = package.replace("-", "_")
                self.roots[member] = (package, src)
                self.facade_of[member] = ident
        for crate in PROC_MACRO_CRATES:
            self.roots[crate.replace("-", "_")] = (crate, REPO_ROOT / "crates" / crate / "src")
        self.files: dict[tuple[str, tuple[str, ...]], "Path | None"] = {}
        self.mods: dict[tuple[str, tuple[str, ...]], _ModInfo] = {}
        self.parsed: set[Path] = set()
        self.all_parsed = False
        self.use_index: "dict[str, list[_UseEntry]] | None" = None
        # Every public glob import, collected with `use_index`.
        self.public_globs: "list[_UseEntry]" = []
        self.tomls: dict[str, dict] = {}
        self.closures: dict[frozenset, set[tuple[str, str]]] = {}


_IMPORTS: "_ImportState | None" = None


def _imports() -> _ImportState:
    global _IMPORTS
    if _IMPORTS is None:
        _IMPORTS = _ImportState()
    return _IMPORTS


def _module_file(ident: str, modpath: "tuple[str, ...]") -> "Path | None":
    """The file a module's body lives in, by the 2018 layout (`a/b.rs`), with
    `a/b/mod.rs` and `#[path]` accepted for crates that use them."""
    st = _imports()
    key = (ident, modpath)
    if key in st.files:
        return st.files[key]
    st.files[key] = None
    root = st.roots.get(ident)
    found: "Path | None" = None
    if root is not None:
        src = root[1]
        if not modpath:
            found = src / "lib.rs" if (src / "lib.rs").exists() else None
        else:
            decl = _module_info(ident, modpath[:-1]).decls.get(modpath[-1])
            if decl is not None and not decl.inline:
                parent = _module_file(ident, modpath[:-1])
                if decl.path_attr and parent is not None:
                    # Relative to the declaring file's directory, whatever
                    # kind of file that is (the reference's rule for a
                    # `#[path]` outside an inline module).
                    cand = parent.parent / decl.path_attr
                    found = cand if cand.exists() else None
                else:
                    base = src.joinpath(*modpath)
                    for cand in (base.with_suffix(".rs"), base / "mod.rs"):
                        if cand.exists():
                            found = cand
                            break
    st.files[key] = found
    return found


def _module_path_of_file(ident: str, path: Path) -> "tuple[str, ...] | None":
    root = _imports().roots.get(ident)
    if root is None:
        return None
    try:
        rel = path.resolve().relative_to(root[1].resolve())
    except ValueError:
        return None
    parts = list(rel.with_suffix("").parts)
    if parts == ["lib"]:
        return ()
    if parts and parts[-1] == "mod":
        parts = parts[:-1]
    return tuple(parts)


def _split_use_tree(
    text: str, globs: "list[list[str]] | None" = None
) -> "list[tuple[list[str], str]]":
    """`a::{b, c::D as E, self}` → [([a, b], b), ([a, c, D], E), ([a, self], a)].
    A glob or an `_` alias names nothing; the module path of each glob is
    appended to `globs` when it is given (`a::{b::*}` → [a, b])."""
    toks = _USE_TOKEN.findall(text)
    out: list[tuple[list[str], str]] = []
    pos = 0

    def tree(prefix: list[str]) -> None:
        nonlocal pos
        segs = list(prefix)
        while pos < len(toks):
            t = toks[pos]
            if t == "::":
                pos += 1
            elif t == "{":
                pos += 1
                while pos < len(toks) and toks[pos] != "}":
                    if toks[pos] == ",":
                        pos += 1
                        continue
                    tree(segs)
                pos += 1  # the `}`
                return
            elif t == "*":
                pos += 1
                if globs is not None:
                    globs.append(list(segs))
                return
            elif t in (",", "}"):
                break
            elif t == "as":
                pos += 1
                alias = toks[pos] if pos < len(toks) else "_"
                pos += 1
                if alias != "_" and segs:
                    out.append((segs, alias))
                return
            else:
                segs.append(t)
                pos += 1
        if len(segs) > len(prefix) or (segs and segs[-1] == "self"):
            name = segs[-2] if segs[-1] == "self" and len(segs) > 1 else segs[-1]
            out.append((segs, name))

    while pos < len(toks):
        if toks[pos] == ",":
            pos += 1
            continue
        tree([])
    return out


def _parse_module_file(ident: str, path: Path, modpath: "tuple[str, ...]") -> None:
    """Record the module decls, public `use`s and public items of a file's
    module and of every inline module inside it."""
    st = _imports()
    if path in st.parsed:
        return
    st.parsed.add(path)
    try:
        raw = path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return
    package = st.roots[ident][0]
    cleaned = preprocess(raw)
    stack: list[tuple[int, tuple[str, ...]]] = [(0, modpath)]
    st.mods.setdefault((ident, modpath), _ModInfo())
    attrs: list[str] = []
    i = 0
    while i < len(raw):
        line = cleaned[i]
        stripped = line.strip()
        indent = len(line) - len(line.lstrip())
        if not stripped or stripped.startswith("//"):
            i += 1
            continue
        while len(stack) > 1 and indent < stack[-1][0]:
            stack.pop()
        cur_indent, cur = stack[-1]
        if indent != cur_indent:
            attrs = []
            i += 1
            continue
        info = st.mods.setdefault((ident, cur), _ModInfo())
        if stripped.startswith("#["):
            attr, end = consume_attribute(raw, cleaned, i)
            attrs.append(attr)
            i = end + 1
            continue
        conds = tuple(
            (package, m.group(1).strip())
            for a in attrs
            for m in [re.match(r"#\[\s*cfg\s*\((.*)\)\s*\]$", a.strip(), re.S)]
            if m
        )
        test_only = any(c.replace(" ", "") in ("test", "all(test)") for _p, c in conds)
        m = _IMPORT_MOD.match(stripped)
        if m:
            name, opener = m.group(2), m.group(3)
            if test_only and opener == "{":
                close, _ = find_matching_brace(cleaned, i, line.index("{"))
                attrs = []
                i = close + 1
                continue
            public = bool(m.group(1)) and "(" not in m.group(1) and not test_only
            path_attr = next(
                (pm.group(1) for a in attrs for pm in [re.search(r'#\[\s*path\s*=\s*"([^"]+)"', a)] if pm),
                None,
            )
            info.decls[name] = _ModDecl(public, conds, opener == "{", path_attr)
            if opener == "{":
                stack.append((indent + 4, cur + (name,)))
                st.mods.setdefault((ident, cur + (name,)), _ModInfo())
            attrs = []
            i += 1
            continue
        m = _IMPORT_USE.match(stripped)
        if m:
            j = i
            while ";" not in cleaned[j] and j + 1 < len(raw):
                j += 1
            vis = m.group(1)
            if not test_only:
                public = bool(vis) and "(" not in vis
                body = " ".join(cleaned[k] for k in range(i, j + 1))
                body = body[body.index("use") + 3: body.rindex(";")]
                hidden = _is_hidden(attrs)
                globs: list[list[str]] = []
                names = info.uses if public else info.private_uses
                for segs, alias in _split_use_tree(body, globs):
                    names.append(_UseEntry(alias, segs, (ident, cur), conds, hidden))
                for segs in globs:
                    if segs:
                        (info.globs if public else info.private_globs).append(
                            _UseEntry("*", segs, (ident, cur), conds, hidden)
                        )
            attrs = []
            i = j + 1
            continue
        if not test_only:
            m = _IMPORT_ITEM.match(stripped)
            if m:
                info.defines[m.group(1)] = conds
            mm = _IMPORT_MACRO_RULES.match(stripped)
            if mm and any("macro_export" in a for a in attrs) and not _is_hidden(attrs):
                # `#[macro_export]` puts the macro at the crate root.
                st.mods.setdefault((ident, ()), _ModInfo()).defines[mm.group(1)] = conds
            for a in attrs:
                dm = re.search(r"proc_macro_derive\s*\(\s*(\w+)", a)
                if dm:
                    info.defines[dm.group(1)] = conds
        attrs = []
        i += 1


def _module_info(ident: str, modpath: "tuple[str, ...]") -> _ModInfo:
    st = _imports()
    key = (ident, modpath)
    if key not in st.mods:
        # A file module's own file, or else the ancestor file that holds it
        # as an inline block.
        for k in range(len(modpath), -1, -1):
            f = _module_file(ident, modpath[:k])
            if f is not None:
                _parse_module_file(ident, f, modpath[:k])
                if key in st.mods:
                    break
        st.mods.setdefault(key, _ModInfo())
    return st.mods[key]


def _use_index() -> "dict[str, list[_UseEntry]]":
    """Every public `use` entry of every known crate, keyed by the last
    segment it names (a `self` entry by its module's name)."""
    st = _imports()
    if st.use_index is None:
        for ident, (_crate, src) in st.roots.items():
            if not src.is_dir():
                continue
            for path in sorted(src.rglob("*.rs")):
                modpath = _module_path_of_file(ident, path)
                if modpath is None:
                    continue
                try:
                    text = path.read_text(encoding="utf-8")
                except OSError:
                    continue
                if "pub use" in text or "macro_export" in text:
                    _parse_module_file(ident, path, modpath)
        index: dict[str, list[_UseEntry]] = {}
        for info in list(st.mods.values()):
            for u in info.uses:
                last = u.path[-1]
                if last == "self":
                    last = u.path[-2] if len(u.path) > 1 else ""
                index.setdefault(last, []).append(u)
            st.public_globs.extend(info.globs)
        st.use_index = index
    return st.use_index


def _glob_exports(glob: _UseEntry, name: str, depth: int = 0) -> "tuple | None":
    """What `name` is through the glob import `glob`: the target of the
    public name `name` of the module it imports from, or None."""
    target = _resolve_use(glob, depth + 1)
    if target is None or target[0] != "module":
        return None
    return _lookup_name(target[1], target[2], name, True, depth + 1, public_only=True)


def _resolve_use(entry: _UseEntry, depth: int = 0) -> "tuple | None":
    """What a `pub use` entry names: ("item", ident, modpath, name) or
    ("module", ident, modpath, "")."""
    if depth > 12:
        return None
    st = _imports()
    ident, cur = entry.module
    segs = list(entry.path)
    first = segs[0]
    if first == "crate":
        cur, segs = (), segs[1:]
    elif first == "self":
        segs = segs[1:]
    elif first == "super":
        while segs and segs[0] == "super":
            cur, segs = cur[:-1], segs[1:]
    elif first not in _module_info(ident, cur).decls:
        info = _module_info(ident, cur)
        if first in st.roots:
            ident, cur, segs = first, (), segs[1:]
        elif not (
            any(u.alias == first for u in info.uses + info.private_uses)
            or info.globs
            or info.private_globs
        ):
            return None  # std, or a crate this tool does not read
    return _resolve_segments(ident, cur, segs, depth)


def _lookup_name(
    ident: str, cur: "tuple[str, ...]", seg: str, last: bool, depth: int,
    public_only: bool = False,
) -> "tuple | None":
    """What the name `seg` is in module `cur`: an item (only as the last
    segment of a path), a submodule, or what a `use` or a glob import brings
    in under that name. `public_only` keeps to the names the module exports,
    which is what a glob import of it sees."""
    if depth > 12:
        return None
    info = _module_info(ident, cur)
    if last and seg in info.defines:
        return ("item", ident, cur, seg)
    decl = info.decls.get(seg)
    if decl is not None and (decl.public or not public_only):
        return ("module", ident, cur + (seg,), "")
    for u in info.uses if public_only else info.uses + info.private_uses:
        if u.alias == seg:
            hit = _resolve_use(u, depth + 1)
            if hit is not None:
                return hit
    for g in info.globs if public_only else info.globs + info.private_globs:
        hit = _glob_exports(g, seg, depth)
        if hit is not None:
            return hit
    return None


def _resolve_segments(ident: str, cur: "tuple[str, ...]", segs: "list[str]", depth: int) -> "tuple | None":
    for k, seg in enumerate(segs):
        last = k == len(segs) - 1
        if seg == "self" and last:
            return ("module", ident, cur, "")
        hit = _lookup_name(ident, cur, seg, last, depth)
        if hit is None:
            return None
        if last:
            return hit
        if hit[0] != "module":
            return None
        ident, cur = hit[1], hit[2]
    return ("module", ident, cur, "")


# (root crate ident, path segments under it, conds, through a hidden re-export)
_RawPath = "tuple[str, tuple[str, ...], tuple[_Cond, ...], bool]"


def _module_paths(ident: str, modpath: "tuple[str, ...]", seen: "frozenset" = frozenset()) -> "list":
    key = (ident, modpath)
    if key in seen or len(seen) > 8:
        return []
    seen = seen | {key}
    out: list = []
    if not modpath:
        out.append((ident, (), (), False))
    else:
        decl = _module_info(ident, modpath[:-1]).decls.get(modpath[-1])
        if decl is not None and decl.public:
            for root, segs, conds, hidden in _module_paths(ident, modpath[:-1], seen):
                out.append((root, segs + (modpath[-1],), conds + decl.conds, hidden))
    name = modpath[-1] if modpath else ident
    for u in _use_index().get(name, []):
        target = _resolve_use(u)
        if target and target[0] == "module" and (target[1], target[2]) == key:
            for root, segs, conds, hidden in _module_paths(u.module[0], u.module[1], seen):
                out.append((root, segs + (u.alias,), conds + u.conds, hidden or u.hidden))
    for g in _imports().public_globs:
        target = _glob_exports(g, name)
        if target and target[0] == "module" and (target[1], target[2]) == key:
            for root, segs, conds, hidden in _module_paths(g.module[0], g.module[1], seen):
                out.append((root, segs + (name,), conds + g.conds, hidden or g.hidden))
    return out


def _item_raw_paths(ident: str, modpath: "tuple[str, ...]", name: str) -> "list":
    index = _use_index()  # also parses the files a `#[macro_export]` sits in
    # A cfg on the item itself holds whichever path reaches it.
    own = _module_info(ident, modpath).defines.get(name, ())
    out: list = []
    if name in _module_info(ident, modpath).defines:
        for root, segs, conds, hidden in _module_paths(ident, modpath):
            out.append((root, segs + (name,), conds, hidden))
    for u in index.get(name, []):
        if _resolve_use(u) == ("item", ident, modpath, name):
            for root, segs, conds, hidden in _module_paths(u.module[0], u.module[1]):
                out.append((root, segs + (u.alias,), conds + u.conds, hidden or u.hidden))
    for g in _imports().public_globs:
        if _glob_exports(g, name) == ("item", ident, modpath, name):
            for root, segs, conds, hidden in _module_paths(g.module[0], g.module[1]):
                out.append((root, segs + (name,), conds + g.conds, hidden or g.hidden))
    unique: dict = {}
    for root, segs, conds, hidden in out:
        unique.setdefault((root, segs), (root, segs, own + conds, hidden))
    return list(unique.values())


def _cargo_toml(crate: str) -> dict:
    """A crate's parsed Cargo.toml, `{}` when absent (a copied stage) or when
    Python predates `tomllib` (3.11): every feature then reads as one to turn
    on, which over-reports and never under-reports."""
    st = _imports()
    if crate not in st.tomls:
        try:
            import tomllib

            path = REPO_ROOT / "Cargo.toml" if crate == "" else REPO_ROOT / "crates" / crate / "Cargo.toml"
            st.tomls[crate] = tomllib.loads(path.read_text(encoding="utf-8"))
        except Exception:
            st.tomls[crate] = {}
    return st.tomls[crate]


def _dependency_specs(crate: str) -> "list[tuple[str, bool, bool, list[str]]]":
    """(dependency key, optional, default-features, features) for each normal
    dependency, target-specific ones included, `workspace = true` merged
    with the root's `[workspace.dependencies]`."""
    data = _cargo_toml(crate)
    tables = [data.get("dependencies", {})]
    tables += [t.get("dependencies", {}) for t in data.get("target", {}).values()]
    workspace = _cargo_toml("").get("workspace", {}).get("dependencies", {})
    out = []
    for table in tables:
        for key, spec in table.items():
            if isinstance(spec, str):
                spec = {}
            features = list(spec.get("features", []))
            default = spec.get("default-features", spec.get("default_features", True))
            if spec.get("workspace"):
                base = workspace.get(key, {})
                if isinstance(base, dict):
                    features += base.get("features", [])
                    default = base.get("default-features", default)
            out.append((key, bool(spec.get("optional")), bool(default), features))
    return out


def _feature_closure(extra: "frozenset[str]" = frozenset()) -> "set[tuple[str, str]]":
    """The (crate, feature) pairs an app depending on `teksilo` with its
    default features, plus `extra`, ends up compiling with."""
    st = _imports()
    if extra in st.closures:
        return st.closures[extra]
    enabled = {("teksilo", "default")} | {("teksilo", f) for f in extra}
    compiled = {"teksilo"}
    changed = True
    while changed:
        changed = False
        size = (len(enabled), len(compiled))
        for crate in list(compiled):
            feats = _cargo_toml(crate).get("features", {})
            optional = {k for k, opt, _d, _f in _dependency_specs(crate) if opt}
            for c, f in list(enabled):
                if c != crate:
                    continue
                if f in optional:
                    compiled.add(f)
                for e in feats.get(f, []):
                    if e.startswith("dep:"):
                        compiled.add(e[4:])
                    elif "/" in e:
                        dep, sub = e.split("/", 1)
                        if not dep.endswith("?"):
                            compiled.add(dep)
                        enabled.add((dep.rstrip("?"), sub))
                    else:
                        enabled.add((crate, e))
            for dep, opt, default, dep_feats in _dependency_specs(crate):
                if not opt:
                    compiled.add(dep)
                if dep in compiled:
                    if default:
                        enabled.add((dep, "default"))
                    enabled.update((dep, f) for f in dep_feats)
        changed = size != (len(enabled), len(compiled))
    st.closures[extra] = enabled
    return enabled


def _cfg_holds(expr: str, features: "set[str]") -> "bool | None":
    """Whether a `cfg` holds with `features` on: True, False, or None when it
    depends on more than features (a target, `debug_assertions`)."""
    e = expr.strip()
    m = re.fullmatch(r'feature\s*=\s*"([^"]+)"', e)
    if m:
        return m.group(1) in features
    m = re.fullmatch(r"(any|all|not)\s*\((.*)\)", e, re.S)
    if not m:
        return None
    parts, depth, start = [], 0, 0
    inner = m.group(2)
    for i, c in enumerate(inner + ","):
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
        elif c == "," and depth == 0:
            if inner[start:i].strip():
                parts.append(inner[start:i])
            start = i + 1
    vals = [_cfg_holds(p, features) for p in parts]
    if m.group(1) == "not":
        return None if not vals or vals[0] is None else not vals[0]
    if m.group(1) == "any":
        return True if any(v is True for v in vals) else (None if None in vals else False)
    return False if any(v is False for v in vals) else (None if None in vals else True)


def _cond_needs(cond: "_Cond") -> "str | None":
    """What an app does for a cfg to hold, or None when a default build of
    the umbrella crate already satisfies it."""
    crate, expr = cond

    def of(closure: "set[tuple[str, str]]") -> "set[str]":
        return {f for c, f in closure if c == crate}

    holds = _cfg_holds(expr, of(_feature_closure()))
    if holds:
        return None
    if holds is False:
        umbrella = [f for f in _cargo_toml("teksilo").get("features", {}) if f != "default"]
        if crate == "teksilo":
            # The umbrella's own cfg already names its features.
            turn_on = list(dict.fromkeys(re.findall(r'feature\s*=\s*"([^"]+)"', expr)))
            narrow = turn_on
        else:
            turn_on = [f for f in umbrella if _cfg_holds(expr, of(_feature_closure(frozenset([f])))) is True]
            # The narrowest: a candidate that turns on no other candidate.
            narrow = [
                f for f in turn_on
                if not any(("teksilo", g) in _feature_closure(frozenset([f])) for g in turn_on if g != f)
            ] or turn_on
        if turn_on:
            joined = " or ".join(f"`{f}`" for f in narrow)
            plural = "feature" if len(narrow) == 1 else "features"
            return f"teksilo's {joined} {plural}"
        feats = list(dict.fromkeys(re.findall(r'feature\s*=\s*"([^"]+)"', expr)))
        if feats:
            joined = " or ".join(f"`{f}`" for f in feats)
            return f"`{crate}`'s {joined} feature" + ("s" if len(feats) > 1 else "")
    return f"`cfg({expr})`"


def _definition_module(ident: str, modpath: "tuple[str, ...]", name: str) -> "tuple[str, ...]":
    """The module that defines `name`: the file's module, or an inline
    `mod x { … }` inside that file (`pub mod codes { pub const … }`)."""
    todo = [modpath]
    while todo:
        mp = todo.pop(0)
        info = _module_info(ident, mp)
        if name in info.defines:
            return mp
        todo.extend(mp + (n,) for n, d in info.decls.items() if d.inline)
    return modpath


def import_paths(ident: str, modpath: "tuple[str, ...]", name: str) -> "list[dict]":
    """Every public path to an item, best first: through the umbrella crate,
    then fewest requirements, the prelude, the shortest."""
    st = _imports()
    ranked = []
    for root, segs, conds, hidden in _item_raw_paths(ident, modpath, name):
        if root in st.facade_of:
            # A member crate's own path: the facade re-exports every public
            # module of it, and is the crate an app depends on.
            continue
        needs: list[str] = []
        for c in conds:
            n = _cond_needs(c)
            if n and n not in needs:
                needs.append(n)
        ranked.append({
            "path": "::".join((root,) + segs),
            # Named directly in the prelude, so `use teksilo::prelude::*`
            # brings it in (`prelude::macos::…` it does not).
            "prelude": root == "teksilo" and len(segs) == 2 and segs[0] == "prelude",
            "needs": needs,
            "hidden": hidden,
            # The package to add to `[dependencies]` when teksilo does not
            # re-export it; None through the umbrella crate.
            "dependency": None if root == "teksilo" else st.roots[root][0],
        })
    ranked.sort(key=lambda r: (
        r["dependency"] is not None,
        r["hidden"],
        len(r["needs"]),
        not r["prelude"],
        r["path"].count("::"),
        r["path"],
    ))
    return ranked


def _item_location(path: Path) -> "tuple[str, tuple[str, ...]] | None":
    """(crate ident, module path) of a source file."""
    st = _imports()
    resolved = path.resolve()
    for ident, (_crate, src) in st.roots.items():
        try:
            resolved.relative_to(src.resolve())
        except (ValueError, OSError):
            continue
        modpath = _module_path_of_file(ident, path)
        if modpath is not None:
            return ident, modpath
    return None


def import_line(path: Path, item: Item) -> "str | None":
    """The `**Import:**` line for an item defined in `path`, in Markdown."""
    if item.hidden or item.kind not in ("struct", "enum", "trait", "type", "const", "fn", "macro"):
        return None
    loc = _item_location(item.source or path)
    if loc is None:
        return None
    ident, modpath = loc
    name = item.name
    modpath = () if item.kind == "macro" else _definition_module(ident, modpath, name)
    paths = import_paths(ident, modpath, name)
    crate = _imports().roots[ident][0]
    if crate in dict(_member_crates(SPEC.crate)):
        # A member of the facade: the crate an app depends on is the facade.
        crate = SPEC.crate
    if not paths:
        return (
            f"**Import:** none — `{name}` is public in a private module of "
            f"`{crate}` and nothing re-exports it."
        )
    best = paths[0]
    text = f"**Import:** `use {best['path']};`"
    extra: list[str] = []
    if best["prelude"]:
        extra.append("in `teksilo::prelude::*`")
    if best["dependency"]:
        extra.append(f"add `{best['dependency']}` to `[dependencies]`: teksilo does not re-export it")
    if best["needs"]:
        extra.append("needs " + " and ".join(best["needs"]))
    if extra:
        text += " — " + "; ".join(extra) + "."
    return text


# ----------------------------------------------------------------------------
# Formatters
# ----------------------------------------------------------------------------


def _fmt_cfg(cfg: list[str]) -> str:
    return " ".join(cfg)


def format_markdown(pf: ParsedFile) -> str:
    out: list[str] = []
    # A link target: forward slashes on every platform.
    rel = (
        pf.file_path.relative_to(REPO_ROOT) if REPO_ROOT in pf.file_path.parents else pf.file_path
    ).as_posix()
    out.append(f"# `{pf.module_name}.rs`")
    out.append("")
    out.append(f"> Source: [{rel}]({rel})")
    if pf.cfg:
        out.append(f"> cfg: `{_fmt_cfg(pf.cfg)}`")
    out.append("")

    if pf.header_doc:
        out.append(pf.header_doc.rstrip())
        out.append("")

    _emit_items_md(pf.items, out, source=pf.file_path)

    see_also = _see_also(pf)
    if see_also:
        out.extend(["## See also", "", *see_also, ""])

    return "\n".join(out).rstrip() + "\n"


# A style protocol taken by a builder: `.style(style: impl SliderStyle)`, a
# path-qualified `impl teksilo_core::styles::TabStyle`, or a stored
# `Rc<dyn TabStyle>`.
STYLE_TRAIT_RE = re.compile(r"\b(?:impl|dyn)\s+(?:\w+::)*([A-Z]\w*Style)\b")


def _see_also(pf: ParsedFile) -> list[str]:
    """The other lookups a file's API depends on, as Markdown bullets.

    The listing holds inherent methods only, so two things a widget is
    configured through never appear in it: the `WidgetBuilder` methods every
    widget takes through a blanket impl (`on_tap`, `context_menu`,
    `focusable`, the `access_*` overrides), and the methods of a style
    protocol, which decide what a custom style can draw at all. A reader who
    plans from the listing alone assumes both. Only the lookup output gets
    this section; the catalog pages link the rustdoc instead.
    """
    structs = {it.name for it in pf.items if it.kind == "struct"}
    # `impl Widget for X` can live in a submodule beside the file (`view/`
    # beside `view.rs`), so the directory of the same name is read too.
    sources = [pf.file_path]
    submodules = pf.file_path.with_suffix("")
    if submodules.is_dir():
        sources += sorted(submodules.rglob("*.rs"))
    widgets: set[str] = set()
    for source in sources:
        text = source.read_text(encoding="utf-8")
        widgets |= {m.group(1) for m in WIDGET_IMPL_RE.finditer(text)}
    widgets &= structs

    defined_here = {it.name for it in pf.items if it.kind == "trait"}
    signatures = [it.signature for it in pf.items]
    signatures += [m.signature for it in pf.items for m in it.methods]
    styles = {
        m.group(1) for sig in signatures for m in STYLE_TRAIT_RE.finditer(sig)
    } - defined_here

    bullets: list[str] = []
    if widgets and "WidgetBuilder" not in defined_here:
        names = ", ".join(f"`{name}`" for name in sorted(widgets))
        one = len(widgets) == 1
        bullets.append(
            f"- {names} {'is a widget' if one else 'are widgets'}, so "
            f"{'it also takes' if one else 'they also take'} the `WidgetBuilder` "
            "methods this listing leaves out: event handlers (`on_tap`, `on_key`, "
            "`context_menu`, …), `focusable`, `cursor` and the `access_*` "
            "overrides. Look up `WidgetBuilder` for them."
        )
    for style in sorted(styles):
        bullets.append(
            f"- `{style}` is the protocol a custom style implements, and a custom "
            f"style can draw only what its methods allow. Look up `{style}`."
        )
    return bullets


def _emit_anchor(anchors: "dict[int, str] | None", item: Item, out: list[str]) -> None:
    """The catalog's table of contents links here: an empty anchor before the
    heading, which mdBook and GitHub both keep (GitHub prefixes its id and
    still follows the link)."""
    if anchors and id(item) in anchors:
        out.append(f'<a id="{anchors[id(item)]}"></a>')
        out.append("")


def _variant_payload(v: EnumVariant) -> str:
    """What a variant carries, after its name: `{ key: Key, … }`, `(u32)` or
    `= 2`; empty for a plain unit variant."""
    return v.shape[len(v.name):].strip() if v.shape.startswith(v.name) else ""


def _emit_items_md(
    items: list[Item],
    out: list[str],
    anchors: "dict[int, str] | None" = None,
    source: "Path | None" = None,
    skip_hidden: bool = False,
) -> None:
    """Render the struct/enum/type/const/fn items of a file as Markdown.

    Shared by `format_markdown` (the `--format md` output) and
    `format_catalog_markdown` (the mdBook catalog pages) so both render the API
    surface identically. The catalog passes `anchors`, the ids its table of
    contents links to, keyed by `id()` of each item and method, and
    `skip_hidden`: a published page leaves `#[doc(hidden)]` items and methods
    out, as rustdoc does, where the maintainer's `--format md` marks them.
    """
    for it in items:
        if skip_hidden and it.hidden:
            continue
        if (
            skip_hidden
            and it.kind == "external"
            and all(m.hidden for m in it.methods)
        ):
            continue
        if it.kind == "external":
            # Type defined elsewhere, but has methods in this file.
            _emit_anchor(anchors, it, out)
            out.append(f"## `impl {it.name}`  *(methods defined in this file)*")
            out.append("")
            _emit_methods_md(it, out, anchors, skip_hidden)
            continue

        flags: list[str] = []
        if it.hidden:
            flags.append("hidden")
        if it.cfg:
            flags.append(_fmt_cfg(it.cfg))
        flags_str = f"  *({'; '.join(flags)})*" if flags else ""

        _emit_anchor(anchors, it, out)
        if it.kind == "struct":
            out.append(f"## `pub struct {it.name}`{flags_str}")
        elif it.kind == "enum":
            out.append(f"## `pub enum {it.name}`{flags_str}")
        elif it.kind == "trait":
            out.append(f"## `pub trait {it.name}`{flags_str}")
        elif it.kind == "type":
            out.append(f"## `pub type {it.name}`{flags_str}")
        elif it.kind == "const":
            out.append(f"## `pub const {it.name}`{flags_str}")
        elif it.kind == "fn":
            out.append(f"## `pub fn {it.name}(...)`{flags_str}")
        elif it.kind == "macro":
            shown = it.signature if it.signature.startswith("#[") else f"{it.name}!"
            out.append(f"## `{shown}`{flags_str}")
        out.append("")

        imported = import_line(source, it) if source is not None else None
        if imported:
            out.append(imported)
            out.append("")

        if it.doc:
            out.append(it.doc.rstrip())
            out.append("")

        if it.kind == "struct":
            out.append("```rust")
            out.append(f"{it.signature} {{ /* fields */ }}"
                       if "{" not in it.signature and not it.signature.rstrip().endswith(";")
                       else it.signature)
            out.append("```")
            out.append("")
        elif it.kind == "trait":
            out.extend(["```rust", f"{it.signature} {{ /* associated items below */ }}", "```", ""])
        elif it.kind == "enum":
            out.append("```rust")
            out.append(f"{it.signature} {{ /* variants */ }}")
            out.append("```")
            out.append("")
        elif it.kind == "macro":
            out.extend(["```rust", it.signature, "```", ""])
        elif it.kind in ("type", "const", "fn"):
            out.append("```rust")
            sig = it.signature
            if it.kind == "fn" and not sig.rstrip().endswith(";"):
                sig = sig + ";"
            out.append(sig)
            out.append("```")
            out.append("")

        if it.kind == "struct" and it.fields:
            out.append("### Fields")
            out.append("")
            for f in it.fields:
                doc = f.doc.replace("\n", " ").strip()
                line = f"- **`{f.name}`**: `{f.type}`"
                out.append(f"{line} — {doc}" if doc else line)
            if it.restricted_fields:
                out.append("")
                out.append("Other fields are not public.")
            out.append("")

        if it.kind == "enum" and it.variants:
            out.append("### Variants")
            out.append("")
            for v in it.variants:
                doc = v.doc.replace("\n", " ").strip()
                line = f"- **`{v.name}`**"
                payload = _variant_payload(v)
                if payload:
                    line += f" `{payload}`"
                out.append(f"{line} — {doc}" if doc else line)
            out.append("")

        if it.methods:
            _emit_methods_md(it, out, anchors, skip_hidden)


def _impl_group_title(doc: str) -> "tuple[str | None, str]":
    """The heading and the introduction for a group of methods, from the doc
    of their `impl` block: its opening `# Heading` when it has one."""
    lines = doc.strip().split("\n")
    if lines and re.match(r"#{1,6}\s", lines[0]):
        title: "str | None" = lines[0].lstrip("#").strip()
        body = "\n".join(lines[1:]).strip()
    else:
        # No heading: the doc introduces its methods under the current one.
        title, body = None, doc.strip()
    return title, _demote_headings(body, 3) if body else ""


def _emit_methods_md(
    it: Item,
    out: list[str],
    anchors: "dict[int, str] | None" = None,
    skip_hidden: bool = False,
) -> None:
    plain = "### Associated items" if it.kind == "trait" else "### Methods"
    current: "str | None" = None
    headed = False
    for m in it.methods:
        if skip_hidden and m.hidden:
            continue
        if m.group != current:
            current = m.group
            title, body = _impl_group_title(m.group) if m.group else (None, "")
            if title:
                # A block whose doc opens with a heading is a section of its own.
                out += [f"### {title}", ""]
                headed = True
            elif not headed or not m.group:
                out += [plain, ""]
                headed = True
            if body:
                out += [body, ""]
        _emit_anchor(anchors, m, out)
        flags: list[str] = []
        if m.hidden:
            flags.append("hidden")
        if m.cfg:
            flags.append(_fmt_cfg(m.cfg))
        flags_str = f"  *({'; '.join(flags)})*" if flags else ""
        # Collapse multi-line signatures onto one line: a `#### `...`` heading is
        # an inline-code span, so a wrapped signature (e.g. a long `composite_tooltip(
        # …, impl Widget + 'static)`) would leave the span unclosed and break the
        # heading's rendering.
        sig = " ".join(m.signature.split())
        default_str = f" (default: `{m.default}`)" if m.default else ""
        out.append(f"#### `{sig}`{flags_str}{default_str}")
        out.append("")
        if m.doc:
            out.append(m.doc.rstrip())
            out.append("")


def format_text(pf: ParsedFile) -> str:
    out: list[str] = []
    out.append(f"=== {pf.module_name}.rs ===")
    out.append(f"Path: {pf.file_path}")
    if pf.cfg:
        out.append(f"cfg: {_fmt_cfg(pf.cfg)}")
    out.append("")
    if pf.header_doc:
        out.append(pf.header_doc.rstrip())
        out.append("")

    for it in pf.items:
        if it.kind == "external":
            out.append(f"--- impl {it.name} (methods defined in this file) ---")
        else:
            tag = it.kind
            flags = []
            if it.hidden:
                flags.append("hidden")
            if it.cfg:
                flags.append(_fmt_cfg(it.cfg))
            fs = f" [{'; '.join(flags)}]" if flags else ""
            out.append(f"--- {tag} {it.name}{fs} ---")
            imported = import_line(pf.file_path, it)
            if imported:
                out.append("  import: " + re.sub(r"\*\*Import:\*\* ", "", imported).replace("`", ""))
            if it.doc:
                out.append(_indent(it.doc, "  "))
            if it.signature:
                out.append(f"  {it.signature.strip()}")

        if it.fields:
            out.append("  fields:")
            for f in it.fields:
                line = f"    - {f.name}: {f.type}"
                out.append(f"{line} — {f.doc.splitlines()[0]}" if f.doc else line)
            if it.restricted_fields:
                out.append("    (other fields are not public)")

        if it.variants:
            out.append("  variants:")
            for v in it.variants:
                payload = _variant_payload(v)
                label = f"{v.name} {payload}" if payload else v.name
                if v.doc:
                    out.append(f"    - {label}: {v.doc.splitlines()[0]}")
                else:
                    out.append(f"    - {label}")

        if it.methods:
            out.append("  methods:")
            group: "str | None" = None
            for m in it.methods:
                if m.group and m.group != group:
                    title, body = _impl_group_title(m.group)
                    out.append(f"    [{title or body.splitlines()[0]}]")
                group = m.group
                flags = []
                if m.hidden:
                    flags.append("hidden")
                if m.cfg:
                    flags.append(_fmt_cfg(m.cfg))
                fs = f" [{'; '.join(flags)}]" if flags else ""
                default_str = f"  (default: {m.default})" if m.default else ""
                out.append(f"    • {m.signature.strip()}{fs}{default_str}")
                if m.doc:
                    out.append(_indent(m.doc, "      "))
        out.append("")

    return "\n".join(out).rstrip() + "\n"


def _indent(s: str, prefix: str) -> str:
    return "\n".join(prefix + line for line in s.splitlines())


def format_json(pfs: list[ParsedFile]) -> str:
    def imports_of(path: Path, it: Item) -> "list[dict] | None":
        if it.hidden or it.kind not in ("struct", "enum", "trait", "type", "const", "fn", "macro"):
            return None
        loc = _item_location(it.source or path)
        if loc is None:
            return None
        modpath = () if it.kind == "macro" else _definition_module(loc[0], loc[1], it.name)
        return import_paths(loc[0], modpath, it.name)

    def item_to_dict(it: Item, path: "Path | None" = None) -> dict:
        return {
            "kind": it.kind,
            "name": it.name,
            "signature": it.signature,
            "doc": it.doc,
            "hidden": it.hidden,
            "cfg": it.cfg,
            "variants": [v.__dict__ for v in it.variants],
            "fields": [f.__dict__ for f in it.fields],
            "restricted_fields": it.restricted_fields,
            "default": it.default or None,
            "methods": [item_to_dict(m) for m in it.methods],
            "group": it.group,
            # Public paths, best first; null for a member or a hidden item.
            "imports": imports_of(path, it) if path is not None else None,
        }

    payload = [
        {
            "module": pf.module_name,
            "file": str(pf.file_path),
            "cfg": pf.cfg,
            "header_doc": pf.header_doc,
            "items": [item_to_dict(it, pf.file_path) for it in pf.items],
        }
        for pf in pfs
    ]
    return json.dumps(payload, indent=2)


# ----------------------------------------------------------------------------
# mdBook catalog generator
#
# Emits one Markdown page per widget into a book sub-directory (default
# `docs/widgets/`), a grouped `index.md`, and patches the auto-generated region
# of `docs/SUMMARY.md`. Each page deep-links to the widget's rustdoc module page
# so the mdBook "discovery" layer and the rustdoc "API reference" layer compose.
# ----------------------------------------------------------------------------


SUMMARY_BEGIN = "<!-- BEGIN GENERATED WIDGETS -->"
SUMMARY_END = "<!-- END GENERATED WIDGETS -->"

# Non-canonical preview densities, as `suffix -> heading label`.
#
# `Compact` is canonical and carries no suffix, so `img/<slug>.png` never
# moves; every other density is additive and lands beside it. This table is
# the Python half of `teksilo_preview::PreviewPass::image_suffix` — the two
# sides never call each other, they only have to agree on the filename, so a
# change to one is a change to both.
DENSITY_IMAGE_SUFFIXES: list[tuple[str, str]] = [
    ("-comfortable", "Comfortable"),
    ("-touch", "Touch"),
]


def _density_image_stem(stem: str) -> str:
    """`button-touch` -> `button`; a stem with no density suffix is itself.

    Used to tell a legitimate per-density variant apart from an orphan when
    reporting stale images.
    """
    for suffix, _ in DENSITY_IMAGE_SUFFIXES:
        if stem.endswith(suffix):
            return stem[: -len(suffix)]
    return stem

# Prepended to every generated page so they satisfy the SPDX pre-commit hook
# (the catalog Markdown is committed). Matches the repo's `.md` header style.
_MD_SPDX_HEADER = [
    "<!-- SPDX-License-Identifier: MPL-2.0 -->",
    "<!-- SPDX-FileCopyrightText: 2026 FernTech -->",
    "",
]

_OVERVIEW = REPO_ROOT / "docs" / "widgets-overview.md"
_OV_SECTION_RE = re.compile(r"^#{2,3}\s+(.+?)(?:\s+[—-].*)?$")
# A link into the facade's own source or into a member crate's
# (`crates/teksilo-widgets-controls/src/button.rs`): either way the key is the
# path inside the crate, which a file keeps when it moves to a member.
_OV_LINK_RE = re.compile(r"\]\([^)]*crates/teksilo-widgets(?:-[a-z0-9]+)*/src/([^)\s]+?\.rs)[^)]*\)")


def _overview_category_map() -> "tuple[dict[str, str], list[str]]":
    """Parse docs/widgets-overview.md into {src-relative-path -> section} plus the
    section order. This is the single source of truth for catalog grouping, so the
    catalog index matches the hand-maintained overview (data-collection views land
    under "Data-driven widgets", buttons under "Buttons", etc.)."""
    mapping: dict[str, str] = {}
    order: list[str] = []
    if not _OVERVIEW.exists():
        return mapping, order
    cur: str | None = None
    for ln in _OVERVIEW.read_text(encoding="utf-8").splitlines():
        s = ln.strip()
        if s.startswith("#"):
            m = _OV_SECTION_RE.match(s)
            if m:
                name = m.group(1).strip()
                if name.lower() in ("cross-references", "styling status"):
                    cur = None
                else:
                    cur = name
                    if cur not in order:
                        order.append(cur)
            continue
        if cur and s.startswith("- "):
            for lm in _OV_LINK_RE.finditer(ln):
                mapping[lm.group(1)] = cur
    return mapping, order


def _catalog_title(reg: "Registry", pf: ParsedFile) -> str:
    """Human-facing title for a widget page (its primary widget type name)."""
    names = reg.widget_display.get(pf.file_path) or []
    if names:
        return names[0]
    return _stem_to_camel(pf.module_name)


def _catalog_category(fp: Path, overview: "dict[str, str] | None" = None) -> str:
    """Group label for a catalog file. The widget crate prefers the section it
    appears under in widgets-overview.md; other crates group by directory."""
    parts = _module_parts(fp)
    if SPEC.is_widget:
        if overview:
            hit = overview.get(_rel_src(fp).as_posix())
            if hit:
                return hit
        if len(parts) == 1:
            return "Other"  # top-level file not in the overview
        top = parts[0]
        return {
            "primitives": "Layout primitives",
            "animations": "Animations",
        }.get(top, f"{_stem_to_camel(top)} (submodule)")
    # Non-widget crate: top-level files share one group; submodules group by dir.
    if len(parts) == 1:
        return SPEC.group
    return _stem_to_camel(parts[0])


def _build_slugs(parsed: list[ParsedFile]) -> dict[Path, str]:
    """Stable, collision-free page slugs. Top-level files keep their clean stem
    (`button`, `list_model`); a genuine stem collision across directories falls
    back to the dir-prefixed path (`notification_log`)."""
    slugs: dict[Path, str] = {}
    used: set[str] = {"index"}  # reserved for the catalog landing page
    for pf in parsed:
        slug = pf.module_name
        if slug in used:
            slug = "_".join(_module_parts(pf.file_path))
        while slug in used:  # still collides (e.g. a top-level index.rs)
            slug = f"{slug}_"
        used.add(slug)
        slugs[pf.file_path] = slug
    return slugs


def _rustdoc_module_url(
    api_base: "str | None", fp: Path, api_dir: "Path | None" = None
) -> str:
    """rustdoc module-index URL for a catalog file, e.g.
    `button.rs` -> `<base>/teksilo_widgets/button/index.html`.

    `api_base` of `None` means the active crate's docs.rs base, which is the
    committed form; pass `--api-base ../api` to emit book-relative links
    directly instead.

    With a built rustdoc tree (`api_dir`) the URL falls back to the nearest
    ancestor module that actually has a page — covering private `mod`s and
    cfg-gated modules that rustdoc omits. Without it, nested files (other than the
    widget crate's public `primitives/` & `animations/`) link to their top-level
    module as a best-effort guess.

    A file of a member crate links to the module it is in the facade
    (`_module_parts`), since the facade inlines it.
    """
    parts = _module_parts(fp)

    base = SPEC.docs_rs if api_base is None else api_base

    def url(ps: list[str]) -> str:
        tail = "/".join([SPEC.rustdoc, *ps, "index.html"])
        return f"{base.rstrip('/')}/{tail}"

    if api_dir is not None:
        cand = list(parts)
        while cand:
            disk = Path(api_dir) / SPEC.rustdoc / Path(*cand) / "index.html"
            if disk.exists():
                return url(cand)
            cand = cand[:-1]
        return url([])

    if len(parts) >= 2 and not (SPEC.is_widget and parts[0] in ("primitives", "animations")):
        parts = parts[:1]
    return url(parts)


_MODULE_PARTS: "dict[tuple[str, Path], list[str]]" = {}


def _module_parts(fp: Path) -> "list[str]":
    """The module path of a source file in the active crate: what its page's
    rustdoc link, category, slug fallback and listing order are read from.

    A file of the crate itself: its path under `src`, as always. A file of a
    member crate (`_member_crates`): the public, not hidden module path of the
    facade that reaches its module, preferring the one that spells its path
    inside its crate, which is what a module that kept its name has. A module
    the facade does not re-export publicly falls back to that path too, as a
    private module of a single crate does."""
    key = (SPEC.crate, fp)
    cached = _MODULE_PARTS.get(key)
    if cached is not None:
        return cached
    parts = list(_rel_src(fp).with_suffix("").parts)
    if _src_root(fp) != SPEC.src:
        loc = _item_location(fp)
        facade = SPEC.crate.replace("-", "_")
        found = {
            segs for root, segs, _conds, hidden in (_module_paths(*loc) if loc else [])
            if root == facade and not hidden
        }
        if found and tuple(parts) not in found:
            parts = list(min(found, key=lambda s: (len(s), s)))
    _MODULE_PARTS[key] = parts
    return parts


def _first_sentence(text: str, limit: int = 160) -> str:
    """First sentence of a doc, for a brief: its first prose paragraph (not a
    heading, not code), joined across the lines it was wrapped on, up to the
    first full stop that ends a sentence. Joining matters: read line by line,
    a sentence wrapped before its full stop was cut at the line's end."""
    para: list[str] = []
    fenced = False
    for line in text.splitlines():
        s = line.strip()
        if s.startswith("```") or s.startswith("~~~"):
            fenced = not fenced
            if para:
                break
            continue
        if fenced:
            continue
        if not s or s.startswith("#"):
            if para:
                break
            continue
        para.append(s)
    joined = " ".join(para)
    sentence = joined
    in_code = False
    for i, ch in enumerate(joined):
        if ch == "`":
            in_code = not in_code
        elif (
            ch == "."
            and not in_code
            and (i + 1 == len(joined) or joined[i + 1] == " ")
            and not re.search(r"(?:\be\.g|\bi\.e|\betc|\bvs|\bcf)$", joined[:i])
        ):
            sentence = joined[:i]
            break
    sentence = sentence.strip()
    if _rendered_len(sentence) > limit:
        # At a word boundary outside any link, and never inside a code span
        # left open.
        cut = _cut_rendered(sentence, limit - 1).rstrip(",;:—- ")
        if cut.count("`") % 2:
            cut = cut[: cut.rindex("`")].rstrip(",;:—- ")
        sentence = cut + "…"
    return sentence


# A Markdown link in doc text: inline `[label](target)`, full reference
# `[label][ref]`, or a backticked shortcut reference `` [`X`] `` (the
# rustdoc intra-doc form). A reader sees the label only.
_LINK_SPAN_RE = re.compile(
    r"\[([^\]]+)\]\([^)]*\)|\[([^\]]+)\]\[[^\]]*\]|\[(`[^`\]]+`)\](?![(\[])"
)


def _link_spans(text: str) -> "list[tuple[int, int, int, int]]":
    """(start, end, label start, label end) of each link in `text`."""
    out = []
    for m in _LINK_SPAN_RE.finditer(text):
        g = next(i for i in (1, 2, 3) if m.group(i) is not None)
        out.append((m.start(), m.end(), m.start(g), m.end(g)))
    return out


def _rendered_len(text: str) -> int:
    """The length of `text` as read: a link counts as its label, so where its
    target points (which a module move rewrites) does not change a brief."""
    return len(text) - sum((e - s) - (le - ls) for s, e, ls, le in _link_spans(text))


def _cut_rendered(text: str, budget: int) -> str:
    """The longest prefix of `text` that ends at a space outside every link
    and whose rendered length (`_rendered_len`) stays within `budget`, the
    space excluded; the prefix up to the last such space when the text is
    plain, exactly as cutting the raw text at `budget` characters did."""
    spans = _link_spans(text)
    hidden = [False] * len(text)
    inside = [False] * len(text)
    for s, e, ls, le in spans:
        for i in range(s, e):
            inside[i] = True
            hidden[i] = not ls <= i < le
    shown = 0
    end = len(text)
    for i, ch in enumerate(text):
        if not hidden[i]:
            if shown == budget:
                end = i
                break
            shown += 1
    head = text[:end]
    for i in range(len(head) - 1, -1, -1):
        if head[i] == " " and not inside[i]:
            return head[:i]
    return head


# Doc text swept from Rust source carries link targets that don't resolve inside
# the mdBook catalog: rustdoc intra-doc links (`[`X`](crate::..)`, `[`X`](Self::..)`,
# `[`X`](self)`, bare `[`X`](TreeView)`, and the reference form `[`X`]` + `[`X`]:
# crate::X`) and repo-relative file links (`[x](../crates/..)`, `[x](locales/..)`).
# A catalog page is prose plus the single rustdoc-API link we add ourselves, so we
# KEEP only web URLs, in-page anchors, and our own `../api/...` link, and reduce
# every other link to plain inline code.
_INLINE_LINK_RE = re.compile(r"\[([^\]]+)\]\(([^)]+)\)")
# A reference definition is a whole line: the label, the target, and at most a
# quoted or parenthesised title. A line that goes on with prose after the
# target is not one, whatever it starts with: rustfmt wraps doc comments, so a
# line can begin `[`X`]: the form a ...` in the middle of a sentence.
_REF_DEF_RE = re.compile(
    r"^(\s*)\[([^\]]+)\]:\s*(\S+)(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^)]*\)))?\s*$"
)


def _as_code(label: str) -> str:
    label = label.strip()
    if label.startswith("`") and label.endswith("`"):
        return label
    return f"`{label}`"


def _catalog_keep_target(target: str) -> bool:
    """A link target that resolves inside the catalog as-is."""
    t = target.strip()
    return (
        t.startswith("#")
        or t.startswith("../api/")
        # The page's own preview image, written next to it by
        # `teksilo-widgets-previewer --export-docs`.
        or t.startswith("img/")
        or t.startswith("mailto:")
        or "://" in t
    )


def _clean_catalog_links(md: str) -> str:
    """Reduce non-resolvable links in catalog doc text to plain inline code."""
    # Pass 1: drop reference DEFINITIONS we can't keep; remember their labels.
    # As in CommonMark, a definition cannot interrupt a paragraph: it follows a
    # blank line, the start of the text, or another definition.
    dropped: set[str] = set()
    kept: list[str] = []
    after_break = True
    for ln in md.split("\n"):
        m = _REF_DEF_RE.match(ln) if after_break else None
        if m:
            if not _catalog_keep_target(m.group(3)):
                dropped.add(m.group(2).strip())
                continue
        else:
            after_break = not ln.strip()
        kept.append(ln)
    md = "\n".join(kept)

    # Pass 2: inline links — keep web/anchor/api, strip the rest to code.
    def repl(m: "re.Match[str]") -> str:
        if _catalog_keep_target(m.group(2)):
            return m.group(0)
        return _as_code(m.group(1))

    md = _INLINE_LINK_RE.sub(repl, md)

    # Pass 3: shortcut / collapsed usages of the dropped labels -> code
    # (but not `[label](...)` inline or `[label][ref]` full-reference forms).
    for lbl in dropped:
        code = _as_code(lbl)
        md = md.replace(f"[{lbl}][]", code)
        md = re.sub(re.escape(f"[{lbl}]") + r"(?![\(\[])", code, md)
    # Pass 4: any remaining rustdoc shortcut link `[`X`]` (a backticked label with
    # no inline target and no reference definition) -> plain code, so the brackets
    # don't leak into the rendered book. A definition kept in pass 1 (a web
    # target) keeps its label; prose that merely starts like one does not.
    def shortcut_to_code(ln: str) -> str:
        m = _REF_DEF_RE.match(ln)
        if m and _catalog_keep_target(m.group(3)):
            return ln
        return re.sub(r"\[(`[^`\]]+`)\](?![\(\[])", r"\1", ln)

    return "\n".join(shortcut_to_code(ln) for ln in md.split("\n"))


_RECEIVER_RE = re.compile(r"^(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?(?:mut\s+)?self\b")


def _top_level_split(text: str, sep: str = ",") -> list[str]:
    """Split `text` at `sep` outside (), <> and [], reading `->` as one token."""
    parts, depth, cur, i = [], 0, [], 0
    while i < len(text):
        if text.startswith("->", i):
            cur.append("->")
            i += 2
            continue
        ch = text[i]
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1
        if ch == sep and depth == 0:
            parts.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
        i += 1
    if "".join(cur).strip():
        parts.append("".join(cur).strip())
    return parts


def _split_fn_signature(sig: str) -> "tuple[str, str, str] | None":
    """`(name, params, return type)` of a `fn` signature, on one line; `None`
    for anything else. The return type is empty for a function returning
    nothing, and stops before a `where` clause. `_fn_generics` gives the
    generic parameters the name is followed by."""
    sig = " ".join(sig.split())
    m = re.search(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", sig)
    if not m:
        return None
    name, i = m.group(1), m.end()
    if i < len(sig) and sig[i] == "<":
        depth = 0
        while i < len(sig):
            if sig.startswith("->", i):
                i += 2
                continue
            if sig[i] == "<":
                depth += 1
            elif sig[i] == ">":
                depth -= 1
                if depth == 0:
                    i += 1
                    break
            i += 1
    if i >= len(sig) or sig[i] != "(":
        return None
    depth, start = 0, i
    while i < len(sig):
        if sig[i] == "(":
            depth += 1
        elif sig[i] == ")":
            depth -= 1
            if depth == 0:
                break
        i += 1
    params = sig[start + 1 : i].strip()
    _GENERICS[sig] = sig[m.end() : start].strip()
    rest = sig[i + 1 :].strip()
    ret = ""
    if rest.startswith("->"):
        ret = re.split(r"\s+where\s|\s*[{;]\s*$", rest[2:].strip())[0].strip()
    return name, params, ret


# The generic parameters `_split_fn_signature` found after each name, by the
# one-line signature.
_GENERICS: dict[str, str] = {}


def _fn_generics(sig: str) -> str:
    """`<T: Clone>` of a `fn` signature, or empty."""
    one = " ".join(sig.split())
    if one not in _GENERICS:
        _split_fn_signature(one)
    return _GENERICS.get(one, "")


# The groups of a type's members in the catalog's table of contents, in the
# order they are listed: how to make one first, as Qt's reference lists its
# constructors first.
_FN_GROUPS = (
    "Constructors",
    "Builder methods",
    "Methods",
    "Associated functions",
    "Constants and types",
)

_ASSOC_CONST_RE = re.compile(r"^(?:pub(?:\([^)]*\))?\s+)?const\s+([A-Za-z_][A-Za-z0-9_]*)\s*:\s*([^=;]+)")
_ASSOC_TYPE_RE = re.compile(r"^(?:pub(?:\([^)]*\))?\s+)?type\s+([A-Za-z_][A-Za-z0-9_]*)")


def _member_row(m: Item, type_name: str) -> "tuple[str, str, str] | None":
    """`(group, what the table shows, its type)` of member `m`: for a function
    its name, generics and parameters without the receiver, and its return
    type; for an associated constant or type, its name and declared type."""
    one = " ".join(m.signature.split())
    c = _ASSOC_CONST_RE.match(one)
    if c and " fn " not in f" {one} ":
        return "Constants and types", c.group(1), c.group(2).strip()
    t = _ASSOC_TYPE_RE.match(one)
    if t:
        return "Constants and types", t.group(1), "type"
    g = _fn_group(m, type_name)
    if g is None:
        return None
    group, shown, ret = g
    name = _split_fn_signature(m.signature)[0]
    return group, f"{name}{_fn_generics(m.signature)}({shown})", ret


def _fn_group(m: Item, type_name: str) -> "tuple[str, str, str] | None":
    """`(group, params without the receiver, return type)` of method `m`."""
    split = _split_fn_signature(m.signature)
    if split is None:
        return None
    _, params, ret = split
    args = _top_level_split(params)
    receiver = bool(args) and bool(_RECEIVER_RE.match(args[0]) or args[0].startswith("self:"))
    shown = ", ".join(args[1:] if receiver else args)
    names_self = re.search(rf"\b(?:Self|{re.escape(type_name)})\b", ret) is not None
    if not receiver:
        group = "Constructors" if names_self else "Associated functions"
    elif ret == "Self" and re.match(r"^(?:mut\s+)?self\b", args[0]):
        group = "Builder methods"
    else:
        group = "Methods"
    return group, shown, ret


def _slug_id(text: str) -> str:
    return re.sub(r"[^a-z0-9_]+", "-", text.lower()).strip("-")


def _catalog_anchors(pf: ParsedFile) -> "dict[int, str]":
    """An id for each item and each method the table of contents links to,
    keyed by `id()`: `<type>` and `<type>-<method>`, lowercase, made unique."""
    anchors: dict[int, str] = {}
    used: set[str] = set()

    def unique(base: str) -> str:
        cand, n = base, 2
        while cand in used:
            cand, n = f"{base}-{n}", n + 1
        used.add(cand)
        return cand

    for it in pf.items:
        anchors[id(it)] = unique(_slug_id(it.name) or "item")
        for m in it.methods:
            split = _split_fn_signature(m.signature)
            one = " ".join(m.signature.split())
            other = _ASSOC_CONST_RE.match(one) or _ASSOC_TYPE_RE.match(one)
            mname = split[0] if split else (other.group(1) if other else m.name)
            anchors[id(m)] = unique(f"{_slug_id(it.name)}-{_slug_id(mname)}")
    return anchors


def _cell(text: str) -> str:
    """Text for a Markdown table cell: a pipe would end the cell."""
    return text.replace("|", "\\|")


def _catalog_contents(pf: ParsedFile, title: str, anchors: "dict[int, str]") -> list[str]:
    """The page's table of contents, as Qt's class reference opens: its
    public types, then each type's public functions, constructors first, each
    name linking to its entry under the API reference."""
    out: list[str] = []
    kinds = {"struct": "struct", "enum": "enum", "trait": "trait", "type": "type",
             "const": "const", "fn": "fn"}
    listed = [it for it in pf.items if it.kind in kinds and not it.hidden]
    if len(listed) > 1:
        out += ["## Public types", "", "| Kind | Name |", "| ---: | :--- |"]
        for it in listed:
            brief = _first_sentence(it.doc) if it.doc else ""
            link = f"[`{it.name}`](#{anchors[id(it)]})"
            out.append(f"| `{kinds[it.kind]}` | {link}{' — ' + _cell(brief) if brief else ''} |")
        out.append("")

    with_fns = [it for it in pf.items if it.methods and not it.hidden]
    with_fns.sort(key=lambda it: it.name != title)  # stable: the page's type first
    tables: list[str] = []
    for it in with_fns:
        groups: dict[str, list[str]] = {g: [] for g in _FN_GROUPS}
        for m in it.methods:
            if m.hidden:
                continue
            row = _member_row(m, it.name)
            if row is None:
                continue
            group, shown, ret = row
            call = f"[`{_cell(shown)}`](#{anchors[id(m)]})"
            groups[group].append(f"| {('`' + _cell(ret) + '`') if ret else ''} | {call} |")
        if not any(groups.values()):
            continue
        # One table per type, as Qt lists a class's functions, so the columns
        # line up down the page; each group opens with a row naming it.
        tables += [f"### `{it.name}`", "", "| Returns | Function |", "| ---: | :--- |"]
        for group in _FN_GROUPS:
            if groups[group]:
                tables.append(f"| | **{group}** |")
                tables += groups[group]
        tables.append("")
    if tables:
        out += ["## Public functions", ""] + tables
    return out


def _demote_headings(md: str, by: int) -> str:
    """Push the Markdown headings of `md` down `by` levels, outside code fences:
    a module doc's `# Sizing` belongs under the page's own sections."""
    lines, fenced = [], False
    for ln in md.split("\n"):
        if ln.lstrip().startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and re.match(r"^#{1,6}\s", ln):
            ln = "#" * by + ln
            ln = re.sub(r"^#{7,}", "######", ln)
        lines.append(ln)
    return "\n".join(lines)


def _split_brief(doc: str) -> "tuple[str, str]":
    """The first paragraph of a module doc, and the rest."""
    doc = doc.strip("\n")
    parts = re.split(r"\n\s*\n", doc, maxsplit=1)
    return parts[0], (parts[1] if len(parts) > 1 else "")


def format_catalog_markdown(
    pf: ParsedFile,
    *,
    title: str,
    slug: str,
    api_base: "str | None",
    img_dir: Path,
    api_dir: "Path | None" = None,
) -> str:
    """Render one widget's mdBook catalog page."""
    out: list[str] = list(_MD_SPDX_HEADER)
    out.append(f"# {title}")
    out.append("")

    if (img_dir / f"{slug}.png").exists():
        out.append(f"![{title} preview](img/{slug}.png)")
        out.append("")

    if pf.cfg:
        out.append(f"> Available under: `{_fmt_cfg(pf.cfg)}`")
        out.append("")

    anchors = _catalog_anchors(pf)
    brief, details = _split_brief(pf.header_doc) if pf.header_doc else ("", "")
    if brief:
        out.append(brief.rstrip())
        out.append("")

    out += _catalog_contents(pf, title, anchors)

    if details.strip():
        out.append("## Detailed description")
        out.append("")
        out.append(_demote_headings(details.rstrip(), 2))
        out.append("")

    density_images = [
        (suffix, label)
        for suffix, label in DENSITY_IMAGE_SUFFIXES
        if (img_dir / f"{slug}{suffix}.png").exists()
    ]
    if density_images:
        out.append("## Density")
        out.append("")
        out.append(
            "The picture above is the widget at `TargetDensity::Compact`, the "
            "mouse-and-keyboard ladder. Below is the same subject on the same "
            "canvas with only the ladder changed, so what moves is the density "
            "and nothing else — where the subject no longer fits, that is what "
            "the denser targets cost it at that size. "
            "See `docs/density-and-targets.md`."
        )
        out.append("")
        for suffix, label in density_images:
            out.append(f"**{label}**")
            out.append("")
            out.append(f"![{title} at {label} density](img/{slug}{suffix}.png)")
            out.append("")

    out.append("## API reference")
    out.append("")
    out.append(
        f"📖 [Full rustdoc API for this module]"
        f"({_rustdoc_module_url(api_base, pf.file_path, api_dir)})"
    )
    out.append("")
    _emit_items_md(pf.items, out, anchors, source=pf.file_path, skip_hidden=True)

    # The module header + item docs were swept from rustdoc-style source, so they
    # carry links that don't resolve in the book — reduce them to plain code.
    return _clean_catalog_links("\n".join(out).rstrip()) + "\n"


def format_catalog_index(
    reg: "Registry", parsed: list[ParsedFile], slugs: dict[Path, str]
) -> str:
    """The catalog landing page: every widget grouped by category, with a brief."""
    overview, ov_order = _overview_category_map()
    groups: dict[str, list[tuple[str, str, str]]] = {}
    for pf in parsed:
        cat = _catalog_category(pf.file_path, overview)
        title = _catalog_title(reg, pf)
        brief = _clean_catalog_links(_first_sentence(pf.header_doc))
        groups.setdefault(cat, []).append((title, slugs[pf.file_path], brief))

    # Order by the overview's section order, then any remaining groups (submodule
    # helpers, uncategorised) alphabetically.
    ordered = [c for c in ov_order if c in groups]
    ordered += sorted(c for c in groups if c not in ordered)

    out: list[str] = list(_MD_SPDX_HEADER)
    out.append(f"# {SPEC.title}")
    out.append("")
    noun = "widget" if SPEC.is_widget else "type"
    out.append(
        f"Every public {noun} in `{SPEC.crate}`, grouped by category. Each page "
        "links to its full rustdoc API reference."
    )
    out.append("")
    for cat in ordered:
        out.append(f"## {cat}")
        out.append("")
        for title, slug, brief in sorted(groups[cat], key=lambda t: t[0].lower()):
            line = f"- [{title}]({slug}.md)"
            if brief:
                line += f" — {brief}"
            out.append(line)
        out.append("")
    return "\n".join(out).rstrip() + "\n"


def _summary_block(
    reg: "Registry", parsed: list[ParsedFile], slugs: dict[Path, str], md_subdir: str
) -> str:
    """The auto-generated `docs/SUMMARY.md` region for the active crate: an
    `Overview` link followed by one alphabetically-sorted chapter per type (flat,
    so the static `# <title>` part header in SUMMARY.md groups them)."""
    lines = [SPEC.marker_begin, f"- [Overview]({md_subdir}/index.md)"]
    for pf in sorted(parsed, key=lambda p: _catalog_title(reg, p).lower()):
        title = _catalog_title(reg, pf)
        lines.append(f"- [{title}]({md_subdir}/{slugs[pf.file_path]}.md)")
    lines.append(SPEC.marker_end)
    return "\n".join(lines)


def book_subdir(out_dir: Path, book_src: Path) -> "str | None":
    """`out_dir` as a book-relative posix path, or `None` when it is outside
    the book source.

    `SUMMARY.md` is the book's table of contents and every link in it resolves
    against the book source root (`docs/`, per `book.toml`'s `src`). A run that
    writes its pages anywhere else — a scratch directory used to diff a
    regeneration, say — has produced nothing the book contains, so patching
    `SUMMARY.md` from it can only point chapters at a directory that is not
    there. `mdbook build` is a pre-commit gate, so the next person to run it
    fails for a reason that has nothing to do with their change.

    This replaced an `out_dir.name` fallback, which made that silent and
    plausible: a run into `/tmp/gen` rewrote a whole generated region to
    `- [Overview](gen/index.md)` and twenty-one sibling links, all valid-looking
    and all dead.

    Resolves both sides first, so a symlinked scratch path or a relative
    `--md-dir` is judged by where it actually lands.
    """
    try:
        return out_dir.resolve().relative_to(book_src.resolve()).as_posix()
    except (ValueError, OSError):
        return None


def patch_summary(summary_path: Path, block: str, begin: str, end: str) -> bool:
    """Replace the `begin`..`end` marked region of SUMMARY.md with `block`.
    Returns False if the markers are absent (caller then prints guidance)."""
    text = summary_path.read_text(encoding="utf-8")
    if begin not in text or end not in text:
        return False
    pre = text[: text.index(begin)]
    post = text[text.index(end) + len(end):]
    summary_path.write_text(pre + block + post, encoding="utf-8")
    return True


def merge_submodule_items(reg: "Registry", pf: ParsedFile) -> ParsedFile:
    """Fold a widget's submodule types into its own page.

    A widget laid out as `foo.rs` + `foo/` keeps helpers in the directory, and
    those files get no page of their own (they carry no `impl Widget`). But some
    of what lives there is genuinely public API re-exported from `lib.rs` —
    `segmented_control/id.rs`'s `SegmentId`, `tab_widget/id.rs`'s `TabId`. Those
    belong on the parent widget's page rather than nowhere at all.

    Only re-exported names are merged, so internal helpers stay out, and a type
    the parent file already documents is never duplicated.
    """
    sub_dir = pf.file_path.parent / pf.file_path.stem
    if not sub_dir.is_dir():
        return pf

    have = {item.name for item in pf.items}
    extra: list[Item] = []
    for sub in sorted(sub_dir.glob("*.rs")):
        if sub.name in SKIP_FILES or _is_test_file(sub):
            continue
        # A submodule that earns its own page (it declares a re-exported
        # `impl Widget` type, like `tab_widget/bar.rs`'s `TabBar`) is
        # documented there — merging it here too would duplicate it.
        if reg.widget_display.get(sub):
            continue
        sub_pf = parse_file(sub, sub.stem, reg.cfg_by_file.get(sub.resolve(), []))
        for item in sub_pf.items:
            if item.name in have or item.name not in reg.exported:
                continue
            have.add(item.name)
            extra.append(item)

    if not extra:
        return pf
    return ParsedFile(
        module_name=pf.module_name,
        file_path=pf.file_path,
        header_doc=pf.header_doc,
        cfg=pf.cfg,
        items=pf.items + extra,
    )


_SPLIT_IMPL_TEXT: "dict[Path, str]" = {}


def merge_split_impls(reg: "Registry", pf: ParsedFile) -> ParsedFile:
    """Fold into each type of `pf` the inherent methods its crate writes in
    other files.

    A large type spreads its `impl` blocks over several files: `WidgetTree`
    over a dozen (`widget_tree/test_api.rs` alone holds `click`, `tap_with`
    and 41 more), `TreeView` keeps its builder in `tree_view/builder.rs`,
    `SceneView` its builder and camera in `view/`. Reading only the file
    that defines the type left all of that out of a lookup, and an agent
    took a missing method for one that does not exist: the headless test
    helpers were found through failing tests instead.

    Only inherent `impl Name` blocks are merged (the parser skips trait
    impls), in file order, after the type's own methods.
    """
    names = {it.name for it in pf.items if it.kind in ("struct", "enum")}
    if not names:
        return pf
    pattern = re.compile(
        r"^\s*impl\b[^\n{;]*?\b(" + "|".join(sorted(map(re.escape, names))) + r")\b[^\n;]*\{",
        re.M,
    )
    extra: dict[str, list[Item]] = {}
    for fp in sorted(reg.files):
        if fp == pf.file_path:
            continue
        text = _SPLIT_IMPL_TEXT.get(fp)
        if text is None:
            try:
                text = fp.read_text(encoding="utf-8")
            except OSError:
                text = ""
            _SPLIT_IMPL_TEXT[fp] = text
        if not pattern.search(text):
            continue
        other = parse_file(fp, fp.stem, reg.cfg_by_file.get(fp.resolve(), []))
        for it in other.items:
            if it.kind == "external" and it.name in names and it.methods:
                extra.setdefault(it.name, []).extend(it.methods)
    if not extra:
        return pf
    items = []
    for it in pf.items:
        more = extra.get(it.name)
        if more and it.kind in ("struct", "enum"):
            have = {m.signature for m in it.methods}
            added = [m for m in more if m.signature not in have]
            it = Item(
                kind=it.kind, name=it.name, signature=it.signature, doc=it.doc,
                hidden=it.hidden, cfg=it.cfg, variants=it.variants, fields=it.fields,
                restricted_fields=it.restricted_fields, methods=it.methods + added,
            )
        items.append(it)
    return ParsedFile(pf.module_name, pf.file_path, pf.header_doc, pf.cfg, items)


# Every generated page carries this line; `index.md` does not, and neither does
# a hand-written guide. `_prune_stale_pages` requires it before deleting, so
# pointing `--md-dir` at a directory of notes cannot destroy them.
_PAGE_SIGNATURE = "Full rustdoc API for this module"


def _prune_stale_pages(out_dir: Path, written: "set[str]") -> "list[str]":
    """Delete catalog pages whose source module no longer exists.

    The generator rewrites every page on every run, so a `*.md` it did not just
    write documents something that has gone away. `popover.md` outlived the
    split of `popover.rs` into three modules by a month, unreferenced by
    `SUMMARY.md` and by `index.md`, still carrying a deep link to a rustdoc
    module that no longer exists.

    Deliberately narrow. It globs `*.md` at the top level of `out_dir` only:
    NOT recursive, and no other suffix, so the preview images under
    `out_dir/img/` are never traversed and never removed. Those are produced by
    `teksilo-widgets-previewer --export-docs`, cost a GPU to rebuild, and are
    not this tool's to delete; stale ones are reported instead.
    """
    removed = []
    for md in sorted(out_dir.glob("*.md")):
        if md.name in written:
            continue
        try:
            if _PAGE_SIGNATURE not in md.read_text(encoding="utf-8"):
                continue
        except (OSError, UnicodeDecodeError):
            continue
        md.unlink()
        removed.append(md.name)
    return removed


def cmd_md_dir(
    reg: "Registry",
    md_dir: str,
    api_base: "str | None",
    api_dir: "Path | None" = None,
) -> int:
    out_dir = Path(md_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    img_dir = out_dir / "img"

    # Only the curated set (same files `--list` shows: a non-empty `widget_display`
    # — i.e. files carrying a public widget / re-exported type). Internal helpers
    # and impl-split modules carry none, so they get no catalog page.
    target = [fp for fp in reg.files if reg.widget_display.get(fp)]
    parsed = [
        merge_split_impls(
            reg,
            merge_submodule_items(
                reg, parse_file(fp, fp.stem, reg.cfg_by_file.get(fp.resolve(), []))
            ),
        )
        for fp in target
    ]
    slugs = _build_slugs(parsed)

    for pf in parsed:
        slug = slugs[pf.file_path]
        page = format_catalog_markdown(
            pf,
            title=_catalog_title(reg, pf),
            slug=slug,
            api_base=api_base,
            img_dir=img_dir,
            api_dir=api_dir,
        )
        (out_dir / f"{slug}.md").write_text(page, encoding="utf-8")
    (out_dir / "index.md").write_text(
        format_catalog_index(reg, parsed, slugs), encoding="utf-8"
    )

    removed = _prune_stale_pages(
        out_dir, {f"{s}.md" for s in slugs.values()} | {"index.md"}
    )
    # Reported, never deleted: `img/` belongs to the previewer's --export-docs.
    live_slugs = set(slugs.values())
    stale_img = (
        sorted(
            q.name
            for q in img_dir.glob("*.png")
            if _density_image_stem(q.stem) not in live_slugs
        )
        if img_dir.is_dir()
        else []
    )

    book_src = REPO_ROOT / "docs"
    md_subdir = book_subdir(out_dir, book_src)
    summary = book_src / "SUMMARY.md"
    if md_subdir is None:
        # Outside the book: the pages are not chapters, so the table of
        # contents is left exactly as it was. See `book_subdir`.
        note = f"SUMMARY.md untouched — {out_dir} is outside the book source ({book_src})"
    elif summary.exists() and patch_summary(
        summary, _summary_block(reg, parsed, slugs, md_subdir), SPEC.marker_begin, SPEC.marker_end
    ):
        note = "patched docs/SUMMARY.md"
    else:
        note = (
            f"SUMMARY markers not found — add this region to docs/SUMMARY.md:\n"
            f"{SPEC.marker_begin}\n{SPEC.marker_end}"
        )
    print(
        f"Wrote {len(parsed)} catalog pages + index.md to {out_dir} ({note})",
        file=sys.stderr,
    )
    if removed:
        print(
            f"  pruned {len(removed)} stale page(s): {', '.join(removed)}",
            file=sys.stderr,
        )
    if stale_img:
        print(
            f"  {len(stale_img)} image(s) with no page, left in place for "
            f"--export-docs to reconcile: {', '.join(stale_img)}",
            file=sys.stderr,
        )
    return 0


def _test_prune() -> None:
    """`_prune_stale_pages` removes dead pages and nothing else."""
    import tempfile

    with tempfile.TemporaryDirectory() as td:
        d = Path(td)
        img = d / "img"
        img.mkdir()
        page = f"# X\n\n{_PAGE_SIGNATURE} link\n"
        (d / "button.md").write_text(page)      # written this run -> keep
        (d / "popover.md").write_text(page)     # generated, orphaned -> remove
        (d / "index.md").write_text("# Index")  # always rewritten -> keep
        (d / "notes.md").write_text("hand-written, no signature")
        (img / "button.png").write_bytes(b"\x89PNG")
        (img / "popover.png").write_bytes(b"\x89PNG")
        (d / "stray.txt").write_text("not markdown")
        # A signature-bearing .md one level down. Only a recursive walk would
        # reach it, so this is what pins the glob as top-level-only.
        (img / "nested.md").write_text(page)

        removed = _prune_stale_pages(d, {"button.md", "index.md"})

        assert removed == ["popover.md"], removed
        assert not (d / "popover.md").exists()
        # Everything else survives: a written page, the index, a file with no
        # generated signature, a non-.md file, and BOTH images. img/ is not
        # traversed at all, so even the image of the pruned page is untouched.
        for name in ("button.md", "index.md", "notes.md", "stray.txt"):
            assert (d / name).exists(), name
        assert (img / "button.png").exists()
        assert (img / "popover.png").exists(), "prune must never reach into img/"
        assert (img / "nested.md").exists(), "prune must not recurse below out_dir"


def _test_hidden_items_on_catalog_pages() -> None:
    """A published catalog page leaves `#[doc(hidden)]` items and methods
    out, as rustdoc does; the maintainer's `--format md` still lists them,
    marked hidden. A hidden item used to appear on its page, marked."""
    import tempfile

    src = """//! A module.

/// Shown.
pub struct Shown;

impl Shown {
    /// A public method.
    pub fn visible(&self) {}

    /// A hidden method.
    #[doc(hidden)]
    pub fn secret_method(&self) {}
}

/// A hidden function.
#[doc(hidden)]
pub fn secret_fn() {}
"""
    with tempfile.TemporaryDirectory() as td:
        fp = Path(td) / "shown.rs"
        fp.write_text(src, encoding="utf-8")
        pf = parse_file(fp, "shown", [])
        # The page links the module's rustdoc, which needs a file in the crate.
        pf.file_path = build_registry().module_to_file["button"]
        page = format_catalog_markdown(
            pf, title="Shown", slug="shown", api_base="../api", img_dir=Path(td)
        )
        assert "visible" in page, "the public method is on the page"
        assert "secret_method" not in page, "a hidden method is not"
        assert "secret_fn" not in page, "nor a hidden item"
        md = format_markdown(pf)
        assert "secret_method" in md and "secret_fn" in md, (
            "--format md still lists hidden items"
        )
        assert "*(hidden)*" in md, "marked hidden"


def _test_density_images() -> None:
    """A Compact image opens the page; a denser one adds a Density section.

    And a per-density variant is never mistaken for an orphan — that is the
    difference between `--export-docs --density=touch` producing artifacts
    the next catalog run reports as stale, and it just working.
    """
    import tempfile

    reg = build_registry()
    fp = reg.module_to_file["button"]
    pf = parse_file(fp, fp.stem, reg.cfg_by_file.get(fp.resolve(), []))

    with tempfile.TemporaryDirectory() as td:
        img = Path(td)
        (img / "button.png").write_bytes(b"\x89PNG")

        page = format_catalog_markdown(
            pf, title="Button", slug="button", api_base="../api", img_dir=img
        )
        assert "![Button preview](img/button.png)" in page
        assert "## Density" not in page, "no denser image exists yet"

        (img / "button-touch.png").write_bytes(b"\x89PNG")
        page = format_catalog_markdown(
            pf, title="Button", slug="button", api_base="../api", img_dir=img
        )
        assert "## Density" in page, "a -touch image must earn a Density section"
        assert "![Button at Touch density](img/button-touch.png)" in page
        # The canonical image still opens the page, unmoved.
        assert "![Button preview](img/button.png)" in page

    # The orphan rule, at the level the stale report applies it.
    assert _density_image_stem("button-touch") == "button"
    assert _density_image_stem("button-comfortable") == "button"
    assert _density_image_stem("button") == "button"
    # A slug that merely ends in a density word is not a variant of anything.
    assert _density_image_stem("touch_target") == "touch_target"


def _test_summary_scope() -> None:
    """`--md-dir` patches `SUMMARY.md` only for an output directory inside the
    book, and leaves the repo's own table of contents alone otherwise."""
    import tempfile

    with tempfile.TemporaryDirectory() as td:
        book = Path(td) / "docs"
        (book / "scene").mkdir(parents=True)
        (book / "widgets" / "extra").mkdir(parents=True)
        assert book_subdir(book / "scene", book) == "scene", "in-book dir rejected"
        assert book_subdir(book / "widgets" / "extra", book) == "widgets/extra", "nested dir"
        assert book_subdir(Path(td) / "gen", book) is None, "scratch dir accepted"
        assert book_subdir(Path(td), book) is None, "the book's own parent accepted"

    # End to end, against the real tree: a regeneration into a scratch
    # directory must leave `docs/SUMMARY.md` byte-identical. This is the
    # failure the rule exists for — a diff run that quietly rewrote the
    # generated region to links the book does not contain, and an `mdbook
    # build` gate that then failed for someone else's change.
    reg = build_registry()
    summary = REPO_ROOT / "docs" / "SUMMARY.md"
    before = summary.read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as td:
        cmd_md_dir(reg, str(Path(td) / "gen"), None, None)
    assert summary.read_text(encoding="utf-8") == before, (
        "a --md-dir run outside docs/ rewrote docs/SUMMARY.md"
    )


def _test_fields_and_variant_shapes() -> None:
    """Struct fields and variant payloads reach the lookup output."""
    import tempfile

    src = """//! Fixture.

/// A struct.
pub struct Shown<K, V> {
    /// The map.
    pub map: std::collections::HashMap<K, V>,
    pub check: Box<dyn Fn(u32) -> bool>,
    /// Two
    /// lines.
    pub pair: (u8, [u8; 4]),
    pub(crate) internal: u32,
    #[doc(hidden)]
    pub hidden: u32,
}

/// All public.
pub struct Open {
    pub a: u32,
}

pub enum Event {
    /// A key.
    KeyDown {
        /// Which key.
        key: Key,
        text: Option<String>,
    },
    // A plain comment between variants must not swallow the next one.
    Moved(f32, f32),
    Flag = 1 << 2,
    Plain,
}
"""
    with tempfile.TemporaryDirectory() as td:
        path = Path(td) / "fixture.rs"
        path.write_text(src, encoding="utf-8")
        pf = parse_file(path, "fixture", [])
        items = {it.name: it for it in pf.items}

        shown = items["Shown"]
        got = [(f.name, f.type, f.doc) for f in shown.fields]
        assert got == [
            ("map", "std::collections::HashMap<K, V>", "The map."),
            ("check", "Box<dyn Fn(u32) -> bool>", ""),
            ("pair", "(u8, [u8; 4])", "Two\nlines."),
        ], got
        assert shown.restricted_fields, "pub(crate) and hidden fields went unnoticed"
        assert not items["Open"].restricted_fields

        shapes = [(v.name, _variant_payload(v)) for v in items["Event"].variants]
        assert shapes == [
            ("KeyDown", "{ key: Key, text: Option<String> }"),
            ("Moved", "(f32, f32)"),
            ("Flag", "= 1 << 2"),
            ("Plain", ""),
        ], shapes

        md = format_markdown(pf)
        assert "- **`map`**: `std::collections::HashMap<K, V>` — The map." in md, md
        assert "Other fields are not public." in md
        assert "- **`KeyDown`** `{ key: Key, text: Option<String> }` — A key." in md, md
        text = format_text(pf)
        assert "    - map: std::collections::HashMap<K, V> — The map." in text, text
        data = json.loads(format_json([pf]))[0]["items"]
        assert data[0]["fields"][0]["name"] == "map", data[0]
        assert data[0]["restricted_fields"] is True


def _test_member_lookup() -> None:
    """A method or free-function name answers with its owner, not "unknown
    type"."""
    bare, found = _find_members("subscribe_frame_tick()")
    assert bare == "subscribe_frame_tick", bare
    owners = {m.owner.name for m in found if m.owner}
    assert "BuildContext" in owners, owners

    _, found = _find_members("BuildContext::subscribe_frame_tick")
    assert [m.owner.name for m in found if m.owner] == ["BuildContext"], found
    page = format_markdown(_member_page("subscribe_frame_tick", found[0]))
    assert "Look up `BuildContext` for the rest of it." in page, page[:400]
    assert "pub fn subscribe_frame_tick(" in page, page[:400]

    _, found = _find_members("on_tap")
    assert found and found[0].owner is not None and found[0].owner.name == "WidgetBuilder", (
        "the trait every widget gets on_tap from must come first"
    )

    _, found = _find_members("spawn_blocking")
    assert any(m.owner is None and m.crate_key == "async" for m in found), found

    _, found = _find_members("new")
    assert len(found) > MEMBER_MATCH_LIMIT, len(found)
    _, found = _find_members("res!")
    assert found == [], found


def _test_macro_lookup() -> None:
    """Exported macros answer: proc macros, derives and `macro_rules!`."""
    _, found = _find_macros("res!")
    assert [(m.crate, m.item.signature) for m in found] == [("teksilo-resources", "res!(...)")], found
    page = format_markdown(_macro_page(found[0]))
    assert "`res` is a procedural macro in `teksilo-resources`." in page, page[:300]
    assert "res!(pub " in page, "the crate-level usage doc should follow the header"

    _, found = _find_macros("compile_in_locales")
    assert len(found) == 1 and found[0].crate == "teksilo-i18n", found
    sig = found[0].item.signature
    assert sig.startswith("compile_in_locales!(base = $base:literal"), sig
    assert "@one" not in sig, "a recursion helper arm is not a caller's form"

    _, found = _find_macros("#[derive(IntentKind)]")
    assert [m.item.signature for m in found] == ["#[derive(IntentKind)]"], found

    _, found = _find_macros("item_a11y_builders")
    assert found == [], "a #[doc(hidden)] macro must stay hidden"


def _test_variant_lookup() -> None:
    """A variant name answers with its enum, after types, macros and methods."""
    bare, found = _find_variants("FixedColumnCount")
    assert bare == "FixedColumnCount", bare
    assert [(m.enum.name, m.crate_key) for m in found] == [("GridSizing", "widgets")], found
    page = format_markdown(_variant_page(bare, found[0]))
    assert "`FixedColumnCount` is a variant of `GridSizing`" in page, page[:400]
    assert "### Variants" in page and "- **`Adaptive`**" in page, "the whole enum follows"

    _, found = _find_variants("GridSizing::FixedColumnCount")
    assert [m.enum.name for m in found] == ["GridSizing"], found
    _, found = _find_variants("NotTheEnum::FixedColumnCount")
    assert found == [], found
    _, found = _find_variants("NoSuchVariantAnywhere")
    assert found == [], found

    # End to end: the name reaches the variant lookup through `main`.
    import contextlib
    import io

    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        assert main(["FixedColumnCount"]) == 0
    assert "is a variant of `GridSizing`" in out.getvalue()


def _test_builder_defaults() -> None:
    """A setter shows the literal `new()` / `Default` gave its field, and
    nothing that had to be computed, guessed or negated."""
    import tempfile

    src = """
pub struct Row {
    spacing: Prop<f32>,
    align: VAlignment,
    pad: Option<f32>,
    label: String,
    hidden: bool,
    themed: f32,
    tall: bool,
    documented: f32,
    tail: u8,
    pair: (f32, f32),
}

impl Row {
    /// New.
    pub fn new() -> Self {
        Self {
            spacing: Prop::Static(0.0), // the gap
            align: VAlignment::Center,
            pad: None,
            label: String::new(),
            hidden: false,
            // a comment line between fields
            themed: Theme::current().spacing,
            tall: true,
            documented: 2.0,
            tail: 3,
            pair: (1.0, -2.5),
        }
    }

    pub fn spacing(mut self, spacing: impl Into<Prop<f32>>) -> Self {
        self.spacing = spacing.into();
        self
    }
    pub fn align(mut self, align: VAlignment) -> Self {
        self.align = align;
        self
    }
    pub fn pad(mut self, pad: f32) -> Self {
        self.pad = Some(pad);
        self
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
    pub fn themed(mut self, themed: f32) -> Self {
        self.themed = themed;
        self
    }
    /// Negated: the argument says the opposite of the field.
    pub fn short(mut self, short: bool) -> Self {
        self.tall = !short;
        self
    }
    /// Spacing around the row. Default 2 dp.
    pub fn documented(mut self, documented: f32) -> Self {
        self.documented = documented;
        self
    }
    pub fn tail(mut self, tail: u8) -> Self {
        self.tail = tail;
        self.hidden = true;
        self
    }
    pub fn pair(mut self, pair: (f32, f32)) -> Self {
        self.pair = pair;
        self
    }
}

pub struct Cell { gap: f32, wide: bool, deep: f32 }

impl Default for Cell {
    fn default() -> Self {
        Self { gap: 4.0, wide: false, deep: Theme::deep() }
    }
}

impl Cell {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn gap(mut self, gap: f32) -> Self { self.gap = gap; self }
    pub fn wide(mut self, wide: bool) -> Self { self.wide = wide; self }
    pub fn deep(mut self, deep: f32) -> Self { self.deep = deep; self }
}

pub struct Rest { a: f32, b: f32 }

impl Default for Rest {
    fn default() -> Self { Self { a: 1.0, b: 2.0 } }
}

impl Rest {
    pub fn new() -> Self {
        Self { b: 9.0, ..Default::default() }
    }
    pub fn a(mut self, a: f32) -> Self { self.a = a; self }
    pub fn b(mut self, b: f32) -> Self { self.b = b; self }
}

pub struct Built { n: f32 }

impl Built {
    pub fn new() -> Self {
        let mut me = Self { n: 1.0 };
        me.n += 1.0;
        me
    }
    pub fn n(mut self, n: f32) -> Self { self.n = n; self }
}
"""
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "row.rs"
        path.write_text(src, encoding="utf-8")
        pf = parse_file(path, "row", [])
        text = format_text(pf)
        md = format_markdown(pf)
    got = {
        it.name: {m.name: m.default for m in it.methods if m.default}
        for it in pf.items
    }
    assert got["Row"] == {
        "spacing": "0.0",
        "align": "VAlignment::Center",
        "pad": "None",
        "label": "String::new()",
        "hidden": "false",
        "pair": "(1.0, -2.5)",
    }, got["Row"]
    # `Default::default()` is read through, and an explicit field wins over
    # the `..Default::default()` it sits beside.
    assert got["Cell"] == {"gap": "4.0", "wide": "false"}, got["Cell"]
    assert got["Rest"] == {"a": "1.0", "b": "9.0"}, got["Rest"]
    assert "Built" not in got or got["Built"] == {}, got["Built"]

    assert "pub fn spacing(mut self, spacing: impl Into<Prop<f32>>) -> Self  (default: 0.0)" in text, text
    assert "(default: `VAlignment::Center`)" in md, md
    assert "documented" in md and "(default: `2.0`)" not in md

    # The real thing: the example this was written for.
    real = parse_file(build_registry().module_to_file["hstack"], "hstack", [])
    hstack = next(it for it in real.items if it.name == "HStack")
    assert {m.name: m.default for m in hstack.methods if m.default} == {
        "spacing": "0.0",
        "alignment": "VAlignment::Center",
    }


def _test_import_paths() -> None:
    """Import paths: the `use` tree parser, then paths through the live tree
    (each checked once with `cargo check` when this was written)."""
    got = _split_use_tree("a::{b, c::{Canvas as Cv, self}, D as _, e::*}, f")
    assert got == [(["a", "b"], "b"), (["a", "c", "Canvas"], "Cv"), (["a", "c", "self"], "c"), (["f"], "f")], got

    def best(file: str, name: str, kind: str = "struct") -> "dict | None":
        path = REPO_ROOT / file
        loc = _item_location(path)
        assert loc is not None, file
        modpath = () if kind == "macro" else _definition_module(loc[0], loc[1], name)
        found = import_paths(loc[0], modpath, name)
        return found[0] if found else None

    b = best("crates/teksilo-core/src/signal.rs", "ObserverHandle")
    assert b and b["path"] == "teksilo::core::ObserverHandle" and not b["needs"], b
    # Through two re-exports and a `#[path]` module declared in a non-mod.rs file.
    b = best("crates/teksilo-core/src/styles/theme.rs", "Theme")
    assert b and b["path"] == "teksilo::prelude::Theme" and b["prelude"], b
    b = best("crates/teksilo-scene/src/view.rs", "SceneView")
    assert b and b["dependency"] == "teksilo-scene", b
    b = best("crates/teksilo-webview/src/lib.rs", "WebView")
    assert b and b["needs"] == ["teksilo's `web-view-headless` or `web-view` features"], b
    # A default feature reached through another crate's dependency table is
    # not a requirement: `teksilo-widgets` turns on `native-menu`.
    b = best("crates/teksilo-platform/src/native_menu.rs", "NativeMenuHandle")
    assert b and not b["needs"], b
    b = best("crates/teksilo-resources/src/lib.rs", "res", "macro")
    assert b and b["path"] == "teksilo::res", b
    # An inline `pub mod codes { … }` inside dto.rs.
    b = best("crates/teksilo-automation/src/dto.rs", "NOT_FOUND", "const")
    assert b and b["path"] == "teksilo::automation::codes::NOT_FOUND", b
    # A cfg on the item itself, which `cargo check` caught the first version
    # missing: the prelude path holds only with the theme crate's feature on.
    b = best("crates/teksilo-theme-macos/src/typography.rs", "MACOS_UI_FONT_FAMILY", "const")
    assert b and "`teksilo-theme-macos`'s `system-fonts` feature" in b["needs"], b
    assert not b["prelude"], "a name under prelude::macos is not brought in by prelude::*"
    # `pub(crate) mod items`, re-exported nowhere.
    assert best("crates/teksilo-scene/src/items.rs", "ItemA11yOverrides") is None


def _test_split_impls() -> None:
    """A type's methods written in other files of its crate reach its entry."""
    def methods(key: str, name: str) -> "set[str]":
        reg = _registry_for(key)
        fp = resolve_name(reg, name)
        assert fp is not None, name
        pf = merge_split_impls(reg, parse_file(fp, fp.stem, reg.cfg_by_file.get(fp.resolve(), [])))
        return {m.name for it in pf.items if it.name == name for m in it.methods}

    tree = methods("core", "WidgetTree")
    # The test API lives in widget_tree/test_api.rs, the pointer door in
    # widget_tree/pointer_router.rs: none of it is in widget_tree.rs.
    for name in ("tap_with", "click", "touch_down", "advance_time", "tab_stops_within", "dispatch_pointer"):
        assert name in tree, name
    # tree_view/builder.rs
    assert {"new_with_context", "scroll_signal"} <= methods("widgets", "TreeView")

    # Each impl block's doc travels with its methods: `WidgetTree`'s test API
    # prints under "Simulated input" and "Test inspection".
    reg = _registry_for("core")
    fp = resolve_name(reg, "WidgetTree")
    pf = merge_split_impls(reg, parse_file(fp, fp.stem, reg.cfg_by_file.get(fp.resolve(), [])))
    md = format_markdown(pf)
    sim, ins = md.find("### Simulated input"), md.find("### Test inspection")
    assert 0 < sim < md.find("pub fn tap_with(") and 0 < ins < md.find("pub fn tab_stops_within("), "groups"
    assert md.find("pub fn tap_with(") < ins, "tap_with is simulated input, not inspection"
    # A heading-less impl doc introduces its methods without a heading of its own.
    assert _impl_group_title("Searchable-mode builders.") == (None, "Searchable-mode builders.")


def _test_inline_reexports() -> None:
    """An item re-exported with `#[doc(inline)] pub use` is documented at the
    re-export, with its import paths, and nowhere else."""
    reg = _registry_for("widgets")
    button = reg.module_to_file["button"]
    declared = reg.module_to_file["interaction"]
    pf = parse_file(button, button.stem, [])
    found = [it for it in pf.items if it.name == "InteractionState"]
    assert len(found) == 1 and found[0].kind == "enum", "not folded into button.rs"
    assert found[0].source is not None and found[0].source.resolve() == declared.resolve()
    assert {v.name for v in found[0].variants} >= {"Idle", "Pressed"}, "variants lost"
    line = import_line(button, found[0]) or ""
    assert "teksilo::widgets::button::InteractionState" in line, line
    there = parse_file(declared, declared.stem, [])
    assert all(it.name != "InteractionState" for it in there.items), "listed twice"
    assert resolve_name(reg, "InteractionState") == button, "lookup does not land on the re-export"


# Two layouts of one API: a single crate, and the same modules spread over
# a facade and member crates the way `teksilo-widgets` is being split.
_FACADE_COMMON = {
    "crates/teksilo/Cargo.toml": (
        '[package]\nname = "teksilo"\n\n[dependencies]\n'
        'teksilo-widgets = { path = "../teksilo-widgets" }\n\n'
        '[features]\ndefault = []\ntelemetry = ["teksilo-widgets/telemetry"]\n'
    ),
    "crates/teksilo/src/lib.rs": (
        "//! The umbrella.\n"
        "pub use teksilo_widgets as widgets;\n"
        "pub mod prelude {\n"
        "    pub use teksilo_widgets::{Button, Card, Dialog, HStack};\n"
        "}\n"
    ),
    # Test support and a binary share the facade's name prefix and are not
    # part of its API.
    "crates/teksilo-widgets-testkit/src/lib.rs": (
        "//! Test support.\n/// A focus stop.\npub struct FocusSink;\nimpl Widget for FocusSink {}\n"
    ),
    "crates/teksilo-widgets-previewer/src/main.rs": "fn main() {}\n",
}
_FACADE_MODULES = {
    "button": (
        "//! A push button.\n//!\n//! More about buttons.\n\n"
        "#[doc(inline)]\npub use crate::common::interaction::InteractionState;\n"
        "use crate::primitives::HStack;\n\n"
        "/// A clickable button.\npub struct Button {\n    label: String,\n}\n\n"
        "impl Button {\n    /// Creates a button.\n"
        "    pub fn new(label: &str) -> Self {\n        Self { label: label.into() }\n    }\n\n"
        "    /// Sets the label.\n"
        "    pub fn label(mut self, label: &str) -> Self {\n        self.label = label.into();\n        self\n    }\n}\n\n"
        "impl Widget for Button {}\n"
    ),
    "card": "//! A card surface.\n\n/// A card.\npub struct Card;\n\nimpl Widget for Card {}\n",
    "common/interaction": (
        "//! Interaction states.\n\n/// How a control is being interacted with.\n"
        "pub enum InteractionState {\n    /// Nothing.\n    Idle,\n    /// Held down.\n    Pressed,\n}\n"
    ),
    "dialog": (
        "//! A modal dialog.\n\n#[doc(inline)]\npub use crate::modal::ModalScrim;\n\n"
        "/// A dialog.\npub struct Dialog;\n\nimpl Widget for Dialog {}\n"
    ),
    "modal": "//! Modal chrome.\n\n/// The dimming scrim.\npub struct ModalScrim;\n\nimpl Widget for ModalScrim {}\n",
    "privacy": "//! Privacy settings.\n\n/// The settings panel.\npub struct PrivacySettings;\n\nimpl Widget for PrivacySettings {}\n",
    "primitives/hstack": "//! A horizontal stack.\n\n/// Lays out in a row.\npub struct HStack;\n\nimpl Widget for HStack {}\n",
    "primitives/vstack": "//! A vertical stack.\n\n/// Lays out in a column.\npub struct VStack;\n\nimpl Widget for VStack {}\n",
}
_FACADE_FLAT = (
    "pub use button::{Button, InteractionState};\n"
    "pub use card::Card;\n"
    "pub use dialog::{Dialog, ModalScrim};\n"
    "pub use primitives::{HStack, VStack};\n"
    '#[cfg(feature = "telemetry")]\n'
    "pub use privacy::PrivacySettings;\n"
)
_FACADE_PRIMITIVES = "//! Layout primitives.\npub mod hstack;\npub mod vstack;\npub use hstack::HStack;\npub use vstack::VStack;\n"
_FACADE_COMMON_RS = "//! Shared helpers.\n"


def _facade_fixture(split: bool) -> "dict[str, str]":
    """The files of one layout, by path under the repository root."""
    files = dict(_FACADE_COMMON)
    m = _FACADE_MODULES
    if not split:
        w = "crates/teksilo-widgets/"
        files[w + "Cargo.toml"] = '[package]\nname = "teksilo-widgets"\n\n[features]\ntelemetry = []\n'
        files[w + "src/lib.rs"] = (
            "//! Widgets.\npub mod button;\npub mod card;\npub(crate) mod common;\npub mod dialog;\n"
            "mod modal;\npub mod primitives;\n"
            '#[cfg(feature = "telemetry")]\npub mod privacy;\n\n' + _FACADE_FLAT
        )
        files[w + "src/primitives.rs"] = _FACADE_PRIMITIVES
        files[w + "src/common.rs"] = _FACADE_COMMON_RS + "pub(crate) mod interaction;\n"
        for name, body in m.items():
            files[f"{w}src/{name}.rs"] = body
        return files
    base, controls, dialogs = (
        "crates/teksilo-widgets-base/src/",
        "crates/teksilo-widgets-controls/src/",
        "crates/teksilo-widgets-dialogs/src/",
    )
    files["crates/teksilo-widgets/Cargo.toml"] = (
        '[package]\nname = "teksilo-widgets"\n\n[dependencies]\n'
        'teksilo-widgets-dialogs = { path = "../teksilo-widgets-dialogs" }\n\n'
        '[features]\ntelemetry = ["teksilo-widgets-dialogs/telemetry"]\n'
    )
    files["crates/teksilo-widgets/src/lib.rs"] = (
        "//! Widgets.\n"
        "#[doc(inline)]\npub use teksilo_widgets_controls::button;\n"
        # A module that sits elsewhere in its crate keeps its facade path.
        "#[doc(inline)]\npub use teksilo_widgets_base::surfaces::card;\n"
        "#[doc(inline)]\npub use teksilo_widgets_dialogs::dialog;\n"
        '#[cfg(feature = "telemetry")]\n#[doc(inline)]\npub use teksilo_widgets_dialogs::privacy;\n'
        "pub mod primitives {\n    #[doc(inline)]\n    pub use teksilo_widgets_base::primitives::*;\n}\n\n"
        + _FACADE_FLAT
    )
    files["crates/teksilo-widgets-dialogs/Cargo.toml"] = (
        '[package]\nname = "teksilo-widgets-dialogs"\n\n[features]\ntelemetry = []\n'
    )
    files[base + "lib.rs"] = (
        "//! Base.\n#[doc(hidden)]\npub mod common;\n#[doc(hidden)]\npub mod modal;\npub mod primitives;\n"
        "#[doc(hidden)]\npub mod surfaces {\n    pub mod card;\n}\n"
    )
    files[base + "primitives.rs"] = _FACADE_PRIMITIVES
    files[base + "common.rs"] = _FACADE_COMMON_RS + "pub mod interaction;\n"
    # Mirror modules: a private glob and a private `use` of a lower crate.
    files[controls + "lib.rs"] = (
        "//! Controls.\npub mod button;\n"
        "pub(crate) mod common {\n    pub(crate) use teksilo_widgets_base::common::*;\n}\n"
        "pub(crate) use teksilo_widgets_base::primitives;\n"
    )
    files[dialogs + "lib.rs"] = (
        "//! Dialogs.\npub mod dialog;\n"
        '#[cfg(feature = "telemetry")]\npub mod privacy;\n'
        "pub(crate) use teksilo_widgets_base::modal;\n"
    )
    home = {"button": controls, "dialog": dialogs, "privacy": dialogs, "card": base + "surfaces/"}
    for name, body in m.items():
        files[f"{home.get(name, base)}{name}.rs"] = body
    return files


def _test_facade_members() -> None:
    """Modules spread over a facade and its member crates give the pages, the
    index, the JSON, the listing and the lookups they give from one crate;
    only source paths differ."""
    import subprocess
    import tempfile

    tool = Path(__file__).resolve().read_text(encoding="utf-8")
    runs: dict[bool, dict[str, str]] = {}
    with tempfile.TemporaryDirectory() as td:
        for split in (False, True):
            root = Path(td) / ("split" if split else "single")
            for rel, body in _facade_fixture(split).items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(body, encoding="utf-8")
            (root / "tools").mkdir()
            (root / "tools" / "extract_widget_api.py").write_text(tool, encoding="utf-8")

            def run(*args: str) -> str:
                done = subprocess.run(
                    [sys.executable, str(root / "tools" / "extract_widget_api.py"), *args],
                    capture_output=True, text=True, cwd=root,
                )
                assert done.returncode == 0, (args, done.stderr)
                return done.stdout.replace(str(root), "ROOT")

            out: dict[str, str] = {}
            data = json.loads(run("--all", "-f", "json"))
            out["files"] = "\n".join(entry.pop("file") for entry in data)
            out["json"] = json.dumps(data, indent=1)
            run("--md-dir", str(root / "pages"))
            for page in sorted((root / "pages").glob("*.md")):
                out["page " + page.name] = page.read_text(encoding="utf-8")
            listing = run("--list")
            out["list source"] = listing
            out["list"] = re.sub(r"  \(\S+\)| under .*", "", listing)
            lookup = run("Button", "Card", "Dialog", "HStack")
            out["lookup source"] = lookup
            out["lookup"] = re.sub(r"(?m)^> Source: .*$", "", lookup)
            runs[split] = out

    one, many = runs[False], runs[True]
    for key in sorted(set(one) | set(many)):
        if "source" in key or key == "files":
            continue
        assert one.get(key) == many.get(key), (
            f"{key} differs between one crate and a facade:\n"
            + "".join(difflib.unified_diff(
                (one.get(key) or "").splitlines(True), (many.get(key) or "").splitlines(True)
            ))
        )
    # The pages themselves: a module elsewhere in its crate links to its
    # facade module, and nothing outside the facade's members is read.
    pages = [k for k in many if k.startswith("page ")]
    assert sorted(pages) == [
        "page button.md", "page card.md", "page dialog.md", "page hstack.md",
        "page index.md", "page privacy.md", "page vstack.md",
    ], pages
    assert "teksilo_widgets/card/index.html" in many["page card.md"]
    assert "teksilo_widgets/primitives/hstack/index.html" in many["page hstack.md"]
    assert "`ModalScrim`" in many["page dialog.md"], "cross-crate doc(inline) lost"
    assert "`InteractionState`" in many["page button.md"], "re-export through a glob mirror lost"
    assert "FocusSink" not in many["json"] and "FocusSink" not in many["list"]
    # Paths an app writes start at the facade or the umbrella, never at a member.
    assert "teksilo_widgets_" not in many["json"].replace("teksilo_widgets_testkit", "")
    assert '"path": "teksilo_widgets::primitives::HStack"' in many["json"], "public glob path lost"
    assert "use teksilo::prelude::Button;" in many["lookup"], many["lookup"]
    try:
        import tomllib  # noqa: F401
    except ImportError:
        pass
    else:
        assert "teksilo's `telemetry` feature" in many["json"], "feature requirement lost"
    # What does differ: where a file is.
    assert "crates/teksilo-widgets-controls/src/button.rs" in many["files"]
    assert "> Source: [crates/teksilo-widgets-controls/src/button.rs]" in many["lookup source"]
    assert "crates/teksilo-widgets-base/src/surfaces/card.rs" in many["list source"]
    assert "under crates/teksilo-widgets/src, crates/teksilo-widgets-base/src" in many["list source"]


def _test_hidden_types_get_no_page() -> None:
    """A `#[doc(hidden)] pub` type (an internal a member crate of a split
    shares with the others) gets no catalog page and no listing, as rustdoc
    gives it none. And a type public in a private module of a member crate is
    reported as in the facade, the crate an app depends on."""
    import subprocess
    import tempfile

    w = "crates/teksilo-widgets/"
    base = "crates/teksilo-widgets-base/"
    files = {
        w + "Cargo.toml": '[package]\nname = "teksilo-widgets"\n',
        w + "src/lib.rs": (
            "//! Widgets.\n#[doc(inline)]\npub use teksilo_widgets_base::{caret, icon, shown};\n"
            "pub use shown::Shown;\n"
        ),
        base + "Cargo.toml": '[package]\nname = "teksilo-widgets-base"\n',
        base + "src/lib.rs": (
            "//! Base.\npub mod shown;\npub mod icon;\n// Used by teksilo-widgets.\n"
            "#[doc(hidden)]\npub mod caret;\n"
        ),
        base + "src/shown.rs": (
            "//! Shown.\n\n/// A widget.\npub struct Shown;\n\nimpl Widget for Shown {}\n\n"
            "/// An internal one in the same file.\n// Used by teksilo-widgets.\n#[doc(hidden)]\n"
            "#[derive(Debug)]\npub struct Helper;\n\nimpl Widget for Helper {}\n"
        ),
        base + "src/caret.rs": (
            "//! A caret.\n\n/// The caret.\n// Used by teksilo-widgets.\n#[doc(hidden)]\n"
            "pub struct DisclosureCaret;\n\nimpl Widget for DisclosureCaret {}\n"
        ),
        base + "src/icon.rs": "//! Icons.\n\nmod service;\n",
        base + "src/icon/service.rs": "//! The service.\n\n/// Themes.\npub struct ThemeService;\n",
    }
    tool = Path(__file__).resolve().read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as td:
        root = Path(td)
        for rel, body in files.items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(body, encoding="utf-8")
        (root / "tools").mkdir()
        (root / "tools" / "extract_widget_api.py").write_text(tool, encoding="utf-8")

        def run(*args: str) -> str:
            done = subprocess.run(
                [sys.executable, str(root / "tools" / "extract_widget_api.py"), *args],
                capture_output=True, text=True, cwd=root,
            )
            assert done.returncode == 0, (args, done.stderr)
            return done.stdout

        run("--md-dir", str(root / "pages"))
        pages = sorted(p.name for p in (root / "pages").glob("*.md"))
        assert pages == ["index.md", "shown.md"], pages
        index = (root / "pages" / "index.md").read_text(encoding="utf-8")
        assert "DisclosureCaret" not in index and "Helper" not in index, index
        listing = run("--list")
        assert "DisclosureCaret" not in listing and "Helper" not in listing, listing
        lookup = run("ThemeService")
        assert "a private module of `teksilo-widgets` " in lookup, lookup


def run_self_tests() -> int:
    """Smoke tests for the catalog generator (`--test`). stdlib-only, runs
    against the live source tree."""
    import tempfile

    _test_fields_and_variant_shapes()
    _test_member_lookup()
    _test_macro_lookup()
    _test_variant_lookup()
    _test_builder_defaults()
    _test_import_paths()
    _test_split_impls()
    _test_inline_reexports()
    _test_facade_members()
    _test_prune()
    _test_density_images()
    _test_hidden_items_on_catalog_pages()
    _test_hidden_types_get_no_page()
    _test_summary_scope()
    reg = build_registry()
    slider = reg.module_to_file["slider"]
    lookup = format_markdown(parse_file(slider, slider.stem, []))
    assert "## See also" in lookup, "lookup output lost its See also section"
    assert "`Slider` is a widget" in lookup, "WidgetBuilder pointer missing"
    assert "Look up `SliderStyle`" in lookup, "style protocol pointer missing"
    fp = reg.module_to_file["button"]
    pf = parse_file(fp, fp.stem, reg.cfg_by_file.get(fp.resolve(), []))

    page = format_catalog_markdown(
        pf, title="Button", slug="button", api_base="../api", img_dir=Path("/nonexistent")
    )
    assert page.startswith("<!-- SPDX-License-Identifier"), page[:40]
    assert "\n# Button\n" in page, page[:80]
    assert "## API reference" in page, "missing API reference section"
    assert "Full rustdoc API" in page, "missing rustdoc deep link"
    assert "teksilo_widgets/button/index.html" in page, "wrong rustdoc url"

    slugs = _build_slugs([pf])
    idx = format_catalog_index(reg, [pf], slugs)
    assert "\n# Widget Catalog\n" in idx, idx[:80]
    assert "[Button](button.md)" in idx, "index missing button link"

    # SUMMARY marker round-trip.
    with tempfile.TemporaryDirectory() as td:
        sp = Path(td) / "SUMMARY.md"
        sp.write_text(
            f"# Index\n\n{SUMMARY_BEGIN}\nstale\n{SUMMARY_END}\n\n# Tail\n",
            encoding="utf-8",
        )
        block = _summary_block(reg, [pf], slugs, "widgets")
        assert patch_summary(sp, block, SUMMARY_BEGIN, SUMMARY_END), "patch returned False"
        result = sp.read_text(encoding="utf-8")
        assert "stale" not in result, "stale content survived"
        assert "[Overview](widgets/index.md)" in result, "catalog overview missing"
        assert "[Button](widgets/button.md)" in result, "widget chapter missing"
        assert "# Index" in result and "# Tail" in result, "surrounding text clobbered"

    # Slug collision fallback.
    # Default base is docs.rs, the form that resolves on GitHub; fix_book_links
    # rewrites it to ../api/ for the book.
    # The files are found through the registry, wherever the split put them.
    def live(*tail: str) -> Path:
        return next(fp for fp in reg.files if fp.parts[-len(tail):] == tail)

    assert _rustdoc_module_url(None, live("button.rs")) == (
        "https://docs.rs/teksilo-widgets/latest/teksilo_widgets/button/index.html"
    ), _rustdoc_module_url(None, live("button.rs"))
    assert _rustdoc_module_url("../api", live("primitives", "hstack.rs")).endswith(
        "teksilo_widgets/primitives/hstack/index.html"
    ), "rustdoc url for nested module wrong"
    # Nested per-widget submodule -> public parent module.
    assert _rustdoc_module_url("../api", live("tab_widget", "bar.rs")).endswith(
        "teksilo_widgets/tab_widget/index.html"
    ), "rustdoc url for private submodule should fall back to parent"

    # Catalog link cleaning: keep web/anchor/api, strip rustdoc + file links to code.
    nz = _clean_catalog_links(
        "[`HStack`](crate::primitives::HStack), [a](Self::alignment), [b](self), "
        "[c](TreeView), [d](../crates/x.rs), [api](../api/x.html), [web](https://x.io)\n"
        "see [`Ref`].\n\n[`Ref`]: crate::Ref"
    )
    # The table of contents: constructors first, every link to an anchor on
    # the page, and the module doc's headings under "Detailed description".
    assert "## Public functions" in page, "no table of contents"
    assert page.index("**Constructors**") < page.index("**Builder methods**"), page[:600]
    ids = set(re.findall(r'<a id="([^"]+)"></a>', page))
    targets = re.findall(r"\]\(#([^)]+)\)", page)
    assert targets and all(t in ids for t in targets), [t for t in targets if t not in ids]
    assert "Builder methods at a glance" not in page
    assert _split_fn_signature(
        "pub fn map<F: Fn(&T) -> U, U>(self, f: F) -> Mapped<U> where U: Clone"
    ) == ("map", "self, f: F", "Mapped<U>")
    assert _fn_generics("pub fn map<F: Fn(&T) -> U, U>(self, f: F) -> Mapped<U>") == (
        "<F: Fn(&T) -> U, U>"
    )
    assert _top_level_split("self, f: impl Fn(&T, U) -> V, n: [u8; 4]") == [
        "self", "f: impl Fn(&T, U) -> V", "n: [u8; 4]"
    ]
    probe = Item(kind="fn", name="x", signature="", doc="")
    for sig, group in (
        ("pub fn new(a: u8) -> Self", "Constructors"),
        ("pub fn try_new(a: u8) -> Result<Self, E>", "Constructors"),
        ("pub fn fit(mut self, fit: ImageFit) -> Self", "Builder methods"),
        ("pub fn handle(&self) -> LiveImageHandle", "Methods"),
        ("pub fn take(&mut self) -> Self", "Methods"),
        ("pub fn seq(self) -> u64", "Methods"),
        ("pub fn builder() -> GroupBuilder", "Associated functions"),
        ("pub const NONE: Self = Self(0);", "Constants and types"),
        ("type Item: 'static;", "Constants and types"),
    ):
        probe.signature = sig
        got = _member_row(probe, "Probe")
        assert got and got[0] == group, (sig, got)
    assert _first_sentence("A flexible gap that claims\nall the space. More.") == (
        "A flexible gap that claims all the space"
    ), "a brief must join the lines its sentence was wrapped on"
    assert _first_sentence("Keys, e.g. `a.b`, stay. Next.") == "Keys, e.g. `a.b`, stay"
    # A brief is cut by what a reader sees: a link counts as its label, so
    # moving its target to a longer path changes nothing, and a cut never
    # falls inside a link.
    words = "word " * 30
    for target in ("crate::X", "crate::some::much::longer::module::path::X", "https://x.io/a/b"):
        linked = f"See [`Item`]({target}) and {words}end"
        assert _first_sentence(linked) == (
            _first_sentence(f"See [`Item`](crate::X) and {words}end")
            .replace("(crate::X)", f"({target})")
        ), (target, _first_sentence(linked))
        assert _rendered_len(_first_sentence(linked)) <= 160, _first_sentence(linked)
    plain = "alpha " * 40
    assert _first_sentence(plain) == plain[:159].rsplit(" ", 1)[0] + "…", "plain text cut moved"
    straddling = "x" * 150 + " [`a long label`](crate::a::b) tail"
    cut = _first_sentence(straddling)
    assert cut == "x" * 150 + "…", cut
    assert _rendered_len("[`A`](crate::a::b) [b][r] [`C`] d") == len("`A` b `C` d")
    for bad in ("](crate::", "](Self::", "](self)", "](TreeView)", "](../crates/", "[`Ref`]:"):
        assert bad not in nz, f"{bad} survived: {nz}"
    assert "`HStack`" in nz and "see `Ref`." in nz, nz
    assert "](../api/x.html)" in nz and "](https://x.io)" in nz, nz
    # A wrapped line that begins like a definition is prose: kept, links to
    # code. Dropping it once cut `LiveImage::with_handle`'s doc in half.
    wrapped = _clean_catalog_links(
        "Drive it, made beforehand with\n"
        "[`LiveImageHandle::new`]: the form a `teksu!` tree can use, where\n"
        "[`handle`](Self::handle) cannot be called.\n\n"
        "[`Ref`]: crate::Ref \"a title\"\n[`Other`]: crate::Other"
    )
    assert (
        "`LiveImageHandle::new`: the form a `teksu!` tree can use, where\n"
        "`handle` cannot be called." in wrapped
    ), wrapped
    assert "[`Ref`]:" not in wrapped and "[`Other`]:" not in wrapped, wrapped

    # Non-widget crate generalization (teksilo-data): re-exported types become
    # catalog entries, rustdoc links target the crate's own rustdoc dir.
    global SPEC
    _prev = SPEC
    try:
        SPEC = CRATE_SPECS["data"]
        dreg = build_registry()
        dfp = dreg.module_to_file["list_model"]
        assert dreg.widget_display.get(dfp), "list_model.rs should be a catalog entry"
        dpf = parse_file(dfp, dfp.stem, dreg.cfg_by_file.get(dfp.resolve(), []))
        dpage = format_catalog_markdown(
            dpf, title="ListModel", slug="list_model", api_base="../api",
            img_dir=Path("/nonexistent"),
        )
        assert "teksilo_data/list_model/index.html" in dpage, dpage[:400]
        didx = format_catalog_index(dreg, [dpf], _build_slugs([dpf]))
        assert "\n# Data Collections\n" in didx, didx[:80]
    finally:
        SPEC = _prev

    # Step 9: a queryable-but-not-cataloged crate, end to end. `core` has
    # catalog=False (it is not one of the four mdBook-catalogued crates) but
    # must still resolve/build/extract exactly like a cataloged one.
    _prev = SPEC
    try:
        SPEC = CRATE_SPECS["core"]
        assert not SPEC.catalog, "'core' must stay catalog=False for this to test the right thing"
        creg = build_registry()
        cfp = creg.type_to_file.get("theme")
        assert cfp is not None, "Theme should be resolvable by name in teksilo-core"
        cpf = parse_file(cfp, cfp.stem, creg.cfg_by_file.get(cfp.resolve(), []))
        assert any(item.name == "Theme" for item in cpf.items), (
            "Theme struct not extracted from teksilo-core"
        )
    finally:
        SPEC = _prev

    # `--catalog-all` must keep iterating exactly the four originally-cataloged
    # crates — every crate added to CRATE_SPECS above must never grow docs/ output.
    catalog_keys = {k for k, s in CRATE_SPECS.items() if s.catalog}
    assert catalog_keys == {"widgets", "data", "settings", "scene"}, (
        f"--catalog-all must visit exactly the four cataloged crates, got {catalog_keys}"
    )

    # UMBRELLA_REEXPORTS must only ever point at a live CRATE_SPECS key — a
    # renamed/removed table row would otherwise silently stop redirecting.
    for _name, _key in UMBRELLA_REEXPORTS.items():
        assert _key in CRATE_SPECS, f"UMBRELLA_REEXPORTS[{_name!r}] -> unknown crate key {_key!r}"

    # End-to-end umbrella redirect: `Theme` isn't in teksilo-widgets, but is
    # reachable via `teksilo::prelude::Theme` (owned by teksilo-core). A
    # lookup against the default 'widgets' registry should fall through.
    assert "theme" not in reg.type_to_file, "test assumption: Theme is not itself in teksilo-widgets"
    redirected_fp, used_key, _ = _resolve_across_crates(reg, "widgets", "Theme")
    assert used_key == "core" and redirected_fp is not None, (
        "umbrella redirect for 'Theme' should land on teksilo-core"
    )

    # The umbrella table stays AUTHORITATIVE over the crate sweep. 'Theme' is
    # defined in teksilo-core, teksilo-tokens and teksilo-inspector; only the
    # table knows which one `teksilo::prelude::Theme` is. If the sweep ever
    # runs first, this lands on whichever crate CRATE_SPECS declares earliest.
    assert len(_crate_owners("Theme")) > 1, (
        "test assumption: 'Theme' is defined in more than one crate"
    )
    assert UMBRELLA_REEXPORTS.get("Theme") == "core", (
        "test assumption: the table pins Theme to teksilo-core"
    )

    # Cross-crate sweep: a peer-crate type reachable as `teksilo::data::…` but
    # present in NO prelude, and therefore in no UMBRELLA_REEXPORTS row. The
    # skill advertises `cargo teksilo symbol ListModel`; before the sweep that
    # answered "unknown widget 'ListModel'" with three teksilo-widgets
    # suggestions, which reads to an agent as "this type does not exist".
    assert "ListModel" not in UMBRELLA_REEXPORTS, (
        "test assumption: ListModel is not a prelude re-export"
    )
    swept_fp, swept_key, swept_reg = _resolve_across_crates(reg, "widgets", "ListModel")
    assert swept_key == "data" and swept_fp is not None, (
        f"crate sweep for 'ListModel' should land on teksilo-data, got {swept_key!r}"
    )
    assert swept_reg is not reg, "sweep must return the OWNING crate's registry, not the caller's"

    # The other peer-crate types the skill names in the same breath.
    for _name, _expect in (
        ("TreeSlice", "data"),
        ("SelectionModel", "data"),
        ("MruList", "settings"),
        ("SceneCard", "scene"),
    ):
        _fp, _key, _ = _resolve_across_crates(reg, "widgets", _name)
        assert _fp is not None and _key == _expect, (
            f"{_name} should resolve to --crate {_expect}, got {_key!r}"
        )

    # A table-pinned type must not lose to a same-stem module of the active
    # crate: `Widget` is teksilo-core's trait, not `code_editor/widget.rs`, and
    # `Paint` is the canvas type, not `rich_text/paint.rs`.
    for _name, _expect in (("Widget", "core"), ("Paint", "canvas")):
        assert UMBRELLA_REEXPORTS.get(_name) == _expect, (
            f"test assumption: the table pins {_name} to {_expect}"
        )
        assert _name.lower() in reg.module_to_file and _name.lower() not in reg.type_to_file, (
            f"test assumption: {_name} is only a module stem in teksilo-widgets"
        )
        _fp, _key, _ = _resolve_across_crates(reg, "widgets", _name)
        assert _key == _expect and _fp is not None and "teksilo-widgets" not in str(_fp), (
            f"{_name} should resolve to {_expect}, got {_key!r} / {_fp}"
        )

    # A genuine typo draws its hints from every crate, tagged with the flag
    # that reaches each — the whole point is that the hint names `--crate`.
    _hints = _cross_crate_hints("LstModel", "widgets")
    assert any("--crate data" in h for h in _hints), (
        f"typo hints should reach teksilo-data, got {_hints}"
    )

    # A name in no crate at all still fails, and fails loudly.
    _none_fp, _, _ = _resolve_across_crates(reg, "widgets", "NoSuchTypeAnywhere")
    assert _none_fp is None, "the sweep must not invent a resolution"

    print("extract_widget_api.py self-tests passed.", file=sys.stderr)
    return 0


# ----------------------------------------------------------------------------
# CLI
# ----------------------------------------------------------------------------


def cmd_list(reg: Registry) -> int:
    # Show exported type names grouped by file.
    rows: list[tuple[str, str]] = []
    for fp, names in sorted(reg.widget_display.items(), key=lambda kv: kv[0].name):
        if not names:
            continue
        rel = fp.relative_to(REPO_ROOT) if REPO_ROOT in fp.parents else fp
        cfg = reg.cfg_by_file.get(fp.resolve(), [])
        cfg_s = f"  {{{_fmt_cfg(cfg)}}}" if cfg else ""
        rows.append((fp.stem, f"  {', '.join(names)}  ({rel}){cfg_s}"))

    if not rows:
        print("No catalog files found.", file=sys.stderr)
        return 1

    under = ", ".join(str(root.relative_to(REPO_ROOT)) for root in SPEC.srcs)
    print(f"{len(rows)} files under {under}:\n")
    for stem, body in sorted(rows):
        print(f"{stem}:")
        print(body)
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Extract public API + docs from teksilo-widgets source files."
        ),
    )
    parser.add_argument(
        "widgets",
        nargs="*",
        help="Widget names (type or module name, case-insensitive). "
        "e.g. Button HStack Dialog",
    )
    parser.add_argument(
        "--all",
        action="store_true",
        help="Extract every widget file.",
    )
    parser.add_argument(
        "--list",
        action="store_true",
        help="List available widgets and exit.",
    )
    parser.add_argument(
        "--format",
        "-f",
        choices=("md", "text", "json"),
        default="md",
        help="Output format (default: md).",
    )
    parser.add_argument(
        "--output",
        "-o",
        help="Write output to this file instead of stdout.",
    )
    parser.add_argument(
        "--md-dir",
        metavar="DIR",
        help="Generate one mdBook catalog page per widget into DIR "
        "(e.g. docs/widgets), plus index.md, and patch the generated region of "
        "docs/SUMMARY.md — only when DIR is inside docs/, so a scratch-directory "
        "run leaves the book's table of contents alone. Ignores positional widget "
        "names (always emits all).",
    )
    parser.add_argument(
        "--api-base",
        default=None,
        help="Base URL/path for the rustdoc API links in catalog pages. "
        "Default: the crate's docs.rs base, so a committed page resolves when "
        "read on GitHub; fix_book_links.py repoints it at the book's own "
        "/api/ tree at build time. Pass ../api to emit that directly.",
    )
    parser.add_argument(
        "--api-dir",
        metavar="DIR",
        help="Path to the built rustdoc tree (e.g. target/doc). When given, each "
        "catalog page's API link falls back to the nearest module that actually "
        "has a page, so private/cfg-gated modules don't 404.",
    )
    parser.add_argument(
        "--crate",
        choices=list(CRATE_SPECS),
        default="widgets",
        help="Which crate to extract / catalog (default: widgets).",
    )
    parser.add_argument(
        "--catalog-all",
        action="store_true",
        help="Generate the mdBook catalog for ALL crates into their default "
        "docs/<dir> and patch each SUMMARY region.",
    )
    parser.add_argument(
        "--test",
        action="store_true",
        help=argparse.SUPPRESS,  # run the catalog-generator smoke tests and exit
    )
    args = parser.parse_args(argv)

    if args.test:
        return run_self_tests()

    global SPEC

    def _api_dir() -> "Path | None":
        # Auto-use the built rustdoc tree if present, so a plain run still
        # resolves deep-links for private / cfg-gated modules instead of 404ing.
        if args.api_dir:
            return Path(args.api_dir)
        _doc = REPO_ROOT / "target" / "doc"
        return _doc if (_doc / SPEC.rustdoc).exists() else None

    if args.catalog_all:
        rc = 0
        for key, spec in CRATE_SPECS.items():
            if not spec.catalog:
                continue
            SPEC = spec
            reg = build_registry()
            out = REPO_ROOT / "docs" / spec.md_subdir
            rc |= cmd_md_dir(reg, str(out), args.api_base, _api_dir())
        return rc

    SPEC = CRATE_SPECS[args.crate]
    # A staged consumer tree may contain only non-widget crates. Named
    # lookups can still sweep those crates without the default widget source.
    if args.widgets and not SPEC.src.exists() and not (args.all or args.list or args.md_dir):
        reg = Registry([], {}, {}, {}, {}, {})
    else:
        reg = build_registry()

    if args.list:
        return cmd_list(reg)

    if args.md_dir:
        if not SPEC.catalog:
            print(
                f"error: '{args.crate}' ({SPEC.crate}) is queryable via "
                "--list / --all / <Name> but is not part of the mdBook "
                "catalog — CRATE_SPECS marks it catalog=False. Refusing to "
                "write pages for it; flip `catalog=True` in CRATE_SPECS "
                "first if this crate should join the book.",
                file=sys.stderr,
            )
            return 2
        return cmd_md_dir(reg, args.md_dir, args.api_base, _api_dir())

    file_cfg: dict[Path, list[str]] = {}
    # The registry each named lookup resolved in, for merging split impls;
    # `--all` prints every file already, so it merges nothing.
    file_reg: dict[Path, Registry] = {}
    # Names that are methods or free functions rather than types.
    member_pages: list[ParsedFile] = []
    if args.all:
        target_files = list(reg.files)
        for fp in target_files:
            file_cfg[fp] = reg.cfg_by_file.get(fp.resolve(), [])
    elif args.widgets:
        target_files = []
        seen: set[Path] = set()
        for name in args.widgets:
            fp, used_key, used_reg = (
                _resolve_across_crates(reg, args.crate, name)
                if "::" not in name
                else (None, args.crate, reg)
            )
            if fp is None:
                _, macros = _find_macros(name)
                if macros:
                    member_pages.extend(_macro_page(m) for m in macros)
                    continue
                bare, members = _find_members(name)
                if 0 < len(members) <= MEMBER_MATCH_LIMIT:
                    member_pages.extend(_member_page(bare, m) for m in members)
                    continue
                if members:
                    print(
                        f"error: '{bare}' is not a type, and {len(members)} types, "
                        f"traits or modules define it. Name one: "
                        f"{_member_candidates(bare, members)}.",
                        file=sys.stderr,
                    )
                    return 2
                variant, variants = _find_variants(name)
                if 0 < len(variants) <= MEMBER_MATCH_LIMIT:
                    member_pages.extend(_variant_page(variant, m) for m in variants)
                    continue
                if variants:
                    print(
                        f"error: '{variant}' is not a type, and {len(variants)} "
                        f"enums have a variant of that name. Name one: "
                        f"{_variant_candidates(variants)}.",
                        file=sys.stderr,
                    )
                    return 2
                hints = _cross_crate_hints(name.rsplit("::", 1)[-1], args.crate)
                hint_str = (
                    f" Did you mean: {', '.join(hints)}?" if hints else ""
                )
                print(
                    f"error: no type, module, method, function, enum variant or macro named "
                    f"'{name}' in any teksilo crate."
                    f"{hint_str}",
                    file=sys.stderr,
                )
                return 2
            if used_key != args.crate:
                via = (
                    "the teksilo umbrella prelude"
                    if UMBRELLA_REEXPORTS.get(name) == used_key
                    else "a crate sweep"
                )
                note = (
                    f"note: '{name}' isn't in {SPEC.crate}; resolved via "
                    f"{via} to {CRATE_SPECS[used_key].crate} "
                    f"(--crate {used_key})."
                )
                others = [
                    k
                    for k in _crate_owners(name)
                    if k not in (used_key, args.crate)
                ]
                if others:
                    note += " Also defined in: " + ", ".join(
                        f"{CRATE_SPECS[k].crate} (--crate {k})" for k in others
                    ) + "."
                if not os.environ.get("TEKSILO_EXTRACTOR_QUIET"):
                    print(note, file=sys.stderr)
            if fp not in seen:
                seen.add(fp)
                target_files.append(fp)
                file_cfg[fp] = used_reg.cfg_by_file.get(fp.resolve(), [])
                file_reg[fp] = used_reg
    else:
        parser.print_help(sys.stderr)
        print(
            "\nPass one or more widget names, --all, or --list.",
            file=sys.stderr,
        )
        return 2

    parsed: list[ParsedFile] = []
    for fp in target_files:
        pf = parse_file(fp, fp.stem, file_cfg.get(fp, []))
        if fp in file_reg:
            pf = merge_split_impls(file_reg[fp], pf)
        parsed.append(pf)
    parsed.extend(member_pages)

    if args.format == "json":
        rendered = format_json(parsed) + "\n"
    elif args.format == "text":
        rendered = "\n".join(format_text(pf) for pf in parsed)
    else:
        rendered = "\n---\n\n".join(format_markdown(pf) for pf in parsed)

    if args.output:
        Path(args.output).write_text(rendered, encoding="utf-8")
    else:
        sys.stdout.write(rendered)
    return 0


def _utf8_streams() -> None:
    """Write UTF-8 whatever the locale says.

    The docs this prints hold arrows, ellipses and non-Latin samples. On
    Windows a redirected stdout takes the ANSI code page, which cannot encode
    them, and the caller (`cargo teksilo symbol`, a pipe, a file) reads UTF-8.
    """
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if reconfigure is not None:
            reconfigure(encoding="utf-8")


if __name__ == "__main__":
    _utf8_streams()
    raise SystemExit(main(sys.argv[1:]))
