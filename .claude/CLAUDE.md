# Teksilo — Claude Code Reference

## Project Overview

Teksilo is a pure-Rust GUI framework for serious desktop applications. Architecture: retained widget tree with SwiftUI-style layout, AccessKit accessibility, wgpu rendering.

- **License:** MPL2.0 — Copyright (c) 2026-2026 FernTech, all rights reserved
- **Rust edition:** 2024 (resolver 3)
- **Author:** Cyril Jacquet

## Build Commands

```bash
cargo build                                    # Build all crates
cargo test                                     # Run all tests (headless, no GPU needed)
cargo run -p simple-button                     # Milestone 1 demo
cargo run -p text-and-layout                   # Milestone 2 demo
cargo run -p text-and-layout --release         # Release mode (much faster rendering)
cargo run -p widget-catalog                    # Browse all available widgets
cargo run -p widget-catalog -- --theme macos-dark    # …in a preset's true chrome (also macos-light, fluent-{light,dark}, kde-{light,dark}, material3-{light,dark}, intui-{light,dark}; `--theme system` starts in Native mode, Breeze's chrome on a KDE desktop); the title-bar ThemeSwitcher re-tints live but keeps the shapes the tree was built with
cargo test -p teksilo-core                        # Test a specific crate
cargo test -p teksilo-widgets                     # The facade: framework bundle, doc snippets, tests that span the widget crates
cargo test -p teksilo-widgets-base                # The base widgets, with the layout integration tests
cargo test -p teksilo-widgets-text                # The text field and the editor runtime
cargo test -p teksilo-widgets-editors             # RichTextEditor, CodeEditor, PlainTextEditor, LogView
cargo test -p teksilo-widgets-controls            # Buttons, toggles, check and radio, slider, segmented control, drop targets, ...
cargo test -p teksilo-widgets-fields              # TextInput, PasswordField, SearchField, SpinBox, FilePickerField, TextScaleControl
cargo test -p teksilo-widgets-pickers             # Calendar, DateEdit, TimeEdit, DateTimeEdit, DateRangeEdit, ColorPicker, ColorEdit, HexColorInput
cargo test -p teksilo-widgets-collections         # ListView, TreeView, TableView, TreeTableView, GridView, Repeater, standard rows, ComboBox, FontPicker
cargo test -p teksilo-widgets-containers          # TabWidget, DockingLayout, Splitter, ToolBox, Toolbar, MenuBar, TitleBar, StatusBar, GroupBox, GroupHeader
cargo test -p teksilo-widgets-dialogs             # Dialog, MessageBox, InputDialog, Wizard, Snackbar, toasts and the notification log, CommandPalette, ShortcutSettings, PrivacySettings, theme and language switchers
cargo doc --no-deps --open                     # Generate docs
cargo run -p drag-and-drop                      # Drag-and-drop showcase (in-view reorder + cross-widget export: Library ListView .exportable(Copy) → Playlist .accept_foreign_rows → Trash DropTarget; plus a multi-zone DropTarget: leading=play-next / centre=add / trailing=favourite, per-zone hints)
cargo run -p multi-window                      # Multi-window demo
cargo run -p recent-projects                   # MRU/persistence demo
cargo run -p rich-text-editor                  # Rich text editing
cargo run -p rich-text-viewer                  # Rich text viewing
cargo run -p code_editor                       # CodeEditor: gutter, current-line band, bracket auto-close/match, Ctrl+/ comment, smart Tab, Ctrl+D duplicate line/selection, Ctrl+Alt+↑/↓ and Alt-click multi-caret, Alt+arrows move-line, injected language-agnostic highlighter + completion. Also PlainTextEditor. See docs/code-editor.md
cargo run -p log_view                          # LogView: read-only append-only tail-following streaming view — windowed layout (only the visible rows shaped, ~4 MB flat at 100k+ lines), derived follow-tail, scrollback cap, injected per-line severity colour, windowed a11y. See docs/log-view.md
cargo run -p font-picker                       # FontPicker: list/search/filter all installed fonts (per-row in-font samples, script + monospaced filters), live preview
cargo run -p spin-box                          # Numeric input demo
cargo run -p password-field                    # Secure/password input (reveal toggle, masking, caps-lock)
cargo run -p tool-box                          # Tool box widget demo
cargo run -p teksilo-widgets-previewer            # Widget catalog previewer
cargo run -p data-grid                          # TableView showcase (1k rows × 7 cols, auto-measured variable row heights; --uniform for the fixed-height fast path)
cargo run -p tree-table-view                         # TreeTableView showcase (mock filesystem, auto-measured variable row heights)
cargo run -p data-collections                   # Repeater / ListView / TreeView showcase (exact + auto-measured variable row heights)
cargo run -p grid-view                          # GridView: virtualized 2D tile grid (adaptive, marquee, reorder, sections, sticky headers)
cargo run -p datetime-pickers                   # Calendar / DateEdit / TimeEdit / DateTimeEdit gallery
cargo run -p file-dialogs                       # Native file open / save / pick-folder showcase
cargo run -p file-drop                          # External (OS) drag-and-drop: DropZone showcase (files / text / URLs)
cargo run -p tooltips-showcase                  # Three-tier tooltip cascade demo (plain / rich / composite)
cargo run -p scene-showcase                     # Scene viewport: pan/zoom + heavyweight+lightweight tier mix
cargo run -p scene-corkboard                    # Scene-based story corkboard: `SceneCard` notes with real editors — drag the title strip to move a beat, drag its prose to select text, pan a beat off-screen and keep typing (the camera follows the caret), "Fit to text" hands every beat's height to its words
cargo run -p scene-magnetism                    # Scene magnetism: node-graph with typed snap-and-connect (item-drag-snap / port-drag wires / keyboard connect), persistent PathItem wires
cargo run -p scene-ink                          # Freehand ink on a scene page: every pen sample via `ctx.coalesced()`, a `WetLayer` that repaints alone, a dried stroke in `SceneLayer::Interleaved` between two notes. See docs/ink.md
cargo run -p chart-demo                         # BarChart / LineChart / PieChart (+ donut + center slot); planned redesign: gradient-vs-flat ChartStyle toggle, dashed grid, interactive legend, live strip-chart via ChartWindow — see docs/charts.md §14
cargo run -p toast-demo                         # Toast notifications + persistent NotificationLog + bell button + dialog
cargo run -p async-demo                         # teksilo-async: spawn_local + spawn_blocking + spawn_local_with (opt-in async executor)
cargo run -p tab-migration                      # Cross-TabWidget tab drag-and-drop (migrate tabs between two groups)
cargo run -p over-constraint                     # Graceful shrink / layout priority / height-for-width + inspector overflow stripes (F12)
cargo run -p collapsible-menu-bar                # MenuBar hamburger mode: responsive collapse + reveal-trailing-the-button + Alt/F10 keyboard reveal
cargo run -p native-menu                         # The application menu: declared by the application tree (ctx.set_application_menu), shown by MenuBar::application() and the macOS NSMenu; a window with a menu of its own (from_model), rows greyed while nothing takes their command, reactive checks, ⌘ key equivalents
cargo run -p web-view-demo                       # Embedded WebView (wry by default) behind a tab Switcher: dormancy/visibility bridge, JS↔Rust IPC, the page's dialogs and <select>, a popover over the page, a collapsing Toolbar; --features servo adds the Wayland engine (says which engine is in use). Linux needs WebKitGTK dev deps: see docs/web-view.md "Linux build dependencies" (apt: libgtk-3-dev libjavascriptcoregtk-4.1-dev libwebkit2gtk-4.1-dev …)
cargo run -p docking                             # DockingLayout: VS Code-style dockable IDE shell — centre editor + 4 collapsible/splittable/draggable sides, activity rail, per-corner ownership, drag-to-dock, Lock-layout toggle (DockPolicy) + disable-side, export/restore. See docs/widgets/docking.md
cargo run -p close-confirmation                  # Window close / quit confirmation: per-window WindowConfig::on_close_requested guard (CloseResponse::Defer + a CloseDecision the Save/Discard/Cancel box answers, which also answers a quit) + can_close/on_close_blocked sugar + a Quit button (ctx.quit). See docs/multi-window.md "Intercepting close / quit"
cargo run -p live-image-demo                     # LiveImage: a 720×1280 guest screen a 60 Hz producer thread redraws by dirty rects (no repaint, no relayout), Rotate (guest resize → the box reshapes), Pause producer (TEKSILO_IDLE_TRACE stays silent), Whole frames (the whole framebuffer through a LiveImageDiffWriter) + Still guest (identical frames at 60 Hz, window idle), Nearest, a second window on the same source, guest input mapped to source pixels. The F.3 probe target (example_live_image.py). See docs/live-image.md
cargo run -p live-image-bench --release --features live-image-timings -- --workload rects   # one LiveImage fed by a chosen workload (rects|full|copy, --size, --rotate-every, --second-window-at/-every, --churn, --seconds); tools/live_image_measure.py runs the AC6–AC14/G.1/G.2 scenarios with it (Linux, inside tools/reader/private_session.sh)
cargo run -p cad-view                            # GpuView: a flange drawn by the app's own renderer with the units of `teksilo::gpu::kit`; orbit / pan / zoom (the right button pans, its click opens the menu), picking, its features listed for a screen reader and the keyboard with `AccessObjects`, dimensions edited in real SpinBoxes an AnchorLayer holds on the part, context menu. The part is drawn again only when something it shows changes. See docs/gpu-view.md
cargo run -p timeline                            # GpuView beyond 3D: an hour of sound, 24 tracks and 2000 clips, drawn with the kit (`Rects` on two `Axis`, `f64` samples and tracks) and a shader of its own for the waveforms (why it is not a scene: docs/gpu-view.md). Wheel / pinch / right-drag / scroll bars, move, trim and snap clips, marquee, rename in place, playhead and ruler as siblings (playing renders the picture 0 times), clips read one by one with `AccessObjects`, or by track when they are too many. Measure: `cargo test -p timeline --release -- --ignored --nocapture`
cargo run -p floor-plan                          # GpuView under a transparent SceneView: 100 000+ walls, hatches (stencil) and names (`GpuCanvas`) drawn with shaders of its own on the kit's `View::flat`, one camera for both (the scene's four signals as a `PanZoom`). A click asks the GPU which wall it is (`IdPick`); the wall becomes a scene item while it is picked, then goes back to the drawing; notes are `SceneCard`s. A1 export at 300 dpi (`GpuViewHandle::export`), wireframe where the GPU has it (`gpu_request`), streets / houses / walls for a screen reader. Measure: `cargo test -p floor-plan --release -- --ignored --nocapture`
cargo run -p mind-map-3d                         # GpuView with depth: 1000 nodes, drawn with the kit (`Points`, `Lines`, and their names as `Labels` the nearer nodes hide), a `TreeView` outline beside it on the same selection, `.endless_drag()` orbit, a lighter picture while the camera moves (`Motion`), nodes added and removed meanwhile, renamed in a real field (`AnchorLayer::items`), read and travelled with `AccessObjects` (Enter goes in, Escape gives the camera back). Measure: `cargo test -p mind-map-3d --release -- --ignored --nocapture`
cargo run -p point-cloud --release               # GpuView with five million points (`--points N`; 1M in a debug build), drawn with the kit alone: a `Points` per tile, tiles from a thread through an `EventSource` and given to the GPU one a picture, `f64` national grid, distances measured by click or with M (`Look::in_front`), picking in the application's tiles along `Orbit::ray`. Measure: `cargo test -p point-cloud --release -- --ignored --nocapture`
cargo run -p terminal-demo                       # Terminal (Console): a real shell over a PTY (ConPTY/openpty), VT emulation by alacritty_terminal, view by Teksilo — colored output, cursor, scrollback, selection, Ctrl+C/Ctrl+Shift+C-V, mouse reporting, Role::Terminal a11y. Behind the umbrella `terminal` feature. See docs/terminal.md
```

## Tools

```bash
python3 tools/extract_widget_api.py --list                 # List all widget files
python3 tools/extract_widget_api.py Button HStack Dialog   # Extract public API + docs for widgets
python3 tools/extract_widget_api.py --all                  # Every widget
python3 tools/extract_widget_api.py Button -f json -o out.json   # JSON for tooling
python3 tools/extract_widget_api.py --all --md-dir docs/widgets  # Regenerate the mdBook Widget Catalog
python3 tools/bench_examples.py                          # Run benchmarks with report generation
python3 tools/build_corpus.py                            # Regenerate the teksilo-corpus data (committed)
python3 tools/build_corpus.py --check                    # CI staleness guard for it
python3 tools/build_corpus.py --check-vectors            # CI guard: pass 2 was not skipped
```

### `cargo teksilo` — the tooling consumers get

`crates/cargo-teksilo` is what an app developer installs (`cargo install
cargo-teksilo`). It exists because four things never leave this repository:
`docs/` ships in no crate, every `examples/*` crate is `publish = false`, the
skill lives in `.claude/`, and the automation probe harness lived only in one
app's repo. Everything it answers is matched to the teksilo the *consumer's*
app resolved, read from their `Cargo.lock`.

```bash
cargo teksilo symbol Button          # exact public API, for the version they pin
cargo teksilo search "<question>"    # hybrid BM25 + vector over guides + examples
cargo teksilo show <corpus path>     # a hit's document in full, offline (--lines A-B, --list)
cargo teksilo probe install                  # write the probe harness into scripts/teksilo_probe/
cargo teksilo init                  # probe + brief every agent configured in the project
cargo teksilo init -y    # install non-interactively
cargo teksilo agent install claude --user           # install only Claude instructions for this user
cargo teksilo update                 # refresh installed harness, instructions, companion binaries (-i, -y, --dry-run, --agent, --user)
cargo teksilo status                 # project and search model status (read-only)
cargo teksilo build-vectors          # MAINTAINER ONLY: re-encode the corpus (see below)
```

`init` installs the harness and instructions for detected agents, and prints a
`build.rs` snippet when no build script or `.cargo` configuration in the project
sets a Windows main-thread stack size (`windows_stack.rs`). Repeated
`--agent` options select targets explicitly and create missing directories;
`-y` skips confirmation. `agent install <agents...>` installs only instructions,
without a prompt. User scope supports `claude`, `vibe`, and `opencode` via
`agent install ... --user`, with no project harness.

Claude receives the full skill. Other agents receive rules or a managed region
in `AGENTS.md`; text outside managed regions is preserved. Differing generated
content requires `--force`. Run `model fetch` to download the search encoder;
initialization and search never download it. Search uses BM25 until cached.
`status` reports the project, and lists the user-scope instructions, flagging a copy that differs from this release's; `agent list --user` inspects them per agent.
`status --json` and `search --json` provide structured output.

Five things to know when changing it:

- **The corpus is generated and committed, and it is one file.**
  `tools/build_corpus.py` writes `crates/teksilo-corpus/corpus/index.json` —
  nothing else lives in that directory; `cargo teksilo build-vectors` then fills
  in the embeddings. Run them **in that order** — the generator carries existing
  vectors forward by chunk-text hash, so re-encoding is incremental, but only
  `build-vectors` can create them in the first place. Each chunk stores its own
  `text` and its `path` names the **original** file (`docs/scroll-area.md`,
  `examples/simple_button/src/main.rs`), so a search result cites a path that
  exists. Do not reintroduce copies of `docs/` or `examples/` under `corpus/`:
  that duplication is what this layout removed, and an edit landing in the copy
  was discarded silently by the next regeneration. The chunk key order in
  `build_corpus.py` and the field order of `Chunk` in
  `crates/teksilo-corpus/src/lib.rs` must stay identical — `build-vectors`
  refuses to run (`NotRoundTrippable`) when serde does not reproduce the
  generator's bytes.
- **The corpus is regenerated at release time, never in a feature commit.**
  The cargo-release hook in `crates/teksilo-corpus/Cargo.toml` runs both passes
  in the release commit. After editing an indexed document (`docs/`,
  `examples/`, the app guide, the skill), leave the corpus stale: do not run
  `build_corpus.py` or `build-vectors`. Until the release, CI's
  `build_corpus.py --check` step reports the staleness as a notice on pull
  requests and on main, and fails only on a tag (the Release workflow calls
  `ci.yml`), where a stale corpus means the release commit skipped the hook.
  The two tests whose oracle is the checkout itself,
  `teksilo-corpus`'s `every_chunk_line_range_reproduces_its_own_text_in_a_checkout`
  and `cargo-teksilo`'s `every_document_reconstructs_byte_exactly`, are
  `#[ignore]`d for the same reason, and the pre-release hook runs them by name
  right after it regenerates the corpus. Renaming either means renaming it in
  the hook, which otherwise matches nothing and passes.
- **Three payloads are embedded and CI guards their identity**:
  `embedded/extract_widget_api.py` against `tools/`, `embedded/skill/` against
  `.claude/skills/teksilo/`, and `embedded/probe/` (whose `tools.py` is
  generated from `TOOL_CATALOG` and conformance-tested). A fourth guard keeps
  `crates/teksilo/src/app_guide.md` (docs.rs and the corpus) identical to the
  skill's `reference/teksilo_app_guide.md`. `build.rs` declares
  every embedded file so `include_dir!` actually rebuilds — without it cargo
  reports "0 crates compiled" after a real change and ships a stale payload.
- **`semantic` is default-on but must stay optional.** It pulls `fastembed` →
  ONNX Runtime plus two other C/C++ sys crates. `--no-default-features` is a
  fully working tool (symbol, probe, setup, BM25 search) and CI builds both on
  all three OSes, so the escape hatch is proven rather than hoped for.
- **The shipped instructions carry one version stamp, and the release writes
  it.** "This copy ships with teksilo **X**" in the skill files and the
  `teksilo = "=X"` pins in the app guide are rewritten by the
  `pre-release-replacements` in `crates/teksilo-corpus/Cargo.toml`. Never add
  a hand-written freshness stamp ("verified against 0.12.1", "as of 0.14",
  "the 0.14 API line"): nothing rewrites it, so it is stale one release later.
  `cargo-teksilo`'s `no_shipped_instruction_dates_itself_by_hand` rejects them
  in the skill and the brief. Name a version only to say when something
  changed ("removed in 0.12", "needs 0.15 or later"), and keep counts that
  drift (tools, slots, guides) out of the prose for the same reason.

[tools/extract_widget_api.py](tools/extract_widget_api.py) parses widget source files in [crates/teksilo-widgets/src/](crates/teksilo-widgets/src/) and in each member crate it depends on (`crates/teksilo-widgets-*/src/`, read from the facade's manifest), and emits their `//!` module header, `pub struct`/`enum`/`type`/`const` declarations with `///` docs, and `pub fn` builder methods from inherent `impl Foo { ... }` blocks. Skips `impl Widget for Foo` trait plumbing and `pub(crate)` items. Accepts type names (`Button`) or module names (`button`); flags `#[doc(hidden)]` and `#[cfg(...)]` (the published catalog pages leave hidden items out, as rustdoc does). Use when reading a widget's public surface without opening the file, packing widget docs into LLM context, or auditing API coverage.

## Documentation site (mdBook + rustdoc)

The online docs are a **static site published to Cloudflare Pages** (`teksilo-docs.pages.dev`) by [.github/workflows/docs.yml](.github/workflows/docs.yml): [mdBook](https://rust-lang.github.io/mdBook/) renders the curated guides under [docs/](docs/) plus a generated **Widget Catalog** at the site root, and `cargo doc` renders the deep API reference under `/api/` (each catalog page deep-links to its widget's rustdoc module page). Build it locally with:

```bash
cargo install mdbook                                                       # once
cargo doc --no-deps -p teksilo-widgets -p 'teksilo-widgets-*'            # the /api reference, members included (build first)
cargo run -p teksilo-widgets-previewer --release -- --export-docs --density=compact,touch   # the catalog page images (needs a GPU)
python3 tools/extract_widget_api.py --all --md-dir docs/widgets --api-dir target/doc  # catalog + patch SUMMARY
python3 tools/fix_book_links.py docs                                       # ../crates → github.com/ferntech-eu links
mdbook serve --open                                                        # live preview, or `mdbook build` → ./book
```

- The generated **Widget Catalog** pages under `docs/widgets/*.md`, their preview images under `docs/widgets/img/*.png`, and the populated `<!-- BEGIN/END GENERATED WIDGETS -->` region of `docs/SUMMARY.md` **are committed** (so the book + its widget sidebar + its pictures build on any checkout); regenerate with the two commands above. Only `book/` (build output) is gitignored. Each page opens with a Qt-style table of contents — public types, then each type's functions in one table (constructors, builder methods, methods, associated functions, constants and types), linking to `<a id>` anchors placed before the entries — and the module doc follows under "Detailed description", its headings demoted two levels. The book colours function names through `docs/assets/teksilo-catalog.{css,js}` (`additional-css`/`additional-js` in `book.toml`); the pages themselves carry no styling.
- **Catalog page images** come from `cargo run -p teksilo-widgets-previewer -- --export-docs` — a headless batch that renders each widget through the production wgpu renderer into `docs/widgets/img/<slug>.png` (2×, light theme, sized to content). It needs a GPU adapter but no display server, and is **not** part of the docs CI job: the PNGs are committed, so regenerate them locally whenever a widget's appearance changes. `extract_widget_api.py` emits `![… preview](img/<slug>.png)` on a page iff that file exists, so a missing image degrades to a page without a picture. Subjects come from two registries, both keyed by the widget's *source file* (its stem is the page slug): the `WidgetCatalog` impls in the `preview_catalog` module of each member crate that has entries (`crates/teksilo-widgets-*/src/preview_catalog.rs`, behind its `preview` feature), and the documentation-only one-liners in the facade's [doc_snippets.rs](crates/teksilo-widgets/src/doc_snippets.rs), registered under the member crate's source path (`doc_snippet!(path, { … })`, optionally `size = (w, h)` for a widget that fills its parent) — a snippet **wins** over a catalog entry for the same file. Flags: `--export-docs=DIR`, `--only=slug,…`, `--dark`, `--scale=N`, `--all-subjects`, `--pages=DIR`, `--density=NAME[,NAME…]`. **Density is a pass**: `compact` is canonical and writes `img/<slug>.png`, every other density is *additive* and writes `img/<slug>-touch.png` / `-comfortable.png` beside it, so a denser run can never move a committed image. `teksilo_preview::PreviewPass` owns that naming rule and `extract_widget_api.py`'s `DENSITY_IMAGE_SUFFIXES` mirrors it — a page grows a `## Density` section iff a suffixed file exists, and the stale-image report knows a suffixed variant is not an orphan. A subject that renders essentially blank is reported and skipped rather than published; `every_doc_snippet_lays_out_without_panic` in the previewer binary's tests keeps the snippets building.
- [tools/fix_book_links.py](tools/fix_book_links.py) rewrites the guides' repo-relative source links (`../crates/…`) to absolute `github.com/ferntech-eu/teksilo` URLs and neutralizes rustdoc intra-doc links, so nothing 404s in the rendered book. It mutates the guide `*.md` **in place** (a build step — CI runs it on the runner; after a local preview run `git checkout -- $(git diff --name-only docs/*.md | grep -v SUMMARY)` to drop the guide edits). It is a no-op on the catalog pages (they carry only `../api/` links).
- **Guide programs compile.** A ```` ```rust ```` fence in `docs/` with `<!-- compile-check -->` on the line directly above it is compiled, not run, against the umbrella crate's default features and `gpu-kit` by the doctests of [teksilo-doc-guard](crates/teksilo-doc-guard/src/lib.rs) (`cargo test -p teksilo-doc-guard --doc`, part of `cargo test --workspace`). Mark complete programs only; a fragment, or a program that needs a non-default feature, another crate or `.ftl` files, stays unmarked.
- Smoke tests: `python3 tools/extract_widget_api.py --test` and `python3 tools/fix_book_links.py --test`. The Cloudflare deploy needs a Pages project named `teksilo-docs` + `CLOUDFLARE_API_TOKEN`/`CLOUDFLARE_ACCOUNT_ID` secrets.

The workspace has two member globs: `crates/*` for libraries and `examples/*` for runnable demos. Examples live under [examples/](examples/) (e.g. `simple_button`, `text_and_layout`, `widget_catalog`, `data_collections`, `dialogs_and_popovers`, `menus_and_dropdowns`, `splitter`, `tab_widget`, `title_bar_demo`, `internationalization`, `shortcuts_demo`, `recent_projects`, `drag_and_drop`, `multi_window`, `rich_text_editor`, `rich_text_viewer`, `spin_box`, `tool_box`).

## Widget Previewer

Storybook-style 3-pane (navigator / canvas / knob-form) explorer for the entire widget catalog. Run with `cargo run -p teksilo-widgets-previewer`. Widgets self-register via `inventory::submit!(&'static dyn CatalogEntry)` — no central registry file; adding a previewable widget is a single submission. Each entry declares typed `KnobSpec`s (live-editable properties) and `PreviewVariant`s (Default / Disabled / Loading / Error / etc.); the UI generates an editing form and a multi-variant canvas. Built-in PNG export per widget — the toolbar's "Export PNG" (`png_export.rs`) for one widget, and `--export-docs` for the whole catalog (see the documentation-site section below). Both go through `shot.rs`, which installs a real text backend, uploads the glyph atlas, and sizes the canvas to the widget's own height-for-width measurement — the three things a naive offscreen render gets wrong (text renders blank without the first two). Two CLI modes: standalone (whole catalog, default) and targeted (preview just one widget for fast iteration). Architecture is split deliberately: `teksilo-preview` is the trait + registry crate with no GUI dep — third-party widget libraries implement `WidgetCatalog` without depending on the previewer GUI; `teksilo-preview-ui` is the reusable GUI library so apps can build their own previewer binaries for app-specific widget catalogs; `teksilo-widgets-previewer` is the bundle binary for the stock catalog. Mode C (VS Code extension with CodeLens "Preview ▶" buttons inline in source) is designed but deferred.

Tests are fully headless — no Xvfb, no GPU, no display server needed.

## Coding Conventions

- **Module declarations:** Use 2018+ style (`mod foo;` with `foo.rs`), NOT `foo/mod.rs`
- **Builder pattern:** Fluent API throughout — `.child()`, `.spacing()`, `.style()`, etc.
- **Type erasure:** Non-generic Widget trait — concrete types erased at arena insertion
- **Unified Widget trait:** One trait for all widgets. `build(&mut self)` for composition, `paint()` for rendering.
- **Reactive properties:** `Signal<T>` for mutable state, `Prop<T>` for widget properties (static or signal-bound)
- **Event handlers:** Attached via `WidgetBuilder` methods (`.on_tap()`, `.on_hover()`, `.focusable()`) or `HandlerSet` in `build()`
- **Naming:** snake_case functions, CamelCase types, standard Rust conventions
- **Dependencies:** Centralized in workspace `[workspace.dependencies]`
- **No `mod.rs` files** — always use `foo.rs` alongside `foo/` directory
- **Error types:** Use `thiserror` (workspace dep) — `#[derive(thiserror::Error)]` with `#[error("...")]` per variant; `#[from]` for transparent conversions, `#[source]` for nested error chains. Don't hand-roll `Display` / `std::error::Error` / `From`.
- **Widget crates.** A widget lives in a `teksilo-widgets-*` member crate, never in the `teksilo-widgets` facade (which defines none). Put a new widget in the crate whose responsibility it shares (see Crate Architecture), and in the lowest one whose dependencies cover what it uses: a member depends only on the crates below it (base; text, controls; fields; pickers, collections, editors; containers, dialogs), never on a higher one or the facade.
  - **Facade re-exports:** a public module is `#[doc(inline)] pub use teksilo_widgets_<m>::module;` in the facade's `lib.rs`; its flat names are `#[doc(no_inline)] pub use module::Name;` (an item defined in teksilo-core or another non-widget crate keeps the default, its page is the facade's); `common`, `primitives` and `styles` are rebuilt from explicit lists. Never a glob: it gives each item a second page. A member's own `pub use submodule::X` inside a module the facade inlines also needs `#[doc(no_inline)]`. `python3 tools/find_duplicate_doc_pages.py` (after `cargo doc -p teksilo-widgets --no-deps` with the members' docs built) lists any item documented twice.
  - **Cross-crate plumbing:** an internal another widget crate needs becomes `#[doc(hidden)] pub` with a `// Used by <crate> (<what>)` line above it, with no stability promise; stateful types expose methods, not fields. Nothing becomes plain `pub` without a public API decision.
  - **Messages:** a widget's Fluent messages are in its crate's `locales/<24 tags>.ftl` (a key named from two crates is owned by the lower one, which exports a helper such as `modal::ok_label`); a crate that gains its first message adds `#[doc(hidden)] pub const LOCALES`, one `member_source(teksilo_widgets_<m>::LOCALES, $tag)` line in the facade's `locale_sources!`, and its own `tests/it/locale_parity.rs`.
  - **Catalog:** a member with catalog entries has a `preview` feature, a `#[doc(hidden)] pub mod preview_catalog` exporting `__preview_anchor()`, called from the facade's `link_preview_catalog()`; the per-crate entry and snippet counts are pinned by the count test in `crates/teksilo-widgets-previewer/src/main.rs`; update them with the entries. Doc snippets stay in the facade's `doc_snippets.rs`, under the member's source path.
  - **Tests:** a widget's unit and integration tests are in its member crate (one `tests/it/main.rs`, plus `tests/alloc_probes/` where a test counts allocations); the facade keeps only tests that span member crates. A member's dev-dependencies name only lower widget crates and `teksilo-widgets-testkit`, with a version. Member doctests start with the hidden line `# extern crate teksilo_widgets_<m> as teksilo_widgets;`; a doc link to a higher crate's item is plain code.
  - **Who depends on what:** a crate whose non-test code names three or more widget crates, or `framework_locales`, depends on the facade; otherwise on the members it names (`teksilo-app` and `teksilo-scene` on the base, `teksilo-theme-material3` on base and controls). Tests use the facade.
  - **Type names carry the member crate:** `std::any::type_name::<Button>()` is `teksilo_widgets_controls::button::Button`, and so are the names the inspector and the automation tools show. Never compare against a `"teksilo_widgets::..."` literal.
  - **Tools:** `tools/widgets_split_paths.tsv` says where each file of the former single crate went (`widgets_split_paths.py --check`; `--rewrite FILE...` updates prose); `tools/compare_widget_api.py` compares two `extract_widget_api.py -f json` extractions.

## Crate Architecture

```
teksilo-tokens          Pure data: Theme, Color, TextStyle, SpacingTokens, alignment
teksilo-kde-scheme      KDE Plasma's colour model and desktop settings, with no I/O (the environment is a
                     getter and files are text passed in, so it runs the same in a test): the KConfig
                     parser and `kdeglobals` cascade (`KdeConfigLocations`), `KdeColorScheme` (a
                     `.colors` file or kdeglobals; stock `breeze_light` / `breeze_dark`), KDE's colour
                     arithmetic to the byte (`math`), the Disabled / Inactive effects, `resolve()` →
                     every set in every state, `with_accent` (Plasma's accent application) and
                     `KdeDesktop` (scheme + the user's accent + fonts + animation speed +
                     `widgetStyle` + `breezerc`). Depends on teksilo-tokens alone. Clean-room: written
                     from `engineering/docs/kde-breeze-spec.md`, never from KDE or Qt source
                     (`tests/repo/clean_room_vocabulary.rs` guards it).
teksilo-canvas          Canvas API, RenderFrame, Path, Paint, geometry, TextBackend trait. Also `wake`
                     (RedrawWaker/WakeKind: wake one window from any thread), `image_geometry`
                     (ImageFit/ImageOrientation/ImageGeometry/PixelRect: placement, device-pixel
                     snapping, point↔source-pixel mapping) and `live_image` (LiveImageSource /
                     LiveImageWriter / write guard / consumer: a picture another thread rewrites,
                     pull-on-render; `LiveImageDiffWriter` for whole-frame producers — commits only
                     the changed rows, nothing (no lock, no wake) for an identical frame; `internal::LivePass<B>` is the ONE live-pass engine the wgpu
                     renderer and `testing::LiveImageMirror` both run). See docs/live-image.md and
                     engineering/docs/live-image.md. These sit in canvas, not a crate of their own,
                     because render consumes live pictures and depends on canvas but not core,
                     `RenderFrame` carries them, and producers stay GUI-free; a separate crate
                     would sit below canvas and save no rebuild, since canvas would depend on it
                     (weighed and declined 2026-10-07, engineering/docs/live-image.md §1). The
                     doc-hidden `sync` module swaps their atomics and locks for loom's under
                     `cfg(teksilo_loom)`.
teksilo-core            Widget traits, arena, layout, events, focus, state, gestures, overlays
teksilo-data            Reactive data models, designed as a *peer* of the GUI, not part of it: depends on
                     teksilo-core only for `Signal<T>` + `ObserverHandle`, so a CLI tool, validation pass,
                     Qleany ViewModel layer, or headless test can share a `ListModel<Project>` with a
                     `ListView` without pulling in the renderer. All handles are `Rc<RefCell<…>>` under
                     the hood — `.clone()` = share-by-handle, not deep-copy. Mutation methods are
                     written to drop the mutable borrow *before* notifying observers (intended to
                     avoid a re-entrant borrow on the notify path — verify in the code if it
                     matters). Concrete generic typing throughout — `ListModel<T>` / `TreeModel<T>` give
                     `&T` directly to delegates, no `QVariant`, no role integers.
                       • `ListModel<T>` / `ListDataSource` (escape hatch for huge / external sources).
                       • `TreeModel<T>` — tree *shape* only.
                       • `TreeSlice<T>` — **per-view** flattening + expand state. Two `TreeView`s on the
                         same `TreeModel` have independent expand state, so dual-pane file managers,
                         overview panes, and side-panel search results are one-line each. Slice exposes
                         `version: Signal<u64>` + `with_entry(idx, |t, FlatEntry| …)`.
                       • `TreeDataSlice<K, T>` — the same per-view flatten + expand + divergence, but
                         over an **external** indent-ordered source (Qleany entity store, DB, VFS)
                         instead of a `TreeModel`. Feed `Vec<TreeRow{key,item,depth}>` on each (re)load
                         via `set_source`; the engine derives the tree from the indent depth, keyed by
                         your domain `K` (so expand + keyed selection survive a full re-source — unlike
                         a `TreeModel` mirror whose `NodeId`s churn on rebuild). Implements
                         `TreeDataSource`; domain policy injected as closures (`set_reorder` /
                         `set_drag_policy` / `set_drop_resolver`, the resolver gets the target's item so
                         it needn't capture the slice). `T: PartialEq` (divergence compares content).
                         Ready-made counterpart to hand-rolling `TreeDataSource` for an outline. See
                         docs/data-models.md §4.4.
                       • `SelectionModel` — shared by ListView/TreeView, `Single`/`Multi`/`None` modes,
                         `selection_signal(): Signal<BTreeSet<usize>>`, anchor for Shift+click range.
                       • `SortFilterListModel<T>` — sort + filter projection over a flat source.
                       • Divergence side-channel: `TreeSlice` / `TreeDataSlice` / `SortFilterTreeModel` /
                         `SortFilterListModel` expose `first_changed_index() -> Option<usize>` —
                         the first visible index whose content may differ after the latest
                         rebuild (read synchronously from a change observer). Lets consumers
                         caching per-row state (e.g. measured row heights) keep the valid
                         prefix across the proxies' blanket Resets / reflattens. See
                         docs/data-models.md §13.
                       • `SortFilterTreeModel<T>` — same for trees, with three first-class strategies
                         via `TreeFilterMode`: `HideNonMatching` | `KeepAncestors` (show the path to
                         each match — VS Code / Spotlight behaviour) | `KeepDescendants` (match a node,
                         show its subtree). Wraps a concrete `TreeModel` (owns its own expand state).
                       • `TreeRowFilter<K, T>` — the sort/filter stage for the `TreeDataSlice` pipeline
                         (external trees): a pure `Vec<TreeRow>` → `Vec<TreeRow>` transform (same three
                         `TreeFilterMode` strategies + per-parent sibling sort) wired *below* the slice
                         via `set_source`, so there's one projection — not two stacked expand states like
                         a `SortFilterTreeModel`-over-`TreeDataSlice` would be. `KeepDescendants` surfaces
                         a matching subtree even under non-matching ancestors (intent-correct; differs
                         from `SortFilterTreeModel`'s flatten). It reshapes rows only, NOT expand state,
                         so while filtering call `slice.set_all_expanded(true)` (a reveal override that
                         preserves the persistent per-view expand set) so `KeepAncestors`' kept ancestors
                         don't hide the matches; `false` restores. See docs/data-models.md §4.5.
                       • `CheckedModel` + `TreeCheckedModel<T>` — per-row checkbox state parallel to
                         `SelectionModel`. Tree variant aggregates **descendant → ancestor**: 3 of 5
                         children checked = parent `Indeterminate`; all 5 = parent `Checked`. The
                         "Permissions" / "select files to back up" tristate pattern, handled in the
                         data layer rather than re-implemented per call site.
                       • `KeyedTreeCheckedModel<K>` — the domain-keyed twin of `TreeCheckedModel` (the
                         checkbox counterpart of `KeyedSelectionModel`): tristate tree checkboxes over a
                         `TreeDataSlice` / any `TreeDataSource`, tree shape injected as `children`/`parent`
                         closures (`from_source(slice.clone())`). State survives a re-source (keyed by
                         domain id); `prune_missing(exists)` drops deleted nodes AND re-aggregates the
                         ancestors they affected, `reaggregate()` re-derives all parents from the new
                         shape. See docs/data-models.md §6.1.
                       • `CheckState` (`Unchecked` / `Checked` / `Indeterminate`).
                       • `ChartModel<T>` — reactive multi-series chart data model for teksilo-charts
                         (BarChart/LineChart/PieChart): `SlotMap` arena keyed by `SeriesId` (stable,
                         like `NodeId`) + `order: Vec<SeriesId>`, mutate-then-notify, emits
                         `ChartChange` (series add/remove/move/rename/recolor/show-hide, point
                         push/insert/remove/update/replace) to observers and bumps one of two
                         `Signal<u64>`s — `structure_version()` (everything except color; bind
                         `Relayout`) / `style_version()` (`SeriesColorChanged` only; bind
                         `RepaintOnly`). `ChartSeries<T>`/`ChartDatum<T>` are its construction DTOs
                         (re-exported from `teksilo_charts`); `ChartSeries::visible` is a plain
                         `bool` — reactivity lives in the model's version signals, not the DTO.
                         `ChartWindow<T>` — last-N-points streaming projection (strip charts),
                         translates `ChartChange` incrementally instead of collapsing to `Reset`.
                         `ChartAggregate<T>` + `ChartAggregateFn` (Mean/Sum/Min/Max/First/Last/Custom)
                         — bucket/rollup projection (downsample a long series for display).
                         `ChartSelection` — the chart counterpart of `SelectionModel`, keyed
                         `HashSet<(SeriesId, usize)>` (not `BTreeSet`: `SeriesId` isn't `Ord`).
                         See docs/data-models.md §15.
                       • `debug_registry.rs` — opt-in registration for the Inspector's Models tab via
                         `ListModel::debug_named("…")` / `TreeModel::debug_named` /
                         `SelectionModel::debug_named`.
                     Reference: [docs/data-models.md](docs/data-models.md).
teksilo-settings        Persistent reactive prefs: SettingsStore (dotted-key Signal<T>), SettingsFile<T>,
                     PersistedListModel, MruList<T: MruEntry>, WindowStateService
teksilo-telemetry       Privacy-respecting product analytics built on teksilo-settings: ConsentStore,
                     InstallId, TelemetryBundle, recent-log ring buffer. Designed with GDPR/RGPD
                     constraints in mind (opt-in consent, anonymisation) — compliance is not
                     self-certified; assess against the actual requirements. Reference: docs/telemetry.md.
teksilo-analytics-plausible  Plausible adapter (anonymous mode). HTTP + retry/backoff + redb queue.
teksilo-analytics-native  Home-grown gRPC adapter for the Teksilo-operated teksilo-collector backend.
                     Anonymous + pseudonymous modes; bearer token + TLS; fetch + erase wired.
teksilo-analytics-otlp  OTLP/HTTP-logs adapter. Maps Teksilo events to OTLP LogRecords; worker
                     thread with batching, exponential backoff, flush-on-shutdown.
teksilo-telemetry-codegen  Proc-macro: `include_telemetry_schema!("events.yaml")` reads a YAML
                     manifest at compile time and expands to typed `emit_*` functions + enum
                     types. Validates required fields, prop types, enum variants, expiry dates.
cargo-teksilo-telemetry-lint  CLI schema-drift linter. Checks expiry, required fields, unused
                     events (declared but not emitted in src/), unknown prop types. Run as
                     `cargo teksilo-telemetry-lint`. CI mode: `--fail-on-warnings`.
teksilo-widgets         The facade over the nine `teksilo-widgets-*` member crates below; it defines no
                     widget. It is the crate applications and the umbrella depend on, and re-exports
                     every public path of the widget layer (about 100 widget modules and 30 layout
                     primitives: Button, ListView, TableView, MenuBar, Dialog, TextInput, ...) at the
                     paths they had before the split. It also holds `framework_locales()` (every
                     member's `LOCALES` plus the chart keys of its own `locales/`), the doc snippets
                     (`preview`), `link_preview_catalog()` (hidden; the previewer calls it so every
                     member's `inventory` catalog stays in the binary), and the tests that span
                     member crates. Features `preview`, `telemetry`, `debug-traces` forward to the
                     members. Where each file of the former single crate went:
                     `tools/widgets_split_paths.tsv`. Conventions: Coding Conventions, "Widget crates".
teksilo-widgets-base    The base of the split: what every widget is built from (layout and rendering
                     primitives, scrolling, animation wrappers, panel / card / popover surface /
                     modal scrim, the tooltip system, popup menus and the application menu model,
                     `common::{interaction, range_nav, text_nav, standard_edit, scroll, …}`). Depends
                     on no other widget crate. `teksilo-app` and `teksilo-scene` depend on it, not on
                     `teksilo-widgets` (their tests use the facade), so an edit above the base
                     rebuilds neither. Its doctests alias the facade name (`# extern crate
                     teksilo_widgets_base as teksilo_widgets;`) so the examples a reader sees keep
                     `teksilo_widgets::` paths.
teksilo-widgets-text    The text-editing layer: `TextInputField` (and its validation strip, mask and
                     validator), `EditSource`, the text input and text selection recipes, and the
                     editor runtime the rich text and code editors share with the field
                     (composition, the input system's journal and batch, notices, caret blink,
                     the paint pass). Depends on the base only. What the other widget crates use
                     of its internals is one `#[doc(hidden)] pub mod runtime`, lists by internal
                     module: the stateful types (`Composition`, `InputSystemState`, `CaretBlink`,
                     ...) are reached through methods only, so their invariants stay this crate's
                     (the input system's journal and batch are not reachable at all; a batch's
                     held events are released through `EndedBatch::release`). Owns no message and
                     no catalog entry.
teksilo-widgets-editors The multi-line document editors: `rich_text` (`RichTextEditor` and its
                     read-only viewer), `code_editor` (`CodeEditor`, `PlainTextEditor`, `LogView`),
                     `editor_shortcuts` (`FormatShortcut`, `CodeShortcut`), the rich text editor
                     recipe, and `common::{text_scroll, wrapped_caret}`. Depends on the base and the
                     text crate, whose `runtime` it uses, and on no other widget crate. Owns its
                     messages (`locales/`) and no catalog entry (its three doc snippets are the
                     facade's, under its paths); the `debug-traces` feature is its, forwarded by
                     the facade's.
teksilo-widgets-controls The self-contained interactive controls: `button`, `icon_button`,
                     `command_link_button`, `split_button`, `popover_widget`, `checkbox`,
                     `radio_button` / `radio_group`, `radio_tile` / `radio_tile_group`, `toggle`,
                     `slider`, `segmented_control`, `link`, `badge`, `avatar`, `progress_bar`,
                     `spinner`, `breadcrumb`, `banner`, `drop_zone`, `drop_target`, and their 16
                     recipes. Depends on the base only. Owns its messages (`locales/`, the
                     `a11y-builtin-*` button names among them: `icon_button::{search_label,
                     bell_label}` give the two the fields, data views and notification log name),
                     the `builtin-*` icons, its catalog entries (`preview` feature) and the sample
                     row of buttons the base's Card entry shows (`SampleActions`).
                     `teksilo-theme-material3` depends on it and the base, not on `teksilo-widgets`.
teksilo-widgets-fields The text-entry controls: `text_input`, `password_field`, `search_field`,
                     `spin_box`, `file_picker_field`, `text_scale_control`, and the search field and
                     spin box recipes. Depends on the base, the text crate (the `TextInputField` engine
                     every field wraps) and the controls (the buttons the fields embed). Owns its
                     messages (`locales/`) and its catalog entries (`preview` feature); its three doc
                     snippets are the facade's, under its paths.
teksilo-widgets-pickers The value pickers: `calendar`, `date_edit`, `time_edit`, `date_time_edit`,
                     `date_range_edit`, `color_picker`, `color_edit`, `hex_color_input`,
                     `common::datetime` (the date and time types, over `jiff`), and the calendar, colour
                     picker and date edit recipes. Depends on the base, the text crate, the
                     controls and the fields (`TextInput`, `SpinBox`). Owns its messages
                     (`locales/`, the month and weekday names among them) except the OK and Cancel
                     labels its calendar dialog shares with the message box and the input dialog,
                     which are the base's (`modal::{ok_label, cancel_label}`); owns its catalog
                     entries (`preview` feature); its seven doc snippets are the facade's, under its
                     paths.
teksilo-widgets-collections The data views: `list_view`, `tree_view`, `table_view`, `tree_table_view`,
                     `grid_view`, `repeater`, `standard_item` (`StandardListItem`,
                     `StandardTreeItem`), `combo_box`, `font_picker`, the row infrastructure they
                     share (`data_views`, `list_source`, `tree_source`, `common::{row_metrics,
                     row_offsets, ordered_move, list_nav, type_ahead, tree_expand, tree_a11y, ...}`)
                     and the combo box, grid view, list container, standard item and table recipes.
                     Depends on the base, the controls and the fields (the table's filter field and
                     the searchable combo box's `TextInput`), and on the text crate only through
                     them. Owns its messages (`locales/`, the row-move commands and announcements
                     among them), its catalog entries (`preview` feature), the property tests of the
                     row metrics and offsets with their `proptest-regressions/`, and the keyed
                     selection allocation probes (`tests/alloc_probes/`); its four doc snippets are
                     the facade's, under its paths.
teksilo-widgets-containers The layout containers and window chrome: `tab_widget` (`TabWidget`, `TabBar`),
                     `docking` (`DockingLayout`, `DockingModel`), `splitter`, `tool_box`, `toolbar`,
                     `menu_bar`, `title_bar` (with its window controls, frame and fallback window
                     menu), `status_bar`, `group_box`, `group_header`, and the splitter and tab
                     recipes. Depends on the base, the controls and the collections (the tab bar's
                     list source, row moves and drag preview), and on the fields and the text crate
                     only in its tests. Owns its messages (`locales/`, the docking layout's and the
                     window menu's among them), its catalog entries (`preview` feature), the
                     splitter's property tests with their `proptest-regressions/`, and the menu bar
                     integration tests (`tests/it/menus.rs`); its two doc snippets are the facade's,
                     under its paths.
teksilo-widgets-dialogs The dialogs, transient surfaces and ready-made panels: `dialog` (`Dialog`,
                     `DialogContent`), `message_box`, `input_dialog`, `stepper` (`Stepper`, `Wizard`),
                     `snackbar`, `toast` and `notification` (toasts, the notification log, its bell
                     button and dialog), `command_palette`, `shortcut_settings`, `privacy_settings`
                     (feature `telemetry`, which it owns and the facade forwards), `theme_switcher`,
                     `language_switcher`, and the snackbar and toast recipes. Depends on the base,
                     the text crate (the message box's `TabKey`), the editors (its details pane, the
                     palette's editor shortcuts), the controls, the fields and the collections; not
                     on the pickers nor the containers. Owns its messages (`locales/`, the
                     notification log's among them) and its catalog entries (`preview` feature);
                     its eight doc snippets are the facade's, under its paths.
teksilo-widgets-testkit  Test helpers the widget crates' unit tests share (the
                     assistive-technology `Listener`, touch and double-click drivers, `FocusSink`, a
                     minimal focusable leaf), the `locale_parity` checks each crate runs over its own
                     `locales/`, and the `counting_alloc` allocator each crate's `tests/alloc_probes/`
                     binary installs. Depends on the framework crates only, never on a widget;
                     named in `[dev-dependencies]` only, with a version, so the widget crates keep
                     their unit tests when packaged. Published with no stability promise (its README),
                     so `tools/semver-check.sh` skips it (`[package.metadata.teksilo] semver-check`).
teksilo-charts          BarChart, LineChart, PieChart (pie + donut, with center slot). Sits at the same tier
                     as teksilo-widgets — no dep on widgets. Series data is a `ChartModel<T>`
                     (teksilo-data, see above) — `Bar/Line/PieChart::new(model)`, no `Prop<Vec<…>>`
                     binding path. Tier-3 `ChartStyle` trait (teksilo-core::styles; 4 all-recipe
                     methods, no `make_*→WidgetId`) — its default `RecipeChartStyle` lives in THIS
                     crate, not in a widget crate's styles/ (the one styling exception — charts
                     don't depend on widgets), resolved `.style(...)` → `style_slots.chart` →
                     `RecipeChartStyle::default()`. Dashed/dotted gridlines (`AxisConfig::gridline_dash`
                     wins over the style's `BorderRecipe`) + gradient area/donut fills (`FillRecipe::
                     Linear/RadialGradient` via a custom `ChartStyle` + `Canvas::fill_path`'s
                     gradient-capable `Paint`). Per-datum `Role::GraphicsObject` a11y nodes
                     (`SyntheticKind::ChartMark`, name+numeric value) on every visible bar/point/slice.
                     Interactive legend (`.legend_interactive(true)` on Bar/Line, `ChartLegend::
                     interactive(true)`) toggles `ChartModel::set_series_visible` directly. BarChart
                     now has hover tooltips (parity with Line/Pie). Reference: docs/charts.md.
teksilo-scene           Pannable/zoomable scene viewport (Qt QGraphicsScene equivalent). Two-tier content
                     under one view transform: heavyweight `Widget`s placed at scene coordinates (focus,
                     animation, DnD, AT all survive embedding) + lightweight `SceneItem`s (paint-only,
                     no arena overhead, thousands cheap). Exact-shape hit-test,
                     per-item GPU cache, collision API, reactive `item_change_signal`. A standalone
                     `SceneMinimap` widget (a scene thumbnail + live viewport rect) is provided but
                     NOT auto-embedded — the app places it next to the view, fed by
                     `view.viewport_in_scene_signal()` + `Scene::item_thumbnails()` (both tiers). Demo
                     in `scene_showcase` (bottom-trailing overlay). Full a11y:
                     synthetic AT nodes per lightweight item with screen-projected bounds, rotor
                     categories, reparenting (visual tree ≠ AT tree), landmark roles, live regions.
                     **Shared model & multi-view**: `SceneModel` is a cloneable `Rc<RefCell<Scene>>`
                     handle (the `ListModel` pattern) — clone it into several `SceneView::with_model`
                     panes to render one scene many ways (overview+detail, same-doc multi-window,
                     headless reuse). Heavyweight content is stored as a type-erased payload via
                     `add_widget_item(payload, rect)` and each view builds its OWN instance through a
                     per-view delegate (`delegate_typed::<P>(|&P, ItemId| Box<dyn Widget>)`); mutate the
                     model once (`&self` mutators) and every view reconciles. `set_payload(id, p)`
                     rebuilds an item across views. Single-view `Scene::add_widget(w, rect)` (the `Once`
                     path) is kept as sugar. Selection is per-view by default; pass a shared
                     `SceneSelection` via `.selection_model(..)` to sync panes (reactive — cards bind the
                     selection signal, no rebuild).
                     **Magnetism**: typed snap-and-connect between anchor points ("magnets") on items.
                     Mechanism in scene, policy in the consumer: scene owns geometry, broad-phase, snap
                     math, feedback, the accept/reject predicate hook, and the connection event; the
                     consumer's predicate decides compatibility and `on_connect` decides meaning (scene
                     stores no connection state). `Magnet` = a local point + `MagnetRole` (advisory
                     Source/Target/Bidirectional) + type-erased payload. Three input methods, one
                     mechanism: item-drag-snap (mouse, lightweight items), port-drag wires (grab a
                     magnet handle), and a keyboard connect flow (`m` → arrows/Enter, any item kind);
                     reusable `SceneModel::compute_item_snap`/`compute_port_snap` serve heavyweight
                     consumers that drive their own drag. Synthetic `SceneMagnet` AT nodes +
                     roving `active_descendant`. `SceneView::magnetism(MagnetismConfig)`; demo
                     `scene_magnetism`.
                     **Item colours & theming**: lightweight items' fill/stroke/foreground fields are
                     `ColorProp`s (plain `Color` / theme role / `Signal<Color>` / `Signal<Role>`),
                     resolved at paint via `prop.resolve(ctx.theme, ctx.enabled)` against a new
                     `theme: &Theme` + `window_active: bool` + `enabled: bool` threaded onto
                     `SceneItemPaintContext` (mirrors the widget-tier `PaintContext`) — so a role fill
                     auto-desaturates on window blur with zero per-item code. Build-time `Signal`/role
                     colours are continuously reactive (`register_bindings` at `RepaintOnly`); live
                     `SceneModel::set_item_fill`/`clear_item_fill`/`set_item_stroke`/`clear_item_stroke`
                     mutate a mounted item's colour and emit `ItemChange::AppearanceChanged`
                     (repaint-only — evicts the item's paint cache, never relayout/rebuild). `RectItem`
                     gained `corner_radius` (`GroupItem` already had it); `RectItem`/`PathItem`/
                     `GroupItem` gained `stroke_styled(color, StrokeStyle)` for dashed/dotted/custom
                     strokes; `TextItem` gained `align(TextAlign::{Leading,Center,Trailing})`,
                     `rotation(radians)`, and `measure(&mut dyn TextBackend) -> Size`. Per-item a11y
                     overrides gained `access_value`/`access_numeric_value`/`access_numeric_range`/
                     `access_numeric_step` for gauge/value-mark-like items.
                     **Geometry constraint** (`constrain.rs`): snap-to-grid, axis lock, page
                     clamp and lane rules are ONE closure on the **model**
                     (`SceneModel::set_geometry_constraint`) — Qt's
                     `QGraphicsItem::itemChange` in the shape the borrow checker allows: the
                     scene is lent read-only and the decision is *returned*
                     (`ProposedChange { start, proposed, source, magnet_snapped }` +
                     `translation()`/`translated()` → `ChangeVerdict::{Accept, Adjust(frame),
                     Reject}`). The quantity is a **`TransformFrame`**, not a pointer position
                     and not a `local_pos`: snapping the cursor lands an item grabbed 37 dp
                     from its corner permanently off-grid, and `local_pos` is in the parent's
                     frame so one rule means two things across a parented scene. `Reject` ==
                     `Adjust(start)` (stateless refusal — a "freeze at the last accepted
                     sample" form would need history and then jump). **No phase parameter**, so
                     preview and commit cannot disagree. Consulted by the transform controller,
                     the lightweight item drag and the Alt+arrow nudge; opt-in for an app's own
                     drag (`constrain_move`/`constrain_frame`); **never** by a programmatic
                     mutator (`set_local_pos` lands where it says — snapping a document load is
                     `itemChange`'s own best-known trap). Writing the scene from inside it
                     panics naming the hook, via `SceneModel::write_guard`.
                     **Reversible-mutation seam** (`journal.rs`, `salvage.rs`): an observer
                     receives a `SceneChange` envelope — the `ItemChange` plus its `TxnId`,
                     `ChangeSource`, `HistoryMode` and whether it is ephemeral — so a data layer
                     can reverse a scene mutation without the scene owning undo.
                     `SceneModel::transaction(source, history)` is the scope (`squash` keeps
                     endpoints instead of the path, `abandon` drops a cancelled interaction);
                     `set_edit_sink` routes edits out. `Scene::take`/`restore` lift and
                     re-insert an item's **whole logical-AT slice** (its AT parent, the
                     survivors parented under it, relations at either end, live, landmark,
                     categories) **at the same `ItemId`** — a restore that minted a fresh id
                     would put the rectangle back and silently lose all five, on a crate whose
                     differentiator is per-item accessibility. `replace_item` is new content at
                     the same identity.
                     **Selection transform** (`transform_session.rs`): move / resize / rotate a
                     selection through one `TransformSession` — pointer, keyboard and AT — with
                     `TransformConfig` chrome (handles, labels, edge-pan), `LivePreview`, and
                     `TransformOutcome`. The whole gesture is ONE model write on release
                     (`apply_transform_delta` over a `TransformDelta::between` re-derived from
                     the constrained frame), so a constrained gesture is still one reversible
                     step and a cancelled one has nothing to roll back. `selection_roots` prunes
                     a selection to its roots in one pass over the ids (it was O(n²·depth) and
                     runs on the free hover path — `tests/perf/selection_roots_scaling_probe.rs`
                     gates it at <25× for 10× the items).
                     **Cards** (`scene_card.rs`): `SceneCard` is the container a heavyweight item
                     usually wants — surface, grab handle, selection ring, three `CardMode`s
                     (`Idle`/`Selected`/`Editing`) and ONE `Role::Group` — with no opinion about
                     what is inside it, which is why it is not called `NoteContainer`. The part
                     that cannot be written above the crate is the **gesture regime**, decided
                     structurally by the router's enrolment rules: the header owns its own
                     `on_drag` (so it moves the card), the body's press climbs to the card root's
                     `gesture_dead_zone` and stops (so a drag in an embedded editor selects text
                     and never marquees the page), and the trailing header slot gets a `DeadZone`
                     of its own (the `Accordion` precedent). A header drag previews as a node
                     transform, asks `SceneModel::constrain_move` per sample — the same door the
                     built-in drag uses — and commits ONCE through `apply_transform_delta`; it is
                     **anchored to the press and adds the preview back** (`D = (position − anchor)
                     + previewed`) rather than summing the recogniser's deltas, because the
                     preview moves the node the positions are localised against, so a summed delta
                     reads 40, 0, 40 for three even moves and loses the slop-crossing travel
                     permanently. Its a11y is node-for-node identical to the hand-rolled `Panel`
                     it replaces (the default `Card` surface asks for `Role::GenericContainer` so
                     the walker prunes it), with the container **named**. No `on_commit`: the
                     trigger is `focus_within`, written outside dispatch, so a callback there
                     could not be handed an `EventContext` — observe the mode signal.
                     **Content-driven size** (`SizePolicy::{Fixed,HeightForWidth,Intrinsic}` on the
                     entry, `scene.rs` + `view/layout_impl.rs`): a heavyweight entry can hand one
                     or both axes to its widget, measured in `place_children` (which runs before
                     any child's own layout, so the measurement is a pure query whose answer is
                     what the child is then given). **Only the cards a pass lays out are
                     measured** — the `ListView::auto_item_height` contract: an unrealised card
                     keeps the estimate `add_widget_item` was handed, so a pan still costs the
                     viewport and not the page. The write-back is `ItemChange::MeasuredSizeChanged`
                     — `is_edit() == false`, stamped `ephemeral`, counted out of
                     `structural_version` (so no AccessKit re-walk), and answered by a
                     **relayout** rather than a rebuild; `Scene::set_measured_size` is public for
                     an app measuring something the framework cannot. Changing the policy IS an
                     edit (`ItemChange::SizePolicyChanged`) and does dirty the views — a policy
                     that emitted nothing took effect only when something unrelated happened to
                     dirty the view. Non-idempotent bodies are bounded by `MeasureTrack`
                     (`view.rs`), which pins **nothing**: a contradiction on a pass nothing
                     external drove resolves to the larger of the two answers and scores a
                     strike, and at `MAX_CONTRADICTIONS` (2) the entry re-states the size the
                     model already holds — writing nothing, and a pass that writes nothing
                     schedules no successor. The discriminator is *who drove the pass*, not the
                     value pattern, so a user typing a character that wraps and then deleting it
                     is never mistaken for a flip-flop. **`ScrollIntoView`**: a `SceneView` clips, so it
                     is on the framework's reveal walk, and it now answers — a caret moving inside
                     an embedded `RichTextEditor` pans the camera to follow it, with no app wiring.
                     `target_bounds` arrives in SCENE coordinates (core projects the rect into
                     each ancestor's own space as it climbs; a card's arena bounds inside a
                     `SceneView` are its scene rect) and the applied shift is reported back in the
                     same space, so an outer `ScrollArea` is re-targeted to where the card will
                     land. Registered even on a non-interactive view (that flag gates camera
                     *input*), and it honours reduced motion, which the public
                     `SceneView::ensure_visible` cannot (no `EventContext`).
                     `SceneListAdapter<T>` (`from_model`/`from_source`, in `scene_list_adapter.rs`)
                     keeps a run of lightweight items in sync with a `ListModel<T>` /
                     `ListDataSource<Item = T>` via a `Fn(&T, usize) -> Box<dyn SceneItem>` delegate,
                     reconciling `DataChange` (rebuild-all on structural change, single-item rebuild on
                     `ItemUpdated`) — the data-adapter analogue of `ListView` for the lightweight tier.
                     Use cases: story corkboards, mind maps, node-graph editors, timeline views, CAD
                     canvases, simple maps. Sits at the teksilo-widgets tier and depends on
                     teksilo-widgets-base only (its tests use the facade); the heavyweight tier can be
                     any widget, which the application brings. See docs/teksilo-scene.md +
                     docs/teksilo-scene-a11y.md.
teksilo-text            TextBackend impl via text-typeset (external crates.io sibling)
teksilo-i18n            Fluent-rs runtime: LocalizedString, I18nManager, locale resolution, file watcher.
                     Also locale-aware formatters: NumberFormatter / TeksiloDateTimeFormatter
                     (Signal<T> → Signal<String>), TeksiloDateTime, plus a custom DATETIME() Fluent
                     function and a `bundle.set_formatter` callback so `{ NUMBER(...) }` and
                     `{ DATETIME(...) }` inside .ftl messages render correctly across locales.
                     Built on icu_decimal + icu_datetime + icu_calendar + intl-memoizer.
teksilo-i18n-macros     Compile-time tr! / tr_widget! proc macros (re-exported by teksilo-i18n).
                     Also tr_signal! / tr_signal_widget! — reactive variants that accept
                     Signal<T> args and return Signal<String> re-rendering on (any arg ∪
                     locale ∪ hot-reload) change.
teksilo-macros       teksu! DSL proc macro (re-exported by teksilo as teksu!)
teksilo-render          wgpu renderer: rect/SDF/quad pipelines, atlas upload, path atlas. The live pass
                     (`live_texture.rs`: one texture per window and live source, dirty uploads in
                     ≤ 8 MiB bands, staged fills, a parked pool, GPU mip chains for `Trilinear`),
                     `render_capture` (screenshots), `DeviceHealth`, `gpu_reclaim`, and
                     `live_texture_stats` / `live_texture_timings` (the latter in debug builds or
                     with the `live-image-timings` feature).
teksilo-platform        winit + AccessKit adapter, event translation, clipboard, OS theme,
                     native file dialogs (FileDialogBackend trait + RfdAsyncBackend),
                     external (OS) drag-and-drop (ExternalDndBackend trait + per-OS backends),
                     native (OS) menu bar (NativeMenuBackend trait + macOS NSMenu backend; behind the `native-menu` feature),
                     OS theme (`os_theme::query_native_desktop() -> NativeDesktop { os, kde }`, the KDE
                     reader on top of teksilo-kde-scheme; `OsThemeWatch` hears the desktop change)
teksilo-app             TeksiloAppBuilder, WindowManager, event loop. Exposes an async-agnostic
                     `on_loop_tick(poll_source, FnMut() -> bool)` hook + routes `AsyncCompletionPayload`
                     (a teksilo-core type) to a window's tree — the only core touch-points the
                     optional async executor needs. Also the native-theme seam
                     (`NativeThemeRequest`, `resolve_native_theme`, `TeksiloAppBuilder::native_theme`).
teksilo-async           Optional main-thread async executor (opt-in, OFF by default). `spawn_local` /
                     `spawn_local_with` / `spawn_blocking`, driven by teksilo-app's `on_loop_tick`
                     hook; runtime-free core (no tokio/async-std). `!Send` futures capture `Signal`s
                     and mutate them on resume (the owned-handles model); `spawn_local_with` delivers
                     a result with a fresh `EventContext`. The completion router
                     (`AsyncCompletionHandle` + `AsyncCompletionPayload`) lives in teksilo-core so
                     delivery routes through teksilo-app without a dependency cycle. See docs/async.md.
teksilo-tokio           Thin reactor adapter: `install_async_tokio()` + `TokioHandle`. Wraps each
                     executor tick in a Tokio runtime context so native Tokio futures
                     (timers/sockets/reqwest) can be `.await`-ed inside `spawn_local` bodies.
teksilo-async-std       Thin reactor adapter: `install_async_async_std()`; async-std's global reactor
                     needs no per-tick guard.
teksilo-webview         Embeddable `WebView` widget. wry's engines (WKWebView / WebView2 /
                     WebKitGTK) are native OS subviews on top of the wgpu pass; Servo renders
                     offscreen into a picture the widget draws in the pass
                     (`WebViewRendering::Surface`). Mirrors the platform-backend
                     pattern: swappable `WebViewBackend` → `WebViewHandle`, per-app
                     `WebViewRegistry` (app-state) routes JS→Rust / lifecycle events. Engine is
                     feature-gated (`wry-backend` default-on via umbrella `web-view`;
                     `servo-backend` additive for Wayland; `MemoryWebViewBackend` / `NoopWebViewBackend`
                     for tests / no-engine). Sits at the teksilo-widgets tier; depends only on
                     teksilo-core (the widget is self-contained — apps that don't embed web pay zero
                     compile time). See docs/web-view.md.
teksilo-gpu             `GpuView`, a widget an application draws with wgpu (umbrella feature
                     `gpu-view`, off by default; `teksilo::gpu`, with `teksilo::gpu::wgpu`, always the
                     renderer's own version). The app's `GpuRenderer` (`setup` / `render -> Next`) runs on
                     the UI thread with the window's device, inside error scopes and `catch_unwind`, into
                     textures of the widget's size, only when a redraw was asked for (`redraw_on(&signal)`,
                     `GpuRedraw` from any thread, `Next`) or the size changed. Depth and samples come from a
                     pool the views share (`teksilo-render`'s `gpu_scratch`), dropped two seconds after the
                     last picture by the event loop's `gpu_turn`, which draws no frame. The same turn gives what
                     was asked of the GPU (`teksilo-render`'s `gpu_answers`: `GpuFrame::read_back`, and the tiles
                     of `GpuViewHandle::export`, all drawn within one call and read back one per turn) and, when it
                     gave something, the loop runs `post_event` so the windows showing a signal it wrote draw.
                     `GpuCanvas` is a sheet of Teksilo's text and shapes the app's shader samples
                     (`GpuView::canvas`, `GpuFrame::canvas`): its closure records in the view's `paint`, only
                     while the sheet is stale, and it stays stale until `teksilo-render` takes it
                     (`GpuContentSource::take_sheets`, drawn by `renderer/sheets.rs` before the pictures are
                     asked for), because an eviction in the glyph atlas paints every window twice.
                     `TeksiloAppBuilder::gpu_request(GpuRequest)` (`teksilo-render`'s `gpu_request`, whose
                     `open_device` opens every device) asks for features and limits, as wishes.
                     `Canvas::draw_gpu_content`
                     carries an opaque `GpuContent` (teksilo-canvas); `teksilo-render`'s `gpu_content`
                     asks its `GpuContentSource` for the picture before the window's pass and draws it as a
                     quad (premultiplied unless opaque). Overlaid widgets are siblings in a `ZStack`;
                     `AnchorLayer` holds them on points of the model. The app's wgpu objects are the
                     renderer's `Resources`, which the view owns: after a GPU loss all of them, in every
                     window, must be dropped before Direct3D 12 opens another device
                     (`PlatformWindow::{has_gpu, release_lost_gpu, reopen_gpu}`,
                     `gpu_loss.rs`; `TEKSILO_LOSE_GPU=<seconds>` in a debug build). See docs/gpu-view.md and
                     engineering/brainstorms/gpu-view.md.
teksilo-gpu-kit         What most views in a `GpuView` need (umbrella feature `gpu-kit`, which brings
                     `gpu-view`; `teksilo::gpu::kit`): independent units an application keeps in its own
                     `GpuRenderer::Resources` and draws in its own pass. `View` (the camera and palette
                     uniform, `begin` → `Pass`, `pipeline(&Shader)` and `View::WGSL` for the application's own
                     shaders), `Lines` (instanced capsules, widths in points or model units), `Mesh` (lit, front
                     faces), `Points` (discs, or balls in model units), `Labels` (text with depth, on a
                     `LabelSheet` whose `canvas()` the view is given), `Grid`, `Orbit` (a plain `Copy` camera in `f64`, z up, kept in a `Signal`),
                     `OrbitInput` (drag, wheel, pinch, keys, `AccessObjects` entry), `Flight` (animated move),
                     `Motion` (a lighter picture while the camera moves). In two dimensions, `View::flat` (what is
                     drawn last covers), `PanZoom` (one zoom, a rotation, `framed` for an export), two `Axis` (a unit
                     per direction, with limits), `PanZoomInput` (either of them, or any `Plane`), `Rects` (round
                     corners, frames; `write` lists them again at each picture) and `IdPick` (what the GPU drew under
                     the pointer). `Shader::{stencil, writes}` for a hatch. Also
                     `Palette` / `Style` / `Look` (16 styles in a uniform: a theme, high contrast or an unfocused
                     window uploads no item; `Look::in_front` shows through what hides it), `pick`, `Shared` buffers (two views, one upload), and the
                     `testing` feature (a window without a screen, with pixels and timed frames). No scene, no object store, no
                     hidden subscription: the application lists its `redraw_on`. `sync(version, fill)` lists a
                     unit's items again only when the version changes, in `f32` from the list's own origin; the
                     picture uses an infinite reversed depth. No math crate is named. `publish = false` until the
                     plan's last step: engineering/brainstorms/gpu-kit.md.
teksilo-terminal        Embeddable terminal-emulator (`Terminal` / Console) widget. Teksilo owns the
                     *view* (grid render, keyboard→byte encoding, mouse reporting, selection,
                     `Role::Terminal` a11y, theming, lifecycle); the PTY + VT model are delegated to
                     `portable-pty` (ConPTY/openpty) + `alacritty_terminal` behind the
                     `TerminalEngine` trait (default backend feature `alacritty`; `MemoryEngine` for
                     tests). Unlike webview it renders INTO the wgpu surface (full a11y/theming, no
                     native subview). `TerminalController` (Weak handle, the ListModel pattern) drives
                     it from anywhere + exposes reactive `title/cwd/child_running/columns/rows/…`
                     signals; `ColorScheme` (16 ANSI + truecolor); Tier-3 `TerminalStyle`. Off by
                     default (umbrella `terminal` feature). Introduced a reusable framework
                     primitive, `WidgetBuilder::keyboard_capture(bool)` (a focused surface receives
                     every KeyDown raw, bypassing shortcut resolution, so Ctrl+C reaches the child).
                     Output reaches it through a `RepaintTrigger` (teksilo-core):
                     the PTY reader thread queues (bounded at 4 MiB) and requests a pull, and the
                     terminal's pull hook takes it in during the next layout, shown or not, so a
                     background terminal stays current and its window draws nothing for it. See
                     docs/terminal.md.
teksilo              Umbrella crate with re-exports and feature flags
teksilo-resources       Resource handling and embedding infrastructure
teksilo-preview         Storybook-equivalent infrastructure for desktop Rust widgets. `WidgetCatalog`
                     trait + object-safe `CatalogEntry` collected via `inventory`. Typed
                     `KnobSpec`/`KnobValue`/`KnobOverrides` for live property editing, `PreviewVariant`
                     enum for multi-state showcasing (Default/Disabled/Loading/Error/...), `SourceLoc`
                     for "open in editor" navigation. Zero GUI dep — third-party widget libraries can
                     implement the trait and stay independent of the previewer UI.
teksilo-preview-ui      Reusable 3-pane previewer GUI (navigator + canvas + knob-form, plus toolbar,
                     inspector pane, CLI parsing, PNG export). Apps build their own previewer binary
                     for app-specific catalogs by depending on this crate + their widget set.
teksilo-widgets-previewer Bundle binary that combines teksilo-widgets + teksilo-preview + teksilo-preview-ui to
                     preview the stock catalog. Two CLI modes: standalone (whole catalog) and
                     targeted (preview one widget).
teksilo-theme-material3 / teksilo-theme-fluent / teksilo-theme-macos / teksilo-theme-kde
                     Sibling design-language presets (tokens + Tier-3 chrome), reached as
                     `teksilo::prelude::{material3, fluent, macos, kde}::{light, dark}` behind the
                     umbrella features `theme-material3` / `theme-fluent` / `theme-macos` /
                     `theme-kde`. `teksilo-theme-kde` builds its colours from teksilo-kde-scheme.
                     See **Theming** below.
teksilo-inspector       In-app debug introspection panel (F12), `cfg(debug_assertions)` only.
                     Apps opt in with `install_inspector_in_debug()`. See docs/inspector.md.
teksilo-terminal        Embeddable terminal-emulator widget — see the fuller entry above.
teksilo-automation      GUI-free automation toolkit: serde DTOs, `execute(tree, ops, op, settle)`,
                     the 36-tool catalog, and the `wire` framing/token protocol. Core-only peer,
                     like teksilo-data.
teksilo-automation-mcp  The rmcp MCP server binary driving it (`--headless` / `--attach`).
teksilo-parse           Shared parser for the `teksu!` surface language.
teksilo-fmt / cargo-teksilo-fmt / teksilo-fmt-lsp
                     The `teksu!` formatter: library, `cargo teksilo-fmt` subcommand (a
                     pre-commit gate), and its LSP server.
```

Dependency flow: `tokens → canvas → core → data → widgets-base → widgets-text → widgets-editors → widgets` and `widgets-base → widgets-controls → widgets`, `widgets-text + widgets-controls → widgets-fields → {widgets-pickers, widgets-collections} → widgets`, `widgets-collections → widgets-containers → widgets`, `widgets-editors + widgets-fields + widgets-collections → widgets-dialogs → widgets` (the widget crates: `teksilo-widgets` is a facade over its `teksilo-widgets-*` members, none of which depends on a higher one), `widgets-base → {app, scene}` (both use only the base, and the facade in their tests), `widgets-base + widgets-controls → theme-material3` (its two recipes are the card's and the button's), `tokens → kde-scheme → {platform, theme-kde}` (the KDE colour model reaches the OS reader and the Breeze preset, and nothing else), `canvas → text`, `core + data → settings`, `canvas → render → platform → app`, `settings → app`, `i18n-macros → i18n`, `macros → teksilo` (the `teksu!` proc macro, re-exported by the umbrella), `core → preview`, `preview-ui → preview + widgets`, `widgets-previewer → (preview + preview-ui + widgets)`, `widgets-base → scene` (scene sits at the teksilo-widgets tier; its heavyweight content can be any widget, which the application brings), `core → webview` (webview sits at the teksilo-widgets tier but depends only on core; `teksilo-app` gains an optional dep on it under its `web-view` feature for event routing), `(app + core) → async → {tokio, async-std}` (optional executor; the `on_loop_tick` hook in app and the `AsyncCompletionHandle` types in core stay async-runtime-free, so teksilo-app never depends on teksilo-async), `(core + tokens + canvas + platform) → terminal` (renders into the wgpu surface, so unlike webview it needs no widgets dep either), `(core + canvas + render) → gpu → gpu-kit` (the application's wgpu renderer needs the window's own), `(core + canvas) → automation → automation-mcp` (GUI-free toolkit + its rmcp server binary; the core-only-peer shape teksilo-data has)

External sibling crates (maintained alongside Teksilo, released on their own cadence): `text-typeset` and `text-document`. Both are **ordinary crates.io dependencies** pinned in `[workspace.dependencies]`, so a fresh clone, a `cargo publish` and every CI job resolve them with no preparation step. `text-document` is re-exported up to the umbrella as `teksilo::text_document`, so a consumer reaches `TextDocument` without adding a second direct dependency. Working against local checkouts is a `[patch.crates-io]` in a gitignored `.cargo/config.toml` — see README, "Development environment".

## Unified Widget Trait (V2)

One trait for all widgets — leaf, container, composite, hybrid. The core seven, which is all most widgets touch:

```rust
pub trait Widget: std::fmt::Debug + std::any::Any {
    fn build(&mut self, _ctx: &mut BuildContext) -> Vec<WidgetId> { vec![] }
    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse; // required
    fn place_children(&self, _bounds: Rect, _proposal: SizeProposal, _children: &mut [WidgetPlacement], _ctx: &LayoutContext) {}
    fn paint(&self, _bounds: Rect, _canvas: &mut Canvas, _ctx: &PaintContext) {}
    fn accessibility(&self, _builder: &mut AccessNodeBuilder) {}
    fn children(&self) -> Vec<WidgetId> { vec![] }
    fn clips_children(&self) -> bool { false }   // ScrollArea, MaxSize
}
```

That block is an **excerpt** — the real trait in [crates/teksilo-core/src/widget.rs](crates/teksilo-core/src/widget.rs) carries ~25 defaulted methods. Read it before assuming a hook doesn't exist; the ones referenced elsewhere in this file are `type_name`, `cacheable_layout`, `as_any` / `as_any_mut` (needed for `ctx.with_widget_mut`), `preserves_children_on_rebuild`, `hit_shape`, `focus_reveal_rect`, `wants_after_paint` / `after_paint`, `wants_post_paint` / `post_paint`, `accessibility_children`, `wants_descendant_redirects` / `a11y_redirect_descendant`, `accessible_title_hint`, `initial_focus_hint`, `context_menu_key_target`, `tooltip_has_content`, `declare_shortcuts`, and `take_handler_set`.

`layout_response` is the only required method. It returns a `LayoutResponse { size, flex, min, shrink }` carrying the wanted size, a grow weight (`flex`) for positive slack, a compression floor (`min`), and a shrink weight (`shrink`) for over-constraint deficits. Most widgets just return a `Size` (auto-converts via `From<Size>` to fully rigid: `flex = 0`, `shrink = 0`, `min = size`); grow-bearing widgets like `Spacer`/`Expand` use `LayoutResponse::flexible(size, flex)`; shrink-bearing ones (`Shrinkable`, single-line `TextWidget`) use `LayoutResponse::shrinkable(size, min, shrink)`. See **Layout Model** below.

- **Leaf** (TextWidget, RectWidget): `layout_response` + `paint`
- **Container** (VStack, HStack, ZStack): `layout_response` + `place_children` + `children`
- **Composing** (Button, Checkbox): `build` + `layout_response` (delegates to child) + `accessibility`
- **Hybrid** (Card, ScrollArea): `build` + `paint`

### Widget insertion

- `tree.add(w)` — add any widget to the tree
- `tree.add_child(parent, w)` — add as child of another widget
- `ctx.add(w)` — inside `BuildContext` during `build()`
- `ctx.add_boxed(w)` — inside `BuildContext`, accepts `Box<dyn Widget>`

## Layout Model

SwiftUI-style negotiation: parent proposes size → child responds with a `LayoutResponse` → parent distributes the main axis, measures the cross axis at each child's final main size, then places. All in logical pixels. `Leading`/`Trailing` instead of Left/Right (RTL-aware).

**`LayoutResponse { size, flex, min, shrink }`.** Four quantities drive a stack's distribution along its main axis: `size` (wanted/ideal — the growth floor), `flex` (grow weight for positive slack), `min` (hard compression floor), `shrink` (shrink weight for an over-constraint deficit). `flex` and `shrink` are independent (CSS-flexbox: grow vs shrink). `From<Size>` and `rigid`/`flexible` default to `min = size`, `shrink = 0` (fully rigid). See `LayoutResponse::shrinkable(size, min, shrink)` / `.with_min` / `.with_shrink`.

**Grow (positive slack).** `HStack`/`VStack` honor every child's wanted size as a floor, then distribute leftover **slack** (`bounds − Σ wanted − spacing`) proportional to `flex`. Default flex `0.0` (rigid); `Spacer`/`Expand` return `1.0`. Ratios are first-class:

```rust
HStack::new()
    .child(Expand::new().flex(1).child(panel_a))   // 1/3 of slack
    .child(Expand::new().flex(2).child(panel_b))   // 2/3 of slack
```

`Expand::new()` defaults to `flex(1)` and stretches its child to its bounds. Default basis is **zero** (CSS flex-basis: 0). Call `.respect_intrinsic()` for **auto** basis. `Center::new()` centers a child within the space it is **given** — fills a bounded axis, **shrink-wraps to the child on an unbounded one**, and reports `flex = 0`. It is *not* a synonym for `Expand::new().align_child(CENTER)` (`flex = 1`): a bare `Center` does **not** claim a stack's slack (it sizes to its child on the open main axis, like Flutter's `Center`/`Align`) — wrap it in `Expand` to center within leftover space (`Expand::horizontal { Center { w } }`).

**Shrink (over-constraint).** When children exceed the bounds, the deficit is distributed across children with `shrink > 0` proportional to their shrink weight, **never below `min`** (iterative clamp-and-redistribute). Shrink is **opt-in**: rigid by default → overflow. The one widget that opts in natively is **single-line / ellipsis `TextWidget`** (truncates to fit; `.min_shrink_width` / `.no_shrink` to tune) — truncating *display text* is expected. **Controls are deliberately rigid** (`Button` / `IconButton` / `Badge` / `ComboBox` size to content and overflow): a truncated *action* label reads poorly, so the desktop convention is to overflow excess actions into a menu — see `Toolbar` below. Wrap `Padding` / `ZStack` / `MinSize` propagate flex+shrink+min; the `Shrinkable` wrapper (the shrink counterpart to `Expand`) opts arbitrary content in: `Shrinkable::new().min_width(40.0).child(w)`. "Compress A before B" = give A `shrink>0`, B `shrink=0`. A stack only advertises its aggregate grow/shrink to its parent on its **own main axis** (so an `HStack` with a horizontal `Spacer` inside a `VStack` doesn't grow vertically).

**Height-for-width.** Because the main axis is decided before the cross axis is measured, a child whose height depends on its width (wrapped text, aspect-ratio image) reports the **correct** height at its final width, and that height propagates up the tree. A per-pass layout memoization cache (`WidgetArena::cached_layout_response`, keyed `(id, proposal)`, cleared each pass) keeps the main-then-cross queries O(n); widgets that mutate state in `layout_response` must keep it idempotent, or opt out via `Widget::cacheable_layout() -> false`. `LayoutContext::measure_intrinsic(id, proposal)` measures a widget's intrinsic size **regardless of activation** (even dormant/collapsed widgets + their dormant subtrees) — used by adaptive layouts (e.g. `Toolbar` overflow) that must size items they keep hidden.

**Overflow `Toolbar`.** [`Toolbar`](crates/teksilo-widgets-containers/src/toolbar.rs) is a command bar (`ToolbarAction` / `ToolbarItem`) that collapses excess commands into a trailing `⌄` menu (Qt extension / NSToolbar overflow / WinUI CommandBar). Per-action overflow `priority` (lowest collapses first), `always_overflow` (WinUI secondary commands), `toggle` (checkable), separators, flexible space, `display_mode`, `orientation`, `is_overflowing()` signal. **Custom widgets**: `ToolbarItem::custom(w)` is pinned (never collapses); make it collapsible by declaring an overflow form — `.overflow_as(action)` (a menu row; an icon-only control reuses its icon as the menu glyph), `.overflow_widget(|| Box::new(...))` (a *live* embedded control, e.g. a `ComboBox` bound to the same signal, that stays usable while collapsed), or implement the `ToolbarOverflow` trait + `ToolbarItem::collapsible(w)`. The chevron drop-down is a real `MenuList` (size-to-content, focus-on-open, arrow/Home/End/Enter nav) driven by `MenuList::item_when` (conditionally-visible menu rows). Full ARIA toolbar a11y: `Role::Toolbar` + orientation + name, roving tab-index with arrow / Home / End navigation (the roving suppression reaches composite controls — Tab doesn't stick on a `ComboBox`), chevron `HasPopup::Menu`; overflowed commands are dormant (no AT duplication), represented by their menu rows. Built on `measure_intrinsic` (so collapsed items reappear correctly as the bar widens). Reactive `access_hidden` (`impl Into<Prop<bool>>`) is a related primitive for reactively hiding any node from AT. Reference: [docs/widgets/toolbar.md](docs/widgets/toolbar.md).

**Over-constraint debugging.** The debug inspector paints Flutter-style yellow/black **overflow hazard stripes** wherever a distributing container's children still spill past its bounds — on by default (F12). See [docs/inspector.md](docs/inspector.md). Demo: `cargo run -p over-constraint`.

**Layout primitives** (in [crates/teksilo-widgets-base/src/primitives/](crates/teksilo-widgets-base/src/primitives/); `ValidationStrip` and `TextInputField` in `crates/teksilo-widgets-text/src/primitives/`): `HStack`, `VStack`, `ZStack`, `Grid`, `Wrap`, `Padding`, `Spacer`, `Center`, `Expand`, `Shrinkable`, `FixedSize`, `MinSize`, `MaxSize`, `AspectRatio`, `Switcher`, `Divider`, `DeadZone`, `IconWidget`, `ImageWidget`, `ImageMask`, `MasonryLayout`, `ColumnFlow`, `FormLayout`, `AnchorLayer`, `ValidationStrip`, `TextInputField`

**`ColumnFlow`** (responsive reflowing columns) — the newspaper / CSS multi-column model, and the one flow container whose **column count follows the width**: `N = floor((avail + gap) / (min_column_width + gap))`, capped by `max_columns`; when the width no longer affords N columns it drops to N−1 and **re-partitions every child**. Distinct from its neighbours: `MasonryLayout` has a *fixed* count and packs into the shortest column; `Wrap` is row-major line-breaking; `Grid` is static tracks; `GridView` is a virtualized `ListModel`-bound data view. Children are **atomic** (never split across a column) and distributed as **contiguous source-order runs**, so source order == visual reading order == focus order at every count — which is *why* Masonry's shortest-column packing isn't reused (it interleaves, divorcing visual from source order; focus traversal and the AT walk both derive from tree order). Balance minimises the tallest column via a fixed-iteration bisection (greedy fill is the feasibility oracle), uses exactly *k* columns when `n ≥ k` (no stranded trailing column), and is re-run from scratch in both `layout_response` and `place_children` (no persisted partition state — the Masonry pattern; determinism comes from the fixed iteration count). **a11y by construction**: default `Role::GenericContainer` with *no* properties, so the walker **prunes** it and promotes children in source order — for a layout primitive, maximum accessibility is being invisible to AT while preserving order; setting any property (even orientation) would make it AT noise. Deliberately **not** `Role::Grid` (that ARIA pattern mandates arrow-key cell nav + roving focus, which `GridView` implements and this doesn't). `.semantic_list(true)` opts into `Role::List` + per-child `Role::ListItem`/posinset/setsize via a private layout-transparent wrapper (the `list_item_a11y.rs` precedent). No `aria-flowto` needed. Knobs: `min_column_width` (240 dp default) / `max_column_width` (Kirigami `CardsLayout` pairing — stops 1900 dp columns on a 4K display) / `max_columns` / `column_spacing` / `item_spacing` (both `Prop<f32>`) / `alignment` (only bites when `max_column_width` leaves leftover) / `column_rule` (decorative, no a11y node) / `column_count_signal()` (published from `place_children` behind an equality guard — the `Toolbar::is_overflowing` pattern; **safe for `RepaintOnly`/`AccessibilityOnly` consumers and for `Relayout` consumers that don't feed back into its own width**). Rigid (`flex = 0`, `shrink = 0`) — adapts when width is decided *for* it (VStack child / ScrollArea / window root), not as an `HStack` main-axis child (wrap in `Expand`); same as `Wrap`. Compose with a `ScrollArea` (it reports the tallest column as its height); it does **not** embed one. Column-count math is shared with `GridView` via `common/column_geometry.rs` (`ColumnGeometry` + `WidthPolicy`, extracted from `grid_view/layout/columns.rs` — the `common/row_offsets.rs` precedent). Reference: [docs/layout-primitives.md §5.4](docs/layout-primitives.md). Demo: `cargo run -p widget-catalog` (Layout tab — narrow the window).

**`DeadZone`** (gesture isolation) — a layout-transparent wrapper whose subtree is a **gesture dead zone**: a pointer press inside it never arms a drag/swipe on an ancestor. Wrap interactive controls (buttons, a `⋮` menu, a slider) placed inside a draggable/swipeable container (a dock-panel header, a card, a list row, a scene item) so clicking them — *even with the few px of jitter a real click carries* — can't start the ancestor's drag, while the container drags everywhere else. The framework counterpart of Electron's `-webkit-app-region: no-drag`. Robust **structurally**, not by a recognizer-timing race: it sets the node-level **`gesture_dead_zone`** flag (a `WidgetBuilder` / `HandlerSet` builder, mirroring `event_pass_through`) which [`arm_drag_observers`](crates/teksilo-core/src/widget_tree/event_dispatch_impl.rs) honours by stopping the ancestor-arming walk at the boundary (so it survives the descendant-tap-cancel/capture-release path a no-op "absorber" loses to). Used by the `Accordion` trailing slot so dock-header action buttons don't drag the panel. **Layout-transparent for the *full* `LayoutResponse`** — it forwards its child's `flex` / `shrink` / `min` (via `child_layout_response`), not just the size, so a shrink-to-fit child (e.g. a header-action `Toolbar`) still collapses when wrapped: flattening to a bare `Size` would make the wrapper rigid (`shrink = 0`) and over-constrain a tight dock header. [crates/teksilo-widgets-base/src/primitives/dead_zone.rs](crates/teksilo-widgets-base/src/primitives/dead_zone.rs).

**Rendering primitives:** `RectWidget`, `TextWidget`

**Text editing primitives:** `TextInputField`

## Signals & Reactivity (V2)

- `Signal<T>` — unified reactive type. `Signal::new(value)` for mutable, `signal.map(|v| ...)` for derived
- Multi-source combinators: `a.zip(&b)` / `a.zip3(&b, &c)` on any `Signal<T: Clone>`; `a.and(&b)` / `a.or(&b)` / `s.not()` on `Signal<bool>`. Derived signals dirty-track **every** upstream root, so widgets binding to a composite predicate re-render on any source change.
- Switch/bind combinator: `selector.flat_map(|t| pick_signal(t))` returns a `Signal<U>` whose value **and** dirty-tracking follow the inner signal chosen by the closure from `selector`'s current value; when `selector` changes it re-selects and follows the new inner (reactive "switchLatest"). Binding stays O(1) via a single composite source that resolves the active inner on each dirty-poll. Use to track the *active* item's reactive flag out of a set — e.g. gate a Next button on the currently-shown step's completion `Signal<bool>`.
- `Prop<T>` — widget property type: `Prop::Static(T)` or `Prop::Bound(Signal<T>)`. Methods accept `impl Into<Prop<T>>`
- `ColorProp` / `TextStyleProp` — theme-aware prop types for colors and text styles. See **Theming** below.
- `ObserverHandle` — RAII guard. Dropping removes the callback (no memory leak)
- `BindingLevel::RepaintOnly` (color changes) vs `BindingLevel::Relayout` (size changes)
- Color-accepting methods take `impl Into<ColorProp>` — accepts `Color`, a role (`TextRole`, `SurfaceRole`, `BorderRole`), a `Signal<Color>`, or a `Signal<Role>`. Prefer roles for theme-driven colors; a bare `Color` is frozen.
- `ctx.signal(value)` — create in build(), `ctx.effect(&signal, |v| ...)` — scoped effect (auto-cleaned on rebuild)
- `Signal<f32>::animate_to(target, duration, easing)` — smooth animation

`Signal`/`Prop` are the only reactivity vocabulary. The legacy `State<T>` / `DerivedState<T>` / `Reactive<T>` types and their `teksilo-core::state` module have been **removed** — if you find a reference to them anywhere, it is stale.

## Animation System

Smooth animated transitions for `Signal<f32>` values. The recommended path is
the fluent **`ctx.animate()`** spec builder — it captures `MotionTokens` and
the platform reduced-motion preference at build time, picks pixel-stable
defaults for looping animations, and provides a one-call `to_or_snap()` that
respects accessibility settings.

**Recommended API (one-shot, theme-aware):**
```rust
// In build():
let sidebar_width = ctx.animated_signal(300.0);
let sidebar = ctx.add(FixedSize::new().width(sidebar_width.clone()).child(content));
let slide = ctx.animate().normal().standard();   // duration_normal + easing_standard

// In a handler:
slide.to_or_snap(&sidebar_width, 0.0);   // snaps under prefers-reduced-motion
```

**Recommended API (looping with sub-perceptual epsilon):**
```rust
// `sweep()` reads `duration_indeterminate_sweep` AND turns on looping
// mode with epsilon = 1/255 + 60 Hz frame interval defaults.
ctx.animate().sweep().linear().to(&sweep_pos, 1.0);
```

`AnimationSpec` presets (all `pub fn ... (self) -> Self`):

| Method | Pulls from `MotionTokens` |
| --- | --- |
| `.instant()` | `duration_instant` |
| `.fast()` | `duration_fast` (tooltip fade, interactive feedback) |
| `.normal()` | `duration_normal` |
| `.slow()` | `duration_slow` |
| `.collapse()` | `duration_collapse` (accordion / disclosure tween) |
| `.sweep()` | `duration_indeterminate_sweep`, plus implies `looping()` |
| `.duration(d)` | explicit `Duration` |
| `.standard()` | `easing_standard` (the Int-UI mild ease-out) |
| `.linear()` / `.ease_in_out()` / etc. | explicit `Easing` |
| `.looping()` | sub-perceptual `epsilon = 1/255` + 60 Hz frame interval |
| `.frame_interval(d)` | throttle ticks (e.g. 66 ms = 15 Hz for slow sweeps) |

Application:

- `.to(&signal, target)` — always tween.
- `.to_or_snap(&signal, target)` — one-shot tween that snaps under
  `prefers-reduced-motion`. Use this for almost all UI transitions.

**Per-node paint scopes** (the engine primitives wrappers build on):
`BuildContext::set_opacity`, `set_clips_children`, `set_transform`, and
`set_blur` each attach a Prop to a node; the render walker emits a
matching push/pop pair (`SetOpacity`/`RestoreOpacity`, `SetClip`/
`ClearClip`, `PushTransform`/`PopTransform`, `BeginBlurredSubtree`/
`EndBlurredSubtree`) around the subtree. The renderer maintains a stack
per scope. `SetTransform` is *compose-with-stack-top* semantics — a
widget's canvas-local transforms (canvas.translate/scale/rotate)
compose with any ancestor transform scope instead of clobbering it.
`set_blur` is the only scope that triggers an offscreen render pass
(intermediate texture + dual-Kawase chain + composite blit) — sub-
perceptual radii (`< 0.5 px`) skip the Begin/End emit at the walker so
animated `0 → target_radius` patterns pay zero cost when fully off.
Scope nesting order on a single node, outermost to innermost:
`Begin (blur) → SetOpacity → PushTransform → ...paint...`.

**Animated wrapper widgets** (live in [crates/teksilo-widgets-base/src/animations/](crates/teksilo-widgets-base/src/animations/), re-exported flat from `teksilo::widgets`):

- `Collapse { expanded: Signal<bool>, child }` — wraps a child and animates
  its height (and width gate) between zero and natural when `expanded` flips.
  Used internally by `Accordion`. See [crates/teksilo-widgets-base/src/animations/collapse.rs](crates/teksilo-widgets-base/src/animations/collapse.rs).
- `Fade { visible: Prop<bool>, child }` — wraps a child and animates the
  entire subtree's opacity between 0 and 1. Layout-transparent: the child
  reports its full natural size at all opacity values. Built on
  `BuildContext::set_opacity` (a node-level opacity scope, parallel to
  `clips_children`). See [crates/teksilo-widgets-base/src/animations/fade.rs](crates/teksilo-widgets-base/src/animations/fade.rs).
- `Pulse::opacity(min, max).period(d).child(w)` — sine-driven looping
  opacity oscillation. The blinking-red-light / recording-indicator
  pattern. Layout-transparent (same as `Fade`). Reduced motion: pins
  at midpoint. Uses the per-frame-effect path
  (`ctx.subscribe_frame_tick()`) — chain auto-pauses when parked in a
  hidden Switcher branch, resumes on show. See [crates/teksilo-widgets-base/src/animations/pulse.rs](crates/teksilo-widgets-base/src/animations/pulse.rs).
- `Cycle::new().period(d).child(a).child(b)…` — steps through children
  on a fixed period (rotating loading tips, status displays). Internally
  a `Switcher` driven by a frame-tick effect. Same per-frame-effect
  visibility-aware path as `Pulse`. See [crates/teksilo-widgets-base/src/animations/cycle.rs](crates/teksilo-widgets-base/src/animations/cycle.rs).
- `SmoothSize::new().child(w)` — auto-sizes the slot to the child's
  current intrinsic size, *animating* every change. The "empty panel
  that suddenly must grow gracefully to accept new content" case.
  Distinct from `FixedSize::width(animated_signal)` (numeric target)
  — `SmoothSize` watches the child measure each frame. `.axes(Width|Height|Both)`
  to restrict. Reuses Collapse's "child laid out at natural, framework
  clips overflow" trick. See [crates/teksilo-widgets-base/src/animations/smooth_size.rs](crates/teksilo-widgets-base/src/animations/smooth_size.rs).
- `Crossfade::new(key_signal, |k| build_for(k))` — when the key
  changes, mounts both old and new content side by side in a `ZStack`,
  fades old → 0 and new → 1. Builders may run more than once per
  lifetime as keys recur. `.duration(d)` overrides the default.
  See [crates/teksilo-widgets-base/src/animations/crossfade.rs](crates/teksilo-widgets-base/src/animations/crossfade.rs).
- `Slide::new(visible).from(SlideEdge).child(w)` — slides a child in/out
  from the chosen edge (Leading/Trailing/Top/Bottom). Translates child
  position via `place_children`, doesn't change layout size — siblings
  don't reflow. Pair with `Fade` for the snackbar pattern. Clips so the
  off-edge child doesn't bleed past the slot. See [crates/teksilo-widgets-base/src/animations/slide.rs](crates/teksilo-widgets-base/src/animations/slide.rs).
- `Shake::new(trigger).child(w)` — bumping `trigger: Signal<u32>`
  plays a damped horizontal oscillation (defaults to
  `MotionTokens::duration_slow`, 4 cycles). Invalid-input feedback.
  Layout-stable, clips. Reduced motion: trigger is a no-op. See
  [crates/teksilo-widgets-base/src/animations/shake.rs](crates/teksilo-widgets-base/src/animations/shake.rs).
- `Scale::new(visible).child(w)` — uniform 2D visual scale 0↔1 driven
  by `Prop<bool>`. Built on `BuildContext::set_transform` (a node-level
  transform scope, parallel to `set_opacity`). Default: visual-only
  (slot stays at natural size, only the visual scales around the
  origin). `.reflow(true)` switches to layout-driving mode where the
  slot itself shrinks (siblings reflow); pair with `.origin(ScaleOrigin::TopLeading)`
  for the "card removal" pattern. See [crates/teksilo-widgets-base/src/animations/scale.rs](crates/teksilo-widgets-base/src/animations/scale.rs).
- `Rotate::new(angle_signal).child(w)` — rotates a child subtree by
  `angle: Prop<f32>` (radians). No internal animation; caller drives
  the angle signal and pairs with `Signal::animate_to` for animated
  rotations. Layout-stable. Use for chevrons, dial controls, rotation
  feedback. See [crates/teksilo-widgets-base/src/animations/rotate.rs](crates/teksilo-widgets-base/src/animations/rotate.rs).
- `Blur::new(radius).child(w)` — Gaussian-equivalent blur applied to
  the entire child subtree. `radius: Prop<f32>` in logical pixels;
  accepts static, signal, or animated values. Built on
  `BuildContext::set_blur` — the renderer redirects the subtree's
  draws into an intermediate texture, runs a dual-Kawase blur chain,
  and composites the blurred result back at the widget's bounds.
  Layout-transparent. Sub-perceptual radii (`< 0.5`) are zero-cost.
  Use for modal backdrops, click-to-reveal sensitive content
  (numerics/characters obscured), out-of-focus emphasis, animated
  frosted glass on modal show. The most expensive paint scope; don't
  use it for items that animate radius every frame at full radius.
  See [crates/teksilo-widgets-base/src/animations/blur.rs](crates/teksilo-widgets-base/src/animations/blur.rs).
- `Spinner::new(size)` — circular-arc loading indicator backed by the
  shader-driven `AnimatedQuadKind::SpinnerArc` pipeline (~one uniform
  write + one `draw_indexed` per frame, no `paint()` re-runs). Honours
  `prefers-reduced-motion` with a static three-quarter arc fallback.
  See [crates/teksilo-widgets-controls/src/spinner.rs](crates/teksilo-widgets-controls/src/spinner.rs).
- `OverlayRequest::with_fade(duration)` — fade-in / fade-out animation
  for any overlay (tooltip, popover, snackbar, …). The framework wires
  everything internally: creates an animated opacity signal, applies it
  as an opacity scope on the content (via `set_opacity`), kicks off the
  0→1 tween at show time, runs the 1→0 tween on dismiss, and defers
  the actual stack removal by `duration` so the tween plays out before
  the content goes dormant. Caller specifies just the duration — no
  `Fade` widget wrapping, no signal management.

**Lower-level types** (still public, used when you need full control):

- `Signal<f32>::animate_to(target, duration, easing)` — direct one-shot
- `Signal<f32>::animate_looping(target, period, easing, frame_interval)` — direct loop
- `Signal<f32>::try_animate_with_options(AnimationRequest)` — full control (epsilon, max_duration)
- `BuildContext::animated_signal(value)` — creates the `Signal<f32>` itself
- `BuildContext::prefers_reduced_motion()` — raw platform pref query
- `Easing` — `Linear`, `EaseIn`, `EaseOut`, `EaseInOut` (in teksilo-tokens)

**Three motion subsystems share one visibility primitive.** All
three sit on `WidgetTree`, all three consult
[`motion_visibility`](crates/teksilo-core/src/motion_visibility.rs)
(`alive` / `painted_this_frame` / `painted_recently`) to decide
whether their owner widget is visible enough to keep waking the event
loop. Pick by shape:

| Path | Surface | Use for |
| --- | --- | --- |
| Signal-tween — `AnimationScheduler` | `Signal<f32>::animate_to`, `ctx.animate().to_or_snap(...)` | linear tweens (toggle thumbs, scroll offsets, slider fills, dialog scale-in). One-shots and looping. |
| Shader-quad — `AnimatedQuadRegistry` | `ctx.animated_quad(kind)` | decorative motion that fits a quad + fragment shader (`Spinner`, `ProgressBar::indeterminate`, animated `IconWidget`). `paint()` does not re-run. |
| Per-frame-effect — `FrameTickScheduler` | `ctx.subscribe_frame_tick()` (returns RAII `FrameTickSubscription`) | hand-rolled per-frame closures (`Pulse` sine oscillation, `Cycle` discrete step). The framework re-arms the chain after every render iff at least one subscriber's owner painted that frame, so a Pulse parked inside a hidden Switcher branch contributes zero idle frames. Drop the guard to unsubscribe. |

The third path replaces the older "manual `frame_request_handle().set(true)` re-arm inside a `frame_tick` effect" pattern for visual continuous animations — the manual re-arm has no visibility gate and was the source of the catalog idle-fps bug. Keep `frame_request_handle` for owner-driven, non-visibility-bound needs (caret blink, drag auto-scroll while pointer captured).

**Files:** [crates/teksilo-tokens/src/motion.rs](crates/teksilo-tokens/src/motion.rs),
[crates/teksilo-core/src/animation.rs](crates/teksilo-core/src/animation.rs),
[crates/teksilo-core/src/animation_builder.rs](crates/teksilo-core/src/animation_builder.rs),
[crates/teksilo-core/src/animated_quad.rs](crates/teksilo-core/src/animated_quad.rs),
[crates/teksilo-core/src/frame_tick_scheduler.rs](crates/teksilo-core/src/frame_tick_scheduler.rs),
[crates/teksilo-core/src/motion_visibility.rs](crates/teksilo-core/src/motion_visibility.rs),
[crates/teksilo-core/src/signal.rs](crates/teksilo-core/src/signal.rs),
[crates/teksilo-widgets-base/src/animations/](crates/teksilo-widgets-base/src/animations/) (all wrapper widgets).
Visual showcase: `cargo run -p animations-kit`.

## Event System (V2 Attached Handlers)

- **Preview pass** (root → strict ancestors of target) + **Bubble pass** (target → root)
- **Attached handlers** replace monolithic `event()`: `.on_tap()`, `.on_hover()`, `.on_key()`, `.on_key_preview()`, `.on_focus()`, `.on_scroll()`, `.on_pointer_event()`, `.on_access_action()`
- `.on_key_preview()` runs during the preview pass for KeyDown/KeyUp/IME — strict ancestors only, so the focused widget never sees its own preview. Use for ancestors that need to claim chords before a focused inner widget consumes them (a messenger composer claiming Enter, a Dialog claiming Esc, a ListView claiming arrow keys). Shortcuts still resolve first; `on_key_preview` cannot override a registered shortcut.
- `.focus_within(Signal<bool>)` / `.hover_within(Signal<bool>)` — framework writes `true` whenever the focused / hovered widget is a **strict descendant** of this node. Drives unified halos around composite widgets (SpinBox, SplitButton, ComboBox, messenger composer panel, GroupBox sections). Strict-ancestors-only: a widget's own focus/hover does **not** flip its own `_within` signal — combine with `on_focus`/`on_hover` if you need both.
- `.focus_region(name)` marks an F6 stop (a side panel, the centre, a status bar): F6 / Shift+F6 (`focus.next_region` / `focus.previous_region`, registered by every tree, rebindable) move focus to the next / previous region's last focus or first own Tab stop and announce `name`. A region's own stops exclude those of a nested region (else cycling loops). They step aside in a window with no region, and an app shortcut on the same chord wins. Core: `widget_tree/focus_region_impl.rs`; see docs/events-and-gestures.md §6.2.
- Handlers attached via `WidgetBuilder` trait (blanket impl) or `HandlerSet` in `build()`
- Framework auto-wires gesture recognizers from handler types (on_tap → TapRecognizer)
- **The positions the OS batched reach a handler.** `ctx.coalesced()` is the batch folded into the packet being dispatched, oldest first and excluding `pointer_position()` (the newest); each entry keeps its own `EventTime` **and** its own `PointerAxes`, because a digitizer varies pressure inside a batch. Window-logical, like `Scroll::window_position`. Empty for every producer that does not batch and for every dispatch that is not a sample (a timer gesture, a DnD tick, an AT action — written out rather than inherited, so it is a decision). Two producers: `TeksiloAppBuilder::pen_batching(PenBatching::Coalesce)`, one dispatch per pen drain instead of one per packet, and on X11 and Wayland the event loop's `MoveBuffer` (`teksilo-app/src/input_loop.rs`), which holds a mouse `CursorMoved` and folds the turn's later moves from the same window and device into it, dispatching it before any other callback and at `about_to_wait`; transitions are never folded by either. A drawing surface fans out over `coalesced()` then `pointer_position()` and is correct under either mode. **Not `on_drag`** — `DragRecognizer` swallows every move inside the slop and reports the *press* position, so the start of a stroke never arrives there. See [docs/ink.md](docs/ink.md).
- **One pointer vocabulary, no touch event family.** Every `Pointer*` and `Scroll` event carries `pointer: PointerInfo` — id, kind (`Mouse` / `Touch` / `Pen(PenKind)` / `Unknown`), the W3C per-kind `primary` flag, buttons, axes (pressure / tilt / twist / contact size) and an `EventTime` from the tree's one `InputClock`. Read it as `ctx.pointer()` / `ctx.pointer_kind()`; branch on `is_direct()` (what the gesture *means*), `is_coarse()` (geometry) or `hovers()` (reachability). A mouse, a finger and a pen can all be live at once — there is no "touch mode". Construct events with `WidgetEvent::pointer_down/up/move/scroll`, which default to `PointerInfo::mouse` at the epoch.
- **`PointerCancel { window_position, reason, pointer }` is terminal** — no `PointerUp` follows, nothing may activate, and a widget unwinds its own state from `.on_pointer_cancel(|&PointerInfo, CancelReason, ctx|)`. The framework releases capture, clears the press visual, drops the sequence and stops a fling before the handler runs. 15 `CancelReason` variants, `#[non_exhaustive]`.
- **Two positional fields are window-space and are named for it**: `Scroll::window_position` and `PointerCancel::window_position`. Everything else a handler receives is widget-local (the router localises against the captor's *current* bounds). Those two are routing and velocity coordinates by contract — the router routes by the first, and a pan's tracker follows the *pointer*, not the widget — so a widget needing content coordinates converts at the use site. One test pins the asymmetry so a later "consistency fix" goes red. Convert either, or a `ctx.coalesced()` sample, with `ctx.to_local(p)`; `WidgetTree::window_to_local` / `local_to_window` are the same conversion and its inverse outside a handler.
- **Cross-widget arbitration is `PointerSequence`, one per live pointer** (`drag_observers` and its four helpers are **deleted**). At press the router freezes the hit path and the `TouchAction` intersection, records the innermost `gesture_dead_zone` as the enrolment boundary, and enrols members innermost-first with a `MemberRole` (`Gesture` | `Pan(PanClaim)` | `RawDrag` | `RawPreview`). Then: the raw-preview pass runs first and keeps root-first order; an explicit `ctx.capture_pointer()` is an arbitration act (enrols as `RawDrag`, decides immediately for a precise pointer with no eligible pan competitor); on move, **timers before positional thresholds**, then innermost-first — a `RawDrag` wins past the latch slop, a `Gesture` when its recognizer recognizes, a `Pan` only on an axis the frozen action permits and only past `pan_slop`; on up, the release sweep. **The mouse is unchanged**: `pan_slop` is `None` for the mouse profile and `PanClaim::devices` defaults to direct pointers, so no pan member is ever eligible and every drag latches at the same 5 dp. Inspect with `WidgetTree::sequence_members/sequence_winner`; the whole procedure is a table in docs/events-and-gestures.md §4.2, generated from `crates/teksilo-core/tests/it/arbitration_matrix.rs`.
- **Per-node declarations** (all on `WidgetBuilder` / `HandlerSet` / `WidgetWithHandlers`): `.touch_action(TouchAction)` (CSS `touch-action`; intersected root→target, frozen at press, ignored by a mouse), `.scroll_container(PanAxes)` / `.pan_claim(PanClaim)` (a pan surface **declares** itself — never inferred from an `on_scroll`, because SpinBox increments, TabBar remaps and SceneView zooms on wheel), `.overscroll_behavior(..)`, `.drag_activation(..)`, `.endless_drag()` (a mouse drag the edge of the screen does not stop: the pointer is hidden and held through `WindowOps::hold_pointer`, `teksilo-platform`'s `pointer_hold`; positions go past the window, Escape cancels it), `.multi_contact(MultiContact::{First,All})` (default `First`: a second contact on a node is terminated *there*, neither delivered nor bubbled), `.long_press_role(LongPressRole::{Auto,None,ContextMenu,Tooltip,DragHandle})`, `.hit_slop(..)` / `.no_hit_slop()`, `.on_pointer_cancel(..)`.
- **Arenas are per contact, tap counting is per node.** `EventHandlers::gesture_arena` is a `GestureArenaSet`: recognizer prototypes decided once, one `GestureArena` instantiated per live `PointerId`, plus a node-level `TapStreak` — every touch tap is a new `PointerId`, so per-contact state alone would make touch double-tap impossible. Recognizers hold no thresholds and read no clock: both arrive per call in a `RecognizerContext` (`theme.input.profile(pointer.kind)`), and `Instant::now()` is banned under `gesture/` by a source scan. Two cancel grains: `cancel()` (terminal) and `cancel_taps()` (tap family only, so a live drag survives a slide-off — WCAG 2.2 SC 2.5.2).
- **Three recognizers are router-owned, not handler-installed**: `PanRecognizer` (its product is a synthesised `Scroll`, delivered along the frozen claimant chain and never the generic bubble), one `TouchPinchRecognizer` per window (a pinch is arbitrated by contact count; it emits the same `PinchPhase` the OS trackpad path emits, so `on_pinch` has one ingress), and `PalmWatch`.
- **A press is not an activation for a direct pointer.** The router owns per-node press state (`ctx.pressed_signal()`, `ctx.is_pressed()` / `press_is_inside()` / `press_pending()`, a 100 ms feedback delay inside a pan claimant); focus lands on the *release*, and nowhere for a click whose focusable widget was built with `.focus_on_click(false)` (menu bar triggers, toolbar buttons: a click activates them and focus stays in the editor; the flag is per node, so a field inside such a container still takes focus, and a composite like `PopoverIconButton` forwards it to its inner button); `focus_visible` is set false by a pointer focus and true by keyboard / programmatic / AT; a text field commits its edit (`on_commit_fn`, `HandlerSet::on_commit_edit` for a custom field) before a command from such a control, or from one with nothing focusable up to the root (a `focusable(false)` icon, a plain `on_tap` node), runs, and on a real blur, so save there, not in `on_blur_fn` (a click on the field's own parts, its scroll bar or a popup attached to it, or on scroll chrome, `HandlerSet::scroll_chrome()` on `ScrollBar` and a tab strip's scroll arrows, commits nothing). Commit on `PointerUp` guarded by `ctx.press_is_inside()`. Widget-side pattern: `common/interaction.rs`'s `bind_pressed`; data views' `deferred_select`.
- **A contact never produces hover.** `on_hover`, `hover_within`, `PointerEnter`/`PointerLeave`, the cursor and tooltip dwell all follow the *hover owner* (a mouse, or a pen in proximity). Every hover-gated affordance needs a second route — a hold, `RevealPolicy::Always` at coarse densities, or an explicit overflow affordance.
- **Old mechanism, for orientation**: press-release = descendant tap, press-drag = ancestor drag (a `SceneView` behind tappable cards: click selects, drag marquees) still holds — it is now a consequence of the sequence rather than of armed drag observers.
- `EventHandlers` struct on `WidgetNode` stores closures, dispatched by framework
- `.focusable(true)`, `.cursor(CursorIcon::Pointer)` — framework-level properties on node
- Cross-widget behavior: `ctx.send_intent(MyIntent::X)` inside handlers; ancestor `Action`s consume it (see "Actions, Intents & Shortcuts")
- **Tap-family callbacks take `&TapEvent` (`{ position, button, modifiers, pointer }`)** — `on_tap` / `on_double_tap` / `on_triple_tap` / `on_long_press`. Default acceptance is `ButtonMask::PRIMARY` only (right-click never activates `on_tap` by accident). Widen with `.accept_tap_buttons(...)` / `accept_double_tap_buttons(...)` / `accept_triple_tap_buttons(...)` / `accept_long_press_buttons(...)`. `PointerButton` covers `Primary | Secondary | Middle | Back | Forward` and is `#[non_exhaustive]`. Multi-tap recognizers require button-match across the whole sequence; mixed-button sequences fail rather than spuriously firing.
- **Menu and drag on one button**: a secondary press opens the context menu at once, unless the closest node with a menu (or a section) has `.context_menu_on_release()`; then the press goes its ordinary way and the release opens the menu if it was still a click (`PointerSequence::menu_on_release`: no travel past the drag slop, no gesture or pan winner, no tap handler taking the button). The keyboard, a held finger and AT are unchanged.
- **Hit targeting is three mechanisms with disjoint domains**, not a rectangle check: `Widget::hit_shape` / `hit_distance` (silhouette), `Widget::hit_outset` (a thin grip claiming past its bounds, consulted *inside* the exact pass, zero for a precise pointer, never escaping its parent), `Widget::target_regions` (reporting only — the targets a widget paints inside its one node), plus the arena's **miss-only** slop pass for a coarse pointer. Precedence, one chain: `no_hit_slop` > node `.hit_slop(..)` > `Widget::hit_outset`/`hit_slop` > density default; and an exact hit won *through* an outset is not re-attributed by the slop pass. See docs/density-and-targets.md.
- **Test API** (`widget_tree/test_api.rs`, all on a `ManualClock`): `new_contact()` then `touch_down/move/up/cancel(id, point)`, `pen_down/move/up/hover`, `tap_with(kind, point)`, `long_press_at`, `touch_drag`, `fling`, `pinch`, `set_density`, `advance_time` (one door: gestures, long-press, press feedback, flings *and* animations), `assert_no_leaked_pointer_state()`, `sequence_winner/sequence_members/touch_action_for/live_pointers/is_pressed`, `tab_stops_within` (the only thing that proves keyboard *reachability*: `WidgetTree::focus(id)` does not refuse a node that cannot take focus; it moves into its first Tab stop when there is one, and otherwise focuses the node as named).
- **Porting an existing widget:** the obligations are a numbered contract in [docs/porting-widgets-to-the-pointer-model.md](docs/porting-widgets-to-the-pointer-model.md). Reference docs: [events-and-gestures.md](docs/events-and-gestures.md) (dispatch + arbitration), [touch-and-pen.md](docs/touch-and-pen.md) (the model, the clock, the platform seam, the press), [density-and-targets.md](docs/density-and-targets.md) (ladders, hit mechanisms, gesture profiles), [kinetic-scrolling.md](docs/kinetic-scrolling.md), [text-touch-editing.md](docs/text-touch-editing.md), [soft-keyboard.md](docs/soft-keyboard.md), [a11y/explore-by-touch.md](docs/a11y/explore-by-touch.md), [a11y/non-drag-alternatives.md](docs/a11y/non-drag-alternatives.md).
- **Text from the platform's input system.** `WidgetEvent::ImeCommit { text, origin: ImeOrigin, replacement }` says which part of it committed the text (composition, dictation, Writing Tools, insertion) and the character range it replaces; `teksilo-platform`'s `text_input_hook` (macOS view hook, Windows trace, `TEKSILO_TEXT_INPUT_TRACE=1`) posts what winit drops and answers the input system's questions from the focused field through `teksilo_core::text_input_document::TextInputDocument` (`TextSurfaces::with_focused_input_document`). `EditSource` is `teksilo_widgets::EditSource`; `.writing_tools(bool)` opts a field out. See docs/text-input-system.md.
- **Input emits no telemetry**, and no framework crate ships a telemetry manifest; the only `events.yaml` is `examples/telemetry_codegen`'s. `IntentSource` has no pointer-kind variant, so a finger's tap and a mouse's click both report `Handler`. See docs/telemetry.md §2.8.

## Accessibility Overrides

Builder-level `.access_*` methods on `WidgetBuilder` (and `WidgetWithHandlers`) let an app author augment, replace, or annotate any widget's accessibility info from the outside — analogous to SwiftUI's `.accessibility*` modifiers and Flutter's `Semantics(...)`. Overrides ride the same `HandlerSet → WidgetNode` plumbing as `cursor` / `clips_children` / `focus_within`, then apply from the accessibility tree walker after the inner widget's `accessibility(builder)` runs.

```rust
use accesskit::{Action, Role, Live, HasPopup};

Button::new(tr!(save_icon()))
    .access_label(tr!(save()))                  // replace widget label
    .access_description(tr!(save_explanation())) // long-form context
    .access_role(Role::Button)
    .access_shortcut_id("app.save")             // tracks user rebinds via ShortcutRegistry
    .access_action(Action::ShowContextMenu, |ctx| ctx.send_intent(AppIntent::Menu))
    .access_custom_action(tr!(publish_now()), |ctx| ctx.send_intent(AppIntent::Publish));

// Subtree control:
my_card.access_merge_subtree();        // collapse card into one AT element
animated_logo.access_exclude_subtree();// hide all descendants from AT

// Status region:
toast_panel.access_live(Live::Polite);

// Cross-widget relationships:
combo_button.access_controls(listbox_id);
field.access_described_by(error_message_id);
```

**Naming and i18n.** All user-visible-string methods (`access_label`, `access_description`, `access_hint`, `access_value`, `access_custom_action`) accept `impl Into<Prop<String>>` and store a `Prop<String>`. With the `i18n` feature, `teksilo_i18n::LocalizedString` (the type produced by `tr!`) implements `From<LocalizedString> for Prop<String>`, so `.access_label(tr!(save()))` stays **locale-reactive** — the AT tree re-walks on a locale change and re-resolves the announced value (no composite rebuild needed). For intentionally-untranslated AT strings use `lit!(...)` (`access_label(lit!("Debug"))`). A bare `&str` still **compiles** here — `impl From<&str> for Prop<String>` exists (`signal.rs`) so call sites written against the older `impl Into<String>` setters kept working — so `lit!` is a convention, not a compiler-enforced one; use it anyway, because it is what makes an untranslated AT string greppable. (The `LocalizedString`-typed setters are the ones where a bare `&str` genuinely does not compile: `teksilo-i18n` deliberately ships no `From<&str>`/`From<String>` for it, which is what `teksilo-scene`'s item builders take.) The `#[doc(hidden)]` `access_*_literal` twins survive only as the literal path reachable from inside `teksilo-core` itself (where `lit!` isn't available).

**Merge rules.** Scalars (`label`, `description`, `value`, `role`, `identifier`, `shortcut`, `live`, `aria_current`, `has_popup`, `orientation`, numeric range/step) replace if `Some`. Lists (`controls`, `described_by`, `labelled_by`, advertised actions, custom actions) append. `access_remove_action` suppresses an action the widget emitted before override-advertised actions are added. `access_customize(|b| ...)` runs **last** with full `&mut AccessNodeBuilder` access (including `inner_mut()`) — it's the supported escape hatch for synthetic-children surgery (rich-text paragraphs / text runs) and any AccessKit field the typed surface doesn't cover.

**Shortcuts.** Two variants for announcing a chord on the AT node — pick by where the binding lives.

- `.access_shortcut_id("app.save")` — bind to a `Shortcut` registered in `ShortcutRegistry`. The walker resolves the current keystroke at AT-build time and reformats on user rebinds (the registry's `version()` signal dirties the AT cache automatically). Use this for any chord routed through the `Shortcut`/`Action`/`Intent` pipeline, so a user rebind via `ShortcutSettings` retitles the announcement too. Same model as `MenuItem::for_shortcut(...)` / `TooltipContent::for_shortcut(...)`.
- `.access_shortcut_literal("Ctrl+S")` — explicit pre-formatted string. Use for chords NOT going through the `Shortcut` system: platform-native keys, app-internal hotkeys not exposed to rebinding, or stand-alone demos. Frozen at builder time — does not track rebinds.

**`described_by` is heard as a description the tree writes.** No AccessKit 0.25 adapter exports the relation, and `accesskit_consumer` never derives a description from it, so the walker's last pass (`widget_tree/accessibility_description_impl.rs`) appends each target's text to the node's `description`, which all three platforms read on focus. Around focus it holds new text back: a node focus is on, or was on in the last update, gains nothing while focus stays or in the update focus leaves it, because Orca speaks a change to the description of the node it holds as focus, and still holds the old one while it hears that update's changes. A text a live region announces as focus arrives is left out of the arrival on Windows only: NVDA keeps the announcement, and Orca cuts it to read the new focus (`default.py:698-705`), so there the arrival is the one voice left (VoiceOver is unverified and treated as Orca). A message that must be heard as it appears needs a live region or `announce`; the description is for coming back to the field.

**Clearing widget-set state.** `access_hidden(false)` calls `clear_hidden()` to un-set a hidden flag the widget emitted unconditionally (e.g. `Panel::a11y_presentational`). `access_disabled(false)` clears both widget-emitted and arena-driven disabled — the framework's gate at `accessibility_impl::build_accessibility_recursive` respects the override.

**Subtree modes.** `access_subtree(AccessSubtreeMode::{Inherit, Exclude, Merge})` (or the convenience `access_exclude_subtree()` / `access_merge_subtree()`) controls how the AT walker handles descendants:

- `Inherit` (default) — descendants emit normally.
- `Exclude` — descendants pruned from the AT tree; parent emits as-is.
- `Merge` — descendants' label / description / value (first non-empty) / actions / relationships are concatenated into the parent, then descendants pruned. The parent reads as one AT element. Nested `Exclude` inside `Merge` wins (excluded subtree contributes nothing); nested `Merge` inside `Merge` walks the inner merge first then absorbs the result as one element.

**The objects of a picture.** `.access_objects(&AccessObjects)` ([access_objects.rs](crates/teksilo-core/src/access_objects.rs)) lists what a self-painted widget shows (a `GpuView`, a timeline, a plan): each `AccessObject` is a `SyntheticKind::PictureObject` node keyed by the application's `u64`, emitted before the overrides, so `.access_role(..)` / `.access_customize(..)` still win. It makes the node focusable unless it said `focusable(false)` (`WidgetNode::is_focusable`, whatever the call order) and an `Image` / no-role node a `Group`. `follow(&signal)` publishes 150 ms after the last change (never a walk per camera step), `update_on(&signal)` at the next frame, a hidden widget not at all; `current()` is the active descendant and drops when its object leaves the list; an object whose role is `List` / `ListBox` / `Tree` is only a container no key stops on (put selectable objects `within` one, Orca speaks "not selected" of nothing else); on Linux and macOS an object's value goes in front of its description, no reader there saying it; `handle_key` (arrows by geometry, Page Up / Page Down through the list, Home / End, Enter / Space / menu key) is called by the application from `on_key`. The menu key and an AT `ShowContextMenu` anchor the widget's context menu on the current object.

**Action callbacks.** `.access_action(action, callback)` advertises the action AND registers the callback. The dispatcher routes AT-invoked actions through `WidgetEvent::AccessAction` to the callback, layered on top of any user-installed `.on_access_action(...)` (both fire). Custom actions (SwiftUI `accessibilityAction(named:)`) use `accesskit::ActionData::CustomAction(idx)` and route by index in declaration order.

Full reference: [docs/accessibility-overrides.md](docs/accessibility-overrides.md). Implementation: [crates/teksilo-core/src/widget_builder.rs](crates/teksilo-core/src/widget_builder.rs) (`AccessibilityOverrides`, `AccessSubtreeMode`, `.access_*` methods); [crates/teksilo-core/src/widget_tree/accessibility_impl.rs](crates/teksilo-core/src/widget_tree/accessibility_impl.rs) (walker integration, `merge_descendants_into`).

## Global Text Scale

App-wide "grow all text" accessibility setting. A user factor (`1.0` = 100 %) **multiplies** the OS accessibility text-scale preference into an *effective text scale*; the change marks the tree dirty (relayout + repaint, **no rebuild** — focus/scroll survive) and is **persisted + restored at startup** with no per-app boilerplate.

- **Drop-in control:** [`TextScaleControl`](crates/teksilo-widgets-fields/src/text_scale_control.rs) — a specialized `SpinBox` (80 %–200 %, step 10 %). `ctx.add(TextScaleControl::new(ctx.settings().signal_for(&TEXT_SCALE_KEY)).label(tr!(text_size())))` both persists and applies app-wide on edit. `TEXT_SCALE_KEY` (`"accessibility.text_scale"`) is re-exported in `teksilo::prelude`.
- **Mechanism (blanket):** the tree caches an `effective_theme` = active theme with `typography` scaled by `user × OS`; the layout/paint walkers read it, so **every widget that sizes text from `ctx.theme.typography` scales for free** (Button/Badge/ListItem/MenuItem/TableView/…). The combined factor is also published as `ctx.text_scale` (on `LayoutContext`/`PaintContext`), `ctx.text_scale_signal()` (reactive `Signal<f32>`), and `WidgetTree::{set_user_text_scale, effective_text_scale, text_scale_signal}`. Apply from a handler with `ctx.set_text_scale(f)` (fans out to all windows like `set_theme`/`set_locale`).
- **Editable text** (`TextInput`/`SpinBox`/`DateEdit`/hex input + `RichTextEditor`) shapes through a per-widget `RichTextEngine` and so bypasses typography; it scales via a **true per-engine logical `font_scale`** added to `../text-typeset` (`DocumentFlow::set_font_scale` → forwarded by `RichTextEngine::set_font_scale`), driven from `ctx.text_scale`. This `font_scale` (logical magnification, applied at *shaping*) is orthogonal to the existing `scale_factor` (HiDPI raster, cancels out of logical metrics) and `zoom` (post-layout display transform) — and never double-applies (the standalone `TextWidget`/`Canvas` shapers pass `font_scale = 1.0` since their size is already theme-scaled).
- **Opt-in / opt-out** (unified `.follow_text_scale(bool)`): `IconWidget` off by default (opt in; `SeverityBadge` enables it so status glyphs track adjacent text); `RichTextEditor` on by default (opt **out** for WYSIWYG editors whose font sizes are document content); `teksilo-scene` `TextItem` off by default (scene has its own pan/zoom — opt in); `Calendar` on (rebuilds with its fixed cell/header constants multiplied by `ctx.text_scale`, via a `Rebuild`-level binding on `ctx.text_scale_signal()`).

Reference: [docs/text-scale.md](docs/text-scale.md). Demo: `cargo run -p widget-catalog` (the `TextScaleControl` in the title bar grows the whole catalog live).

## Window-Active Appearance

When a window loses OS focus, its widgets change appearance — the modern desktop convention (SwiftUI `@Environment(\.appearsActive)`, Jetpack Compose `LocalWindowInfo.isWindowFocused`, GTK4 `:backdrop`, Qt `QPalette::Inactive`). Teksilo does this automatically for stock widgets and exposes an opt-in hook for custom content. A window is **active** when `focused AND not occluded`; this is **per-window** (no app-wide fan-out, unlike theme / locale / text-scale).

- **The primitive (mirrors the global text-scale plumbing):** `WidgetTree::window_active_signal() -> Signal<bool>` (starts `true` — a window must not be born inactive), written by `set_window_active` ([crates/teksilo-core/src/widget_tree.rs](crates/teksilo-core/src/widget_tree.rs)). Surfaced as `ctx.window_active()` / `ctx.window_active_signal()` on `BuildContext`, `ctx.window_active: bool` on `PaintContext`, and `ctx.window_active()` on `EventContext`. App layer feeds it from `WindowEvent::Focused`/`Occluded` ([crates/teksilo-app/src/app.rs](crates/teksilo-app/src/app.rs), already computing `focused && !occluded`).
- **Repaint, never relayout:** a focus flip calls `WidgetArena::mark_all_needs_paint_only()` (a new paint-only mark beside `mark_all_dirty`) — geometry never changes (the caret keeps its space). Cheaper than `set_theme`'s `mark_all_dirty`; makes any paint-time `ctx.window_active` reader correct with no per-widget binding.
- **Automatic, default-on (correctness, not opt-in).** Two complementary layers — **theme-side** for everything that's a plain accent colour, **per-widget** only where the theme genuinely can't decide:
  1. **Accent desaturation (theme-side, the broad sweep).** When inactive, the paint walker paints against the inactive projection of `effective_theme` (`Theme::for_inactive_window` in [crates/teksilo-core/src/styles/theme.rs](crates/teksilo-core/src/styles/theme.rs) → `ColorTokens::for_inactive_window` in [crates/teksilo-tokens/src/theme.rs](crates/teksilo-tokens/src/theme.rs)), which desaturates the accent family (`accent`/`accent_hover`/`accent_pressed`/`accent_disabled`/`accent_subtle_bg`) + focus indicators (`border_focused`/`focus_ring`) toward graphite: the Qt `QPalette::Inactive` model (swap at [rendering_impl.rs](crates/teksilo-core/src/widget_tree/rendering_impl.rs)). Because every themed control resolves its accent from the live `ColorTokens` *at paint time* (e.g. Toggle reads `colors.accent`), this **one swap greys out every accent control with zero per-widget code**: `Button`(Filled/Destructive), `Toggle`, checked `Checkbox`/`RadioButton`, selected `TabBar` tab + `SegmentedControl` segment, `Slider` fill, `ProgressBar`, `Badge`, focus rings. It applies to **any preset** that populates these tokens: IntUI, **Material 3** (where `accent` = M3 *primary*; covered with no material3-specific code), future presets. Repaint-only (colours, not typography). Don't add per-widget window-active accent checks: they belong here. **The swap is one call, `Theme::for_paint_state(PaintState { window_active, high_contrast })`** (`WidgetTree::paint_state()`): without a hook it is the generic chain (`for_inactive_window` when inactive, then `for_high_contrast` under the OS increase-contrast preference, byte-identical to before); a theme whose palette defines its own inactive / high-contrast colours registers a **`PaintProjection(fn(&Theme, PaintState) -> Theme)`** extension (`Theme::with_paint_projection`, the `DensityProjection` pattern) and the walker paints the hook's answer instead (the KDE preset registers one that paints the colour scheme's own Inactive state and its own high-contrast tokens, so its muting is scheme-driven and its focus ring stays). `for_inactive_window` / `for_high_contrast` stay the generic transforms and never consult the hook. Recipe colours baked at build time (`ColorProp::Bound`, e.g. a Filled button fill) resolve through `Theme::paint_colors` against `window_active_signal` + `BuildContext::high_contrast_signal()` (`teksilo-widgets` `styles::window_resolution_colors`), so they follow the hook and high contrast too; never call `colors.for_inactive_window()` directly from a widget.
  2. **Caret hiding (per-widget — behavioural, a theme can't hide a caret).** The caret hides in an inactive window for every policy, in *both* text stacks (`RichTextEditor` rich_text/, and `TextInputField` primitives/ — base for `TextInput`/`PasswordField`/`SpinBox`/`SearchField`). The frame-loop `tick()` has no context, so `build()` registers an effect on `window_active_signal` that mirrors the value onto the editor state and hides the caret **synchronously** on deactivation (the loop may not tick while parked); blink + paint gates AND-in `state.window_active`. Restored immediately on reactivate.
  3. **Selection desaturation (per-widget: needs *view* focus + a dedicated token).** Vivid `SurfaceRole::Selected` only when **view-focused AND window-active** (by default, see below), else the muted `SurfaceRole::SelectedInactive`. Per-widget, *not* theme-side, because it (a) depends on *view* keyboard focus (a per-view runtime state the theme can't know) and (b) uses the hand-tuned `surface_selected_inactive` / `selection_bg_inactive` tokens so view-unfocused and window-inactive show **one** consistent muted colour (a theme desaturation of `surface_selected` would be a *different* computed gray). Composed in `StandardListItem`/`StandardTreeItem` `bg_signal` from the style's `StandardItemStyle::selection_emphasis()` (default `SelectionEmphasis::ViewFocusedAndWindowActive`; `WindowActive` mutes only on window blur, Qt's per-window colour groups, which the KDE preset returns; build it with `SelectionEmphasis::emphasised(&cfg.is_focused, &cfg.is_window_active)` so chrome and label agree), `TableView`/`TreeTableView` selection-band paint (`view_focused.get() && ctx.window_active`), and the text engines (swap to `selection_bg_inactive`). A custom `.selection_color(..)` stays fixed (macOS semantics). `MenuList` excluded (an open menu is always active).
- **Opt-in for custom content:** wrap the subtree in `DimWhenInactive::new().factor(f).child(w)` (default factor 70 %) ([crates/teksilo-core/src/dim_when_inactive.rs](crates/teksilo-core/src/dim_when_inactive.rs)), driving a node-level opacity scope from `window_active_signal`. Layout-/a11y-transparent; opacity snaps (reduced-motion-correct). Re-exported in `teksilo::prelude` as `DimWhenInactive`.
- **a11y unaffected** (caret/selection/accent are all paint-only). **Test** with `WidgetTree::set_window_active(bool)` (a fresh tree is active).

Reference: [docs/window-activation.md](docs/window-activation.md). Demo: `cargo run -p multi-window` (two windows; click between them to watch the inactive one hide its caret, mute its selection, dim its panel, flip its status label).

## Actions, Intents & Shortcuts

Three-layer input-to-behavior pipeline. There is **no** `AppCommand`/`on_command` anymore — widgets fire `Intent`s, ancestor widgets register `Action`s keyed by intent name, and `Shortcut`s bind rebindable keystrokes to intent names.

```rust
use teksilo::IntentKind;
use teksilo::core::{Action, shortcut::{KeyStroke, Shortcut}};
use teksilo::prelude::*;

#[derive(Debug, IntentKind)]
enum AppIntent {
    #[name = "app.save"]      Save,
    #[name = "app.open"]      Open(String),
    #[name = "app.scroll_by"] ScrollBy(i32),
}

impl Widget for Root {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        ctx.register_shortcut_global(
            Shortcut::new("app.save").name("Save")
                .primary(KeyStroke::ctrl(Key::S)).build(),
        );
        // Unit handler: name match is enough — no payload to extract.
        ctx.register_action(
            Action::new("app.save").on_invoke(|_i, _c| println!("saved")),
        );
        // Data-bearing handler: extract typed variant.
        ctx.register_action(Action::new("app.open").on_invoke(|i, _c| {
            if let Some(AppIntent::Open(path)) = AppIntent::from_intent(i) {
                open_file(path);
            }
        }));
        // Fire programmatically:
        let btn = Button::new(lit!("Save"))
            .on_activate_fn(|ctx| ctx.send_intent(AppIntent::Save));
        vec![ctx.add(btn)]
    }
}
```

Key APIs:
- `Shortcut::new("id").primary(KeyStroke::ctrl(Key::S)).build()` — rebindable keystroke → intent name. `.on_activate(|ks, ctx| AppIntent::X(…))` for parametric payloads (chord-dependent data).
- `ctx.register_shortcut(shortcut)` (widget-scoped, default: fires with focus inside the widget's own subtree, never from an overlay attached to it) / `ctx.register_shortcut_global(shortcut)` (app-wide).
- `Action::new("id").on_invoke(|intent, ctx| …)`: the handler. Register with `ctx.register_action(action)` (scoped to the widget's source→root path; from an overlay's content the path goes on from the widget the overlay is attached to, so a menu or popover row reaches the window root's actions and a context menu's rows the right-clicked widget's; a modal overlay, a dialog in the window or the command palette, goes first while it is open, as a native modal window does: its own actions and the global ones its widgets registered take an intent sent inside it, and what they leave walks on to the page from the widget it was opened from, as an intent sent as it closes does; keys stop at it) or `ctx.register_action_global(action)` (**window-global dispatch fallback**, reachable no matter where in the window the intent originated; from inside a modal overlay the page's global actions come only after the modal's own and the walk on to the page, and of the global shortcuts only those the modal's own widgets registered apply there, so a shortcut's intent reaches nothing of the page; the application tree takes what nothing in the window takes). Use the global form when the widget owning the handler is not on the walk: a popover's `open_action`, an action below the root reached by a global shortcut fired with nothing focused. Menu commands need no global action: a `MenuModel` row sends its intent from the focused widget (`ctx.send_intent_from_focus`, resolved after the menu has closed and given focus back to the widget the user was working in), as the native menu bar and shortcuts do, and what the window leaves goes to the application tree, where the application menu's commands live. Action-side counterpart to `register_shortcut_global`; owned by the registering widget (torn down on rebuild/destroy).
- `ctx.send_intent(AppIntent::X)` — fire from any handler. Blanket `impl<K: IntentKind> From<K> for Intent` lets you pass the enum variant directly.
- `#[derive(IntentKind)]` with `#[name = "..."]` on variants — typed DTO bridge. Works with unit, tuple, and struct variants (whole variant = payload).
- `ShortcutRegistry::version()` is a `Signal<u64>`; menu labels and tooltips use `MenuItem::for_shortcut("id")` / `TooltipContent::for_shortcut("id")` to re-render on rebinds.
- `ShortcutSettings::new()` — pre-built rebind UI widget.

**`Ctrl` means ⌘ on macOS.** A shortcut's **declared** default is read as *the platform's primary accelerator*: `KeyStroke::ctrl(Key::F)` resolves to ⌘F on macOS and Ctrl+F elsewhere (Qt's `Qt::CTRL` convention, applied once in `ShortcutRegistry::resolved_keystrokes` via `Shortcut::declared_keystrokes` → `KeyStroke::with_command_convention`, so dispatch, `find_conflict`, menu labels, tooltips, the a11y walker and the native menu bridge all agree). A declared `Ctrl` chord therefore does **not** fire on physical ⌃ on macOS. Corollaries: a **user override** is literal (physical ⌃F stays bindable); an explicit `Modifiers::SUPER`, and `Ctrl+Super`, are left alone; `ShortcutBuilder::literal_modifiers()` opts a declaration out entirely — needed for Ctrl+Tab (⌘⇥ is the application switcher) and any chord whose ⌘ form the OS takes. `KeyStroke::command()`/`command_shift()` state the same intent outright for chords built **outside** the registry (context-menu labels). Widget code testing a live `Modifiers` uses `Modifiers::command()` / `Modifiers::COMMAND` — used by select-all, accelerator-click multi-select, marquee-additive, Ctrl+Home/End and every text/code editor; the Explorer-style Ctrl+Space / Ctrl+Arrow cursor pair, Ctrl+Tab's focus escape, Ctrl+Space forced completion, Ctrl+wheel scene zoom, the terminal's VT encodings and the any-modifier type-ahead guards deliberately stay on literal `ctrl()` and say so at their site.

**Caret motion inside a text surface is a *separate* question** — the accelerator flag can't answer it. macOS spreads the motions across three modifiers (`⌥←/→` word, `⌘←/→` line edge, `⌘↑/↓` document, `⌥↑/↓` paragraph) where Windows/Linux use `Ctrl+←/→` plus bare `Home`/`End`, and `Ctrl+↑/↓` for paragraph in rich text (Word's step: the start of the current or previous paragraph, the start of the next one). So `RichTextEditor`, `CodeEditor` and everything built on `TextInputField` read their arrows through [`common::text_nav`](crates/teksilo-widgets-base/src/common/text_nav.rs) — `CaretStep {Character, Word, LineEdge}` / `LineStep {Line, ParagraphEdge, ParagraphStart, Document}` (`ParagraphEdge` is macOS's `⌥↑/↓`, `ParagraphStart` the PC `Ctrl+↑/↓`) / `deletes_word`, whose `*_for(TextNavConvention, …)` twins keep both platform branches reachable from one host's test run — the `with_command_convention_using` pattern. Word-delete rides the same modifier (`⌥⌫` / `Ctrl+⌫`). `Home`/`End` are NOT routed through it: bare = line edge, accelerator = document reads correctly from `Modifiers::command()` on every platform. `Alt+↑/↓` stays on move-line in the code editor (every code editor ships that, macOS included), so only rich text reads `⌥↑/↓` and `Ctrl+↑/↓` as paragraph; `CodeEditor` and `PlainTextEditor` (a `CodeEditor` with wrap) keep `Ctrl+↑/↓` as plain line moves. On Windows/Linux `Ctrl+→` stops at the next word's start (`common::word_step`), on macOS `⌥→` at the word's end. `⌘⌫` (delete-to-line-start) is not implemented and falls through to a single-character delete. The chord→motion tables are pure functions (`horizontal_op`/`vertical_op`/`line_edge_op`/`horizontal_command`) so the macOS-only mappings are unit-tested from Linux. `LogView` is deliberately NOT routed through this — it scrolls a read-only view and has no caret to move.

**Standard edit shortcuts.** `WidgetTree::new` registers seven global shortcuts, one per [`StandardEdit`](crates/teksilo-core/src/shortcut/standard.rs) (`edit.undo` / `edit.redo` / `edit.cut` / `edit.copy` / `edit.paste` / `edit.paste_plain` / `edit.select_all`, category `edit`), so the user can rebind them in `ShortcutSettings`; `teksilo-app` localizes their names per window (`teksilo_widgets::localize_standard_shortcuts`). Widgets do **not** match these chords in `on_key`: each text widget (`TextInputField`, `RichTextEditor`, `CodeEditor`, `LogView`) and data view (select-all only) registers an action per command through `common::standard_edit::register_standard_edit_action(s)`, returning `Propagated` for a command it declines, and (`register_standard_edit_actions`) saying whether each command has anything to act on now: that availability closure (`ActionBuilder::available_when`, public; `passes_on_when` for an action that may decline) greys menu rows and `BuildContext::command_available` controls only (`can_handle*`, `handled_intents_from`, `ApplicationScope::taken`) and is never asked by dispatch, so Ctrl+C with nothing selected still reaches the field. A new widget that copies, pastes or selects all must do the same: a hand-matched `Ctrl+C` keeps firing after the user rebinds Copy. Dispatch rule this rests on: a shortcut whose intent no `Action` in the window handles (none matched, or all `Propagated`) goes to the application tree (`TeksiloAppBuilder::app_root`) when an enabled action there takes it, and otherwise **falls through** to the focused widget as a plain `KeyDown` (`dispatch_intent` returns whether it consumed; the window reads what the application tree takes from the `ApplicationScope` the window manager publishes). `CommandPalette` hides the `edit.*` commands. See docs/shortcut-intent-action.md "Standard edit shortcuts". **Editor shortcuts** (`teksilo_widgets::editor_shortcuts`): `RichTextEditor`'s `format.bold`/`italic`/`underline`/`insert_paragraph` (`FormatShortcut`) and `CodeEditor`'s `code.toggle_comment`/`duplicate` (`CodeShortcut`) work the same way but exist only while an *editable* editor does: each declares them with `BuildContext::register_shortcut_shared` (`ShortcutRegistry::register_shared`: one global entry with several owners, removed with the last; an owned id would go with its one owner and strip the command from every other editor). Their names are localized at declaration (`tr_widget!`), so no app-side step. Move-line, add-caret and Ctrl+Space completion are still hardcoded; Ctrl+Tab (the WCAG 2.1.2 way out) and arrow navigation are deliberately not shortcuts.

Handler rule:  call `AppIntent::from_intent(intent)` **only** when you need typed fields. Unit intents react on name alone — this lets the same handler fire whether the intent came from a shortcut (name-only synthesized) or from `send_intent(AppIntent::X)` (typed payload).

Full reference: [docs/shortcut-intent-action.md](docs/shortcut-intent-action.md). Working demo: [examples/shortcuts_demo](examples/shortcuts_demo/src/main.rs).

## Settings & Persistence

Persistent, reactive user preferences via `teksilo-settings`. **In-memory is the source of truth** — `Signal<T>` and `*Model<T>` handles drive both UI and disk; the disk side is a debounced atomic projection (write-temp + rename, single shared I/O thread per process).

Three persistence shapes:

- **`SettingsStore`** — dotted-key K/V for **scalars** (numbers, strings, bools, arrays of those). `store.signal::<T>(key, default)` or `store.signal_for(&KEY)` returns a cached `Signal<T>`. Same key → same signal across call sites. Struct values rejected at registration with a clear error pointing to `SettingsFile<T>` (TOML serializes structs as tables, indistinguishable from nested key paths).
- **`SettingsFile<T>`** — typed single-struct persistence with `Versioned` + `Migrator<T>` migrations on raw `toml::Value` *before* deserialize. Corrupt files quarantine to `<path>.broken-<unix_ts>` and fall back to `T::default()`.
- **`PersistedListModel<T>`**: bridges a `ListModel<T>` of keyed items to one TOML file through a debounced, cross-process-safe op merge (upsert / remove / clear by key, never a whole-document overwrite); fine below ~1k items, use SQLite beyond that. There is no persisted tree (`PersistedTreeModel` was deleted).

Built-in services on top:

- **`MruList<T: MruEntry>`** — generic dedupe + pin + LRU-cap recents. Apps define their own item type implementing `MruEntry { type Key; fn key(); fn is_pinned()/set_pinned(); fn touch(); }`. The framework knows nothing about projects / files / palettes.
- **`WindowStateService`** — per-`label` window geometry. **Auto-restored and auto-saved by `teksilo-app`'s window manager** when a `WindowConfig` carries `id(...)` and the bundle has `with_window_state(true)`. No widget-side wiring.

```rust
use teksilo::settings::{AppPaths, MruEntry, MruList, SettingsBundle, SettingsExt, SettingsKey};

const FONT_SIZE: SettingsKey<f32> = SettingsKey::new("editor.font_size", || 14.0);

fn main() {
    let paths = AppPaths::new("eu", "FernTech", "Teksilo").expect("config dir");
    let recents: MruList<RecentProject> = MruList::open(&paths, "recent_projects", 10).unwrap();

    TeksiloAppBuilder::new()
        .app_paths(paths)                                         // OR .application(qual, org, app)
        .settings(SettingsBundle::new().with_window_state(true))  // store + window state
        .app_state(recents)                                       // app-typed MRU
        .initial_window(
            WindowConfig::new()
                .id("main")                                       // <- enables auto save/restore
                .title("Teksilo")
                .size(1200, 800),
        )
        .run();
}

// Inside a handler / build:
let size = ctx.settings().signal_for(&FONT_SIZE);  // Signal<f32>
size.set(18.0);                                    // schedules debounced flush
let recents = ctx.mru::<RecentProject>();          // &MruList<RecentProject>
```

Key rules:

- `app_paths(...)` or `application(...)` must come **before** `settings(...)`. Bundle has nowhere to write otherwise; calling `settings(...)` without paths panics at `run` / `build_headless`.
- `application(qual, org, app)` panics if the OS can't resolve a home directory. Sandboxed CI / portable apps use `app_paths(AppPaths::for_testing(...) | from_dirs(...))`.
- Window auto-persist requires both `.with_window_state(true)` on the bundle AND `WindowConfig::id("...")`. Modal dialogs and popovers are naturally excluded — they don't carry stable ids.
- Saved geometry is sanitized on restore against the monitor it overlaps most (`window_persist::restore_monitor`): oversized rectangles clamp, off-screen positions recenter per-axis (so a saved coordinate from a now-disconnected monitor gets recentered onto the primary while keeping the other axis if it was visible). Once the window exists, still hidden, `keep_inside_work_area` moves and shrinks it into that monitor's work area with its frame counted (`teksilo_platform::desktop`: `rcWork` on Windows, `visibleFrame` on macOS, `_NET_WORKAREA` on X11; nothing on Wayland). `WindowPlacement::Minimized` is downgraded to `Floating` on restore.
- Wayland ignores window position by protocol design (compositor-authority); size and `WindowPlacement` round-trip, position is a no-op there.
- `SettingsExt` accessors (`use teksilo_settings::SettingsExt;`): `ctx.settings()`, `ctx.window_state()`, `ctx.mru::<T>()`. `try_*` variants return `Option`.
- Tests use `AppPaths::for_testing(tmp.path())` and `Duration::ZERO` for the debounce — never the real `ProjectDirs`.
- Pending changes are written on every way out (a quit, `SIGTERM`/`SIGHUP`, the end of the session, the end of the event loop), the bundle's services and the app's own `SettingsFile`s and models alike; a program without `teksilo-app` (a CLI, a test) calls `teksilo_settings::flush_every_writer()` before it ends.

Full reference: [docs/settings.md](docs/settings.md). Working demo: [examples/recent_projects](examples/recent_projects/src/main.rs).

## Locale-aware Formatting

Numbers, dates, and times that change with the user's locale flow through one ICU4X-backed layer in `teksilo-i18n`. Two consumer paths share the same cache, so a UI mixing translated and untranslated displays stays internally consistent on `,` vs `.`, grouping, currency suffixes, etc.

**Bundle-side path — `tr!` / `tr_signal!` messages.** `manager::configure_bundle` installs a `set_formatter` callback on every Fluent bundle and registers a custom `DATETIME()` function. So `{ NUMBER($v) }` and `{ DATETIME($ts, dateStyle: "long") }` inside `.ftl` messages render correctly across locales — no app-side wiring. Pass numeric args as ordinary `f64`/`i32`/etc.; pass datetimes as [`TeksiloDateTime`](crates/teksilo-i18n/src/format.rs):

```rust
let dt: jiff::civil::DateTime = ...;
tr!(last_saved(ts = TeksiloDateTime::from(dt)))
```

**Signal-side path — non-translated displays.** `NumberFormatter` and `TeksiloDateTimeFormatter` produce a `Signal<String>` from a value (static or `Signal<T>`-bound) plus the i18n manager's locale signal. Re-renders on either change. Used for SpinBox values, TableView cells, status bars, numeric inputs — anywhere the value isn't part of a translated sentence:

```rust
let display = NumberFormatter::new()
    .currency("USD")
    .fraction_digits(2, 2)
    .format(price_signal);  // Signal<f64> → Signal<String>

let when = TeksiloDateTimeFormatter::new()
    .date_style(DateStyle::Long)
    .format(timestamp_signal);
```

`NumberStyle` is `Decimal | Percent | Currency`. `DateStyle` / `TimeStyle` are `Long | Medium | Short`. The Signal-side formatter builders are zero-arg `::new()` then chain options; there's no `BuildContext` argument — the formatter resolves the active locale via the same thread-local accessor `LocalizedString` uses.
`.date_fields(DateFields)` picks which fields the date names (`YearMonthDay` default, `YearMonthDayWeekday` for CLDR's full date, `YearMonth` for a month with its year), and `.format_in_locale(value, &lang)` renders one value once as a plain `String` in a named locale, for a string computed on demand (an accessibility name) rather than displayed. `.calendar_system(CalendarSystem::Gregorian)` keeps the date on the Gregorian calendar where CLDR prefers another for the locale (Persian for `fa-IR`, Buddhist era for `th-TH`); the date widgets use it, because their grids and patterns are Gregorian everywhere.

**`tr_signal!` / `tr_signal_widget!` — `Signal<T>` inside translated sentences.** When a reactive value belongs in the middle of a localized sentence (counters in messages, balances in alerts, timestamps in status lines), use `tr_signal!`. Every named arg must be a `Signal<T>`; the result is a `Signal<String>` that re-renders on any-arg / locale / `.ftl`-hot-reload change:

```rust
let count: Signal<i64> = ...;
let price: Signal<f64> = ...;
let label: Signal<String> = tr_signal!(cart_summary(count = count, price = price));
// label re-renders on count.set(...), price.set(...), manager.set_locale(...), or hot reload
```

The macro auto-clones the `Signal<T>` arg expressions, so the caller's handles survive after the call. Compile-time `.ftl` validation works exactly like `tr!` — same `KeyMap` parser, same key-existence + arg-name checks.

**ICU coverage.** All four styles are ICU-backed (`icu_decimal` + `icu_datetime` + `icu_experimental`, all `compiled_data`). `Decimal` — locale grouping, digit shaping, signs. `Percent` — value × 100 through ICU's `PercentFormatter`, so the sign is the locale's and sits where the locale puts it (`"12,5 %"` fr-FR, `"%12,5"` tr-TR). `Currency` — `CurrencyFormatter` with the short symbol (`"$1,234.50"` en-US, `"1 234,50 $US"` fr-FR); two consequences: ICU applies the **currency's** CLDR fraction precision, which overrides `.fraction_digits(...)` (`JPY` → `"¥1,235"`, ECMA-402 behaviour), and `.use_grouping(false)` does not reach currency (its constructors build their own `DecimalFormatter` with no seam for ours). A `Currency` style with no/invalid code degrades to plain decimal rather than rendering a wrong currency. `DateTime` — `CompositeDateTimeFieldSet`.

**The parse direction — `NumberSymbols`.** `NumberFormatter` is display-only and `f64`-based; an *editable* numeric surface also needs to read the locale form back, and needs the two directions to agree exactly. [`NumberSymbols`](crates/teksilo-i18n/src/format/symbols.rs) recovers a locale's separators / signs / digits **from ICU's own formatted output** — it formats probe values through the same `DecimalFormatter` the display path uses and reads them out of the `icu_decimal::parts` annotations — so format and parse cannot drift, the same single-source property `DateEdit` gets from its one `ParsedPattern`. (The alternative, `icu_decimal::provider::DecimalSymbols`, is public but carries ICU's "unstable Rust representation, may change in SemVer minor" banner.) `delocalize(…)` rewrites a displayed number into a C-locale string; `localize(…)` does the inverse. Both take and return **strings**, never `f64`, so an `i64`/`u64` past 2^53 keeps full precision and the caller's own type decides range and exactness. Also recovers the locale's **group sizes**, so the Indic lakh system renders `12,34,567` rather than a hardcoded every-three-digits. Parsing is lenient (ICU's default): whitespace ignored anywhere, ASCII digits accepted even where the numbering system is not `latn`. One ambiguity resolves in CLDR's favour — where `.` is the *group* separator (de-DE), `"1.5"` reads as `15`.

**`SpinBox` is the first consumer.** `.localized(bool)` (**default on**) follows the active locale for the decimal separator, digits and minus sign — display, commit parse and the per-character input filter all resolve from one `NumberPresentation` so they cannot disagree; a French user sees `12,5`, can type `12,5`, and the numeric keypad's `.` still works. `.use_grouping(bool)` (**default off**, matching Qt's `isGroupSeparatorShown`) adds thousands separators — helpful on a large read-only quantity, in the way on a field being typed into. Turn `.localized(false)` on for a number that is an *identifier* rather than a quantity (port, version component, database id). With no `I18nManager` installed the active locale is the C locale, so this is a no-op in tests and in apps that never opted into i18n. A user-supplied `text_from_value` / `value_from_text` owns the whole convention and is not re-punctuated.

**Files:** [crates/teksilo-i18n/src/format.rs](crates/teksilo-i18n/src/format.rs) (Memoizable types, ICU bridge, `TeksiloDateTime`, public formatter types, bundle callback, `DATETIME` function); [crates/teksilo-i18n/src/format/symbols.rs](crates/teksilo-i18n/src/format/symbols.rs) (`NumberSymbols`, the parts probe, `localize` / `delocalize`) + [crates/teksilo-i18n/tests/it/number_symbols.rs](crates/teksilo-i18n/tests/it/number_symbols.rs); [crates/teksilo-i18n/src/manager.rs](crates/teksilo-i18n/src/manager.rs) `configure_bundle` (one helper, three call sites at the `FluentBundle::new` boundary); [crates/teksilo-i18n-macros/src/lib.rs](crates/teksilo-i18n-macros/src/lib.rs) (`tr_signal!` / `tr_signal_widget!` lowering — branches off `tr_impl(input, kind, signal)`); [crates/teksilo-i18n/tests/it/format_integration.rs](crates/teksilo-i18n/tests/it/format_integration.rs) (end-to-end tests for both paths plus the macro).

## Three-Tier Rendering

| Tier | Type | Used For |
|------|------|----------|
| 1 | `DecorationRect` | Backgrounds, borders, focus ring |
| 2 | `ShapeQuad` (SDF) | Rounded rects, circles, gradients |
| 3 | `PathEntry` (tiny-skia) | Arbitrary paths, SVG icons. `Path` carries a rolling content **stamp** maintained as commands are appended (`commands` is private; use `commands()` / `push` / `from_commands`), and the mask cache keys on that one word — so a *cache hit* is O(1) instead of O(n): linear in the command count, to flat. Absolute figures move with the machine, so the gate asserts the *shape*: `a_cache_hit_does_not_scale_with_the_paths_length` in `crates/teksilo-render/tests/wet_stroke_cost.rs` (~1× with the stamp, 8.4× with the walk restored). That file's `measure` test prints the table in [docs/ink.md](docs/ink.md) §5, which is the one place the measured microsecond figures are written down — don't re-quote them here or in rustdoc, or the columns stop being one run of one machine. |
| Text | `GlyphQuad` | Glyph atlas text |

Seven render pipelines: `rect_pipeline`, `sdf_pipeline`, `quad_pipeline`, `shadow_pipeline`, `path_gradient_pipeline`, `anim_proc_pipeline`, `anim_sprite_pipeline` — plus the dual-Kawase `BlurPipelines` in [crates/teksilo-render/src/blur.rs](crates/teksilo-render/src/blur.rs), which run in their own offscreen pass (see `BuildContext::set_blur`).

## Theming

Four-tier ladder: **tokens → variants → recipes → style protocols**. Full reference at [docs/styling-system.md](docs/styling-system.md).

**Theme construction.** No `Theme::default()` / `Theme::*_default()` — apps explicitly pick a preset:

```rust
use teksilo::prelude::intui;
let theme = intui::light();   // or intui::dark()
```

`appearance: ThemeAppearance::{Light, Dark}` is a required field on every theme. Drives shadow density, OS-theme matching, and asset variant selection.

`Theme` (in `teksilo-core::styles`) carries five token groups (`ColorTokens`, `LayoutTokens`, `TypographyTokens`, `ShapeTokens`, `MotionTokens`), `ComponentStyles` (dimension data for the *non-themable* widgets only — the 17 per-themable-widget dim structs were deleted in Step 7 and folded into the recipe modules), `ComponentStyleSlots` (typed `Rc<dyn FooStyle>` slot bag for theme-wide style overrides), and `ThemeExtensions` (typed app registry).

**Theme is reactive.** `set_theme` updates an internal `Signal<Theme>` and dirty-marks every node — no rebuild. Focus, scroll offsets, and all interaction state survive theme changes.

**Tier 1 — Variants** (per themable widget):

```rust
Button::new(tr!(save())).variant(ButtonVariant::Filled)        // primary action
Toggle::new(on).variant(ToggleVariant::Switch)                  // default
```

`ButtonVariant {Filled, Tinted, Outlined, Plain, Ghost, Link, Destructive}` — default `Plain`. IntUI maps `Destructive` → Filled, `Tinted`/`Outlined` → Plain, `Link` → Ghost. Other widgets follow the same shape (see styling-system.md).

**Tier 2 — Recipes** (paint vocabulary): `ShapeRecipe`, `FillRecipe` (Solid/LinearGradient/RadialGradient), `BorderRecipe` (with `BorderStyle`/`BorderPosition`), `ShadowRecipe`, `PerStateRecipe<T>` (Teksilo's answer to Flutter's `WidgetStateProperty<T>` — explicit fallback chain `pressed → hover → idle`), `WidgetState`. All in `teksilo_core::styles::*`. Recipes use `RecipeColor` (plain data) instead of `ColorProp` so they serialize cleanly.

**Tier 3 — Style protocols** (the escape hatch):

```rust
pub trait ButtonStyle: 'static {
    fn make_body(&self, cfg: &ButtonStyleConfig, ctx: &mut BuildContext) -> WidgetId;
}
```

Three precedence levels (highest wins):

1. **Per-call:** `Button::new(lit!("X")).style(MyGlow)` — instance override.
2. **Theme-wide:** `theme.style_slots.button = Some(Rc::new(MyGlow))` — applies to every Button using the active theme.
3. **Default:** `RecipeButtonStyle::default()` shipped in the button's crate (`crates/teksilo-widgets-controls/src/styles/`) reading IntUI tokens.

Migration status: **every themable widget is on Tier 3** — [`ComponentStyleSlots`](crates/teksilo-core/src/styles/component_style_slots.rs) now carries **42** slots (the authoritative roster; count it there rather than trusting this list). Controls: `Button`, `SplitButton`, `IconButton`, `Toggle`, `Checkbox`, `RadioButton`, `Slider`, `SegmentedControl`, `ProgressBar`, `Link`, `Avatar`, `Badge`. Inputs: `TextInput`, `SearchField`, `ComboBox`, `SpinBox`, `DateEdit`, `ColorPicker`, `Calendar`, `RichTextEditor`. Containers: `Panel`, `Card`, `TabBar`, `ListView`/`TreeView` (via `ListContainerStyle`), `TableView`/`TreeTableView` (via `TableStyle`), `DropZone`, `DropTarget`. Overlays: `TooltipWidget`, `Popover`, `Dialog`, `Snackbar`, `Banner`. Rows: `MenuItem`, `StandardListItem`/`StandardTreeItem`. Chrome: `ScrollBar`. Added since that roster was written: `Splitter`, `RadioTile`, `Toast`, `GridView`, `WebView`, and `chart` (whose default impl lives in teksilo-charts, not teksilo-widgets). No themable widget self-paints anymore; each delegates chrome to `style.make_*(cfg, ctx)`. Four traits are multi-method: `TabStyle` (`make_body` + `make_bar`), `DialogStyle` (`make_panel` + `make_scrim`), `TableStyle` (`make_header_cell` + `make_sort_indicator` + `make_row_background`), `CalendarStyle` (`make_day_cell` + `make_zoom_cell` + `make_header`). The per-widget dim structs are deleted and their IntUI constants live in `crates/teksilo-widgets-*/src/styles/recipe_*_style.rs`.

**Sibling presets.** `teksilo-theme-material3` (feature `theme-material3`) and `teksilo-theme-fluent` (feature `theme-fluent`) are complete design languages — tokens plus Tier-3 widget chrome — reachable as `teksilo::prelude::{material3, fluent}::{light, dark}`. Fluent is transcribed from WinUI's own `Common_themeresources_any.xaml` + control theme-resource dictionaries: light/dark colour dictionaries (full set on the `FluentPalette` theme extension), `ControlCornerRadius` 4 / `OverlayCornerRadius` 8, the WinUI type ramp at zero tracking, and `Control*AnimationDuration` on `ControlFastOutSlowInKeySpline` (`cubic-bezier(0,0,0,1)`). 25 style slots installed; eight are real `impl FooStyle` (button **elevation edge** — heavier stroke bottom-in-light / top-in-dark, dropped on press; two-tone high-contrast focus ring, never the accent; `ToggleSwitch` off-outline + morphing knob; filled unchecked checkbox/radio; field **accent focus underline**; two-circle slider thumb; neutral menu hover; list **selection pill** 3×16). `fluent::{light,dark}_with_accent(Color)` rebuilds the accent family around a seed. Mica/Acrylic use WinUI's own opaque fallbacks; Segoe UI Variable is named (not bundled) under the optional `system-fonts` feature. `teksilo-theme-macos` (feature `theme-macos`, `teksilo::prelude::macos`) is the third complete preset — macOS **Aqua / Dark Aqua**, with every literal tagged `[HIG]` / `[measured]` / `[derived]` at its definition because Apple publishes almost none of this (no radius table, no control heights, no focus-ring geometry, one animation duration). AppKit's semantic set — four label grades, two selection families, the bezel, the eight System Settings accents — is on the `MacOsPalette` extension. 6/10 dp radii (menus at a measured 9), a **22 dp** control height (a third under Fluent's 32), the published SF type ramp with Apple's **signed** tracking (−0.08 at 13 pt, 0 at 12, +0.06 at 11 — the only Teksilo preset that tracks non-uniformly), and Core Animation's 0.25 s on the *symmetric* `cubic-bezier(0.42,0,0.58,1)`. 28 slots installed; eight are real `impl FooStyle` (push-button **bezel** — shadow + face gradient + hairline + Dark-Aqua catch-light, dropped on press, and deliberately absent from the accent-filled default button; a focus ring that **is the accent**, built as a solid contrast-bearing band plus a translucent halo so it still clears WCAG 1.4.11; `NSSwitch` 18 dp knob in a 22 dp track; 14 dp bezelled checkbox/radio; field **accent focus halo**; plain round slider knob; menu row **accent fill + white label**; list **selection capsule**). `macos::{light,dark}_with_accent(Color)` + the `SystemAccent` enum rebuild the accent family; `linkColor` deliberately does not follow. Four WCAG deviations from Apple's own numbers are documented at their assignment with the measurement that forced each. The OS accent is **not** read (the platform layer returns only light/dark on macOS); vibrancy uses each material's opaque fallback; San Francisco is named (not bundled) under the optional `system-fonts` feature. Still pending: image-backed styles, `ImageTheme` TOML loader, a GTK4-Adwaita preset.

`teksilo-theme-kde` (feature `theme-kde`, `teksilo::prelude::kde`) is the fourth complete preset: KDE Plasma's **Breeze** as Plasma 6.8 ships it (`BREEZE_VERSION`). Unlike the others its colours are a KDE colour scheme, not a hand-picked palette: `teksilo-kde-scheme` reads and resolves it as KDE does, `kde::{light,dark}` are Breeze Light and Dark, `from_scheme(&KdeColorScheme)` is any scheme (light or dark as KDE judges it), `{light,dark}_with_accent(Color)` + `PlasmaAccent` apply Plasma's accent the way its colour settings do, `from_desktop(&KdeDesktop, density)` is a configured desktop (its scheme with the user's accent, its fonts, `AnimationDurationFactor` scaling the motion, `breezerc` as `BreezeStyleConfig`), and `native_theme(&desktop, density) -> Option<Theme>` is the seam form (`None` unless the widget style is Breeze). The `KdePalette` extension keeps every scheme colour in every state; the colour tokens are those colours lifted to WCAG by rule where the scheme falls short (D1 to D9 in `color.rs`, each lift and its premise tested). Every literal carries a provenance tag defined in the specification's table (`[M]` / `[S]` / `[Hp]` Breeze style facts, `[qt]` / `[measured-qt]` Qt behaviour, `[derived]`, `[wcag]`, `[unpublished]`), and the specification (`engineering/docs/kde-breeze-spec.md`) is where a Breeze number is argued; the reference data is `tools/kde_golden/vectors`. Geometry: one 5 px radius, text-driven control heights, a 2 px focus ring half inside the control in the scheme's focus colour, 100 ms linear motion, Noto Sans and Hack sizes and line boxes (drawn in the bundled faces unless the crate's own `bundled-fonts` / `system-fonts` features are on, which the umbrella does not forward). Real `impl FooStyle` blocks cover the buttons, indicators, fields, combo box, spin box, slider, menu, popup frame, tooltip, list rows, tables, tabs, scroll bar and progress bar (`styles/`); the card, panel, dialog and the like are the recipe styles built with Breeze's metrics (`styles::recipes`), and the crate's slot tests give the reason for every slot left to the widget. It uses three framework hooks added for it: a `PaintProjection` (the scheme's own Inactive and high-contrast colours, see **Window-Active Appearance**), `StandardItemStyle::selection_emphasis` returning `WindowActive`, and `MenuItemStyle::pressed_label_role`. `tests/repo/breeze_reference.rs` compares the controls' pixels with Plasma's through the production renderer. The crate's `//!` Known limitations are the authority on what is not Breeze's. KDE, Plasma and Breeze are KDE e.V.'s names, used only to say what is reproduced (`NOTICE`, `TRADEMARKS.md`).

**Native mode and the native-theme seam.** `ThemeMode::Native` adopts the live desktop's colours; the KDE preset is a separate thing that can also supply Native mode's shapes. `teksilo_platform::os_theme::query_native_desktop() -> NativeDesktop { os: OsThemeColors, kde: Option<KdeDesktop> }` is what the desktop reports (KDE through teksilo-kde-scheme; GNOME and Cinnamon through the portal and the GTK theme's CSS; macOS and Windows only light or dark, from winit). `teksilo-app` resolves every OS-following theme through one function: `resolve_native_theme(factory, &NativeThemeRequest { desktop, dark, density })` asks the app's `TeksiloAppBuilder::native_theme` factory and otherwise returns `presets::intui::from_os` (Int UI in the desktop's colours); the window manager then gives the result the id `system` and the window's density, and sets no theme when a re-read changes nothing it was resolved from. `native_theme_kde()` (`TeksiloAppBuilderKdeExt`, feature `theme-kde`) installs `kde::native_theme` as the factory, so Native mode shows Breeze on a Breeze desktop and Int UI in its colours elsewhere. `OsThemeWatch` (Linux: portal `SettingChanged`, `KGlobalSettings.notifyChange`, kconfig `ConfigChanged` on `kdeglobals` / `breezerc`; 150 ms debounce; an mtime check when a window takes focus covers a session with no bus) posts `OsThemeChanged` and the window manager reads the desktop again, refreshing reduced motion too. **Switching re-tints but keeps the shapes the tree was built with**: a widget picks its chrome at build, so the factory's shapes reach only a window built in Native mode; a later switch applies its colours. Reference: [docs/native-theme.md](docs/native-theme.md).


**Roles** stay relevant — they name *what* a value represents (`TextRole::Primary`, `SurfaceRole::Hover`), resolved against the current theme at paint time. Widget builders accept `impl Into<ColorProp>` so any of `Color | Signal<Color> | TextRole | SurfaceRole | BorderRole | DynamicTextRole(Signal<TextRole>) | DynamicSurfaceRole(..) | DynamicBorderRole(..)` works.

Interaction-driven colors use the `Signal<Role>` pattern:

```rust
let bg_role = interaction.map(|s| match s {
    InteractionState::Hovered => SurfaceRole::Hover,
    InteractionState::Pressed => SurfaceRole::Pressed,
    _ => SurfaceRole::Transparent,
});
RectWidget::new().background(bg_role)
```

`ctx.theme_signal()` / `ctx.locale_signal()` are still available for the cases no role covers. Use sparingly. Reactive-theme details: [docs/reactive-theme.md](docs/reactive-theme.md).

## Testing Patterns

```rust
// Headless widget tree test
let mut tree = WidgetTree::new();
let widget = tree.add(MyWidget::new());
tree.layout(SizeProposal::exact(400.0, 300.0));
assert!((tree.bounds(widget).width - expected).abs() < 0.01);

// Test utilities
MockTextBackend::new()         // Fixed 8px char width
LayoutContext::for_testing(&theme)
```

Test widgets: `FillWidget` (minimal leaf), `StackWidget` (minimal container) — in `teksilo-core::test_widgets` (pub(crate)).

Widget tests run per member crate: `cargo test -p teksilo-widgets-<m>` builds that crate's unit tests and its `tests/it` binary only, which is the fast loop for a widget. `cargo test -p teksilo-widgets` runs the facade's cross-crate tests (accessibility reachability, locale parity of the whole bundle, density projection, source scans over every `crates/teksilo-widgets*/src`); `cargo test --workspace` runs everything. The shared helpers (`Listener`, touch and double-click drivers, `FocusSink`, `locale_parity`, `counting_alloc`) are in `teksilo-widgets-testkit`.

Property-based tests (proptest) cover relational invariants (round-trip, idempotence, conservation, monotonicity, oracle-vs-brute-force) in `teksilo-tokens`, `teksilo-data`, `teksilo-scene`, `teksilo-widgets-{base,collections,containers}` — convention, generator cost discipline, and the mandatory `--no-run` + `ulimit` safe-run protocol are in [docs/property-testing.md](docs/property-testing.md).

### Touch, pen and multi-pointer tests

Every kind of pointer is drivable headlessly on the tree's one simulated clock —
no display server, no GPU, no sleeps. `new_contact()` mints an identity (one per
press, as the platform allocator does), then `touch_down/move/up/cancel(id, at)`;
`pen_down/move/up/hover` for a stylus; `tap_with(kind, at)`, `long_press_at`,
`touch_drag`, `fling`, `pinch` for whole gestures; `set_density` for a ladder.
`advance_time(d)` is **one door** — it ticks gestures, long-press deadlines,
press feedback, flings and the animation scheduler from the same virtual now.
Finish a pointer test with `assert_no_leaked_pointer_state()`. Arbitration is
observable: `sequence_winner` / `sequence_members` / `touch_action_for` /
`live_pointers` / `is_pressed`.

Two habits worth copying: **delete the mechanism and confirm the test reddens**
(reading cannot tell a pinning test from one that happens to pass), and remember
that focusing a node proves its *handler* runs and nothing about reachability:
`WidgetTree::focus(id)` does not refuse a node that cannot take focus (it moves
into its first Tab stop when there is one, and otherwise focuses the node as
named), so a reachability claim must assert `test_api::tab_stops_within(root)`.

## Pre-commit gates

Run from the repository root. This is the CI set (`.github/workflows/ci.yml`);
where the local form differs from CI's, the difference is called out.

```bash
cargo check --workspace
cargo test --workspace --no-fail-fast
cargo clippy --workspace --all-targets -- -D warnings    # CI adds -A deprecated
cargo fmt --all -- --check
cargo teksilo-fmt --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items -j 4
typos
python3 tools/extract_widget_api.py --test
python3 tools/check_spdx_headers.py --check
mdbook build
(cd examples/telemetry_codegen && cargo teksilo-telemetry-lint --fail-on-warnings)
# CI's `loom` job: the cfg-only clippy and the `loom_` models, with the command
# and package list in CONTRIBUTING.md, "Running the loom models"
tools/relock-crates-io.sh    # last; CI's `lockfile` job runs `cargo metadata --locked`
```

Seven things about that list that have each cost real time:

- **A stale corpus is expected between releases, and CI only fails on it on
  a tag.** Run locally, `build_corpus.py --check` still fails on it. The corpus
  is regenerated in the release commit only; see the `cargo teksilo` section
  for why nothing should regenerate it earlier, and for the two `#[ignore]`d
  tests the release runs instead of `cargo test`.

- **The doc gate must be the `--document-private-items` form.** The short form
  never documents a `pub(crate)` item, so it structurally cannot see a broken
  intra-doc link in one. **And cap it at `-j 4`**: uncapped, `cargo doc` fans out
  one `rustdoc` per crate and peaks near 32 GiB. Quote `RUSTDOCFLAGS="-D warnings"`
  — unquoted, bash reads it as an assignment plus a command named `warnings`,
  exits 127, and rustdoc never runs.
- **A scoped `-p <crate>` doc run is not a substitute, in either direction.**
  `-p teksilo-terminal` *fails* on intra-doc links into its feature-gated engine
  module that `--workspace` resolves through feature unification. Scoped runs are
  a fast signal, never the certificate.
- **`check_spdx_headers.py` only inspects tracked files**, so run it after
  `git add` (path-scoped) or a new file passes by being invisible.
- **`typos` reads `_typos.toml` at the root**, not anything under `.github/`.
- **Every cargo command with the sibling overlay active strips `Cargo.lock`**:
  a `[patch.crates-io]` package is recorded as a path package, with no
  `source` or `checksum`. v0.13.1 and v0.14.0 were tagged that way. Run
  `tools/relock-crates-io.sh` after the last cargo command and before staging
  `Cargo.lock`; any cargo command run in the checkout afterwards strips it
  again. Cargo reads `.cargo/config.toml` from the working directory upward,
  not from the manifest's directory, so the script resolves from a scratch
  directory, and a worktree nested under a patched checkout is patched too.
  Once the patch is out of the way, cargo resolves a stripped entry again to
  the newest release the manifest allows, so the script sets each crate back
  to the version it was tested at. When crates.io cannot supply that version
  (a sibling ahead of its last release, such as a text-document bump made
  before the publish), or its release differs from the checkout, it leaves
  `Cargo.lock` as it was and fails: publish first, then relock.
  `tools/relock-crates-io-test.sh` covers it and runs in the `lockfile` job.
- **`cargo check --workspace --all-features` is not a gate**, but the missing Noto
  fonts no longer break it: five `fonts-*` faces were never committed, and
  `teksilo-text/build.rs` now turns an absent face into a build **warning** (and
  registers nothing) instead of an `include_bytes!` error (commit `13ad2eca`).

## Implementation Status

### Complete

- Core framework (arena, layout engine, event dispatch, focus management)
- V2 Widget authoring model (unified Widget trait, Signal/Prop, attached handlers)
- Signal-based reactivity (Signal, Prop, ObserverHandle, scoped effects)
- Gesture recognition (UIKit-style state machines, auto-wired from handlers)
- Overlay system (OverlayManager, OverlayRequest, positioning)
- Design tokens (full Theme system) + four-tier styling ladder (tokens → variants → recipes → style protocols). `ThemeAppearance::{Light, Dark}` required field. `presets::intui::{light, dark}` shipped in `teksilo-core`; no `Theme::default()` / `Theme::*_default()`. Recipe types (`ShapeRecipe`, `FillRecipe`, `BorderRecipe`, `ShadowRecipe`, `PerStateRecipe<T>`, `WidgetState`) in `teksilo_core::styles`. Per-widget style traits (`ButtonStyle`, `ToggleStyle`, `CheckboxStyle`, `RadioStyle`, `IconButtonStyle`, `PanelStyle`, `CardStyle`, `TooltipStyle`, `MenuItemStyle`, `PopoverStyle`, `SliderStyle`, `TextInputStyle`, `ComboBoxStyle`, `ScrollBarStyle`, `StandardItemStyle`, `TabStyle`, `SplitButtonStyle`, …: see the **Theming** section above, and `ComponentStyleSlots` for the authoritative roster) with default `Recipe*Style` impls in each widget crate's `src/styles/`. All themable widgets delegate visual chrome via `style.make_body(cfg, ctx)`; apps install per-call (`.style(impl …Style)`) or theme-wide (`theme.style_slots.<widget> = Some(Rc::new(...))`). The legacy per-widget dim structs are deleted. Sibling preset crates: **Material 3** (`theme-material3`), **Fluent / Windows 11** (`theme-fluent`), **macOS Aqua** (`theme-macos`) and **KDE Plasma's Breeze** (`theme-kde`) all ship complete; Native mode (`ThemeMode::Native`, `native_theme_kde()`) follows the live desktop. Image-backed styles + the `ImageTheme` manifest loader are still pending. Reference: [docs/styling-system.md](docs/styling-system.md).
- Window management (multi-window, modal dialogs, custom title bar on Wayland, macOS, Windows and X11; X11 needs a WM with `_NET_WM_MOVERESIZE`, probed before window creation, else it falls back to native decorations. X11 has no OS window menu, so `PlatformTitleBarHost::has_window_menu()` is `false` there and `TitleBar` builds its own). **The application tree** (`TeksiloAppBuilder::app_root`, [crates/teksilo-app/src/window_manager.rs](crates/teksilo-app/src/window_manager.rs)) is a widget tree no window hosts: the application's actions and its menu live there, and every intent a window leaves unclaimed (a dialog's goes up its owners first) is offered to it. `QuitPolicy::LastWindowClosed` (default, every platform) or `Explicit` (live with no window: a Mac-style or tray app; a tray icon does not keep the app alive by itself). **Dialogs** (`WindowConfig::modal_to` / `modal`): no minimise button of their own on any platform (`is_minimizable`; `TitleBar` follows it); minimised, restored and closed with their owner: by the OS on Windows and macOS, by Teksilo on X11 (`_NET_WM_WINDOW_TYPE_DIALOG` + `_NET_WM_STATE_MODAL`, owners watched through `teksilo_platform::x11::WmStateWatch` on its own connection, event-driven), not on Wayland (no protocol says either); a guarded close of a blocked owner brings the dialog forward and closes nothing, a forced one closes its dialogs first, each answering through its own Cancel path; a close the user asks for (Alt+F4, the close buttons, the taskbar) while an in-window modal is open does what Escape would there and asks no guard (`WidgetTree::answer_close_request_with_modal`, from `request_close_by_user` in app.rs and, for the custom title bar's ✕ whatever its `close_action`, `EventContext::give_close_request_to_modal`; `ctx.close_window()` and a quit still ask the guard); a custom title bar stays live under an in-window modal (drag, double click, its window buttons, `WindowFrame` edges: nodes marked `HandlerSet::window_chrome()`, let through a modal's scrim by `WidgetTree::window_chrome_under_modal` unless a gesture dead zone is on the way, so the app's controls in the bar stay blocked; on Windows the scrim carves no hole in the caption, `WidgetTreeView::overlay_rects_over_chrome`; both it and `overlay_rects`, which a `WebView` reads, count a pass-through overlay only by its parts that are not pass-through, so a text field's full-window touch layer covers only its handles, `WidgetTree::overlay_rects_for_view`); `WindowEvent::Destroyed` is handled; an application-tree dialog goes to a window the user can see, raised only for the user's input or an activation token, else asks for attention (critical: until the user comes back), and one that would open a native window over a minimised window waits until a window of the app takes the focus (a quit answers it Cancel); a window's own dialog asked that way follows the same rule, native or in its tree: with its window not focused (itself or through one of its dialogs, the one notion `knows_focused_with_dialogs`) attention is asked once for it, a native one opens quietly over its window visible, and over its minimised self waits until that window takes the focus (its close answers it Cancel); a new modal window is raised only for the user's input or over an owner focused itself or through a dialog of it, and on macOS is never attached to a miniaturised parent. **Quit** ([crates/teksilo-app/src/quit.rs](crates/teksilo-app/src/quit.rs)): one request for every source. `ctx.quit()` is guarded (the application's `TeksiloAppBuilder::on_quit_requested`, then every window's close guard, dialogs first; `CloseResponse::Close` / `Veto` (final) / `Defer(CloseDecision)`), `ctx.quit_forced()` asks nobody, `ctx.cancel_quit()` abandons a guarded quit only, `ctx.quit_source()` names the source (`QuitSource::{Application, UserQuit, SessionEnd, Signal}`). The OS sources: macOS `applicationShouldTerminate:` (Dock Quit, `terminate:`, logout; guarded, answered `NSTerminateLater`), Windows `WM_QUERYENDSESSION` on a hidden window (quit before answering: a real sign-out sends no `WM_ENDSESSION` to an app it ends), `taskkill` with no window open (`WM_CLOSE` on winit's hidden window, which it would otherwise destroy) and a console program's console closing (`ConsoleWatch`), Unix `SIGTERM` / `SIGHUP` (`teksilo_platform::os_quit`); all but macOS are *overruling* (a `taskkill` reaching that hidden window while windows are open is a guarded `UserQuit` instead): every guard is asked once and the windows close whatever it answers. Settings (`OpenedSettings::flush_all`, which also writes the app's own `SettingsFile` / `MruList` / `PersistedListModel`) are written on every way out when the app has a `SettingsBundle`. Reference: [docs/multi-window.md](docs/multi-window.md) ("The application tree", "Modal dialogs", "Quitting the application")
- GPU rendering (7 render pipelines + the blur pass, glyph atlas, path atlas)
- All 30 layout primitives (including Grid, Wrap, AspectRatio, Switcher, MasonryLayout, ColumnFlow, FormLayout, AnchorLayer, DeadZone)
- Accessibility. **Text ranges are on by default**: every visible label emits AccessKit `Role::TextRun` children — one per visual line, each carrying per-character positions and widths, a bounding box and a reading direction — so a screen reader reviews any label by character, word and line, braille routes to the word under the cell, and `AXBoundsForRange` / UIA `GetBoundingRectangles` / AT-SPI `GetCharacterExtents` all answer. Runs are excluded from object navigation by `accesskit_consumer`'s own filter, so they add no traversal stops and no hit-test targets. One emitter does this for every text surface — [`teksilo_core::accessibility::text_runs`](crates/teksilo-core/src/accessibility/text_runs.rs) — and it owns the contracts that panic or go silent when broken: the 255-character cap (`word_starts` is a `Vec<u8>` and the consumer probes `character_index as u8`), the hard break as ONE character at the end of its line's last run (`\r\n` = one character of length 2), UAX #29 word starts segmented per line and sliced per chunk, `next_on_line`/`previous_on_line` links, deduplicated ids, and **universal geometry** — real when measured, a zero-width box when not, never absent, because `Range::bounding_boxes()` discards everything it has collected on the first run missing any of the four. Runs hang **directly** off the text root: a `Role::Paragraph` in between is an object-navigation stop (`common_filter` does not exclude it) and drops every text-change event on all three platforms. A label inside a control that owns the same name calls `.a11y_hidden()`; a container names itself from its visible title with `labelled_by` (`Widget::accessible_title_node`) rather than by copying the string — except a **live region**, whose announcement path reads the node's own value and which therefore keeps `set_name` and hides its title label. `teksilo_core::accessibility::audit` checks all of it against a real `TreeUpdate` through the consumer. Builder-level overrides: `.access_label`, `.access_description`, `.access_hidden`, `.access_role`, `.access_disabled`, `.access_controls`/`described_by`/`labelled_by`, `.access_live`, `.access_shortcut_id`/`access_shortcut_literal`, `.access_action`/`access_remove_action`/`access_custom_action`, `.access_exclude_subtree`/`access_merge_subtree`, `.access_customize` — see "Accessibility Overrides" above
- Animation system (`Signal<f32>::animate_to`, easing, per-frame scheduler)
- Internationalization (teksilo-i18n + teksilo-i18n-macros: Fluent-rs, `tr!`/`tr_widget!`, locale resolution, file watcher, RTL direction signal). Locale-aware formatting via `NumberFormatter` / `TeksiloDateTimeFormatter` (`Signal<T>` → `Signal<String>`) and `TeksiloDateTime` (jiff wrapper for the `DATETIME()` Fluent function). The framework auto-installs a `set_formatter` callback + custom `DATETIME` function on every bundle, so `{ NUMBER(...) }` / `{ DATETIME(...) }` inside `.ftl` messages render correctly across locales. Reactive `tr_signal!` / `tr_signal_widget!` macros bind `Signal<T>` arguments inside translated sentences and re-render on any-arg / locale / hot-reload change. Backed by ICU4X (`icu_decimal` / `icu_datetime` / `icu_calendar`); see "Locale-aware Formatting" below.
- `teksu!` DSL (teksilo-macros: block-structured widget-tree syntax, desugars to V2 builder calls — see `docs/teksu-macro-reference.md`)
- Actions / Intents / Shortcuts (`Action`, `Intent`, `Shortcut`, `ShortcutRegistry`, `#[derive(IntentKind)]`, `ShortcutSettings` — rebindable keystrokes, typed-enum DTO bridge, source → root dispatch; see `docs/shortcut-intent-action.md`)
- Ancestor key intercept (`.on_key_preview`) and subtree state signals (`.focus_within(Signal<bool>)` / `.hover_within(Signal<bool>)`) — strict-ancestors-only, see Event System above
- Reactive data models (teksilo-data: `ListModel`, `TreeModel`, `TreeSlice`, `TreeDataSlice<K, T>` (reusable `TreeDataSource` over an external indent-ordered source: `Vec<TreeRow{key,item,depth}>` in → per-view expand + flatten + divergence + DnD, keyed by a domain `K`, injected policy closures — the ready-made alternative to hand-rolling `TreeDataSource`), `TreeRowFilter<K, T>` (row-stream sort/filter for the `TreeDataSlice` pipeline — `Vec<TreeRow>` → `Vec<TreeRow>`, reuses `TreeFilterMode`, sits below the slice), `SelectionModel`, `SortFilterListModel<T>`, `SortFilterTreeModel<T>` with `TreeFilterMode` `HideNonMatching`/`KeepAncestors`/`KeepDescendants`, `CheckedModel` + `TreeCheckedModel<T>` + `KeyedTreeCheckedModel<K>` (domain-keyed twin for external trees, `from_source(slice)`) for per-row checkbox state with optional descendant→ancestor tristate aggregation, `CheckState`)
- Settings & persistence (teksilo-settings: `SettingsStore` dotted-key Signal<T> K/V, `SettingsFile<T>` with versioned migrations, `PersistedListModel` (op-merged, keyed), generic `MruList<T: MruEntry>`, `WindowStateService` with framework-driven auto save/restore + monitor-aware sanitize on restore; see `docs/settings.md`)
- Native file dialogs (teksilo-platform/file_dialog: `FileDialogBackend` trait + `FileDialogHandle` registered in app-state, `FileDialogRequest` builder for open / open-multi / pick-folder / save, `FileDialogResult`, `MemoryFileDialog` test backend, `RfdAsyncBackend` real implementation behind the `rfd-backend` feature using rfd 0.15 + xdg-portal + async-std; `EventContextFileDialogExt` extension trait adds `ctx.pick_file(...)`, `ctx.pick_files(...)`, `ctx.pick_folder(...)`, `ctx.save_file(...)`. Result delivery: backend posts `FileDialogEventPayload` through `AppEventPoster::post_external` → teksilo-app's `AppEvent::External` arm downcasts and routes to the originating window's tree → `FileDialogHandle::deliver` pops the callback and invokes it on the main thread with a fresh `EventContext`. macOS NSOpenPanel runs on the AppKit main run loop internally; the future drives the wakeup machinery from an async-std worker. Pending callbacks are tagged with the originating `TeksiloWindowId` and purged via `WindowManager::close_window` when the window closes — no use-after-free of widget state. Apps wire up with `TeksiloAppBuilder::install_file_dialog()` (or `.app_state(FileDialogHandle::new(my_backend))` for a custom backend). Demo: `examples/file_dialogs`.)
- External (OS) drag-and-drop (teksilo-platform/external_dnd: `ExternalDndBackend` trait + `ExternalDndHandle` registered in app-state, `ExternalDragEvent` `Entered`/`Moved`/`Left`/`Dropped` posted via `AppEventPoster::post_external`, routed by teksilo-app's `AppEvent::External` arm to `WidgetTree::{begin,update,end,cancel}_external_drag` which reuse the in-app drag pipeline. An OS drop is a `DragPayload` with `origin() == DragOrigin::External` carrying `files()`/`text()`/`uris()`; the same `on_drag_hover`/`on_drag_leave`/`on_drop` handlers fire. Per-OS backends: macOS `NSDraggingDestination` overlay view (verified), Windows OLE `RegisterDragDrop`/`IDropTarget`, Wayland `wl_data_device`, X11 XDND v5 (an `XdndProxy` `InputOnly` helper window on its own `x11rb` connection + thread: winit owns the toplevel's X connection and consumes XDND `ClientMessage`s itself with no hook; outbound owns `XdndSelection` and *polls* `QueryPointer` rather than grabbing, because winit's implicit grab from the ButtonPress makes `GrabPointer` fail every time). winit's own `DroppedFile`/`HoveredFile` are unused (no position, files-only, no Wayland). Apps wire up with `TeksiloAppBuilder::install_external_dnd()`; windows attach on create / detach on close. Ready-made `DropZone` widget consumes drops. `MemoryExternalDndBackend` for headless tests. Demo: `examples/file_drop`. **Outbound (app → OS) export is implemented**: a normal `start_drag` whose `DragPayload` carries `mime_data` auto-escalates to a native OS drag when the pointer leaves the window, or on its first pointer move with `DragPayload::with_os_handoff(OsHandoff::Eager)` / a data view's `.export_os_handoff(..)` (`WidgetTree::try_escalate_to_os_drag` → `WindowOps::begin_os_drag` → `ExternalDndGuard::begin_drag`). The start is two-phase: `begin_os_drag` answers `OsDragStart::{Declined, Started, Pending(OsDragId)}`; on `Pending` (Wayland, X11, Windows) the in-app session lives until the backend confirms that id (`ExternalDragEvent::DragStarted { drag }` → `WidgetTree::confirm_os_drag`, or the Windows `on_start` before `DoDragDrop`), a release before that ends the drag `Cancelled`, and events naming another drag's id change nothing (`handle_os_drag_ended_for`). A failure known up front is `Declined`. On X11 winit keeps the press's implicit grab, so the router keeps the window's own moves and release away from a re-entered session. A drop back on the source window reports `InApp`. macOS `NSDraggingSource` + Wayland `wl_data_source` are verified (edge handoff). Completion is reported once via the `.on_drag_ended(|DropOutcome, ctx|)` source handler (`InApp{accepted}` / `OsCopy` / `OsMove` / `Cancelled`); advertised operation is Copy-only. The original typed payload is parked in an app-global stash and recovered if the OS drag re-enters any window (enabling drag-and-drop between two windows of the same app); re-entered payloads also expose `files()`/`text()`/`uris()` (via `DragPayload::enrich_external_from_mime`) so `DropZone`-style targets accept them too. New types: `DropOutcome`, `OutboundDragData`, `DragImageData` (teksilo-core). Reference: [docs/drag-and-drop.md §11.5](docs/drag-and-drop.md).)
- Cross-widget row-drag export (all five data views — ListView/TreeView/TableView/TreeTableView/GridView): rows dragged out of a data view are droppable **elsewhere** — a `DropTarget`, `DropZone`, another data view, or the OS — not just reordered in place. One public generic payload `RowDragData<T> { source: ViewId, rows: Vec<usize>, items: Option<Vec<T>> }` ([crates/teksilo-widgets-collections/src/data_views.rs](crates/teksilo-widgets-collections/src/data_views.rs)) occupies the single typed slot and serves BOTH same-view reorder (read `source`+`rows`) and foreign drop (read `items`); a foreign target does `on_drop_typed::<RowDragData<T>>()` / `accept_when(|p| p.get_typed::<RowDragData<T>>()…)` — no serialization. `ViewId` is kind-tagged + process-global (a `ListView` and a `TreeView` can never be misread as same-view — replaces the old per-view `NEXT_ID` collision hazard). Send builders on every view: `.exportable(DragTransferMode::{Copy,Move})` (carry item clones, `where T: Clone`; also makes rows a drag source without `.reorderable`), `.export_external(|&[T]| -> Vec<(mime,bytes)>)` (OS/DropZone MIME), `.on_rows_transferred_out` (override the Move removal). Receive: `.accept_foreign_rows(true)` + `.on_rows_received(|Vec<T>, insertion, ctx|)` (zero-custom-source), or a custom source's `DragSource::Foreign` branch; `TreeTableView` (non-pluggable) adds a raw `.on_foreign_drop(|&DragPayload, NodeId, DropPosition, ctx|)` hatch. Selection-aware multi-row drags (PointerDown collapse deferred to a release-without-drag so grabbing a multi-selection drags the whole set); Move-vs-Copy completion via `on_drag_ended` + a `self_reorder_flag` (never double-removes after an own reorder); move-out resolves a STABLE key at drag-start (correct across a mid-drag tree spring-load). The shared machinery lives in `data_views::RowExport<T>` (one field per view, not 8× duplicated) + `data_views::deferred_select`; `ListModel::move_items` block-move (emits `ItemsMoved` for a contiguous block so index selection follows) + defaulted `reorder_within` on both source traits (trees filter descendants + reject a drop into a dragged subtree). **Move caveat**: cross-window / cross-app is Copy-only (OS backends deliberately advertise Copy). Reference: [docs/drag-and-drop.md §12](docs/drag-and-drop.md). Demo: `cargo run -p drag-and-drop`.)
- Debug inspector (teksilo-inspector: in-app introspection panel, debug builds only, gated by `cfg(debug_assertions)`; F12 — or `InspectorState::toggle()`, the public door F12 itself now routes through, or a hold on the window's bottom-trailing corner grip, which is mounted only once a session has produced a touch sample — toggles a bottom panel with 10 tabs (Tree, Properties, Accessibility, Theme, Locale, Focus, Shortcuts, Overlays, Models, Pointers); the **Pointers** tab shows each node's touch-action and pan-claim declarations, the effective fold along a hit path, and the active input tokens, plus live contacts behind an opt-in watch that takes the application's pointer input while armed; bounds-overlay visualization (Off/Selection/All) with cursor-following type+size tooltip and Padding/StackGap tinted bands; picker tool with multi-window subtree exclusion; theme JSON Export/Import; resizable panel with persisted height; tree filter input + auto-scroll-into-view; Properties Copy button + right-click `Copy value` context menu + Debug repr row; Models tab with click-to-select per row; panel-scoped Ctrl+P/Ctrl+B/Ctrl+Tab/Ctrl+Shift+Tab/Esc keyboard shortcuts; persistence via `__teksilo_inspector.*` settings keys when `SettingsStore` is wired. Apps opt in with `TeksiloAppBuilder.install_inspector_in_debug()` (no-op in release) — the extension trait is re-exported from `teksilo::prelude::*` behind the umbrella's default-on `inspector` feature, so no separate `teksilo-inspector` dep is needed. See `docs/inspector.md`. Data models opt into the Models tab via `ListModel::debug_named("…")` / `TreeModel::debug_named` / `SelectionModel::debug_named`.)
- WebView (teksilo-webview): embeddable HTML/web-content widget. wry's engines (WKWebView / WebView2 / WebKitGTK) are native OS subviews composited on top of the wgpu pass; Servo renders offscreen into a picture the widget draws inside it (see below). Mirrors the platform-backend pattern: swappable `WebViewBackend` → `WebViewHandle`, per-app `WebViewRegistry` (app-state) routes JS→Rust + lifecycle events back through `teksilo-app`'s `AppEvent::External` arm (`try_route_web_view_payload`) to the originating window's tree. The `WebView` widget opens its engine subview from a **post-mount `EventContext`** (the new `BuildContext::run_after_mount` hook: the only place the OS parent handle + `app_state` + poster are all reachable), tracks bounds via `place_children`, and **bridges framework dormancy → engine `set_visible`** via the new per-node **`activation_signal`** (arena flips it on `Active↔Dormant`, batched like `focus_within`): a `WebView` parked in a `Switcher`/`visible_when` branch hides its native subview (paint-pass dormancy alone can't, since the subview is outside wgpu). Tier-3 `WebViewStyle` overlay chrome; `Role::WebView` a11y (a native engine publishes the page tree to the OS itself; Servo's is mirrored, see below). Engine selection is feature-gated on the umbrella `teksilo` crate: **`web-view` = wry by default** (macOS WKWebView / Windows WebView2 / Linux-X11 WebKitGTK); **`web-view-servo`** (implies `web-view`) adds Servo, runtime-selected only under a Wayland session via `is_wayland()`; **`web-view-headless`** = widget + routing, no engine (`NoopWebViewBackend`, for tests / bring-your-own via `install_web_view(...)`). `MemoryWebViewBackend` records ops for headless tests. wry backend is functionally complete (build_as_child, IPC, navigation/page-load/title events, post_message); Servo backend renders **offscreen** (`WebViewRendering::Surface`): its own surfman GL context (`servo_backend/gl_context.rs`, hardware adapter, PBO readback), pumped through `WebViewPumpPayload` → `WebViewRegistry::pump`, frames committed through a `LiveImageDiffWriter` into the picture the widget draws in `post_paint`; a 60 Hz `FrameClock` thread replaces Servo's 120 Hz refresh timer; input the widget forwards (`send_input`) is translated in `servo_backend/input.rs` (keys with `Code::Unidentified`: Teksilo key events carry no physical code); its page's AccessKit tree (0.24, converted to 0.25 through serde) is mirrored read-only under the `WebView` node as `SyntheticKind::WebPageNode` children (`page_a11y.rs`). Pinned `wry = 0.57.0`, `servo = 0.5.0`. Apps wire up with `TeksiloAppBuilder::install_web_view_default()` (or `install_web_view(backend)`). Reference: [docs/web-view.md](docs/web-view.md). Demo: `cargo run -p web-view-demo`.
- Automation MCP (teksilo-automation + teksilo-automation-mcp): a Model Context Protocol server that lets an AI agent **observe** (semantic AccessKit tree + screenshots) and **drive** (AT actions + synthetic pointer/key/IME input) a Teksilo app — in-process, without the OS accessibility layer. Runs on **Linux, macOS and Windows**. `teksilo-automation` is the GUI-free toolkit (core-only peer like `teksilo-data`): serde DTOs + one `execute(tree, ops, op, settle) -> reply` function + `RecordingWindowOps` (records `open_window` instead of panicking) + the 36-tool catalog + `wire` (framing, token handshake, `Endpoint`/`EndpointFile` — pure std+serde, shared verbatim by both ends of the bridge). `teksilo-automation-mcp` is the rmcp (`rmcp 2.2`) server binary, `tokio`/`rmcp` confined to it. **Two modes:** `--headless` (default) owns a demo `HeadlessApp` on a dedicated `!Send`-tree thread (the async handlers marshal `Send` DTOs to it + a `oneshot`; screenshots render offscreen via `create_test_renderer` + `pollster::block_on` on that thread); `--attach` / `--attach-pid <pid>` / `--list` (and the explicit `--connect <endpoint> --token <uuid>`) drive a *live* app through its debug-only in-app bridge. **36 tools:** snapshot_tree/read_node/find_node/assert_node/list_windows, layout_tree/inspect_node (full widget/layout-arena tree + per-widget detail incl. Debug repr — the inspector's Tree/Properties data, richer than the AT snapshot since it includes widgets the AT tree prunes; keyed by the same node ids), invoke_action/focus_node/set_value/expand/collapse/scroll, inject_pointer/right_click/inject_key/type_text/type_ime/drag_node, inject_touch_sequence/pinch/fling/long_press/cancel_pointer/query_pointers/set_density, get_overlays/get_shortcuts/list_live_regions/pull_announcements, advance_clock/settle/wait_for_condition, live_image_stats/live_image_map (a `LiveImage`'s counters with its window's textures and wakes; where its picture lies and source-pixel↔window-point conversions, `NO_GEOMETRY` before its first layout), screenshot (MCP image block + a `{width,height,scale}` metadata block — pixels are *physical*, every other coordinate is logical, so `scale` is what lets a caller click what it can see — plus `live_images`, the exact record of which commit each live picture in the PNG shows). `inject_pointer`/`long_press`/touch steps take `source: [x, y]` (with the `LiveImage`'s `node`) in place of `x`/`y`, aiming at that source pixel's centre. The three injection tools take a **`command`** modifier beside `ctrl`: `command` is the platform accelerator (Control on Windows/Linux, ⌘ on macOS) and `ctrl` stays literal — a shortcut declared `Ctrl+S` resolves to ⌘S on macOS, so `ctrl` there injects a key that matches no binding *and still reports success*. The **live bridge** (`teksilo-app` `automation` feature, gated `#[cfg(all(feature="automation", debug_assertions))]`) is platform-agnostic policy — token, accept loop, main-thread routing — over `teksilo-platform::automation_transport` (feature `automation`), which supplies the per-OS endpoint: a `0600` Unix socket in a `0700` per-process dir under `$XDG_RUNTIME_DIR` (Linux) or `$TMPDIR` (macOS), or a **named pipe with an owner-only DACL** on Windows (the default descriptor grants read to Everyone + anonymous, so it is always built explicitly from the process token's SID; `PIPE_REJECT_REMOTE_CLIENTS` is a second layer, never a substitute). Discovery is an **endpoint descriptor** (`<runtime dir>/teksilo-automation/<pid>.json`, carrying the token) so `--attach` works identically on all three platforms with nothing to scrape from stderr — owner-only, and on Unix `create_new` with the `0600` *in the same open* (create-then-chmod would leave the token at the umask default for a window, and would follow a symlink planted at the temp path), into a directory checked to be a real, self-owned `0700` one *before* the token reaches disk, because the fallback for a Unix without `$XDG_RUNTIME_DIR` is the shared `/tmp` (Windows inherits `%LOCALAPPDATA%`'s per-user ACL). A descriptor outlives a process that exits without unwinding, so `--list`/`--attach` prune by probing — three-state (`Liveness::{Live, Busy, Dead}`), and only `Dead` unregisters, so a healthy bridge whose one connection slot another client already holds survives a read-only-looking `--list` instead of being deleted by it. 4-byte-LE+JSON framing, single connection/inflight, a 10 s handshake deadline bounding the handshake *end to end* (the transport's timeout is per-`read` and the token is read a byte at a time, so a per-read bound alone lets a peer drip bytes and hold the slot for `MAX_TOKEN_LINE` × 10 s), and a 15 s reply deadline (`BRIDGE_TIMEOUT`) so a main thread inside a native modal loop costs one request rather than the connection slot for the process's life — winit's macOS backend queues user events in `kCFRunLoopDefaultMode` only, so this is load-bearing there. Reads framed `AutomationRequest`s and posts an `AutomationPayload` (Send reply `SyncSender`) through the existing `AppEvent::External` path → the winit main thread runs `execute` (or, for screenshots, `PlatformWindow::capture_offscreen`, which swizzles BGRA→RGBA for the DX12/Metal surface formats); the settle runs synchronously on the main thread. `wait_for_condition` spends its budget as **simulated** frames, not wall clock, so it resolves identically everywhere (a 1 ms poll sleep costs ~15.6 ms on Windows, which used to buy ~15× fewer frames). Framework deltas (all additive): `WidgetTree::dispatch_access_action`/`at_version() -> Signal<u64>`/`announcements_since(seq)` (live-region diff ring buffer + `Announcement` type)/`last_proposal()`; `PlatformWindow::capture_offscreen`; `teksilo_render::test_support::{create_test_renderer, try_read_texture_rgba}` (adapter selection is a *search* — preferred then software fallback — because a host can enumerate an adapter it cannot open, which is what made screenshots unavailable on GPU-less Windows hosts and CI). Apps opt in with `TeksiloAppBuilder::install_automation_bridge_in_debug()` (umbrella `automation` feature; a no-op in release on every platform). **Debug-only, zero release surface** (CI canary greps the release binary for the bridge banner). Reference: [docs/automation-mcp.md](docs/automation-mcp.md). Smoke: `cargo run -p automation_bridge_smoke` (or `-- --serve` to keep it alive for an external `--attach` client). Run the server: `teksilo-automation-mcp --headless`.
- Widget previewer (teksilo-preview + teksilo-preview-ui + teksilo-widgets-previewer): Storybook-equivalent for desktop Rust widgets. `inventory`-backed registry where widgets self-register via `inventory::submit!(&'static dyn CatalogEntry)`. Typed `KnobSpec`/`KnobValue` for live property editing, `PreviewVariant` for multi-state showcasing, `SourceLoc` for "open in editor" navigation, PNG export per widget. 3-pane GUI (navigator/canvas/knob-form). Two CLI modes (standalone catalog vs single-widget targeting). Architecture splits trait+registry (no GUI dep, third-party widget libraries integrate cleanly) from the reusable GUI library (apps build their own previewer for app-specific catalogs) from the stock-catalog bundle binary. Mode C (VS Code extension with CodeLens "Preview ▶") designed but deferred. Run with `cargo run -p teksilo-widgets-previewer`.
- Tooltip system — three tiers sharing one attachment pipeline:
  1. **Plain** ([`TooltipWidget`](crates/teksilo-widgets-base/src/tooltip.rs)) — single-line localized text; ephemeral.
  2. **Rich** ([`RichTooltipWidget`](crates/teksilo-widgets-base/src/tooltip/rich.rs)) — registry-driven (`TooltipContent`), inline markup + shortcut chip + "more" Accordion; `[label](:key)` cascade to other rich tooltips; dwell-to-sticky flips the AT role to `Role::Dialog` + advertises a `Focus` action (does not auto-transfer focus — the user Tabs in).
  3. **Composite** ([`CompositeTooltipWidget`](crates/teksilo-widgets-base/src/tooltip/composite.rs)) — hosts arbitrary `impl Widget + 'static` body (CK3-style: TabWidget, charts, progress bars, conditional rows). Same dwell-to-sticky machinery, separate `composite_tooltip` token bundle, larger default 480 × 480 with vertical-scroll-as-needed. "Primary-only" by construction (no registry key, can't be a `:key` cascade target). Child widgets inside the body keep their own tooltip setters and cascade normally. `attach_composite_tooltip` / `attach_composite_tooltip_boxed` helpers; default delay `theme.motion.tooltip_delay_heavy` (400 ms).
  Per-widget setters are mutually exclusive (last-call-wins, every setter clears the other two): `.tooltip(...)` / `.rich_tooltip(key)` / `.rich_tooltip_content(c)` / `.composite_tooltip(w)`. Available on essentially every interactive control: buttons (`Button`, `IconButton`, `CommandLinkButton`, `SplitButton` + `.chevron_*` family, `PopoverWidget`/`Popover`, `NotificationCenterButton`); inputs (`TextInput`, `PasswordField`, `SearchField`, `SpinBox`, `TextScaleControl`, `ComboBox`, `HexColorInput`, `FilePickerField`, `DateEdit`/`TimeEdit`/`DateTimeEdit`/`DateRangeEdit`, `ColorEdit`/`ColorPicker`/`ColorSwatch`); selection controls (`Checkbox`, `RadioButton`, `Toggle`, `Slider`, `SegmentedControl` — per-`Segment`); `Avatar`, `Badge`, `Breadcrumb`, `Stepper`, `StandardListItem`/`StandardTreeItem`, `ToolBox`; the `ThemeSwitcher`/`LanguageSwitcher` presets (forward to their inner `ComboBox`); `Link`, `MenuItem`; and the tab/command data delegates (`TabInfo`/`TabDelegate`, `ToolbarAction`). **`Clone` value types** (`Segment`, `ToolbarAction`) take `.composite_tooltip` as a factory closure (`impl Fn() -> Box<dyn Widget>`) instead of an `impl Widget` instance, because `Box<dyn Widget>` isn't `Clone`. **Not** on `Toast` (a presentable request builder, not a `Widget` — its tooltip is data rendered by `toast/surface.rs`). The tooltip never leaks onto a control's own open overlay (dropdown / popover / calendar): a hover inside an active overlay whose content isn't the anchor's own subtree is suppressed (`WidgetTree::tooltip_hover_targets_anchor`). Reference: [docs/tooltips.md](docs/tooltips.md). Demo: `cargo run -p tooltips-showcase`.
- **Full widget catalog with source links**: [docs/widgets-overview.md](docs/widgets-overview.md). The bullets below are a quick-reference cheat sheet; the catalog is the authoritative list and the place to start for "what widgets ship?".
- Controls: Button, IconButton, CommandLinkButton, PopoverButton, PopoverIconButton, SplitButton, Checkbox, RadioButton, Toggle, Slider (the four value-bound ones take `.on_change(value, &mut EventContext)` — user activation only, never a programmatic write to the bound `Signal`, which stays the source of truth; observe the signal for that direction. `RadioButton` reports a real change only; `Slider` is continuous through a drag and has no commit-on-release callback), ComboBox, **SegmentedControl** (mutually exclusive segments; selection is **keyed** by `SegmentId` (`Signal<Option<SegmentId>>`, the `TabId` pattern — a contributed segment can never silently re-point the selection; `SegmentedControl::indexed(Signal<usize>)` is the opt-in positional adapter for closed local lists, and `segmented_control::index_signal` bridges to a `Switcher`). Real **width story**: segments that don't fit move into a trailing chevron `MenuList` (`SegmentOverflow::{Menu,Compress}`) with **sticky promotion** — declaration order is stable except that the selected segment is always visible, taking the last slot until another is picked from the menu, and the promotion clears once everything fits again. Pure `overflow::plan()` planner + `measure_intrinsic` (measures dormant, overflowed cells too); the chrome paints from `SegmentSlots` geometry published each `place_children` instead of dividing bounds by `n`. Also `SegmentSizing::{Uniform,Fit}`, `SegmentDisplay::{Auto,Text,Icon,IconText}`, `fill_width`, `on_change(SegmentId, &mut EventContext)`, reactive per-`Segment` `disabled`/`visible` (read at event time, never snapshotted), `active_descendant` + pos/size-in-set over the whole list + Home/End + RTL arrows. One tab stop while everything fits, two while overflowing (the chevron). Reference: [docs/segmented-control.md](docs/segmented-control.md)), ProgressBar, Spinner, Link, Badge, SpinBox, Avatar, **TextScaleControl** (specialized `SpinBox`, 80 %–200 %, for the global "grow all text" accessibility setting — binds the persisted `teksilo_settings::TEXT_SCALE_KEY` and applies app-wide on edit. See **Global text scale** below + [docs/text-scale.md](docs/text-scale.md))
- Containers: Panel, Card, Accordion, ToolBox, ScrollArea, ScrollBar, Tooltip, **Splitter** (N-pane resizable split container — Qt `QSplitter` model: 2+ panes, N−1 draggable, collapsible dividers; shared serializable `SplitterModel` (`Rc<RefCell>` handle, the `SceneModel`/`ListModel` pattern) holding per-pane pixel size / min / max / stretch (container-resize policy) / collapsed; pure `distribute()` sizing engine — grow ∝ stretch, shrink ∝ room-above-min, container resize never writes back so drag positions survive resizes; animated collapse (reduced-motion aware) with four triggers (programmatic `set_collapsed`/`toggle_collapsed`, double-click divider, drag-past-min snap, Enter on focused divider); reactive per-pane hide/show (`set_pane_visible` — removes the pane AND its gutter, content dormant + handle Tab-skipped/AT-hidden; the "add/remove a pane from a fixed set" trick, no rebuild) distinct from collapse (which keeps the gutter); collapsed/hidden pane content parked dormant (out of paint/focus/AT/animation) and laid out at full size + clipped (no reflow); anti-jump pointer drag + keyboard resize (arrows/Home/End) + AccessKit Increment/Decrement/Collapse/Expand; `Role::Splitter` dividers carrying value/step/expanded + `controls` relations, optional named `Role::Group` panes via `.pane_label`; RTL-correct horizontal; Tier-3 `SplitterStyle`; `SplitterState` serde DTO (`Versioned`) via `export_state`/`import_state`, persisted through `SettingsFile` — compose all splitters into one app-layout struct, not one file each. Replaces the old two-pane `SplitView` (no backward compat); the building block for `DockingLayout`. Reference: [docs/widgets/splitter.md](docs/widgets/splitter.md). Demo: `cargo run -p splitter`), **DockingLayout** (VS Code-style dockable layout — a *layout*, not a window shell: a fixed **centre** slot + 4 collapsible/splittable/draggable side regions (leading/trailing/top/bottom), backed by a cloneable serializable `DockingModel`. **Four levels**: Side → one tab stack (in-side strip optional or replaced by an activity rail) → Tab → a `Splitter` of panes, **one `DockWidget` per pane** (a sole pane renders bare — the tab/rail is its header; a split pane is wrapped in an `Accordion` whose draggable header titles the dock, is its drag handle, and collapses the dock's content on click — header-only toggle/drag, content taps absorbed). Stacking two docks side-by-side adds a Splitter pane (each its own `Accordion`). **Per-corner ownership** (Qt `setCorner`) is computed directly in `place_children` by a pure `geometry::compute_rects` engine — nested Splitters can't express corners; corner-owner *degrades* when its side is hidden; all extents clamp non-negative (centre shrinks first). **Drag-to-dock**: drag a split pane's `ToolBox` header → a five-zone overlay (centre = `stack_into_tab` appends a Splitter pane, edge fifths = `split_into_tab` before/after); plus `promote_to_tab` / `move_dock` / `move_tab` (whole tab across sides, re-deriving Splitter orientation). **Activity rail** (`DockActivityBar`, `set_side_rail(side, px)`): always-visible `Role::TabList`, click-active-hides-the-side, the reopen affordance. **Sides** are one shown/hidden concept (animated, reduced-motion aware), resized by a `DockResizeHandle` (`Role::Splitter`, window-absolute anti-jump drag, arrows/Home/End, snap-to-hide). **Programmatic open-from-outside**: `reveal_dock`/`open_dock`/`toggle_dock`/`set_side_visible` + reactive `dock_open_signal`/`side_selected_tab_signal`/`side_visible_signal` for an external toolbar. **a11y**: sides `Role::Complementary` landmarks, rail/strip `Role::Tab`, handles `Role::Splitter`. `DockLayoutState` serde DTO (`Versioned`) via `export_state`/`import_state` (also reset-to-default; unknown ids dropped). Framework reuses gained capabilities for this: `TabWidget::bar_visibility(Always/WhenMultiple/Never)` + `compact_bar()` / `tab_bar_height(dp)` (denser 38 dp strip) + `TabSizing::Independent` (per-content tab width); `Accordion` gained `orientation`/`horizontal()` (rotated vertical header strip for top/bottom sides), a header **`trailing`/`trailing_id`** slot (an options `⋮` button / action toolbar placed before the chevron; the accordion wraps it in a **`DeadZone`** so the whole header still drags via `on_header_drag` EXCEPT the trailing controls — they can be clicked, even with click jitter, without starting the panel drag, and gap-taps there don't toggle the disclosure), `fill(true)` (content fills the pane via a custom layout — header + a `FillBody` that fills the leftover the enclosing Splitter pane gives it, clipped), `on_header_drag` (the dock drag handle), and **header-only** toggle/drag (content taps/drags absorbed so clicking the panel body never collapses/moves it). **Collapse is the Splitter pane resizing**: toggling a dock accordion drives `SplitterModel::set_collapsed` so the pane **folds to the header** (siblings grow) and **restores to the same size** on expand — wired in `build_pane_inner`. This needed two Splitter additions: per-pane **`collapsed_size`** (`PaneDescriptor::collapsed_size` / `set_collapsed_size` — a collapsed pane folds to this floor, e.g. the header height, not 0; a non-zero `collapsed_size` keeps the pane's content **live** while collapsed so the header sliver shows), and the widget **captures the displayed size into `stored_size` on collapse** (`set_stored_size_silent`) so the tween animates from where the pane actually is (independent of a stretch-grown pane's tiny fallback size); `ToolBox` collapsed-section content now goes **dormant** (`visible_when`) instead of clamped-to-zero (no overflow, no wasted layout) + `fill(true)` + `collapsible(true)`; `DockResizeHandle` renders via the active `SplitterStyle::make_handle` so its grip/colours/sizes/hover match a Splitter divider; **`DockActivityBar`** is vertical-only with top-pushed items, a selectable one-size-for-all item size (`IconButtonSize`), `top_slot`/`bottom_slot`, and capacity-based **overflow** into a caller-chosen trigger. The rail always hugs its side's **leading edge**: leading/trailing → the outer (window) edge; **top/bottom → a vertical column on the leading cross-edge** (left in LTR, right in RTL, content inboard) so the vertical rail reads naturally, NOT a thin horizontal strip (`geometry::split_side` branches by axis; `SideLayout::band_depth` excludes the cross-axis rail from a top/bottom band's depth; a hidden top/bottom band collapses **completely** — rail included, since a vertical rail can't stand in a zero-depth band — so reveal it via an external button (`set_side_visible`/`reveal_dock`), unlike a leading/trailing rail which persists; `compute_rects` takes `rtl` for the cross-edge). The overflow trigger (`DockRail::overflow_icon`) opens a popover of the surplus entries; the rail is configured per side via `DockingLayout::rail(DockRail::new(side).size(..).top_slot(..).bottom_slot(..).overflow_icon(..))`. **Rail width follows the size mode** (the rail thickness is derived from the effective item size — Compact shrinks the whole strip, not just the items; the `DockingLayout` binds `rail_size_signal` at `Relayout`). Slot factories stay plain `Fn() -> impl Widget` (consistent with all other slots); a slot that wants to match the rail size binds `DockingModel::rail_size_mode_signal(side) -> Signal<DockRailItemSize>` (the public reactive mode signal, also for any external toolbar) and the rail rebuilds its slots on each change. **The rail is also a drop target** (the `TabWidget` reorder + `accept_external_tabs` analogue): each `DockRailItem` upserts its world bounds into a shared sink keyed by visible position during layout; the `DockActivityBar`'s own `on_drag_hover`/`on_drop` compute an insertion position from the pointer vs those bounds (pure `rail_insertion` fn), paint a horizontal line via a topmost `RailDropIndicator` overlay (`Signal<Option<f32>>` bound `RepaintOnly`, `event_pass_through`), and route the drop — a whole dock tab (a rail item from this side = internal reorder, or a tab dragged from another side's rail/strip = external move; both `move_tab`, the visible index mapped back through the shown→model-index table exactly like the strip's `on_reorder`/`on_tab_received`) or a single dock (`promote_to_tab`, becomes a new activity at the line). Recognised via the same `dropped_dock_tab` (`DockTabDragData` + `TabBarDragData<TabHandle>`) / `dropped_dock_widget` helpers the side panel uses; an empty / hidden Rail side accepts the first drop this way (and reveals). **Cross-surface wiring**: a rail item dropped on *another side's tab strip* needs the dock `TabWidget`'s `on_external_drop` (panel.rs) — the strip bar is the drop target (`find_drop_target_at_or_above` stops at the first handler) and natively only accepts `TabBarDragData<TabHandle>`, so without it a rail-item `DockTabDragData` is silently rejected; `on_external_drop` routes it to `move_tab` / `promote_to_tab` at the bar's insertion index. **Selection-sync gotcha**: the `DockSidePanel` model↔TabWidget selection effects must BOTH resolve index↔id against the *live* model (`DockingModel::tab_id_at` is the live inverse of `select_tab_by_id`) — a build-time `all_tab_ids` snapshot in the model→TabWidget direction disagrees with the live id→index direction after a reorder and feeds back unboundedly (the "Signal notification nested 257 deep" panic on import-an-activity-then-reorder-it). **Context menus** (auto-wired, [docking/context_menu.rs](crates/teksilo-widgets-containers/src/docking/context_menu.rs)): right-click a rail item or a dock tab → `Hide "<activity>"` / `Move to ▸ <other sides>` (`move_tab`) / a checkable activities list / `Activity bar size ▸ Default·Compact·Icon+Label` (rail) or `Tab size ▸ Text·Icon·Icon+Text` (dock tab). The menu lives **only** on tabs, rail items, and the `DockActivityBar` — NOT on panes/accordions/content (the context-menu factory walks up the tree, so a menu on the side panel would leak onto everything). **Restore-when-all-hidden**: Rail presentation → right-click the always-visible rail (`background_menu`); Strip presentation → the tab bar keeps a trailing **hamburger** (`IconButton::menu()` in `bar_trailing_slot`, shown only when no tab is visible) opening the same menu, placed `BelowPreferred` so it flips/clamps on-screen for a bottom bar. "Hide" is **hide-but-remember** — a per-tab `hidden` flag (`DockTab.hidden`, restorable via the checklist), NOT close; selection hands off to the nearest visible tab. New reactive per-side prefs `DockRailItemSize` (`Default`/`Compact`/`Labeled` — `Labeled` adds a 90°-rotated title under the rail icon, reusing `ToolBox`'s `RotatedLabel`; the others are icon-only with the title as a hover tooltip) / `DockTabDisplay` (`Text`/`Icon`/`IconText`) (signals the rail/strip bind at `Rebuild`, persisted in `DockSideState` as `rail_size: usize` / `tab_display: usize`); both rail and tab strip fall back to the title's **initial letter** when a dock has no icon in an icon-only mode (so the mode is never a silent no-op; the full title stays in the tooltip); model API `set_tab_hidden`/`is_tab_hidden`/`side_visible_tab_count`/`select_tab_by_id`/`set_side_rail_size`/`set_side_tab_display`. Per-tab menus on a plain `TabWidget` are available generally via the new `TabInfo::context_menu(..)` (threaded through `build_delegate`). Rebuild/Relayout split: structural change rebuilds, resize/show-hide/tab-switch are relayout/repaint (content preserved across those). **Lock-down policy** (`DockPolicy` on the model, app-declared, NOT persisted): four global `allow_*` flags — `activity_drag` (rail/tab drag + reorder + context-menu "Move to"), `dock_drag` (split-pane accordion drag handle), `side_collapse` (resize-handle hide actions + rail click-active-hide — resize itself stays), `activity_hide` (context-menu Hide + checklist) — each gates only the **user affordance**; the programmatic API (a "Toggle panel" button, `open_dock`, `set_tab_hidden`) keeps working. Threaded with ZERO constructor changes: every gate reads `self.model.policy()` at build time (the rail/strip/accordion conditionally register their drag handlers; gating the *source* leaves the drop-accept branches inert, so no double-gating). Plus per-side `set_side_enabled(side,false)` (reactive): a disabled side renders 3 transparent placeholders (fixed `ordered` indexing preserved), gets zero geometry, and the placement mutators (`open_dock`/`move_tab`/`promote_to_tab`/`split_into_tab`/`stack_into_tab`) reject it via `Self::side_accepts` — docks already on it survive and reappear on re-enable. `set_policy`/`policy`/`set_side_enabled`/`is_side_enabled` on the model; `DockingLayout::policy(..)`/`.disable_side(..)` builder sugar; `DockPolicy::locked()` = all forbidden. **Dock header & options** (the VS Code / IntelliJ "view header" pattern): a per-dock header carries (a) app-supplied inline actions — `DockWidget::header_actions(|id| …)` returns a flat **list** of action widgets (e.g. `IconButton`s: New / Collapse All / refresh); the framework arranges them + the `⋮` along the header's axis (a horizontal `HStack` row on leading/trailing, a vertical `VStack` column on the rotated top/bottom strip), so apps never pick the orientation — and (b) an always-visible **`⋮` options menu** (`context_menu::dock_options_menu`, omitted when empty via `dock_has_options`): for a pane in a grouped activity → `Move to new activity` (`promote_to_tab`) / `Move to side ▸`; for a sole-pane dock → `Hide` / `Move to ▸`. There is **no Close** — a dock can only be hidden (restored from the activity checklist / rail-strip background menu); closing would leave no way back. `DockWidget` therefore has no `closable` knob. Split panes always have the `Accordion` header (actions + `⋮` go in its `trailing_id` slot); a **bare** sole-pane dock is headerless unless it opts in with **`DockWidget::show_header(true)`** (then `[title][Spacer][actions][⋮]` above its content, built by `panel::build_bare_dock_header`). **Activity names**: a tab's label derives title → `set_tab_title`/`set_dock_activity_title` (app-config, NOT persisted — set a stable name on a grouped multi-dock activity so the rail/tab reads "Source" instead of silently tracking pane 0) → first **non-collapsed** pane's dock title (`activity_label`/`primary_dock_of`) → "Panel". **Availability-aware "Move to"**: all relocation menus iterate `DockingModel::enabled_move_targets(from)` (enabled sides only; the "Move to" entry is omitted when none remain) — a disabled side is never offered as a silently-rejected target. Review bug fixes: `set_tab_hidden` re-homes selection off the last hidden tab (→ 0); `import_state` clamps a persisted selection off a hidden tab; the activity-checklist checkmark binds the model's live `tab_hidden_signal` (was a dead snapshot `Signal`); whole-tab appends use `side_append_index` (after the last *visible* tab, not past trailing hidden ones); a drop whose hover target was destroyed mid-drag re-hit-tests instead of vanishing (teksilo-core `revalidate_interaction_state` + `handle_drag_drop` clear/ignore a stale `active_drag.current_target`). **v1 limitations**: content rebuilt on *structural* moves (not yet preserved across them), no floating/cross-window/recursive-nesting, RTL handle direction is a follow-up. Reference: [docs/widgets/docking.md](docs/widgets/docking.md). Demo: `cargo run -p docking`), **TabWidget / TabBar / Tabs** (data-source-driven `TabBar<T>` with `TabDelegate<T>` for per-tab label/icon/leading/trailing/context-menu/closable/pinned/enabled/tooltip; `TabSizing::Shared` (uniform extent) vs `Independent` (per-content); bar-level `TabDisplayMode` (`Auto`/`Text`/`Icon`/`IconText`) via `tab_display(mode)` / `tab_display(Signal)` — each tab declares title+icon, the mode decides what's painted: `Icon` blanks the label so the header **sizes to its icon** (title → tooltip, icon-less falls back to the title's initial), `IconText` grows to fit both; horizontal scroll with leading + trailing arrow buttons + mouse-wheel-to-horizontal mapping + Shift+wheel; "show all tabs" overflow `Popover` dropdown, gated by `TabOverflowButton` (`Auto` default — shown only when the headers overflow the viewport, like the scroll arrows / `Always` / `Never`; `show_overflow_dropdown(bool)` is the `Always`/`Never` shorthand); close button on closable tabs + middle-click close + selection adjustment on close; drag-to-reorder with insertion-line indicator + edge auto-scroll; pinned tab strip (icon-only, fixed-width, no close button — Firefox/Chrome convention) at the leading edge separate from the scrollable region; locale-reactive labels + AT names; horizontal and vertical orientations (multi-line/multi-row wrapping is the one layout mode not yet implemented). **Appearance API** (`TabBar` + forwarded on `TabWidget`): per-state tab backgrounds `selected_tab_background`/`hover_tab_background`/`idle_tab_background` with the `tab_background` all-states shorthand (precedence selected>hover>idle, each falling back to shorthand then transparent; rendered as three `visible_when`-gated `RectWidget`s so a state change is a repaint, not a rebuild); `bar_background` for the strip backdrop **decoupled** from the per-tab fill (the old `tab_surface_role` knob — which did both — is renamed to `tab_background` and no longer tints the bar); per-state text **colour** via `selected_text_role`/`idle_text_role`; `tab_dividers()`/`tab_divider_color(..)` for a 1 dp line between tabs in **both** strips (scrollable row = on-top `TabRowDividers` overlay reading `header_bounds_buf`; pinned strip = interleaved `Divider` widgets); `active_indicator(TabIndicatorPosition::{OuterEdge,InnerEdge})` moves the active-tab highlight to the inner edge (below the label horizontally / trailing vertically) — threaded through `TabStyleConfig::indicator_position` and honoured by `RecipeTabStyle` for all four edges, RTL-correct on the vertical axis. See [docs/tab-widget.md](docs/tab-widget.md) "Appearance". Generic `Tabs<T>` composes `TabBar<T>` above a `Switcher` driven by a content delegate.), Dialog, Popover, Snackbar, **DropZone** (standalone external/OS "drop files here" target — `accept_extensions` filter, `allow_multiple`, `on_files_dropped`/`on_text_dropped`/`on_urls_dropped`, keyboard Browse fallback, Tier-3 `DropZoneStyle`, `Role::Group` + `Live::Polite`; consumes drops from `install_external_dnd()`. Demo: `cargo run -p file-drop`), **DropTarget** (wrapping drop container — turns any child into a drop target without hiding it; the child stays visible and the highlight is a border, not a fill. Reacts to internal (typed `DragPayload`) AND external drops; optional centered hint popup (`.hint(...)`, gated by `visible_when` so it's culled from paint+AT while idle); `accept_external_*`/`accept_typed::<T>`/`accept_when` filters, `on_drop`/`on_drop_typed::<T>`, `targeted_signal`/`drag_state_signal` (SwiftUI `isTargeted`); `DropTargetVariant` Default/Prominent/Subtle/None border weight; Tier-3 `DropTargetStyle`, `Role::Group`. **Optional multi-zone drops** — expose any of `DropRegion::{Center,Top,Bottom,Leading,Trailing}` via `.region(region, |z| z.hint(w).enabled(sig))`, each independently declare-able with its own optional hint AND a reactive `.enabled(impl Into<Prop<bool>>)` (default true — a bound `Signal<bool>` disables a zone **live, no rebuild**: its strip falls through to the next-priority enabled zone / `Center` / reject, and it stops highlighting + hiding its hint). Route by which zone released via `.on_region_drop(|region, payload, pos, ctx|)` (or observe `.active_region_signal(..)`). The four side zones share one `.zone_size_factor(0.1..=1.0)` (fraction of the axis each edge strip occupies — `0.2` = fifth, `0.5` = bisect); the active zone highlights (centre = rounded full-bounds frame via a `RectWidget` so content shows through, edge = translucent fill + accent frame via `DropRegionOverlay`) and only that zone's hint shows (centered + clamped to its zone rect). Declaring any region → exactly those regions; none → the `Center`-only whole-bounds default (`.hint(w)` == `.region(Center, |z| z.hint(w))`). A drop in a middle covered by no enabled zone is **rejected** (hover never engages there; `on_region_drop` only ever gets an enabled region). `Leading`/`Trailing` map to left/right (no RTL flip yet). This is the reusable form of `DockingLayout`'s hand-computed five-zone drag-to-dock overlay (`compute_drop_zone`/`DockDropOverlay`); the pure hit-test (`region_at`) + geometry (`region_rect`) + `DropRegion`/`DropRegionSet` live in `teksilo-core::styles`. Demo: the internal drop targets (single + multi-zone) in `cargo run -p file-drop` / `cargo run -p drag-and-drop`. Reference: [docs/drag-and-drop.md §11.6](docs/drag-and-drop.md)), **Toast** (stackable, action-rich, severity-aware floating notification — `info`/`success`/`warning`/`error`/`loading` constructors, Link + Button actions, `Toast::id` update-in-place, hover-pause-group, `Role::Alert`/`Status` per severity × priority, persistent `NotificationArchiveModel`-backed log via [`NotificationLog`](crates/teksilo-widgets-dialogs/src/notification/log.rs) / [`NotificationCenterButton`](crates/teksilo-widgets-dialogs/src/notification/center_button.rs) / [`NotificationLogDialog`](crates/teksilo-widgets-dialogs/src/notification/log_dialog.rs); one-line `TeksiloAppBuilder::install_toast_default()` wires the host + archive + bell glyph. Demo: `cargo run -p toast-demo`. Reference: [docs/widgets/toast.md](docs/widgets/toast.md)), Wizard, Breadcrumb, GroupBox, MessageBox
- Menus: MenuBar, MenuList, **MenuItem** (`Plain` / `Check` / `Radio` modes — `.checked(Signal<bool>)` (two-way: activation flips the signal — the signal *is* the source of truth), `.reflect_checked(Signal<bool>)` (**reflect-only**: the checkmark mirrors the signal but activation does NOT write it — the truth lives elsewhere and the item's `on_activate`/intent owns the change; the "View ▸ Sidebar / Full Screen" pattern that mirrors externally-owned state like `DockingModel::dock_open_signal`, where two-way `checked` would fight the model), `.check_state(Signal<CheckState>)` for tristate, `.radio(value, Signal<usize>)`, `.reflect_radio(value, Signal<usize>)` (**reflect-only** radio: the dot mirrors the signal, activation does NOT write it, so the item's `on_activate` asks whatever owns the selection; needed when that owner skips a value it already holds, e.g. `SegmentedControl`'s overflow menu, whose `select` funnel fires `on_change` once per real change); emits `Role::MenuItemCheckBox` / `Role::MenuItemRadio` with `set_toggled` matching `Checkbox` semantics; tristate click cycles Unchecked↔Checked only — Indeterminate stays external-source-only; radio items in the same `MenuList` auto-group via `Signal::same` and announce "2 of N" via `push_to_radio_group`; check / radio glyph rendered in the existing 16dp leading slot via a reactive `Switcher`), MenuContext (context menu). **Mnemonic markers** use the in-string Windows / Qt `&` convention (`&Save` → underline 'S' when Alt is held; `&&` → literal `&`). `MenuLabel` (private leaf) draws the underline via `canvas.fill_rect` at `bounds.y + layout.height - thickness` (bottom of the laid-out text box — reliable across fonts; the font-metric `underline_offset` from text-typeset is often too small and lands inside the descender zone, visually cutting capital letters). The underline is gated on `WindowState::alt_down` AND `!cfg!(target_os = "macos")` — see the macOS note below. AT name strips the `&`, mnemonic letter goes onto `inner_mut().set_access_key("S")` for Windows Narrator. **Keyboard navigation**: ArrowUp/Down + wrap, `Home`/`End`, Enter/Space activates the focused item, ArrowRight opens a submenu, ArrowLeft/Esc bubble to the overlay host. **Type-ahead** (500 ms default reset, ASCII case-fold; `.type_ahead_timeout(d)` to override; respects current focus as the search-start anchor; separators skipped). **In-menu mnemonic activation**: bare letter (no modifiers) inside an open menu activates the item whose `&`-marker matches. Mnemonic wins over type-ahead when both fire. **Window-level menubar dispatch** for F10 / `Alt+<letter>` / bare-Alt-tap: `MenuBar::build` constructs an `Rc<dyn MenubarDispatcher>` and installs it into `WindowState` on every platform. `teksilo-app` consults the slot BEFORE focus-based dispatch on every `KeyboardInput` so the chord intercepts even when focus is in a `TextInput`. Dispatcher returns `MenubarAction::{OpenMenu, FocusTrigger, Intercept}`; F10 = Alt-tap = focus first trigger (no menu opens); Alt+letter = open matching menu (silent intercept on no match — prevents garbled text input); an Alt tap counts only when the window saw both the press and the release of the Alt key (real, not synthetic) with no other key between (`WindowState::note_alt_key_from_os`), so a window that took the focus with Alt held (after Alt+F4 or Alt+Tab) does not enter menu-bar mode on its release. **Declarative `MenuModel` + native macOS menu bar**: a widget-free [`MenuModel`](crates/teksilo-widgets-base/src/menu/model.rs) (`MenuModel::menu(title, \|m\| m.item(MenuEntry::new(..).intent("app.x").shortcut("app.x")).separator().submenu(..))`, plus `.checkable` (two-way) / `.checked` (reflect-only, mirrors `Signal<bool>` without writing it — pair with `.intent`/`.on_activate`) / `.tri_checkable`/`.radio`/`.reflect_radio` (reflect-only, mirrors `Signal<usize>`)/`.enabled`/`.visible`/`.standard(StandardMenuRole)` or `.standard_menu(StandardMenu::app()…)`) is the single source of truth shared by the in-window bar and the OS menu bar. **The application menu**: an application has one, declared by the application tree (`TeksiloAppBuilder::app_root`) with `ctx.set_application_menu(model)` (`ApplicationMenuExt`, on `BuildContext` and `EventContext`, in the prelude; from a window's tree a no-op and a debug panic), held in the `ApplicationMenu` app-state holder teksilo-app registers. A window shows it with `MenuBar::application()` (rebuilds when it is redeclared or its model changes; nothing shown, debug note, when none is declared) or shows a menu of its own with `MenuBar::from_model(model)`; on Windows/Linux nothing is inserted into a window by itself. Its rows send their intent from the window's focus (window actions first, then the application tree, which is the application action scope); a row's `on_activate` closure is queued (`ApplicationMenu::queue`) and run in the application tree by `post_event`, then its intent goes from the window's focus. The shortcuts its rows name are copied from the application tree's registry into every window's registry (`teksilo-app` `application_menu::MirroredShortcuts`, unowned, unless the window registers the id itself, owned or shared, `ShortcutRegistry::has_owner`; an unchanged copy is not registered again), so they fire in every window; a user's rebind of a copy in a window's `ShortcutSettings` is taken to the application tree's registry after the turn (`application_menu::sync_all`) and given back to every window's copy, and the native bar follows. **Greying**: a model row with an intent, no closure and no state write (a two-way check / tri-state / radio row writes one, `MenuEntry::only_sends`) is enabled only while its route takes the intent (`WidgetTree::can_handle`; an action that may decline counts as taking it): in-window via `WidgetTree::command_available_signal` / `BuildContext::command_available`, refreshed at the start of each layout pass for active rows, with `OverlayRequest::command_source` naming the widget focused before the bar so a menu opened by F10 answers for the editor, not the title; natively via `NativeMenuHandle::refresh_availability(handled)`, which teksilo-app calls at the end of every `about_to_wait` with `WidgetTree::handled_intents_from(tree.live_command_focus())` (one walk from the key window's focused widget as it is, a field in an open popover included, where a native row's intent starts, while an in-window row answers from the logical focus; the handle evaluates no row when that answer is the last one's and no menu was installed since, and the call is skipped where the backend shows no bar, `NativeMenuBackend::shows_bar`). Standard-menu chrome (App About/Settings/Services/Hide/Hide Others/Show All/Quit in AppKit's order, `native_menu::mac_app_menu_rows`, Services registered as `NSApp.servicesMenu`; Window Minimize/Zoom) is **localized** — `StandardMenu` carries `LocalizedString` labels resolved in the widget layer (English `lit!` defaults; pass `tr!`), so the platform crate never hardcodes English; a leading App menu is auto-injected (localized) when the model declares none, and the macOS backend shows the App menu first wherever it is declared (`native_menu::mac_bar_plan`: AppKit shows the bar's first menu as the application menu). Whenever a bar becomes `mainMenu` the backend registers its first Window-role menu (or a hidden one it appends, Qt's `insertWindowMenu`) as `NSApp.windowsMenu` and flips `excludedFromWindowsMenu` on every listed window that is on screen or minimised (`native_menu::mac_relists_window`; a hidden window would be listed by the flip) so AppKit re-lists them there, so the Window and Dock menus list every window; a modal dialog and a `skip_taskbar` window are created excluded (`teksilo_platform::set_listed_in_window_menu`, from the window manager's `listed_in_window_menu`); a debug build warns once about a second App-role menu in one model (`MenuModel::warn_second_app_menu`). `MenuBar::native_on_macos(NativeMenuMode::{Off,Suppress,Coexist})` mirrors a `from_model` bar's model into `NSApplication.mainMenu` on macOS while its window is key (Suppress also hides the in-window strip — the native-looking default; non-macOS ignores the flag and renders in-window); for `MenuBar::application()` (default Suppress) it only decides whether the in-window strip shows on macOS. The native application menu is installed from the application tree (`ApplicationMenu::sync_native`, from `WindowManager::sync_application_menu` after every turn) and is the bar whenever the key window has no menu of its own nor an owner with one and while no window is open (`activate_window` of a menu-less window, `clear_window` of the key window); a key modal dialog shows its owner's menu, up the chain (`NativeMenuBackend::set_window_owner`, called by the window manager as it opens a modal window), and with no application menu declared (`set_app_menu(.., declared: false)`) a menu-less key window keeps the bar shown before, as AppKit keeps `mainMenu` for panels and sheets; the rule is the pure `native_menu::key_window_bar`, shared by the macOS and memory backends; a window's own menu never sets it, and one that declares no App menu borrows the application menu's, and one that declares no Window or Help menu the application menu's standard ones (not its own rows under that title), and is installed again when the application menu changes (`native::install` binds the holder's generation and model version). macOS window tabbing is off unless `TeksiloAppBuilder::window_tabbing(true)` (`set_automatic_window_tabbing`), so the Window menu has no tab rows. The App menu's Quit is always routed (`NativeMenuActivation::quits`): with no `quit_intent` it asks the application to quit (`quit`, guarded), with one it sends the intent and still asks to quit when nothing on the route takes it; never `terminate:`. A `terminate:` from elsewhere (the Dock menu's Quit, AppleScript's `quit`, a logout) asks the same guarded quit: `teksilo_platform::os_quit::install_terminate_hook` adds `applicationShouldTerminate:` to winit's delegate class, answers `NSTerminateLater` and posts a `TerminateRequest` the loop answers with the quit's outcome (`QuitSource::UserQuit`, or `SessionEnd` from the Apple Event's quit reason). App opts in with `TeksiloAppBuilder::install_native_menu()`. Each `MenuEntry` carries a process-unique `MenuItemId` (teksilo-core); the macOS `NSMenuItem` callback posts a `NativeMenuEventPayload` via `post_external`; `teksilo-app` (`native_menu_route`) runs the item's action in the window whose menu it is (the application tree for an application-menu item, `NativeAppMenuEventPayload`), anchored at its content root, then sends the intent with `send_intent_from_focus` in the window that has the OS focus (`WindowManager::focused_window`, else the menu's window, else the application tree), all with `IntentSource::Menu`, so a menu-less dialog in front gets the command and an in-window row and a native one take the same route; a two-way check / tri-state / radio entry's state write is prepended to its action (`MenuEntry::native_activation`, derived from the same `MenuItem` mode via `MenuItem::activation_write`), so a native click writes exactly what an in-window one does. Reactive `enabled`/check/radio `Signal`s update the live `NSMenuItem` in place (`update_item`); the global bar follows window focus (`activate_window` on `WindowEvent::Focused`). `.shortcut("id")` becomes an `NSMenuItem` key equivalent (AppKit fires it directly → no double-fire with the in-app dispatcher); the chord arrives already resolved by the registry (a declared `Ctrl` is ⌘ — see **Actions, Intents & Shortcuts**), so `native_key_equiv` maps `Modifiers::COMMAND` to the Command flag and any *leftover* literal Ctrl to the Control flag — a `literal_modifiers()` Ctrl+Tab or a user's ⌃ rebind gets a correct ⌃ key equivalent instead of silently becoming ⌘. `StandardMenu::settings_intent("app.settings")` (+ `.settings(label)`) adds the **Settings…** row at ⌘, under About; unlike Quit it has no system fallback, so an unset route omits the row rather than rendering a dead one. The platform boundary is a plain `NativeMenuSnapshot` ([teksilo-platform/native_menu](crates/teksilo-platform/src/native_menu.rs), `NativeMenuBackend` trait + `NativeMenuHandle` + macOS `NSMenu` backend; `NoopNativeMenuBackend` elsewhere — extensible to Windows `HMENU` / Linux DBus). **Drive it from anywhere**: fire the intent (`ctx.send_intent`) to *trigger*; bind a `Signal` to `MenuEntry::enabled`/`visible`/`checkable`/`radio` and `.set()` it to change *state* live (no rebuild — `enabled`/`visible` are reactive on BOTH surfaces now; `MenuItem::enabled` takes `impl Into<Prop<bool>>`). **Dynamic structure**: `MenuModel` is a cloneable handle with `&self` mutators — `push_item(into_submenu_id, entry)` / `push_separator` / `push_menu(title, …) -> MenuItemId` / `remove(id)` / `modify(\|&mut Vec<MenuNode>\|)`; each bumps `version`, and `from_model` binds `version` at `BindingLevel::Rebuild` so the in-window dropdowns re-derive and the native menu re-installs. Address submenus via `menu_with_id`/`submenu_with_id` (pre-allocate `MenuItemId::next()`). Demo: `cargo run -p native-menu`. Reference: [docs/native-menu.md](docs/native-menu.md).

  **macOS limitation (documented; intentional)**: on macOS Option+letter is typing (Option+E starts an accent, Option+F types ƒ). The press reaches widgets and the shortcut registry as the key the chord names (`teksilo-app`'s `input_routing::chord_key` substitutes winit's `key_without_modifiers` when Option is held without Control or Command: `KeyDown { key: Key::F, modifiers: ALT, text: Some("ƒ") }`), so an `Alt+<letter>` *shortcut* fires on macOS as elsewhere, and an app that registers one takes that Option character away while the shortcut is live. The menubar's Alt+letter *mnemonic* branch is still compiled out on macOS (`#[cfg(not(target_os = "macos"))]` inside `MenuBarDispatcher::try_handle`), because it intercepts every Alt+letter even when nothing matches, which would swallow that typing; the mnemonic-underline visual is hidden to match (`!cfg!(target_os = "macos")` gate in `MenuLabel::paint`). Two limits of the substitution: a letter Option makes a dead key (Option+E, U, I, N, ` on US) cannot fire a shortcut while a text field has focus (the input method takes the press and winit sends no key event), and Option+Shift with a digit or punctuation key keeps its composed character as its key. F10 and bare-Alt-tap continue to work on macOS, and bare-letter in-menu activation works there too (no Option is held). Recommended macOS keyboard path: F10 → arrows → Enter, plus the `Shortcut` system for ⌘ and Option accelerators.

  **Mnemonics never enter `ShortcutRegistry`** — by construction `ShortcutSettings` cannot show them, which is the desired behaviour (they're derived from labels, change with locale, and are not user-rebindable per Win32 / GNOME HIG). **Safe-triangle submenu hover gate** — the mechanism lives in **teksilo-core** ([overlay/safe_triangle.rs](crates/teksilo-core/src/overlay/safe_triangle.rs)), not in the widget, because an open submenu can be torn down by two independent paths and both must honour the same region: a sibling row's hover-switch, and the overlay's own `DismissBehavior::PointerLeave` grace (150 ms), which starts the moment the pointer is neither over the trigger row nor inside the submenu — i.e. for the whole diagonal. Gating only the first leaves the traversal on a 150 ms clock. The trigger arms the region from its **hover-leave** (`ctx.arm_overlay_safe_region(sub_id)`), so the apex is where the diagonal starts — the last pointer sample still on the row (`WidgetTree::previous_pointer_position`) — and every open path (hover, click, Enter, ArrowRight, AT) is covered without stamping anything at open time. `ActiveOverlay` carries `safe_apex` + `safe_apex_started_real/_sim`; `WidgetTree::update_pointer_leave_overlays` treats "inside the cone" as inside the overlay's region and disarms on arrival / on straying out, and `process_pointer_leave_overlays_impl` expires a region past `SAFE_REGION_BUDGET` (600 ms — a travel allowance, not a pin) by backdating the grace to the expiry instant, so a parked pointer releases the menu. The near edge is inferred from `apex.x` vs `submenu.x`, so the algorithm is automatically RTL-symmetric. Sibling rows ask `ctx.pointer_in_overlay_safe_region(content_id)` (per-dispatch snapshot: pointer + bounds + apex); `MenuList`'s `SafeTriangleState` now carries only *which* submenu is open. **Sibling submenu triggers** don't need the gate at all: their hover-switch uses `ctx.show_overlay_after_replacing_siblings(...)`, which dismisses the open sibling when the new submenu **opens** rather than at hover-enter, so a pointer merely crossing the row costs nothing. A trigger stays highlighted (and `set_expanded`) for as long as its submenu is up — `is_hovered.or(&submenu_open)`, hover-leave no longer clears `submenu_open` when the overlay is open (the dismiss callback does). Wiring tests: [crates/teksilo-widgets-base/tests/it/menu_safe_triangle.rs](crates/teksilo-widgets-base/tests/it/menu_safe_triangle.rs).
- Chrome: Toolbar, StatusBar, TitleBar, GroupHeader
- Data-driven: ListView, TreeView (with 4-arg `new_with_context(...)` exposing a `TreeRowContext` for one-line chevron-toggle wiring), Repeater, **GridView** (virtualized 2D tile grid bound to `ListModel<T>`/`ListDataSource` — the photo-gallery / icon-view / collection-view widget; pluggable `GridLayoutStrategy` with three shipped strategies: `UniformGrid` (fixed size / fixed column count / adaptive min-width, exact O(1)), `VariableRowGrid` (each row sized to tallest tile — auto-measure + scroll-anchoring via a binary-search prefix-sum offset table, or exact `.item_height(i)`), `VirtualizedMasonry` (Pinterest waterfall); flat `SelectionModel` (Single/Multi) with click/Ctrl/Shift + rubber-band marquee (`select_indices`); full 2D keyboard nav (arrows ±1/±cols, Home/End, Ctrl+Home/End, PageUp/Down, Tab, type-ahead, Alt+Arrow reorder) with a container-painted focus ring; drag-to-reorder routed through the bound source's `drag`/`can_accept`/`accept_drop` capabilities (insertion bar shown only on an accepted hover) + an `on_item_drop` escape hatch for foreign/external payloads; per-tile `on_tile_activate` (double-click/Enter) + `tile_context_menu`; sections via `SectionProvider`/`grouping_sections` with in-flow + sticky pinned headers; `empty_view`/`loading_view`/`is_loading`; source-driven lazy loading (`request_window(start..end)` each realize pass + `can_fetch_more`/`fetch_more` near the end + `RowState::Loading` placeholder rows — no view-level `on_near_end`); `Role::Grid > Role::GridCell` with logical row/column counts, `pos_in_set`/`size_of_set`, `active_descendant` roving focus, `Role::RowHeader` sections. Body lives in a `GridBodyPane` sibling-of-scrollbar (survives mid-thumb-drag rebuilds); a post-measure realization re-check rebuilds the pane when tiles measure shorter than the estimate, so the viewport never shows a bottom gap. Tier-3 `GridViewStyle` recipes (focus-ring / marquee / insertion-bar / pinned-header surface) via `.style(...)` or `theme.style_slots.grid_view`. Self-registers a previewer catalog entry. Reference: [docs/grid-view.md](docs/grid-view.md). Demo: `cargo run -p grid-view`), **TableView** (multi-column, virtualized, sort/filter via `SortFilterListModel`, drag-resize + drag-reorder of columns, pinned Leading/Trailing, cell-level + row-level selection, full keyboard nav with focus ring, edit hooks via `editing_cell_signal` + `on_cell_edit_request`, row drag-drop reorder, `Role::Grid > Role::Row > Role::GridCell` accessibility, `Role::Table > Role::Row > Role::Cell` with no selection), **TreeTableView** (hierarchical multi-column, twist-arrow indent, ArrowLeft/Right collapse/expand, `Role::TreeGrid` with per-row `set_level`/`set_expanded`; rows live in a `TreeBodyPane` sibling-of-scrollbar — buffer-exit/selection/expand rebuilds survive mid-thumb-drag, like TableView's `BodyPane`). **Variable row heights on all four row widgets** (ListView/TreeView via `.item_height_fn(..)` / `.auto_item_height(est)`, TableView/TreeTableView via `.row_height_fn(..)` / `.auto_row_height(est)`): shared `RowMetrics` (common/row_metrics.rs) wraps uniform / exact-callback / auto-measure modes over the `PrefixSumOffsets` table extracted from GridView (common/row_offsets.rs); auto mode measures realized rows height-for-width with scroll anchoring + a realization re-check, and model changes invalidate from the projections' `first_changed_index()` so measured prefixes survive appends and expand/collapse — see docs/table-view.md "Row heights", **StandardListItem** + **StandardTreeItem** (canonical row layout — `[checkbox?] [leading_slot?] [center_slot?] [label] [Spacer] [trailing_slot?]` with optional subtitle line carrying its own `[subtitle_leading_slot?] [subtitle] [subtitle_trailing_slot?]`; selection bg mirrors MenuItem/ComboBox rounded `item_corner_radius: 8.0` / `SurfaceRole::Selected | AccentSubtle | Pressed`; tree variant adds depth-driven indent + always-reserved chevron column; `.from_entry(&FlatEntry)` shortcut, `.on_chevron_toggle_rc(ctx.toggle_callback())` from the new TreeView delegate (the chevron; `.on_checkbox_toggle(|checked, ctx|)` is the box, forwarded to `Checkbox::on_change`); both accept two-state `Signal<bool>` or tri-state `Signal<CheckState>` checkbox; `_literal` shims for untranslated strings)
- Text: TextInput (styled single-line), **PasswordField** (secure entry — embedded reveal toggle via `IconButton::visibility_toggle`, character masking at the text-engine layer so plaintext never reaches the shaper/atlas/AT value while masked, Caps Lock warning, clipboard suppression while masked; `EchoMode` Masked/NoEcho/RevealWhileTyping, `RevealMode` Toggle/Hold/None, `AtRevealPolicy` SwapRole/AlwaysProtected; `Role::PasswordInput`. Built on a secure `TextInputField` — `.secure(EchoMode)`/`.echo_char`/`.revealed`/`.allow_copy`/`.at_reveal_policy`. Caps state via `WindowState::caps_lock` (`Key::CapsLock`); IME-readiness via the `ime_allowed` arena node flag. Demo: `cargo run -p password-field`), rich text viewer; `RichTextEditor::editor` / `read_only` accept `.min_lines(n)` / `.max_lines(n)` for intrinsic-mode sizing (greedy by default; intrinsic when either knob is set, clamping `content_height` to `[min, max] × default_line_height` — the messenger-composer pattern)
- Scene viewport (teksilo-scene: `Scene`, `SceneView`, `SceneItem` trait, built-in `RectItem` and friends, `minimap`). Two-tier — heavyweight `Widget` (full focus/animation/DnD/AT survives embedding) + lightweight `SceneItem` (paint-only, no arena cost). Pan / zoom gestures with per-axis policy, drag modes, exact-shape hit-test via `SceneItem::shape() -> ItemShape` (one geometry descriptor, answering containment, the four Qt `ItemSelectionMode`s and a `SceneRegion` lasso; it replaced the old `shape_contains` + `clone_shape_test` pair), per-item `CacheMode::ItemCoordinate` GPU cache, collision API, reactive `item_change_signal`, background/foreground paint hooks, signal-driven dynamic bounds, selection, z-order, removal. **Shared model + per-view delegate (multi-view)**: `SceneModel` (cloneable `Rc<RefCell<Scene>>` handle) drives N `SceneView::with_model(model.clone())` panes; heavyweight content is a type-erased payload (`add_widget_item(payload, rect)`) built per-view by `delegate_typed::<P>(|&P, ItemId| Box<dyn Widget>)`, so each pane owns its own arena instances. Single-view `Scene::add_widget(w, rect)` (the `Once` path, drained by the first view) stays as sugar. **Live runtime mutation**: every `SceneModel` mutator is `&self`, so a handler holding a clone (`view.model()`) drives the scene directly — no `with_widget_mut` needed for content; `with_widget_mut::<SceneView>(id, Relayout, |v| v.ensure_visible(..))` is for per-view camera. Each view self-reconciles on every `ItemChange` variant (add materialises, remove destroys the orphaned arena widget + cleans maps, move/transform/reparent/visibility re-place + re-walk, `PayloadChanged` rebuilds that item's widget) AND on a separate `Scene::a11y_change_signal` for pure-a11y mutations (group add, reparent, live, landmark, categories) — so the visual tree and the separate AccessKit tree both follow per-view (`build()` calls `request_accessibility_update()`, since relayout no longer re-walks AT). App-injectable view state via `view_state(pan_x, pan_y, zoom, rotation)` / `initial_pan` / `initial_zoom` / `initial_rotation` so view state survives a rebuild-from-state; selection is per-view, opt-in shared via `.selection_model(SceneSelection)`. **Accessibility-complete**: every visible heavyweight widget participates as a normal child; every visible lightweight item gets a synthetic AT node with role + screen-projected bounds; Tab cycles in scene-insertion order. Override surface mirrors widget-level: logical groups, reparenting (visual tree ≠ AT tree), relations (controls/described_by/labelled_by), live regions, landmark roles, rotor/quick-nav categories, subtree mode (`Merge`/`Exclude`), custom focus order, `access_*` builder chain. Intended for story corkboards, mind maps, node-graph editors, timeline views, CAD canvases, simple maps. **Magnetism** (typed snap-and-connect between item anchors): `Magnet` (local point + advisory `MagnetRole` Source/Target/Bidirectional + type-erased payload), per-view `SceneView::magnetism(MagnetismConfig)` with a consumer accept/reject predicate + `on_connect`; three input methods sharing one mechanism — item-drag-snap (mouse, lightweight items) + port-drag wires (grab a magnet handle) + a keyboard connect flow (`m` then arrows/Enter, works for any item kind); reusable `SceneModel::compute_item_snap`/`compute_port_snap` for heavyweight consumers driving their own drag; built-in feedback renderer (markers + ghost wire, `MarkerVisibility`); mechanism-in-scene/policy-in-consumer (scene stores no connection state — persistent edges vs one-shot reparent is the consumer's choice); synthetic `SceneMagnet` AT nodes + roving `active_descendant` keyboard flow. **Three paint bands, not two**: `SceneLayer::{Under, Interleaved, Over}`. `Interleaved` shares the cards' `PaintKey` rank, so a lightweight item orders against the heavyweight tier by `z` — ink above note A and below note B, which the old binary band could not express. It is realised by one **paint-only** node per interleaved item (`view/paint_node.rs`): `event_pass_through`, left out of `accessibility_children`, not focusable — so the pointer still resolves through the lightweight hit snapshot, the AT tree is bit-identical (the item keeps its synthetic `SceneItem` node), and `tab_stops_within` does not move. The hit veto (`accepts_child_hit`) compares whole `PaintKey`s per child rather than ranks, so an interleaved claimant vetoes the cards it is painted over and leaves the ones over *it* alone. **Cards** — `SceneCard` (`scene_card.rs`) is the content-agnostic container: surface, header grab handle, selection ring, `CardMode::{Idle,Selected,Editing}`, one named `Role::Group`. Its gesture regime is structural rather than a recogniser race — header `on_drag` moves the card, the card root's `gesture_dead_zone` stops a body press from reaching the view's marquee, the trailing header slot gets its own `DeadZone`. The header drag is **anchored to the press with the preview added back** (the preview moves the node the positions are localised against, so summing the recogniser's deltas reads 40/0/40 for three even moves and permanently loses the slop-crossing travel), asks `SceneModel::constrain_move` per sample and commits once via `apply_transform_delta`. **`SizePolicy::{Fixed,HeightForWidth,Intrinsic}`** hands a heavyweight entry's axes to its widget, measured in `place_children` for the cards a pass actually lays out — an unrealised card keeps its estimate, so the viewport cull's promise holds. The write-back is `ItemChange::MeasuredSizeChanged`: not an edit, not structural, answered by a relayout. **`ScrollIntoView`** is answered at last: a caret inside an embedded `RichTextEditor` pans the camera, `target_bounds` arriving in scene coordinates and the applied shift reported back in the same space. **`WetLayer`** is a surface for content being authored right now — a node of its own, so `request_repaint` marks it and NOT the view (the render walker computes one `needs_paint` per node gating both `paint` and `post_paint`, so `SceneView::foreground` cannot be invalidated without re-running the whole `Under` band). Always the last child: above every card and interleaved item, under the `Over` band and the view's own chrome. Demos: `cargo run -p scene-showcase`, `cargo run -p scene-corkboard`, `cargo run -p scene-magnetism`, `cargo run -p scene-ink`. References: [docs/teksilo-scene.md](docs/teksilo-scene.md), [docs/teksilo-scene-a11y.md](docs/teksilo-scene-a11y.md), [docs/ink.md](docs/ink.md).
- **LiveImage** (teksilo-widgets-base `primitives/live_image.rs`, over teksilo-canvas `live_image`): shows a `LiveImageSource` another thread rewrites at display rate (VM screen, video, camera). A pixel-only commit runs no `paint()`, marks no widget, posts no `AppEvent` outside macOS and wakes each showing window once until its next frame, which uploads the union of the damage since that window's texture generation; only a size/status change relayouts the widget. One texture per (window, source), freed at the first frame that does not draw it (≤ 4 MiB one-commit textures park in a 16 MiB pool), reclaimed without a frame via `gpu_reclaim`. Windows on one device upload a commit once: the second to draw it copies the first's texture on the GPU, without the source's lock (`LiveTextureStats::sibling_copies`; only between windows rendering on one thread). Sizing `Aspect`/`Fill`/`Natural`, `fit`, `orientation`, `scaling` (`Linear`/`Nearest`/`Trilinear` = GPU mip chain), device-pixel snapping through ancestor scales, `background` + `placeholder`, `pause_when_inactive`, `dim_when_disabled`; `LiveImageHandle::map_to_source` maps a handler's local point to the guest pixel from the placement paint used. One `Role::Image` node named by `alt`. Hidden windows draw nothing. A producer that hands over whole frames (a VM framebuffer copied at vsync) uses `LiveImageDiffWriter`: it diffs against its own copy outside the lock and commits only the changed rows, so an identical frame costs no commit, wake or upload. `ImageWidget::from_raw`, masked images and `Avatar` now sit on one-commit sources (texture follows what is on screen). Headless: `LiveImageMirror`; GPU: `Renderer::render_capture`. Demo: `cargo run -p live-image-demo`; probe: `example_live_image.py`. References: [docs/live-image.md](docs/live-image.md), [engineering/docs/live-image.md](engineering/docs/live-image.md).
- **RichTextEditor / RichTextViewer** (rich_text/ module: state, keyboard, mouse, hit_test, paint, clipboard, context_menu, frame_loop, policy, image_cache) — a full QTextEdit-class rich editing surface over the external `text-document` model (blocks, lists, tables, formats, **undo/redo**) + `text-typeset` (shaping/bidi/line-break/atlas). **~322 `#[test]` fns** (count, not a guarantee of adequacy — see Caveats), exercising: IME composition (commit + cancel-leaves-document-clean), HTML + plain-text clipboard with self-fragment → HTML → plain paste preference + CRLF normalisation + paste-unformatted, tables (Ctrl+A scope in/out, Ctrl+Enter block insert), lists (Tab/Shift+Tab indent/dedent, backspace-at-list-start), blockquotes (enter/backspace/delete unwrap rules), caret affinity (upstream/downstream at wrapped-line boundaries), context menu (copy/cut/paste/paste-unformatted, slot override), undo/redo, and an accessible text-run tree carrying character positions and byte-vs-char multibyte lengths with signal-driven rebuild on edit. The walk over the flow lives in `rich_text/body/flow_walk.rs` and covers all three element kinds: blocks, **tables** (`Role::Table` → `Role::Row` → `Role::Cell`, with dimensions, per-cell coordinates, spans and boxes) and **frames** (a blockquote earns a `Role::Blockquote`; every other frame is a layout box and is flattened into the enclosing document). Runs may not hang off a `Role::Cell`, a `Role::Heading`, a `Role::Blockquote` or a `Role::ListItem`: the platform adapters route a run's text-change event to its *filtered* parent and drop it unless that node `supports_text_ranges()`, which none of these roles does, so all four carry a `Role::Label` text container in between (the same rule holds in `code_editor/a11y.rs`). Anything given a node between the editor and its text needs one, a new structural node included. That is AccessKit's routing rule; what a screen reader then does with a `Label` source (Orca drops some such changes) is the pending note `orca-label-text-change`, so the rule does not by itself make typing heard. A run's parent chain is the one thing to preserve when touching this walk. `RichTextEditor::editor` / `read_only` accept `.min_lines(n)` / `.max_lines(n)` for intrinsic-mode sizing (the messenger-composer pattern). **Nesting ceilings**: every gesture that puts a block deeper (Tab in a quote or a list, `indent`, `increase_blockquote_depth`, the wrapping half of `toggle_blockquote`) asks `rich_text/nesting.rs` first and stops at the fixed crate-private ceilings `MAX_BLOCKQUOTE_DEPTH` (64) and `MAX_LIST_DEPTH` (16). There is deliberately no public knob or `can_*` availability query yet: public API waits for a human decision (CONTRIBUTING rule 4). The quote probe (`nesting::deepest_quote_under_wrap`) makes a fixed number of document-wide lookups and walks only the frames between the selection's ends: text-document's per-block depth query copies the whole frame table, so asking it per selected block was quadratic (half a second per right-click over 20k paragraphs). `tests/alloc_probes/rich_text_quote_probe_cost.rs` pins that by counting allocated bytes, not time. At a ceiling Tab does nothing rather than falling through to a literal tab, a wrap is judged by the deepest quote the selection holds, and the default context menu greys its blockquote row out from the same predicate (`nesting::toggle_is_available`). Moving a list item to another level takes it out of its list and makes a new list of it (`keyboard::nest_current_list_item`), which inside a quote or a table cell needs text-document 1.12.3: up to 1.12.2 `create_list` only reached root-frame blocks, so the item dropped out of every list there. Whether the caret is in a list is read from the caret's own block (`TextCursor::current_list`), never from `block_at_position`, which at the end of an item's text returns the next paragraph. **Colour overrides** — `.background(impl Into<ColorProp>)` / `.text_color(..)` / `.caret_color(..)` / `.selection_color(..)` all take `Color | theme role | Signal` (like the rest of the framework): `background` is threaded into the active `RichTextEditorStyle::make_body` so the common "give the editor a surface" case needs no custom style; `text`/`caret`/`selection` are resolved against the active theme on every paint (a role / `Signal` stays reactive, a bare `Color` pins it) — `None` tracks the theme's `editor_fg`/`editor_caret` roles. **Caveats:** those tests run against `MockTextBackend` (fixed metrics) — they verify editing logic and caret math, NOT real shaping/bidi/complex-script layout, which is delegated to `text-typeset`'s own test suite (external sibling crate); embedded-image support is minimal (45-line `image_cache.rs`, lightly tested); and `TextInput` / `TextInputField` / `PasswordField` all derive from this stack, so it is load-bearing for every text field in the framework. Demos: `cargo run -p rich-text-editor`, `cargo run -p rich-text-viewer`.

### Partial / In Progress

- Text rendering quality is bounded by the external `text-typeset` crate (shaping, bidi, line-breaking, glyph atlas) — an external crates.io sibling maintained alongside Teksilo, not a workspace member; the GPU glyph path is exercised by demos, not headless tests

### Not Started

## Key Files

- Workspace config: `Cargo.toml`
- Widget trait: `crates/teksilo-core/src/widget.rs`
- Signal/Prop system: `crates/teksilo-core/src/signal.rs`
- BuildContext: `crates/teksilo-core/src/build_context.rs`
- Event handlers: `crates/teksilo-core/src/event_handlers.rs`
- WidgetBuilder trait: `crates/teksilo-core/src/widget_builder.rs`
- Arena: `crates/teksilo-core/src/arena.rs`
- Widget tree orchestrator: `crates/teksilo-core/src/widget_tree.rs`
- Event types: `crates/teksilo-core/src/event.rs`
- Theme + styling system: [crates/teksilo-core/src/styles/](crates/teksilo-core/src/styles/) (`theme.rs`, `theme_appearance.rs`, `theme_extension.rs`, `recipe.rs`, `component_style_slots.rs`, one `*_style.rs` trait file per themable widget). IntUI preset: [crates/teksilo-core/src/presets/intui.rs](crates/teksilo-core/src/presets/intui.rs). Default `Recipe*Style` impls: each widget crate's `src/styles/` (`crates/teksilo-widgets-*/src/styles/`), with the widget they style. Reference: [docs/styling-system.md](docs/styling-system.md)
- Color tokens: `crates/teksilo-tokens/src/color.rs`
- KDE Plasma and Native mode: the colour model [crates/teksilo-kde-scheme/src/](crates/teksilo-kde-scheme/src/) (`config.rs` the KConfig grammar and cascade, `locations.rs`, `scheme.rs`, `math.rs`, `effects.rs`, `palette.rs`, `accent.rs`, `desktop.rs`, `fonts.rs`), the Breeze preset [crates/teksilo-theme-kde/src/](crates/teksilo-theme-kde/src/) (`color.rs` the scheme-to-tokens mapping and its WCAG lifts, `palette.rs` `KdePalette`, `geometry.rs` / `shape.rs` / `typography.rs` / `motion.rs`, `styles/` one file per Breeze style), the OS reader [crates/teksilo-platform/src/os_theme.rs](crates/teksilo-platform/src/os_theme.rs) + `os_theme/kde.rs` + `os_theme/watch.rs`, the seam [crates/teksilo-app/src/native_theme.rs](crates/teksilo-app/src/native_theme.rs), and the install hook [crates/teksilo/src/kde_native_install.rs](crates/teksilo/src/kde_native_install.rs). Specification: [engineering/docs/kde-breeze-spec.md](engineering/docs/kde-breeze-spec.md). Reference: [docs/native-theme.md](docs/native-theme.md)
- Motion subsystems: [crates/teksilo-core/src/animation.rs](crates/teksilo-core/src/animation.rs) (signal-tween `AnimationScheduler`), [crates/teksilo-core/src/animated_quad.rs](crates/teksilo-core/src/animated_quad.rs) (shader-quad `AnimatedQuadRegistry`), [crates/teksilo-core/src/frame_tick_scheduler.rs](crates/teksilo-core/src/frame_tick_scheduler.rs) (per-frame-effect `FrameTickScheduler` — `Pulse` / `Cycle`), [crates/teksilo-core/src/motion_visibility.rs](crates/teksilo-core/src/motion_visibility.rs) (shared `alive` / `painted_this_frame` / `painted_recently` helpers). Reference: [docs/idle-and-animation.md](docs/idle-and-animation.md), [docs/animation.md](docs/animation.md).
- Widget facade: [crates/teksilo-widgets/src/lib.rs](crates/teksilo-widgets/src/lib.rs) (re-exports, `framework_locales`, `link_preview_catalog`), hubs `common.rs` / `primitives.rs` / `styles.rs`, [doc_snippets.rs](crates/teksilo-widgets/src/doc_snippets.rs); each member's `src/lib.rs` lists its modules and the lower crates' modules it re-imports. Path map: [tools/widgets_split_paths.tsv](tools/widgets_split_paths.tsv)
- Button (reference widget): [crates/teksilo-widgets-controls/src/button.rs](crates/teksilo-widgets-controls/src/button.rs)
- Switcher: [crates/teksilo-widgets-base/src/primitives/switcher.rs](crates/teksilo-widgets-base/src/primitives/switcher.rs)
- Layout primitives: [crates/teksilo-widgets-base/src/primitives/](crates/teksilo-widgets-base/src/primitives/)
- ColumnFlow (responsive reflowing columns): [crates/teksilo-widgets-base/src/primitives/column_flow.rs](crates/teksilo-widgets-base/src/primitives/column_flow.rs) (widget + `balance_columns` + the private `ColumnFlowItem` a11y wrapper + inline tests). Shared column-count solver: [crates/teksilo-widgets-base/src/common/column_geometry.rs](crates/teksilo-widgets-base/src/common/column_geometry.rs) (`ColumnGeometry` / `WidthPolicy`), reached from GridView via the `GridSizing → WidthPolicy` door at [crates/teksilo-widgets-collections/src/grid_view/layout/columns.rs](crates/teksilo-widgets-collections/src/grid_view/layout/columns.rs). Reference: [docs/layout-primitives.md §5.4](docs/layout-primitives.md)
- Data models: [crates/teksilo-data/src/](crates/teksilo-data/src/) (`list_model.rs`, `list_data_source.rs`, `tree_model.rs`, `tree_slice.rs` — per-view expand state, `tree_data_source.rs` + `tree_data_slice.rs` — external indent-ordered tree source + its ready-made `TreeDataSlice` engine, `tree_row_filter.rs` — row-stream sort/filter below the slice, `selection_model.rs`, `sort_filter_list_model.rs`, `sort_filter_tree_model.rs`, `checked_model.rs`, `tree_checked_model.rs`, `keyed_tree_checked_model.rs` — domain-keyed tree checkboxes, `check_state.rs`, `data_change.rs`, `tree_change.rs`, `debug_registry.rs`). Reference: [docs/data-models.md](docs/data-models.md). Design rules: per-view independent expand state via `TreeSlice<T>`; concrete `T` (no `QVariant`); `Rc<RefCell<…>>` share-by-clone; mutation-then-notify discipline; the crate is GUI-free so a ViewModel layer or headless consumer can use it without pulling in `teksilo-widgets`
- Standard row items: [crates/teksilo-widgets-collections/src/standard_item.rs](crates/teksilo-widgets-collections/src/standard_item.rs) (`StandardListItem`, `StandardTreeItem`); chevron primitive: [crates/teksilo-widgets-base/src/primitives/twist_arrow.rs](crates/teksilo-widgets-base/src/primitives/twist_arrow.rs); style trait: `StandardItemStyle` in [crates/teksilo-core/src/styles/standard_item_style.rs](crates/teksilo-core/src/styles/standard_item_style.rs), default impl + dim constants in [crates/teksilo-widgets-collections/src/styles/recipe_standard_item_style.rs](crates/teksilo-widgets-collections/src/styles/recipe_standard_item_style.rs)
- TableView: [crates/teksilo-widgets-collections/src/table_view.rs](crates/teksilo-widgets-collections/src/table_view.rs) + submodules at [crates/teksilo-widgets-collections/src/table_view/](crates/teksilo-widgets-collections/src/table_view/) (`column.rs`, `selection.rs`, `a11y.rs`, `body.rs`, `header.rs`, `keyboard.rs`, `layout.rs`, `row_navigator.rs`, `tests.rs`). Demo: [examples/data_grid/src/main.rs](examples/data_grid/src/main.rs)
- TreeTableView: [crates/teksilo-widgets-collections/src/tree_table_view.rs](crates/teksilo-widgets-collections/src/tree_table_view.rs) (reuses table_view's column/header/keyboard modules; adds `TreeNavigator` + `TwistArrow`). Demo: [examples/tree_table_view/src/main.rs](examples/tree_table_view/src/main.rs)
- Toast notifications: [crates/teksilo-widgets-dialogs/src/toast.rs](crates/teksilo-widgets-dialogs/src/toast.rs) (request + builder + `ToastAction` + `ToastDismissCause` + `ToastHandle` + `ToastInstallOptions`) + submodules at [crates/teksilo-widgets-dialogs/src/toast/](crates/teksilo-widgets-dialogs/src/toast/) (`registry.rs` — queue + archive bridge + in-place merge; `ext.rs` — `EventContextToastExt::show_toast`; `surface.rs` — chrome + a11y; `host.rs` — per-window queue + frame-tick timer + hover-pause). Style: [crates/teksilo-widgets-dialogs/src/styles/recipe_toast_style.rs](crates/teksilo-widgets-dialogs/src/styles/recipe_toast_style.rs) + trait at [crates/teksilo-core/src/styles/toast_style.rs](crates/teksilo-core/src/styles/toast_style.rs). Persistent archive + log family: [crates/teksilo-widgets-dialogs/src/notification.rs](crates/teksilo-widgets-dialogs/src/notification.rs) + [crates/teksilo-widgets-dialogs/src/notification/](crates/teksilo-widgets-dialogs/src/notification/) (`archive.rs` — `NotificationArchiveModel` with `InMemory` / `Persistent` backends + bounded eviction + unread-count signal + version signal; `log.rs` — toolbar + day-bucket sections + replayable action rows; `center_button.rs` — bell + badge + popover; `log_dialog.rs` — one-liner modal preset). Install hook: [crates/teksilo/src/toast_install.rs](crates/teksilo/src/toast_install.rs) (`TeksiloAppBuilderToastExt::install_toast` / `install_toast_default`). Reference: [docs/widgets/toast.md](docs/widgets/toast.md). Demo: [examples/toast_demo/src/main.rs](examples/toast_demo/src/main.rs).
- Native (OS) menu bar: declarative model in [crates/teksilo-widgets-base/src/menu.rs](crates/teksilo-widgets-base/src/menu.rs) + [crates/teksilo-widgets-base/src/menu/](crates/teksilo-widgets-base/src/menu/) (`model.rs` — `MenuModel`/`MenuEntry`/`MenuItems`/`MenuNode`/`MenuItemState` + `build_menu_list` for the in-window dropdowns; `application.rs`, the application menu: `ApplicationMenuExt::set_application_menu`, the `ApplicationMenu` app-state holder, its pending in-window rows and native sync; `native.rs` — `NativeMenuMode` + `install` / `install_application` bridge: model→`NativeMenuSnapshot` resolution, `KeyStroke`→key-equivalent mapping, reactive `update_item` observers). The windows' copies of the application menu's shortcuts: [crates/teksilo-app/src/application_menu.rs](crates/teksilo-app/src/application_menu.rs). `MenuBar::application`/`from_model`/`native_on_macos` in [crates/teksilo-widgets-containers/src/menu_bar.rs](crates/teksilo-widgets-containers/src/menu_bar.rs). Id token: [crates/teksilo-core/src/menu_item_id.rs](crates/teksilo-core/src/menu_item_id.rs) (`MenuItemId`). Platform surface: [crates/teksilo-platform/src/native_menu.rs](crates/teksilo-platform/src/native_menu.rs) (`NativeMenuBackend` trait, `NativeMenuHandle`, `NativeMenuSnapshot`/`NativeMenuNode`/`MenuItemDelta`/`NativeCheck`/`NativeKeyEquivalent`/`StandardMenuRole`, `NativeMenuEventPayload`, `NoopNativeMenuBackend`, `MemoryNativeMenuBackend`) + macOS `NSMenu` impl at [crates/teksilo-platform/src/native_menu/macos.rs](crates/teksilo-platform/src/native_menu/macos.rs) (`MacOsNativeMenuBackend` + `TeksiloMenuTarget`). App wiring in [crates/teksilo-app/src/app.rs](crates/teksilo-app/src/app.rs) (`install_native_menu`, `try_route_native_menu_payload`, `WindowEvent::Focused` → `activate_window`) + close cleanup in [crates/teksilo-app/src/window_manager.rs](crates/teksilo-app/src/window_manager.rs). Behind teksilo-platform's `native-menu` feature (always on for widgets + app). Reference: [docs/native-menu.md](docs/native-menu.md). Demo: [examples/native_menu/src/main.rs](examples/native_menu/src/main.rs).
- Scene viewport: [crates/teksilo-scene/src/](crates/teksilo-scene/src/) — `scene.rs` (the core scene model, `WidgetSource` Once/Delegated, every `ItemChange` variant, `SizePolicy` + `set_measured_size`), `scene_model.rs` (`SceneModel` = cloneable `Rc<RefCell<Scene>>` handle; `&self` mutators, `add_widget_item`/`set_payload`/`payload`, `transaction`/`set_edit_sink`, `constrain_move`/`constrain_frame`, `write_guard`), `view.rs` (the `SceneView` widget; `with_model`/`delegate_typed`/`selection_model`/`model`, per-view delegate materialisation in `build()`, `MeasureTrack`'s convergence guard) plus `view/` — `build_impl` / `builder_impl` / `layout_impl` / `paint_impl` / `a11y_impl` / `camera_impl` / `gestures_impl` / `widget_trait`, and three modules worth naming: `view/hit_snapshot.rs` (the pick snapshots, built once and invalidated per item from the change stream — why a pan costs the viewport and not the model), `view/paint_node.rs` (the paint-only node behind `SceneLayer::Interleaved` and the `WetLayer`), `view/transform.rs` (the transform controller's per-view runtime), and `view/magnetism.rs`. **Geometry and picking**: `shape.rs` + `shape/` (`ItemShape`, `ShapeGeometry`, `ItemSelectionMode`, `SceneRegion`), `pick.rs` (`PaintKey`, `Pick`, `PickFilter`, `claims_press` — one paint-and-hit order across both tiers), `index.rs` (spatial index), `transform.rs`. **Editing seams**: `constrain.rs` (`ProposedChange` / `ChangeVerdict` — the one geometry rule, on the model), `journal.rs` (`SceneChange` / `TxnId` / `ChangeSource` / `HistoryMode` — the seam a data layer reverses an edit through), `salvage.rs` (`Scene::take`/`restore`, and the whole logical-AT slice they carry), `transform_session.rs` (`TransformConfig` / `TransformSession` / `TransformDelta` / `TransformHandle` / `TransformStep`). **Content and chrome**: `item.rs` + `items/` (`SceneItem` trait and built-in items), `scene_card.rs` (`SceneCard` / `CardMode` — the content-agnostic card, its gesture regime and its one AT group), `scene_list_adapter.rs`, `minimap.rs`, `scroll_view.rs`, `a11y.rs` (AT walker), `magnet.rs` (`Magnet`/`MagnetId`/`MagnetRole`/`MagnetRef`/`MagnetVerdict`/`MagnetConnection`/`MagnetSnap`/`MagnetismConfig`/`MagnetFeedback` + `Scene::compute_item_snap`/`compute_port_snap`/`nearest_magnet`), `cache.rs`, `selection.rs`, `flags.rs`, `item_handlers.rs`, `animation.rs`, `state.rs`. Core touchpoints: `SyntheticKind::SceneMagnet` in [crates/teksilo-core/src/accessibility.rs](crates/teksilo-core/src/accessibility.rs); `WidgetPlacement::dormant` + `Widget::culls_children` in [crates/teksilo-core/src/widget/paint_context.rs](crates/teksilo-core/src/widget/paint_context.rs). References: [docs/teksilo-scene.md](docs/teksilo-scene.md), [docs/teksilo-scene-a11y.md](docs/teksilo-scene-a11y.md), [docs/ink.md](docs/ink.md), and the generated per-type pages under [docs/scene/](docs/scene/). Demos: [examples/scene_showcase/src/main.rs](examples/scene_showcase/src/main.rs), [examples/scene_corkboard/src/main.rs](examples/scene_corkboard/src/main.rs), [examples/scene_magnetism/src/main.rs](examples/scene_magnetism/src/main.rs), [examples/scene_ink/src/main.rs](examples/scene_ink/src/main.rs)
- i18n runtime: [crates/teksilo-i18n/src/manager.rs](crates/teksilo-i18n/src/manager.rs), [crates/teksilo-i18n/src/localized_string.rs](crates/teksilo-i18n/src/localized_string.rs)
- i18n locale-aware formatting: [crates/teksilo-i18n/src/format.rs](crates/teksilo-i18n/src/format.rs) (Memoizable types, ICU bridge, `TeksiloDateTime` + `FluentType` impl, public `NumberFormatter` / `TeksiloDateTimeFormatter`, bundle `set_formatter` callback, `DATETIME()` Fluent function). Bundle wiring: `configure_bundle` helper in [manager.rs](crates/teksilo-i18n/src/manager.rs). Tests: [crates/teksilo-i18n/tests/it/format_integration.rs](crates/teksilo-i18n/tests/it/format_integration.rs)
- i18n macros: [crates/teksilo-i18n-macros/src/lib.rs](crates/teksilo-i18n-macros/src/lib.rs) (`tr!`, `tr_widget!`, `tr_signal!`, `tr_signal_widget!`)
- teksu! DSL macro: [crates/teksilo-macros/src/](crates/teksilo-macros/src/) (parse → IR → lower). Trybuild fixtures at [crates/teksilo/tests/teksi/](crates/teksilo/tests/teksi/) (`pass/` + `fail/`, driven by `teksi_trybuild.rs`)
- teksu! reference: [docs/teksu-macro-reference.md](docs/teksu-macro-reference.md) (user-facing), [docs/teksu-language-spec-v3.md](docs/teksu-language-spec-v3.md) (design spec)
- Actions/Intents/Shortcuts: [crates/teksilo-core/src/action.rs](crates/teksilo-core/src/action.rs), [intent.rs](crates/teksilo-core/src/intent.rs), [shortcut.rs](crates/teksilo-core/src/shortcut.rs). `IntentKind` derive: [crates/teksilo-macros/src/intent_kind.rs](crates/teksilo-macros/src/intent_kind.rs). Settings widget: [crates/teksilo-widgets-dialogs/src/shortcut_settings.rs](crates/teksilo-widgets-dialogs/src/shortcut_settings.rs). Reference doc: [docs/shortcut-intent-action.md](docs/shortcut-intent-action.md)
- Settings/persistence: [crates/teksilo-settings/src/](crates/teksilo-settings/src/) (`store.rs`, `file.rs`, `mru.rs`, `window_state.rs`, `bundle.rs`, `ext.rs`, `migration.rs`, `flush.rs`, `path.rs`). Auto window save/restore wiring: [crates/teksilo-app/src/window_persist.rs](crates/teksilo-app/src/window_persist.rs). Reference doc: [docs/settings.md](docs/settings.md). Demo: [examples/recent_projects/src/main.rs](examples/recent_projects/src/main.rs)
- Canvas API: `crates/teksilo-canvas/src/canvas.rs`
- Renderer: `crates/teksilo-render/src/renderer.rs`
- App builder: `crates/teksilo-app/src/app.rs`
- Umbrella exports: `crates/teksilo/src/lib.rs`
- Resources: `crates/teksilo-resources/src/lib.rs`
- Previewer: [crates/teksilo-preview/src/](crates/teksilo-preview/src/) (`catalog.rs` — `WidgetCatalog` / `CatalogEntry`, `knob.rs` — `KnobSpec`/`KnobValue`/`KnobOverrides`/`KnobValues`, `variant.rs` — `PreviewVariant`, `registry.rs` — `inventory::iter` wrappers, `source_loc.rs` — `SourceLoc`). GUI library: [crates/teksilo-preview-ui/src/](crates/teksilo-preview-ui/src/) (`app_state.rs`, `canvas.rs`, `navigator.rs`, `knob_form.rs`, `inspector.rs`, `toolbar.rs`, `cli.rs`, `png_export.rs`). Stock binary: [crates/teksilo-widgets-previewer/src/main.rs](crates/teksilo-widgets-previewer/src/main.rs). Run: `cargo run -p teksilo-widgets-previewer`
- Drag-and-drop: `crates/teksilo-core/src/drag_payload.rs` (`DragPayload`, `DragOrigin`, `ExternalDropData`), `crates/teksilo-core/src/drag_state.rs`, external-drag tree methods in [crates/teksilo-core/src/widget_tree/drag_drop_impl.rs](crates/teksilo-core/src/widget_tree/drag_drop_impl.rs)
- External (OS) DnD: [crates/teksilo-platform/src/external_dnd.rs](crates/teksilo-platform/src/external_dnd.rs) (trait, handle, payload, Noop/Memory backends) + [external_dnd/macos.rs](crates/teksilo-platform/src/external_dnd/macos.rs); app wiring (`install_external_dnd`, `try_route_external_dnd_payload`) in [crates/teksilo-app/src/app.rs](crates/teksilo-app/src/app.rs), attach/detach in [crates/teksilo-app/src/window_manager.rs](crates/teksilo-app/src/window_manager.rs). Widgets: [crates/teksilo-widgets-controls/src/drop_zone.rs](crates/teksilo-widgets-controls/src/drop_zone.rs) (standalone) + `DropZoneStyle` ([crates/teksilo-core/src/styles/drop_zone_style.rs](crates/teksilo-core/src/styles/drop_zone_style.rs), [recipe](crates/teksilo-widgets-controls/src/styles/recipe_drop_zone_style.rs)); [crates/teksilo-widgets-controls/src/drop_target.rs](crates/teksilo-widgets-controls/src/drop_target.rs) (wrapping container, internal + external) + `DropTargetStyle` ([crates/teksilo-core/src/styles/drop_target_style.rs](crates/teksilo-core/src/styles/drop_target_style.rs), [recipe](crates/teksilo-widgets-controls/src/styles/recipe_drop_target_style.rs)). Demo: [examples/file_drop/src/main.rs](examples/file_drop/src/main.rs).
- Clipboard: `crates/teksilo-platform/src/clipboard.rs`
- File dialogs: [crates/teksilo-platform/src/file_dialog.rs](crates/teksilo-platform/src/file_dialog.rs) (trait, handle, request, result, payload, mock, `RfdAsyncBackend`, `EventContextFileDialogExt`). Wiring: `WindowOps::current_parent_handle` in [crates/teksilo-core/src/window/ops.rs](crates/teksilo-core/src/window/ops.rs); `EventContext::parent_window_handle` + `EventContext::poster` in [crates/teksilo-core/src/widget.rs](crates/teksilo-core/src/widget.rs); `WidgetTree::run_with_event_context` in [crates/teksilo-core/src/widget_tree.rs](crates/teksilo-core/src/widget_tree.rs); `TeksiloAppHandler::try_route_file_dialog_payload` and the `AppEvent::External` downcast arm in [crates/teksilo-app/src/app.rs](crates/teksilo-app/src/app.rs); window-close purge hook in [crates/teksilo-app/src/window_manager.rs](crates/teksilo-app/src/window_manager.rs)'s `close_window`. Demo: [examples/file_dialogs/src/main.rs](examples/file_dialogs/src/main.rs).
- WebView: [crates/teksilo-webview/src/](crates/teksilo-webview/src/) — `backend.rs` (`WebViewBackend`/`WebViewHandle` traits, `WebViewId`/`WebViewAttributes`/`WebViewEvent`/`WebViewEventPayload`, `WebViewRegistry` app-state service, `MemoryWebViewBackend`/`NoopWebViewBackend`, shared `post_event` + `js_string`), `lib.rs` (`WebView` widget + `is_wayland()`), `styles/recipe_web_view_style.rs` (default overlay), `wry_backend.rs` (feature `wry-backend`), `servo_backend.rs` (feature `servo-backend`), `tests/basic_lifecycle.rs`. Style trait: [crates/teksilo-core/src/styles/web_view_style.rs](crates/teksilo-core/src/styles/web_view_style.rs). Framework hooks (teksilo-core): `WidgetNode::activation_signal` + `BuildContext::activation_signal` + `WidgetTree::flush_activation_signals` (fired from `set_dormant`/`activate`); `BuildContext::run_after_mount` + `WidgetTree::run_mount_actions` (post-mount EventContext). App wiring: `try_route_web_view_payload` + `process_pending_mount_actions` + `run_in_window` helper in [crates/teksilo-app/src/app.rs](crates/teksilo-app/src/app.rs); per-window purge in `window_manager.rs`'s `close_window`. Install ext: [crates/teksilo/src/webview_install.rs](crates/teksilo/src/webview_install.rs) (`TeksiloAppBuilderWebViewExt`). Reference: [docs/web-view.md](docs/web-view.md). Demo: [examples/web_view_demo/src/main.rs](examples/web_view_demo/src/main.rs).
- LiveImage: the widget [crates/teksilo-widgets-base/src/primitives/live_image.rs](crates/teksilo-widgets-base/src/primitives/live_image.rs) (+ `live_image/` tests); the source, writer, guard, consumer, damage planner and the shared live pass in [crates/teksilo-canvas/src/live_image/](crates/teksilo-canvas/src/live_image/) (`pass.rs` is `LivePass<B>`, `mirror.rs` its CPU backend, `siblings.rs` the per-device table windows copy each other's textures through); placement and mapping in [crates/teksilo-canvas/src/image_geometry.rs](crates/teksilo-canvas/src/image_geometry.rs); the wake layer in [crates/teksilo-canvas/src/wake.rs](crates/teksilo-canvas/src/wake.rs) and [crates/teksilo-platform/src/wake.rs](crates/teksilo-platform/src/wake.rs); attachment and pre-pass in [crates/teksilo-core/src/off_thread/](crates/teksilo-core/src/off_thread/); the wgpu backend in [crates/teksilo-render/src/live_texture.rs](crates/teksilo-render/src/live_texture.rs) (+ `gpu_reclaim.rs`, `device_health.rs`, `live_timings.rs`, `shaders/live_mip.wgsl`); the hidden-window gate in [crates/teksilo-app/src/redraw_gate.rs](crates/teksilo-app/src/redraw_gate.rs). Demo: [examples/live_image_demo/src/main.rs](examples/live_image_demo/src/main.rs).
- Text input: `crates/teksilo-widgets-fields/src/text_input.rs`, `crates/teksilo-widgets-text/src/primitives/text_input_field.rs`
- Rich text: `crates/teksilo-widgets-editors/src/rich_text/` (state, clipboard, keyboard, mouse, hit_test, context_menu, frame_loop, policy); its paint pass and image cache are `crates/teksilo-widgets-text/src/text_paint/` (`paint.rs`, `image_cache.rs`), shared with the text field
- New widgets: `crates/teksilo-widgets-fields/src/spin_box.rs`, `crates/teksilo-widgets-controls/src/split_button.rs`, `crates/teksilo-widgets-containers/src/group_box.rs`, `crates/teksilo-widgets-containers/src/group_header.rs`, `crates/teksilo-widgets-dialogs/src/message_box.rs`, `crates/teksilo-widgets-containers/src/tool_box.rs`, `crates/teksilo-widgets-base/src/keystroke_format.rs`, `crates/teksilo-widgets-dialogs/src/privacy_settings.rs`
- New primitives: `crates/teksilo-widgets-base/src/primitives/masonry.rs`, `crates/teksilo-widgets-base/src/primitives/form_layout.rs`, `crates/teksilo-widgets-base/src/primitives/image_widget.rs`
- OS integration: `crates/teksilo-platform/src/os_theme.rs`, `crates/teksilo-platform/src/accessibility_prefs.rs`
- Title bar hosts: `crates/teksilo-platform/src/title_bar_host/` (wayland.rs, x11.rs, windows.rs, macos.rs). Backend selection is by the window's **live `RawDisplayHandle`**, never env vars (`WAYLAND_DISPLAY` and `DISPLAY` are both set in any modern session) — `window_system::window_system_for_display_handle` is the one shared discriminator, also used by the DnD backend.
- X11 support: `crates/teksilo-platform/src/x11.rs` + `x11/` (`connection.rs` own `RustConnection` + atom cache + property/timestamp helpers, `ewmh.rs` the once-per-process WM capability probe behind custom chrome, `xdnd.rs` the **pure** XDND codec / version negotiation / `XdndProxy` validation / `INCR` assembly — connection-free so it is exhaustively unit-testable with no display). DnD backend: `external_dnd/x11.rs` + `x11/tests.rs` (`#[ignore]`d protocol tests against a real X server; CI runs them under `xvfb-run` + `openbox`). Reference: [docs/drag-and-drop.md §11.3.1](docs/drag-and-drop.md), [docs/title-bar.md](docs/title-bar.md)

## Widget Construction Patterns

```rust
// Inline children (most common) — .child() accepts impl Widget + 'static
VStack::new().spacing(10.0)
    .child(TextWidget::new(lit!("Hello")).style(TextStyleRole::BodyBold))
    .child(Button::new(lit!("Click")).on_activate_fn(|ctx| ctx.send_intent(MyIntent::DoThing)))

// Pre-registered children (when you need the ID) — .child() takes a WidgetId too
let label_id = ctx.add(TextWidget::new(lit!("Status")).text(status_signal));
HStack::new().child(label_id)

// Iterator children
VStack::new().children(items.iter().map(|item| TextWidget::new(lit!(item.name.clone()))))

// Conditional children
container.child_opt(show_extra.then(|| TextWidget::new(lit!("Extra"))))

// Switcher — shows one child at a time, driven by Signal<usize>
let selected = ctx.signal(0_usize);
ctx.add(Switcher::new(selected.clone())
    .child(TextWidget::new(lit!("Page 0")))
    .child(TextWidget::new(lit!("Page 1")))
    .child(TextWidget::new(lit!("Page 2"))))

// Composing widget — build() creates child subtree, &mut self
#[derive(Debug)]
struct MyWidget {
    root_child_id: Option<WidgetId>,
}

impl Widget for MyWidget {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        // No theme snapshot needed — roles resolve at paint/layout time.
        let root = ctx.add(VStack::new()
            .child(TextWidget::new(lit!("Hello")).style(TextStyleRole::BodyBold))
        );
        self.root_child_id = Some(root);
        vec![root]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.root_child_id
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }
}

// Attached event handlers — via WidgetBuilder on child widgets
ctx.add(
    MinSize::new(48.0, 48.0).child(content)
        .on_tap(|_event, ctx| { ctx.send_intent(MyIntent::Clicked); })
        .on_hover(move |entered, _ctx| { interaction.set(if entered { Hovered } else { Idle }); })
        .focusable(true)
        .cursor(CursorIcon::Pointer)
)

// Attached event handlers — via HandlerSet on self in build()
fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
    let handlers = HandlerSet::new()
        .on_tap(move |_event, ctx| { /* ... */ })
        .on_hover(move |entered, _ctx| { /* ... */ })
        .focusable(true)
        .cursor(CursorIcon::Pointer);
    ctx.apply_self_handlers(handlers);
    // ...
}
```

## `teksu!` DSL

Block-structured DSL for widget trees. Desugars one-to-one to builder
calls at macro-expansion time — no runtime, no virtual tree.

```rust
use teksilo::prelude::*;

fn build(ctx: &mut BuildContext) -> WidgetId {
    teksu!(ctx =>
        VStack {
            spacing: 12.0
            TextWidget::new(lit!("Title")) { style: t.body_bold.clone() }
            open_btn = Button(lit!("Open")) {
                on_activate: Cmd::Open
            }
            TextWidget(lit!("Status")) { linked_to: open_btn }
        }
    )
}
```

Body items are separated by newlines, not commas. `name: value` →
`.name(value)`. `name = Element` hoists `let name = ctx.add(...)` and
attaches by id. Bare UpperCamel children at body position → `.child(...)`.
Structural forms (`if`/`match`/`for`/`let`/`rust { }`/`..spread`) and
the `#{ expr }` escape work as documented. Category B widgets (Card,
Dialog, TabWidget, etc.) address content by named slots; a bare child
there emits a targeted hint pointing at the right slot name.

See [docs/teksu-macro-reference.md](docs/teksu-macro-reference.md) for
the full surface language, desugaring cheat sheet, and limitations;
[docs/teksu-language-spec-v3.md](docs/teksu-language-spec-v3.md) for the
design spec with worked translations of the widget-catalog examples.
**Adding a `WidgetBuilder` method obliges you to add its name to
[`teksilo-parse::diag::is_widget_builder_method`](crates/teksilo-parse/src/diag.rs).** The
lowering in `teksilo-macros/src/lower.rs` uses that predicate to decide whether a `name: value`
before a child is a wrapping property, and a method missing from it surfaces to the user as
"no method named `child` found for `WidgetWithHandlers<T>`" — a diagnostic that names neither
the real cause nor the file to edit. Two shipped methods were absent this way for several
releases. `crates/teksilo-teksu-guard` now fails the build on the divergence: it parses
`widget_builder.rs` with `syn`, collects every method returning `WidgetWithHandlers<Self>`, and
compares that set against the predicate in both directions.

Slash command `/teksilo` loads the skill for read / write / explain /
translate / debug workflows; its `reference/teksu.md` is the `teksu!` half.
That skill merges the former `teksilo-app` and `teksu-macro` skills and is
**written for a consumer app**, so it is also what `cargo teksilo init`
installs into someone else's project — verbatim into `.claude/skills/teksilo/`,
and as the condensed brief in `crates/cargo-teksilo/src/setup.rs` for the
agents that cannot load a skill. Editing this skill therefore obliges you to
`cp -r` it over `crates/cargo-teksilo/embedded/skill/` (CI asserts `diff -r`),
and to ask whether the brief still says the same thing. Inside this repository,
prefer the in-repo `extract-widget-api` skill for a single type's public surface.

## App Entry Point Pattern

```rust
fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::light())
        .initial_window(
            WindowConfig::new()
                .title("My App")
                .size(800, 600)
                .root(|tree, _state| tree.add(MyRootWidget::new())),
        )
        .run();
}
```

Every window — initial or runtime-opened — is described by a `WindowConfig`. There is no `.window_title` / `.window_size` / `.root` on `TeksiloAppBuilder` directly; secondary windows are opened from handler code via `ctx.open_window(WindowConfig::new()...)`. See [docs/multi-window.md](docs/multi-window.md) for the full multi-window API.

App-wide behavior lives in the application tree (`TeksiloAppBuilder::app_root`): its root registers app-wide `Action`s and `Shortcut`s with `register_action_global` / `register_shortcut_global`, declares the application menu (`ctx.set_application_menu`), and an intent no window takes reaches it; `initial_window` is then optional (see `quit_policy`). A window's own commands stay in its root. See "Actions, Intents & Shortcuts" above and [docs/shortcut-intent-action.md](docs/shortcut-intent-action.md) for the full pattern. Ambient mutations are available on `EventContext` from any handler: `ctx.set_theme(...)`, `ctx.set_locale(...)`, `ctx.close_window()` (guarded; `close_window_forced()` is not), `ctx.quit()` (guarded; `quit_forced()` is not), `ctx.with_widget_mut::<W>(id, BindingLevel, |w| ...)` (typed, deferred by-id mutation of any mounted widget that overrides `Widget::as_any_mut`, the supported way to reach e.g. `SceneView::scene_mut()` post-mount; applied after the handler returns, then dirty-marked at the given level), and `ctx.request_accessibility_update()` (also on `BuildContext`; forces an AccessKit re-walk after a subtree restructure a relayout wouldn't otherwise surface to AT).

If the app uses persistence, chain `.app_paths(...)` (or `.application(qualifier, organization, application)`) and `.settings(SettingsBundle::new()...)` before `.initial_window(...)`. App-typed handles (`MruList<T>`, `SettingsFile<T>`) register via `.app_state(handle.clone())`. See "Settings & Persistence" above and [docs/settings.md](docs/settings.md).

## Architecture Reference

Framework-internals reference: [docs/architecture.md](docs/architecture.md) — scrolling, arena state, Canvas API, rendering pipeline, HiDPI, threading, testability, crate dependency graph, architectural comparisons, open questions. Subsystems with a dedicated reference doc (events, layout, animation, theming, i18n, shortcuts, accessibility, settings, multi-window, drag-and-drop, data models, …) are stubbed with one-paragraph pointers; section numbers are preserved so external `§N` refs still resolve. Doc index: [docs/SUMMARY.md](docs/SUMMARY.md).

Additional documentation: [docs/live-image.md](docs/live-image.md), [docs/gpu-view.md](docs/gpu-view.md), [docs/widgets-overview.md](docs/widgets-overview.md), [docs/accessibility-overrides.md](docs/accessibility-overrides.md), [docs/settings.md](docs/settings.md), [docs/drag-and-drop.md](docs/drag-and-drop.md), [docs/title-bar.md](docs/title-bar.md), [docs/multi-window.md](docs/multi-window.md), [docs/idle-and-animation.md](docs/idle-and-animation.md), [docs/telemetry.md](docs/telemetry.md), [docs/table-view.md](docs/table-view.md), [docs/inspector.md](docs/inspector.md), [docs/web-view.md](docs/web-view.md), [docs/automation-mcp.md](docs/automation-mcp.md), [docs/property-testing.md](docs/property-testing.md), [docs/segmented-control.md](docs/segmented-control.md), [docs/native-theme.md](docs/native-theme.md)
