// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! ListView — a virtualized, scrollable list backed by a reactive data model.
//!
//! `ListView<T>` materializes widget subtrees only for the rows currently
//! visible in its viewport (plus a configurable buffer). Scrolling and model
//! changes trigger a localized rebuild that touches only the newly-visible
//! slice, leaving the rest of the tree untouched. The data source is a
//! `ListModel<T>` (in-memory, reactive) or any `ListDataSource<Item = T>`
//! (lazy / external). A delegate closure `(index, &T, selected) -> Box<dyn Widget>`
//! produces each row widget on demand.
//!
//! Row heights come in three modes: **uniform** (`item_height`, the 32 dp
//! default and fastest path), **exact callback** (`item_height_fn` — pure,
//! deterministic per-row sizes), and **auto-measured** (`auto_item_height` —
//! height-for-width measurement with scroll anchoring so content above the
//! viewport stays put while estimates converge).
//!
//! ## Sections
//!
//! [`sections`](ListView::sections) groups the items under full-width header
//! rows (a song list grouped by artist, a log grouped by day) from the same
//! provider [`GridView`](crate::grid_view::GridView) takes, and
//! [`grouping_sections`](crate::grid_view::grouping_sections) builds one from runs of
//! equal keys. The headers belong to the scrolled content: they are
//! virtualized with the rows, counted in the scroll extent, and laid out in all
//! three height modes, while being exactly
//! [`section_header_height`](ListView::section_header_height) tall themselves
//! (28 dp by default, as in `GridView`).
//! [`pinned_section_headers`](ListView::pinned_section_headers) keeps the
//! header of the section at the top of the viewport pinned there, until the
//! next section's header pushes it out.
//!
//! A header is not an item. Selection, activation, type-ahead, keyboard
//! navigation, `scroll_to_index` and drag and drop all speak indices into the
//! model, and the keys step over the headers. A drop on a header, or on the
//! pinned copy of one, inserts at the boundary before its section's first
//! item; the insertion line shows on which side of the header the dropped
//! rows land (see [`sections`](ListView::sections)).
//!
//! ## Scrolling to an item
//!
//! [`handle`](ListView::handle) returns a [`ListViewHandle`], a cheap `Clone`
//! taken before the view is added and usable from any handler afterwards. Its
//! [`scroll_to_index`](ListViewHandle::scroll_to_index) and
//! [`ensure_index_visible`](ListViewHandle::ensure_index_visible) are applied at
//! the next layout pass, after row measurement and scroll anchoring, so they
//! may follow a model change in the same turn, or be called before mount:
//!
//! ```rust
//! # extern crate teksilo_widgets_collections as teksilo_widgets;
//! # use teksilo_widgets::list_view::ListView;
//! # use teksilo_widgets_base::primitives::TextWidget;
//! # use teksilo_data::ListModel;
//! # use teksilo_i18n::lit;
//! # let model: ListModel<String> = ListModel::from_vec(vec!["Alpha".into()]);
//! let list = ListView::new(model.clone(), |_i, item, _selected| {
//!     Box::new(TextWidget::new(lit!(item)))
//! });
//! let handle = list.handle();
//! // … `ctx.add(list)`; then, from a handler:
//! model.insert(0, "Fresh".into());
//! handle.ensure_index_visible(0);
//! ```
//!
//! The builder-value methods of the same names compute the offset when they
//! are called, against the last layout pass.
//!
//! ## The keyboard cursor
//!
//! The list has one current row, its keyboard cursor: the row the arrow keys
//! step from and the one it names to assistive technology as its active
//! descendant while it holds keyboard focus. The same [`ListViewHandle`]
//! reads and moves it: [`cursor`](ListViewHandle::cursor),
//! [`set_cursor`](ListViewHandle::set_cursor) (clamped to the last row;
//! keyboard focus, the selection and the scroll offset are left alone) and
//! [`cursor_signal`](ListViewHandle::cursor_signal), for an application to
//! observe. A cursor set before mount is there at the first build.
//!
//! In a single selection the cursor follows the selection. In a multiple
//! selection the two are **separate**: `Ctrl+↓` moves the cursor and leaves
//! the selection, so after `↓`, `Ctrl+↓`, `Ctrl+↓` the selection is still row 0
//! while the cursor and the active descendant are on row 2, and a selection
//! written from outside leaves the cursor where it was. Read the cursor, not
//! the first selected row, for "the row the user is on".
//!
//! ## Pan to scroll
//!
//! The view installs [`common::scrollable::ScrollableBehavior`](crate::common::scrollable::ScrollableBehavior),
//! which gives it the shared wheel arithmetic, a finger's pan and the
//! `PanClaim` that puts it on a pan's claimant chain. A pan scrolls it, the
//! release coasts, and a pan it cannot absorb hands the **whole** event to the
//! container outside — never a residual. Vertical only: this view owns no
//! horizontal offset, so a horizontal pan is declined and chains outward. A pan
//! that starts on a row scrolls rather than activating it or collapsing a
//! multi-selection onto it.
//!
//! ## When to use
//!
//! - Large or dynamically-loaded lists (thousands of rows) — use `ListView`.
//! - Small, always-all-visible collections — use `Repeater` instead.
//! - Hierarchical data — use `TreeView`.
//! - Multi-column tabular data — use `TableView`.
//!
//! ## Accessibility
//!
//! The widget is `Role::ListBox`; each row is wrapped in
//! `Role::ListBoxOption` with `set_selected` state. Those are the interactive
//! ARIA roles — `listbox` / `option` — not the static `list` / `listitem` pair,
//! because this widget has keyboard navigation and selection.
//!
//! Each row publishes its 1-based `position_in_set` **in the model**, and the
//! container publishes the model's length as `size_of_set`, so a screen reader
//! says "row 147 of 200" rather than counting the realized window. The count
//! sits on the container because AccessKit resolves an item's set size by
//! walking up from it, unlike ARIA's per-item `aria-setsize`.
//!
//! A section header is a `Role::Heading` named by its section's title, placed
//! just before the section's first realized row in the reading order. It is
//! not an option, so it takes no position in the set and the rows keep theirs
//! in the whole model. A header stays realized as long as any row of its
//! section is, however far above the viewport it has scrolled, so the rows a
//! screen reader can reach are always read under a heading naming their
//! section. The pinned copy of a header is hidden from assistive technology,
//! which reads that in-flow header instead.
//!
//! The container is the focusable node and rows deliberately are not. The
//! container names the cursor's row as its active descendant, which is the row
//! assistive technology calls current, and each row says through
//! `set_selected` whether it is selected. In a single selection the two are one
//! row: the keys move them together, and a selection the application sets
//! moves the cursor onto it. The row subtree is kept out of the Tab order, so a
//! control the delegate puts in a row (the checkbox `StandardListItem` embeds,
//! most often) never becomes a Tab stop of its own. Such a control publishes a
//! keyboard toggle instead, which `Space` runs. A control in a section header
//! has no cursor to be reached through, so it is a Tab stop while its header
//! is on screen. A list whose rows are small forms takes
//! [`row_keyboard(RowKeyboard::Actions)`](ListView::row_keyboard): `F2` (or
//! `Enter`, with no `on_activate`) steps into the cursor's row, `Tab` cycles
//! among its controls, and `Escape` comes back to the list. Full
//! keyboard navigation: arrows, Home, End, PageUp, PageDown (each moving the
//! selection; in a multiple selection, Ctrl on an arrow or the accelerator on
//! the others moves only the cursor), Shift for a range and Ctrl+Shift for an
//! additive one, Space (checks the row when it carries a checkbox, else
//! select/toggle), Enter (activate), Ctrl+A / Ctrl+Shift+A (select all /
//! deselect), Ctrl+Arrow and Ctrl+Space (the disjoint-selection pair),
//! type-ahead (opt-in via `type_ahead_label`), and Shift+F10 or the Menu key
//! for the selected row's context menu. On macOS, Cmd+Down opens the focused
//! row. The chord table and its rationale are in
//! [docs/data-view-keyboard.md](https://github.com/ferntech-eu/teksilo/blob/main/docs/data-view-keyboard.md).
//!
//! ```rust
//! # extern crate teksilo_widgets_collections as teksilo_widgets;
//! # use teksilo_widgets::list_view::ListView;
//! # use teksilo_widgets_base::primitives::TextWidget;
//! # use teksilo_data::{ListModel, SelectionMode, SelectionModel};
//! # use teksilo_i18n::lit;
//! # struct Item { name: String }
//! # let model: ListModel<Item> = ListModel::from_vec(vec![Item { name: "Alpha".into() }]);
//! # let sel = SelectionModel::new(SelectionMode::Single);
//! let _w = ListView::new(model, |_i, item, _selected| {
//!     Box::new(TextWidget::new(lit!(&item.name)))
//! })
//! .item_height(32.0)
//! .selection(sel);
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use teksilo_canvas::{Point, Rect, Size, SizeProposal};
use teksilo_tokens::{BorderRole, InputTokens, OverscrollStyle, TargetRole};

use teksilo_core::DropFeedback;
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::binding::BindingLevel;
use teksilo_core::drag_payload::DragPayload;
use teksilo_core::kinetic::KineticScroller;
use teksilo_core::pointer::touch_action::PanAxes;
use teksilo_core::signal::{Prop, Signal};
use teksilo_core::widget::{LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;

use teksilo_data::selection_model::SelectionModel;
use teksilo_data::{ItemKey, KeyedSelectionModel};

use crate::data_views::RowSelection;
use teksilo_data::{DataChange, DropResponse, ListModel};

// Qualified rather than glob-imported: `data_views::ViewKind` is already in
// scope here and means something else (which data view a drag came from).
use crate::common::list_nav;
use crate::common::row_metrics::{HeightSource, RowMetrics, SharedRowMetrics};
use crate::common::row_reveal::{RevealAlign, RowReveal, SharedRowReveal};
use crate::common::scroll::OverscrollBehavior;
use crate::data_views::{
    DragTransferMode, RowDragData, RowKeyboard, ViewId, ViewKind, flat_insertion_target,
};
use crate::grid_view::sections::SectionProvider;
use crate::list_source::ListSource;
use crate::scroll_area::ScrollBarMode;
use crate::scroll_bar::{ScrollBar, ScrollBarOrientation, ScrollBarVisual};
use teksilo_core::styles::density::dp;

mod body_pane;
mod row_actions;
mod sections;
mod widget_impl;

/// Default number of extra items to create above and below the viewport.
const BUFFER_ITEMS: usize = 5;
/// Default item height.
const DEFAULT_ITEM_HEIGHT: f32 = 32.0;

/// [`DEFAULT_ITEM_HEIGHT`] raised to the density's `target_size`
/// (24 / 32 / 44 dp). The identity at Compact.
fn default_item_height(tokens: &InputTokens) -> f32 {
    dp(DEFAULT_ITEM_HEIGHT, TargetRole::Target, tokens)
}
/// Scrollbar thickness.
const SCROLLBAR_THICKNESS: f32 = 12.0;

/// A virtualized scrollable list backed by a [`ListModel<T>`](teksilo_data::ListModel) or `ListDataSource`.
///
/// See the module-level documentation for the full feature overview.
pub struct ListView<T: 'static> {
    source: ListSource<T>,
    delegate: Rc<dyn Fn(usize, &T, bool) -> Box<dyn Widget>>,
    /// Per-row tooltip resolvers. Shared with `TreeView`; see
    /// [`RowTooltips`](crate::data_views::RowTooltips).
    row_tooltips: crate::data_views::RowTooltips<T>,
    item_height: f32,
    spacing: f32,
    /// Height-mode selection (uniform / exact callback / auto-measure).
    height_source: HeightSource,
    /// Row geometry — all virtualization consumers (visible range,
    /// placement, scrollbar totals, ensure-visible, DnD insertion) go
    /// through this. Shared handle: cloned into the scroll observer,
    /// keyboard and DnD closures.
    metrics: SharedRowMetrics,
    /// Row selection — index-based [`SelectionModel`] or keyed
    /// [`KeyedSelectionModel<K>`], unified behind the index-facing facade.
    row_selection: Option<RowSelection>,

    /// The keyboard cursor: the model index the arrow keys step from and the
    /// view names as its active descendant. A signal, bound
    /// `AccessibilityOnly` by the root, so a write from anywhere (the keys, a
    /// click, a [`ListViewHandle`]) re-walks the AT tree; shared with every
    /// handle.
    focused_index: Signal<Option<usize>>,

    /// Shared (model index → row wrapper id) map, written by the body pane at
    /// the end of every build. Handed out by
    /// [`realized_row_ids`](Self::realized_row_ids) so a host that keeps focus
    /// elsewhere — a command palette whose focus stays in its search field —
    /// can point `active_descendant` at the highlighted row. Mirrors
    /// `GridView`'s `tile_map`.
    row_map: Rc<RefCell<Vec<(usize, WidgetId)>>>,

    /// Type-ahead ("type to jump") label extractor — opt-in via
    /// [`type_ahead_label`](Self::type_ahead_label). When set, typing a
    /// printable character jumps the selection to the next row whose label
    /// starts with the accumulated search term (Qt `keyboardSearch` /
    /// macOS type-select convention).
    type_ahead_label: Option<Rc<dyn Fn(&T) -> String>>,
    /// Reset window for the type-ahead search term.
    type_ahead_timeout: Duration,
    /// Persistent type-ahead buffer — a field (not built in `build`) so the
    /// accumulated term survives the selection-driven rebuild each
    /// keystroke triggers.
    type_ahead: Rc<crate::common::type_ahead::TypeAheadState>,

    /// Enable intra-widget drag reordering + keyboard Alt+Arrow.
    reorderable: bool,

    /// Whether to render an internal vertical scrollbar. When the
    /// caller wants the scrollbar outside the list — e.g. so it
    /// survives ListView rebuilds — this is disabled and the caller
    /// mounts their own, wired through `scroll_y_signal` /
    /// `max_scroll_y_signal` / `viewport_ratio_y_signal`.
    show_scrollbar: bool,
    /// The view is a virtualizer for a list another widget owns and publishes;
    /// see [`presentational`](Self::presentational).
    presentational: bool,

    // Persistent state (survives rebuild)
    scroll_y: Signal<f32>,
    max_scroll_y: Signal<f32>,
    /// Scroll-chaining behavior at the boundary (default `Chain`).
    overscroll_behavior: OverscrollBehavior,
    viewport_ratio_y: Signal<f32>,

    /// Animate wheel scrolling instead of snapping to the new offset.
    /// Enabled by default — mirrors `ScrollArea`.
    smooth_scrolling: bool,
    /// Duration of the smooth scroll animation.
    smooth_scroll_duration: Duration,

    /// How the scroll bar is displayed. Defaults to `Permanent` (reserves
    /// a layout column); `Overlay` / `Thin` float over the content.
    scroll_bar_style: ScrollBarMode,

    /// Active drop feedback (set by on_drag_hover, cleared by on_drag_leave,
    /// read by paint). Reactive Signal — bound at `RepaintOnly` so any
    /// `set(...)` call dirties the ListView for repaint automatically.
    drop_feedback: Signal<Option<(f32, f32)>>, // (y, width) for insertion line
    /// Content width (updated during place_children, used by drag feedback).
    placed_content_width: Rc<Cell<f32>>,

    /// Optional row-activation callback (a click per `activate_on`, or
    /// Enter/Space on the focused row) — distinct from *selection*, which also
    /// moves on arrow navigation.
    on_activate: Option<crate::data_views::ActivateFn>,
    /// Whether activation is a single or double click (default `DoubleClick`).
    activate_on: crate::data_views::ActivateOn,
    /// Action-mode state, present exactly when the view is in
    /// [`RowKeyboard::Actions`]. A persistent
    /// field, shared with the body pane, so it survives every rebuild.
    row_actions: Option<Rc<row_actions::RowActions>>,

    /// `true` while the view holds keyboard focus (root's inclusive
    /// [`BuildContext::view_focus_active`](teksilo_core::BuildContext::view_focus_active) signal). With `focus_visible`, drives
    /// the **container focus ring** shown when the view is Tab-focused but
    /// nothing is selected. Bound `RepaintOnly`.
    view_focused: Signal<bool>,
    /// Input-modality `:focus-visible` — gates the container ring to keyboard
    /// navigation. Bound `RepaintOnly`.
    focus_visible: Signal<bool>,

    /// Root-level **relayout** trigger. The root's own `place_children` owns
    /// the scrollbar totals (`max_scroll_y`, thumb ratio) and the
    /// content-width decision, none of which its `build` output depends on —
    /// so a data change or a pane measurement that moves the content total
    /// needs a re-place here, not a rebuild. Bumped by the data observer and
    /// by [`body_pane::ListBodyPane::total_refresh`].
    layout_refresh: Signal<u64>,
    /// Root-level **repaint** trigger for the container focus ring, which is
    /// suppressed as soon as anything is selected. Selection changes rebuild
    /// the pane (the delegate's `selected` argument) but must not rebuild the
    /// root — they only change what the root paints.
    paint_refresh: Signal<u64>,

    /// Pane-local rebuild trigger, owned here so it survives pane rebuilds.
    /// Bumped by the root's data observer, and by the pane itself on
    /// scroll-buffer exit, selection change and the post-measure realization
    /// re-check.
    pane_version: Signal<u64>,
    /// Buffered row range materialized by the pane's latest build.
    pane_built_start: Rc<Cell<usize>>,
    pane_built_end: Rc<Cell<usize>>,

    // Set during build
    body_pane_id: Option<WidgetId>,
    scrollbar_id: Option<WidgetId>,
    /// Shared so the on_drag_tick closure sees the current viewport
    /// height when edge-computing its auto-scroll delta. Plain `Cell<f32>`
    /// clones by value, which would leave the tick closure reading the
    /// 600 px default forever.
    viewport_height: Rc<Cell<f32>>,
    /// The ListView's own absolute (window) bounds, cached from
    /// `place_children`. The keyboard handler reads it to build the selected
    /// row's absolute rect and chase it into any *enclosing* scroll area via
    /// [`EventContext::ensure_visible`](teksilo_core::widget::EventContext::ensure_visible).
    /// Rows are not distinct focusable nodes (the view holds focus), so the
    /// framework's focus-driven follow never reveals the selected row in an
    /// outer scroller — this closes that gap.
    viewport_bounds: Rc<Cell<Rect>>,

    /// This surface's pan physics: the range a finger's pan is clamped to and
    /// the offset it is currently holding. Owned by the view rather than by
    /// the [`ScrollableBehavior`](crate::common::scrollable::ScrollableBehavior)
    /// so it survives a rebuild, and so `place_children` — the only pass that
    /// knows the viewport extent — can publish into it.
    scroller: Rc<RefCell<KineticScroller>>,

    /// Stable, kind-tagged ID for this ListView instance (identifies its own
    /// reorder vs. a foreign drop, even across widget kinds / windows).
    model_id: ViewId,

    /// Cross-widget export / foreign-receive machinery — the builders
    /// (`.exportable`, `.export_external`, `.accept_foreign_rows`,
    /// `.on_rows_received`, `.on_rows_transferred_out`), the drag-start payload
    /// build, and the move-out completion, shared by all five data views.
    export: crate::data_views::RowExport<T>,

    /// Whole-view enabled state, statically or reactively. Forwarded to the
    /// arena via `ctx.enabled_when(self_id, self.enabled.clone())` at build
    /// time; `enabled_state` is the single source of truth — a disabled
    /// view greys out and stops accepting focus / selection / keyboard
    /// input (arena-gated).
    enabled: Prop<bool>,

    /// The section grouping set by [`sections`](Self::sections). `None` keeps
    /// the list flat, and every geometric query then answers from `metrics`
    /// alone, exactly as before sections existed.
    sections: Option<Rc<sections::SectionTable>>,
    #[allow(clippy::type_complexity)]
    section_header_delegate: Option<Rc<dyn Fn(usize, &str) -> Box<dyn Widget>>>,
    section_header_height: f32,
    pinned_section_headers: bool,
    /// The section the pinned slot shows, written by `place_children` from
    /// the scroll offset.
    pinned_section: Signal<Option<usize>>,
    /// Bumped by the data observer so the pinned slot rebuilds when a model
    /// change retitles the section it shows.
    pinned_refresh: Signal<u64>,
    /// The section the pinned slot last built; see
    /// [`sections::PinnedSectionHeader::built`].
    pinned_built: Rc<Cell<Option<usize>>>,
    /// Where `place_children` last put the pinned copy on screen, `None`
    /// while it is hidden. A drop resolves against it, since a pointer over
    /// the copy is over what the user sees there and not over the rows
    /// under it.
    pinned_shown: Rc<Cell<Option<sections::PinnedShown>>>,
    pinned_header_id: Option<WidgetId>,
    /// Section headers the body pane realized in its latest build, so its
    /// scroll observer can tell when one it lacks comes into view.
    pane_built_headers: Rc<Cell<(usize, usize)>>,
    /// The reveal a [`ListViewHandle`] asked for, applied by the body pane
    /// after its measure pass. Created with the view so a handle taken before
    /// mount reaches every pane the view builds.
    reveal: SharedRowReveal,
    /// See [`keep_position_on_insert`](Self::keep_position_on_insert).
    keep_position_on_insert: bool,
}

impl<T: 'static> ListView<T> {
    /// Create a new ListView backed by a `ListModel<T>`.
    ///
    /// The `delegate` closure receives `(index, &item, selected)` and returns
    /// a boxed widget for that item. It runs again for a row only when that
    /// row's own selected state changes or the data changes; a selection move
    /// does not re-run it for the other rows.
    pub fn new(
        model: ListModel<T>,
        delegate: impl Fn(usize, &T, bool) -> Box<dyn Widget> + 'static,
    ) -> Self {
        Self::create(ListSource::from_model(model), delegate)
    }

    /// Create a ListView backed by a custom `ListDataSource`.
    ///
    /// Use this for large or external datasets that cannot fit in memory.
    /// The source must implement `ListDataSource<Item = T>`.
    pub fn from_source<S: teksilo_data::ListDataSource<Item = T>>(
        source: S,
        delegate: impl Fn(usize, &T, bool) -> Box<dyn Widget> + 'static,
    ) -> Self {
        Self::create(ListSource::from_data_source(source), delegate)
    }

    /// Create a ListView backed by a custom `ListDataSource` with **keyed**
    /// selection. The `KeyedSelectionModel<S::Key>` tracks selection by source
    /// identity, so it survives reorders, filters, lazy window-slides, and
    /// stays consistent across two views of the same source. The view stays
    /// key-less (`ListView<T>`) — the index↔key mapping is captured from the
    /// concrete source here. Mutually exclusive with
    /// [`selection`](Self::selection) (the last one set wins).
    pub fn from_source_keyed<S: teksilo_data::ListDataSource<Item = T>>(
        source: S,
        keyed: KeyedSelectionModel<S::Key>,
        delegate: impl Fn(usize, &T, bool) -> Box<dyn Widget> + 'static,
    ) -> Self
    where
        S::Key: ItemKey,
    {
        let s = Rc::new(source);
        let key_at = {
            let s = s.clone();
            Rc::new(move |i| s.key_at(i)) as Rc<dyn Fn(usize) -> Option<S::Key>>
        };
        let len = {
            let s = s.clone();
            Rc::new(move || s.len()) as Rc<dyn Fn() -> usize>
        };
        // Existence for the prune after a removal or a reset is the keys of the
        // visible index space, which a lazy source knows before its items
        // load, gathered once per prune rather than scanned once per selected
        // key.
        let row_selection = RowSelection::from_keyed_flat(keyed, key_at, len);
        let mut view = Self::create(ListSource::from_data_source_rc(s), delegate);
        view.row_selection = Some(row_selection);
        view
    }

    /// Create a ListView backed by a pre-built [`ListSource`]. Crate-
    /// internal entry point for consumers that already own an erased
    /// source (e.g. `ComboBox`'s `ItemSource` bridged through
    /// [`ListSource::from_cloning_accessors`]).
    pub(crate) fn from_list_source(
        source: ListSource<T>,
        delegate: impl Fn(usize, &T, bool) -> Box<dyn Widget> + 'static,
    ) -> Self {
        Self::create(source, delegate)
    }

    fn create(
        source: ListSource<T>,
        delegate: impl Fn(usize, &T, bool) -> Box<dyn Widget> + 'static,
    ) -> Self {
        let model_id = ViewId::next(ViewKind::List);
        Self {
            model_id,
            export: crate::data_views::RowExport::default(),
            source,
            delegate: Rc::new(delegate),
            row_tooltips: Default::default(),
            item_height: DEFAULT_ITEM_HEIGHT,
            spacing: 0.0,
            height_source: HeightSource::Uniform,
            metrics: Rc::new(RefCell::new(RowMetrics::uniform(DEFAULT_ITEM_HEIGHT, 0.0))),
            row_selection: None,
            focused_index: Signal::new(None),
            row_map: Rc::new(RefCell::new(Vec::new())),
            type_ahead_label: None,
            type_ahead_timeout: crate::common::type_ahead::DEFAULT_TYPE_AHEAD_TIMEOUT,
            type_ahead: crate::common::type_ahead::TypeAheadState::new(),
            reorderable: false,
            show_scrollbar: true,
            presentational: false,
            drop_feedback: Signal::new(None),
            // Replaced at build with the live tree signals.
            view_focused: Signal::new(false),
            focus_visible: Signal::new(false),
            placed_content_width: Rc::new(Cell::new(0.0)),
            on_activate: None,
            activate_on: crate::data_views::ActivateOn::default(),
            row_actions: None,
            overscroll_behavior: OverscrollBehavior::default(),
            smooth_scrolling: true,
            smooth_scroll_duration: Duration::from_millis(150),
            scroll_bar_style: ScrollBarMode::Permanent,
            scroll_y: Signal::new_animated(0.0),
            max_scroll_y: Signal::new(0.0),
            viewport_ratio_y: Signal::new(1.0),
            layout_refresh: Signal::new(0_u64),
            paint_refresh: Signal::new(0_u64),
            pane_version: Signal::new(0_u64),
            pane_built_start: Rc::new(Cell::new(0)),
            pane_built_end: Rc::new(Cell::new(0)),
            body_pane_id: None,
            scrollbar_id: None,
            viewport_height: Rc::new(Cell::new(600.0)),
            viewport_bounds: Rc::new(Cell::new(Rect::ZERO)),
            scroller: Rc::new(RefCell::new(KineticScroller::new(OverscrollStyle::Clamp))),
            enabled: Prop::Static(true),
            sections: None,
            section_header_delegate: None,
            section_header_height: sections::DEFAULT_SECTION_HEADER_HEIGHT,
            pinned_section_headers: false,
            pinned_section: Signal::new(None),
            pinned_refresh: Signal::new(0),
            pinned_built: Rc::new(Cell::new(None)),
            pinned_shown: Rc::new(Cell::new(None)),
            pinned_header_id: None,
            pane_built_headers: Rc::new(Cell::new((0, 0))),
            reveal: RowReveal::new(),
            keep_position_on_insert: false,
        }
    }

    /// Enable or disable the whole view. A disabled view greys out and stops
    /// accepting focus / selection / keyboard input (arena-gated).
    pub fn enabled(mut self, enabled: impl Into<Prop<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }

    /// Set the scroll-chaining behavior at the boundary (default
    /// [`OverscrollBehavior::Chain`]; [`Contain`](OverscrollBehavior::Contain)
    /// disables chaining to an ancestor scrollable).
    pub fn overscroll_behavior(mut self, behavior: OverscrollBehavior) -> Self {
        self.overscroll_behavior = behavior;
        self
    }

    /// Enable or disable animated wheel scrolling (enabled by default).
    pub fn smooth_scrolling(mut self, enabled: bool) -> Self {
        self.smooth_scrolling = enabled;
        self
    }

    /// Duration of the smooth scroll animation (default 150 ms).
    pub fn smooth_scroll_duration(mut self, duration: Duration) -> Self {
        self.smooth_scroll_duration = duration;
        self
    }

    /// How the scroll bar is displayed (default `Permanent`). `Overlay`
    /// and `Thin` float the bar over the content instead of reserving a
    /// layout column, mirroring `ScrollArea::scroll_bar_style`.
    pub fn scroll_bar_style(mut self, style: ScrollBarMode) -> Self {
        self.scroll_bar_style = style;
        self
    }

    /// Re-materialize `self.metrics` after a height-mode / item-height /
    /// spacing builder call, keeping the three order-independent.
    fn remake_metrics(&self) {
        *self.metrics.borrow_mut() = self
            .height_source
            .make_metrics(self.item_height, self.spacing);
    }

    /// Set the fixed height per item (default 32.0) — the uniform fast
    /// path. Mutually exclusive with [`item_height_fn`](Self::item_height_fn)
    /// and [`auto_item_height`](Self::auto_item_height); the last mode
    /// setter wins.
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = height;
        self.height_source = HeightSource::Uniform;
        self.remake_metrics();
        self
    }

    /// Per-item heights from a callback. The callback must be pure (same
    /// index + same data → same height); it is re-swept from the first
    /// changed index on every model change. No measurement pass runs —
    /// this is the deterministic variable-height path.
    pub fn item_height_fn(mut self, f: impl Fn(usize) -> f32 + 'static) -> Self {
        self.height_source = HeightSource::Exact(Rc::new(f));
        self.remake_metrics();
        self
    }

    /// Auto-measured item heights: each realized row is measured at the
    /// list's content width (height-for-width), unrealized rows assume
    /// `estimated`. Scroll anchoring keeps content above the viewport
    /// stationary as estimates are corrected. `estimated` should be a
    /// typical row height — a wrong estimate only costs realization
    /// churn while measurements settle, never incorrect layout.
    pub fn auto_item_height(mut self, estimated: f32) -> Self {
        self.height_source = HeightSource::Auto { estimated };
        self.remake_metrics();
        self
    }

    /// Keep the reader's place when rows are inserted or removed above it
    /// (default `false`).
    ///
    /// With it on, the row at the top of the viewport (the first one at
    /// least partly visible) keeps its position on screen across every
    /// model change that says which rows it touched: rows inserted at or
    /// before its index, removed before it, or moved across it shift the
    /// scroll offset by their height, in the same layout pass that shows
    /// them. A change after that row moves nothing, as without the option.
    /// This is a chat history loading older messages at index 0, or the
    /// browser's `overflow-anchor`.
    ///
    /// - With [`item_height`](Self::item_height) or
    ///   [`item_height_fn`](Self::item_height_fn) the shift is exact at once.
    /// - With [`auto_item_height`](Self::auto_item_height) an inserted row
    ///   counts at the estimate until it is measured, and the measurement
    ///   then corrects the offset as it does for any row above the viewport.
    ///   The rows already there keep their measured heights at their new
    ///   indices, so the reader's row does not move while they settle.
    /// - When the reader's row is itself removed, the first row after the
    ///   removed ones takes its place; when it is itself moved, the view
    ///   does not follow it.
    /// - A change that only says the whole list may differ
    ///   (`DataChange::Reset`, from `ListModel::replace_all` or `clear`)
    ///   carries no rows to anchor on and leaves the offset alone. Use
    ///   `ListModel::reconcile_by_key`, which reports the rows it inserts,
    ///   removes and moves, or `ListModel::insert`.
    ///
    /// A [`ListViewHandle`] reveal pending at the same time still wins: it is
    /// applied after the shift, in the same pass.
    pub fn keep_position_on_insert(mut self, keep: bool) -> Self {
        self.keep_position_on_insert = keep;
        self
    }

    /// Set spacing between items (default 0.0). With
    /// [`sections`](Self::sections) it also separates a section's last item
    /// from the next header; a header sits directly on its first item.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self.remake_metrics();
        self
    }

    /// Group the items into sections, with a full-width header row above each
    /// one. Takes the same provider as [`GridView::sections`](crate::grid_view::GridView::sections):
    /// [`grouping_sections`](crate::grid_view::grouping_sections) partitions runs of
    /// equal keys, or implement [`SectionProvider`] yourself.
    ///
    /// Headers are rows of the scrolled content: they are virtualized with the
    /// items, counted in the scroll extent, and compose with all three
    /// row-height modes. They are not items. Every index the view takes or
    /// reports — selection, [`on_activate`](Self::on_activate), type-ahead,
    /// [`scroll_to_index`](Self::scroll_to_index), drag and drop — is still an
    /// index into the model, and the arrow keys step from item to item over
    /// the headers.
    ///
    /// A drop on a header inserts at the boundary before its section's first
    /// item, as a drop on the lower half of the row above the header does:
    /// one index, two places on screen. Which section the dropped rows join is
    /// the provider's decision, made when it next counts. The insertion line
    /// assumes the counts survive the drop, as they do for
    /// `grouping_sections` and for any provider that does not read the items.
    /// Rows of this list dragged down from above the boundary then close the
    /// section before the header, since the source takes them out before
    /// putting them back, and the line is drawn above it. Rows dragged up from
    /// below, and rows dropped from another view, open the section after it,
    /// and the line is drawn under the header. A provider that groups by the
    /// items' content, such as the `ByArtist` provider below, puts a moved
    /// item in the section of its own key wherever it is dropped. With such a
    /// provider the line at a section boundary shows where in the list the
    /// rows go, not which section they join.
    ///
    /// The view reads the provider's counts again after every change the
    /// model reports, so a provider that derives them from the live model
    /// follows inserts, removals and resets. `grouping_sections` groups the
    /// model as it is when called; for a model that changes, derive the counts
    /// on demand instead:
    ///
    /// ```rust
    /// # extern crate teksilo_widgets_collections as teksilo_widgets;
    /// # use teksilo_widgets::{grid_view::SectionProvider, list_view::ListView};
    /// # use teksilo_widgets_base::primitives::TextWidget;
    /// # use teksilo_data::ListModel;
    /// # use teksilo_i18n::lit;
    /// struct Song { artist: String, title: String }
    ///
    /// /// Runs of songs by the same artist, read from the model each time.
    /// struct ByArtist(ListModel<Song>);
    ///
    /// impl ByArtist {
    ///     fn runs(&self) -> Vec<(String, usize)> {
    ///         let mut runs: Vec<(String, usize)> = Vec::new();
    ///         for i in 0..self.0.len() {
    ///             let artist = self.0.with_item(i, |s| s.artist.clone()).unwrap_or_default();
    ///             match runs.last_mut() {
    ///                 Some((last, count)) if *last == artist => *count += 1,
    ///                 _ => runs.push((artist, 1)),
    ///             }
    ///         }
    ///         runs
    ///     }
    /// }
    ///
    /// impl SectionProvider for ByArtist {
    ///     fn section_count(&self) -> usize { self.runs().len() }
    ///     fn items_in_section(&self, s: usize) -> usize { self.runs()[s].1 }
    ///     fn section_title(&self, s: usize) -> String { self.runs()[s].0.clone() }
    ///     fn section_counts(&self) -> Vec<usize> {
    ///         self.runs().into_iter().map(|(_, count)| count).collect()
    ///     }
    /// }
    ///
    /// let songs = ListModel::from_vec(vec![
    ///     Song { artist: "Ada".into(), title: "One".into() },
    ///     Song { artist: "Ada".into(), title: "Two".into() },
    ///     Song { artist: "Bea".into(), title: "Three".into() },
    /// ]);
    /// let _list = ListView::new(songs.clone(), |_i, song, _selected| {
    ///     Box::new(TextWidget::new(lit!(&song.title)))
    /// })
    /// .sections(ByArtist(songs))
    /// .pinned_section_headers(true);
    /// ```
    pub fn sections<P: SectionProvider>(mut self, provider: P) -> Self {
        self.sections = Some(Rc::new(sections::SectionTable::new(provider)));
        self
    }

    /// Build each section's header row from `(section_index, title)`, the
    /// title being the provider's. Without it a header is the title as plain
    /// text. The same signature as
    /// [`GridView::section_header_delegate`](crate::grid_view::GridView::section_header_delegate).
    ///
    /// Whatever it builds, the row is published to assistive technology as a
    /// heading named by the title, so a text label in it that repeats the
    /// title should be hidden
    /// ([`TextWidget::a11y_hidden`](crate::primitives::TextWidget::a11y_hidden))
    /// or it is read twice; the default header hides its own.
    ///
    /// A control inside it is a Tab stop while the header is on screen. A
    /// control in a row is not, because the list's cursor reaches it (`Space`
    /// runs its keyboard toggle), and the cursor steps over headers. Tab then
    /// goes from the list to the controls of the headers in view, top to
    /// bottom. The [pinned copy](Self::pinned_section_headers) is a picture
    /// of the header and takes no Tab stop, and neither does the header it
    /// covers; arrowing to the section's first item brings that header back
    /// into view.
    pub fn section_header_delegate(
        mut self,
        f: impl Fn(usize, &str) -> Box<dyn Widget> + 'static,
    ) -> Self {
        self.section_header_delegate = Some(Rc::new(f));
        self
    }

    /// Height of each section header row (default 28, as in `GridView`).
    /// Headers are not measured, in any row-height mode: the delegate's
    /// widget is given exactly this height.
    pub fn section_header_height(mut self, height: f32) -> Self {
        self.section_header_height = height.max(0.0);
        self
    }

    /// Keep the header of the section holding the top of the viewport pinned
    /// there while its rows scroll beneath it; the next section's header
    /// pushes it up as it arrives. Rows revealed by the keyboard, by
    /// [`ensure_index_visible`](Self::ensure_index_visible) and by
    /// [`scroll_to_index`](Self::scroll_to_index) stop below it.
    ///
    /// The pinned copy is drawn on an opaque surface and is hidden from
    /// assistive technology, which reads the section's own header instead. A
    /// drop on it is a drop on that header, and a control in it takes no Tab
    /// stop (see [`section_header_delegate`](Self::section_header_delegate)).
    pub fn pinned_section_headers(mut self, enabled: bool) -> Self {
        self.pinned_section_headers = enabled;
        self
    }

    /// What the keyboard does to show the row it moved the cursor to: scroll
    /// the list's own viewport the least that shows row `index`, then chase
    /// the row into any enclosing scroll area. Shared by the navigation keys,
    /// find-as-you-type, the reorder chords and an assistive `Focus` on a
    /// row, so a row reached any of these ways ends up in the same place.
    fn row_reveal(&self) -> Rc<dyn Fn(usize, &mut teksilo_core::widget::EventContext)> {
        let geometry = self.geometry();
        let len = self.source.len_fn.clone();
        let scroll_y = self.scroll_y.clone();
        let viewport_height = self.viewport_height.clone();
        let max_scroll_y = self.max_scroll_y.clone();
        let viewport_bounds = self.viewport_bounds.clone();
        Rc::new(move |index, ctx| {
            let count = len();
            let scroll = scroll_y.get();
            let new_scroll = geometry.scroll_for_ensure_visible(
                index,
                scroll,
                viewport_height.get(),
                max_scroll_y.get(),
                count,
            );
            if (new_scroll - scroll).abs() > f32::EPSILON {
                scroll_y.set(new_scroll);
            }
            geometry.chase_into_outer_view(ctx, viewport_bounds.get(), index, new_scroll, count);
        })
    }

    /// The geometry every query of the view goes through: the row metrics,
    /// with the section headers between the rows when there are any.
    fn geometry(&self) -> sections::ListGeometry {
        sections::ListGeometry::new(
            self.metrics.clone(),
            self.sections.as_ref().map(|table| sections::SectionLayer {
                table: table.clone(),
                header_height: self.section_header_height,
                spacing: self.spacing,
                pinned: self.pinned_section_headers,
            }),
        )
    }

    /// The header-widget factory shared by the body pane and the pinned slot:
    /// the application's delegate, or the title as plain text.
    ///
    /// The plain text is hidden from assistive technology: the heading it
    /// sits in is already named by the same title, and a label under it would
    /// be read a second time.
    fn header_factory(&self) -> Option<sections::HeaderFactory> {
        let table = self.sections.clone()?;
        let delegate = self.section_header_delegate.clone();
        Some(Rc::new(move |section| {
            let title = table.title(section);
            match &delegate {
                Some(delegate) => delegate(section, &title),
                None => Box::new(
                    crate::primitives::TextWidget::new(teksilo_i18n::lit!(title)).a11y_hidden(),
                ) as Box<dyn Widget>,
            }
        }))
    }

    /// Set the index-based selection model (positions). For identity-based
    /// selection that survives reorder / filter / window-slide, build the view
    /// with [`from_source_keyed`](Self::from_source_keyed) instead.
    pub fn selection(mut self, sel: SelectionModel) -> Self {
        self.row_selection = Some(RowSelection::from_index(sel));
        self
    }

    /// In a single selection, hand the keyboard cursor back to the selection
    /// whenever the selection moves without it.
    ///
    /// The view's own keys, clicks and actions move the two together. A
    /// selection written from outside does not — an application landing on a
    /// row as the list takes focus, a model re-sourcing its selection — and
    /// `focused_index` stayed on the row the user last reached. The view
    /// publishes that row as its active descendant, so a screen reader went on
    /// announcing it as current while every action read the selection, and the
    /// next arrow press stepped from a row nobody was on.
    ///
    /// Cleared rather than overwritten: every reader of `focused_index` falls
    /// back to the first selected row, so `None` makes the selection the
    /// cursor. The cursor is left alone when there is no row to hand it to —
    /// an emptied selection, or a keyed one on a row this view does not show
    /// (filtered out here, visible in another view sharing the model) — and in
    /// a multiple selection, where walking the cursor away from the selection
    /// is how one is assembled.
    ///
    /// Registered before [`Self::reveal_current_row_on_focus`], whose own
    /// selection observer reads the cursor and must find the one resynced here.
    fn follow_the_selection_in_single_mode(
        &self,
        ctx: &mut teksilo_core::build_context::BuildContext,
    ) {
        let Some(selection) = self.row_selection.clone() else {
            return;
        };
        if selection.mode() != teksilo_data::SelectionMode::Single {
            return;
        }
        let focused_index = self.focused_index.clone();
        let observed = selection.clone();
        let handle = observed.observe_for_rebuild(move || {
            if let Some(index) = focused_index.get()
                && !selection.is_selected(index)
                && !selection.selected_indices().is_empty()
            {
                focused_index.set(None);
            }
        });
        ctx.own_handle(handle);
    }

    /// Keep the row the keyboard is on inside the realized window.
    ///
    /// Only the rows near the viewport are realized, so a current row far from
    /// the scroll offset frequently has **no widget**. Everything that speaks
    /// for it then has nothing to speak about: no node carries `selected`,
    /// [`Self::current_row_widget`] resolves to `None` so no active descendant
    /// is nominated, and a screen reader is told nothing. The first arrow press
    /// steps *past* that row as well, because the cursor was somewhere nobody
    /// was shown.
    ///
    /// Two triggers, and the second is not redundant. Revealing only on focus
    /// misses the common case where the selection is made *from inside* a focus
    /// handler — a list that lands on "whatever is happening now" the first
    /// time it is reached does exactly that, so the reveal would run first,
    /// find nothing selected, and do nothing. Reacting to the selection as well
    /// covers that, and covers any later programmatic selection too.
    ///
    /// `ensure_index_visible` arithmetic rather than `scroll_to_index`: a row
    /// already on screen must not jump under somebody who can see it.
    ///
    /// The handles are cloned into the closures rather than reached through
    /// `self`, which they cannot borrow. A caller could not do this from
    /// outside in any case: the handles are private, and
    /// `with_widget_mut::<ListView<_>>` cannot reach the widget either, since
    /// this type overrides `as_any` and not `as_any_mut`.
    fn reveal_current_row_on_focus(&self, ctx: &mut teksilo_core::build_context::BuildContext) {
        let geometry = self.geometry();
        let len = self.source.len_fn.clone();
        let scroll_y = self.scroll_y.clone();
        let viewport_height = self.viewport_height.clone();
        let max_scroll_y = self.max_scroll_y.clone();
        let focused_index = self.focused_index.clone();
        let selection = self.row_selection.clone();

        let reveal: Rc<dyn Fn()> = Rc::new(move || {
            let Some(index) = focused_index.get().or_else(|| {
                selection
                    .as_ref()
                    .and_then(|s| s.selected_indices().first().copied())
            }) else {
                return;
            };
            let current = scroll_y.get();
            let target = geometry.scroll_for_ensure_visible(
                index,
                current,
                viewport_height.get(),
                max_scroll_y.get(),
                len(),
            );
            if (target - current).abs() > f32::EPSILON {
                scroll_y.set(target);
            }
        });

        let on_focus = reveal.clone();
        let row_actions = self.row_actions.clone();
        ctx.effect(&self.view_focused, move |focused| {
            // Action mode moves focus between a row and the view when a scroll
            // takes the entered row out of the window or brings it back. That
            // is the user scrolling, and revealing the cursor's row would
            // scroll them straight back.
            if *focused
                && !row_actions
                    .as_ref()
                    .is_some_and(|actions| actions.keep_on_view_focus.get())
            {
                on_focus();
            }
        });

        if let Some(sel) = self.row_selection.as_ref() {
            let on_select = reveal;
            let focused = self.view_focused.clone();
            let handle = sel.observe_for_rebuild(move || {
                // Only while this view has focus. A selection driven from
                // elsewhere — a combobox highlighting rows in a list the user
                // is not in — must not scroll the view under them.
                if focused.get() {
                    on_select();
                }
            });
            ctx.own_handle(handle);
        }
    }

    /// A shared handle to the live `(model index → row node id)` map of the
    /// **realized** rows, rewritten at the end of every build.
    ///
    /// The id is the row's `Role::ListBoxOption` wrapper — the node an
    /// `active_descendant` has to point at. Take the handle before moving the
    /// view into the tree; it is populated on the first build.
    ///
    /// This exists for the ARIA combobox / listbox pattern, where keyboard
    /// focus stays on a *text field* while the arrow keys move a highlight
    /// through this list (a command palette, a type-ahead picker). The field's
    /// AT node publishes `active_descendant` pointing here, so a screen reader
    /// announces each row as the highlight moves without focus ever leaving
    /// the input.
    ///
    /// A `ListView` that holds focus itself does **not** need this handle: it
    /// publishes its own `active_descendant` from `accessibility()`, pointing
    /// at whichever row the keyboard is on. It used to publish none, on the
    /// assumption that holding focus was enough, and that assumption is what
    /// made every Teksilo list silent to NVDA.
    ///
    /// Only realized rows are present — a row scrolled outside the
    /// virtualization window has no widget, so look-ups for it return `None`.
    /// Callers should `scroll_to_index` the row they intend to announce.
    pub fn realized_row_ids(&self) -> Rc<RefCell<Vec<(usize, WidgetId)>>> {
        self.row_map.clone()
    }

    /// The realized row the keyboard is on: the navigation cursor when there
    /// is one, else the first selected row.
    ///
    /// `None` when that row is outside the virtualization window, which is the
    /// honest answer — there is no widget for it, so there is no node to point
    /// at and nothing on screen for a menu or an announcement to be about.
    fn current_row_widget(&self) -> Option<WidgetId> {
        let index = self
            .focused_index
            .get()
            .or_else(|| self.row_selection.as_ref().and_then(|s| s.first_selected()))?;
        let map = self.row_map.borrow();
        map.iter()
            .find(|(i, _)| *i == index)
            .map(|(_, widget)| *widget)
    }

    /// Enable intra-widget drag reordering.
    ///
    /// When enabled, rows can be dragged within this ListView to reorder them.
    /// The move is routed through the source's `accept_drop` — a `ListModel`
    /// reorders in place, an external source routes the move to its store. The
    /// hover indicator reflects the source's `can_accept` verdict, so a
    /// forbidden drop shows no insertion line. Keyboard equivalent:
    /// Alt+ArrowUp/Down.
    pub fn reorderable(mut self, enabled: bool) -> Self {
        self.reorderable = enabled;
        self
    }

    /// Make rows **droppable outside this view** — on a
    /// [`DropTarget`](crate::drop_target::DropTarget), another data view, or the OS.
    ///
    /// A dragged row (or the whole selection, when the pressed row is part of a
    /// multi-selection) carries clones of its items in a public
    /// [`RowDragData<T>`](crate::data_views::RowDragData), so a foreign receiver can pull
    /// them out with `payload.get_typed::<RowDragData<T>>()` /
    /// `DropTarget::on_drop_typed::<RowDragData<T>>()` — no serialization. This
    /// also makes rows a drag source even without [`reorderable`](Self::reorderable).
    ///
    /// `mode` chooses what happens to the origin rows once a *foreign* target
    /// accepts them: [`DragTransferMode::Move`] removes them (via the source's
    /// `on_drag_out`, or [`on_rows_transferred_out`](Self::on_rows_transferred_out)),
    /// [`DragTransferMode::Copy`] leaves them. A same-view reorder is never a
    /// transfer, so `mode` never affects it. Requires `T: Clone`.
    ///
    /// **Move caveats.** The row is removed only when the drop is accepted by an
    /// in-app target *in the same window* (`DropOutcome::InApp { accepted: true }`)
    /// or the OS reports a genuine move. Shipped OS backends advertise **copy
    /// only**, so a drag exported to another application — or to another window
    /// of the same app — is treated as a *copy*: the origin row is kept and the
    /// receiver must own its own copy semantics. Also, for a `ListModel`-backed
    /// view (whose key *is* the row index) the move-out removes by the indices
    /// captured at drag-start; if a shared handle to the same model is mutated
    /// while the drag is in flight, those indices can point at different rows —
    /// use a keyed source, or [`on_rows_transferred_out`](Self::on_rows_transferred_out)
    /// with your own stable identity, for models that change mid-drag.
    pub fn exportable(mut self, mode: DragTransferMode) -> Self
    where
        T: Clone,
    {
        self.export.set_exportable(mode);
        self
    }

    /// Additionally advertise the dragged rows as MIME data so they can be
    /// dropped on a [`DropZone`](crate::drop_zone::DropZone) or exported to another
    /// application / window via the OS. `f` maps the dragged items to
    /// `(mime_type, bytes)` pairs (e.g. `text/plain`, `text/uri-list`, an
    /// app-specific `application/x-…`). Implies [`exportable`](Self::exportable)
    /// (defaulting to [`DragTransferMode::Move`] if not already set). Requires
    /// `T: Clone`.
    pub fn export_external(mut self, f: impl Fn(&[T]) -> Vec<(String, Vec<u8>)> + 'static) -> Self
    where
        T: Clone,
    {
        self.export.set_export_external(f);
        self
    }

    /// When a drag carrying the MIME data from
    /// [`export_external`](Self::export_external) is handed to the platform as
    /// a native drag. [`OsHandoff::AtWindowEdge`](teksilo_core::OsHandoff::AtWindowEdge)
    /// (the default) hands it over when the pointer leaves the window;
    /// [`OsHandoff::Eager`](teksilo_core::OsHandoff::Eager) on the first pointer
    /// move, so a destination window lying wholly inside this one (a file
    /// manager in front of it) receives the drop.
    ///
    /// Under `Eager` every exporting drag goes through the platform, a reorder
    /// inside this view included: the in-app drag preview is replaced by the
    /// platform's drag image, a drop back on this window still reports
    /// `DropOutcome::InApp` (so [`DragTransferMode::Move`] removes the rows a
    /// sibling view accepted), and a release before the platform has started
    /// the drag ends it as cancelled. No effect without `export_external`.
    pub fn export_os_handoff(mut self, handoff: teksilo_core::OsHandoff) -> Self {
        self.export.set_os_handoff(handoff);
        self
    }

    /// Override how rows moved out to a foreign target are removed from this
    /// view. Receives the dragged rows' indices (descending-safe) and the live
    /// context. Without this, an [`exportable`](Self::exportable)
    /// [`Move`](DragTransferMode::Move) drag removes them through the source's
    /// `on_drag_out` (works out of the box for a `ListModel`).
    pub fn on_rows_transferred_out(
        mut self,
        f: impl Fn(&[usize], &mut teksilo_core::widget::EventContext) + 'static,
    ) -> Self {
        self.export.set_on_rows_transferred_out(f);
        self
    }

    /// Accept exported rows dropped from a **different** view or source without
    /// writing a custom `ListDataSource`. Pair with
    /// [`on_rows_received`](Self::on_rows_received), which is handed the dropped
    /// items and the insertion index. (Same-view reorder is
    /// [`reorderable`](Self::reorderable); a custom `ListDataSource` can still
    /// accept foreign drops through its `can_accept`/`accept_drop` instead.)
    pub fn accept_foreign_rows(mut self, accept: bool) -> Self {
        self.export.accept_foreign_rows = accept;
        self
    }

    /// Handler for rows accepted via [`accept_foreign_rows`](Self::accept_foreign_rows):
    /// `(items, insertion_index, ctx)`. Insert them into your model at the
    /// index.
    pub fn on_rows_received(
        mut self,
        f: impl Fn(Vec<T>, usize, &mut teksilo_core::widget::EventContext) + 'static,
    ) -> Self {
        self.export.set_on_rows_received(f);
        self
    }

    /// Set the row-**activation** handler — invoked with the flat row index and
    /// the live [`EventContext`](teksilo_core::widget::EventContext) on a click
    /// (per [`activate_on`](Self::activate_on)) or **Enter** on the focused row.
    /// The context lets the handler open a modal, toast, or dispatch an intent —
    /// matching [`TableView::on_row_activate`](crate::table_view::TableView::on_row_activate)
    /// / [`GridView::on_tile_activate`](crate::grid_view::GridView::on_tile_activate).
    /// Distinct from *selection*: arrow-key navigation and **Space** move /
    /// toggle the selection but do **not** activate.
    pub fn on_activate(
        mut self,
        f: impl Fn(usize, &mut teksilo_core::widget::EventContext) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(move |index, _how, ctx| f(index, ctx)));
        self
    }

    /// Set the row-**activation** handler, told what activated the row as well.
    ///
    /// The same as [`on_activate`](Self::on_activate), with an
    /// [`Activation`](crate::data_views::Activation) between the index and the
    /// context: the tap of a click, with its place in a run of clicks, or the
    /// keyboard, or an assistive action. A view that opens a row on one click
    /// ([`ActivateOn::SingleClick`](crate::data_views::ActivateOn)) and does
    /// something else on the second click of a double click reads
    /// [`click_count`](crate::data_views::Activation::click_count) here, and
    /// keeps no count of its own. Replaces a handler set by `on_activate`.
    pub fn on_activate_with(
        mut self,
        f: impl Fn(usize, crate::data_views::Activation, &mut teksilo_core::widget::EventContext)
        + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(f));
        self
    }

    /// Choose single- vs double-click activation (default
    /// [`ActivateOn::DoubleClick`](crate::data_views::ActivateOn)). Enter activates in
    /// either mode.
    pub fn activate_on(mut self, mode: crate::data_views::ActivateOn) -> Self {
        self.activate_on = mode;
        self
    }

    /// How the keyboard reaches the controls inside a row (default
    /// [`RowKeyboard::Toggle`]).
    ///
    /// [`RowKeyboard::Actions`] is for a list
    /// whose rows are small forms (a name field, a colour, a folder): `F2`
    /// moves focus into the cursor row's first control, and so does `Enter`
    /// when the view has no [`on_activate`](Self::on_activate). A click into
    /// a control enters as well. `Tab` and `Shift+Tab` then cycle among that
    /// row's controls, the list's own keys (arrows, paging, type-ahead,
    /// select all) stay with the control, and `Escape` returns focus to the
    /// list with the cursor on that row. Outside a row the list is still one
    /// Tab stop.
    ///
    /// Each row holding a control says in its accessible description which
    /// key enters it.
    ///
    /// A row editor should write the model when its edit commits
    /// (`on_commit_fn`), not on every keystroke: a model change rebuilds the
    /// rows. Focus stays in the row across that rebuild, but the field is a
    /// new one, with its caret at the end of its text.
    pub fn row_keyboard(mut self, mode: RowKeyboard) -> Self {
        self.row_actions = match mode {
            RowKeyboard::Toggle => None,
            RowKeyboard::Actions => Some(
                self.row_actions
                    .take()
                    .unwrap_or_else(row_actions::RowActions::new),
            ),
        };
        self
    }

    /// Enable **type-ahead** ("type to jump"): with this set, typing a
    /// printable character while the list has keyboard focus jumps the
    /// selection to the next row whose label starts with the accumulated
    /// search term, wrapping around (Qt `keyboardSearch` / macOS &
    /// Windows type-select). `label(&item)` yields the searchable text for
    /// a row; matching is case-insensitive (a Unicode fold, so an accented
    /// label is reachable). A pause longer than the
    /// [`type_ahead_timeout`](Self::type_ahead_timeout) starts a fresh term.
    /// Whether a composite row tooltip offers dwell-to-sticky promotion.
    /// Default `true`.
    ///
    /// Turn it off for a read-only row card: with nothing to reach into there
    /// is nothing to pin, so the countdown indicator would promise an
    /// interaction that does not exist and the surface would outlive the
    /// pointer for no reason.
    pub fn row_tooltip_sticky(mut self, on: bool) -> Self {
        self.row_tooltips.set_composite_sticky(on);
        self
    }

    /// Per-row plain tooltip: one line of text for the row under the pointer.
    ///
    /// The resolver receives the row's flat index and its item; returning
    /// `None` leaves that row without a tip. Mutually exclusive with
    /// [`row_rich_tooltip`](Self::row_rich_tooltip) and
    /// [`row_composite_tooltip`](Self::row_composite_tooltip) — last setter
    /// wins, matching the per-widget tooltip matrix.
    ///
    /// Opens to the row's trailing side, never below it: rows stack
    /// vertically, so a tip below would cover the next row.
    pub fn row_tooltip(
        mut self,
        f: impl Fn(usize, &T) -> Option<teksilo_i18n::LocalizedString> + 'static,
    ) -> Self {
        self.row_tooltips.set_plain(f);
        self
    }

    /// Per-row rich tooltip — a registry key or inline
    /// [`TooltipContent`](crate::tooltip::TooltipContent). See
    /// [`row_tooltip`](Self::row_tooltip) for the shared semantics.
    pub fn row_rich_tooltip(
        mut self,
        f: impl Fn(usize, &T) -> Option<crate::tooltip::RichTooltipSource> + 'static,
    ) -> Self {
        self.row_tooltips.set_rich(f);
        self
    }

    /// Per-row composite tooltip — an arbitrary widget tree describing the row.
    ///
    /// The body is built for every **realized** row (the virtualization window)
    /// and rebuilt with it, so keep the resolver cheap and defer anything
    /// costly to the body's own first paint, which only runs if the tip is
    /// actually shown. See [`row_tooltip`](Self::row_tooltip) for the rest.
    pub fn row_composite_tooltip(
        mut self,
        f: impl Fn(usize, &T) -> Option<Box<dyn Widget>> + 'static,
    ) -> Self {
        self.row_tooltips.set_composite(f);
        self
    }

    pub fn type_ahead_label(mut self, label: impl Fn(&T) -> String + 'static) -> Self {
        self.type_ahead_label = Some(Rc::new(label));
        self
    }

    /// Reset window between keystrokes before the type-ahead search term
    /// clears (default 500 ms). A zero duration disables type-ahead.
    pub fn type_ahead_timeout(mut self, timeout: Duration) -> Self {
        self.type_ahead_timeout = timeout;
        self
    }

    /// Suppress the internal scroll bar. Use when the caller wants to
    /// mount its own `ScrollBar` outside the ListView (keeping it alive
    /// across rebuilds so a thumb drag isn't torn down when the visible
    /// range shifts past the buffer). The caller is expected to wire
    /// the external bar up to the signals returned by
    /// [`scroll_y_signal`](Self::scroll_y_signal),
    /// [`max_scroll_y_signal`](Self::max_scroll_y_signal) and
    /// [`viewport_ratio_y_signal`](Self::viewport_ratio_y_signal).
    pub fn show_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    /// Lay out and virtualize the rows, and publish nothing of the list itself.
    ///
    /// For a widget that uses the view only to realize a window of rows and
    /// owns the list a screen reader walks: the `ComboBox` dropdown, whose
    /// panel is the `Role::ListBox` and whose rows are the options. A view
    /// publishing its own list box there nested a second list box, a group and
    /// one unselected, unnamed option around each of the combo box's options,
    /// and AT-SPI's Selection interface then counted the unselected wrappers,
    /// so Orca had nothing to read as the selection moved.
    ///
    /// The root, the body pane and every row wrapper become content-free
    /// containers, which the accessibility walk prunes, and the root is not
    /// focusable: focus stays wherever the owner keeps it.
    // Used by teksilo-widgets (the command palette's results).
    #[doc(hidden)]
    pub fn presentational(mut self, presentational: bool) -> Self {
        self.presentational = presentational;
        self
    }

    /// Total content height (all items + spacing, and the section headers).
    fn total_content_height(&self) -> f32 {
        self.geometry().total_height(self.source.len())
    }

    /// The root's children, in paint order: the body pane, the pinned section
    /// header over it, the scrollbar over both. The pane is always mounted
    /// (an empty list realizes zero rows inside it); the pinned header exists
    /// only with [`pinned_section_headers`](Self::pinned_section_headers).
    fn child_ids(&self) -> Vec<WidgetId> {
        [self.body_pane_id, self.pinned_header_id, self.scrollbar_id]
            .into_iter()
            .flatten()
            .collect()
    }

    /// Clamp scroll_y to valid range.
    fn clamp_scroll(&self) {
        let max = self.max_scroll_y.get();
        let current = self.scroll_y.get();
        let clamped = current.clamp(0.0, max);
        if (clamped - current).abs() > 0.001 {
            self.scroll_y.set(clamped);
        }
    }

    /// Test-only accessor: the reactive drop-feedback signal. `Some((y, w))`
    /// while a compatible drag hovers, `None` once the drag leaves or ends.
    #[cfg(test)]
    pub(crate) fn drop_feedback_signal(&self) -> &Signal<Option<(f32, f32)>> {
        &self.drop_feedback
    }

    /// The current vertical scroll offset, in logical pixels. Drives the
    /// viewport position and the scroll bar thumb. Exposed so external
    /// logic (e.g. a parent widget implementing custom scroll-into-view)
    /// can read or drive the scroll directly — prefer
    /// [`scroll_to_index`](Self::scroll_to_index) /
    /// [`ensure_index_visible`](Self::ensure_index_visible) when possible.
    pub fn scroll_y_signal(&self) -> &Signal<f32> {
        &self.scroll_y
    }

    /// The maximum scroll offset, `content_height - viewport_height`.
    /// Updated during layout. Exposed for callers that mount their own
    /// external scrollbar via [`show_scrollbar(false)`](Self::show_scrollbar).
    pub fn max_scroll_y_signal(&self) -> &Signal<f32> {
        &self.max_scroll_y
    }

    /// The vertical viewport-to-content ratio (0.0..1.0). Drives the
    /// thumb size on any external scrollbar.
    pub fn viewport_ratio_y_signal(&self) -> &Signal<f32> {
        &self.viewport_ratio_y
    }

    /// Scroll so the given model index is aligned to the top of the
    /// viewport, now, against the scroll range and row offsets of the last
    /// layout pass.
    ///
    /// The offset is computed and clamped when this is called, to the
    /// [`max_scroll_y`](Self::max_scroll_y_signal) that pass wrote. Before the
    /// view has been laid out that range is `0`, so the call scrolls to the
    /// top and does nothing more; after a model change in the same turn the
    /// range still describes the old list. On a list that is already mounted,
    /// or to scroll before the first layout, use a [`handle`](Self::handle),
    /// which defers the computation to the next layout pass.
    ///
    /// With [`sections`](Self::sections), the first item of a section brings
    /// its header to the top with it, and with
    /// [`pinned_section_headers`](Self::pinned_section_headers) every item
    /// stops below the pinned header.
    pub fn scroll_to_index(&self, index: usize) {
        let target = self
            .geometry()
            .scroll_to_index_target(index, self.source.len());
        let max = self.max_scroll_y.get();
        self.scroll_y.set(target.clamp(0.0, max));
    }

    /// Scroll the minimum distance needed to bring the given model
    /// index fully into view. No-op if already visible. Sections are
    /// honoured as in [`scroll_to_index`](Self::scroll_to_index).
    ///
    /// Like `scroll_to_index`, this computes the offset when it is called,
    /// against the viewport and scroll range of the last layout pass; a
    /// [`handle`](Self::handle) defers it to the next one.
    pub fn ensure_index_visible(&self, index: usize) {
        let scroll = self.scroll_y.get();
        let new_scroll = self.geometry().scroll_for_ensure_visible(
            index,
            scroll,
            self.viewport_height.get(),
            self.max_scroll_y.get(),
            self.source.len(),
        );
        if (new_scroll - scroll).abs() > f32::EPSILON {
            self.scroll_y.set(new_scroll);
        }
    }

    /// A handle that scrolls this list once it is mounted.
    ///
    /// Take it while describing the tree, before the view is handed to
    /// `ctx.add(...)`; it stays attached to the view across rebuilds. See
    /// [`ListViewHandle`].
    pub fn handle(&self) -> ListViewHandle {
        ListViewHandle {
            reveal: self.reveal.clone(),
            cursor: self.focused_index.clone(),
            len: self.source.len_fn.clone(),
        }
    }
}

/// A handle on a mounted [`ListView`], to scroll it to an item from outside
/// the widget — a view-model reacting to a search hit, a "jump to" command.
///
/// Cheap to clone, valid before the view is mounted, and it survives the
/// view's rebuilds. Its methods never compute an offset when they are called:
/// they record the request and ask for a layout pass, and the view applies it
/// there, after row measurement and scroll anchoring have settled. So a model
/// change made in the same turn (rows inserted above, say) is accounted for,
/// a request made before mount is applied at the first layout, and a later
/// request replaces an earlier pending one. A request on an empty list is
/// dropped; an index past the end reveals the last item.
///
/// The handle also reads and moves the list's **keyboard cursor**, the row
/// the arrow keys step from and assistive technology is told is current:
/// [`cursor`](Self::cursor), [`set_cursor`](Self::set_cursor) and
/// [`cursor_signal`](Self::cursor_signal). In a multiple selection the cursor
/// and the selection are separate: the accelerator with an arrow moves the
/// cursor alone, and a selection written from outside leaves the cursor where
/// it was.
///
/// ```rust
/// # extern crate teksilo_widgets_collections as teksilo_widgets;
/// # use teksilo_widgets::list_view::ListView;
/// # use teksilo_widgets_base::primitives::TextWidget;
/// # use teksilo_data::ListModel;
/// # use teksilo_i18n::lit;
/// # let model: ListModel<String> = ListModel::from_vec(vec!["Alpha".into()]);
/// let list = ListView::new(model, |_i, item, _selected| {
///     Box::new(TextWidget::new(lit!(item)))
/// });
/// let handle = list.handle();
/// // … `ctx.add(list)`, then later, from any handler:
/// handle.scroll_to_index(120);
/// ```
#[derive(Clone)]
pub struct ListViewHandle {
    reveal: SharedRowReveal,
    /// The list's `focused_index`, the same signal the keyboard writes.
    cursor: Signal<Option<usize>>,
    /// The list's item count, to clamp a cursor written from here.
    len: Rc<dyn Fn() -> usize>,
}

impl std::fmt::Debug for ListViewHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListViewHandle")
            .field("pending", &self.reveal.pending())
            .field("cursor", &self.cursor.get())
            .finish()
    }
}

impl ListViewHandle {
    /// Scroll so the given model index is aligned to the top of the
    /// viewport, as far as the scroll range allows, at the next layout pass.
    /// Sections are honoured as in [`ListView::scroll_to_index`].
    pub fn scroll_to_index(&self, index: usize) {
        self.reveal.request(index, RevealAlign::Top);
    }

    /// Scroll the minimum distance that brings the given model index fully
    /// into view, at the next layout pass; no scroll when it already is.
    /// Sections are honoured as in [`ListView::ensure_index_visible`].
    pub fn ensure_index_visible(&self, index: usize) {
        self.reveal.request(index, RevealAlign::Nearest);
    }

    /// The model index the keyboard cursor is on, or `None` while the list
    /// has no cursor: it has not been navigated, clicked or given one by
    /// [`set_cursor`](Self::set_cursor). With no cursor the keys start from
    /// the first selected row, and from the first or last row when nothing is
    /// selected.
    ///
    /// In a single selection the cursor follows the selection: the keys move
    /// them together, and a selection written from outside takes the cursor
    /// off any other row (it reads `None` then, and the keys start from the
    /// selection). In a multiple selection they are separate: the accelerator
    /// with an arrow (`Ctrl+Arrow`) moves the cursor alone, and a selection
    /// written from outside leaves the cursor where it was.
    pub fn cursor(&self) -> Option<usize> {
        self.cursor.get()
    }

    /// Move the keyboard cursor to model index `index`, or remove it with
    /// `None`.
    ///
    /// An index past the last row is clamped to the last row; on an empty
    /// list the cursor is removed. While the list holds keyboard focus it
    /// names the row as its active descendant at the next accessibility
    /// update, when the row is realized; the next arrow key steps from it.
    ///
    /// Keyboard focus and the selection are left alone, and the list does
    /// not scroll: pair it with
    /// [`ensure_index_visible`](Self::ensure_index_visible) to bring the row
    /// into view. Usable before the list is mounted (the first build finds
    /// the cursor there) and across its rebuilds. In a single selection the
    /// next change of selection takes the cursor back to the selected row.
    pub fn set_cursor(&self, index: Option<usize>) {
        let len = (self.len)();
        let index = index.and_then(|i| len.checked_sub(1).map(|last| i.min(last)));
        self.cursor.set(index);
    }

    /// A read-only signal of the cursor, as [`cursor`](Self::cursor) reports
    /// it, for an application to observe or bind: a status line naming the
    /// current row, actions enabled for it. It changes with every write of
    /// the cursor, by the keys, a click, the data shifting it or
    /// [`set_cursor`](Self::set_cursor).
    pub fn cursor_signal(&self) -> Signal<Option<usize>> {
        self.cursor.map(|index| *index)
    }
}

/// The row at the top of the viewport and its content-space top, taken just
/// before a model change reaches the row table, for
/// [`ListView::keep_position_on_insert`].
#[derive(Debug, Clone, Copy)]
struct ReadingAnchor {
    index: usize,
    top: f32,
}

impl ReadingAnchor {
    /// The first row at least partly visible at `scroll`.
    ///
    /// Read against the table's own row count, not the model's: the model has
    /// already changed when its observer runs, and the change's indices are
    /// relative to the list the table still describes.
    fn take(geometry: &sections::ListGeometry, scroll: f32) -> Option<Self> {
        let count = geometry.metrics().borrow().count();
        if count == 0 {
            return None;
        }
        let (index, _) = geometry.visible_range(scroll, 0.0, count, 0);
        (index < count).then(|| Self {
            index,
            top: geometry.item_span(index, count).0,
        })
    }

    /// Shift `scroll_y` by how far the row moved in content space, once
    /// `change` has been applied to the row table.
    fn restore(
        self,
        change: &DataChange,
        geometry: &sections::ListGeometry,
        scroll_y: &Signal<f32>,
        viewport: f32,
    ) {
        let count = geometry.metrics().borrow().count();
        let Some(index) = self.index_after(change).filter(|&i| i < count) else {
            return;
        };
        let top = geometry.item_span(index, count).0;
        let max = (geometry.total_height(count) - viewport).max(0.0);
        let scroll = scroll_y.get();
        let target = (scroll + top - self.top).clamp(0.0, max);
        if (target - scroll).abs() > 0.001 {
            scroll_y.set(target);
        }
    }

    /// The row that stands where the anchor stood once `change` is applied.
    fn index_after(self, change: &DataChange) -> Option<usize> {
        match change {
            // The first row after the removed ones takes the reader's place.
            DataChange::ItemsRemoved { range } if range.contains(&self.index) => Some(range.start),
            // Following the reader's own row would scroll to wherever it went.
            DataChange::ItemsMoved { from, count, .. }
                if (*from..from + count).contains(&self.index) =>
            {
                None
            }
            _ => teksilo_data::data_change::adjust_single_index_for_change(self.index, change),
        }
    }
}

impl<T: 'static> std::fmt::Debug for ListView<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListView")
            .field("item_count", &self.source.len())
            .field("item_height", &self.item_height)
            .field("scroll_bar_style", &self.scroll_bar_style)
            .field("scroll_y", &self.scroll_y.get())
            .finish()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod checkbox_keyboard_tests;

#[cfg(test)]
mod handle_tests;

#[cfg(test)]
mod keep_position_tests;

#[cfg(test)]
mod cursor_tests;

#[cfg(test)]
mod row_actions_tests;
