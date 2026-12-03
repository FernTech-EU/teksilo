<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Teksilo Accessibility — Internal Engineering Assessment

> **This is not an official document.** It is an internal, machine-drafted working
> assessment of Teksilo's accessibility posture, produced by reading source and
> writing down what was found. It is **not** an Accessibility Conformance Report,
> **not** a VPAT, **not** an RGAA déclaration de conformité, and **not** a
> conformance claim of any kind. Nothing here has been verified by a third party,
> by an accessibility auditor, or by a live assistive-technology test session.
>
> Treat every verdict below as an **engineering hypothesis with a source citation
> attached** — useful for deciding what to fix next, not for telling anyone what
> Teksilo conforms to. Where a verdict is uncertain, it says so. Where a previous
> revision of this file was confidently wrong, §7 says that too.
>
> This page is deliberately **not** listed in [`docs/SUMMARY.md`](../../docs/SUMMARY.md), so it
> is not published as a chapter of the documentation site. That is intentional.

**Assessed against:** commit `7b15f57d`, 2026-08-28
**Previous revision:** 2026-07-02 (commit `771fa3e0`), superseded — see §7
**Standards referenced:** WCAG 2.1 A/AA · WCAG 2.2 delta · EN 301 549 v3.2.1 (§5, §9, §11) · WCAG2ICT

> **Remediation layer, 2026-08-28.** The four Level-A findings this revision newly
> identified — §5.1 Terminal keyboard trap, §5.2 colour-only chart series, §5.4
> `CommandPalette`, §5.10 `WebView` outside the Tab cycle — have been fixed. Those
> four sections are rewritten to record **what was done, what was tested, and what
> was deliberately left**; the findings table in §2 and the affected criterion rows
> (1.4.1, 2.1.1, 2.1.2, 4.1.2) are updated to match. Everything else in this file is
> the original assessment and carries all the caveats in §1.1 — in particular, the
> remediation is covered by headless regression tests, **not** by a live
> assistive-technology session, which is the same omission §7 is about.

> **Target-size amendment, 2026-09-10.** The three rows in this file that discuss
> **2.5.8 Target Size (Minimum)** — the unnumbered 2.5.8 row in §2, the 2.5.8 row in
> §3.2, and the bullet in §5.13 — predate the density and hit-targeting work, and
> stated the framework's position on 24 dp without a density story to hang it on.
> They are rewritten below against the settled position, which lives in
> [`docs/density-and-targets.md`](../../docs/density-and-targets.md) and which the token field
> names encode:
>
> - **24 dp is SC 2.5.8 *Target Size (Minimum)*, level AA.** It is what
>   `InputTokens::min_target_conformance` holds, it is **24 dp at every density and is
>   never scaled**, and no `TargetRole::Target` dimension may come out below it.
> - **44 dp is Apple's HIG minimum and SC 2.5.5 *Target Size (Enhanced)*, level AAA.**
>   It is the `Touch` ladder's `target_size`. **44 dp must never be called AA** in this
>   file or anywhere else: naming the enhanced criterion after the minimum one inflates
>   what the toolkit is claiming.
> - **48 dp is Material 3's touch-target rule**, a design-language figure and not a
>   WCAG level. The `teksilo-theme-material3` preset applies it on top of the Touch
>   ladder; every other preset stays at 44.
>
> Nothing else in this file has been re-assessed at the touch programme's HEAD, so the
> rest still reads against commit `7b15f57d`. Two consequences for how the amended rows
> should be read: a *conformance gate* now exists and is not the same thing as
> conformance, and the gate measures the **IntUI** preset only.

> **Citation note, 2026-09-23.** Not a re-assessment — three pointers that have moved
> since `7b15f57d`, recorded so the pinned citations stay followable:
>
> - The AT tree walker has been split out of `accessibility_impl.rs` into
>   [`accessibility_emit_impl.rs`](../../crates/teksilo-core/src/widget_tree/accessibility_emit_impl.rs).
>   The `accessibility_impl.rs` line citations for walker code below — the root
>   language tag (§3.3 3.1.1), row name-from-content (§3.1 1.3.1), `accessibility_children`
>   (G17), tooltip description owners (§3.1 1.4.13) and context-menu advertisement (§3.6) —
>   now resolve there, by symbol: `build_accessibility_tree`,
>   `build_accessibility_recursive`, `tooltip_description_target`, `announce_context_menu`.
> - §6's description of the terminal tree predates §5.8b: its runs are now direct
>   children of the `Role::Terminal` node, with no `Role::Paragraph` per row, and the
>   "keyboard problem" it mentions is the trap fixed in §5.1.
> - The two corrections §5.13 and §8 ask of
>   [`accessibility-overrides.md`](../../docs/accessibility-overrides.md) have been made: it now
>   documents `access_hidden` as taking `impl Into<Prop<bool>>` and notes that
>   `access_disabled` is a plain, non-reactive `bool`.

---

## 1. Executive summary

The 2026-07-02 revision of this file claimed a 16-of-17-gap remediation and scored
most of WCAG 2.1 as met. Re-checking it against source at `7b15f57d` — 311 commits
later — produces three findings that matter more than any individual criterion:

1. **The 2026-07-02 remediation itself held up.** All sixteen tracked fixes are
   still present, none regressed, and all ten regression tests it names still exist
   under their original names and pass. What rotted is the *citations*: roughly half
   the `file:line` references in the previous revision now point at unrelated code,
   and one cited a symbol (`Tree::update_and_process_changes`) that has never existed
   in this workspace.

2. **Several of its ✅ verdicts were wrong when written, and were disproved by
   later bug fixes rather than by this review.** Between July and August, commits
   fixed: six stock widgets advertising `Action::Click` to assistive technology with
   no handler behind it (`893768f7`), the *entire* menu system being AT-inoperable
   (`d7485ad6`), list and tree rows exposing no name and no actions (`8d2ef1aa`),
   context menus never being advertised (`696ab3d8`), rich-text reporting a frozen
   caret to AT (`2f305370`), and plain tooltips having no screen-reader path at all
   (`55eb6de4`). The previous revision scored 4.1.2 and 2.1.1 as ✅ *supported* while
   all of that was true. The reason is structural and is discussed in §7: it checked
   whether semantics were **declared**, never whether the declared action **executed**.

3. **The widget catalog has grown faster than this assessment tracked it.** Terminal,
   WebView, CommandPalette, CodeEditor/LogView, GridView, DockingLayout, Splitter,
   SegmentedControl, ColumnFlow, Toast, charts, and three new theme presets all
   post-date the previous revision and appear nowhere in it. Four of them carried
   live Level-A defects (findings 1–4 below); all four have since been fixed, and
   §§5.1, 5.2, 5.4 and 5.10 record what was done and what was left.

**Newly identified, ranked by severity.** Findings 1–4 and 6 were remediated after
this revision was written; each is struck through here and its section below records
what was done, what was verified, and what was *not*. Findings 5 and 7–9 stand.

| # | Finding | Criterion | Severity |
|---|---|---|---|
| 1 | ~~`Terminal` is an unconditional keyboard trap~~ | 2.1.2 (A) | **Fixed** — see §5.1 |
| 2 | ~~Chart series are distinguished by colour alone~~ | 1.4.1 (A) | **Fixed** — see §5.2 |
| 3 | ~~`CommandPalette` exposes an unnamed `Role::Dialog` with an AT-invisible highlight~~ | 4.1.2 (A), 1.4.1 (A) | **Fixed** — see §5.4 |
| 4 | ~~`WebView` is never `.focusable()`~~ | 2.1.1 (A) | **Fixed** — see §5.10 |
| 5 | `Toast` auto-dismisses actionable controls after 10 s, pausable by pointer hover only — never by keyboard focus | 2.2.1 (A), 2.2.2 (A) | Partial |
| 6 | ~~No keyboard route to any context menu exists~~ | 2.1.1 (A) | **Fixed** (see §5.8) |
| 7 | `teksilo-theme-material3` ships with zero contrast assertions | 1.4.3, 1.4.11 (AA) | Untested |
| 8 | `for_high_contrast()` substitutes IntUI teal into whichever preset is active | EN 11.7(a) | Partial |
| 9 | No per-run language: `set_language` is emitted once, on the root node | 3.1.2 (AA) | **Fail** |

**Bottom line.** Teksilo's accessibility *architecture* is strong and, in several
places, better than most desktop toolkits — the AccessKit bridge is real on all
three platforms, roles and names are declared at the trait level, keyboard
alternatives exist for the primary drag interactions, and three of four theme
presets self-gate their contrast in CI. Its accessibility *coverage* is uneven, and
the unevenness tracks widget age: everything audited in July is in good shape, and
everything shipped since July is unassessed until now. A conformance claim remains an
application-level artifact regardless; nothing in this file supports one.

### 1.1 Scope and method — read this before quoting anything below

**What was examined:** the `crates/` tree at `7b15f57d`, by reading source. Every
`file:line` in this document was opened and checked at the time of writing.

**What was *not* done, and therefore what this document cannot tell you:**

- **No live assistive-technology testing.** Nothing here was tried with VoiceOver,
  NVDA, JAWS, Orca, or Narrator. Finding #2 in §1 exists precisely because the
  previous revision made the same omission and scored a broken AT-activation path
  as supported. Static reading cannot detect an advertised action that does nothing.
- **No compilation or execution of most claims.** A subset of named regression tests
  were run; the rest of the assessment is a source read.
- **No colorimetric verification on real displays.** Contrast ratios are computed
  from token values, not measured from rendered output, and translucent tokens
  compare imprecisely except where a preset's own test uses an alpha-compositing
  helper (Fluent does; the IntUI gate does not).
- **No coverage of application-level obligations** — alt-text content, information
  architecture, consistent navigation, or the assembly of any conformance artifact.
- **Not exhaustive over the catalog.** `FontPicker`, `RadioTileGroup`, `InputDialog`,
  `FocusScope`, the `teksilo-automation` AT-driving tools, and the Tier-3 style
  implementations in the Fluent and macOS presets were not assessed.
- **EN 301 549 clause numbers below §11.5.2 are cited by topic, not by number,**
  where the standard text was not to hand. Anyone building an ACR should pull the
  clause list from the standard rather than from this file or from code comments.

---

## 2. Status of the 2026-07-02 remediation (G1–G17)

All sixteen are still in place. Citations below are re-pinned to `7b15f57d`.
The rightmost column records what the previous revision got wrong about each.

| G-id | Criterion | Current location | Correction |
|---|---|---|---|
| G1 | 4.1.2 AT reactivity — rebuild dirties the AT snapshot | `a11y_dirty = true` at [layout_impl.rs:256](../../crates/teksilo-core/src/widget_tree/layout_impl.rs), in `process_pending_rebuilds`. Test `rebuild_dirties_accessibility_tree` in [pointer_router.rs](../../crates/teksilo-core/src/widget_tree/pointer_router.rs) | Was cited at `layout_impl.rs:203` (now unrelated code). Two sibling dirty-sites now exist — `:61` (AccessibilityOnly bindings) and `:100` (dormancy transitions) — and a plain relayout deliberately no longer re-walks AT |
| G2 | 1.4.3 Contrast — WCAG luminance formula, CI-gated themes | `relative_luminance` [color.rs:261-270](../../crates/teksilo-tokens/src/color.rs), `contrast_ratio` `:278-283`. Test `default_themes_meet_wcag_contrast_minimums` at [theme.rs:844-887](../../crates/teksilo-tokens/src/theme.rs) | Was cited at `color.rs:266-277` / `theme.rs:784-826`. **Scope was overstated:** the gate iterates only `light_default()`/`dark_default()` — the IntUI preset — and never asserts `text_primary`. See §5.4 |
| G3 | 1.4.11 Non-text contrast — focus indicators retuned | IntUI light `border_focused`/`focus_ring` = `#0C8294` at [theme.rs:319, :378](../../crates/teksilo-tokens/src/theme.rs) (4.53:1 on `surface_content`, 4.26:1 on `surface_main`); IntUI dark = `#19BDD4` at `:456, :520` (7.28:1 / 6.10:1) | Was cited at `theme.rs:286-289,342-345`. The claim is IntUI-specific and does not generalise: Fluent binds focus to `focus_stroke_outer` (deliberately never the accent), macOS to the raw accent, Material 3 to `m.primary` |
| G4 | 4.1.3 Status messages — ProgressBar value + `Live::Polite` | [progress_bar.rs:250-254, :292-301](../../crates/teksilo-widgets-controls/src/progress_bar.rs); test `accessibility_values` at `:480` | Citation intact, **claim overstated**: every AccessKit adapter announces a live node's *name* (as it appears and when the name changes), never a change of its value, so the politeness speaks the bar's label as it appears and nothing as it advances. The advance reaches a screen reader as a value-changed event on the bar, which Orca 46.1 speaks through its own progress-bar updates, focused or not, for a bar in the active application by default (`onValueChanged`, `isProgressBarUpdate`, `progressBarVerbosity`, at most every `progressBarUpdateInterval` seconds, 10 by default); NVDA's and VoiceOver's handling is unverified |
| G5 | 3.3.1 Error identification: field↔error `access_described_by` | [text_input/widget_impl.rs](../../crates/teksilo-widgets-fields/src/text_input/widget_impl.rs), `password_field.rs`, `crates/teksilo-widgets-pickers/src/date_time_edit.rs`, `crates/teksilo-widgets-pickers/src/date_range_edit.rs` | Line drift on three of four. **The wiring was intact and reached no reader:** `described_by` is inert in AccessKit 0.25 (§5.8). Since 2026-09-24 the tree writes each target's text into the field's description ([accessibility_description_impl.rs](../../crates/teksilo-core/src/widget_tree/accessibility_description_impl.rs)), which is what a reader hears on arriving at the field |
| G6 | 2.5.7 Dragging movements — Alt+Arrow scene nudge | [gestures_impl.rs](../../crates/teksilo-scene/src/view/gestures_impl.rs); test `alt_arrow_nudges_all_selected_items` at [view/tests.rs:1020](../../crates/teksilo-scene/src/view/tests.rs) | Line drift only. Now joined by two further keyboard drag-alternatives — Splitter and scene magnetism (§3.2) |
| G7 | EN 11.5.2.9 — text run attributes reach AT | `TextRunAttributes` at [accessibility.rs:178-187](../../crates/teksilo-core/src/accessibility.rs); rich-text walk in [rich_text.rs](../../crates/teksilo-widgets-editors/src/rich_text.rs) | Line drift (~+1900 lines in `rich_text.rs`). The struct gained `font_weight` since; still **no colour and no language** — see §5.9 |
| G8 | 3.3.2 Labels — `FormLayout` wires `access_labelled_by` | [form_layout.rs:210-219](../../crates/teksilo-widgets-base/src/primitives/form_layout.rs); test `line_wires_field_labelled_by_label` | **Accurate as written** |
| G9 | 1.3.1 / 3.3.2 — DateEdit collapses its redundant middle node | [date_edit.rs](../../crates/teksilo-widgets-pickers/src/date_edit.rs); test `date_edit_collapses_middle_container_node` | Line drift only |
| G10 | 1.3.5 Input purpose → specialised AT roles | `InputPurpose` at [text_input_field.rs:120-149](../../crates/teksilo-widgets-text/src/primitives/text_input_field.rs) | Line drift, **and the stated blocker is wrong** — see §5.14 |
| G12 | 1.4.13 Content on hover or focus | No-dismiss-on-anchor-leave at [overlay_impl.rs:1615-1645](../../crates/teksilo-core/src/widget_tree/overlay_impl.rs); 100 ms grace at `:486-494`; bounds check at [widget_tree.rs:1029-1055](../../crates/teksilo-core/src/widget_tree.rs) | **The verdict was wrong when written.** G12 closed *hoverable*; *dismissible* and *persistent* were both still broken and were fixed a month later by `55eb6de4` — see §7 |
| G13 | 1.4.1 / 1.4.11 + high contrast | `for_high_contrast()` at [theme.rs:230-259](../../crates/teksilo-tokens/src/theme.rs); OS re-query in [window_manager.rs](../../crates/teksilo-app/src/window_manager.rs); list/tree selection boundary at [recipe_standard_item_style.rs:133-166](../../crates/teksilo-widgets-collections/src/styles/recipe_standard_item_style.rs) | Line drift. `for_high_contrast()` hardcoded IntUI hexes and applied them to whatever preset was active; it now lifts the active palette's own colours, see §5.6 |
| G14 | 3.2.1 On focus — debug warning for context change | [focus_impl.rs](../../crates/teksilo-core/src/widget_tree/focus_impl.rs), [event_context.rs](../../crates/teksilo-core/src/widget/event_context.rs) | Line drift only |
| G15 | 4.1.2 — bound `access_*` props at `AccessibilityOnly` | `register_access_prop_bindings` at [widget_tree.rs:2298-2314](../../crates/teksilo-core/src/widget_tree.rs); test `bound_access_label_change_dirties_accessibility_tree` in [pointer_router.rs](../../crates/teksilo-core/src/widget_tree/pointer_router.rs) | Line drift. G15 covered *override* props only — the editors' own caret signals had the identical defect and were fixed later (`2f305370`) |
| G16 | 2.3.3 — overlay fades snap under reduced motion | [overlay_impl.rs](../../crates/teksilo-core/src/widget_tree/overlay_impl.rs) (`attach_overlay_fade`, `process_tooltips_impl`) | Previous revision cited a file `process_tooltips_impl.rs` that does not exist — it is a function inside `overlay_impl.rs` |
| G17 | 1.3.2 Meaningful sequence — `accessibility_children()` | Trait method at [widget.rs:439](../../crates/teksilo-core/src/widget.rs), honoured at [accessibility_impl.rs:499](../../crates/teksilo-core/src/widget_tree/accessibility_impl.rs), overridden at [table_view.rs:2713](../../crates/teksilo-widgets-collections/src/table_view.rs) and [tree_table_view.rs:2673](../../crates/teksilo-widgets-collections/src/tree_table_view.rs) | Line drift only. The "exactly one walker call site" claim re-verified and holds |
| — | 2.5.8 Target size — Compact icon button 22→24 dp | `ICON_BUTTON_SIZE_COMPACT = 24.0` in [recipe_icon_button_style.rs](../../crates/teksilo-widgets-controls/src/styles/recipe_icon_button_style.rs), projected per density by `IconButtonRecipe::for_tokens` | Holds for the default recipe, and 24 dp is the AA floor — not a compromise. **A shipped preset can still undercut it:** `macos_icon_button_style_for` paints 18 dp at `IconButtonSize::Compact` ([metrics.rs](../../crates/teksilo-theme-macos/src/styles/metrics.rs)) deliberately, to reproduce AppKit's own metric. `IconButton` implements neither `hit_outset` nor `HitTarget`, so nothing widens it for a mouse — the miss-only slop pass is 0 dp for a precise pointer at every density by design. See §3.2 |

There is no G11 row and never was one in this revision: G11 was the label for the
1.4.12 Text Spacing N/A reclassification, which the 2026-07-02 rewrite carried as
unnumbered prose. That reclassification now needs qualifying — see §3.1.

---

## 3. Conformance matrices

Legend: ✅ supported · 🟡 partial · ❌ not supported · ➖ not applicable · ❔ unassessed.
"Responsibility" distinguishes what the framework owns from what an application author owns.

### 3.1 WCAG 2.1 — Perceivable

| Criterion | Lvl | Resp. | Status | Evidence / note |
|---|---|---|---|---|
| 1.1.1 Non-text Content | A | author | 🟡 | Mechanism supplied (`access_label`/`access_description`, `tile_a11y_label`). Charts are the exception where the framework supplies the alternative itself — per-datum name+value nodes at [hit.rs:237-252](../../crates/teksilo-charts/src/hit.rs). Rich-text inline images dropped their `alt` entirely until `ea290adb` fixed it — a mechanism defect the previous revision's "content is author-supplied" framing concealed |
| 1.2.1–1.2.5 Time-based media | A/AA | — | ➖ | No audio subsystem and no media/player widget exist in the workspace. **Caveat:** an app embedding `WebView` inherits these as live obligations for the page it hosts |
| 1.3.1 Info and Relationships | A | framework | ✅ | G5, G7, G8, G9. Substantially strengthened since: rows fill a nameless `TreeItem`/`ListBoxOption` from their first named descendant ([accessibility_impl.rs:268](../../crates/teksilo-core/src/widget_tree/accessibility_impl.rs)); `StandardItem::label_slot` decouples visual rendering from accessible name; annotations expose an ARIA-`details` relation ([accessibility.rs:323, :331](../../crates/teksilo-core/src/accessibility.rs)); docking sides emit `Role::Complementary` landmarks |
| 1.3.2 Meaningful Sequence | A | framework | ✅ | G17. Second independent proof point: `ColumnFlow` re-partitions across a width-dependent column count but keeps children as contiguous source-order runs, so visual order == AT order == focus order at every count ([column_flow.rs:47-53](../../crates/teksilo-widgets-base/src/primitives/column_flow.rs)) |
| 1.3.3 Sensory Characteristics | A | framework-enabled | ✅ | No shipped instructional copy relies on shape or position alone |
| 1.3.4 Orientation | AA | — | ➖ | Desktop, freely resizable windows; no orientation lock |
| 1.3.5 Identify Input Purpose | AA | framework | 🟡 | Role half done ([text_input_field.rs:120-149](../../crates/teksilo-widgets-text/src/primitives/text_input_field.rs)). The autofill-token half is unreachable — but **not for the reason previously given**: AccessKit *does* have an `AutoComplete` field (still true at 0.25.0, `lib.rs:563`); it carries the ARIA `aria-autocomplete` behaviour vocabulary (`Inline`/`List`/`Both`), not the HTML autofill tokens. Only the previous revision of *this* file garbled that — [`docs/a11y/a11y_issues.md`](../../docs/a11y/a11y_issues.md) and the source comment at `text_input_field.rs:113-118` both draw the distinction correctly |
| 1.4.1 Use of Color | A | framework | 🟡 | **Was three colour-only sites; one remains.** (a) *Fixed* — chart series carry a non-colour channel (`SeriesPattern`: dash / marker / hatch, rendered in the plot **and** the legend swatch), which also breaks the palette's modulo wrap (§5.2). (b) *Fixed* — `CommandPalette`'s highlight gained a leading marker bar beside the tint (§5.4). (c) **Still open:** TableView/TreeTableView selection band remains a flat fill (§5.3). List/tree rows *were* fixed (G13) |
| 1.4.2 Audio Control | A | — | ➖ | No auto-playing audio. The terminal bell is visual-only (`BellStyle::{Visual,None}`) — but see 2.3.1 |
| 1.4.3 Contrast (Minimum) | AA | framework | 🟡 | Formula at [color.rs:261-283](../../crates/teksilo-tokens/src/color.rs). CI-gated for IntUI ([theme.rs:844-887](../../crates/teksilo-tokens/src/theme.rs)); Fluent self-gates with 14 assertions using an alpha-compositing-aware helper ([color.rs:259-264, :334-402](../../crates/teksilo-theme-fluent/src/color.rs)); macOS self-gates with ~43. **Material 3 has zero contrast assertions** — its tokens measure fine today but nothing holds them there |
| 1.4.4 Resize Text | AA | framework | ✅ | Global text scale 80–200 % applied through `effective_theme` at relayout. The editor family moved from post-layout page zoom to a true `font_size_scale` since (`dfe23340`), so enlarged text now shapes at a larger ppem rather than stretching a raster. `SegmentedControl`'s own 24 dp height — its Compact recipe dimension, which happens to equal the AA floor without being it — was a *ceiling* that clipped labels at raised scale until `7f212749` made it a floor |
| 1.4.5 Images of Text | AA | framework | ✅ | All chrome renders through the glyph-atlas pipeline; no stock widget bakes label text into a raster |
| 1.4.10 Reflow | AA | — | ➖ | Viewport-specific criterion; desktop constraint-negotiation layout is the analogue, not a literal evaluation |
| 1.4.11 Non-text Contrast | AA | framework | 🟡 | Focus indicators fixed for IntUI (G3) and independently gated in Fluent and macOS. Same three colour-only sites as 1.4.1 lack a ≥3:1 boundary. macOS deliberately overrides Apple's own 1.25:1 `separatorColor` hairline for this reason |
| 1.4.12 Text Spacing | AA | framework | 🟡 | **Reclassification qualified.** The N/A rested on "no spacing-override mechanism exists anywhere in the toolkit (exhaustive grep confirms this)". That is now false: `EditorTypographyDefaults` carries `line_height`, `first_line_indent`, `paragraph_spacing_before`/`_after` ([typography_defaults.rs:28-47](../../crates/teksilo-text/src/typography_defaults.rs)) and is settable at runtime via `RichTextEditor::set_typography_defaults`. It is host-set rather than end-user-set, and letter/word spacing remain unexposed — so N/A still holds for *chrome* (`TypographyTokens::scaled()` multiplies `size` alone), but editor content is now testable and has not been tested |
| 1.4.13 Content on Hover or Focus | AA | framework | ✅ | *As of `55eb6de4` (2026-08-03), not as of the previous revision.* G12 delivered only *hoverable*. *Dismissible* was broken (Escape scanned `stack.last()` only, so no key dismissed a hover tooltip); *persistent* was broken (a shown tooltip could hang forever). Both fixed at [overlay.rs:896-922](../../crates/teksilo-core/src/overlay.rs). Separately, plain-tooltip text reached no AT at all until `1b253c77` gave tooltips a description *owner* ([accessibility_impl.rs:598-623, :718-745](../../crates/teksilo-core/src/widget_tree/accessibility_impl.rs)). **Chart tooltips are painted directly and bypass this pipeline entirely** — the ✅ does not extend to them |

### 3.2 WCAG 2.1 — Operable

| Criterion | Lvl | Resp. | Status | Evidence / note |
|---|---|---|---|---|
| 2.1.1 Keyboard | A | framework | 🟡 | Real DFS Tab order + roving tabindex. Strong coverage: Splitter (arrows/Home/End/Enter, [handle.rs:489, :519-528](../../crates/teksilo-widgets-containers/src/splitter/handle.rs)), GridView (full 2D nav + Alt+Arrow reorder), SegmentedControl, CommandPalette, table cell navigation (added `15837b69`/`79b916f3`), scene magnetism connect flow. `WebView` **was** never `.focusable()`; it is now in the Tab cycle, with Enter entering the page (§5.10 — leaving an entered page stays outside the toolkit's control). The context-menu gap **is closed**: `Key::ContextMenu`, Shift+F10, and Ctrl+Shift+M on macOS all open the nearest `.context_menu(..)` from the keyboard (§5.8). **One gap remains:** docking's `split_into_tab`/`stack_into_tab` drop zones have no menu equivalent. Charts are also unreachable — no `focusable`/`on_key` outside the legend |
| 2.1.2 No Keyboard Trap | A | framework | 🟡 | Modal and overlay scopes default to `EscapeOrClickOutside`. `Terminal`'s trap is **fixed at the primitive**: the dispatcher now reserves `Ctrl+Tab` / `Ctrl+Shift+Tab` for *every* `keyboard_capture` node before the widget is consulted, so no capture surface can swallow the one chord that gets focus out ([pointer_router.rs](../../crates/teksilo-core/src/widget_tree/pointer_router.rs)); Terminal also declines it itself, no longer consumes keys on the read-only path, and announces the chord to AT (§5.1). The editable `CodeEditor`, which is not a capture surface and so is not covered by the dispatcher reservation, now declines a Control-modified Tab itself, as `RichTextEditor` does, and names the chord in its text node's description (§5.1) |
| 2.1.4 Character Key Shortcuts | A | framework | ✅ | Type-ahead and mnemonics are active only while the owning component holds focus. Scene magnetism's single-character `m` trigger meets the criterion by both available exceptions — remappable via `connect_key(..)` and active-on-focus-only. `4402128c` fixed hidden menu rows claiming a mnemonic and being activatable through it |
| 2.2.1 Timing Adjustable | A | framework | 🟡 | **Previously scored ➖ n/a on the grounds that "no time-limited interactions exist" — that is false.** `Toast` auto-dismisses after a default 10 s ([toast.rs:65, :443](../../crates/teksilo-widgets-dialogs/src/toast.rs)) and can carry Link/Button actions. Adjustable only by the app author (`auto_dismiss_after`/`persistent`), never by the end user. Partially mitigated: dismissed toasts persist in the notification archive |
| 2.2.2 Pause, Stop, Hide | A | framework | 🟡 | No auto-updating surface ships a pause affordance. `Cycle` (3 s default) has zero `pause`/`paused` occurrences. Joined since by `LogView` tail-following, `Terminal` scroll-on-output, and streaming charts — the chart demo hand-rolls its own pause signal, i.e. the framework supplies none. `Toast` pauses on a pointer hovering it or holding it down, never on keyboard focus |
| 2.3.1 Three Flashes | A | framework | 🟡 | The animation wrappers are safe (`Shake` is spatial; `Pulse` is ~1.1 Hz opacity). **The terminal visual bell is not assessed as safe:** `BellStyle::Visual` is the default and every BEL restamps a full-bounds 0.25-alpha flash over 150 ms with no rate limit, no minimum interval and no reduced-motion gate ([terminal.rs:505-516, :816-826](../../crates/teksilo-terminal/src/terminal.rs)). A process emitting BEL faster than ~3/s produces a full-viewport sawtooth. Whether the luminance delta crosses the general-flash threshold was not measured; the rate and area clearly qualify for assessment |
| 2.4.1 Bypass Blocks | A | framework-enabled | ✅ | Previously ➖ n/a. Docking sides now emit `Role::Complementary` landmarks ([panel.rs:682](../../crates/teksilo-widgets-containers/src/docking/panel.rs)), which a screen reader's landmark rotor consumes — the desktop bypass mechanism. Roving tabindex additionally collapses composite groups to one Tab stop |
| 2.4.2 Page Titled | A | framework | ➖ | Every window is titled — but `WindowConfig::title` is an *optional* builder field defaulting to the literal `"Teksilo"` ([config.rs:134, :276](../../crates/teksilo-core/src/window/config.rs)), not "a required, always-supplied parameter" as previously stated. A non-descriptive default is reachable |
| 2.4.3 Focus Order | A | framework | ✅ | Tab order is decoupled from G17's AT-only override. Four post-audit fixes were load-bearing: focus survives a rebuild instead of dropping to `None`; pointer-origin focus no longer triggers scroll-into-view; `Widget::focus_reveal_rect` reveals a tall editor's caret line rather than its whole bounds; plain windows honour `initial_focus_hint` (previously only modals set initial focus, so an ordinary window's first keystroke went nowhere) |
| 2.4.4 Link Purpose (In Context) | A | author | ✅ | `Link` requires a text label at construction; no icon-only variant |
| 2.4.5 Multiple Ways | AA | author | ➖ | Application information-architecture decision |
| 2.4.6 Headings and Labels | AA | framework-enabled | ❔ | Mechanism only. There is no framework code site that enforces every control having a label, and none was verified. Previously scored ✅ without evidence |
| 2.4.7 Focus Visible | AA | framework | ✅ | Focus-visible heuristic plus the shared `focus_ring_width = 2.0` token consumed across the widget styles |
| 2.5.1 Pointer Gestures | A | framework | ✅ | Multi-point and path gestures (scene pan/zoom, marquee) all carry single-pointer or keyboard equivalents |
| 2.5.2 Pointer Cancellation | A | framework | ✅ | Recognizer-based activation on release, not on raw pointer-down |
| 2.5.3 Label in Name | A | framework-enabled | 🟡 | `access_label` can fully replace a control's visible text with no automated check that the accessible name still contains it — not even a debug warning, despite G14 establishing exactly that pattern for a different criterion. Zero label-in-name checks exist anywhere |
| 2.5.4 Motion Actuation | A | — | ➖ | No device-motion, tilt, or camera-gesture input surface |

### 3.3 WCAG 2.1 — Understandable & Robust

| Criterion | Lvl | Resp. | Status | Evidence / note |
|---|---|---|---|---|
| 3.1.1 Language of Page | A | framework | 🟡 | **Previously absent from the matrix.** The walker tags the root `Role::Window` with the app's BCP-47 locale and AccessKit inherits `language` down the tree ([accessibility_impl.rs:198-207](../../crates/teksilo-core/src/widget_tree/accessibility_impl.rs)). Gated on `locale_signal` being `Some`, which defaults to `None` — an app not using `teksilo-i18n` emits no language at all and screen readers fall back to a default voice. Until `896d05c6` the OS-locale partial match was dead code, so the tag was wrong for every partial-match user |
| 3.1.2 Language of Parts | AA | framework | ❌ | **Previously absent.** `set_language` has exactly one occurrence workspace-wide and it is the root node. `TextRunAttributes` has no language field, so a mixed-language document cannot be marked. Same root cause as EN 11.5.2.9 and §5.9 |
| 3.2.1 On Focus | A | framework | ✅ | G14's debug-only warning for `open_window`/`focus_window` inside `on_focus`. Correctly self-scoped; does not cover other context-change side effects |
| 3.2.2 On Input | A | author | ✅ | No stock widget triggers a context change purely on value change without explicit activation |
| 3.2.3 Consistent Navigation | AA | author | ➖ | **Previously absent.** Set-of-screens criterion, author-scope like 2.4.5. Framework enablers exist (one `MenuModel` drives both the in-window and native menu bars) but do not enforce it |
| 3.2.4 Consistent Identification | AA | author | ➖ | **Previously absent.** Same footing as 3.2.3 |
| 3.3.1 Error Identification | A | framework-enabled | ✅ | G5: `described_by` wiring across all validated stock inputs, heard as the field's description the tree writes from it. Before 2026-09-24 only the strip's live announcement reached a reader, and nothing on returning to the field |
| 3.3.2 Labels or Instructions | A | framework-enabled | ✅ | G8, G9. Plus the tooltip description-owner fix (`1b253c77`), without which a hint sat on an unnamed box beside the control it described, for roughly two dozen widgets |
| 3.3.3 Error Suggestion | AA | framework-enabled | ✅ | **Previously absent.** `ValidationStrip` announces `Invalid` at `Live::Assertive` and `Corrected` at `Live::Polite` under `Role::Status` ([validation_strip.rs:4-15, :154-163](../../crates/teksilo-widgets-text/src/primitives/validation_strip.rs)); `InputDialog` adds live validation. Suggestion *text* is author-supplied |
| 3.3.4 Error Prevention | AA | framework-enabled | ✅ | **Previously absent.** `WindowConfig::on_close_requested` → `CloseResponse::Veto` plus `MessageBox`/`Dialog` give the confirm-before-destructive pattern. Which actions are guarded is author-scope |
| 4.1.1 Parsing | A | — | ➖ | No markup surface; removed outright in WCAG 2.2 |
| 4.1.2 Name, Role, Value | A | framework | 🟡 | G1, G15, G17, and — since the previous revision — the fixes listed in §7 that made the declared semantics actually executable. Every post-audit widget family was spot-checked and declares role, name and value: Terminal, WebView, DockingLayout, GridView, SegmentedControl, ColumnFlow, Splitter, CodeEditor/LogView, Toast. The one exception, `CommandPalette` — a bare unnamed `Role::Dialog` over a `ListView` with no `SelectionModel` and no `active_descendant`, so its arrow-key highlight was announced to nobody — **is fixed** (§5.4): the dialog is named, rows report their selection, and `active_descendant` is published on the focusable text node (the only one AT follows), with regression tests against the real AccessKit tree. Its match count is the dialog's description, which no adapter announces as it changes: the dialog's politeness speaks its name as it opens, and a description is read on reaching the node, so the count is not heard while typing. `LogView` is partial by design (windowed tree, §5.5). Note: change notification is delegated to `accesskit_winit::Adapter::update_if_active` ([window.rs:415](../../crates/teksilo-platform/src/window.rs)) — the previously cited `Tree::update_and_process_changes` does not exist in this workspace |
| 4.1.3 Status Messages | AA | framework | ✅ | G4 (ProgressBar), whose politeness speaks its label and not its advance (see G4). Now joined by `Toast`'s severity×priority mapping — `Role::Alert` for Error and high-priority Warning, `Role::Status` otherwise, with a matching `Live` ([toast/surface.rs:117-135, :368-385](../../crates/teksilo-widgets-dialogs/src/toast/surface.rs)); what is announced is the toast's name, its title, while its body is its description, read on reaching the toast, and `live_atomic` reaches only the Windows adapter's ARIA properties — and by the Terminal's `Role::Status` announcer, which names its node with each completed line. `StatusBar`, `LogView` and `NotificationLog` opt in or deliberately opt out, consistently |

### 3.4 WCAG 2.2 delta — forward look

EN 301 549 v3.2.1 is WCAG 2.1-based; the v4 draft moves to WCAG 2.2. The previous
revision silently scored four 2.2 criteria inside a matrix declared as 2.1, and
mislabelled 2.4.13 as Level AA when it is AAA. They are separated here.

| Criterion | Lvl | Status | Note |
|---|---|---|---|
| 2.4.11 Focus Not Obscured (Min) | AA | 🟡 | A framework-level focus-*reveal* engine does exist — `scroll_focused_into_view` runs on every focus change ([focus_impl.rs:110-133](../../crates/teksilo-core/src/widget_tree/focus_impl.rs)), backed by `scroll_rect_into_view` and the public `EventContext::ensure_visible*` family. The previous revision's claim that "`ensure_visible` exists only per-widget" was wrong. But that engine walks `clips_children` scroll ancestors only — it solves *scrolled out of view*, never *covered by content*. Overlays now self-dismiss when focus leaves them (`4152a4c2`), which narrows the exposure. **Zero rect-intersection tests exist** between a focused node and any sticky, pinned, docked or floating rect. Exposure surfaces: corner-anchored toasts, GridView sticky headers, TableView pinned columns, docking side panels |
| 2.4.12 Focus Not Obscured (Enhanced) | AAA | ❌ | Follows from the above |
| 2.4.13 Focus Appearance | AAA | ✅ | 2.0 dp stroke at ≥3:1 (G3). **Level corrected from AA** |
| 2.5.7 Dragging Movements | AA | 🟡 | G6 (scene Alt+Arrow nudge), plus two further alternatives since: Splitter keyboard resize, and the scene magnetism keyboard connect flow ([magnetism.rs:172-240](../../crates/teksilo-scene/src/view/magnetism.rs)). GridView's Alt+Arrow reorder is a validated same-view drop. **Docking drag-to-dock is the gap:** its only non-drag route is a context menu. That menu is now keyboard-reachable on a focused rail item (§5.8), but the `split_into_tab`/`stack_into_tab` drop zones still have no menu equivalent |
| 2.5.8 Target Size (Minimum) | AA | 🟡 | The floor is **24 dp at every density and never scaled** (`InputTokens::min_target_conformance`), and it is now enforced two ways rather than asserted nowhere: `dp(.., TargetRole::Target, ..)` clamps upward to it, asserted by `a_target_never_lands_below_the_conformance_floor` in [density.rs](../../crates/teksilo-core/src/styles/density.rs) at all three densities; and [target_audit.rs](../../crates/teksilo-core/src/accessibility/target_audit.rs) measures each target's *reachable* extent: painted size plus whatever `hit_outset`, `target_regions`, `partition_targets` and the miss-only slop pass actually deliver, with named-fixture gates at all three densities, the stock catalog's in [teksilo-target-conformance/tests/conformance.rs](../../crates/teksilo-target-conformance/tests/conformance.rs) and two more in `teksilo-charts` and `teksilo-scene`. **The preset limit this row used to carry is closed:** the widget gate sweeps **all five shipped presets** (Int UI, macOS, Fluent, Material 3, KDE's Breeze), one family representative each. That sweep found 64 failures no Int UI gate could see, of which three were preset defects and are **fixed**: Fluent's list selection pill owned every press in a row, so a checkbox in a Fluent list could not be ticked by a mouse; the macOS icon button and switch sat under the floor at every density and now carry a conformance box around unchanged Apple chrome. **Three limits keep this 🟡 and not ✅.** (i) Coverage is whatever the three fixture lists name, and **four crates that own pointer targets have no list at all** (`teksilo-inspector`, `teksilo-terminal`, `teksilo-preview-ui`, `teksilo-webview`); §3.7 gives each one's feasibility. Charts and scene sweep Int UI alone, each for a written reason. (ii) **Fourteen** allow-listed findings remain, each carrying a written justification, a **pinned** measurement (the geometry *is* the matcher, so a figure cannot drift from what the gate excuses), an explicit theme axis, and an owner wherever there is a decision left to take: thirteen of the fourteen name one. **Six** rest on a 2.5.8 exception rather than on geometry: the `SpinBox` step buttons (18 × 13 dp), the `ColorPicker` swatch (22 × 22 dp), the `TreeTableView` chevron (12 × 12 dp, whose row expands and collapses on ArrowLeft / ArrowRight) and the window frame's diagonal corner grips (6 × 6 dp) under *Equivalent*, `Link` (text-height, 17 dp) under *Inline*, and the part of a table's scroll-bar track below the thumb (11.5 dp tall under macOS and 16.9 under KDE, where the content barely overflows, which dragging the thumb, the wheel and PageDown also reach) under *Equivalent*, five of those six still name an owner for the geometry, because an exception discharges the criterion without making the shape good. **Eight** are real shortfalls escalated rather than excused: a `SearchField`'s clear slot keeps its press and its pointer cursor while the query is empty and reaches 22 × 24 there; the tree chevron's `hit_outset` is inert because `StandardTreeItem` wraps it in a `FixedSize` its own size, so it reaches 16 dp in a `TreeView` at every density where the same chevron unwrapped reaches 24; at Touch a dock's tab strip is unreachable at its centre line because `DockResizeHandle`'s hit outset covers it: the outset inflates the 6 dp divider across its thickness to the density's **`target_size`** (24 dp at Compact, 44 at Touch: the AAA/HIG figure, *not* `grab_size`, which is 16 dp at Touch), which `grab_outset` in [docking/resize_handle.rs](../../crates/teksilo-widgets-containers/src/docking/resize_handle.rs) computes; a window's top resize ring swallows the top band of its own content at Touch, reported under Material 3 and present under all five; a Material 3 calendar's header title is 11.2 dp wide between four 48 dp nav arrows; a menu row comes out under the `item_height` its own recipe asked for; and the table header's resize grip and filter glyph reach exactly their own paint. The split is a field on each entry rather than a sentence here, and `the_allow_lists_roster_is_what_it_says_it_is` asserts both counts; the paragraph they replaced carried four numbers and every one was wrong. The header grip and the filter glyph were invisible until P40's mutation round, because the `table_view` fixture built its columns from the defaults and a `HeaderCell` reports **no** regions unless a column is filterable: a column's resize grip is a reported `Grab` reaching exactly its own paint, and the paint is itself only half the divider band, which straddles the boundary with `resize_grip` inside each of the two cells; and a filterable column's filter glyph reaches exactly its paint, the header cell around it owning every near miss at distance zero. Neither is excused by an exception: [drag-operation-census.md](drag-operation-census.md) row 7 rates column resize *Partial*: `Increment`/`Decrement` assistive actions and **no keyboard route at all**, the header cell being `.focusable(false)`, and there is no larger equivalent control for opening a filter. Both wait on that row's own remediation, a focusable header row with a roving tab index. The dock one is still the first to read: it is not a size failure at all but a gap in A10's outset-versus-target precedence, and it costs half a 38 dp tab strip at every dock side. (iii) Reaching the floor for a mouse is a *paint* question, and every hit-widening mechanism is 0 dp for a precise pointer on purpose, so a preset that paints under 24 dp fails for a mouse user unless 2.5.8's *Spacing* exception carries it |
| 3.2.6 Consistent Help | A | ➖ | Author-scope |
| 3.3.7 Redundant Entry | A | author | ➖ | Framework hooks exist (`Wizard`/`Stepper` for multi-step processes; `MruList`/`SettingsStore` for re-entry avoidance) but the criterion is satisfied at application level |
| 3.3.8 Accessible Authentication (Min) | AA | ✅ | **`PasswordField` gets the asymmetry right, which is worth stating explicitly.** `copy_allowed()` is consulted at exactly two sites — `clipboard_copy` and `clipboard_cut` ([keyboard.rs:445, :460](../../crates/teksilo-widgets-text/src/primitives/text_input_field/keyboard.rs)). `clipboard_paste` has no such guard, and the context-menu Paste row is the only one of the four built without an `.enabled(..)` clause. So a password manager's paste into a masked field works, while plaintext cannot be copied out. The reveal toggle is an additional transcription aid |
| 3.3.9 Accessible Authentication (Enh.) | AAA | ✅ | Follows from 3.3.8 — no cognitive function test is imposed |

### 3.5 EN 301 549 v3.2.1 — Chapter 5, generic requirements

Absent from the previous revision, whose scope statement named only §9 and §11.
Chapter 5 applies to all ICT including software and is not subsumed by either.

| Clause | Topic | Status | Note |
|---|---|---|---|
| 5.1 | Closed functionality | ➖ | Open functionality — AT attaches through `accesskit_winit` on all three desktop platforms |
| 5.2 | Activation of accessibility features | ✅ | `AccessibilityPreferences::query()` reads OS high-contrast, reduced-motion and text-scale; the framework never suppresses a platform accessibility feature |
| 5.3 | Biometrics | ➖ | No biometric input path |
| 5.4 | Preservation of accessibility info during conversion | ❔ | **Unassessed, with a concrete probe available.** `RichTextEditor`'s clipboard path serialises to `text/html` and parses back. `ea290adb` established that inline images carry `alt` through the model to the AT walk; whether that `alt` survives the HTML round-trip is exactly the 5.4 question, and the serializer lives in the external `text-document` crate |
| 5.5 / 5.6 | Operable parts / locking controls | ➖ | Hardware-scoped |
| 5.7 | Key repeat | ✅ | Delegated to the OS — no repeat or debounce logic in the platform event translation. **Caveat:** `StepButton` implements its own pointer hold-to-repeat with four hardcoded constants (400 ms delay, 120 ms start interval accelerating ×0.88 to a 45 ms floor ≈ 22 Hz), not adjustable, not disableable, and not consulting any preference ([step_button.rs:43-52](../../crates/teksilo-widgets-fields/src/spin_box/step_button.rs)). Not a strict 5.7 failure — 5.7 is scoped to key repeat, and SpinBox always offers typed entry and arrow keys — but the same hazard class |
| 5.8 | Double-strike key acceptance | ✅ | Delegated to the OS |
| 5.9 | Simultaneous user actions | ✅ | Every modifier-dependent selection has a single-action alternative — bare `Space` toggles selection in ListView, GridView and TableView alongside Ctrl+Space and Shift+click |

### 3.6 EN 301 549 v3.2.1 — Chapter 11, software

| Clause | Topic | Status | Note |
|---|---|---|---|
| 11.5.2.5 | Relationships | ✅ | `described_by`, `labelled_by`, `controls`, and, new since, `details` for the ARIA annotations pattern ([accessibility.rs:323, :331](../../crates/teksilo-core/src/accessibility.rs)). No adapter exports `described_by`; it reaches a reader as the description the tree writes from it |
| 11.5.2.9 | Text attributes | 🟡 | Bold/italic/underline/strikethrough reach AT (G7); `font_weight` added since. **Colour and per-run language do not:** `set_foreground_color` and `set_background_color` have zero occurrences workspace-wide, and `accessibility.rs:189-203` documents the omission explicitly, hardcoding decorations to opaque black. Now applies to three text stacks, not one — `CodeEditor` exposes syntax-highlighted runs whose colours AT cannot see |
| — | Rows, columns, headers | ✅ | `Role::Table`/`TreeGrid`/`Grid` with per-cell position. Cell navigation was *not* AT-followable until `15837b69`/`79b916f3` added `active_descendant` for the keyboard-focused cell; column reorder also silently relabelled focused cells onto whatever column took the old position |
| — | List of available actions | 🟡 | Advertisement is now derived for context menus ([accessibility_impl.rs:754-790](../../crates/teksilo-core/src/widget_tree/accessibility_impl.rs)) and for list/tree rows. `LogView` advertises no scroll actions despite having a windowed tree (§5.5) |
| — | Execution of available actions | ✅ | *As of the July–August fixes, not before.* See §7 — this is the subclause the previous revision had no row for, and the one that was framework-wide broken while it scored 4.1.2 ✅ |
| 11.5.2.14 / .16 / .17 | Change notification | ✅ | Delegated to `accesskit_winit::Adapter::update_if_active` ([window.rs:415](../../crates/teksilo-platform/src/window.rs)); G1 and G15 ensure the tree it diffs is current |
| 11.5.2.15 | State exposed to AT | 🟡 | Core reactive state is correct. Two residuals: `WidgetBuilder::access_disabled` takes a plain `bool`, not `impl Into<Prop<bool>>`, unlike every sibling override ([widget_builder.rs:1170, :1771](../../crates/teksilo-core/src/widget_builder.rs)); and until `ee3d406f`/`4769528f` the *visual* half was broken framework-wide — nine form fields and every ancestor-disabled widget rendered pixel-identical to enabled while correctly reporting `disabled` to AT |
| 11.5.2.x | AT platform-API binding | ✅ | Real `accesskit_winit` bridges on AT-SPI, NSAccessibility and UIA. `accesskit_winit` 0.34.0, `accesskit` 0.25.0 |
| 11.6.2 | Accessible end-user documentation | ➖ | Applies to shipped products, not the toolkit |
| 11.7(a) | Contrast preference | ✅ | Applied at both main and overlay paint passes. `for_high_contrast()` lifts the active palette's own accent, ring, secondary text and both selection fills (focused and unfocused) to 7:1 text and 4.5:1 rings, and each preset crate measures its pairs (§5.6) |
| 11.7(b) | Reduced motion preference | 🟡 | G16, and the unified `AccessibilityPreferences` pipeline. **The terminal visual bell is a motion path this pipeline does not reach** (2.3.1) |
| 11.7(c) | Text scaling preference | ✅ | Applied at launch and on every focus-triggered refresh |
| 11.7 | Re-query granularity | 🟡 | Focus-transition-triggered, not an OS push subscription — a deliberate zero-idle-cost choice. A user toggling "increase contrast" while the app holds focus continuously sees no change until a focus transition |

---

### 3.7 What the target-conformance gate covers — and what a green gate does not say

The SC 2.5.8 row above rests on three fixture-driven gates — the stock widget
catalog's, in `crates/teksilo-target-conformance/tests/conformance.rs`, plus
`tests/it/target_conformance.rs` in `teksilo-charts` and `tests/it/target_conformance.rs` in
`teksilo-scene` — and a
reader is entitled to know the shape of their coverage rather than infer it from
the word "gate". **Three fixture lists exist**, one per gate. A green gate says
*those three lists' fixtures conform at all three densities, except the written
allow-list entries*. It does not say "the framework conforms".

**Where the widget list lives, and what that costs.** It names only
teksilo-widgets' public API and was an integration test of that crate until the
gate needed it under more than one theme — a preset crate sits *above*
teksilo-widgets in the crate graph, so no test binary inside teksilo-widgets can
install one. The list, the allow-list and all five preset gates therefore live in
`crates/teksilo-target-conformance`, which is `publish = false` and dev-depends
on the four preset crates; **no published manifest changed.** The cost is that `cargo
test -p teksilo-widgets` no longer catches an undersized control — `cargo test
--workspace` does, and there is deliberately **no stub** left in
`teksilo-widgets/tests/` to stand in for the gate, because a test that passes by
containing nothing is worse than an absent one.

**Four crates the touch programme changed own pointer targets and have no fixture
list at all.** Each is feasible or not for a stated reason, so this is a backlog
rather than an omission:

| Crate | What it owns | A fixture list is… |
| --- | --- | --- |
| `teksilo-inspector` | The F12 debug panel: tab strip, tree rows, a picker, a resize strip. Its tabs route through `dp(.., Target, ..)` and its shell already uses a `TouchTarget`, so it has density-routed targets today. P35 also *deleted* a `hit_outset` here after measuring that the slop pass was what delivered the press. | **Feasible, and the largest gap.** The crate is an ordinary lib that depends on teksilo-widgets and builds a real tree; nothing structural is in the way. It is debug-only (`cfg(debug_assertions)`), which is an argument about priority, not about measurability. |
| `teksilo-terminal` | A context menu whose rows are floored with `dp(ROW_MIN_HEIGHT, Target, ..)`, and touch selection handles with a `hit_size: dp(HANDLE_HIT_SIZE, Target, ..)` distinct from their painted diameter. | **Feasible.** `MemoryEngine` already exists for headless tests and the crate has a `tests/it/touch.rs`. The handles are the interesting subject: a painted-versus-hit split is exactly what the walker was built to catch. |
| `teksilo-preview-ui` | The previewer's navigator, whose row is **§0 row 1** of `docs/density-inventory.md` — one of the three Compact-visible exceptions the whole density treatment defers to. | **Feasible** (one fixture over the navigator), and the only place that particular exception could ever be measured. |
| `teksilo-webview` | One `WebView` node. It declares neither hit hook and routes no dimension through `dp`; the page's own targets are the page's, and the widget is a native subview the walker cannot see into. | **Not worth a list**, and this is the reason rather than an excuse: a fixture would measure one large rectangle and assert that it clears the floor. Stated here so the crate's absence is a decision. |

**The preset axis, which used to be a boundary and is now covered.** The widget
list sweeps **all five shipped presets** (Int UI, macOS, Fluent, Material 3 and KDE's Breeze)
at all three densities, one family representative each (light and dark are
geometrically identical in every one of them, which the gate asserts rather than
assumes). Charts and scene sweep Int UI alone, and that is a decision with a
reason at each: a chart carries no preset chrome at all, and a scene's
heavyweight tier is whatever widget the app puts in it, measured by the widget
list under all five.

**What the preset sweep cost when it was first run: 64 failures no Int UI gate
could see.** Three were preset defects and are fixed — the Fluent selection pill
owned every press in a list row, so a checkbox in a Fluent list could not be
ticked *by a mouse*; the macOS icon button and switch sat 2 dp under the floor at
every density with no mechanism to make it up. Two more are new written entries
with owners: a window's top resize ring swallows the top band of its own content
at Touch, and a Material 3 calendar's header title is 11.2 dp wide between four
48 dp nav arrows. A green four-preset gate is a much stronger statement than a
green Int UI one, and the difference is exactly those five findings.

One further boundary, already named above and repeated here so it sits with the
others: every hit-widening mechanism is 0 dp for a **precise** pointer by design
(limit (iii)), so a sub-24 dp paint fails for a mouse user unless 2.5.8's
*Spacing* exception carries it.

**The Int UI Compact census moved, and it is not the invariant breaking.** The
programme's invariant is that *Compact layout* does not move: no shipped control
changes size at the densest rung without a `docs/density-inventory.md` §0 entry.
Nothing in this package moved one. What moved is the **audit's own measurement**
of Int UI at Compact, by three rows, and the honest statement is that the
invariant is re-scoped rather than broken — it was always about geometry and
never about the census, and this is the first package where the two came apart.
The cause is `PROBE_EPSILON`, the slack the walker allows for its own bisection
error, widened from 0.05 dp to three refinement quanta (0.094). The old figure
was 1.6 quanta, under the two-quanta worst case an *extent* carries, so the
shadow test — which reads "the reach is materially under the paint" as "another
target is on top of this one" — mis-filed rows that were short only by the probe.
A row filed that way carries **no verdict at all**, so the old figure was
silencing findings rather than forgiving them. Seven rows across the widget list
come back: four Fluent Touch tree chevrons (reach 15.9375 against 16 dp of
paint), and three **Int UI Compact** menu rows (21.75 against 21.8), the ones a
reader of this section would otherwise not expect to see move. Each is covered by
the allow-list entry that already named that geometry, with the epsilon recorded
at the pin. Measured both ways: 474 rows at 0.05, 481 at the current value, and
identical at two quanta and three.

**The sharpest consequence, measured.** Of the **three** Compact-visible `MinSize`
exceptions `docs/density-inventory.md` §0 now enumerates, the gate can reach
**none**: the previewer's navigator row is in a crate with no list; the macOS
control height is now behind a preset the list *does* install, but the row §0
names is the one `mount.rs` holds to `bezel.max(24.0)` rather than a fixture
subject; and the code editor's
completion row only exists while the popup is open, which the `code_editor`
fixture does not do (it builds `CodeEditor::new(document).gutter(true)` and
nothing else). The exceptions are each asserted somewhere — `mount.rs` holds the
macOS one to `bezel.max(24.0)` — but not by the gate that reads §0 as its
enumeration. A fourth §0 row was removed by P40 after measurement: see
`docs/density-inventory.md`'s "Corrections P40" table.

---

## 4. Regime notes

These are notes on *scope*, not verdicts. No conformance position is asserted.

**EAA / EN 301 549 v3.2.1.** The widest of the three regimes: §5 + §9 (all of WCAG 2.1
A/AA) + §11. Consequently it carries every open item in §5 below. The required
artifact is an ACR in the EN 301 549 ITI template, prepared by whoever ships the
product — never by the toolkit. The v4 draft moves §9/§11 to WCAG 2.2, which is why
§3.4 exists.

**US Section 508 (Revised).** References WCAG **2.0** A/AA plus the Chapter 3
functional performance criteria. Most open items here (1.4.10, 1.4.11, 1.4.12, 1.3.5,
2.5.x) are 2.1-or-later and sit outside its literal scope. The 2.0 AA criteria that do
bind — 1.4.3 and 4.1.2 — are in the state described above. 4.1.2's CommandPalette
exception has since been closed (§5.4), leaving 1.4.3's Material 3 gap as the in-scope
item.

**RGAA 4.1 (France).** Same criteria set as EAA, but audited through RGAA's 106 test
criteria and conducted manually with real screen readers. That methodology is
precisely the one that catches the defect class §7 describes — correct static markup
that is functionally inert — and precisely the one this document cannot substitute
for. A live manual audit is mandatory regardless of anything written here.

---

## 5. Open findings

Ranked by severity. Each is tagged with who can act on it.

### 5.1 `Terminal` was an unconditional keyboard trap — WCAG 2.1.2 (A) · framework · **FIXED**

**As found.** `Terminal` set `keyboard_capture(true)` and returned
`EventResponse::Handled` from every `KeyDown` arm, including the `read_only` early
return. Tab was encoded to `\t` and Shift+Tab to CSI Z; core only falls back to
`cycle_focus` when the focused widget did not handle the key. No escape chord existed
anywhere in the crate.

**How it was fixed.** The recommendation was to treat `keyboard_capture(bool)` itself
as the hazard rather than Terminal, and that is what was done — the escape is a
property of the primitive, not a promise each capture-surface author has to remember
to keep:

- **The dispatcher reserves `Ctrl+Tab` / `Ctrl+Shift+Tab`.** In
  [`dispatch_event_impl`](../../crates/teksilo-core/src/widget_tree/pointer_router.rs),
  the `Key::Tab` branch cycles focus *before* dispatching to a focused
  `keyboard_capture` node, so the chord never reaches the widget and no capture
  surface — present or future — can swallow it however greedily its `on_key`
  behaves. Literal `ctrl()`, not the platform accelerator: ⌘⇥ is the macOS
  application switcher and never arrives.
- **The misleading doc sentence was corrected.** Both
  [`WidgetBuilder::keyboard_capture`](../../crates/teksilo-core/src/widget_builder.rs)
  and [`WidgetNode::keyboard_capture`](../../crates/teksilo-core/src/arena.rs) now state
  the escape contract explicitly and say plainly that Escape is **not** reserved —
  overlay back-navigation runs ahead of the capture check only while an overlay is
  actually open.
- **Terminal declines the chord itself** as well, so the widget is correct in
  isolation (a direct `keyboard_handler` call, a host that dispatches keys itself)
  rather than relying on its caller.
- **The read-only path no longer consumes everything.** A read-only terminal has no
  child to receive a keystroke, so returning `Handled` trapped focus for no benefit;
  it now returns `Ignored` and plain Tab cycles out of it normally.
- **The chord is announced.** `build_terminal_a11y` sets
  `keyboard_shortcut = "Ctrl+Tab"` on the `Role::Terminal` node, because a
  screen-reader user has no other way to discover that Tab here will not do what it
  does everywhere else in the app.

**Tests.** `ctrl_tab_always_escapes_a_keyboard_capture_surface` (teksilo-core) drives
the framework contract against a deliberately greedy capture widget — plain Tab is
consumed and focus stays, Ctrl+Tab and Ctrl+Shift+Tab move focus and never reach the
widget. `ctrl_tab_is_not_written_to_the_child` and
`a_read_only_terminal_declines_keys_it_cannot_use` (teksilo-terminal) pin the
widget-side behaviour against the `MemoryEngine`.

**The `CodeEditor`, fixed later.** Its Tab-indent arm had no counterpart of
`RichTextEditor`'s `tab_escape` guard, and it is not a `keyboard_capture` surface, so
the dispatcher reservation did not cover it: Ctrl+Tab indented and Ctrl+Shift+Tab
dedented. It now leaves both chords to focus traversal
([keyboard.rs](../../crates/teksilo-widgets-editors/src/code_editor/keyboard.rs)), and its text
node's description names them, in the user's language
([a11y.rs](../../crates/teksilo-widgets-editors/src/code_editor/a11y.rs)). Tests:
`ctrl_tab_leaves_the_editor_and_writes_nothing` and its neighbours in
`code_editor/tests.rs`.

**Not fixed.** The terminal's visual bell (§5.12) is untouched.

### 5.2 Chart series were distinguished by colour alone — WCAG 1.4.1 (A) · framework · **FIXED**

**As found.** `ChartSeries<T>` was `{name, color, visible, points}` with no
dash-pattern, marker-shape or fill-pattern field, and `LineChart` stroked every series
at the same width. The legend mapped series to plot by swatch.
`ChartPalette::color_for` wraps modulo the palette length, so a tenth series repeated
the second's colour exactly. The Okabe–Ito default palette is a genuine CVD-safe
choice, but it addresses whether the colours are *distinguishable* — not the
requirement that colour not be the *only* visual means of conveying information.

**How it was fixed.** The recommended channel was added, in the data layer so it is
part of a series' identity rather than a per-chart decoration:

- **[`SeriesPattern`](../../crates/teksilo-data/src/series_pattern.rs)** (teksilo-data)
  is one value driving all three renderings a chart needs — a **dash** on a line, a
  **marker shape** at a point, a **hatch** on a filled region — so a series looks like
  itself whether drawn as a line, a bar, a slice, or a legend swatch. `ChartSeries`
  gained `pattern: Option<SeriesPattern>`; `ChartModel` gained
  `set_series_pattern` / `clear_series_pattern` and a `SeriesPatternChanged` change
  bumping `style_version` (paint-only, alongside `SeriesColorChanged`).
- **The channel exists with no application code.** A series with no explicit pattern
  takes the one its position implies. Six patterns against the theme palette's eight
  colours also fixes the wrap complaint: the pair `(colour, pattern)` first repeats at
  the 24th series, where colour alone repeated at the 9th.
- **[`PatternPolicy`](../../crates/teksilo-charts/src/pattern.rs)** decides when a chart
  draws it. `Auto` — the default — draws it exactly when colour is doing
  identification work: from the second **plotted** series onwards for `BarChart`
  (so `BarGrouping::Single`, which draws one series however many the model holds,
  stays plain) and `LineChart`; for `PieChart`, when a legend is shown and there is
  more than one slice, because a pie's colour-to-category mapping lives in its legend.
  A single-series chart is left plain — there is nothing to disambiguate, and hatching
  it would be decoration carrying no information. `Never` is named plainly so it reads
  as the accessibility regression it is at the call site.
- **Legend swatches sample what the plot draws**, so the legend does not hand the
  reader a second mapping to learn: a hatched chip for bars, a dashed line sample with
  the marker at its centre for lines, a chip stamped with the marker glyph for pie
  slices.
- **A wedge is not a rectangle** and the canvas clips to rectangles only, so pie
  slices carry a centroid marker glyph rather than a hatch — in a tone derived from
  the slice's own fill, so it contrasts against any palette. Hatch colour is derived
  the same way rather than themed: a fixed token would be either light or dark and
  would vanish against half of any palette.

**Tests.** `series_pattern` (teksilo-data) pins that the first six series get six
distinct patterns, that the pattern cycle does not share a period with the palette,
and that each pattern carries all three renderings distinctly. `pattern` and the three
chart modules (teksilo-charts) drive the rendered frame: a second series brings hatch
strokes / a distinct dash a single-series chart does not draw, a pie's legend brings
centroid markers, `Never` drops the channel in all three, and a pinned pattern
survives its series' position.

**Not fixed, and stated plainly.** The hatch and marker are *visual* channels only —
nothing here changes what a chart tells assistive technology, which remains the
per-datum `Role::GraphicsObject` nodes described under 1.1.1. Contrast of the derived
hatch tone against arbitrary palettes was reasoned from luminance, **not measured**.
Chart tooltips still bypass the tooltip pipeline (1.4.13).

### 5.3 Colour-only selection: TableView/TreeTableView — WCAG 1.4.1 / 1.4.11 · framework

`RecipeTableStyle::make_row_background`
([recipe_table_style.rs:182-233](../../crates/teksilo-widgets-collections/src/styles/recipe_table_style.rs))
still ends in a single `RectWidget::new().background(ColorProp::DynamicSurfaceRole(role))`
with no border call. It gained window-active/view-focus awareness since (`Selected` vs
`SelectedInactive`), which changes the code but not the finding.

**A correction to the previous revision's recommendation:** the stock views also paint
the band directly via `canvas.fill_rect` at
[table_view.rs:2465-2491](../../crates/teksilo-widgets-collections/src/table_view.rs), so a fix must
touch **both** the recipe style and the widget's own paint path — porting
`border_color(BorderRole::Focused).border_width(selection_edge_width)` from
`recipe_standard_item_style.rs:133-166` into `make_row_background` alone is not enough.

`CommandPalette` was a second site with the same shape; it is fixed (§5.4). This one
is not.

### 5.4 `CommandPalette` was inert to assistive technology — WCAG 4.1.2 (A) · framework · **FIXED**

**As found.** Four defects in one widget: the root emitted a bare, unnamed
`Role::Dialog` with no combobox/listbox relationship and no `active_descendant`; the
inner `ListView` was constructed with no `SelectionModel`, so every row reported
`set_selected(false)`; the highlight was a colour-only background; and arrow keys moved
`state.selected` while focus stayed in the `SearchField`, with nothing published to AT.
Its test module contained no accessibility assertions. A fresh instance of exactly the
defect class §7 describes, shipped after the remediation that was supposed to close it.

**How it was fixed.** All four, plus the plumbing the fourth turned out to need:

- **The dialog is named** (`command-palette-title`, en + fr) and carries
  `set_modal()` plus a description giving the match count — the one fact a sighted
  reader takes off the list at a glance and a screen-reader user otherwise had to
  arrow through the whole list to learn. The dialog is also `Live::Polite`, but
  every adapter announces a live node's *name*, never its description, so the
  politeness speaks the palette's title as it opens and the count is read only on
  reaching the dialog: it is not heard while typing (an open item, not a fix).
- **The `ListView` has a `SelectionModel`** kept in lockstep with `state.selected`
  through a single `set_selected` helper, so each row's `Role::ListItem` reports its
  selection truthfully. The two must not drift: a palette that announces one row and
  runs another is worse than one that announces nothing.
- **`active_descendant` lands on the node that actually holds focus.** This is the
  part the original recommendation understates. Focus in a palette is in the *text
  field*, and AT follows the focused node's active descendant — publishing it on the
  composite ancestor, which is what `SearchField` already did for its own suggestion
  popup, is not the same thing. Three small additions make the correct placement
  reachable: `TextInputField::active_descendant` / `controls` (bound at
  `AccessibilityOnly`, so moving the highlight re-walks AT without a rebuild),
  forwarded verbatim by `TextInput`, and exposed as `SearchField::drives_listbox` for
  a listbox the *host* owns. `ListView::realized_row_ids` publishes the live
  `(model index → row node)` map the palette resolves the highlight against —
  the `GridView::tile_map` pattern, and reusable by any type-ahead picker.
- **The highlight carries a second channel** — a 3 dp leading bar beside the
  background tint, which survives a forced-colours setting where a tint does not.

**Tests.** Four new accessibility tests in the palette's own module, asserting against
the real published AccessKit tree (`AccessibilityInfo` carries neither `description`
nor `active_descendant`): the dialog is named and its match count tracks the query;
the highlighted row reports itself selected and the previous one stops; moving the
highlight moves the announced active descendant **and** that relation sits on the
focusable `Role::TextInput` node, not on a composite ancestor; and an empty result set
publishes no stale id naming a destroyed widget.

**Not fixed.** Clicking a palette row still does not run its command (the list has no
`on_activate`) — a usability gap, not one of the four defects. `SearchField`'s *own*
suggestion popup still publishes its `active_descendant` on the `SearchField` node
rather than the inner field; the mechanism to fix that now exists, but the call site
was left alone.

### 5.5 Content reachable on screen but not through AT — 4.1.2 / 1.3.1 · framework

Three surfaces hide content from AT that is visually present or reachable, and they
solve it to three different standards:

- **`SegmentedControl`** — correct. Overflowed segments become real `Role::MenuItemRadio`
  rows behind a `HasPopup::Menu` chevron. This is the house pattern.
- **`LogView`** — partial and defensible. The AT walk covers only the visible window
  ([a11y.rs](../../crates/teksilo-widgets-editors/src/code_editor/a11y.rs)); the alternative is a
  128k-node tree per walk. Keyboard scrolling moves the window and re-walks, so it is
  not a 1.3.1 failure — but AT-action-driven traversal stops at the window edge, because
  `ScrollUp`/`ScrollDown` are not advertised. **Recommendation:** advertise and service
  them, as Terminal does. The global "line 41002 of 128449" ordinal is gone with the
  Paragraph nodes that carried it (see §5.8b); line position now comes from line
  navigation.
- **`CommandPalette`** — solved. See §5.4.

### 5.6 High contrast overwrote the active preset's palette: EN 11.7(a) · framework · **FIXED**

**As found.** `ColorTokens::for_high_contrast()`
([theme.rs:230-259](../../crates/teksilo-tokens/src/theme.rs)) branches only on
`surface_main` luminance and substitutes literal IntUI hexes (`#4FCCE0`, `#0A7B8B`, …)
for the accent family, focus indicators and selection surface. The paint walker applies
it to whatever theme is active. So a macOS-Aqua or Fluent app whose user turns on the OS
high-contrast preference gets IntUI teal — discarding a hand-tuned, individually
WCAG-verified accent family in favour of values verified against a different token set.
No preset crate overrides it, and no test covers high-contrast contrast for those three.

**Recommendation:** make it a per-preset hook (a style slot or theme extension), or
derive the high-contrast values from the live tokens rather than hardcoding one preset's.

**Fixed.** Both halves of the recommendation exist now. A preset whose source palette
defines its own high-contrast colours registers a `PaintProjection` (KDE does). Every
other theme gets a `for_high_contrast()` that derives from the live tokens: it lifts
the theme's own accent family, focus indicators, secondary text and selection toward
black or white, keeping their hue, until text on the accent reaches 7:1, the ring 4.5:1
on the surfaces, the secondary text 7:1, and both selection fills (`surface_selected`,
and the `surface_selected_inactive` a row keeps in an unfocused view or an inactive
window) 1.5:1 off the content surface under primary text at 7:1. Measured before the fix: black text on macOS Aqua's accent
3.87:1, on Fluent light's 3.70:1, a ring 4.21:1 on Aqua's window; every dark preset
painted IntUI's teal. `tests/it/high_contrast.rs` in the macOS and Fluent crates and `tests/high_contrast.rs` in the Material 3 one
measures each pair for both appearances, active and inactive, and `prop_color.rs`
checks the rule over random accents.

### 5.7 `teksilo-theme-material3` has no contrast assertion of any kind — 1.4.3 / 1.4.11 · framework

Fluent ships 14 contrast assertions using an alpha-compositing-aware helper; macOS ships
roughly 43; IntUI is gated by `default_themes_meet_wcag_contrast_minimums`. Material 3
has none — its tests check appearance flags, hex values, typography sizes and elevation
ordering, never a ratio. Hand-measured, its baseline tokens pass today (on-accent text
6.44:1, secondary text 8.88:1, focus ring 6.12:1), but nothing holds them there.

There is also no cross-preset gate: a new preset can be added tomorrow with zero
contrast coverage and CI will not notice. The KDE preset, added since, carries its own:
every colour it lifts to a WCAG floor has a test that the lifted colour passes and a test
that the scheme's own colour fails, and a property test checks every declared text and
backdrop pair over random coherent schemes. That is the preset's discipline, not a gate.

**Recommendation:** port Fluent's `contrast_on` suite to Material 3, and consider a
shared contrast-conformance test helper the preset crates each invoke.

### 5.8 There was no keyboard route to any context menu · 2.1.1 (A) · framework · **FIXED**

**As found.** The `Key` enum had no `ContextMenu`/Menu-key variant, and
`Action::ShowContextMenu` was serviced only from an AT request or a secondary-button
press. Every `.context_menu(..)` factory in the framework was therefore pointer- or
AT-only. That mattered most where a context menu is the *only* non-drag route to a
command: docking's "Move to ▸", and any data-view row whose actions live on
hover-only buttons.

**How it was fixed.** The route is reserved in the dispatcher, so every widget that
already owns a `.context_menu(..)` gained one without opting in:

- **`Key::ContextMenu` is a first-class key**
  ([event.rs](../../crates/teksilo-core/src/event.rs)), carrying `VK_APPS` on Windows and
  `keysyms::Menu` on X11 and Wayland. macOS never produces it: its keyboards have no
  such key, and `winit-0.30.13`'s AppKit backend references the variant zero times.
- **Three chords, because no single one exists everywhere.** `is_context_menu_chord`
  ([pointer_router.rs](../../crates/teksilo-core/src/widget_tree/pointer_router.rs))
  accepts the dedicated key with no modifiers, Shift+F10 (the convention Windows, GTK
  and Qt all honour, and the one a PC keyboard without a Menu key can still reach), and
  Ctrl+Shift+M on macOS only, where F10 is a media key under the default function-key
  setting and may never arrive as F10 at all. Modifiers are matched exactly, so
  Ctrl+Shift+F10 stays a different gesture and reaches the application unchanged.
- **It sits below shortcut resolution, not in it.** A global `Shortcut` would fire while
  the user was typing in a modal, and an application that deliberately binds Shift+F10
  to something else still wins.
- **The menu opens where the thing it is about is.** A keyboard user has no pointer
  position, and the stale one would put the menu over an unrelated part of the window,
  so `open_context_menu_from_keyboard` anchors at the centre of the target's bounds and
  then walks the parent chain for a factory exactly as a secondary click does.
- **Data views retarget it.** `Widget::context_menu_key_target` lets a focused container
  name the row the menu is about; ListView, TreeView, TableView, TreeTableView and
  GridView all implement it, so the chord opens the *selected item's* menu rather than
  the frame's.

**Tests.** `the_context_menu_key_opens_the_focused_widget_menu` and
`a_near_miss_chord_is_not_a_context_menu_request` (teksilo-core) pin both halves: the
accepted chord set, and the near-miss modifier combinations that must pass through
untouched.

**Not fixed.** The chord is not advertised anywhere a screen-reader user would find it:
no node carries it as a `keyboard_shortcut`, unlike Terminal's Ctrl+Tab escape (§5.1).
Docking's `split_into_tab`/`stack_into_tab` drop zones still have no menu equivalent to
reach, keyboard route or not (§3.2).

### 5.8b Static text carried no text ranges, and no text carried geometry — EN 11.5.2.5 / 11.5.2.9 · framework · **FIXED**

**As found.** `TextWidget` — the building block behind every visible label —
emitted one `Role::Label` node with a string and nothing else. So
`accesskit_consumer::Node::supports_text_ranges()` was `false` for every label in the
framework: a reader could reach a paragraph and hear it as one chunk, but could not
review it by character, word or line, could not route a braille cell to a word in it,
and could not select through AT. Firefox bug 1601537's failure mode, framework-wide.

Separately, and worse where ranges *did* exist: no consumer anywhere set a run's
`bounds`, `text_direction`, `character_positions` or `character_widths`. `AXBoundsForRange`,
UIA's `GetBoundingRectangles` and AT-SPI's `GetCharacterExtents` all returned nothing, so
a screen magnifier could not follow the review cursor in a code editor, a terminal or a
text field. `Range::bounding_boxes()` is all-or-nothing per *range*, not per node: one
run missing any of the four empties the geometry of every range that touches it.

**Fixed.** Text ranges are on by default. `TextWidget` shapes once more at its final
width in `place_children` and emits one run per visual line, with real per-character
extents; the four existing text surfaces were migrated onto the same shared emitter
(`teksilo_core::accessibility::text_runs`) and gained geometry with them. Geometry is
now universal: real when measured, a zero-width box at the label's leading edge when
not, so a range's boxes are never empty. A label embedded in a control that owns its own
name is hidden instead, so nothing is announced twice; a container names itself by
pointing at its visible title rather than copying it.

Two defects fell out of the same change and are worth recording separately:

- **The `Role::Paragraph` trap.** `accesskit_consumer::common_filter` excludes
  `Role::TextRun` and `Role::GenericContainer` but **not** `Role::Paragraph`. The rich-text
  and code editors put their runs under Paragraph nodes, which made each line a visible
  object-navigation stop *and* dropped every text-change event on all three platforms: a
  run's update routes to its filtered parent, and a Paragraph supports no text ranges.
  Runs are now direct children of the text root. The cost is the code editor's
  "line 42 of 200" ordinal, which needed those nodes; line position is available through
  line navigation on every platform, and in `CodeGutter`.
- **A composite input announces a summary its sub-fields do not spell out.**
  `supports_text_ranges` walks *through* intermediates, so a `DateTimeEdit`
  over three fields or a `DateRangeEdit` over two reports the concatenation of
  its descendants' runs as its reviewable text while its own `value` is a
  synthesized string: `"09:30:00"` announced against `"09:30"` reviewed,
  `"2026-03-02/2026-03-14"` against `"2026-03-022026-03-14"`. A reader
  therefore hears seconds or a separator it cannot then review character by
  character. A `SpinBox` was the third case (`"100 %"` announced against
  `"100"`) until its editing field became the spin button node (2026-09-24):
  that node owns its runs, so its value is the field's text, and the unit,
  which is painted beside the text and not in it, is now announced nowhere.
  Hearing it again means the field emitting its suffix as text. Not flagged by
  `audit::text_range_divergences`, which only compares a node against runs it
  owns directly — the two properties mean different things on a composite, and a
  gate has to be free of false positives to be worth running. Closing it means
  either emitting the summary's own runs on the composite or dropping the parts
  the fields do not show; both change what these controls announce, so neither
  belongs in the change that made them reviewable in the first place.
- **`described_by` is inert in AccessKit 0.25.** `Node::description()` reads only the
  node's own property, and no adapter exports the relation — macOS maps `AXHelp` from
  `description()`, Windows `UIA_FullDescriptionPropertyId` from `description`, and the
  AT-SPI relation set carries `controls` alone. So the walker's shown-tooltip
  `push_described_by` announced nothing, and a shown tooltip took away the copied
  description its anchor had while hidden; and every validated field's message (G5)
  was heard only as the strip announced it. **Closed 2026-09-24** by computing the
  description in the tree: its last pass writes each target's text into the node's
  description, as a browser does for `aria-describedby`, holding new text back from the
  focused node while focus stays and as it leaves, so Orca, which speaks description
  changes, does not say a message twice, and leaving an announced text out of the arrival
  on Windows alone, where NVDA says the announcement (Orca cuts it to read the new focus,
  so elsewhere the arrival keeps the text)
  ([accessibility_description_impl.rs](../../crates/teksilo-core/src/widget_tree/accessibility_description_impl.rs)).

### 5.9 Text-run colour and per-run language never reach AT — EN 11.5.2.9, WCAG 3.1.2 · framework

`TextRunAttributes`
([accessibility.rs:178-187](../../crates/teksilo-core/src/accessibility.rs)) carries only
`font_weight`, `bold`, `italic`, `underline`, `strikethrough`. Workspace-wide,
`set_foreground_color` and `set_background_color` have zero occurrences;
`set_language` has exactly one, on the root `Role::Window` node — document-level
language, not per-run. `accessibility.rs:189-203` documents the colour omission
explicitly and hardcodes decorations to opaque black.

This now spans three text stacks: `RichTextEditor`, `TextInputField`, and `CodeEditor` —
where a syntax-highlighted editor exposes runs whose colours AT cannot see at all.

**Recommendation:** extend `TextRunAttributes` with colour and language fields,
following the pattern G7 established, and emit them from all three walks.

### 5.10 `WebView` was outside the Tab cycle — 2.1.1 / 2.4.3 (A) · framework + author · **FIXED**

**As found.** `WebView::accessibility` emits one node and deliberately does not mirror
the page. The widget declared no `.focusable(true)` and installed no `HandlerSet` —
the file contained zero occurrences of `focus`. The backend trait exposes
`WebViewHandle::set_focus()` but the widget never called it. A keyboard-only user
could not reach page content.

**How it was fixed.** As a deliberate **two-step**, not an automatic hand-off:

- The frame is `focusable(true)`, so Tab reaches it, and the style paints a focus ring
  around it — necessary because the widget draws no content of its own to show focus
  on (`WebViewStyleConfig` gained a `focused: Signal<bool>`; the default recipe strokes
  a 2 dp `BorderRole::Focused` ring inset by its full width, since the engine subview
  composites *over* Teksilo's paint and would cover a ring straddling the edge).
- **Enter or Space** hands the keyboard to the engine (`WebViewHandle::set_focus`), and
  so does an AT-invoked `Click` or `Focus` — both advertised **and** handled, which is
  the §7 lesson applied. Every other key is declined, so the frame itself is never a
  trap: Tab cycles straight off it.
- `.enter_page_on_focus(true)` opts into the one-step form for a web view that *is*
  the window content; `.focus_page()` is the programmatic Enter; `.focused_signal()`
  reports whether the frame holds focus.

Landing on the frame deliberately does not enter the page, for the reason the original
finding names: a `WebView` has two disjoint focus rings and two AT trees, and once the
native subview owns the keyboard the toolkit stops receiving keys altogether. An
automatic hand-off on Tab would be a one-way door out of the app's own focus cycle.

**Tests.** Four in `basic_lifecycle`: Tab reaches the frame and it publishes its focus
without entering the page; Enter enters it; Tab moves focus *off* it (not a trap);
`enter_page_on_focus` is the opt-in one-step; and the advertised `Click` action is
actually handled rather than being a no-op the AT reports as operable.

**Not fixed, and not fixable here.** Leaving an *entered* page is outside Teksilo's
control: after `set_focus()` the toolkit sees no further keystrokes, so it cannot offer
an escape chord the way a `keyboard_capture` surface can. Whether Tab at the end of the
document returns focus to the host window is engine- and platform-dependent and was
**not verified**. A click on the page is likewise not mirrored back onto Teksilo's
focus ring — the native subview receives it directly. The structural consequence for
anyone assembling a conformance artifact stands unchanged: a WebView-embedding
application cannot inherit the toolkit's 2.1.1 or 4.1.2 posture for the page and must
scope the embedded content separately. Both limits are now stated in
[web-view.md](../../docs/web-view.md).

### 5.11 Toast timing, and pause affordances generally — 2.2.1 / 2.2.2 (A) · framework

`Toast` auto-dismisses after 10 s by default and can carry actionable controls. Two
pointer inputs pause it: a hover count, and — added for touch, where there is no hover to
count — a **hold** on the surface, driven from the framework press so a revoked contact
cannot leave the pause stuck on. Keyboard focus still does not pause it: `focusable(true)`
is attached only when `closable_on_escape`, and only to bind Escape. A keyboard or
screen-reader user has a hard 10 s window to reach and operate a toast action.

More broadly, no auto-updating surface in the toolkit ships a pause affordance: `Cycle`
has none, `LogView`'s tail-follow is build-time only, `Terminal` scrolls on output, and
the streaming-chart demo hand-rolls its own pause because the framework supplies none.

**Recommendation:** pause the toast group on `focus_within` as well as hover, and adopt a
shared `.paused(impl Into<Prop<bool>>)` convention across the four auto-updating surfaces.

### 5.12 Terminal visual bell is unbounded — 2.3.1 (A) · framework

`BellStyle::Visual` is the default; every BEL restamps a full-bounds 0.25-alpha flash
fading over 150 ms, with no rate limit, no minimum interval between bells, and no
`prefers_reduced_motion` gate. A build-error loop or `yes $'\a'` produces a full-viewport
sawtooth at the bell rate.

**Recommendation:** ignore a restamp while a flash is in flight (capping at ~2 Hz), gate
the path on reduced motion, and measure the luminance delta against a real colour scheme
before claiming it is under threshold.

### 5.13 Smaller framework items

- **2.5.3 Label in Name** — no check, not even a debug warning, that `access_label`
  preserves a control's visible text. G14 established the pattern for a different criterion.
- **`access_disabled` is the only non-reactive `access_*` override** — plain `bool` on both
  the `WidgetBuilder` trait method and the `WidgetWithHandlers` twin. Worth also noting at
  [docs/accessibility-overrides.md:276](../../docs/accessibility-overrides.md), where it is documented
  without that caveat (and where `access_hidden` is documented as `bool` when it is
  actually `impl Into<Prop<bool>>`).
- **2.5.8 under the macOS preset** — `macos_icon_button_style_for` paints `size_compact:
  18.0`, and `size_compact < size_default` is still the only assertion over that rung: the
  conformance gate measures IntUI. The preset says at the constant that it is below the
  floor and staying there, so this is a recorded trade (Apple's metrics reproduced
  faithfully) and not an oversight — but an app shipping the macOS preset inherits the
  failure, and nothing tells it so at build time.
- **`StepButton` repeat timing** — hardcoded, non-adjustable, not preference-aware (§3.5, 5.7).
- **`NotificationCenterButton`** — the unread count reaches AT only as a bare badge text
  node, not folded into the bell's accessible name.
- **3.1.1 default** — an app that never calls `set_locale` emits no root language at all.
  Consider deriving a default from the OS locale.
- **2.4.2 default title** — consider a debug-only warning when a window ships with the
  literal default `"Teksilo"`, in G14's spirit.

### 5.14 Upstream and platform

- **WCAG 1.3.5 autofill tokens** remain unreachable. AccessKit is at 0.25.0
  (`accesskit_winit` 0.34.0, `accesskit_consumer` 0.39.0), and its `AutoComplete`
  enum is still the ARIA popup-behaviour vocabulary rather than the HTML autofill
  tokens; [`docs/a11y/a11y_issues.md`](../../docs/a11y/a11y_issues.md) and the source comment
  already state this correctly, and need no change.
- **AT-bridge coverage** varies only by OS backend maturity, not by Teksilo's code.
  `accesskit_unix`, `accesskit_macos` and `accesskit_windows` are all real, non-stubbed
  bindings. X11 gained a custom title bar with its own window menu since, removing a
  platform-specific keyboard dead end.
- **EN 5.4** round-trip preservation is unassessed and depends on the external
  `text-document` serializer.

### 5.15 Author responsibility, always

Alt-text content, 2.4.5 Multiple Ways, 3.2.3/3.2.4 consistency across screens, which
destructive actions get a confirmation, and the assembly of any ACR, VPAT or déclaration.
Add to that list: an app calling `TitleBar::controls_visible(false)` owes the user another
visible way out of fullscreen, and an app embedding a `WebView` owes the page its own
separate conformance scope.

---

## 6. What is genuinely strong

Stated as observations with citations, not as claims of conformance.

- **The contrast discipline in the preset crates is unusually rigorous.** Fluent's own
  suite uses an alpha-compositing-aware `contrast_on(fg, bg) = over(fg, bg).contrast_ratio(bg)`
  helper — methodologically better than the raw ratio the IntUI gate uses, which is
  imprecise for translucent tokens. And the macOS preset documents **four places where it
  deliberately departs from Apple's published colours because Apple's do not meet WCAG**,
  each measured and tested at its assignment: `secondaryLabelColor` measures 3.98:1 against
  1.4.3's 4.5:1 floor; `separatorColor`'s hairline measures 1.25:1 against 1.4.11's 3:1;
  the Default system colours are swapped for Apple's Accessible variants (`systemRed`
  3.55:1 → 5.39:1); and `findHighlightColor`'s pure yellow would put white Dark-Aqua text
  at 1.05:1. A native-look preset that inherits the platform's contrast failures is the
  norm; refusing to is not.
- **The terminal's AT model is the best live-region design in the framework**, whatever
  its keyboard problem. It publishes a genuine reviewable tree — one `Role::Paragraph` per
  visible row with `Role::TextRun` children, trailing blanks trimmed, wide-glyph spacers
  skipped, the VT cursor mapped to the AT caret — and announces new output through a
  separate zero-size `Role::Status` child carrying only the last completed line, rather
  than re-announcing the screen.
- **`SegmentedControl` is the reference answer to "content that overflows out of view".**
  Overflowed segments become real `Role::MenuItemRadio` rows behind a `HasPopup::Menu`
  chevron rather than disappearing from the tree. Its module header states the constraint
  explicitly, which is why it got it right.
- **AT reading order is decoupled from paint order by design.** `Widget::accessibility_children()`
  is consulted at exactly one point in the walker — re-verified — and never leaks into
  Tab order or geometry.
- **Change notification is correctly delegated** to `accesskit_winit`'s own diff machinery
  rather than hand-rolled, and G1/G15 ensure the tree it diffs against is current.
- **High contrast, reduced motion and text scale share one preference pipeline**, so the
  three cannot drift apart — with the two exceptions named in §5.6 and §5.12.
- **`PasswordField` gets the clipboard asymmetry right** (§3.4, 3.3.8): plaintext cannot
  leave the field, and paste into it is never blocked. Most password implementations get
  this backwards, and getting it backwards is a WCAG 2.2 AA failure.
- **Keyboard alternatives to dragging keep being added rather than deferred** — scene
  Alt+Arrow nudge, Splitter arrows/Home/End, GridView Alt+Arrow reorder as a validated
  same-view drop, and the scene magnetism connect flow.

---

## 7. Why the previous revision's verdicts did not hold — and what to change about the method

This section exists because the failure mode is more useful than the findings.

The 2026-07-02 revision scored **4.1.2 Name, Role, Value** and **2.1.1 Keyboard** as
✅ *supported*. In the eight weeks that followed, ordinary bug fixes established that at
the moment it was written:

- six stock widgets — `SegmentedControl`, `ComboBox`, `SplitButton`, `Calendar` day cells,
  `GridView` tiles and `TitleBar` window controls — advertised `Action::Click` to assistive
  technology with **no handler behind it**, so VoiceOver offered a press that did nothing.
  A screen-reader user could not close a window through custom chrome (`893768f7`);
- **the entire menu system was AT-inoperable** — menu bar triggers advertised no action at
  all, and menu items advertised `Click` and never handled it (`d7485ad6`);
- list and tree rows were **two unjoined AT nodes**, one with the role and one with the
  name, so no client could match both, and `invoke_action` on a row was a silent no-op
  (`8d2ef1aa`);
- context menus were **never advertised**, making them simultaneously reachable and
  undiscoverable (`696ab3d8`);
- `RichTextEditor` reported a **frozen caret at character 0** to any screen reader arrowing
  through it, because caret signals were bound at `RepaintOnly` (`2f305370`);
- **plain tooltips had no screen-reader path at all**, and rich ones put their description
  on an unnamed chrome node beside the control (`55eb6de4`, `1b253c77`).

None of that was a regression. All of it was true on 2026-07-02, and the audit did not see
any of it. The structural reason is visible in the shape of the old matrix: it had a row for
**11.5.2.15, "is the state exposed"**, and no row for **"does the advertised action
execute"** — the previous §3.4 collapsed most of the `11.5.2` subclause set into a single
`11.5.2.x` catch-all. Four subclauses went unexamined because there was no cell to write
them in, and the audit's method — read the source, confirm the semantics are declared —
could not have caught the difference anyway.

Three method changes follow, and they are the actionable part of this document:

1. **Never score an action-bearing criterion from declaration alone.** For 4.1.2 and 2.1.1,
   the question is whether an AT-invoked action *executes*, which requires driving it. The
   `teksilo-automation` MCP tooling can invoke AT actions in-process against a live tree;
   that is the cheapest available approximation of an AT test and it was not used.
2. **Keep a per-subclause EN 301 549 matrix.** Delete catch-all rows — a catch-all is where
   unexamined clauses hide.
3. **State the coverage boundary.** The previous revision never said which widgets it
   examined, so a reader could not distinguish "assessed and passing" from "not assessed".
   Three of the widget families that shipped after it carry Level-A defects, and the
   document's silence about its own scope is what made that invisible. §1.1 is the fix.

A fourth, smaller lesson: **`file:line` citations rot fast.** Roughly half of the previous
revision's references were dead within eight weeks, and the bulk `bastyde` → `teksilo`
rename mechanically rewrote every cited path without re-verifying any of them. Prefer citing
a symbol name plus a file; cite a line only when the line is the point.

---

## 8. Companion documents

- [`docs/a11y/a11y_issues.md`](../../docs/a11y/a11y_issues.md) — the externally-blocked gaps.
  Re-verified at `7b15f57d`: **all three of its items are still accurate**, which makes it
  the one accessibility document in the repo that has aged well. It needs only a new review date. Note its declared scope
  is narrow — gaps Teksilo *cannot* close from its own code — so it is not, and does not
  claim to be, a complete residual register. The framework-side residuals in §5 above appear
  in no other file.
- [`docs/accessibility-overrides.md`](../../docs/accessibility-overrides.md) — API reference for the
  `.access_*` surface. Makes no conformance claim and does not contradict this document; see
  §5.13 for two small corrections it needs.
- [`docs/teksilo-scene-a11y.md`](../../docs/teksilo-scene-a11y.md) — scene-specific AT model.
