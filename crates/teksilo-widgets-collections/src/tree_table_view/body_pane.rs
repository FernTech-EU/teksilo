// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `TreeBodyPane<T>` — the virtualized row pane underneath `TreeTableView`'s
//! header.
//!
//! Mirrors `table_view::body_pane::BodyPane` (see its module doc for the
//! full rationale): the framework's rebuild deferral in
//! `process_pending_rebuilds` skips rebuilds that target any *ancestor*
//! of a pointer-captured widget, so row rebuilds rooted on the
//! `TreeTableView` (an ancestor of the scrollbar) stall during a
//! thumb drag. With the rows owned by this pane — a *sibling* of the
//! scrollbar — buffer-exit, selection, editing, and expand/collapse
//! rebuilds keep materializing rows mid-drag.
//!
//! Not parameterized into `BodyPane<T>` deliberately: the tree case
//! needs `TreeSource` access (`meta` / `with_row` with `TreeRowMeta`
//! metadata), the tree-column indent + `TwistArrow`
//! wrapping, `CellContext::depth`, and the `BodyRow::a11y_hidden()` +
//! `TreeRowA11y` row shape — injecting all that as hooks would bloat
//! the flat pane's clean closure surface.
//!
//! `TreeBodyPane` is `pub(crate)` — applications still talk to
//! `TreeTableView`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use teksilo_canvas::{Point, Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::binding::BindingLevel;
use teksilo_core::build_context::BuildContext;
use teksilo_core::event::{EventResponse, PointerButton, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::widget::{EventContext, LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;
use teksilo_data::{DragEligibility, RowState};

use crate::common::row_metrics::SharedRowMetrics;
use crate::common::row_reveal::{RevealAlign, SharedRowReveal};
use crate::data_views::{RowSelection, ViewId, default_placeholder};
use crate::primitives::{HStack, Padding, TwistArrow};
use crate::styles::recipe_table_style as cp;
use crate::table_view::a11y::{CellA11y, LiveFlag, TreeRowA11y};
use crate::table_view::body::{BodyRow, SharedColumnWidths};
use crate::table_view::body_pane::{CellRowPreview, cell_edit_dismiss_handler, cell_edit_handlers};
use crate::table_view::cell_body::{CellBody, CellBuild, CellFlags, CellWatch};
use crate::table_view::column::{CellContext, Column};
use crate::table_view::selection::{CellSelectionModel, TableSelectionMode};
use crate::tree_source::{TreeRowMeta, TreeSource};

use super::full_width::{BandInset, FullWidthRow, FullWidthRows};
use super::pinned::PinnedReveal;

const BUFFER_ROWS: usize = 5;

/// The tree-row virtualization pane. Owns the visible row widgets
/// (indent + twist + cells, wrapped in `BodyRow` + `TreeRowA11y`) and
/// their per-row click handlers.
pub(crate) struct TreeBodyPane<T: 'static> {
    /// Erased row access — index-keyed, so the pane works over any
    /// `TreeDataSource`, not just a `TreeModel`-backed projection.
    pub(crate) source: Rc<TreeSource<T>>,
    /// Anchor slot for the row with an open cell editor (Rc-shared with the
    /// owning `TreeTableView`, so it survives this pane being rebuilt).
    pub(crate) editing_anchor: Rc<RefCell<Option<crate::data_views::RowAnchor>>>,
    pub(crate) editor_focus: crate::data_views::EditorFocus,

    pub(crate) columns: Vec<Column<T>>,
    pub(crate) display_indices: Rc<RefCell<Vec<usize>>>,
    pub(crate) column_widths: SharedColumnWidths,
    /// Pane partition (Leading/Middle/Trailing), snapshotted at build —
    /// forwarded to each `BodyRow` for the pane-band split. See
    /// `table_view::body::BodyRow`'s module docs.
    pub(crate) pane_boundaries: crate::table_view::PaneBoundaries,
    /// Middle-pane horizontal scroll offset, forwarded to each `BodyRow`.
    pub(crate) scroll_x: Signal<f32>,
    /// Display position of the tree column (indent + twist host).
    pub(crate) tree_display_pos: usize,
    pub(crate) indent_per_level: f32,
    /// The rows drawn as one band across every column, and their delegate.
    pub(crate) full_width: Option<FullWidthRows<T>>,
    /// The reveal below the pinned ancestors, while the view pins any — read
    /// by the rows' ScrollIntoView action.
    pub(crate) pinned_reveal: Option<PinnedReveal>,

    /// Row geometry shared with the `TreeTableView` root (the root drives
    /// scrollbar totals / paint / keyboard, the pane drives
    /// realization, placement, and measurement).
    pub(crate) row_metrics: SharedRowMetrics,
    pub(crate) selection_mode: TableSelectionMode,
    pub(crate) selection: Option<RowSelection>,
    pub(crate) cell_selection: Option<CellSelectionModel>,

    pub(crate) scroll_y: Signal<f32>,
    pub(crate) viewport_height: Rc<Cell<f32>>,
    pub(crate) editing_cell: Signal<Option<(usize, usize)>>,
    pub(crate) typed_keys: crate::table_view::keyboard::TypedKeys,
    pub(crate) focused_cell: Signal<Option<(usize, usize)>>,

    /// Enable per-row drag-to-reorder (the root owns the drop validation +
    /// commit + sort gate; the pane only emits the drag).
    pub(crate) reorderable: bool,
    /// The non-drag sibling move and the non-drag reparent, bound once by the
    /// root. `Some` exactly when the view is reorderable; each realized row
    /// binds its own flat index into them and gets the menu rows and custom
    /// actions SC 2.5.7 asks for.
    pub(crate) reorder_perform: Option<crate::common::ordered_move::MoveRow>,
    pub(crate) reparent_perform: Option<crate::common::ordered_move::TreeReparentRow>,
    /// Owning `TreeTableView`'s ROW-drag identity — stamped into the drag
    /// payload so same-view reorder vs. a foreign drop can be told apart.
    /// Distinct from the column-header `table_id: usize` (an unrelated
    /// resize/reorder identity `TreeTableView` keeps to itself).
    pub(crate) model_id: ViewId,

    /// Cross-widget export / foreign-receive machinery, shared with the
    /// root (`TreeTableView::export`). At drag-start the pane hands
    /// `build_payload` the reader and the stable-`NodeId` removal thunk
    /// (see `on_drag` below), both taken off the erased source's own
    /// closures: `TreeSource::read_item_fn` / `DndLazy::snapshot_out_fn`.
    pub(crate) export: crate::data_views::RowExport<T>,

    /// Optional row-activation callback (a click per `activate_on`, or
    /// Enter/Space on the focused row) — distinct from *selection*, which also
    /// moves on arrow navigation.
    pub(crate) on_row_activate: Option<crate::data_views::ActivateFn>,
    /// Whether activation is a single or double click (default `DoubleClick`).
    pub(crate) activate_on: crate::data_views::ActivateOn,
    /// Which gestures open a cell editor. The pane implements the
    /// **double-click** arm; F2 and type-to-edit live in the shared key
    /// handler (`table_view::keyboard`), which is the root's business.
    pub(crate) edit_triggers: crate::table_view::EditTriggers,
    /// Fired with `(flat row, column id)` when a double-click opens an editor,
    /// so the owner can seed its buffer — the same callback the keyboard
    /// routes use.
    pub(crate) on_cell_edit_request:
        Option<Rc<dyn Fn(usize, &str, &mut teksilo_core::widget::EventContext)>>,
    /// Fired when a press lands outside the cell currently being edited, so the
    /// owner can end that edit. See `TreeTableView::on_cell_edit_dismissed`.
    pub(crate) on_cell_edit_dismissed:
        Option<Rc<dyn Fn(usize, &str, &mut teksilo_core::widget::EventContext)>>,
    /// Drag-start anchor (the root id), captured so the drag closure stays
    /// `'static`.
    pub(crate) drag_anchor: WidgetId,

    /// Pane-local rebuild trigger. A persistent handle owned by the
    /// root (so it survives root rebuilds); also bumped by
    /// `place_children`'s post-measure realization re-check.
    pub(crate) version: Signal<u64>,
    /// Bound at `Relayout` on the `TreeTableView` ROOT — bumped when a
    /// measure pass changes the content total so the root re-places
    /// with the corrected `max_scroll_y` / thumb ratio next frame (the
    /// root computes them before this pane measures). See
    /// `table_view::body_pane::BodyPane::total_refresh`.
    pub(crate) total_refresh: Signal<u64>,
    /// Buffered row range materialized by the latest build.
    pub(crate) prev_built_start: Rc<Cell<usize>>,
    pub(crate) prev_built_end: Rc<Cell<usize>>,

    // Build state
    pub(crate) row_entries: Vec<(usize, WidgetId)>,
    /// The ids this pane hands the arena as its children, positionally aligned
    /// with [`Self::row_entries`].
    ///
    /// A row that is a drag source is wrapped in a
    /// [`DragSurface`](crate::data_views::DragSurface) — the drag has to
    /// strictly enclose whatever captures the press — so its layout child is
    /// the wrapper. `row_entries` (and so `row_map`) stays on the `Role::Row`
    /// node.
    pub(crate) row_roots: Vec<WidgetId>,
    /// The realized `(row index -> row wrapper id)` map, shared with the owning
    /// view so its `&self` methods can resolve a row index to a widget without
    /// reaching into this pane.
    pub(crate) row_map: Rc<RefCell<Vec<(usize, WidgetId)>>>,
    /// `(row, display_pos) -> WidgetId` for every realized cell, shared
    /// with the `TreeTableView` root (see `table_view::body_pane::BodyPane::cell_map`).
    /// Overwritten wholesale at the end of every `build()`.
    pub(crate) cell_map: Rc<RefCell<Vec<((usize, usize), WidgetId)>>>,
    /// The pending [`TreeTableViewHandle`](crate::tree_table_view::TreeTableViewHandle)
    /// reveal, applied in `place_children` after the measure pass — this
    /// pane is where the row offsets settle, and the scroll anchoring with
    /// them.
    pub(crate) reveal: SharedRowReveal,
    /// The view's type-ahead label, which also names the stand-ins for
    /// unrealized ancestor rows.
    pub(crate) type_ahead_label: Option<Rc<dyn Fn(&T) -> String>>,
    /// Where the rows hang in the accessibility tree, computed at build.
    pub(crate) at: crate::common::tree_a11y::PaneAt,
}

/// The chevron's click on a realized row: toggles whichever row the anchor
/// still resolves to, and nothing once that row is gone.
fn twist_toggle<T: 'static>(
    source: &Rc<TreeSource<T>>,
    anchor: &crate::data_views::RowAnchor,
) -> Box<dyn Fn(&mut EventContext)> {
    let source = source.clone();
    let anchor = anchor.clone();
    Box::new(move |_ctx| {
        if let Some(i) = anchor.index() {
            source.toggle_at(i);
        }
    })
}

/// The tree column's chrome around a cell's content: the indent for `depth`,
/// then the chevron, then the content, clipped to whatever width it is given.
///
/// Shared by the tree column's cells, full-width bands and the pinned copies,
/// so the chevron sits at the same place in all three. `on_toggle` is the
/// chevron's click; `None` leaves it a picture (a pinned copy).
pub(super) fn tree_chrome(
    ctx: &mut BuildContext,
    inner_id: WidgetId,
    depth: usize,
    indent_per_level: f32,
    has_children: bool,
    is_expanded: bool,
    on_toggle: Option<Box<dyn Fn(&mut EventContext)>>,
) -> WidgetId {
    let indent_px = depth as f32 * indent_per_level;
    // The click is wired only on a branch. A leaf's chevron paints nothing
    // and `toggle_at` on a leaf changes nothing, but an `on_click` still makes
    // the node a *pointer target* — a 12 dp one, invisible, doing nothing, and
    // below the 24 dp floor at every density. `TwistArrow::hit_outset` already
    // returns zero for a leaf ("a widened node that then ignores the press is
    // a hole punched in the row behind it"), so the node could never grow
    // either. `StandardTreeItem` has always guarded it this way.
    let mut twist_widget = TwistArrow::new(cp::TREE_TWIST_SIZE, has_children, is_expanded);
    if has_children && let Some(toggle) = on_toggle {
        twist_widget = twist_widget.on_click(move |ctx| toggle(ctx));
    }
    let twist = ctx.add(twist_widget);
    // Build inside-out so each `ctx.add` happens outside the mutable borrow
    // chain.
    let twist_and_label = HStack::new()
        .spacing(cp::TREE_TWIST_LABEL_GAP)
        .child(twist)
        .child(inner_id);
    let twist_label_id = ctx.add(twist_and_label);
    // Clip the indent + twist to the column. Both are rigid (a fixed indent
    // per level, a fixed-size chevron), so a tree column dragged narrower than
    // `depth * indent + twist + gap` cannot shrink to fit and would otherwise
    // draw the chevron — and the whole label after it — on top of the next
    // column. Cropping at the column edge is what Explorer / Finder / VS Code
    // do, and it keeps the resize grip free to shrink the column all the way
    // to its floor.
    //
    // Deliberately narrower than `TruncationPolicy`, which is about the
    // *delegate's* content: `TruncationPolicy::None` documents that a cell may
    // draw past its column edge, and that still holds — only this chrome
    // wrapper clips.
    let indent_id =
        ctx.add(Padding::new(0.0_f32, 0.0_f32, 0.0_f32, indent_px).child(twist_label_id));
    ctx.apply_handlers(indent_id, HandlerSet::new().clips_children(true));
    indent_id
}

impl<T: 'static> TreeBodyPane<T> {
    /// Apply the pending handle reveal against the settled row offsets of
    /// this pass. `viewport` is the pane's own height. Below the pinned
    /// ancestors when the view pins any, as `TreeTableView::scroll_to_row` /
    /// `ensure_row_visible` reveal.
    fn apply_reveal(&self, viewport: f32) {
        let count = self.source.visible_count();
        let measured = |row: usize| {
            !self.row_metrics.borrow().needs_measure()
                || self.row_entries.iter().any(|&(i, _)| i == row)
        };
        self.reveal
            .apply(&self.scroll_y, count, measured, |row, align, scroll| {
                let max = (self.row_metrics.borrow_mut().total_height(count) - viewport).max(0.0);
                match (&self.pinned_reveal, align) {
                    (Some(pinned), RevealAlign::Top) => pinned
                        .top_for(row)
                        .map_or(scroll, |top| top.clamp(0.0, max)),
                    (Some(pinned), RevealAlign::Nearest) => {
                        pinned.scroll_for(row, scroll, viewport, max)
                    }
                    (None, RevealAlign::Top) => {
                        self.row_metrics.borrow_mut().row_top(row).clamp(0.0, max)
                    }
                    (None, RevealAlign::Nearest) => self
                        .row_metrics
                        .borrow_mut()
                        .scroll_for_ensure_visible(row, scroll, viewport, max),
                }
            });
    }

    fn visible_range(&self) -> (usize, usize) {
        self.row_metrics.borrow_mut().visible_range(
            self.scroll_y.get(),
            self.viewport_height.get(),
            self.source.visible_count(),
            BUFFER_ROWS,
        )
    }

    /// A full-width row's one cell: the delegate's content behind the tree
    /// column's chrome, laid across the row, published as a cell spanning
    /// every column. `None` when the row's item cannot be read.
    ///
    /// The delegate is told it is the tree column — it carries the chevron —
    /// and is selected when the row is, or in a cell mode when any of the
    /// row's cells is, every one of them being this cell.
    #[allow(clippy::too_many_arguments)]
    fn build_band(
        &self,
        ctx: &mut BuildContext,
        full_width: &FullWidthRows<T>,
        flat_idx: usize,
        entry: TreeRowMeta,
        row_anchor: &crate::data_views::RowAnchor,
        display_indices: &[usize],
        display_col_ids: &Rc<Vec<String>>,
    ) -> Option<WidgetId> {
        let tree_col = display_indices.get(self.tree_display_pos).copied()?;
        let col_count = display_indices.len();
        // The band's flags, as docs/table-view.md "Full-width rows" states:
        // focused while the cursor is on the row in any column, selected while
        // the row is (in a cell mode, while any of its cells is).
        let flags: Rc<dyn Fn() -> CellFlags> = {
            let mode = self.selection_mode;
            let sel = self.selection.clone();
            let cs = self.cell_selection.clone();
            let focused = self.focused_cell.clone();
            Rc::new(move || CellFlags {
                selected: match (mode, &sel, &cs) {
                    (TableSelectionMode::SingleRow | TableSelectionMode::MultiRow, Some(s), _) => {
                        s.is_selected(flat_idx)
                    }
                    (
                        TableSelectionMode::SingleCell | TableSelectionMode::MultiCell,
                        _,
                        Some(cs),
                    ) => (0..col_count).any(|c| cs.is_selected(flat_idx, c)),
                    _ => false,
                },
                focused: focused.get().is_some_and(|(row, _col)| row == flat_idx),
            })
        };
        let build: CellBuild = {
            let col_id = self.columns[tree_col].spec.id.clone();
            let tree_display_pos = self.tree_display_pos;
            let source = self.source.clone();
            let delegate = full_width.delegate.clone();
            let depth = entry.depth;
            let scope = self.drag_anchor;
            Rc::new(move |ctx: &mut BuildContext, f: CellFlags| {
                let cell_ctx = CellContext {
                    row_index: flat_idx,
                    col_id: col_id.clone(),
                    col_index: tree_display_pos,
                    is_selected: f.selected,
                    is_focused: f.focused,
                    is_hovered: false,
                    is_editing: false,
                    depth: Some(depth),
                    is_tree_column: true,
                };
                let content =
                    source.with_row(flat_idx, &|item, _meta| (delegate)(item, &cell_ctx))?;
                ctx.begin_view_focus_for(scope);
                let id = ctx.add_boxed(content);
                ctx.end_view_focus();
                Some(id)
            })
        };
        let first_flags = flags();
        let selected = first_flags.selected;
        let first = build(ctx, first_flags)?;
        let editing_never: Rc<dyn Fn() -> bool> = Rc::new(|| false);
        let content = ctx.add(CellBody::new(
            build,
            CellWatch {
                row_selection: self.selection.clone(),
                cell_selection: self.cell_selection.as_ref().map(|cs| cs.selection_signal()),
                focused_cell: self.focused_cell.clone(),
                flags: flags.clone(),
                editing: editing_never,
            },
            first,
        ));
        let chrome = tree_chrome(
            ctx,
            content,
            entry.depth,
            self.indent_per_level,
            entry.has_children,
            entry.is_expanded,
            Some(twist_toggle(&self.source, row_anchor)),
        );
        let band = ctx.add(BandInset::new(
            chrome,
            self.column_widths.clone(),
            self.pane_boundaries,
            self.tree_display_pos,
        ));
        // Level and expand state mirrored as on the tree column's cell (see
        // `CellA11y::with_level`): this cell is the one the AT cursor is on.
        let cell = ctx.add(
            CellA11y::new(band, flat_idx + 2, 1, selected)
                .with_live_selected(LiveFlag::new(move || flags().selected))
                .with_grid_cell_role(self.selection_mode != TableSelectionMode::None)
                .with_level(Some(entry.depth + 1))
                .with_expanded(entry.has_children.then_some(entry.is_expanded))
                .with_column_span(Some(col_count)),
        );
        // No editor opens here, but a press here still ends one open
        // elsewhere.
        if let Some(handlers) = cell_edit_dismiss_handler(
            &self.on_cell_edit_dismissed,
            &self.editing_cell,
            display_col_ids,
            row_anchor,
            self.tree_display_pos,
        ) {
            ctx.apply_handlers(cell, handlers);
        }
        Some(cell)
    }
}

impl<T: 'static> std::fmt::Debug for TreeBodyPane<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeBodyPane")
            .field("rows", &self.source.visible_count())
            .field("columns", &self.columns.len())
            .finish()
    }
}

impl<T: 'static> Widget for TreeBodyPane<T> {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        // The pane rebuilds on BOTH an editing change and a projection change,
        // so this is the one place that sees every transition an open editor
        // has to survive.
        let src = self.source.clone();
        crate::data_views::reconcile_editing_row(&self.editing_cell, &self.editing_anchor, &|i| {
            src.anchor(i)
        });

        // Self-rebuild trigger (persistent handle — see field doc).
        let version = self.version.clone();
        version.bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
        self.editor_focus.watch(ctx, &version);
        // A handle's reveal request re-places this pane, which applies it.
        self.reveal.bind(ctx);

        // Scroll position re-places rows without rebuilding (within buffer).
        self.scroll_y.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::Relayout,
        );
        ctx.register_animated_signal(&self.scroll_y);

        // Buffer-exit detection. Bumps version → rebuild THIS pane,
        // which the deferral logic never skips during a scrollbar thumb
        // drag (the pane is a sibling of the scrollbar, not an
        // ancestor). The pre-split TreeTableView had no buffer-exit
        // observer at all — scrolling past the buffer left stale rows
        // until the next unrelated rebuild.
        let source_for_scroll = self.source.clone();
        let vp_h = self.viewport_height.clone();
        let (initial_start, initial_end) = self.visible_range();
        self.prev_built_start.set(initial_start);
        self.prev_built_end.set(initial_end);
        let v_for_scroll = version.clone();
        let scroll_handle = self.scroll_y.observe({
            let pbs = self.prev_built_start.clone();
            let pbe = self.prev_built_end.clone();
            let metrics = self.row_metrics.clone();
            move |y| {
                let count = source_for_scroll.visible_count();
                let (visible_start, visible_end) =
                    metrics.borrow_mut().visible_range(*y, vp_h.get(), count, 0);
                if visible_start < pbs.get() || visible_end > pbe.get() {
                    let new_start = visible_start.saturating_sub(BUFFER_ROWS);
                    let new_end = (visible_end + BUFFER_ROWS).min(count);
                    pbs.set(new_start);
                    pbe.set(new_end);
                    v_for_scroll.set(v_for_scroll.get() + 1);
                }
            }
        });
        ctx.own_handle(scroll_handle);

        // An edit's start or end swaps an editor in or out, which is
        // structural, so it rebuilds the pane. A selection or cursor move does
        // not (a row click writes both): each cell's `CellBody` rebuilds its
        // own delegate output when its own flags change, and the row and cell
        // nodes read their `selected` state live (see `table_view::cell_body`).
        let v_for_edit = version.clone();
        let edit_counter = Rc::new(Cell::new(0_u64));
        let typed_keys = self.typed_keys.clone();
        ctx.effect(&self.editing_cell, move |cell| {
            if cell.is_none() {
                typed_keys.borrow_mut().clear();
            }
            edit_counter.set(edit_counter.get() + 1);
            v_for_edit.set(edit_counter.get());
        });

        // Build the visible row range.
        self.row_entries.clear();
        self.row_roots.clear();
        let mut cell_entries: Vec<((usize, usize), WidgetId)> = Vec::new();
        let (start, end) = self.visible_range();
        let display_indices = self.display_indices.borrow().clone();
        let columns = self.columns.clone();
        // Column ids in display order, so a dismissal can name the column whose
        // editor it is ending rather than the one that was pressed.
        let display_col_ids: Rc<Vec<String>> = Rc::new(
            display_indices
                .iter()
                .map(|&i| columns[i].spec.id.clone())
                .collect(),
        );
        let source = self.source.clone();
        let selection = self.selection.clone();
        let cell_selection = self.cell_selection.clone();
        let selection_mode = self.selection_mode;
        let editing_state = self.editing_cell.get();
        let indent_per_level = self.indent_per_level;
        let tree_display_pos = self.tree_display_pos;

        // Key the row focus scope on the view's focusable root (`drag_anchor`),
        // not this pane — see TableView's body pane for the rationale.
        ctx.begin_view_focus_for(self.drag_anchor);
        let nested = crate::common::tree_a11y::nest_tree_rows();
        let mut pane_rows: Vec<crate::common::tree_a11y::PaneRow> = Vec::new();
        for flat_idx in start..end {
            // One anchor per row, cloned into each handler: building three
            // would allocate three closures (each capturing an Rc to the source
            // and a cloned key) on every rebuild, and rebuilds fire on every
            // filter keystroke.
            let row_anchor = source.anchor(flat_idx);
            let entry = source.meta(flat_idx);
            // A `TreeDataSource` returns `None` from `with_entry` (and so
            // from `meta`) both for a genuinely out-of-range index and for
            // an in-range-but-not-yet-loaded row — the trait gives no way
            // to tell those apart directly, so ask `row_state` (default
            // `Ready`, so a fully-resident source never takes this path).
            // A loading row renders placeholder cells instead of being
            // skipped, so the scrollbar and layout stay stable while the
            // window loads (mirrors `BodyPane`'s flat-table handling).
            let loading =
                entry.is_none() && (source.dnd.row_state_fn)(flat_idx) == RowState::Loading;
            if entry.is_none() && !loading {
                continue;
            }
            // Depth/has_children/is_expanded are unknowable for a loading
            // row (the trait can't hand back partial `FlatEntry` data
            // without the item) — render it as a depth-0 leaf; the real
            // values replace it once `with_entry` resolves and the pane
            // rebuilds on the source's version bump.
            let depth = entry.map(|e| e.depth).unwrap_or(0);
            let has_children = entry.map(|e| e.has_children).unwrap_or(false);
            let is_expanded = entry.map(|e| e.is_expanded).unwrap_or(false);
            let row_selected = match (selection_mode, &selection) {
                (TableSelectionMode::SingleRow | TableSelectionMode::MultiRow, Some(s)) => {
                    s.is_selected(flat_idx)
                }
                _ => false,
            };

            // A full-width row is one cell across every column: the band,
            // standing in for every column of the row in `cell_map`, so the
            // cursor finds it whatever column it carries. A loading row has no
            // item to ask, so it is never one.
            let full_width = self
                .full_width
                .as_ref()
                .filter(|fw| !loading && (fw.at)(flat_idx))
                .cloned();
            let band = match (&full_width, entry) {
                (Some(fw), Some(entry)) => {
                    match self.build_band(
                        ctx,
                        fw,
                        flat_idx,
                        entry,
                        &row_anchor,
                        &display_indices,
                        &display_col_ids,
                    ) {
                        Some(band) => Some(band),
                        // Not resident after all (a race between `meta` and
                        // the item read): no row rather than an empty one.
                        None => continue,
                    }
                }
                _ => None,
            };
            let row_cells_from = cell_entries.len();
            let mut cell_ids: Vec<WidgetId> = Vec::with_capacity(display_indices.len());
            if let Some(band) = band {
                cell_entries.extend((0..display_indices.len()).map(|c| ((flat_idx, c), band)));
                cell_ids.push(band);
            }
            let columns_to_build: &[usize] = if band.is_some() {
                &[]
            } else {
                &display_indices
            };
            for (display_pos, &col_idx) in columns_to_build.iter().enumerate() {
                let col = &columns[col_idx];
                let is_tree_column = display_pos == tree_display_pos;
                let is_editing = editing_state == Some((flat_idx, display_pos));
                // The cell's own flags, read live (see `table_view::cell_body`).
                let flags: Rc<dyn Fn() -> CellFlags> = {
                    let sel = selection.clone();
                    let cs = cell_selection.clone();
                    let focused = self.focused_cell.clone();
                    Rc::new(move || CellFlags {
                        selected: match (selection_mode, &sel, &cs) {
                            (
                                TableSelectionMode::SingleRow | TableSelectionMode::MultiRow,
                                Some(s),
                                _,
                            ) => s.is_selected(flat_idx),
                            (
                                TableSelectionMode::SingleCell | TableSelectionMode::MultiCell,
                                _,
                                Some(cs),
                            ) => cs.is_selected(flat_idx, display_pos),
                            _ => false,
                        },
                        focused: focused.get() == Some((flat_idx, display_pos)),
                    })
                };
                // Build the cell delegate widget: a placeholder while loading,
                // else the real delegate (which itself resolves to `None` for a
                // row that turned out not to be resident, e.g. a race between
                // `meta` and `with_row`).
                let build: CellBuild = {
                    let cell_fn = col.cell.clone();
                    let col_id = col.spec.id.clone();
                    let source = source.clone();
                    let scope = self.drag_anchor;
                    let typed_keys = self.typed_keys.clone();
                    let editor_focus = self.editor_focus.clone();
                    Rc::new(move |ctx: &mut BuildContext, f: CellFlags| {
                        let cell_ctx = CellContext {
                            row_index: flat_idx,
                            col_id: col_id.clone(),
                            col_index: display_pos,
                            is_selected: f.selected,
                            is_focused: f.focused,
                            is_hovered: false,
                            is_editing,
                            depth: (!loading).then_some(depth),
                            is_tree_column,
                        };
                        let widget = if loading {
                            default_placeholder()
                        } else {
                            source.with_row(flat_idx, &|item, _meta| (cell_fn)(item, &cell_ctx))?
                        };
                        // The pane's focus scope is closed by the time a cell
                        // rebuilds on its own, so the cell opens it again.
                        ctx.begin_view_focus_for(scope);
                        let inner_id = ctx.add_boxed(widget);
                        ctx.end_view_focus();
                        // The editor a cell delegate just swapped in has to
                        // *hold the keyboard*, or the whole editing protocol is
                        // decorative: the table keeps focus, so Escape, Enter
                        // and every character land on the table's own key
                        // handler instead (Escape cancels nothing, Enter
                        // activates the row, typing runs type-ahead over the
                        // value being edited). Nothing else focuses it: the
                        // widget's `begin_edit` and the F2 / type-to-edit
                        // routes all only write `editing_cell`.
                        //
                        // `focus_into` and not `focus`: it is a no-op while
                        // focus is already inside this cell, so a later
                        // rebuild cannot yank focus back mid-edit, while a
                        // rebuild that *destroys and re-creates* the editor
                        // still restores it.
                        if is_editing {
                            ctx.focus_into(inner_id);
                            editor_focus.opened(ctx, inner_id);
                            if !typed_keys.borrow().is_empty() {
                                ctx.type_over_after_mount(inner_id, typed_keys.clone());
                            }
                        }
                        Some(inner_id)
                    })
                };
                let first_flags = flags();
                let Some(first_id) = build(ctx, first_flags) else {
                    continue;
                };
                let editing_cell = self.editing_cell.clone();
                let inner_id = ctx.add(CellBody::new(
                    build,
                    CellWatch {
                        row_selection: selection.clone(),
                        cell_selection: cell_selection.as_ref().map(|cs| cs.selection_signal()),
                        focused_cell: self.focused_cell.clone(),
                        flags: flags.clone(),
                        editing: Rc::new(move || {
                            editing_cell.get() == Some((flat_idx, display_pos))
                        }),
                    },
                    first_id,
                ));
                let is_selected = first_flags.selected;

                // Wrap the tree-column's inner widget with indent +
                // twist arrow — skipped while loading, since has_children
                // isn't knowable yet (a placeholder twist would be a
                // guess, not information).
                let leading_id = if is_tree_column && !loading {
                    tree_chrome(
                        ctx,
                        inner_id,
                        depth,
                        indent_per_level,
                        has_children,
                        is_expanded,
                        Some(twist_toggle(&source, &row_anchor)),
                    )
                } else {
                    inner_id
                };

                let cell_a11y =
                    CellA11y::new(leading_id, flat_idx + 2, display_pos + 1, is_selected)
                        .with_live_selected(LiveFlag::new(move || flags().selected))
                        .with_menu_target(inner_id)
                        .with_grid_cell_role(selection_mode != TableSelectionMode::None)
                        // The row publishes the level too, but the row is an
                        // ancestor of the node this view puts the AT cursor on,
                        // and that is the one place NVDA will not read a level
                        // from (`CellA11y::with_level`). A loading row omits it
                        // rather than claiming the depth-0 fallback, exactly as
                        // `CellContext::depth` above does.
                        .with_level((is_tree_column && !loading).then_some(depth + 1))
                        // A leaf declares no state, so it advertises no
                        // ExpandCollapse pattern and gets no handlers below.
                        .with_expanded(
                            (is_tree_column && !loading && has_children).then_some(is_expanded),
                        );
                // The state obliges an answer — `accesskit_consumer` derives
                // UIA's ExpandCollapse pattern from the property, not from the
                // action list, so a cell that declares `expanded` will be sent
                // Expand and Collapse regardless. It already has one: an
                // `AccessAction` bubbles, and the row's own pair (a few lines
                // down) is on the cell's path to the root. Repeating the
                // handlers here would just run `set_expanded_at` twice.
                // `the_tree_column_cell_carries_the_expand_state_and_answers_the_pair`
                // pins that the action arrives, whichever node takes it.
                let cell_id = ctx.add(cell_a11y);

                // Click-to-edit, from this column's `EditTriggers`. Per cell,
                // not per row: the row knows where the pointer was, the cell
                // knows which column it is — and which gestures that column
                // asked for. A click anywhere else still means whatever the
                // caller wired `on_row_activate` to.
                if let Some(handlers) = cell_edit_handlers(
                    col.effective_edit_triggers(self.edit_triggers),
                    &self.on_cell_edit_request,
                    &self.editing_cell,
                    &row_anchor,
                    display_pos,
                    &col.spec.id,
                ) {
                    ctx.apply_handlers(cell_id, handlers);
                }
                if let Some(handlers) = cell_edit_dismiss_handler(
                    &self.on_cell_edit_dismissed,
                    &self.editing_cell,
                    &display_col_ids,
                    &row_anchor,
                    display_pos,
                ) {
                    ctx.apply_handlers(cell_id, handlers);
                }

                cell_entries.push(((flat_idx, display_pos), cell_id));
                cell_ids.push(cell_id);
            }

            // Wrap cells in BodyRow (Role::Row by default), but add the
            // level/expanded annotations via TreeRowA11y so screen
            // readers announce the depth. Auto-measure mode hands the
            // row a `None` height so its layout_response measures the
            // tallest cell.
            let needs_measure = self.row_metrics.borrow().needs_measure();
            let row_height = if needs_measure {
                None
            } else {
                Some(self.row_metrics.borrow_mut().row_height(flat_idx))
            };
            let cell_count = cell_ids.len();
            let row_inner_id = match band {
                Some(band) => ctx.add(FullWidthRow::new(
                    band,
                    row_height,
                    self.column_widths.clone(),
                )),
                None => ctx.add(
                    BodyRow::new(
                        cell_ids,
                        flat_idx + 2,
                        row_selected,
                        row_height,
                        self.column_widths.clone(),
                        self.pane_boundaries,
                        self.scroll_x.clone(),
                    )
                    .a11y_hidden(),
                ),
            };

            // A grid is *one* Tab stop — the cell cursor is the navigation, and
            // a control the delegate put in a cell (a checkbox column, most
            // often) must not become a Tab stop of its own. Only realized rows
            // exist, so a per-cell stop would make the Tab order follow the
            // scroll position: the count tracking the realized window. Honoured up the ancestor chain by
            // `tab_stop_effective`, so one call covers every cell in the row.
            // `Space` reaches the control through the focused cell's published
            // keyboard toggle instead.
            ctx.set_tab_stop(row_inner_id, false);
            // 1-based position among this row's siblings. A loading row (no
            // metadata resolved yet) reports 1, the same "unknowable yet"
            // fallback already used for depth/has_children. The row's "of M"
            // is on the node it hangs from, not on the row: see `TreeRowA11y`.
            let position_in_set = if loading {
                1
            } else {
                self.source
                    .visible_sibling_pos(flat_idx)
                    .map_or(1, |(pos, _)| pos)
            };
            let row_at = Rc::new(crate::common::tree_a11y::RowAt::default());
            let row_a11y = TreeRowA11y::new(
                row_inner_id,
                flat_idx + 2,
                depth + 1,
                if has_children {
                    Some(is_expanded)
                } else {
                    None
                },
                row_selected,
                position_in_set,
            )
            .with_live_selected({
                let sel = selection.clone();
                LiveFlag::new(move || match (selection_mode, &sel) {
                    (TableSelectionMode::SingleRow | TableSelectionMode::MultiRow, Some(s)) => {
                        s.is_selected(flat_idx)
                    }
                    _ => false,
                })
            })
            .with_rows_below(cell_count, row_at.clone())
            .menu_target(crate::table_view::a11y::RowMenuTarget::new(
                self.focused_cell.clone(),
                flat_idx,
                cell_entries[row_cells_from..]
                    .iter()
                    .map(|&((_, at), id)| (at, id))
                    .collect(),
            ));
            // A row that declares `set_expanded` already advertises UIA's
            // ExpandCollapse pattern — `accesskit_consumer` derives support
            // from the property, not from the action list — so Windows will
            // send Expand and Collapse whether or not anything answers them.
            // Nothing did: the pattern was advertised and inert.
            //
            // ScrollIntoView is the one scroll action all three adapters
            // actually consume (UIA `IScrollItemProvider`, AppKit
            // `accessibilityScrollToVisible`, AT-SPI `ScrollTo`), and rows are
            // not focusable nodes, so without it a screen reader has no way to
            // bring one into view.
            let tree_row_id = {
                use teksilo_core::accesskit::Action;
                use teksilo_core::widget_builder::WidgetBuilder;
                let src = self.source.clone();
                let metrics = self.row_metrics.clone();
                let scroll = self.scroll_y.clone();
                let viewport = self.viewport_height.clone();
                let pinned = self.pinned_reveal.clone();
                let with_scroll = row_a11y.access_action(Action::ScrollIntoView, {
                    let count = self.source.clone();
                    move |_ctx| {
                        let vh = viewport.get();
                        let cur = scroll.get();
                        let max = {
                            let mut m = metrics.borrow_mut();
                            let total = m.total_height(count.visible_count());
                            (total - vh).max(0.0)
                        };
                        // Below the pinned ancestors, when there are any.
                        let new = match &pinned {
                            Some(pinned) => pinned.scroll_for(flat_idx, cur, vh, max),
                            None => metrics
                                .borrow_mut()
                                .scroll_for_ensure_visible(flat_idx, cur, vh, max),
                        };
                        if (new - cur).abs() > f32::EPSILON {
                            scroll.set(new);
                        }
                    }
                });
                // Only a branch gets the ExpandCollapse pair. `access_action`
                // advertises as well as handles, so attaching it to every row
                // would put the pattern on leaves — which declare no
                // `expanded` state and have nothing to open — reintroducing
                // on leaves exactly the advertised-and-inert bug this fixes
                // for branches.
                ctx.add_boxed(if has_children {
                    Box::new(
                        with_scroll
                            .access_action(Action::Expand, {
                                let src = src.clone();
                                move |_ctx| src.set_expanded_at(flat_idx, true)
                            })
                            .access_action(Action::Collapse, {
                                let src = src.clone();
                                move |_ctx| src.set_expanded_at(flat_idx, false)
                            }),
                    )
                } else {
                    Box::new(with_scroll)
                })
            };
            self.row_entries.push((flat_idx, tree_row_id));
            pane_rows.push(crate::common::tree_a11y::PaneRow {
                row: crate::common::tree_a11y::RealizedRow {
                    flat: flat_idx,
                    resolved: entry.is_some(),
                    open_branch: has_children && is_expanded,
                },
                widget: tree_row_id,
                at: row_at,
            });

            // Row handlers: selection click + optional drag-to-reorder. The
            // drag is kept apart — it goes on an enclosing `DragSurface`, not
            // on the row; see where it is applied below.
            let mut row_handlers = HandlerSet::new();
            let mut row_drag: Option<HandlerSet> = None;
            if let Some(ref sel) = selection
                && matches!(
                    selection_mode,
                    TableSelectionMode::SingleRow | TableSelectionMode::MultiRow
                )
            {
                let sel_for_click = sel.clone();
                let click_anchor = row_anchor.clone();
                let focused_for_click = self.focused_cell.clone();
                // Deferred collapse: pressing an ALREADY-selected row (no
                // modifiers) keeps the whole (multi-)selection so it can be
                // dragged; the collapse-to-single happens on release WITHOUT
                // a drag, and only on a release the row still owns (see
                // `release_completes_the_press`) — mirrors `ListView`.
                let pending_collapse = crate::data_views::deferred_select::pending_cell();
                let focused_for_up = self.focused_cell.clone();
                row_handlers = row_handlers.on_pointer_event(move |event, ctx| match event {
                    WidgetEvent::PointerDown {
                        button: PointerButton::Primary,
                        modifiers,
                        ..
                    } => {
                        // Resolve the row's CURRENT position once: rows above
                        // may have appeared or vanished since this handler was
                        // built, and a gone row must not hand its click to
                        // whoever took its slot. The interactive-child guard
                        // lives in the shared helper, which also clears a stale
                        // deferred decision — so a vanished row clears it here
                        // rather than stranding the flag.
                        let Some(row_index_for_click) = click_anchor.index() else {
                            pending_collapse.set(None);
                            return EventResponse::Ignored;
                        };
                        // The shared helper owns the whole decision: the
                        // interactive-child guard, the accelerator and shift
                        // clicks, the deferred collapse, and — for a direct
                        // pointer — deferring the lot to the release. Its
                        // return value is whether the nav cursor should move
                        // now, so the arrow-nav origin can never point at a row
                        // the selection does not.
                        //
                        // The row-nav origin is
                        // `focused_cell.get().unwrap_or((0, 0))`, which nothing
                        // else writes on a click. The existing column is kept;
                        // the ring stays hidden (gated on the pointer/keyboard
                        // `focus_visible` modality).
                        if crate::data_views::deferred_select::on_down(
                            &sel_for_click,
                            row_index_for_click,
                            *modifiers,
                            &pending_collapse,
                            ctx,
                        ) {
                            let col = focused_for_click.get().map(|(_, c)| c).unwrap_or(0);
                            focused_for_click.set(Some((row_index_for_click, col)));
                        }
                        EventResponse::Ignored
                    }
                    WidgetEvent::PointerUp {
                        button: PointerButton::Primary,
                        ..
                    } => {
                        // Apply whatever the press deferred — the collapse of
                        // a multi-selection a mouse kept alive for a drag, or a
                        // direct pointer's whole decision, nav cursor included.
                        // The helper owns the interactive-child guard and asks
                        // `release_completes_the_press` for itself, which is
                        // how a finger's pan claim (which wins the arbitration
                        // without raising a drag, so the `PointerUp` is not
                        // routed to `handle_drag_drop` and does arrive here)
                        // commits nothing.
                        match click_anchor.index() {
                            Some(row) => {
                                if crate::data_views::deferred_select::on_up(
                                    &sel_for_click,
                                    row,
                                    &pending_collapse,
                                    ctx,
                                ) {
                                    let col = focused_for_up.get().map(|(_, c)| c).unwrap_or(0);
                                    focused_for_up.set(Some((row, col)));
                                }
                            }
                            None => pending_collapse.set(None),
                        }
                        EventResponse::Ignored
                    }
                    _ => EventResponse::Ignored,
                });
            }
            // The non-drag alternative to that drag: the sibling moves and
            // the two reparents as AccessKit custom actions plus a context menu
            // carrying the same rows, both calling the root's own commit
            // closures. See `common::ordered_move`.
            if let Some(ref sibling) = self.reorder_perform {
                let anchor = self.source.anchor(flat_idx);
                let live: Rc<dyn Fn() -> Option<usize>> = Rc::new(move || anchor.index());
                // Availability reads off the SIBLING set, not the flattening: a
                // node last among its siblings cannot move down however many
                // rows follow it on screen.
                let (pos, size) = self.source.sibling_position(flat_idx);
                let mut extra: Vec<(
                    teksilo_i18n::LocalizedString,
                    Rc<dyn Fn(&mut teksilo_core::widget::EventContext)>,
                )> = Vec::new();
                if let Some(ref reparent) = self.reparent_perform {
                    for mv in crate::common::ordered_move::TreeMove::ALL {
                        let reachable = match mv {
                            crate::common::ordered_move::TreeMove::Indent => pos > 1,
                            crate::common::ordered_move::TreeMove::Outdent => depth > 0,
                        };
                        if !reachable {
                            continue;
                        }
                        let reparent = reparent.clone();
                        let live = live.clone();
                        extra.push((
                            mv.label(),
                            Rc::new(move |ctx: &mut teksilo_core::widget::EventContext| {
                                if let Some(flat) = live() {
                                    reparent(mv, flat, ctx);
                                }
                            }),
                        ));
                    }
                }
                crate::common::ordered_move::RowCommands {
                    perform: crate::common::ordered_move::bind_row(sibling, live),
                    from: pos.saturating_sub(1),
                    count: size,
                    axis: crate::common::ordered_move::MoveAxis::Vertical,
                    extra,
                }
                .install(ctx, tree_row_id);
            }

            // When reorderable OR exportable, attach an on_drag handler to
            // start the drag. Selection-aware: the whole selection when the
            // pressed row is part of a multi-selection, else just the
            // pressed row. Export clones/MIME are built only when the view
            // opted in via `.exportable(..)` / `.export_external(..)`.
            let is_drag_source = self.export.is_drag_source(self.reorderable);
            // Per-row drag eligibility is the SOURCE's call (a locked/trashed row
            // may refuse to move), mirroring `TreeView`. Without this a source's
            // `set_drag_policy` would be silently overridden by the view.
            let drag_gate = self.source.dnd.drag_fn.clone();
            if is_drag_source && drag_gate(flat_idx) == DragEligibility::CanDrag {
                let drag_model_id = self.model_id;
                let anchor = self.drag_anchor;
                let preview_flat = flat_idx;
                let source_for_preview = source.clone();
                let columns_for_preview = columns.clone();
                let display_for_preview = display_indices.clone();
                let widths_for_preview = self.column_widths.clone();
                let metrics_for_preview = self.row_metrics.clone();
                let tree_pos_for_preview = tree_display_pos;
                // A full-width row is picked up as what it shows: its band.
                let band_for_preview = full_width
                    .as_ref()
                    .filter(|_| band.is_some())
                    .map(|fw| fw.delegate.clone());
                let sel_for_drag = selection.clone();
                let export_for_drag = self.export.clone();
                let source_for_drag = source.clone();
                row_drag = Some(crate::data_views::row_grab_surface().on_drag(
                    move |phase, ctx| {
                        if let teksilo_core::gesture::DragPhase::Started { .. } = phase {
                            // Selection-aware dragged set: the whole selection
                            // when the pressed row is part of a
                            // multi-selection, else just the pressed row.
                            let rows: Vec<usize> = match sel_for_drag.as_ref() {
                                Some(s) if s.is_selected(preview_flat) => {
                                    let mut v = s.selected_indices();
                                    v.sort_unstable();
                                    if v.len() <= 1 { vec![preview_flat] } else { v }
                                }
                                _ => vec![preview_flat],
                            };

                            // Reader: pulls the item at a flat visible index
                            // through the projection (skips a row that isn't
                            // currently resident — the shared `build_payload`
                            // drops it so `rows`/`items` stay index-aligned).
                            let src_r = source_for_drag.clone();
                            let read =
                                move |i: usize, f: &mut dyn FnMut(&T)| (src_r.read_item_fn)(i, f);

                            // Snapshot-out: resolve the dragged flat indices to
                            // stable `NodeId`s NOW, at drag-start, so the
                            // default move-out removal stays correct even if
                            // the tree reshuffles before the drag ends.
                            // Re-checks existence right before each removal, so
                            // a descendant already removed by its ancestor's
                            // subtree removal (`nodes` is in ascending
                            // pre-order — an ancestor always precedes its
                            // descendants) is safely skipped instead of the
                            // stale-key panic `TreeModel::remove` would raise.
                            let snapshot_out = source_for_drag.dnd.snapshot_out_fn.clone();

                            let Some(payload) = export_for_drag.build_payload(
                                drag_model_id,
                                rows,
                                &read,
                                &snapshot_out,
                            ) else {
                                return;
                            };

                            // Flat multi-cell preview of the PRESSED row (indent
                            // is dropped in the floating preview — it reads as
                            // the row's content picked up, even when a
                            // multi-row selection is being dragged).
                            let mut widths = widths_for_preview.borrow().clone();
                            let h = metrics_for_preview.borrow_mut().row_height(preview_flat);
                            let total_w = widths.iter().sum::<f32>().max(120.0);
                            if band_for_preview.is_some() {
                                widths = vec![total_w];
                            }
                            let mut cells: Vec<Box<dyn Widget>> = Vec::new();
                            // Both halves must come from the same row: if the meta
                            // is missing the row is not really resident, so build no
                            // preview rather than one at a fabricated depth 0.
                            let preview_meta = source_for_preview.meta(preview_flat);
                            (source_for_preview.read_item_fn)(preview_flat, &mut |item| {
                                let Some(e) = preview_meta else {
                                    return;
                                };
                                if let Some(ref band) = band_for_preview {
                                    let band_ctx = CellContext {
                                        row_index: preview_flat,
                                        col_id: display_for_preview
                                            .get(tree_pos_for_preview)
                                            .map(|&i| columns_for_preview[i].spec.id.clone())
                                            .unwrap_or_default(),
                                        col_index: tree_pos_for_preview,
                                        is_selected: false,
                                        is_focused: false,
                                        is_hovered: false,
                                        is_editing: false,
                                        depth: Some(e.depth),
                                        is_tree_column: true,
                                    };
                                    cells = vec![band(item, &band_ctx)];
                                    return;
                                }
                                cells = {
                                    display_for_preview
                                        .iter()
                                        .enumerate()
                                        .map(|(display_pos, &col_idx)| {
                                            let col = &columns_for_preview[col_idx];
                                            let cell_ctx = CellContext {
                                                row_index: preview_flat,
                                                col_id: col.spec.id.clone(),
                                                col_index: display_pos,
                                                is_selected: false,
                                                is_focused: false,
                                                is_hovered: false,
                                                is_editing: false,
                                                depth: Some(e.depth),
                                                is_tree_column: display_pos == tree_pos_for_preview,
                                            };
                                            (col.cell)(item, &cell_ctx)
                                        })
                                        .collect::<Vec<_>>()
                                };
                            });
                            if cells.is_empty() {
                                ctx.start_drag(anchor, payload);
                                return;
                            }
                            let preview = Box::new(crate::drag_preview::DragPreview::new(
                                total_w,
                                h,
                                Box::new(CellRowPreview::new(cells, widths, h)),
                            )) as Box<dyn Widget>;
                            ctx.start_drag_with_preview(anchor, payload, preview);
                        }
                    },
                ));
            }
            // Row activation (open/commit) — a gesture, so it arbitrates
            // against the reorder drag via the gesture arena (a click
            // activates, a drag does not). `SingleClick` → `on_tap`,
            // `DoubleClick` → `on_double_tap`; Enter/Space activates too.
            if let Some(ref cb) = self.on_row_activate {
                let cb = cb.clone();
                // Anchored: a row that moved (or vanished) between build and
                // click must not activate whichever row took its slot.
                let activate_anchor = row_anchor.clone();
                let handlers = match self.activate_on {
                    crate::data_views::ActivateOn::SingleClick => {
                        let a = activate_anchor;
                        HandlerSet::new().on_tap(move |tap, ctx| {
                            if let Some(i) = a.index() {
                                cb(i, crate::data_views::Activation::Pointer(*tap), ctx);
                            }
                        })
                    }
                    crate::data_views::ActivateOn::DoubleClick => {
                        let a = activate_anchor;
                        // **Editing wins over activation, and the framework
                        // arbitrates it — there is nothing to guard here.** A
                        // node carrying a gesture arena answers `Handled` to
                        // the press and the bubble stops there, so once a cell
                        // takes a click trigger its row's activation no longer
                        // sees clicks on *that column*. Which is the wanted
                        // reading: a column that edits on double-click must not
                        // also open the row on the same gesture. Every other
                        // column still activates.
                        HandlerSet::new().on_double_tap(move |tap, ctx| {
                            if let Some(i) = a.index() {
                                cb(i, crate::data_views::Activation::Pointer(*tap), ctx);
                            }
                        })
                    }
                };
                ctx.apply_handlers(tree_row_id, handlers);
            }
            ctx.apply_handlers(tree_row_id, row_handlers);

            // The reorder drag goes on a wrapper that STRICTLY encloses this
            // row, never on the row itself: a drag on the node that captures
            // the press is driven by the capture dispatch, which runs before
            // the arbitration advances, so it latches at `drag_slop` and
            // decides the sequence before the view's own `PanClaim` can win at
            // `pan_slop`. Enclosing it is also the only shape the tree arms
            // `DragActivation` for — `Immediate` for a mouse, `AfterLongPress`
            // for a finger. The absorber guarantees the row a gesture arena so
            // something *inside* the wrapper takes the press.
            let mut row_root = tree_row_id;
            if let Some(drag) = row_drag {
                ctx.apply_handlers(tree_row_id, crate::data_views::press_absorber());
                row_root = ctx.add(crate::data_views::DragSurface::new(tree_row_id));
                ctx.apply_handlers(row_root, drag);
            }
            self.row_roots.push(row_root);
        }
        ctx.end_view_focus();
        self.at = crate::common::tree_a11y::PaneAt::build(
            &self.source,
            &pane_rows,
            self.type_ahead_label.as_deref(),
            nested,
        );
        // Actions on the stand-ins come to this pane (it owns them).
        ctx.apply_self_handlers(crate::common::tree_a11y::stand_in_actions(
            ctx.self_id(),
            self.source.clone(),
            self.at.stand_ins.iter().map(|s| s.flat).collect(),
        ));

        *self.cell_map.borrow_mut() = cell_entries;
        self.editor_focus.give_back(ctx, self.drag_anchor);

        // Publish the realized (index -> row wrapper id) map for the view.
        *self.row_map.borrow_mut() = self.row_entries.clone();

        self.row_roots.clone()
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        // Only an allocation may seed the cached viewport — a measurement's
        // fallback would desync `build`'s realization window (`common::viewport`).
        crate::common::viewport::viewport_size(
            proposal,
            &self.viewport_height,
            Size::new(400.0, 300.0),
        )
        .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        ctx: &LayoutContext,
    ) {
        // The allocated height is the authoritative viewport: `build` sizes its
        // realization window from this, and a stale value there costs a
        // permanent rebuild loop (`common::viewport`).
        crate::common::viewport::record_viewport_height(&self.viewport_height, bounds.height);

        // Auto-measure pass: measure every realized row at the pane
        // width (the row reports its tallest cell, height-for-width),
        // feed the heights back, and apply the scroll-anchor delta so
        // content above the viewport stays put. Measurements are
        // collected with NO metrics borrow held.
        if self.row_metrics.borrow().needs_measure() {
            let count = self.source.visible_count();
            let pre_total = self.row_metrics.borrow_mut().total_height(count);
            let mut measured = Vec::with_capacity(children.len());
            for (i, child) in children.iter().enumerate() {
                if let Some(size) = ctx.child_size(child.id, SizeProposal::with_width(bounds.width))
                {
                    let (flat_idx, _) = self.row_entries[i];
                    measured.push((flat_idx, size.height));
                }
            }
            let anchor = self
                .row_metrics
                .borrow_mut()
                .observe_measured(&measured, self.scroll_y.get());
            if anchor.abs() > 0.01 {
                // Safe from place_children: the dirty flag is set but the
                // binding flush already ran this pass — lands next frame.
                self.scroll_y.set((self.scroll_y.get() + anchor).max(0.0));
            }

            // Realization re-check: corrected offsets may reveal viewport
            // rows the estimated offsets never realized. Request a pane
            // rebuild for next frame; the 0.01 measurement epsilon
            // guarantees convergence.
            let (vs, ve) = self.row_metrics.borrow_mut().visible_range(
                self.scroll_y.get(),
                self.viewport_height.get(),
                count,
                0,
            );
            if vs < self.prev_built_start.get() || ve > self.prev_built_end.get() {
                self.prev_built_start.set(vs.saturating_sub(BUFFER_ROWS));
                self.prev_built_end.set((ve + BUFFER_ROWS).min(count));
                self.version.set(self.version.get() + 1);
            }

            // Total-refresh poke: re-place the root next frame when the
            // measure pass changed the content total (see the field doc).
            let post_total = self.row_metrics.borrow_mut().total_height(count);
            if (post_total - pre_total).abs() > 0.01 {
                self.total_refresh.set(self.total_refresh.get() + 1);
            }
        }

        // A handle's reveal, now that the measure pass and the anchoring have
        // settled the offsets it is computed from.
        self.apply_reveal(bounds.height);

        let scroll_y = self.scroll_y.get();
        for (i, child) in children.iter_mut().enumerate() {
            let (flat_idx, _) = self.row_entries[i];
            let (top, height) = {
                let mut m = self.row_metrics.borrow_mut();
                (m.row_top(flat_idx), m.row_height(flat_idx))
            };
            let y = bounds.y + top - scroll_y;
            child.origin = Point::new(bounds.x, y);
            child.size = Size::new(bounds.width, height);
        }
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        // The ARIA-blessed intermediate between `Role::TreeGrid` and
        // `Role::Row` (same shape as `BodyPane` under `Role::Table`).
        builder.set_role(teksilo_core::accesskit::Role::RowGroup);
        // The root rows' "of M", and on Windows and Linux the stand-ins for
        // unrealized ancestors (see `common::tree_a11y`).
        self.at.publish(builder, teksilo_core::accesskit::Role::Row);
    }

    fn children(&self) -> Vec<WidgetId> {
        self.row_roots.clone()
    }

    fn accessibility_children(&self) -> Option<Vec<WidgetId>> {
        self.at.accessibility_children()
    }

    fn wants_descendant_redirects(&self) -> bool {
        self.at.wants_descendant_redirects()
    }

    fn a11y_redirect_descendant(
        &self,
        self_id: WidgetId,
        descendant: WidgetId,
    ) -> Option<teksilo_core::accesskit::NodeId> {
        self.at.redirect(self_id, descendant)
    }

    fn clips_children(&self) -> bool {
        true
    }
}
