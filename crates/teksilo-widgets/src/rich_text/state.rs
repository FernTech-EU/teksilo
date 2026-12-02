// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Shared mutable state for a single `RichTextEditor` instance.
//!
//! The widget's build-time effects and event handlers all need mutable
//! access to the editor's inner state (engine, cursor, scroll signals,
//! pending document events, image cache). `Rc<RefCell<State>>` is the
//! simplest sound way to share that across closures — `&mut self` on
//! `Widget::build()` lives too briefly for effect callbacks to borrow it
//! directly.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use teksilo_core::Signal;
use teksilo_core::kinetic::KineticScroller;
use teksilo_core::signal::Prop;
use teksilo_text::text_document::{
    DocumentEvent, DocumentFragment, HighlightMask, Subscription, TextCursor, TextDocument,
};
use teksilo_text::{CursorAffinity, RichTextEngine, WrapMode};
use teksilo_tokens::OverscrollStyle;

use super::caret_dim::CaretDimResolver;
use super::caret_highlight::CaretHighlightSession;

/// One annotation (a comment thread) covering `[start, end)` of the document, in
/// document-absolute **character** offsets — the space cursors and `FindMatch`
/// speak.
///
/// The framework stays ignorant of what an annotation *is*: the host supplies
/// already-resolved spans and the text to announce, and this only turns them into
/// AccessKit nodes. That keeps a comment feature's anchoring rules — which are
/// application policy — out of the widget.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TextAnnotationSpan {
    pub start: usize,
    pub end: usize,
    /// Durable identity of the annotation, so its synthetic `NodeId` is stable
    /// across rebuilds and a screen reader's cursor is not thrown out of the
    /// thread by an unrelated edit elsewhere.
    pub group_id: u64,
    /// What a screen reader should read: author, body, reply count, state.
    pub summary: String,
}
use super::image_cache::ImageCache;
use super::policy::{CaretPolicy, PolicyBundle};
use crate::common::composition::Composition;
use crate::common::document_offsets::DocumentUtf16;
use crate::common::editor_runtime::{CaretBlink, Debounce};
use crate::common::notices::{Notice, NoticeSource, Notices};
use crate::common::pending_arrivals::PendingArrivals;

pub(crate) type SharedState = Rc<RefCell<EditorState>>;

/// What an accessibility walk told a screen reader about the document, kept
/// for the next walk.
///
/// The walk that moves the reader's focus onto a link a Tab selected (the
/// link named as the editor's active descendant) publishes the document's
/// selection as it last was, and the next walk publishes the link's text.
/// `accesskit_consumer` hands an adapter an update's node changes before its
/// focus move (`tree.rs`, `process_changes`), so with both in one update
/// `accesskit_windows` raised `TextSelectionChanged` on the document before
/// the focus event on the link, and NVDA, its focus still on the document,
/// said "notes selected" before "notes, link". Once its focus is on the link
/// it ignores the document's selection events.
///
/// That first Tab from the document onto a link therefore walks the document
/// twice, once for each update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReaderView {
    /// The `(anchor, position)` the walk published, in the text the view
    /// shows. `None` before the first walk.
    pub selection: Option<(usize, usize)>,
    /// Whether the walk named a link as the editor's active descendant.
    pub on_link: bool,
    /// Whether the walk held the selection back. The next walk never does,
    /// so a link the walk did not find cannot hold it for good.
    pub held: bool,
}

pub(crate) struct EditorState {
    pub document: TextDocument,
    /// The document's UTF-16 index, for the platform's text input system,
    /// which counts in UTF-16. See [`crate::common::document_offsets`].
    pub utf16: DocumentUtf16,
    pub engine: RichTextEngine,
    pub cursor: TextCursor,

    pub policy: PolicyBundle,

    // Reactive bridge — cloned into children (scroll bars, selection badges, etc.)
    pub document_version: Signal<u64>,
    /// Bumps **only** on format-only document events
    /// ([`DocumentEvent::FormatChanged`]). Distinct from
    /// `document_version`, which bumps on both content and format
    /// changes — toolbars that want to react to just format changes
    /// (e.g. refresh Bold / Italic button state) observe this signal.
    /// Also bumps when the format toggled on a collapsed caret for the text
    /// typed next changes ([`typing_format`](Self::typing_format)), which is
    /// what such a toolbar shows there.
    pub format_version: Signal<u64>,
    /// Bumps once per [`DocumentEvent::LongOperationFinished`]. Starts
    /// at 0; observers see a strictly increasing count as async
    /// `set_html` / `set_markdown` imports complete.
    pub document_loaded_count: Signal<u64>,
    /// Optional user callback fired once per drain batch that contained a
    /// genuine **content edit** ([`DocumentEvent::ContentsChanged`]) and was
    /// not a programmatic load/reset. Set via
    /// [`RichTextEditor::on_change`](super::RichTextEditor::on_change); runs on
    /// the UI thread, so it may touch `Signal`s (e.g. flip a dirty flag).
    pub on_change: Option<Rc<dyn Fn()>>,
    /// Optional user callback fired **at each insertion**, with where the text
    /// came from and how many characters it was. Set via
    /// [`RichTextEditor::on_text_inserted`](super::RichTextEditor::on_text_inserted).
    ///
    /// Deliberately not folded into [`Self::on_change`]: that one fires once per
    /// drain batch and says only *that* something changed, which is the right
    /// shape for a dirty flag and the wrong one for counting. A batch can carry
    /// a typed run and a paste, and after the fact nothing can separate them.
    pub on_text_inserted: Option<Rc<dyn Fn(crate::EditSource, usize)>>,
    // NOTE: `report_inserted` below is the only correct way to fire it. Calling
    // the callback directly from an insertion site would fire it for an empty
    // string, which is not text arriving, and with this state borrowed.
    /// The reports for [`Self::on_text_inserted`] and [`Self::on_change`] not
    /// delivered yet: queued here under the borrow, run by
    /// [`notices::deliver`](crate::common::notices::deliver) once it is released.
    pub notices: Notices,
    /// Whether the system's Writing Tools may read and replace this editor's
    /// text. Set via
    /// [`RichTextEditor::writing_tools`](super::RichTextEditor::writing_tools);
    /// read through [`Self::writing_tools_allowed`].
    pub writing_tools: Prop<bool>,
    pub has_selection: Signal<bool>,
    pub caret_visible: Signal<bool>,
    pub cursor_position: Signal<usize>,
    pub cursor_anchor: Signal<usize>,
    /// Reactive undo availability — bound by toolbars, updated by the
    /// frame loop when `DocumentEvent::UndoRedoChanged` arrives via
    /// the per-widget event queue.
    pub can_undo: Signal<bool>,
    pub can_redo: Signal<bool>,

    // Scroll state — NOT inside a ScrollArea (§27.10.5).
    pub scroll_x: Signal<f32>,
    pub scroll_y: Signal<f32>,
    pub max_scroll_x: Signal<f32>,
    pub max_scroll_y: Signal<f32>,
    /// The height of the text as last laid out, published after every layout
    /// (full or incremental) by [`publish_laid_out_height`](Self::publish_laid_out_height).
    ///
    /// An editor sized to its content (`min_lines` / `max_lines`) measures
    /// itself from this, and the body binds it at `Relayout` for that reason. A
    /// width change is first seen at placement and re-wraps the text in `paint`,
    /// after the pass that measured; without this the new height reached the
    /// layout only if something unrelated asked for another pass, so a single
    /// jump in width (a window leaving fullscreen) left the editor, and
    /// everything measured against it, at the old height.
    pub laid_out_height: Signal<f32>,
    /// The width the text was laid out at when [`laid_out_height`](Self::laid_out_height)
    /// was last published: the wrap width of the layout the engine holds, `None` before
    /// the first one.
    ///
    /// Recorded beside the height rather than read off the engine on demand, because the
    /// engine's own width moves first. [`sync_viewport`](Self::sync_viewport) hands it
    /// the new width at placement and the re-wrap runs later, in `paint` or the next
    /// frame; asked in between, the engine names a width its lines were not broken at.
    /// Written in the same call as the height, so the two always describe one layout.
    pub laid_out_width: std::cell::Cell<Option<f32>>,
    pub viewport_ratio_x: Signal<f32>,
    pub viewport_ratio_y: Signal<f32>,
    /// This surface's pan physics: the range a finger's pan is clamped to and
    /// the offset it is currently holding. It lives beside the offsets it
    /// moves, so [`sync_viewport`](Self::sync_viewport) — the one place the
    /// viewport extent is known — can publish into it, and so it survives the
    /// widget's rebuild along with the rest of the state.
    pub scroller: Rc<RefCell<KineticScroller>>,

    // Viewport (the body's bounds at the last layout pass). Written only by
    // [`EditorState::sync_viewport`], which the body calls from BOTH
    // `place_children` (authoritative — layout runs first) and `paint`
    // (idempotent fallback). `viewport_origin` is the **body's** top-left in
    // window coordinates — the engine lays text out from there.
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub viewport_origin: teksilo_canvas::Point,

    /// How tall the view the editor's clipping ancestors leave (a page's
    /// viewport, as much of it as any outer clip shows) was at the editor's
    /// last paint, from the wrapper's `PaintContext::clip_bounds`. `None`
    /// before the first paint, and when no ancestor clips, where there is no
    /// page to scroll. The page reveal of a link a Tab selected falls back to
    /// the caret's line when the link does not fit in it.
    pub visible_height: Option<f32>,

    // The **wrapper** node's top-left in window coordinates, recorded by
    // the wrapper's `place_children`. Pointer positions now arrive
    // wrapper-node-local (the framework converts once at dispatch), so to
    // reach the body/engine space the handler reconstructs the window
    // point (`position + node_origin`) and subtracts the body origin
    // (`viewport_origin`): `local = position + node_origin -
    // viewport_origin`. The body is inset within the wrapper, so the two
    // origins differ.
    pub node_origin: teksilo_canvas::Point,

    /// The live input tokens — the density ladder the widened image-resize grip
    /// and the kind-derived text-drag threshold read.
    ///
    /// Snapshotted in `build()` rather than read per event, because
    /// `EventContext` exposes no theme. `set_input_density` marks the tree at
    /// `BindingLevel::Rebuild`, so a density change re-runs `build()` and
    /// refreshes this — which is what makes a snapshot correct rather than
    /// merely convenient.
    pub input_tokens: teksilo_tokens::InputTokens,

    /// The body's viewport got **smaller** on the last `sync_viewport`, and the
    /// caret has not been re-revealed for it yet.
    ///
    /// Set by [`sync_viewport`](Self::sync_viewport) — the single writer of the
    /// viewport, and so the only place that can see the two sizes at once — and
    /// consumed by the body's paint *after* the relayout the shrink forces,
    /// because a caret cannot be revealed against a layout that has not run.
    /// `sync_viewport`'s `bool` return cannot carry this on its own: the body
    /// calls it from `place_children` first, so by paint time the change has
    /// already been absorbed and the return is `false`.
    ///
    /// A **shrink** only. Growing reveals more text and never pushes the caret
    /// out, and re-revealing on every resize would drag a reader's scroll
    /// position back to the caret every time a window edge moved.
    pub pending_caret_reveal: bool,

    // Layout strategy state.
    pub needs_full_layout: bool,
    pub last_relayout_block_id: Option<usize>,
    pub content_dirty: bool,
    /// True when the most recent layout pass (in `frame_loop::tick`)
    /// ran `layout_full`. Consumed (cleared to false) by
    /// `RichTextEditorBody::paint` to pick `RenderChoice::Full`.
    /// Needed because tick clears `needs_full_layout` after running
    /// the full layout, so paint can't infer it from that flag alone.
    pub pending_full_render: bool,
    /// Set by a `DocumentEvent::HighlightPaintChanged` (paint-only highlight
    /// change). `frame_loop::tick` consumes it: it recolors the cached layout
    /// via `engine.apply_paint_highlights` and forces a re-render, WITHOUT a
    /// reshape/reflow. Distinct from `needs_full_layout` — a paint-only change
    /// never changes glyph metrics.
    pub pending_recolor: bool,

    /// The document extent a pending recolor covers, from
    /// [`DocumentEvent::HighlightPaintChanged`]. `None` means "unknown — the whole document",
    /// which is what the document-wide operations report (installing or retiring a highlighter,
    /// a full rehighlight) and what several accumulated changes collapse to.
    ///
    /// When it *is* known and fits inside one block, `frame_loop::tick` recolors that block
    /// alone instead of re-snapshotting the document — the difference between O(block) and
    /// O(document) on every keystroke that moves a caret band, a find match or a spell squiggle.
    pub pending_recolor_range: Option<(usize, usize)>,

    /// This view's ambient caret band (the sentence or paragraph being written in), when the
    /// host asked for one. `None` — the default — costs nothing: no session is registered on
    /// the document at all.
    pub caret_highlight: Option<CaretHighlightSession>,
    /// Whether the band was last told to draw — focus *and* no selection, as `frame_loop`
    /// computes it. Tracked here so a change is noticed without the focus or selection paths
    /// having to know the band exists.
    pub caret_highlight_active: bool,
    /// This view's fade around the caret, when the host asked for one. `None`, the default,
    /// costs nothing. Per view only: it never touches the document. See `caret_dim`.
    pub caret_dim: Option<CaretDimResolver>,

    // Wrap mode as configured by the builder.
    pub wrap_mode: WrapMode,

    /// Whether this view applies the document's syntax/search/spell
    /// highlights. When `false` the view pulls a *clean* snapshot
    /// (no highlights at all) and ignores `HighlightPaintChanged`, so a
    /// read-only preview can mirror the same shared `TextDocument` while
    /// staying bare of authoring-time highlighting. The single source of
    /// truth — `frame_loop`/`drain_events` read it and pass it to the
    /// engine's per-block relayout. Default `true`; `read_only` defaults
    /// it to `false` (override either way via `RichTextEditor::show_highlights`).
    pub show_highlights: bool,
    /// Whether this view lays out every transient edit of its document, not only
    /// its own composition: the host's override, for transient edits it makes
    /// itself through the API (see `RichTextEditor::show_transient_edits` and
    /// [`shows_transient_edits`](Self::shows_transient_edits)). Default `false`.
    pub show_transient_edits: bool,
    /// How many times this view has laid out its whole text, for the tests that
    /// check a composition costs no full layout per update.
    #[cfg(test)]
    pub full_layouts: std::cell::Cell<usize>,
    /// Annotation bodies (comment threads) covering ranges of this document, for
    /// the accessibility tree only.
    ///
    /// Deliberately separate from the highlight sessions that *paint* them: paint
    /// says "something is here", while this says what it is and lets a screen
    /// reader navigate into it. A sighted user gets the underline; an AT user gets
    /// `aria-details` to a `Role::Comment` node. Neither is derivable from the
    /// other — a highlight carries no text, and this carries no colour.
    pub annotation_spans: Vec<TextAnnotationSpan>,

    /// Window the render to the accumulated ancestor clip instead of this
    /// widget's own bounds. `false` by default: a normal self-scrolling editor
    /// culls correctly from its own `scroll_y`. An editor laid out at full
    /// document height inside an outer `ScrollArea` ("dubious mode") sets this
    /// `true` so paint-time culling follows the visible clip band rather than
    /// the whole-document viewport. Read in `paint()`; drives
    /// `engine.set_render_window`. See
    /// [`RichTextEditor::window_to_clip`](crate::rich_text::RichTextEditor::window_to_clip).
    pub window_to_clip: bool,
    /// Whether this editor guesses its height from its text before anything has
    /// laid it out. See
    /// [`RichTextEditor::estimate_height_before_layout`](crate::rich_text::RichTextEditor::estimate_height_before_layout).
    pub estimate_height_before_layout: bool,
    /// The widest width this body has ever been asked to measure at.
    ///
    /// Only read by the height guess, and only until a real layout exists.
    ///
    /// A measurement pass may carry any width, and one of them carries a width that
    /// is not a measure at all. `linear_layout::negotiate` opens with an **intrinsic
    /// probe** — every child asked at `width: None`, meaning "how big do you want to
    /// be". Skribisto's writing column resolves that `None` to `0.0`, floors it at
    /// its own `MIN_COLUMN_WIDTH` of 100, and its editor's 12 px content padding
    /// takes 24 off: **76**, every time, for a column whose text wraps at 447. A
    /// guess made against it claimed six times the true height.
    ///
    /// By the time the number arrives here it is an ordinary `Some(76.0)` and
    /// nothing distinguishes it from a genuinely narrow placement — the intent is
    /// destroyed two layers up. The widest is then the honest predictor: 76 is the
    /// floor of that whole chain, so any real measurement beats it, and a narrow
    /// proposal is a minimum-size question while the layout that follows uses the
    /// generous one.
    ///
    /// ⚠ It only grows. An editor that is measured wide, never laid out, and then
    /// **permanently** narrowed — the writer opens the Inspector on a Full Book —
    /// keeps guessing against the stale width until it is scrolled to. Bounded in
    /// practice because a stream's rows are short-lived, and the failure is one
    /// under-estimate rather than the sixfold over-estimate it replaces.
    pub widest_measured_width: f32,

    /// Which highlight sessions THIS view renders (`show_highlights` is the master switch
    /// above it: `false` suppresses everything regardless of this mask). Default is
    /// [`HighlightMask::all`] — every session on the document. A per-editor find banner sets
    /// this to a narrower set so two panes over one shared document can highlight different
    /// queries. See [`Self::effective_mask`].
    pub highlight_mask: HighlightMask,

    /// `true` once the app explicitly set a text color via
    /// Last text color applied to the typesetter. Tracked so a theme
    /// swap (light ↔ dark) can force a full re-render — without it
    /// paint() would happily call `engine.with_render_cursor_only`,
    /// which reuses the cached glyph quads with their old colors baked
    /// in, leaving the visible text unchanged until the next typing /
    /// scroll event triggered a Full or Block render.
    pub last_text_color: Option<[f32; 4]>,

    /// Whether this editor follows the global accessibility text scale
    /// (`ctx.text_scale`). `true` by default; set `false` via
    /// [`RichTextEditor::follow_text_scale`](crate::rich_text::RichTextEditor::follow_text_scale)
    /// for documents whose font sizes are
    /// content (e.g. a WYSIWYG editor) that should not inflate with the UI
    /// accessibility setting.
    pub follow_text_scale: bool,
    /// Per-editor logical font-size multiplier (`1.0` = 100 %), composed with
    /// the a11y text scale at paint:
    /// `engine.font_scale = (follow ? ctx.text_scale : 1.0) × font_size_scale`.
    /// Sharp "text size" — real shaping at a larger ppem. Default `1.0`.
    pub font_size_scale: f32,
    /// Last `font_scale` pushed to the engine. Tracked so the paint pass only
    /// re-sets it (and forces a relayout) when the effective scale changes.
    pub last_font_scale: f32,

    /// Last caret colour applied to the typesetter. The paint pass syncs
    /// the engine's cursor colour with the active theme's `editor_caret`
    /// role each frame so light / dark theme swaps reach the blinking
    /// caret (the engine defaults it to opaque black). Tracked so a theme
    /// swap forces a render this frame instead of waiting for the next
    /// blink toggle to repaint the caret in the new colour.
    pub last_cursor_color: Option<[f32; 4]>,

    /// Last selection-highlight colour applied to the engine. Tracked (like
    /// the caret) so an app-set `selection_color` change forces a render this
    /// frame. `None` until the app sets a colour.
    pub last_selection_color: Option<[f32; 4]>,

    /// App-set colour overrides (`impl Into<ColorProp>` — Color / theme role /
    /// Signal), resolved against the active theme on each paint. `None` tracks
    /// the theme's editor roles. Set by the `RichTextEditor` builders, read by
    /// `RichTextEditorBody::paint`; `background_prop` is consumed by
    /// `RichTextEditor::build` (threaded into the style's `make_body`).
    pub text_color_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub caret_color_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub selection_color_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub background_prop: Option<teksilo_core::color_prop::ColorProp>,
    /// The base direction of every block that stores none, set by
    /// `RichTextEditor::base_direction` and given to the engine by
    /// `RichTextEditorBody::paint` with the content language around the
    /// editor. Nothing is written to the document.
    pub base_direction: teksilo_core::signal::Prop<crate::text_base_direction::TextBaseDirection>,

    /// Last code-block background colour applied to the engine. A
    /// change forces a full `layout_full` (not just a render) because
    /// the converted `BlockLayoutParams.background_color` is baked in
    /// at layout time, not at render time.
    pub last_code_block_bg: Option<[f32; 4]>,
    /// Last code-block foreground colour applied to the engine. Same
    /// rationale as `last_code_block_bg` — fragment foregrounds are
    /// baked into the layout's shaped runs.
    pub last_code_block_fg: Option<[f32; 4]>,
    /// Last link foreground pushed to the engine, so a theme swap can be
    /// told from a no-op repaint. Same reason as `last_code_block_fg`: the
    /// colour is baked in at layout time.
    pub last_link_fg: Option<[f32; 4]>,

    // Focus — mirrored from `on_focus` so paint can gate the caret.
    pub has_focus: bool,

    /// The link Tab or Shift+Tab last selected in a viewer, as the range the
    /// view shows. While the selection is still exactly that link, the
    /// accessibility walk names the link's node as the editor's
    /// `active_descendant`, so a screen reader's focus moves onto the link
    /// and it is heard as a link rather than as selected text. Any other key,
    /// a press and a blur clear it.
    pub link_stop: Option<(usize, usize)>,

    /// What the last accessibility walk told a screen reader: the selection
    /// it published on the document, and whether it named a link as the
    /// editor's active descendant. Read by the walk that moves the reader's
    /// focus from the document onto a link (see [`ReaderView`]).
    pub reader_view: std::cell::Cell<ReaderView>,

    /// The last walk held the document's selection back while it moved the
    /// reader's focus onto a link. The frame tick asks for the walk that
    /// publishes it.
    pub reader_selection_held: std::cell::Cell<bool>,

    /// A drag is hovering this editor, and the caret is showing where it would
    /// land.
    ///
    /// The ordinary caret is gated on focus, which a drag never gives the
    /// editor it is hovering — the focus stays wherever the drag began, often
    /// in a different editor entirely. So the one caret the writer actually
    /// needs to see, the one promising where the text will land, is exactly the
    /// one the focus gate hides. This overrides it for as long as the drag is
    /// overhead, and it does not blink: a drop target that flashes on and off
    /// reads as uncertainty about whether it will accept.
    pub drop_caret: bool,

    /// The last drag of a selection this editor started carried a cell
    /// selection (`SelectionKind::Cells`), a rectangle of a table's cells.
    ///
    /// Written by every drag start, and read only for a drop back into this
    /// same editor, which always follows a start here. Such a selection copies
    /// as a table of its cells while its removal only empties them, so a move
    /// would leave the emptied grid behind and put a copy of the table at the
    /// drop point: the editor refuses that drop (see
    /// `mouse::refuses_text_drop`). The drag payload cannot carry this itself
    /// without growing the public `EditorTextDrag`.
    pub drag_holds_cells: bool,

    /// The table cells the paint last drew whole, with the selection and the
    /// text they were read for (see [`EditorState::cursor_display`]).
    pub selected_cells_memo: Option<SelectedCellsMemo>,

    /// Counts the cell selections this editor has made through
    /// [`EditorState::select_cell_range`] and
    /// [`EditorState::select_table_cell`].
    ///
    /// Such a selection changes neither the text nor either end of the
    /// cursor, so without it `selected_cells_memo` would keep painting the
    /// selection it replaced. Every cell selection goes through those two
    /// methods for that reason, never through the cursor directly.
    pub cell_selections_made: u64,

    /// When `true` (**the default**), moving the caret reveals it inside any
    /// *enclosing* scroll area (via `EventContext::ensure_visible`) — the
    /// standard editor "caret stays on screen while you type / navigate"
    /// behaviour. It fires only on a caret *move*, never on a plain wheel /
    /// scrollbar scroll, so the reader can still scroll freely away from the
    /// caret and the view stays put until the caret next moves.
    ///
    /// This matters most for a document editor that **grows** to its content
    /// with its own scroll suppressed (a flowing page inside an outer
    /// `ScrollArea`): there the editor's *internal* caret-visibility is a no-op
    /// (it shows all its content), so the enclosing page-follow is the only
    /// thing that keeps the caret visible. Set
    /// [`RichTextEditor::follow_caret_in_page(false)`](crate::rich_text::RichTextEditor::follow_caret_in_page)
    /// for the rare case where the surrounding page must never move on a caret
    /// change. See `chase_caret_into_view`.
    pub follow_caret_in_page: bool,

    /// Whether the host window is currently active (`focused AND not
    /// occluded`). Mirrored from `BuildContext::window_active_signal` by an
    /// effect in `RichTextEditor::build` (the frame-loop `tick` has no context,
    /// so it can't observe the signal itself). Gates the caret alongside
    /// `has_focus`: the caret is hidden whenever the window is inactive, the
    /// universal desktop convention. Starts `true` to match the tree's initial
    /// window-active value.
    pub window_active: bool,

    /// Reactive mirror of `has_focus`, kept in lockstep by the
    /// `on_focus` handler. Exposed so the composing
    /// `RichTextEditor` shell can pass it into
    /// `RichTextEditorStyle::make_body` and drive a focus-aware
    /// border without polling.
    pub focus_signal: Signal<bool>,

    /// The wrapper widget's own id, stashed on every build so a held
    /// [`EditorHandle`](super::EditorHandle) can move keyboard focus back to the
    /// editor (e.g. a find banner returning focus to the prose on Escape). The
    /// wrapper is the `.focusable(true)` node, so `request_focus` on it lands
    /// exactly where a click would.
    pub self_id: Option<teksilo_core::widget_id::WidgetId>,

    /// The node's activation signal, stashed on every build so code with no
    /// context of its own can tell an on-screen editor from one parked dormant
    /// in a tab that is not selected.
    ///
    /// Dormancy is **not** visible in the engine: `has_full_layout` is set once
    /// and never cleared, so an editor that laid out and was then parked still
    /// answers "I have a layout" and would happily locate an offset nobody can
    /// see. `reveal_range` reads this to keep its promise that `false` means
    /// nothing was requested — a caller holding several editors over one
    /// document takes the first `true` as the answer, and a dormant one that
    /// lies costs the reader the scroll. `None` only before the first build,
    /// where there is no layout to reveal in anyway.
    pub activation: Option<Signal<bool>>,

    /// Sticky preferred X for vertical navigation. Set
    /// the first time Up/Down/PageUp/PageDown is pressed, preserved
    /// across further vertical presses so the cursor keeps trying to
    /// land on the same visual column even when crossing short
    /// lines. Cleared on any horizontal or edit action.
    pub preferred_x: Option<f32>,

    /// Which side of a soft-wrap boundary the caret renders at. Only
    /// has an effect when `cursor.position()` happens to be a wrap
    /// boundary (the same character offset appears at the end of one
    /// display line and the start of the next). Default is
    /// `Downstream`, which matches the pre-affinity behavior:
    /// end-of-previous-line placement. Mouse clicks set it from
    /// `HitTestResult::affinity`; vertical navigation
    /// (Up/Down/PageUp/PageDown/Home/End) re-derives it via the
    /// typesetter's hit-test after the move; edits, Left/Right, and
    /// programmatic cursor mutations reset to `Downstream`.
    ///
    /// Stored on `EditorState` rather than on `TextCursor` because
    /// affinity is a display concern that requires the layout engine
    /// to interpret — see `docs/architecture.md` / the design rationale
    /// in the commit message that introduced this field.
    pub cursor_affinity: CursorAffinity,

    /// The affinity the cursor signals were last published with. A caret
    /// at a soft-wrap boundary keeps its offset when only its affinity
    /// flips, yet it is drawn on the other line, so `sync_cursor_signals`
    /// needs it to know that an unchanged offset is still a change a
    /// repaint must see.
    pub synced_cursor_affinity: CursorAffinity,

    /// The selection shape the cursor signals were last published with. A
    /// whole-cell selection (Ctrl+A in a cell, twice) keeps the offset and
    /// the anchor of the text selection it grows from, yet it paints the
    /// cell, so an unchanged offset says nothing about the paint.
    pub synced_selection_kind: teksilo_text::text_document::SelectionKind,

    /// Caret blink phase. Wall-clock driven, so the visible rhythm stays
    /// locked to real seconds no matter how the frame scheduler behaves.
    /// Shared with the other text surfaces — see
    /// [`common::editor_runtime::CaretBlink`](crate::common::editor_runtime::CaretBlink).
    pub blink: CaretBlink,

    /// Shared handle into `WidgetTree::frame_tick_requested`. Stashed
    /// here so the frame-tick effect can chain-request another tick
    /// (blink, drag auto-scroll) without needing mutable access to
    /// the tree.
    pub frame_request: Option<Rc<std::cell::Cell<bool>>>,

    /// Shared handle into `WidgetTree::pending_wake_at`. Used by the
    /// caret blink path to schedule a one-shot 500 ms wake-up instead
    /// of keeping the frame loop pumping at the OS's max rate.
    pub frame_wake_at: Option<Rc<std::cell::Cell<Option<std::time::Instant>>>>,

    // Shared-document event routing: each editor subscribes via
    // `on_change` and buffers events in its own queue. The
    // `_event_subscription` field is kept alive by the state so
    // dropping the state unregisters the callback.
    pub event_queue: Arc<Mutex<VecDeque<DocumentEvent>>>,
    pub _event_subscription: Subscription,

    // Resource caches.
    pub image_cache: ImageCache,

    // --- M8b editor preset state (unused by read-only preset) ----------
    /// Accumulates typed characters within a single frame, flushed as
    /// one `cursor.insert_text(batch)` at the start of the next
    /// `frame_loop::tick`. Batching matches the godot reference, and collapses
    /// a burst of keystrokes into a single `ContentsChanged` event so
    /// incremental relayout and debounced `text_changed` emission stay
    /// O(burst) instead of O(keystrokes).
    pub pending_chars: String,
    /// How many of [`Self::pending_chars`] came down each input route: typed,
    /// or committed by the input system (and from which part of it).
    ///
    /// A count per route rather than one label on the batch, because every
    /// route pushes into the same string and the frame loop flushes it as a
    /// unit. A single label would have to pick one for a mixed batch, and while
    /// mixing is unlikely (an active IME swallows the raw keys), a count that is
    /// exact never has to be reasoned about again.
    ///
    /// Flushed with the batch. See [`Self::report_pending_arrivals`].
    pub pending_arrivals: PendingArrivals,

    /// The input method's composition, shown in the document as transient
    /// edits, which no undo history records. Its range is the document's to
    /// say (`TextDocument::transient_range`): any recorded write reverts it.
    /// See [`Composition`].
    pub composition: Composition,

    /// What the platform's input system writes through and reads back: the
    /// journal of the document's changes, the batch of its writes, the
    /// styled stretches of its composition. See `common::input_editor`.
    pub input_system: crate::common::input_editor::InputSystemState,

    /// Document position (scalar-indexed caret offset) of the most recent
    /// [`chase_caret_into_view`](super::keyboard::chase_caret_into_view). The
    /// page-follow chase reveals the caret only when it actually *moves*: a
    /// repeat call at the same position (IME preedit churn on Linux, a no-op
    /// nav key, a redundant click) is skipped so it can't yank the page back
    /// after the user has deliberately scrolled the caret off-screen.
    pub last_chase_pos: Option<usize>,

    /// Window-space `y` of the caret at the most recent **pinned** chase, used
    /// to extend the `last_chase_pos` dedup while typewriter scrolling is on.
    ///
    /// Position alone is not enough for a pin: a reflow — a soft-wrap change, a
    /// typography or zoom change, a window resize — moves the caret's *rect*
    /// while its document offset stands still, and a pin that skipped those
    /// would silently drift off its line and stay there.
    pub last_chase_y: Option<f32>,

    /// Typewriter scrolling: where to pin the caret line in the enclosing scroll
    /// area, as a fraction of the viewport height (`0.5` = centred). `None`
    /// (default) leaves the plain minimal-reveal follow in charge. Set from
    /// [`RichTextEditor::typewriter`](crate::rich_text::RichTextEditor::typewriter).
    pub typewriter: Option<f32>,

    /// What the Tab key does: a mode of the host, like `typewriter`, rather
    /// than a dimension of the construction preset. Set from
    /// [`RichTextEditor::tab_key`](crate::rich_text::RichTextEditor::tab_key).
    pub tab_key: crate::common::editor_runtime::TabKey,

    /// Bumped by every change of the command filter or of `tab_key` on a
    /// mounted editor. The body binds it at `AccessibilityOnly`, because the
    /// description that says how to leave the editor depends on both, and
    /// neither changes the document. The frame tick also bumps it to publish
    /// a selection the walk held back (`reader_selection_held`).
    pub a11y_policy_version: Signal<u64>,

    /// Bumped by every change of the size or the typography the text is set
    /// in that edits nothing: the font size scale and the default typography
    /// (see [`bump_typesetting`](Self::bump_typesetting)). A body as wide as
    /// its text binds it at `Relayout`, because a change of either moves that
    /// width and `document_version`, which means the document changed, stays.
    pub typesetting_version: Signal<u64>,

    /// Bumped by every change to how this view **draws** the text that neither
    /// edits the document nor moves its layout: today, the caret fade (see
    /// [`bump_paint`](Self::bump_paint)). The body binds it at `RepaintOnly`.
    /// Without it such a change would wait for an unrelated repaint, since the
    /// signals the body already watches (the document, the caret, the scroll)
    /// all stay put.
    pub paint_version: Signal<u64>,

    /// Whether the caret was last placed by the **pointer**. While set, the
    /// typewriter pin stands down and the click position becomes the new
    /// resting place; the next keystroke clears it and pinning resumes.
    ///
    /// Every well-regarded typewriter implementation converges on this rule
    /// (Ulysses' "Variable", the CodeMirror plugins' `movedByMouse`, Sublime's
    /// trigger list, VS Code's `cursorSurroundingLinesStyle`), and the editors
    /// that omit it — Typora, Zettlr — carry open bugs about the view fighting
    /// the mouse and about drag-selection becoming unusable.
    pub mouse_anchored: bool,

    /// Last IME candidate-window rectangle reported to the platform via
    /// [`report_ime_cursor_area`](super::keyboard::report_ime_cursor_area).
    /// Reporting is deduped against this: re-sending an unchanged area is not
    /// only wasted work but, on some winit IME backends (ibus/fcitx), echoes
    /// back a fresh empty `Ime::Preedit` — a self-sustaining feedback loop.
    pub last_ime_area: Option<teksilo_canvas::Rect>,

    /// Coalescing window for `text_changed` / `format_changed` /
    /// `undo_redo_changed`. Starts already-expired so the first frame
    /// publishes `can_undo`/`can_redo` without a 150 ms wait. Shared with the
    /// other text surfaces — see
    /// [`common::editor_runtime::Debounce`](crate::common::editor_runtime::Debounce).
    pub debounce: Debounce,

    /// Set whenever the document mutated this frame (insert, delete,
    /// format). Drained once the debounce timer crosses 150 ms —
    /// observers read the `document_version` signal `drain_events`
    /// already bumped, since the typed `on_text_changed` emission is
    /// still Phase B (see `frame_loop::tick`). Distinct from
    /// `pending_format_changed` so a pure-format edit doesn't pretend
    /// text changed.
    pub pending_text_changed: bool,
    pub pending_format_changed: bool,

    /// Bold, Italic, Underline or Strikethrough toggled on the collapsed
    /// caret, for the text typed next there. See [`super::typing_format`].
    pub typing_format: Option<super::typing_format::TypingFormat>,

    /// Latest `(can_undo, can_redo)` pair from a `DocumentEvent::UndoRedoChanged`
    /// arriving during `drain_events`. Debounced alongside text/format
    /// changes so rapid typing doesn't hammer toolbar observers.
    pub pending_undo_redo: Option<(bool, bool)>,

    /// Active drag-select session state. `Idle` when no primary button is
    /// held; `Selecting` while the user is extending a selection with the
    /// pointer, with a cached auto-scroll velocity for when the pointer
    /// approaches the viewport edges.
    pub drag_state: DragState,

    /// In-process rich clipboard fragment captured by the last Ctrl+C /
    /// Ctrl+X. On paste the HTML payload is inspected for
    /// `rich_clipboard_marker`; on a match the fragment is reinserted
    /// to preserve formatting, otherwise the clipboard's own payload is
    /// parsed. Plain-text equality alone is not sufficient because two
    /// different apps can publish identical plain text with different
    /// formatting; the embedded marker disambiguates.
    pub rich_clipboard_fragment: Option<DocumentFragment>,
    /// Plain-text form of the same copy, and the fallback identity check on a
    /// clipboard backend that could not carry the marker.
    ///
    /// Set **only** when the copy found no HTML payload on the clipboard
    /// afterwards, which is how a backend inheriting the default `set_html`
    /// body announces itself. On a backend that does carry HTML this stays
    /// `None`, because there the marker is the identity and text equality is
    /// ambiguous: another application can publish the same words with different
    /// formatting, and matching on them would paste this editor's stale
    /// formatting onto somebody else's text.
    pub rich_clipboard_plain: Option<String>,
    /// Opaque token embedded as an HTML comment in the clipboard HTML
    /// payload of the most recent copy/cut. Regenerated on every copy,
    /// so stale markers from a previous session or a cleared state
    /// never match.
    pub rich_clipboard_marker: Option<String>,

    /// Ctrl+A escalation ladder position. See `keyboard.rs`: when the
    /// caret is inside a table cell the ladder climbs through 4 levels
    /// (paragraph → cell → table → document); outside a table it is a
    /// single-shot `SelectionType::Document` and stays at 0. Reset to 0
    /// by any non-SelectAll key action (matching the godot reference).
    pub select_all_level: u8,

    /// Cached flow snapshot used by the accessibility pass. The
    /// `Widget::accessibility` walk hands each block to the shared
    /// text-run emitter, which emits `Role::TextRun` children
    /// directly under the editor's node (a heading, a blockquote, a
    /// list item and a table cell keep their nodes in between, see
    /// `body/flow_walk.rs`); the snapshot itself
    /// doesn't change between rebuilds triggered by focus / resize,
    /// so caching it avoids re-walking the document tree.
    /// Invalidated from `drain_events` when a `ContentsChanged` or
    /// `FormatChanged` event arrives.
    pub accessibility_flow_snapshot: RefCell<Option<teksilo_text::text_document::FlowSnapshot>>,

    /// The `Role::Link` nodes the last accessibility walk emitted, with each
    /// link's destination, so an assistive technology's Click on one follows
    /// it. Replaced by every real walk, as `synthetic_to_element` is.
    pub link_nodes: RefCell<std::collections::HashMap<teksilo_core::accesskit::NodeId, String>>,

    /// Each `Role::Link` node the last real walk emitted, with the range of
    /// the view's text it covers, so an assistive technology's Focus on a
    /// link makes it the link stop Tab would. Replaced by every real walk.
    pub link_ranges:
        RefCell<std::collections::HashMap<teksilo_core::accesskit::NodeId, (usize, usize)>>,

    /// Per-synthetic-NodeId lookup table populated during the
    /// accessibility walk. Maps each emitted `Role::TextRun` NodeId
    /// to its text-document element_id, absolute-document
    /// character start, and run text. Used by the
    /// `on_access_action_request` handler to convert AccessKit
    /// `SetTextSelection` requests (which reference TextRun NodeIds
    /// and in-run character indices) back into document-absolute
    /// cursor positions.
    pub synthetic_to_element:
        RefCell<std::collections::HashMap<teksilo_core::accesskit::NodeId, SyntheticElementRef>>,

    /// Callback invoked on a Primary-click whose hit lands on a
    /// `HitRegion::Link`. Installed via
    /// [`RichTextEditor::on_link_activated`](super::RichTextEditor::on_link_activated).
    /// `Rc` rather than `Box` so the mouse handler can clone it out
    /// of the state borrow to invoke — running the callback itself
    /// with `state.borrow()` held would deadlock if the handler calls
    /// back into the widget's API.
    pub on_link_activated:
        Option<std::rc::Rc<dyn Fn(&str, &mut teksilo_core::widget::EventContext)>>,
    /// Asked for an image's bytes when the document has no resource under that
    /// name — see [`super::RichTextEditor::on_image_missing`].
    pub image_resolver: Option<super::image_cache::ImageResolver>,
    /// Where the selected image was last painted, so a press can tell whether it
    /// landed on one of its handles. A `RefCell` because the paint pass writes
    /// it while other fields of this struct are mutably borrowed beside it, and
    /// the value is not `Copy` (it names the picture).
    pub selected_image: RefCell<Option<SelectedImageRect>>,
    /// The rect a resize drag is currently proposing, drawn as an outline. The
    /// document is left alone until the pointer is released: relaying out the
    /// whole block on every pointer move would make a drag on a long scene
    /// stutter, for a preview an outline shows just as well.
    pub resize_preview: std::cell::Cell<Option<[f32; 4]>>,
    /// Called with the paths of files dropped on the editor — see
    /// [`super::RichTextEditor::on_files_dropped`].
    pub on_files_dropped:
        Option<std::rc::Rc<dyn Fn(&[std::path::PathBuf], &mut teksilo_core::widget::EventContext)>>,
    /// Called when a resize drag ends — see
    /// [`super::RichTextEditor::on_image_resized`].
    pub on_image_resized:
        Option<std::rc::Rc<dyn Fn(&super::ImageResize, &mut teksilo_core::widget::EventContext)>>,
    /// Callback invoked on a Primary-click whose hit lands on a
    /// `HitRegion::Image`. Same Rc / borrow-release convention as
    /// [`on_link_activated`](Self::on_link_activated).
    pub on_image_activated: Option<
        std::rc::Rc<dyn Fn(&super::ImageActivation, &mut teksilo_core::widget::EventContext)>,
    >,
    /// The inline suggestion an application set after the caret, the
    /// callbacks it takes, and what was last announced of it. See
    /// [`super::inline_suggestion`].
    pub inline_suggestion: super::inline_suggestion::SuggestionState,
    /// Speaks to the screen reader from where no context reaches (the paint
    /// pass announces an inline suggestion as it appears). Stashed at build.
    pub announcer: Option<teksilo_core::AnnouncerHandle>,
}

/// Per-synthetic-NodeId element reference populated during the
/// rich text editor's accessibility walk. Lets the
/// `on_access_action_request` handler convert an AccessKit
/// `TextSelection` (TextRun NodeId + character index within run)
/// back into a document-absolute cursor position.
#[derive(Debug, Clone)]
pub struct SyntheticElementRef {
    /// Stable element id in text-document.
    pub element_id: u64,
    /// Absolute character position of the run's first character
    /// within the full document.
    pub absolute_start: usize,
    /// The run's text, its paragraph break excluded, cached so the handler
    /// can clamp a character index to the run's characters without
    /// re-querying the document. Empty for a list marker's run, which holds
    /// no character of the document, so a caret put on it lands at
    /// `absolute_start`, its item's start.
    pub text: String,
}

/// Drag-select session lifecycle. Plain `cursor.set_position(hit,
/// KeepAnchor)` handles both text and rectangular cell selection — the
/// cell case falls out automatically from `TextCursor::selection_kind()`
/// at [../text-document/crates/public_api/src/cursor.rs:1200].
// No longer `Copy`: `ResizingImage` names the picture it is resizing, and the
// release has to report that name. Every reader clones or matches by reference.
#[derive(Debug, Clone, PartialEq)]
pub enum DragState {
    Idle,
    Selecting {
        /// Per-second scroll velocity requested by the near-edge
        /// auto-scroll ramp. Applied by the frame loop on every tick.
        auto_scroll_v_per_s: f32,
    },
    /// A press landed inside the existing selection.
    ///
    /// Whether that press is a click (which collapses the selection onto it)
    /// or the beginning of a drag of the selected text cannot be known until
    /// the pointer either moves past the threshold or is released — so the
    /// selection is left standing until it says which. Collapsing eagerly on
    /// press is what makes a selection impossible to pick up: the text is gone
    /// from the selection before the drag can carry it.
    PendingTextDrag {
        /// Press position in widget coordinates, for the movement threshold.
        origin: [f32; 2],
    },
    /// Dragging a corner handle of the selected inline image.
    ///
    /// Deliberately not a variant of `Selecting`: the two share a pointer
    /// gesture and nothing else. A resize never moves the caret, never
    /// auto-scrolls, and ends by reporting a size rather than by leaving a
    /// selection behind.
    ResizingImage {
        /// The image being resized, so the release can name it.
        name: String,
        /// Its `U+FFFC`'s document offset — the identity, since a document may
        /// hold one picture in several places.
        offset: usize,
        /// The image's rect when the drag began, in engine-local coordinates.
        /// Every frame's new size is derived from this rather than from the
        /// previous frame's, so rounding cannot accumulate over a long drag.
        origin: [f32; 4],
        /// The corner that was grabbed, as `(x, y)` unit multipliers: `(0, 0)`
        /// is top-left, `(1, 1)` bottom-right. The opposite corner is the one
        /// that stays put while the pointer moves.
        corner: (f32, f32),
    },
}

/// The selected inline image's on-screen rect, recorded by the paint pass.
///
/// The pointer handler needs the picture's geometry to know whether a press
/// landed on a resize handle — and a handle sits *outside* the image, so the
/// engine's own hit-test cannot answer it (it reports `HitRegion::Image` only
/// within the picture). The paint pass is the one place that already has both
/// the rect and the selection, so it writes what it saw.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedImageRect {
    /// The image's resource name, so a resize can report which picture it was.
    pub name: String,
    /// `[x, y, width, height]` in engine-local coordinates — the same space
    /// `to_engine_local` produces, so a pointer position compares directly.
    pub rect: [f32; 4],
    /// Document offset of the image's `U+FFFC`.
    pub offset: usize,
}

impl NoticeSource for EditorState {
    const WIDGET: &'static str = "RichTextEditor";

    fn notices(&self) -> &Notices {
        &self.notices
    }

    fn frame_request(&self) -> Option<&Rc<std::cell::Cell<bool>>> {
        self.frame_request.as_ref()
    }

    fn on_text_inserted(&self) -> Option<Rc<dyn Fn(crate::EditSource, usize)>> {
        self.on_text_inserted.clone()
    }

    fn on_change(&self) -> Option<Rc<dyn Fn()>> {
        self.on_change.clone()
    }
}

impl EditorState {
    /// Tell whoever is listening that `text` just arrived through `source`.
    ///
    /// **Call this beside the insertion, with the string that was inserted.**
    /// Not afterwards from a position delta: an insertion that replaces a
    /// selection moves the caret by a different number than it wrote, and a
    /// consumer counting characters wants the second.
    ///
    /// Empty insertions report nothing — there is no such thing as zero
    /// characters arriving, and a consumer would have to filter them out again.
    pub fn report_inserted(&self, source: crate::EditSource, text: &str) {
        self.report_inserted_chars(source, text.chars().count());
    }

    /// Tell format observers (a toolbar's Bold toggle) to read the caret's
    /// format again, when it changed with no document event to say so.
    pub fn bump_format_version(&self) {
        self.format_version
            .set(self.format_version.get().wrapping_add(1));
    }

    /// As [`Self::report_inserted`], for a caller that counted as it went.
    ///
    /// Zero reports nothing — there is no such thing as zero characters
    /// arriving, and a consumer would only have to filter it out again.
    pub fn report_inserted_chars(&self, source: crate::EditSource, chars: usize) {
        if chars == 0 || self.input_system.batch.defer_arrival(source, chars) {
            return;
        }
        self.queue_notice(Notice::TextInserted(source, chars));
    }

    /// Queue a report for the application's callbacks, if it installed the one
    /// it is for, and ask for a frame, whose tick delivers whatever the code
    /// that queued it did not.
    fn queue_notice(&self, notice: Notice) {
        let wanted = match notice {
            Notice::TextInserted(..) => self.on_text_inserted.is_some(),
            Notice::Changed => self.on_change.is_some(),
        };
        if !wanted {
            return;
        }
        self.notices.push(notice, self.frame_request.as_ref());
    }

    /// Report every route's share of the pending batch, which the caller has
    /// just inserted. See [`Self::pending_arrivals`].
    pub fn report_pending_arrivals(&mut self) {
        let mut arrivals = std::mem::take(&mut self.pending_arrivals);
        arrivals.flush(|source, chars| self.queue_notice(Notice::TextInserted(source, chars)));
    }

    /// Whether the system's Writing Tools may act on this editor now: read its
    /// text and replace it. `false` while the application has turned them off
    /// with [`RichTextEditor::writing_tools`](super::RichTextEditor::writing_tools).
    ///
    /// The question a platform bridge asks before letting a Writing Tools
    /// session start; the editor's own editing does not depend on it.
    pub(crate) fn writing_tools_allowed(&self) -> bool {
        self.writing_tools.get()
    }

    /// Whether Tab and Shift+Tab edit here (next cell, indent, nest, a
    /// literal tab) rather than move focus. The one predicate the keys and
    /// the accessibility description both ask, so the hint and the key
    /// cannot drift.
    /// Whether the links are stops inside the editor: Tab selects the next
    /// one and Shift+Tab the previous one, and each is named the editor's
    /// active descendant while selected. Only in an editor that leaves Tab to
    /// focus traversal because its filter takes no edits (a viewer) and that
    /// follows links; `TabKey::MoveFocus` turns the stops off.
    pub(crate) fn links_are_stops(&self) -> bool {
        !self.tab_consumed()
            && self.tab_key == crate::common::editor_runtime::TabKey::Edit
            && self.on_link_activated.is_some()
    }

    pub(crate) fn tab_consumed(&self) -> bool {
        self.tab_key == crate::common::editor_runtime::TabKey::Edit
            && self
                .policy
                .command_filter
                .accepts(super::policy::EditCommandKind::NavigateTableCell)
    }

    /// Tell the accessibility walk that the policy it describes changed, or
    /// that a selection it held back is due (see
    /// [`reader_selection_held`](Self::reader_selection_held)).
    pub(crate) fn bump_a11y_policy(&self) {
        let v = self.a11y_policy_version.get();
        self.a11y_policy_version.set(v.wrapping_add(1));
    }

    /// Tell a body as wide as its text that the size or the typography of the
    /// text changed (see [`typesetting_version`](Self::typesetting_version)).
    pub(crate) fn bump_typesetting(&self) {
        let v = self.typesetting_version.get();
        self.typesetting_version.set(v.wrapping_add(1));
    }

    /// Ask for a repaint of this view after a change only its paint pass
    /// reads (see [`paint_version`](Self::paint_version)).
    pub(crate) fn bump_paint(&self) {
        let v = self.paint_version.get();
        self.paint_version.set(v.wrapping_add(1));
    }

    pub fn new(
        document: TextDocument,
        engine: RichTextEngine,
        policy: PolicyBundle,
        wrap_mode: WrapMode,
    ) -> SharedState {
        let cursor = document.cursor();

        let event_queue = Arc::new(Mutex::new(VecDeque::<DocumentEvent>::new()));
        let subscription = {
            let queue = event_queue.clone();
            document.on_change(move |event| {
                if let Ok(mut q) = queue.lock() {
                    q.push_back(event);
                }
            })
        };

        let caret_visible = match policy.caret_policy {
            CaretPolicy::Hidden => Signal::new(false),
            CaretPolicy::StaticVisible => Signal::new(true),
            CaretPolicy::Blinking => Signal::new(true),
        };

        // Seed can_undo/can_redo with the document's current state so
        // toolbars wired via `bind_to` see the correct value before the
        // first debounce drain fires.
        let initial_can_undo = document.can_undo();
        let initial_can_redo = document.can_redo();

        let utf16 = DocumentUtf16::watching(&document);
        let input_system = crate::common::input_editor::InputSystemState::watching(&document);

        Rc::new(RefCell::new(Self {
            document,
            utf16,
            engine,
            cursor,
            policy,
            annotation_spans: Vec::new(),
            document_version: Signal::new(0),
            format_version: Signal::new(0),
            document_loaded_count: Signal::new(0),
            on_change: None,
            on_text_inserted: None,
            writing_tools: Prop::Static(true),
            has_selection: Signal::new(false),
            caret_visible,
            cursor_position: Signal::new(0),
            cursor_anchor: Signal::new(0),
            can_undo: Signal::new(initial_can_undo),
            can_redo: Signal::new(initial_can_redo),
            scroll_x: Signal::new(0.0),
            scroll_y: Signal::new(0.0),
            max_scroll_x: Signal::new(0.0),
            max_scroll_y: Signal::new(0.0),
            laid_out_height: Signal::new(0.0),
            laid_out_width: std::cell::Cell::new(None),
            viewport_ratio_x: Signal::new(1.0),
            viewport_ratio_y: Signal::new(1.0),
            scroller: Rc::new(RefCell::new(KineticScroller::new(OverscrollStyle::Clamp))),
            viewport_width: 0.0,
            viewport_height: 0.0,
            viewport_origin: teksilo_canvas::Point::ZERO,
            node_origin: teksilo_canvas::Point::ZERO,
            input_tokens: teksilo_tokens::InputTokens::default(),
            pending_caret_reveal: false,
            needs_full_layout: true,
            last_relayout_block_id: None,
            content_dirty: true,
            pending_full_render: true,
            pending_recolor: false,
            pending_recolor_range: None,
            caret_highlight: None,
            caret_highlight_active: false,
            caret_dim: None,
            wrap_mode,
            show_highlights: true,
            show_transient_edits: false,
            #[cfg(test)]
            full_layouts: std::cell::Cell::new(0),
            window_to_clip: false,
            visible_height: None,
            estimate_height_before_layout: false,
            widest_measured_width: 0.0,
            highlight_mask: HighlightMask::all(),
            last_text_color: None,
            follow_text_scale: true,
            font_size_scale: 1.0,
            last_font_scale: 1.0,
            last_cursor_color: None,
            last_selection_color: None,
            text_color_prop: None,
            caret_color_prop: None,
            selection_color_prop: None,
            background_prop: None,
            base_direction: teksilo_core::signal::Prop::Static(
                crate::text_base_direction::TextBaseDirection::Auto,
            ),
            last_code_block_bg: None,
            last_code_block_fg: None,
            last_link_fg: None,
            has_focus: false,
            link_stop: None,
            reader_view: std::cell::Cell::new(ReaderView::default()),
            reader_selection_held: std::cell::Cell::new(false),
            drop_caret: false,
            drag_holds_cells: false,
            selected_cells_memo: None,
            cell_selections_made: 0,
            follow_caret_in_page: true,
            window_active: true,
            focus_signal: Signal::new(false),
            self_id: None,
            activation: None,
            event_queue,
            _event_subscription: subscription,
            image_cache: ImageCache::new(),
            preferred_x: None,
            cursor_affinity: CursorAffinity::default(),
            synced_cursor_affinity: CursorAffinity::default(),
            synced_selection_kind: teksilo_text::text_document::SelectionKind::None,
            blink: CaretBlink::new(),
            frame_request: None,
            frame_wake_at: None,
            pending_chars: String::new(),
            pending_arrivals: PendingArrivals::default(),
            notices: Notices::default(),
            composition: Composition::default(),
            input_system,
            last_chase_pos: None,
            last_chase_y: None,
            typewriter: None,
            tab_key: crate::common::editor_runtime::TabKey::Edit,
            a11y_policy_version: Signal::new(0),
            typesetting_version: Signal::new(0),
            paint_version: Signal::new(0),
            mouse_anchored: false,
            last_ime_area: None,
            // `Debounce::new` starts already-expired so the first tick
            // flushes initial state instead of waiting out a window.
            debounce: Debounce::new(),
            pending_text_changed: false,
            pending_format_changed: false,
            typing_format: None,
            pending_undo_redo: None,
            drag_state: DragState::Idle,
            rich_clipboard_fragment: None,
            rich_clipboard_plain: None,
            rich_clipboard_marker: None,
            on_link_activated: None,
            image_resolver: None,
            selected_image: RefCell::new(None),
            resize_preview: std::cell::Cell::new(None),
            on_files_dropped: None,
            on_image_resized: None,
            on_image_activated: None,
            inline_suggestion: Default::default(),
            announcer: None,
            select_all_level: 0,
            accessibility_flow_snapshot: RefCell::new(None),
            link_nodes: RefCell::new(std::collections::HashMap::new()),
            link_ranges: RefCell::new(std::collections::HashMap::new()),
            synthetic_to_element: RefCell::new(std::collections::HashMap::new()),
        }))
    }

    /// Adopt `bounds` as the body's viewport — the single writer of
    /// `viewport_origin` / `viewport_width` / `viewport_height`.
    ///
    /// Called from BOTH `RichTextEditorBody::place_children` (the authority —
    /// layout runs before paint, so the engine is sized before the first
    /// `layout_full` ever runs) and `RichTextEditorBody::paint` (an idempotent
    /// echo, for any path that paints without a preceding layout). Calling it
    /// twice in a frame is safe: the second call sees no change and does nothing.
    ///
    /// **The four side effects must stay welded together.** `viewport_width` /
    /// `viewport_height` are themselves the change detector, so a caller that
    /// writes them *without* also pushing `engine.set_viewport` +
    /// `needs_full_layout` blinds every later caller: the engine then runs its
    /// first `layout_full` against an uninitialised viewport, wraps the text at a
    /// degenerate width, and — because `needs_full_layout` is cleared afterwards
    /// — keeps that broken layout forever. Keep the write and its consequences in
    /// this one place.
    ///
    /// Returns `true` if the viewport size actually changed.
    pub fn sync_viewport(&mut self, bounds: teksilo_canvas::Rect) -> bool {
        self.viewport_origin = teksilo_canvas::Point::new(bounds.x, bounds.y);
        // Unconditional, unlike the engine write below: installing the scroll
        // behaviour replaces the scroller object, so an extent published only
        // on a size *change* would be lost at the next rebuild and never come
        // back on a surface nobody resizes.
        self.scroller
            .borrow_mut()
            .set_viewport(teksilo_canvas::Vec2::new(bounds.width, bounds.height));
        let changed = (self.viewport_width - bounds.width).abs() > 0.5
            || (self.viewport_height - bounds.height).abs() > 0.5;
        if changed {
            // A viewport that got smaller can leave the caret outside it — the
            // on-screen keyboard opening under a focused editor is the case that
            // makes this a correctness matter rather than a nicety. Recorded
            // rather than acted on: the shrink forces a relayout, and the caret
            // cannot be revealed against a layout that has not run yet.
            self.pending_caret_reveal |= bounds.width < self.viewport_width - 0.5
                || bounds.height < self.viewport_height - 0.5;
            self.viewport_width = bounds.width;
            self.viewport_height = bounds.height;
            self.engine.set_viewport(bounds.width, bounds.height);
            self.needs_full_layout = true;
        }
        changed
    }

    /// Publish [`laid_out_height`](Self::laid_out_height) from the engine's
    /// current layout. Call after anything that lays the text out; a no-op when
    /// the height did not move, so the binding only fires on a real change.
    pub fn publish_laid_out_height(&self) {
        if self.engine.has_full_layout() {
            self.laid_out_width.set(Some(self.engine.layout_width()));
            self.laid_out_height
                .set_if_changed(self.engine.content_height());
        }
    }

    /// The sessions this view actually renders: its [`highlight_mask`](Self::highlight_mask),
    /// or nothing at all when `show_highlights` is off (the master switch a bare preview flips
    /// to stay clean).
    pub fn effective_mask(&self) -> HighlightMask {
        if self.show_highlights {
            self.highlight_mask.clone()
        } else {
            HighlightMask::none()
        }
    }

    /// Engine `font_scale` for this frame: a11y text scale (if followed) ×
    /// per-editor [`font_size_scale`](Self::font_size_scale). Clamped to the
    /// same band as [`teksilo_text::RichTextEngine::set_font_scale`].
    pub fn effective_font_scale(&self, text_scale: f32) -> f32 {
        let a11y = if self.follow_text_scale {
            text_scale
        } else {
            1.0
        };
        (a11y * self.font_size_scale).clamp(0.1, 10.0)
    }

    /// Snapshot the document's flow in this view's highlight flavor — only the sessions
    /// [`effective_mask`](Self::effective_mask) admits. Every full-layout / a11y snapshot pull
    /// routes through here, so a bare view never observes the document's highlighting and two
    /// panes over one document can differ. (A11y correctness rides on the fact that paint-only
    /// sessions — find, spell — never touch the text fragments the AT tree reads; only
    /// metric-affecting sessions, e.g. syntax bold, reach it.)
    ///
    /// A view that does not show the document's transient edits (see
    /// [`shows_transient_edits`](Self::shows_transient_edits)) snapshots the
    /// document as recorded.
    pub fn flow_snapshot(&self) -> teksilo_text::text_document::FlowSnapshot {
        let mask = self.effective_mask();
        if self.shows_transient_edits() {
            self.document.snapshot_flow_masked(&mask)
        } else {
            self.document.snapshot_recorded_flow_masked(&mask)
        }
    }

    /// The snapshot the accessibility tree is built from — same masked flavor as
    /// [`flow_snapshot`](Self::flow_snapshot), but without the paint-only overlay
    /// (`paint_highlights`). The AT walk reads the fragments and their geometry
    /// and never the overlay, so this is byte-identical for its purposes while
    /// skipping the per-block `extract_paint_spans` work — the dominant cost of
    /// rebuilding the a11y tree over a document carrying a spell-checker's tens
    /// of thousands of ranges. (Metric sessions still split fragments here, so a
    /// syntax-bold run is reported to the reader exactly as before.)
    pub fn flow_snapshot_for_a11y(&self) -> teksilo_text::text_document::FlowSnapshot {
        let mask = self.effective_mask();
        if self.shows_transient_edits() {
            self.document.snapshot_flow_masked_no_paint(&mask)
        } else {
            self.document.snapshot_recorded_flow_masked_no_paint(&mask)
        }
    }

    /// Whether this view's layout shows the document's transient edits, or the
    /// document as recorded, as a revert would leave it: the transient edits
    /// while they are this view's own composition, or always with the host's
    /// override (`RichTextEditor::show_transient_edits`); see
    /// [`shows_transient_edits`](crate::common::composition::shows_transient_edits).
    /// It is the flavour the layout was built in, kept on the engine, which pulls
    /// its incremental snapshots itself, and changed only by
    /// [`sync_transient_flavour`](Self::sync_transient_flavour) before a layout,
    /// so that what the view draws and maps always matches what it laid out.
    ///
    /// A view that shows the recorded document lays out recorded positions,
    /// while its cursor, like every cursor of the document, stands in the
    /// document as it is. The two meet at this view's edges and nowhere else:
    /// what it draws or reads out of the cursor goes through
    /// [`shown_selection`](Self::shown_selection) and
    /// [`shown_caret`](Self::shown_caret), and a position it reads off its own
    /// layout (a click, a touch handle, an assistive technology's selection)
    /// through [`document_position`](Self::document_position). With no
    /// transient edits outstanding all of them are the identity.
    ///
    /// Caret movement from the keyboard stays in the document's positions: a
    /// view takes keys only once it has focus, and the view an input method
    /// was composing in finishes its composition as it loses focus.
    pub fn shows_transient_edits(&self) -> bool {
        self.engine.shows_transient_edits()
    }

    /// Whether this view should lay out the document's transient edits now,
    /// by the rule [`shows_transient_edits`](Self::shows_transient_edits) states:
    /// what the next [`sync_transient_flavour`](Self::sync_transient_flavour)
    /// brings the layout to. Until then, what the view draws, maps and reads out
    /// follows the flavour its layout was built in.
    pub fn wants_transient_edits(&self) -> bool {
        crate::common::composition::shows_transient_edits(
            &self.composition,
            &self.document,
            self.show_transient_edits,
        )
    }

    /// Bring the engine's flavour in step with
    /// [`shows_transient_edits`](Self::shows_transient_edits), before a layout
    /// reads the document. Returns what the flip has to relay out, if it
    /// flipped with transient edits outstanding (see
    /// [`flip_relayout`](crate::common::composition::flip_relayout)): once as a
    /// composition starts or ends here, never per update.
    pub fn sync_transient_flavour(&mut self) -> Option<crate::common::composition::FlipRelayout> {
        let shows = self.wants_transient_edits();
        if self.engine.shows_transient_edits() == shows {
            return None;
        }
        self.engine.set_shows_transient_edits(shows);
        *self.accessibility_flow_snapshot.borrow_mut() = None;
        crate::common::composition::flip_relayout(&self.document)
    }

    /// The cursor's anchor and position in the text this view lays out: as
    /// they are, or where a revert puts them (see
    /// [`shows_transient_edits`](Self::shows_transient_edits)).
    pub fn shown_selection(&self) -> (usize, usize) {
        if self.shows_transient_edits() {
            (self.cursor.anchor(), self.cursor.position())
        } else {
            (
                self.cursor.recorded_anchor(),
                self.cursor.recorded_position(),
            )
        }
    }

    /// The cursor's position in the text this view lays out (see
    /// [`shown_selection`](Self::shown_selection)).
    pub fn shown_caret(&self) -> usize {
        if self.shows_transient_edits() {
            self.cursor.position()
        } else {
            self.cursor.recorded_position()
        }
    }

    /// Where `position`, one of the document's, is in the text this view lays
    /// out (see [`shows_transient_edits`](Self::shows_transient_edits)).
    ///
    /// One of the cursor's own ends (a touch handle stands at each) is placed
    /// as [`shown_selection`](Self::shown_selection) places it: a cursor's
    /// selection goes back as a whole, which at a place where text was only
    /// removed is not where a caret at the same offset would.
    pub fn shown_position(&self, position: usize) -> usize {
        if self.shows_transient_edits() {
            position
        } else if position == self.cursor.position() {
            self.cursor.recorded_position()
        } else if position == self.cursor.anchor() {
            self.cursor.recorded_anchor()
        } else {
            self.document.recorded_position(position)
        }
    }

    /// Where `shown`, a position read off this view's layout, is in the
    /// document (see [`shows_transient_edits`](Self::shows_transient_edits)).
    pub fn document_position(&self, shown: usize) -> usize {
        if self.shows_transient_edits() {
            shown
        } else {
            self.document.position_from_recorded(shown)
        }
    }

    /// The engine's hit test at `local` (widget-local, as
    /// [`RichTextEngine::hit_test`] takes it), its position one of the
    /// document's (see [`document_position`](Self::document_position)).
    pub fn hit_test(&self, local: teksilo_canvas::Point) -> Option<teksilo_text::HitTestResult> {
        let mut hit = self.engine.hit_test(local.x, local.y)?;
        hit.position = self.document_position(hit.position);
        Some(hit)
    }

    /// What the typesetter draws for the cursor: the caret, shown when
    /// `visible`, and the selection, table cells included.
    ///
    /// The cells are the ones the cursor's selection holds: a rectangle of
    /// them (Ctrl+A's second and third press in a table, Shift and an arrow at
    /// a cell's edge, a drag from one cell to another), or the whole of every
    /// table a text selection runs across. The typesetter paints each of them
    /// whole and leaves their text out of the text highlight. Given none, a
    /// cell selection that position and anchor do not describe was never
    /// painted: Ctrl+A in a table selected the cell, then the table, and
    /// looked as if it had selected the cell's paragraph each time.
    ///
    /// Read once per change of the selection or the text and kept in
    /// `selected_cells_memo`: the paint asks twice a frame, and the read
    /// walks the document when the selection holds a table.
    pub fn cursor_display(&mut self, visible: bool) -> teksilo_text::CursorDisplay {
        let (anchor, position) = self.shown_selection();
        teksilo_text::CursorDisplay {
            position,
            anchor,
            affinity: self.cursor_affinity,
            visible,
            selected_cells: self.selected_cells(),
        }
    }

    /// Select the rectangle of cells from `(start_row, start_col)` to
    /// `(end_row, end_col)` of the table `table_id`. The editor's cell
    /// selections go through here rather than through the cursor, so that
    /// the paint sees them (see `cell_selections_made`).
    pub fn select_cell_range(
        &mut self,
        table_id: usize,
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
    ) {
        self.cursor
            .select_cell_range(table_id, start_row, start_col, end_row, end_col);
        self.cell_selections_made = self.cell_selections_made.wrapping_add(1);
    }

    /// Select the one cell `(row, column)` of the table `table_id`, as
    /// [`select_cell_range`](Self::select_cell_range) selects a rectangle.
    pub fn select_table_cell(&mut self, table_id: usize, row: usize, column: usize) {
        self.cursor.select_table_cell(table_id, row, column);
        self.cell_selections_made = self.cell_selections_made.wrapping_add(1);
    }

    /// The `(table, row, column)` of every cell the selection holds, from
    /// `selected_cells_memo` while the selection and the text are the ones
    /// it was read for.
    ///
    /// `TextCursor::selected_cells` is not used: it names the cells of the
    /// first table a text selection runs across only, so a second table in
    /// the selection, or every table after the first in a whole-text Ctrl+A,
    /// was painted a line at a time, over its columns; and it looks each
    /// cell up among all of its table's cells, which made a frame over a
    /// selected table of a thousand cells take a tenth of a second.
    fn selected_cells(&mut self) -> Vec<(usize, usize, usize)> {
        use teksilo_text::text_document::SelectionKind;

        let key = SelectedCellsKey {
            revision: self.document.content_revision(),
            version: self.document_version.get(),
            anchor: self.cursor.anchor(),
            position: self.cursor.position(),
            cell_selections_made: self.cell_selections_made,
        };
        if let Some(memo) = &self.selected_cells_memo
            && memo.key == key
        {
            // Any move of the cursor drops a rectangle of cells, also one that
            // leaves both ends where they were, so that one is asked again. The
            // question is cheap with a rectangle standing: the document answers
            // it before it looks at any table.
            let still_valid = match &memo.rectangle {
                None => true,
                Some(range) => matches!(
                    self.cursor.selection_kind(),
                    SelectionKind::Cells(now) if now == *range
                ),
            };
            if still_valid {
                return memo.cells.clone();
            }
        }

        let (rectangle, cells) = match self.cursor.selection_kind() {
            SelectionKind::None => (None, Vec::new()),
            SelectionKind::Cells(range) => {
                let cells = cells_in(&range);
                (Some(range), cells)
            }
            SelectionKind::Mixed { .. } => (None, self.cells_of_tables_held()),
            // Text holds a whole table only when its two ends stand in two
            // different tables; anywhere else, walking the document for one
            // would find nothing.
            SelectionKind::Text => {
                let table_at = |at: usize| {
                    self.document
                        .cursor_at(at)
                        .current_table_cell()
                        .map(|cell| cell.table.id())
                };
                match (table_at(key.anchor), table_at(key.position)) {
                    (Some(one), Some(other)) if one != other => (None, self.cells_of_tables_held()),
                    _ => (None, Vec::new()),
                }
            }
        };
        self.selected_cells_memo = Some(SelectedCellsMemo {
            key,
            rectangle,
            cells: cells.clone(),
        });
        cells
    }

    /// Every cell of every table a text selection holds whole: each table
    /// whose first cell starts inside the selection, in the main text or in
    /// a quotation.
    fn cells_of_tables_held(&self) -> Vec<(usize, usize, usize)> {
        use teksilo_text::text_document::{CellRange, FlowElement};

        let (anchor, position) = (self.cursor.anchor(), self.cursor.position());
        let (start, end) = (anchor.min(position), anchor.max(position));
        let mut cells = Vec::new();
        for element in super::reading_order::ReadingOrder::of(&self.document) {
            let FlowElement::Table(table) = element else {
                continue;
            };
            let Some(first) = table
                .cell(0, 0)
                .and_then(|cell| cell.blocks().first().map(|block| block.position()))
            else {
                continue;
            };
            // Reading order is the order of the positions: no table after
            // this one starts inside the selection.
            if first >= end {
                break;
            }
            if first > start {
                let whole = CellRange {
                    table_id: table.id(),
                    start_row: 0,
                    start_col: 0,
                    end_row: table.rows().saturating_sub(1),
                    end_col: table.columns().saturating_sub(1),
                };
                cells.extend(cells_in(&whole));
            }
        }
        cells
    }

    /// Drain the local event queue, classifying events for the layout
    /// strategy. Returns `(had_events, pending_single_pos)`:
    /// `pending_single_pos` is `Some(pos)` only if every event in this
    /// batch was a `ContentsChanged { blocks_affected == 1 }` on the
    /// same block and `needs_full_layout` was already false — otherwise
    /// the frame loop uses `layout_full`.
    pub fn drain_events(&mut self) -> (bool, Option<usize>) {
        let mut had_events = false;
        let mut single_pos: Option<usize> = None;

        let drained: Vec<DocumentEvent> = {
            let mut q = self.event_queue.lock().expect("event queue mutex poisoned");
            q.drain(..).collect()
        };
        // A recorded write since the last drain (an undo, a format, the
        // application's own edit) reverted the composition, if one was shown.
        self.composition.reconcile(&self.document);

        // Invalidate the accessibility flow snapshot + synthetic-id
        // map whenever the document actually changes structure or
        // content. Format-only edits (FormatChanged) also
        // invalidate because a new bold run creates a new TextRun
        // node in the accessibility tree with a different
        // synthetic NodeId. The document_version bump at the end
        // of drain_events drives AccessibilityOnly binding
        // propagation, so the widget tree's a11y_dirty flag will
        // flip during process_state_changes in the same frame.
        let mut a11y_snapshot_dirty = false;
        let mut saw_format_change = false;
        let mut document_loaded_pulses = 0_u64;
        // Track genuine user edits vs programmatic loads/resets, so the
        // user `on_change` callback fires only when the *content* was edited
        // (not when `set_djot`/`set_markdown` repopulates the document).
        let mut saw_content_change = false;
        let mut saw_reset_or_load = false;
        for event in drained {
            had_events = true;
            match event {
                DocumentEvent::ContentsChanged {
                    position,
                    blocks_affected,
                    ..
                } => {
                    self.pending_text_changed = true;
                    a11y_snapshot_dirty = true;
                    saw_content_change = true;
                    if blocks_affected > 1 || self.needs_full_layout {
                        self.needs_full_layout = true;
                        single_pos = None;
                    } else if single_pos.is_some_and(|p| p != position) {
                        // A second single-block edit, somewhere else, in the same
                        // frame. Only one position can be relayouted incrementally
                        // and this loop used to keep whichever arrived last — which
                        // left the other block holding stale text and, worse, never
                        // ran the character-position shift for the blocks after it.
                        // Every later block then sat off by the dropped edit's
                        // length: clicking near the start of the next paragraph
                        // could not reach its first characters, and selecting the
                        // word just typed painted a phantom highlight of the same
                        // width in the paragraph below.
                        //
                        // Two events at the *same* position still coalesce — one
                        // relayout from the final document is exactly right. Only a
                        // genuine second site falls back, and a frame carrying two
                        // of those is rare enough not to matter: typing batches to
                        // one event per frame, and a multi-block edit already took
                        // the branch above.
                        self.needs_full_layout = true;
                        single_pos = None;
                    } else {
                        single_pos = Some(position);
                    }
                }
                DocumentEvent::FormatChanged { .. } => {
                    self.pending_format_changed = true;
                    saw_format_change = true;
                    a11y_snapshot_dirty = true;
                    self.needs_full_layout = true;
                    single_pos = None;
                }
                DocumentEvent::HighlightPaintChanged { position, length } => {
                    // A view with highlights off never shows paint highlights,
                    // so this event is a pure no-op for it: don't recolor, don't
                    // even dirty the AT snapshot (its clean snapshot is
                    // unaffected). This is the "zero work on a search keystroke"
                    // win for the bare preview pane.
                    if self.show_highlights {
                        // Paint-only highlight change: the shaping input is
                        // unchanged, so recolor the cached layout without a
                        // reshape/reflow. `tick` consumes `pending_recolor`.
                        //
                        // Accumulate BEFORE setting the flag: `pending_recolor` is what
                        // distinguishes "first change this frame" (adopt its extent) from
                        // "widen what is already accumulated".
                        self.pending_recolor_range = accumulate_recolor_range(
                            self.pending_recolor,
                            self.pending_recolor_range,
                            position,
                            length,
                        );
                        self.pending_recolor = true;
                        // Colors on TextRun nodes changed, so the AT snapshot is
                        // stale — but node identity is unaffected, so keep the
                        // synthetic→element id map (only invalidate the snapshot).
                        a11y_snapshot_dirty = true;
                        // Deliberately NOT setting needs_full_layout /
                        // pending_format_changed / pending_text_changed.
                    }
                }
                // A programmatic repopulation (`set_plain_text` / `clear` /
                // `set_djot` / `set_markdown` / `set_html`) is the ONLY thing
                // that queues `DocumentReset` — text-document emits it from
                // exactly four explicit sites, and never from an edit path.
                // So it, alone, is the reliable "this was a load, stay quiet"
                // signal for `on_change`.
                // So it, alone, is the reliable "this was a load, stay quiet"
                // signal for `on_change`.
                DocumentEvent::DocumentReset => {
                    self.pending_text_changed = true;
                    a11y_snapshot_dirty = true;
                    saw_reset_or_load = true;
                    self.needs_full_layout = true;
                    single_pos = None;
                }
                // Structural edits. These are emitted by text-document's
                // GENERIC post-mutation detectors (`check_block_count_changed`
                // / `check_flow_changed`), so they fire for genuine user edits
                // — pressing Enter, a backspace that merges two paragraphs, a
                // multi-paragraph paste, an AT `SetValue` — and must count as
                // content changes. Lumping them in with `DocumentReset` (they
                // once were) silently suppressed `on_change` for every edit
                // that changed the block count.
                //
                // A load stays suppressed regardless: it queues `DocumentReset`
                // in the SAME batch as any `BlockCountChanged` it triggers (and
                // emits no `FlowElements*` at all, because the reset paths call
                // `reset_cached_child_order`, which resyncs silently).
                DocumentEvent::FlowElementsInserted { .. }
                | DocumentEvent::FlowElementsRemoved { .. }
                | DocumentEvent::BlockCountChanged(_) => {
                    self.pending_text_changed = true;
                    a11y_snapshot_dirty = true;
                    saw_content_change = true;
                    self.needs_full_layout = true;
                    single_pos = None;
                }
                DocumentEvent::UndoRedoChanged { can_undo, can_redo } => {
                    // Stash for the frame loop's debounce drain — don't
                    // fire the signal mid-event so a burst of edits
                    // emits one `undo_redo_changed` per debounce window,
                    // not per keystroke.
                    self.pending_undo_redo = Some((can_undo, can_redo));
                }
                DocumentEvent::LongOperationFinished { .. } => {
                    document_loaded_pulses += 1;
                }
                // `TextInserted` is attribution, not layout: it says which
                // channel some text arrived through, alongside the
                // `ContentsChanged` that already told this state everything it
                // needs. This widget reports arrivals through its own
                // [`EditSource`](crate::EditSource) callback, which
                // knows the channel at the point of the keystroke rather than
                // inferring it from a document event.
                DocumentEvent::TextInserted { .. }
                | DocumentEvent::ModificationChanged(_)
                | DocumentEvent::LongOperationProgress { .. } => {}
            }
        }

        // Bump format_version once per batch if any event in the batch
        // was a FormatChanged. Multiple FormatChanged events in the
        // same frame collapse into a single pulse — observers see the
        // batched count, not per-event fires, which matches how the
        // paint pass already batches work.
        if saw_format_change {
            self.format_version
                .set(self.format_version.get().wrapping_add(1));
        }
        // Document-loaded pulses accumulate: a batch with two
        // LongOperationFinished events bumps by 2 so observers can
        // count imports correctly (rare but possible if two async
        // loads finish in the same tick).
        if document_loaded_pulses > 0 {
            self.document_loaded_count.set(
                self.document_loaded_count
                    .get()
                    .wrapping_add(document_loaded_pulses),
            );
            saw_reset_or_load = true;
        }

        if had_events {
            self.content_dirty = true;
            self.document_version
                .set(self.document_version.get().wrapping_add(1));
        }

        // Fire the user edit callback only for genuine user edits — not for
        // a programmatic load/reset (`set_djot`/`set_markdown` repopulate), and
        // not while an IME composition is still in progress: each intermediate
        // preedit keystroke (every CJK/Kana candidate change) mutates the
        // document through this same `ContentsChanged` path, but it is not yet
        // a settled edit. The composition is no longer live once it is
        // committed, cancelled, ended by its empty update or reverted by a
        // recorded write, so gating on it fires `on_change` exactly once for
        // the final, real result.
        //
        // **A formatting change counts.** It was omitted for as long as this
        // callback existed, and the omission was not visible from here: a host
        // typically wires `on_change` to "the document has unsaved changes", so
        // bolding a word — or linking one, or setting a heading — left the app
        // believing nothing had happened. No autosave was scheduled and no
        // close guard fired, and the edit survived only if the writer happened
        // to type something afterwards. `FormatChanged` is as much the writer's
        // work as a keystroke is.
        //
        // A load is still suppressed, and by the same guard rather than a new
        // one: `DocumentReset` lands in the same drained batch as any
        // formatting the load applies, so `saw_reset_or_load` covers this arm
        // exactly as it already covered content.
        if (saw_content_change || saw_format_change)
            && !saw_reset_or_load
            && !self.composition.is_live(&self.document)
        {
            self.queue_notice(Notice::Changed);
        }

        // Drop the cached flow snapshot and synthetic-id lookup
        // whenever the document structure / content / formatting
        // changed. The next accessibility walk rebuilds both
        // lazily from a fresh `flow_snapshot_for_a11y()`.
        if a11y_snapshot_dirty {
            self.invalidate_accessibility_cache();
        }

        (had_events, single_pos)
    }

    /// Drop the cached accessibility snapshot so the next AT walk rebuilds it from a fresh
    /// (masked) `flow_snapshot()`.
    ///
    /// The document-event path above invalidates this when the document changes; a **per-view**
    /// change that fires no document event — a runtime `set_highlight_mask` that drops a
    /// metric-affecting session (e.g. syntax bold) out of this pane's view — must invalidate it
    /// too, or a screen reader keeps hearing formatting the pane has stopped rendering.
    pub fn invalidate_accessibility_cache(&self) {
        *self.accessibility_flow_snapshot.borrow_mut() = None;
        self.synthetic_to_element.borrow_mut().clear();
        self.link_nodes.borrow_mut().clear();
        self.link_ranges.borrow_mut().clear();
    }
}

/// Fold a `HighlightPaintChanged` extent into whatever this frame has accumulated so far.
///
/// `pending` says whether anything is accumulated yet: the **first** change of a frame adopts
/// its own extent, later ones widen it. Without that distinction the initial `None` — which
/// means *unknown* — would swallow every real extent and the block-scoped recolor could never
/// fire at all.
///
/// A `length` of `0` is text-document's "unknown — assume the whole document", and it is
/// **sticky**: once one lands in a frame the accumulated range collapses to `None` and stays
/// there until the recolor consumes it. That is what keeps the fast path safe for the
/// operations that still report `0, 0` — installing or retiring a highlighter, a full
/// rehighlight — which really do change everything.
pub(crate) fn accumulate_recolor_range(
    pending: bool,
    current: Option<(usize, usize)>,
    position: usize,
    length: usize,
) -> Option<(usize, usize)> {
    if length == 0 {
        return None;
    }
    if !pending {
        return Some((position, length));
    }
    match current {
        // Already unknown: nothing narrows it back down.
        None => None,
        Some((start, len)) => {
            let lo = start.min(position);
            let hi = (start + len).max(position + length);
            Some((lo, hi - lo))
        }
    }
}

/// The cells [`EditorState::cursor_display`] last handed the paint, and what
/// they were read for.
pub(crate) struct SelectedCellsMemo {
    key: SelectedCellsKey,
    /// The rectangle of cells the selection was, when it was one.
    rectangle: Option<teksilo_text::text_document::CellRange>,
    cells: Vec<(usize, usize, usize)>,
}

/// What the cells a selection holds depend on. The text is read twice over:
/// `content_revision` moves with every edit, and `document_version` with a
/// load in place as well, which leaves the revision where it was.
#[derive(Clone, Copy, PartialEq, Eq)]
struct SelectedCellsKey {
    revision: u64,
    version: u64,
    anchor: usize,
    position: usize,
    cell_selections_made: u64,
}

/// `(table, row, column)` for every grid position in `range`, spanned ones
/// included: the typesetter paints each position its own column and row
/// wide, so a merged cell is painted whole by the positions it covers.
fn cells_in(range: &teksilo_text::text_document::CellRange) -> Vec<(usize, usize, usize)> {
    let table_id = range.table_id;
    (range.start_row..=range.end_row)
        .flat_map(|row| {
            (range.start_col..=range.end_col).map(move |column| (table_id, row, column))
        })
        .collect()
}

#[cfg(test)]
mod recolor_range_tests {
    use super::accumulate_recolor_range;

    /// The bug this function's `pending` flag exists to prevent: the field starts at `None`
    /// (unknown), so a first change that folded into it would collapse to unknown and the
    /// block-scoped recolor would never run.
    #[test]
    fn the_first_change_of_a_frame_adopts_its_own_extent() {
        assert_eq!(
            accumulate_recolor_range(false, None, 40, 12),
            Some((40, 12))
        );
    }

    #[test]
    fn later_changes_widen_what_is_accumulated() {
        let acc = accumulate_recolor_range(false, None, 40, 12);
        assert_eq!(accumulate_recolor_range(true, acc, 10, 5), Some((10, 42)));
    }

    #[test]
    fn an_unknown_extent_is_sticky_in_both_directions() {
        // An unknown change poisons an accumulated range…
        let acc = accumulate_recolor_range(false, None, 40, 12);
        assert_eq!(accumulate_recolor_range(true, acc, 0, 0), None);
        // …and a later known change cannot narrow it back down.
        assert_eq!(accumulate_recolor_range(true, None, 40, 12), None);
    }

    #[test]
    fn an_unknown_first_change_stays_unknown() {
        assert_eq!(accumulate_recolor_range(false, None, 0, 0), None);
    }
}
