// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The code editor's shared mutable core.
//!
//! One `Rc<RefCell<CodeEditorState>>` is threaded through the wrapper widget,
//! the paint-only body, the gutter, and every event handler — the same shape
//! the rich text editor uses, for the same reason: the widgets are separate
//! nodes in the arena and this is the only thing that joins them.
//!
//! It is a *sibling* of `rich_text::EditorState`, not a reuse of it, because
//! the two documents are different animals. That state carries a table-aware
//! Ctrl+A ladder, a rich clipboard fragment, link and image activation
//! callbacks, and code-block colours; none of that means anything in a source
//! file. This one carries multiple carets, an indentation policy, and a
//! streaming tail. What the two genuinely share — the caret blink clock, the
//! debounce window, the scroll-metric arithmetic — is the crate-internal
//! `common::editor_runtime`, so the duplication here is the part that is
//! honestly different.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use teksilo_core::Signal;
use teksilo_core::kinetic::KineticScroller;
use teksilo_text::text_document::{DocumentEvent, Subscription, TextCursor, TextDocument};
use teksilo_text::{CursorAffinity, RichTextEngine, WrapMode};
use teksilo_tokens::OverscrollStyle;

use super::config::CodeConfig;
use crate::common::composition::Composition;
use crate::common::editor_runtime::{CaretBlink, CaretPolicy, Debounce, PolicyBundle};
use crate::common::notices::{Notice, NoticeSource, Notices};
use crate::rich_text::image_cache::ImageCache;

pub(crate) type SharedState = Rc<RefCell<CodeEditorState>>;

/// Pointer drag session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum DragState {
    Idle,
    /// Extending a selection with the pointer held. `auto_scroll_v_per_s` is
    /// the edge-proximity scroll velocity the frame loop applies each tick, so
    /// scrolling continues while the pointer is held still near an edge.
    Selecting {
        auto_scroll_v_per_s: f32,
    },
}

pub(crate) struct CodeEditorState {
    // --- Document + engine -------------------------------------------------
    pub document: TextDocument,
    pub engine: RichTextEngine,
    /// The primary caret. Always present; it is the one the viewport chases
    /// and the one the accessibility tree reports as *the* selection.
    pub cursor: TextCursor,
    /// Secondary carets, in document order, none coinciding with `cursor`.
    ///
    /// Empty for ordinary single-caret editing, which is the case worth keeping
    /// cheap — a `Vec` that is usually empty costs one null check, where making
    /// every caret an element of one collection would add an indirection to the
    /// hot path and lose the "primary" distinction the AT tree needs.
    pub extra_carets: Vec<TextCursor>,

    pub policy: PolicyBundle,
    pub config: CodeConfig,

    /// What the Tab key does: a mode of the host rather than a dimension of
    /// the construction preset. Set from
    /// [`CodeEditor::tab_key`](crate::code_editor::CodeEditor::tab_key).
    pub tab_key: crate::common::editor_runtime::TabKey,

    /// Bumped by every change of `tab_key` on a mounted editor. The body binds
    /// it at `AccessibilityOnly`, because the description that says how to
    /// leave the editor depends on it and the document does not change.
    pub a11y_policy_version: Signal<u64>,

    /// Completion provider, session, and the reactive surface the popup binds.
    pub completion: super::completion::CompletionState,

    /// Streaming state, present only for a [`LogView`](super::LogView). Its
    /// presence *is* the "this is a streaming view" flag: [`is_streaming`](Self::is_streaming)
    /// checks it, and `drain_events` re-windows instead of relaying-out when it
    /// is set. `None` for every editable editor, whose paths are then byte-for-byte
    /// unchanged.
    pub log: Option<super::log_stream::LogStreamState>,

    // --- Reactive surface --------------------------------------------------
    pub document_version: Signal<u64>,
    pub caret_visible: Signal<bool>,
    pub cursor_position: Signal<usize>,
    pub cursor_anchor: Signal<usize>,
    pub has_selection: Signal<bool>,
    pub can_undo: Signal<bool>,
    pub can_redo: Signal<bool>,
    /// Number of carets, published so a status bar can show "3 cursors"
    /// without polling. `1` when only the primary is live.
    pub caret_count: Signal<usize>,
    /// The pair of document positions of the bracket next to the primary caret
    /// and its match, or `None`. Maintained only when `config.match_brackets`
    /// is on — it is the language-agnostic *computation* of the match, published
    /// reactively so a status surface or the paint layer can read it; the
    /// highlight rectangle is drawn with the current-line band in the paint
    /// phase, since both are "paint at a document position" and belong together.
    pub bracket_match: Signal<Option<(usize, usize)>>,
    /// Total logical lines, i.e. blocks. Published so the gutter can size
    /// itself to the widest number without asking the document.
    ///
    /// Maintained from `DocumentEvent::BlockCountChanged`, which carries the
    /// count, rather than by calling `TextDocument::block_count()`. That call
    /// claims to be O(1) and is not: it fetches every block, reads each one's
    /// content from the rope, and word-counts it before returning the cached
    /// number it already had. Seeded once here at construction, where paying it
    /// exactly once is fine.
    pub line_count: Signal<usize>,
    /// Fires once per drain batch that contained a genuine content edit.
    pub on_change: Option<Rc<dyn Fn()>>,
    /// The reports for [`Self::on_change`] not delivered yet: queued here
    /// under the borrow, run by
    /// [`notices::deliver`](crate::common::notices::deliver) once it is released.
    pub notices: Notices,

    // --- Scroll ------------------------------------------------------------
    // Not a ScrollArea: the editor drives its own overlay bars, because wrap
    // width depends on bar visibility and bar visibility depends on content
    // height, which is a circular measurement inside a ScrollArea.
    pub scroll_x: Signal<f32>,
    pub scroll_y: Signal<f32>,
    pub max_scroll_x: Signal<f32>,
    pub max_scroll_y: Signal<f32>,
    pub viewport_ratio_x: Signal<f32>,
    pub viewport_ratio_y: Signal<f32>,
    /// This surface's pan physics: the range a finger's pan is clamped to and
    /// the offset it is currently holding. It lives beside the offsets it
    /// moves, so [`sync_viewport`](Self::sync_viewport) — the one place the
    /// viewport extent is known — can publish into it, and so it survives the
    /// widget's rebuild along with the rest of the state.
    pub scroller: Rc<RefCell<KineticScroller>>,

    // --- Viewport ----------------------------------------------------------
    /// Written only by [`sync_viewport`](Self::sync_viewport).
    pub viewport_width: f32,
    pub viewport_height: f32,
    /// The body's top-left, in the space the editor is laid out in (the
    /// window's, unless something above it carries a transform). The engine
    /// lays out from here.
    pub viewport_origin: teksilo_canvas::Point,
    /// From that space to the window's: what goes to the platform or to an
    /// overlay passes through it.
    pub window_space: teksilo_core::window_space::WindowSpace,
    /// The wrapper node's top-left in window coordinates. Pointer positions
    /// arrive wrapper-local, so reaching engine space is
    /// `position + node_origin - viewport_origin`; the body is inset within
    /// the wrapper, so the two origins differ.
    pub node_origin: teksilo_canvas::Point,

    /// The live input tokens — the density ladder the kind-derived pointer
    /// geometry reads.
    ///
    /// Snapshotted in `build()` rather than read per event, because
    /// `EventContext` exposes no theme. `set_input_density` marks the tree at
    /// `BindingLevel::Rebuild`, so a density change re-runs `build()` and
    /// refreshes this.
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
    /// position back to the caret every time a window edge moved. The
    /// [`LogView`](super::LogView) never sets it: its follow-tail rule is
    /// *derived* from the scroll offset, so a reveal that moved that offset would
    /// silently switch following back on.
    pub pending_caret_reveal: bool,

    // --- Layout strategy ---------------------------------------------------
    pub needs_full_layout: bool,
    pub last_relayout_block_id: Option<usize>,
    pub content_dirty: bool,
    /// Tells `paint` to render the whole frame rather than a cheaper subset.
    pub pending_full_render: bool,
    /// A paint-only highlight change (the syntax highlighter recoloured
    /// without the text changing). Recolours the cached layout without
    /// reshaping — a colour never changes a glyph advance.
    pub pending_recolor: bool,
    pub wrap_mode: WrapMode,
    /// Cull the render to the visible clip band (opt-in). Meaningful only when
    /// the editor is laid out at full document height inside an outer scroller,
    /// where the body's own bounds span the whole document and the on-screen
    /// slice is a narrow clip — then this renders only the visible band. Off by
    /// default: a normally-scrolling editor already renders a viewport's worth.
    pub window_to_clip: bool,

    // --- Shared runtime ----------------------------------------------------
    pub blink: CaretBlink,
    pub debounce: Debounce,

    // --- Focus -------------------------------------------------------------
    pub has_focus: bool,
    /// `focused AND not occluded` for the host window. A caret in an inactive
    /// window is hidden. Starts `true` to match a fresh tree.
    pub window_active: bool,
    pub focus_signal: Signal<bool>,
    pub self_id: Option<teksilo_core::widget_id::WidgetId>,

    // --- Frame loop handles ------------------------------------------------
    pub frame_request: Option<Rc<std::cell::Cell<bool>>>,
    pub frame_wake_at: Option<Rc<std::cell::Cell<Option<std::time::Instant>>>>,

    // --- Document events ---------------------------------------------------
    pub event_queue: Arc<Mutex<VecDeque<DocumentEvent>>>,
    pub _event_subscription: Subscription,

    // --- Input -------------------------------------------------------------
    /// Characters typed this frame, flushed as one insert at the next tick.
    /// Batching collapses a burst of keystrokes into a single
    /// `ContentsChanged`, keeping relayout O(burst) rather than O(keystrokes).
    pub pending_chars: String,
    /// The input method's composition, shown in the document as transient
    /// edits, which no undo history records. Its range is the document's to
    /// say (`TextDocument::transient_range`): any recorded write reverts it.
    /// See [`Composition`].
    pub composition: Composition,
    /// The UTF-16 index of the document, for the platform's input system.
    pub utf16: crate::common::document_offsets::DocumentUtf16,
    /// What the platform's input system needs beside the document: the
    /// change journal, the batch, the composition's clauses.
    pub input_system: crate::common::input_editor::InputSystemState,
    /// Whether this view lays out every transient edit of its document, not only
    /// its own composition: the host's override, for transient edits it makes
    /// itself through the API (see `CodeEditor::show_transient_edits` and
    /// [`shows_transient_edits`](Self::shows_transient_edits)). Default `false`.
    pub show_transient_edits: bool,
    pub last_ime_area: Option<teksilo_canvas::Rect>,
    pub last_chase_pos: Option<usize>,

    pub pending_text_changed: bool,
    pub pending_undo_redo: Option<(bool, bool)>,

    // --- Navigation --------------------------------------------------------
    /// Sticky column for vertical navigation, so crossing a short line does
    /// not permanently pull the caret leftward.
    pub preferred_x: Option<f32>,
    /// The sticky x of every caret in the run of vertical moves `preferred_x`
    /// marks, each keyed by the position its caret stood at when the last
    /// move ended, so a caret that has since gone anywhere else, or been
    /// merged away, matches nothing. Emptied when a run starts.
    pub sticky_x: Vec<(usize, f32)>,
    pub cursor_affinity: CursorAffinity,
    /// Whether the primary caret is shown at the start of the next line on a
    /// soft wrap: the affinity as a signal, because a step can change that side
    /// and leave the position as it was, and the caret is then drawn elsewhere
    /// and reported on another line.
    pub caret_on_next_line: Signal<bool>,

    // --- Appearance --------------------------------------------------------
    pub follow_text_scale: bool,
    /// Per-editor logical font-size multiplier (`1.0` = 100 %), composed with
    /// a11y text scale at paint. Default `1.0`.
    pub font_size_scale: f32,
    pub last_font_scale: f32,
    pub text_color_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub caret_color_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub selection_color_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub background_prop: Option<teksilo_core::color_prop::ColorProp>,
    pub last_text_color: Option<[f32; 4]>,
    pub last_cursor_color: Option<[f32; 4]>,
    pub last_selection_color: Option<[f32; 4]>,
    /// Whether the caret's line gets a background wash.
    pub current_line_highlight: bool,

    pub drag_state: DragState,
    /// The selection (anchor, caret) last given to the primary selection, so
    /// it is not copied again while it stays as it is. `None` once the
    /// selection is empty.
    pub primary_published: Option<(usize, usize)>,

    // --- Resources ---------------------------------------------------------
    /// Required by the shared `rich_text::paint::paint_frame` walker. A code
    /// document has no inline images, so this stays empty — it exists to
    /// satisfy the paint contract rather than because the editor uses it.
    pub image_cache: ImageCache,

    // --- Accessibility -----------------------------------------------------
    pub accessibility_flow_snapshot: RefCell<Option<teksilo_text::text_document::FlowSnapshot>>,
    pub synthetic_to_element:
        RefCell<std::collections::HashMap<teksilo_core::accesskit::NodeId, SyntheticElementRef>>,
    /// Whether appended lines are announced to assistive technology.
    ///
    /// **Off by default, and deliberately opt-in.** A live region is the right
    /// semantic for a handful of meaningful events and actively harmful for a
    /// build log at fifty lines a second: the screen reader queues every one and
    /// the user cannot get a word in. The widget cannot tell those two cases
    /// apart, so the application says which it is.
    pub announce_appends: bool,
}

/// Where an emitted `Role::TextRun` lives in the document, so an AT-initiated
/// `SetTextSelection` (which speaks in run NodeIds and in-run character
/// indices) can be resolved back to a document-absolute cursor position.
#[derive(Debug, Clone)]
pub struct SyntheticElementRef {
    pub element_id: u64,
    pub absolute_start: usize,
    pub text: String,
}

impl NoticeSource for CodeEditorState {
    const WIDGET: &'static str = "CodeEditor";

    fn notices(&self) -> &Notices {
        &self.notices
    }

    fn frame_request(&self) -> Option<&Rc<std::cell::Cell<bool>>> {
        self.frame_request.as_ref()
    }

    fn on_text_inserted(&self) -> Option<Rc<dyn Fn(crate::edit_source::EditSource, usize)>> {
        None
    }

    fn on_change(&self) -> Option<Rc<dyn Fn()>> {
        self.on_change.clone()
    }
}

impl CodeEditorState {
    /// Whether Tab (`shift == false`) or Shift+Tab indents or dedents here
    /// rather than moving focus. The keys and the accessibility description
    /// both ask it, so the hint and the key cannot drift.
    pub(crate) fn tab_consumed(&self, shift: bool) -> bool {
        use super::policy::CodeCommand;
        self.tab_key == crate::common::editor_runtime::TabKey::Edit
            && self.policy.command_filter.accepts(if shift {
                CodeCommand::DedentLines
            } else {
                CodeCommand::IndentLines
            })
    }

    pub fn new(
        document: TextDocument,
        engine: RichTextEngine,
        policy: PolicyBundle,
        config: CodeConfig,
        wrap_mode: WrapMode,
    ) -> SharedState {
        let cursor = document.cursor();
        let utf16 = crate::common::document_offsets::DocumentUtf16::watching(&document);
        let input_system = crate::common::input_editor::InputSystemState::watching(&document);

        let event_queue = Arc::new(Mutex::new(VecDeque::<DocumentEvent>::new()));
        let subscription = {
            let queue = event_queue.clone();
            document.on_change(move |event| {
                if let Ok(mut q) = queue.lock() {
                    q.push_back(event);
                }
            })
        };

        // Seed the caret's visibility from the policy so a viewer never flashes
        // a caret on its first frame before the first tick can hide it.
        let caret_visible = Signal::new(match policy.caret_policy {
            CaretPolicy::Hidden => false,
            CaretPolicy::StaticVisible | CaretPolicy::Blinking => true,
        });

        // Seed undo state from the document so a toolbar bound before the first
        // debounce drain still renders correctly.
        let initial_can_undo = document.can_undo();
        let initial_can_redo = document.can_redo();
        // The one place the expensive block_count() is acceptable: once, at
        // construction. Every later change arrives via BlockCountChanged.
        let initial_lines = document.block_count();

        Rc::new(RefCell::new(Self {
            document,
            engine,
            cursor,
            extra_carets: Vec::new(),
            policy,
            config,
            tab_key: crate::common::editor_runtime::TabKey::Edit,
            a11y_policy_version: Signal::new(0),
            completion: super::completion::CompletionState::new(),
            log: None,
            document_version: Signal::new(0),
            caret_visible,
            cursor_position: Signal::new(0),
            cursor_anchor: Signal::new(0),
            has_selection: Signal::new(false),
            can_undo: Signal::new(initial_can_undo),
            can_redo: Signal::new(initial_can_redo),
            caret_count: Signal::new(1),
            bracket_match: Signal::new(None),
            line_count: Signal::new(initial_lines),
            on_change: None,
            notices: Notices::default(),
            scroll_x: Signal::new(0.0),
            scroll_y: Signal::new(0.0),
            max_scroll_x: Signal::new(0.0),
            max_scroll_y: Signal::new(0.0),
            viewport_ratio_x: Signal::new(1.0),
            viewport_ratio_y: Signal::new(1.0),
            scroller: Rc::new(RefCell::new(KineticScroller::new(OverscrollStyle::Clamp))),
            viewport_width: 0.0,
            viewport_height: 0.0,
            viewport_origin: teksilo_canvas::Point::ZERO,
            window_space: teksilo_core::window_space::WindowSpace::default(),
            node_origin: teksilo_canvas::Point::ZERO,
            input_tokens: teksilo_tokens::InputTokens::default(),
            pending_caret_reveal: false,
            needs_full_layout: true,
            last_relayout_block_id: None,
            content_dirty: true,
            pending_full_render: true,
            pending_recolor: false,
            wrap_mode,
            window_to_clip: false,
            blink: CaretBlink::new(),
            debounce: Debounce::new(),
            has_focus: false,
            window_active: true,
            focus_signal: Signal::new(false),
            self_id: None,
            frame_request: None,
            frame_wake_at: None,
            event_queue,
            _event_subscription: subscription,
            pending_chars: String::new(),
            composition: Composition::default(),
            utf16,
            input_system,
            show_transient_edits: false,
            last_ime_area: None,
            last_chase_pos: None,
            pending_text_changed: false,
            pending_undo_redo: None,
            preferred_x: None,
            sticky_x: Vec::new(),
            cursor_affinity: CursorAffinity::default(),
            caret_on_next_line: Signal::new(false),
            follow_text_scale: true,
            font_size_scale: 1.0,
            last_font_scale: 1.0,
            text_color_prop: None,
            caret_color_prop: None,
            selection_color_prop: None,
            background_prop: None,
            last_text_color: None,
            last_cursor_color: None,
            last_selection_color: None,
            current_line_highlight: false,
            drag_state: DragState::Idle,
            primary_published: None,
            image_cache: ImageCache::new(),
            accessibility_flow_snapshot: RefCell::new(None),
            synthetic_to_element: RefCell::new(std::collections::HashMap::new()),
            announce_appends: false,
        }))
    }

    /// Engine `font_scale` for this frame: a11y text scale (if followed) ×
    /// per-editor [`font_size_scale`](Self::font_size_scale).
    pub fn effective_font_scale(&self, text_scale: f32) -> f32 {
        let a11y = if self.follow_text_scale {
            text_scale
        } else {
            1.0
        };
        (a11y * self.font_size_scale).clamp(0.1, 10.0)
    }

    /// Adopt the body's final bounds. Returns whether the viewport actually
    /// changed size.
    ///
    /// The single writer of the viewport fields, and the only place that pairs
    /// `engine.set_viewport` with `needs_full_layout` — splitting those two
    /// apart is how a resize ends up laying text out at the old width.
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
            // cannot be revealed against a layout that has not run yet. A log
            // view is exempt (`is_streaming`): its follow-tail rule is derived
            // from the scroll offset a reveal would move.
            self.pending_caret_reveal |= !self.is_streaming()
                && (bounds.width < self.viewport_width - 0.5
                    || bounds.height < self.viewport_height - 0.5);
            self.viewport_width = bounds.width;
            self.viewport_height = bounds.height;
            self.engine.set_viewport(bounds.width, bounds.height);
            self.needs_full_layout = true;
        }
        changed
    }

    /// Whether this is a streaming log view rather than an editor. Drives the
    /// one branch in `drain_events` that keeps a per-line append off the O(n)
    /// full-relayout path.
    pub fn is_streaming(&self) -> bool {
        self.log.is_some()
    }

    /// Ask the streaming layer to re-window on the next tick — the streaming
    /// counterpart of setting `needs_full_layout`, cheap where that is O(n).
    fn mark_rewindow(&mut self) {
        if let Some(log) = self.log.as_mut() {
            log.needs_rewindow = true;
        }
    }

    /// Every live caret, primary first.
    pub fn all_carets(&self) -> impl Iterator<Item = &TextCursor> {
        std::iter::once(&self.cursor).chain(self.extra_carets.iter())
    }

    /// Drop every secondary caret, returning whether any existed.
    pub fn clear_extra_carets(&mut self) -> bool {
        if self.extra_carets.is_empty() {
            return false;
        }
        self.extra_carets.clear();
        true
    }

    /// Drop secondary carets that sit where another caret already is.
    ///
    /// The invariant is "no two carets share a position", and it is
    /// correctness rather than tidiness: two carets stacked on one offset each
    /// insert the character typed, so the user gets `ZZ` for one keypress.
    /// Collisions are not exotic — two carets on the same line both pressing
    /// Home land on the same column, which is a thing people do constantly.
    ///
    /// It lives on the state rather than in the keyboard layer because *every*
    /// mutation path has to hold it, including the ones the keyboard never
    /// touches (a pointer alt-click, a programmatic caret move). A rule
    /// enforced at only some of its call sites is not a rule.
    ///
    /// The primary always survives: it is the caret the accessibility tree
    /// reports and the viewport chases.
    pub fn merge_collided_carets(&mut self) {
        if self.extra_carets.is_empty() {
            return;
        }
        let mut seen = vec![self.cursor.position()];
        self.extra_carets.retain(|c| {
            let p = c.position();
            if seen.contains(&p) {
                false
            } else {
                seen.push(p);
                true
            }
        });
    }

    /// The flow snapshot the accessibility walk reads.
    ///
    /// Uses the document's no-paint variant: the AT tree walks fragments, never
    /// the paint overlay, so computing a paint span per highlight range here
    /// would be pure waste (it dominated the a11y rebuild on a large highlighted
    /// document). A code editor always renders every highlight session, so the
    /// mask is `all` — there is no show/hide-highlights toggle to honour.
    pub fn flow_snapshot_for_a11y(&self) -> teksilo_text::text_document::FlowSnapshot {
        let all = teksilo_text::text_document::HighlightMask::all();
        if self.shows_transient_edits() {
            self.document.snapshot_flow_masked_no_paint(&all)
        } else {
            self.document.snapshot_recorded_flow_masked_no_paint(&all)
        }
    }

    /// The flow snapshot the layout reads: every highlight session, of the
    /// document as it is or as recorded (see
    /// [`shows_transient_edits`](Self::shows_transient_edits)).
    pub fn flow_snapshot(&self) -> teksilo_text::text_document::FlowSnapshot {
        let all = teksilo_text::text_document::HighlightMask::all();
        if self.shows_transient_edits() {
            self.document.snapshot_flow_masked(&all)
        } else {
            self.document.snapshot_recorded_flow_masked(&all)
        }
    }

    /// Whether this view's layout shows the document's transient edits, or the
    /// document as recorded, as a revert would leave it: the transient edits
    /// while they are this view's own composition, or always with the host's
    /// override; see
    /// [`shows_transient_edits`](crate::common::composition::shows_transient_edits).
    /// It is the flavour the layout was built in, kept on the engine and changed
    /// only by [`sync_transient_flavour`](Self::sync_transient_flavour) before a
    /// layout.
    ///
    /// A view that shows the recorded document lays out recorded positions,
    /// while its carets stand in the document as it is. The two meet at this
    /// view's edges: what it draws of a caret goes through
    /// [`shown_selection`](Self::shown_selection), a document position it
    /// places through [`shown_position`](Self::shown_position), and a position
    /// it reads off its own layout through
    /// [`document_position`](Self::document_position). Keyboard caret movement
    /// stays in the document's positions, as in the rich text editor.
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
    /// [`shows_transient_edits`](Self::shows_transient_edits) before a layout
    /// reads the document. Returns what the flip has to relay out, if it flipped
    /// with transient edits outstanding.
    pub fn sync_transient_flavour(&mut self) -> Option<crate::common::composition::FlipRelayout> {
        let shows = self.wants_transient_edits();
        if self.engine.shows_transient_edits() == shows {
            return None;
        }
        self.engine.set_shows_transient_edits(shows);
        self.invalidate_accessibility_cache();
        crate::common::composition::flip_relayout(&self.document)
    }

    /// `caret`'s anchor and position in the text this view lays out.
    pub fn shown_selection(&self, caret: &TextCursor) -> (usize, usize) {
        if self.shows_transient_edits() {
            (caret.anchor(), caret.position())
        } else {
            (caret.recorded_anchor(), caret.recorded_position())
        }
    }

    /// The primary caret's position in the text this view lays out.
    pub fn shown_caret(&self) -> usize {
        self.shown_selection(&self.cursor).1
    }

    /// Where `position`, one of the document's, is in the text this view lays
    /// out. One of a caret's own ends is placed as its selection is.
    pub fn shown_position(&self, position: usize) -> usize {
        if self.shows_transient_edits() {
            return position;
        }
        for caret in self.all_carets() {
            if position == caret.position() {
                return caret.recorded_position();
            }
            if position == caret.anchor() {
                return caret.recorded_anchor();
            }
        }
        self.document.recorded_position(position)
    }

    /// Where `shown`, a position read off this view's layout, is in the
    /// document.
    pub fn document_position(&self, shown: usize) -> usize {
        if self.shows_transient_edits() {
            shown
        } else {
            self.document.position_from_recorded(shown)
        }
    }

    /// The engine's hit test at `local`, its position one of the document's.
    pub fn hit_test(&self, local: teksilo_canvas::Point) -> Option<teksilo_text::HitTestResult> {
        let mut hit = self.engine.hit_test(local.x, local.y)?;
        hit.position = self.document_position(hit.position);
        Some(hit)
    }

    /// The carets as the engine draws them, in the text this view lays out.
    pub fn cursor_displays(&self, visible: bool) -> Vec<teksilo_text::CursorDisplay> {
        self.all_carets()
            .map(|caret| {
                let (anchor, position) = self.shown_selection(caret);
                teksilo_text::CursorDisplay {
                    position,
                    anchor,
                    affinity: self.cursor_affinity,
                    visible,
                    selected_cells: Vec::new(),
                }
            })
            .collect()
    }

    /// Invalidate the cached accessibility snapshot. Called whenever the
    /// document's content or formatting changes: a new run means new synthetic
    /// NodeIds, so a stale snapshot would report the AT tree of the previous
    /// edit.
    pub fn invalidate_accessibility_cache(&self) {
        *self.accessibility_flow_snapshot.borrow_mut() = None;
        self.synthetic_to_element.borrow_mut().clear();
    }

    /// Drain the per-widget document-event queue.
    ///
    /// Returns `(had_events, single_block_position)`. The second is `Some` only
    /// when the batch touched exactly one block and a full layout is not
    /// already pending — the hint that lets the frame loop relayout one block
    /// instead of the document.
    pub fn drain_events(&mut self) -> (bool, Option<usize>) {
        let drained: Vec<DocumentEvent> = {
            let mut q = self.event_queue.lock().expect("event queue mutex poisoned");
            q.drain(..).collect()
        };
        // A recorded write since the last drain (an undo, the application's
        // own edit) reverted the composition, if one was shown.
        self.composition.reconcile(&self.document);
        if drained.is_empty() {
            return (false, None);
        }

        let streaming = self.is_streaming();
        let mut single_pos: Option<usize> = None;
        let mut a11y_dirty = false;
        let mut saw_content_change = false;

        for event in drained {
            match event {
                DocumentEvent::ContentsChanged {
                    position,
                    blocks_affected,
                    ..
                } => {
                    self.pending_text_changed = true;
                    saw_content_change = true;
                    a11y_dirty = true;
                    if streaming {
                        // A streaming append never relays out the whole buffer:
                        // the tick re-windows the visible rows instead.
                        self.mark_rewindow();
                    } else if blocks_affected <= 1 && !self.needs_full_layout {
                        single_pos = Some(position);
                    } else {
                        self.needs_full_layout = true;
                        single_pos = None;
                    }
                }
                DocumentEvent::FormatChanged { .. } => {
                    // A format change can alter glyph metrics, so it needs a
                    // reshape — unlike HighlightPaintChanged below.
                    if streaming {
                        self.mark_rewindow();
                    } else {
                        self.needs_full_layout = true;
                        single_pos = None;
                    }
                    a11y_dirty = true;
                }
                DocumentEvent::HighlightPaintChanged { .. } => {
                    // Colour only: the syntax highlighter repainted without the
                    // text changing. Recolour the cached layout rather than
                    // reshaping it — this is the whole reason the event exists,
                    // and it is what makes highlighting a large file viable.
                    self.pending_recolor = true;
                }
                DocumentEvent::UndoRedoChanged { can_undo, can_redo } => {
                    self.pending_undo_redo = Some((can_undo, can_redo));
                }
                DocumentEvent::BlockCountChanged(count) => {
                    // The event carries the count, which is how this stayed
                    // affordable: `TextDocument::block_count()` once advertised
                    // "O(1) — reads cached value" and then fetched every block,
                    // read each one's content from the rope, and split it by
                    // whitespace to count words before returning the cached
                    // number it already had — a gutter sizing itself from that
                    // per frame word-counted the document every frame. Since
                    // text-document 1.12.2 that call is one entity read, but
                    // taking the count off the event is still the cheaper shape.
                    //
                    // A streaming view owns its own count (the stat undercounts
                    // the document's initial block), so it is not published here.
                    if !streaming {
                        self.line_count.set_if_changed(count);
                    }
                    // The line count changing means lines were added or removed,
                    // which moves every line below them.
                    if streaming {
                        self.mark_rewindow();
                    } else {
                        self.needs_full_layout = true;
                        single_pos = None;
                    }
                    a11y_dirty = true;
                }
                _ => {
                    // Anything structural we do not model precisely: relayout,
                    // or re-window when streaming.
                    if streaming {
                        self.mark_rewindow();
                    } else {
                        self.needs_full_layout = true;
                        single_pos = None;
                    }
                    a11y_dirty = true;
                }
            }
        }

        if a11y_dirty {
            self.invalidate_accessibility_cache();
        }
        // Bump last: the AccessibilityOnly binding on this signal is what flips
        // the tree's a11y_dirty flag, so the cache above must already be clear
        // by the time observers run.
        self.document_version.set(self.document_version.get() + 1);

        if saw_content_change && self.on_change.is_some() {
            self.notices
                .push(Notice::Changed, self.frame_request.as_ref());
        }

        (true, single_pos)
    }
}
