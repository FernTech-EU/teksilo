// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `GridBodyPane<T>` — the virtualized tile pane.
//!
//! Like `TableView`'s `BodyPane`, this is a **sibling** of the scrollbar
//! rather than its ancestor, so rebuilds triggered by scroll-buffer exits
//! or column-count changes don't tear down the scrollbar mid-thumb-drag
//! (the framework's rebuild deferral only skips rebuilds targeting an
//! *ancestor* of the captured widget). `GridView` owns the pane, the
//! optional scrollbar, and the `GridOverlay` as three flat children.
//!
//! The pane realizes only the tiles in the strategy's visible range (plus
//! buffer), positions them at `tile_rect - scroll`, and — for
//! variable-height strategies — measures each realized tile and feeds the
//! heights back for scroll-anchoring (see [`GridLayoutStrategy::observe_measured`]).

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

use super::TileContext;
use super::a11y::{TileA11y, TileBody};
use super::layout::GridLayoutStrategy;
use crate::data_views::{RowSelection, ViewId, default_placeholder};

pub(crate) type LenFn = Rc<dyn Fn() -> usize>;
pub(crate) type WithItemFn<T> =
    Rc<dyn Fn(usize, &dyn Fn(&T) -> Box<dyn Widget>) -> Option<Box<dyn Widget>>>;
/// Read `&T` from the resident row at `index` via a side-effecting callback,
/// returning whether it ran (row present + loaded). Powers export
/// item-cloning (`.exportable(..)`) without the delegate's widget-building
/// path.
pub(crate) type ReadItemFn<T> = Rc<dyn Fn(usize, &mut dyn FnMut(&T)) -> bool>;
pub(crate) type TileDelegate<T> = Rc<dyn Fn(&TileContext<'_, T>) -> Box<dyn Widget>>;
/// Per-tile transferable gate (source-owned): may this tile begin a drag?
pub(crate) type DragFn = Rc<dyn Fn(usize) -> DragEligibility>;
/// Per-tile residency state (source-owned): is this tile loaded, or a
/// windowed placeholder?
pub(crate) type RowStateFn = Rc<dyn Fn(usize) -> RowState>;
/// Nudge the source to load a visible range / append the next page.
pub(crate) type RequestWindowFn = Rc<dyn Fn(std::ops::Range<usize>)>;
pub(crate) type CanFetchMoreFn = Rc<dyn Fn() -> bool>;
pub(crate) type FetchMoreFn = Rc<dyn Fn()>;

/// How close (in tiles) the realized window's end must come to the total
/// before an append-only source is asked to `fetch_more`.
const FETCH_BUFFER_TILES: usize = 24;

pub(crate) struct GridBodyPane<T: 'static> {
    pub(crate) len_fn: LenFn,
    pub(crate) with_item_fn: WithItemFn<T>,
    pub(crate) delegate: TileDelegate<T>,

    pub(crate) strategy: Rc<dyn GridLayoutStrategy>,
    pub(crate) viewport_width: Rc<Cell<f32>>,
    pub(crate) viewport_height: Rc<Cell<f32>>,
    /// The pane's absolute (window) origin, published each `place_children`
    /// pass so `GridView`'s keyboard handler can chase the focused tile into
    /// enclosing scroll areas. Shares the `GridView`'s `viewport_origin` cell
    /// (`None` until this pane lays out at least once).
    pub(crate) viewport_origin: Rc<Cell<Option<teksilo_canvas::Point>>>,
    /// The offset this pane places its content at, published each
    /// `place_children` pass for `GridView`'s answer to `ScrollIntoView`.
    pub(crate) laid_out_scroll_y: Rc<Cell<Option<f32>>>,
    /// Live column count, written by `GridView::place_children`. Drives a
    /// rebuild when the window resize changes how many columns fit.
    pub(crate) column_count: Signal<usize>,

    pub(crate) scroll_y: Signal<f32>,
    pub(crate) selection: Option<RowSelection>,
    /// Says the new count when a click or an assistive click on a tile
    /// changes how many are selected. See `selection_count`.
    pub(crate) count_voice: Option<super::selection_count::SelectionCountVoice>,
    /// Read-only snapshot for `TileContext::is_focused`. The pane does NOT
    /// rebuild on focus change — the focus ring is painted by `GridOverlay`.
    pub(crate) focused_index: Signal<Option<usize>>,

    // Per-tile interaction callbacks (Phase 3).
    #[allow(clippy::type_complexity)]
    pub(crate) on_tile_activate: Option<crate::data_views::ActivateFn>,
    pub(crate) activate_on: crate::data_views::ActivateOn,
    /// The detail band, when one is in force: the tiles publish whether
    /// theirs is open, and opening one moves the tiles after it.
    pub(crate) detail: Option<Rc<super::detail::DetailState>>,
    /// The non-drag reorder, bound once by the grid. `Some` exactly when the
    /// grid is reorderable; each realized tile binds its own index into it and
    /// gets the menu rows and custom actions SC 2.5.7 asks for.
    #[allow(clippy::type_complexity)]
    pub(crate) reorder_perform:
        Option<Rc<dyn Fn(usize, usize, &mut teksilo_core::widget::EventContext)>>,
    #[allow(clippy::type_complexity)]
    pub(crate) tile_context_menu: Option<
        Rc<
            dyn Fn(
                usize,
                teksilo_canvas::Point,
                &mut teksilo_core::widget::EventContext,
            ) -> Option<Box<dyn Widget>>,
        >,
    >,
    /// Per-tile accessible name for the `GridCell` (see `GridView::tile_a11y_label`).
    #[allow(clippy::type_complexity)]
    pub(crate) tile_a11y_label: Option<Rc<dyn Fn(usize) -> String>>,
    pub(crate) reorderable: bool,
    pub(crate) model_id: ViewId,
    /// Cross-widget export / foreign-receive machinery, shared with
    /// `GridView` (the single source of truth for the setting) — the
    /// drag-start payload build and the move-out completion.
    pub(crate) export: crate::data_views::RowExport<T>,
    /// Read `&T` from the resident row at `index` (source-owned), used to
    /// clone dragged items for export.
    pub(crate) read_item_fn: ReadItemFn<T>,
    /// Stable-key removal thunk resolver for the default move-out
    /// (source-owned), invoked at drag-start via `RowExport::build_payload`.
    pub(crate) snapshot_out_fn: crate::data_views::SnapshotOutFn,
    /// The GridView root's focusable `WidgetId`. The focus scope this pane
    /// opens for its tiles is keyed on the root (where keyboard focus lands),
    /// not on the pane itself (a non-focusable child), so a `StandardItem`
    /// tile's focus-aware selection tracks the grid's real focus.
    pub(crate) scope_owner: WidgetId,
    /// Source-owned DnD + lazy capability closures (erased from the backing
    /// `ListDataSource`). `drag_fn` gates per-tile drag start; `row_state_fn`
    /// drives windowed placeholders; the lazy trio nudges the source to load
    /// the realized window / fetch the next page as the viewport advances.
    pub(crate) drag_fn: DragFn,
    pub(crate) row_state_fn: RowStateFn,
    pub(crate) request_window_fn: RequestWindowFn,
    pub(crate) can_fetch_more_fn: CanFetchMoreFn,
    pub(crate) fetch_more_fn: FetchMoreFn,
    /// Shared (flat index → tile wrapper id) map, written at the end of
    /// each build for the container's `active_descendant` roving focus.
    pub(crate) tile_map: Rc<RefCell<Vec<(usize, WidgetId)>>>,

    // Section headers (Phase 4). When set, the pane realizes a header widget
    // per visible section alongside the tiles.
    #[allow(clippy::type_complexity)]
    pub(crate) header_factory: Option<Rc<dyn Fn(usize) -> Box<dyn Widget>>>,
    #[allow(clippy::type_complexity)]
    pub(crate) header_title: Option<Rc<dyn Fn(usize) -> String>>,

    /// Pane-local rebuild trigger. A persistent field (re-bound each
    /// build) so `place_children`'s post-measure realization re-check
    /// can request a rebuild of this pane.
    pub(crate) version: Signal<u64>,
    /// Bound at `Relayout` on the `GridView` ROOT — bumped when a
    /// measure pass changes the content total so the root re-places
    /// with the corrected `max_scroll_y` / thumb ratio next frame (the
    /// root computes them before this pane measures; without the poke
    /// they'd stay stale until the next scroll).
    pub(crate) total_refresh: Signal<u64>,
    /// Realized tile range from the latest build — consulted by both
    /// the scroll observer and the realization re-check.
    pub(crate) prev_built_start: Rc<Cell<usize>>,
    pub(crate) prev_built_end: Rc<Cell<usize>>,

    // Build state
    pub(crate) tile_entries: Vec<(usize, WidgetId)>,
    /// The ids this pane hands the arena as its tile children, positionally
    /// aligned with [`Self::tile_entries`].
    ///
    /// A tile that is a drag source is wrapped in a
    /// [`DragSurface`](crate::data_views::DragSurface) — the drag has to
    /// strictly enclose whatever captures the press — so its layout child is
    /// the wrapper. `tile_entries` (and so `tile_map`) stays on the
    /// accessibility node.
    pub(crate) tile_roots: Vec<(usize, WidgetId)>,
    pub(crate) header_entries: Vec<(usize, WidgetId)>,

    /// Re-entrancy guard for `place_children`'s Relayout-bound signal
    /// writes (`scroll_y`, `version`, `total_refresh`) — see the comment
    /// at their call site. Not `Rc`-shared: purely internal bookkeeping
    /// for this one pane instance.
    pub(crate) in_place_children: Cell<bool>,
}

impl<T: 'static> GridBodyPane<T> {
    fn visible(&self) -> (usize, usize) {
        let count = (self.len_fn)();
        let vr = self.strategy.visible_range(
            self.scroll_y.get(),
            self.viewport_height.get(),
            self.viewport_width.get(),
            count,
        );
        (vr.start, vr.end)
    }
}

impl<T: 'static> std::fmt::Debug for GridBodyPane<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GridBodyPane")
            .field("items", &(self.len_fn)())
            .field("realized", &self.tile_entries.len())
            .finish()
    }
}

impl<T: 'static> Widget for GridBodyPane<T> {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        // Self-rebuild trigger. A persistent field (not `ctx.signal`)
        // so the realization re-check in `place_children` can bump it
        // after measurement.
        let version = self.version.clone();
        version.bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);

        // Scroll re-places tiles without rebuilding (within buffer).
        self.scroll_y.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::Relayout,
        );
        ctx.register_animated_signal(&self.scroll_y);

        // Buffer-exit detection → rebuild THIS pane (sibling of scrollbar).
        let (initial_start, initial_end) = self.visible();
        self.prev_built_start.set(initial_start);
        self.prev_built_end.set(initial_end);
        let scroll_handle = {
            let strategy = self.strategy.clone();
            let len = self.len_fn.clone();
            let vp_h = self.viewport_height.clone();
            let vp_w = self.viewport_width.clone();
            let ps = self.prev_built_start.clone();
            let pe = self.prev_built_end.clone();
            let version = version.clone();
            self.scroll_y.observe(move |y| {
                let vr = strategy.visible_range(*y, vp_h.get(), vp_w.get(), (len)());
                if vr.start < ps.get() || vr.end > pe.get() {
                    ps.set(vr.start);
                    pe.set(vr.end);
                    version.set(version.get() + 1);
                }
            })
        };
        ctx.own_handle(scroll_handle);

        // Opening, closing or moving the detail band moves every tile after
        // it: a relayout, and no more. The realized window is the one a
        // viewport would hold with no band (`DetailRowStrategy::visible_range`),
        // so a band that changes needs no tile this pane has not built, and
        // none is replaced. A rebuild here, when the window read at the write
        // outgrew the built one, replaced every tile node whenever a band in
        // view closed or moved.
        if let Some(ref d) = self.detail {
            d.expanded.bind_to(
                ctx.self_id(),
                ctx.binding_registry(),
                BindingLevel::Relayout,
            );
        }

        // Column-count change (window resize reflow) → rebuild.
        {
            let v = version.clone();
            let counter = Rc::new(Cell::new(0_u64));
            ctx.effect(&self.column_count, move |_| {
                counter.set(counter.get() + 1);
                v.set(counter.get());
            });
        }

        // A selection change is deliberately NOT observed here. Each tile
        // watches its own selectedness from inside its `TileA11y` and
        // rebuilds only what is under it, so a change replaces the delegate
        // widgets of the tiles it flipped and no tile node. See `TileA11y`
        // for what that identity is load-bearing for.

        // Export completion (move-out): fires on the drag source — THIS
        // pane's own id, the stable id `start_drag` is anchored on below. A
        // same-view reorder is applied by `GridView`'s root `on_drop`, which
        // calls `note_self_reorder`, so it is skipped here (already applied).
        ctx.apply_self_handlers(self.export.install_completion(HandlerSet::new()));

        // Realize the visible tiles.
        self.tile_entries.clear();
        self.tile_roots.clear();
        let total = (self.len_fn)();
        let (start, end) = self.visible();
        // Lazy: nudge the source to load the realized window, and fetch more
        // as the viewport nears the end (append-only sources). Fires on every
        // pane build — i.e. on each scroll-buffer exit — matching ListView.
        (self.request_window_fn)(start..end);
        if (self.can_fetch_more_fn)() && end + FETCH_BUFFER_TILES >= total {
            (self.fetch_more_fn)();
        }
        // Cloned per tile below: a shallow `Rc` bump of the facade's closures.
        let sel_facade = self.selection.clone();

        ctx.begin_view_focus_for(self.scope_owner);
        for i in start..end {
            // Per-strategy: global row-major math for uniform/variable-row/
            // waterfall, section-local for a sectioned grid (each section
            // starts its own row band — see `SectionedGrid::tile_row_col`).
            let (row, col) = self.strategy.tile_row_col(i, self.viewport_width.get());
            // Has this tile anything to show? The wrapper builds the tile
            // widget itself, so the answer is needed before the wrapper
            // exists, and `read_item_fn` reports presence without building
            // anything. A `Loading` tile (data not yet resident) renders a
            // placeholder skeleton instead of being skipped, so the scrollbar
            // and layout stay stable while the window loads.
            let has_item = (self.read_item_fn)(i, &mut |_| {});
            if !has_item && (self.row_state_fn)(i) != RowState::Loading {
                continue;
            }

            // Everything the tile needs to draw itself, closed over once. The
            // wrapper calls this on its first build and again whenever this
            // tile's own selectedness flips.
            let body: TileBody = {
                let with_item = self.with_item_fn.clone();
                let delegate = self.delegate.clone();
                let row_state = self.row_state_fn.clone();
                let focused_index = self.focused_index.clone();
                let scope_owner = self.scope_owner;
                Rc::new(move |ctx: &mut BuildContext, selected: bool| {
                    let is_focused = focused_index.get() == Some(i);
                    let widget = (with_item)(i, &|item| {
                        delegate(&TileContext {
                            index: i,
                            row,
                            col,
                            item,
                            is_selected: selected,
                            is_focused,
                        })
                    })
                    .or_else(|| ((row_state)(i) == RowState::Loading).then(default_placeholder))?;
                    // The scope the pane opens around its tiles is closed by
                    // the time a tile rebuilds on its own, so the tile opens
                    // it again: a `StandardItem` delegate's focus-aware
                    // selection reads the grid's keyboard focus through it.
                    ctx.begin_view_focus_for(scope_owner);
                    let inner_id = ctx.add_boxed(widget);
                    ctx.end_view_focus();
                    Some(inner_id)
                })
            };

            let a11y_name = self.tile_a11y_label.as_ref().map(|f| f(i));
            let tile_id = ctx.add(TileA11y::new(
                body,
                sel_facade.clone(),
                i,
                row + 1,
                col + 1,
                a11y_name,
                self.detail.clone(),
            ));

            // A grid is *one* Tab stop — the 2-D cursor is the navigation.
            // Anything focusable the delegate put in a tile would otherwise be
            // a stop of its own, and only realized tiles exist, so the Tab
            // order would follow the scroll position. `Space` reaches such a
            // control through the focused tile's published keyboard toggle.
            ctx.set_tab_stop(tile_id, false);

            // Selection click. Returns Ignored so the gesture arena still
            // sees the PointerDown (drag-to-reorder / marquee). Deferred
            // collapse: pressing an already-selected tile (no modifiers)
            // keeps the whole (multi-)selection so it can be dragged; the
            // collapse-to-single happens on release WITHOUT a drag, and only
            // on a release the tile still owns (`release_completes_the_press`).
            // The
            // press-claimed guard, Ctrl/Shift handling, and the defer rule
            // itself live in the shared `deferred_select` helper (mirrors
            // `ListView` / `TreeView`); only the focus-follows-selection
            // step is grid-specific, gated on `on_down`'s return.
            if let Some(ref sel) = sel_facade {
                let sel_click = sel.clone();
                let focused_set = self.focused_index.clone();
                let idx = i;
                let pending_collapse = crate::data_views::deferred_select::pending_cell();
                let voice = self.count_voice.clone();
                let on_press = move |event: &WidgetEvent, ctx: &mut EventContext| match event {
                    WidgetEvent::PointerDown {
                        button: PointerButton::Primary,
                        modifiers,
                        ..
                    } => {
                        if crate::data_views::deferred_select::on_down(
                            &sel_click,
                            idx,
                            *modifiers,
                            &pending_collapse,
                            ctx,
                        ) {
                            focused_set.set(Some(idx));
                        }
                        EventResponse::Ignored
                    }
                    WidgetEvent::PointerUp {
                        button: PointerButton::Primary,
                        ..
                    } => {
                        // The nav cursor travels with the applied
                        // selection, not with the press: for a direct
                        // pointer the whole decision is made here.
                        if crate::data_views::deferred_select::on_up(
                            &sel_click,
                            idx,
                            &pending_collapse,
                            ctx,
                        ) {
                            focused_set.set(Some(idx));
                        }
                        EventResponse::Ignored
                    }
                    _ => EventResponse::Ignored,
                };
                ctx.apply_handlers(
                    tile_id,
                    HandlerSet::new().on_pointer_event(move |event, ctx| match voice.as_ref() {
                        Some(voice) => voice.around(ctx, |ctx| on_press(event, ctx)),
                        None => on_press(event, ctx),
                    }),
                );
            }

            // Activation (double-tap), context menu, drag-to-reorder, and
            // the AT click. `extra` is always applied — every tile carries
            // the access-action handler below.
            let mut extra = HandlerSet::new();
            if let Some(cb) = &self.on_tile_activate {
                let cb = cb.clone();
                let idx = i;
                extra = match self.activate_on {
                    crate::data_views::ActivateOn::SingleClick => extra.on_tap(move |tap, ctx| {
                        cb(idx, crate::data_views::Activation::Pointer(*tap), ctx)
                    }),
                    crate::data_views::ActivateOn::DoubleClick => {
                        extra.on_double_tap(move |tap, ctx| {
                            cb(idx, crate::data_views::Activation::Pointer(*tap), ctx)
                        })
                    }
                };
            }
            if let Some(factory) = &self.tile_context_menu {
                let factory = factory.clone();
                let idx = i;
                extra = extra.context_menu(move |pos, ctx| factory(idx, pos, ctx));
            }
            let mut tile_drag: Option<HandlerSet> = None;
            if self.export.is_drag_source(self.reorderable) {
                let idx = i;
                let model_id = self.model_id;
                let anchor = ctx.self_id();
                let delegate = self.delegate.clone();
                let with_item = self.with_item_fn.clone();
                let strategy = self.strategy.clone();
                let vp_w = self.viewport_width.clone();
                let drag_gate = self.drag_fn.clone();
                // Export capture: the dragged set is selection-aware; the
                // shared `RowExport` builds the payload (clones / MIME /
                // Loading-filter / stash) when the view opted in.
                let sel_for_drag = self.selection.clone();
                let export_for_drag = self.export.clone();
                let read_for_drag = self.read_item_fn.clone();
                let snapshot_for_drag = self.snapshot_out_fn.clone();
                tile_drag = Some(crate::data_views::row_grab_surface().on_drag(
                    move |phase, ctx| {
                        if let teksilo_core::gesture::DragPhase::Started { .. } = phase {
                            // The source's per-tile transferable gate.
                            if (drag_gate)(idx) == DragEligibility::NoDrag {
                                return;
                            }
                            // Selection-aware dragged set: the whole selection
                            // when the pressed tile is part of a
                            // multi-selection, else just the pressed tile.
                            let rows: Vec<usize> = match sel_for_drag.as_ref() {
                                Some(s) if s.is_selected(idx) => {
                                    let mut v = s.selected_indices();
                                    v.sort_unstable();
                                    if v.len() <= 1 { vec![idx] } else { v }
                                }
                                _ => vec![idx],
                            };
                            let Some(payload) = export_for_drag.build_payload(
                                model_id,
                                rows,
                                &*read_for_drag,
                                &snapshot_for_drag,
                            ) else {
                                return;
                            };
                            let r = strategy.tile_rect(idx, vp_w.get());
                            let (w, h) = (r.width.max(40.0), r.height.max(40.0));
                            let delegate = delegate.clone();
                            let (row, col) = strategy.tile_row_col(idx, vp_w.get());
                            let preview = (with_item)(idx, &|item| {
                                let tc = TileContext {
                                    index: idx,
                                    row,
                                    col,
                                    item,
                                    is_selected: false,
                                    is_focused: false,
                                };
                                Box::new(crate::drag_preview::DragPreview::new(w, h, delegate(&tc)))
                                    as Box<dyn Widget>
                            });
                            if let Some(preview) = preview {
                                ctx.start_drag_with_preview(anchor, payload, preview);
                            } else {
                                ctx.start_drag(anchor, payload);
                            }
                        }
                    },
                ));
            }
            // AT / automation `Action::Click`. `TileA11y` advertises it,
            // but every pointer handler above is `on_pointer_event` /
            // `on_tap` — and the dispatcher never synthesizes a tap from
            // an access action, so a tile is otherwise undriveable by
            // assistive tech. AccessKit defines `Click` as "the
            // equivalent of a single click or tap", and the Windows /
            // macOS adapters also map AT *select-this-item* on a
            // selectable node (this one calls `set_selected`) to `Click`
            // — so select, and activate only when a single click would.
            {
                let sel = self.selection.clone();
                let voice = self.count_voice.clone();
                let focused_set = self.focused_index.clone();
                let activate = self.on_tile_activate.clone();
                let activate_on = self.activate_on;
                let idx = i;
                // ScrollIntoView rides along: it is the one scroll action all
                // three AccessKit adapters consume (UIA `IScrollItemProvider`,
                // AppKit `accessibilityScrollToVisible`, AT-SPI `ScrollTo`),
                // and a tile that has scrolled out of the realized window has
                // no other way back for assistive tech.
                let strategy = self.strategy.clone();
                let scroll_y = self.scroll_y.clone();
                let viewport_h = self.viewport_height.clone();
                let viewport_w = self.viewport_width.clone();
                let detail = self.detail.clone();
                extra = extra.on_access_action(move |action, ctx| {
                    // Disclosure for assistive technology, which has no
                    // double click: the tile advertises the one that applies.
                    if let Some(d) = detail.as_ref() {
                        match action {
                            teksilo_core::accesskit::Action::Expand => {
                                d.expand(idx);
                                return EventResponse::Handled;
                            }
                            teksilo_core::accesskit::Action::Collapse => {
                                if d.expanded.get() == Some(idx) {
                                    d.expanded.set(None);
                                }
                                return EventResponse::Handled;
                            }
                            _ => {}
                        }
                    }
                    if action == teksilo_core::accesskit::Action::ScrollIntoView {
                        let delta = strategy.scroll_delta_to_reveal(
                            idx,
                            scroll_y.get(),
                            viewport_h.get(),
                            viewport_w.get(),
                            super::layout::ScrollAnchor::Auto,
                        );
                        if delta.abs() > 0.01 {
                            // The strategy's delta is already bounded by the
                            // content, and the pane clamps `scroll_y` on the
                            // next layout, so a floor at zero is enough here.
                            scroll_y.set((scroll_y.get() + delta).max(0.0));
                        }
                        return EventResponse::Handled;
                    }
                    if action != teksilo_core::accesskit::Action::Click {
                        return EventResponse::Ignored;
                    }
                    focused_set.set(Some(idx));
                    if let Some(sel) = sel.as_ref() {
                        match voice.as_ref() {
                            Some(voice) => voice.around(ctx, |_| sel.select(idx)),
                            None => sel.select(idx),
                        }
                    }
                    if activate_on == crate::data_views::ActivateOn::SingleClick
                        && let Some(cb) = activate.as_ref()
                    {
                        cb(idx, crate::data_views::Activation::Assistive, ctx);
                    }
                    EventResponse::Handled
                });
            }

            // The non-drag alternative to the tile drag: the four Move
            // commands as AccessKit custom actions plus a context menu carrying
            // the same rows, both calling the grid's own commit closure. See
            // `common::ordered_move`.
            //
            // The Move rows are a contribution, a slot of their own beside the
            // factory slot an application's `tile_context_menu` fills (it
            // rides in `extra`), so both survive: the application's tile menu
            // ends with a Move submenu, and with none the rows open alone.
            if let Some(ref perform) = self.reorder_perform {
                let count = (self.len_fn)();
                let perform = perform.clone();
                let idx = i;
                crate::common::ordered_move::RowCommands {
                    perform: Rc::new(move |mv: crate::common::ordered_move::OrderedMove, ctx| {
                        if let Some(dest) = mv.destination(idx, count) {
                            perform(idx, dest, ctx);
                        }
                    }),
                    from: i,
                    count,
                    axis: crate::common::ordered_move::MoveAxis::Horizontal,
                    extra: Vec::new(),
                }
                .install(ctx, tile_id);
            }
            ctx.apply_handlers(tile_id, extra);

            // The reorder drag goes on a wrapper that STRICTLY encloses this
            // tile, never on the tile itself: a drag on the node that captures
            // the press is driven by the capture dispatch, which runs before
            // the arbitration advances, so it latches at `drag_slop` and
            // decides the sequence before the grid's own `PanClaim` can win at
            // `pan_slop`. Enclosing it is also the only shape the tree arms
            // `DragActivation` for — `Immediate` for a mouse, `AfterLongPress`
            // for a finger. The absorber guarantees the tile a gesture arena so
            // something *inside* the wrapper takes the press; a tile whose
            // application wired no activation and no context menu would
            // otherwise have none, and the enrolment walk would never start.
            //
            // The absorber is applied **unconditionally**, unlike the row-level
            // sites in the four other views: the grid's body pane carries one
            // too, so a tile without an arena of its own is not merely
            // arena-less — the pane above it is the captor, and a release
            // dispatched to the captor and bubbled target→root never reaches a
            // tile *below* it. That is not a drag concern at all: it cost a
            // plain selectable grid both its finger tap and, on a mouse, the
            // release that collapses a multi-selection.
            ctx.apply_handlers(tile_id, crate::data_views::press_absorber());
            let mut tile_root = tile_id;
            if let Some(drag) = tile_drag {
                tile_root = ctx.add(crate::data_views::DragSurface::new(tile_id));
                ctx.apply_handlers(tile_root, drag);
            }

            self.tile_entries.push((i, tile_id));
            self.tile_roots.push((i, tile_root));
        }
        ctx.end_view_focus();

        // Realize the visible section headers.
        self.header_entries.clear();
        if let Some(factory) = &self.header_factory {
            let headers = self.strategy.headers_in_range(
                self.scroll_y.get(),
                self.viewport_height.get(),
                self.viewport_width.get(),
            );
            for (section, _rect) in headers {
                let body = factory(section);
                let inner = ctx.add_boxed(body);
                let title = self
                    .header_title
                    .as_ref()
                    .map(|f| f(section))
                    .unwrap_or_default();
                let hid = ctx.add(super::a11y::SectionHeaderA11y::new(inner, title));
                self.header_entries.push((section, hid));
            }
        }

        *self.tile_map.borrow_mut() = self.tile_entries.clone();
        let mut ids: Vec<WidgetId> = self.tile_roots.iter().map(|(_, id)| *id).collect();
        ids.extend(self.header_entries.iter().map(|(_, id)| *id));
        ids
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
        // Debug-only re-entrancy guard for the Relayout-bound signal writes
        // below (`scroll_y`'s anchor correction, `version`, `total_refresh`
        // — see the comments at each call site). Their safety rests on an
        // invariant this function cannot observe directly: `WidgetTree`
        // flushes every pending relayout-dirty mark exactly ONCE per
        // `layout()` / `layout_with_ops()` call, *before* the recursive
        // `place_children` walk begins — so a `Signal::set` here only
        // marks a consumer dirty for the NEXT pass, never triggers a
        // synchronous nested layout within this one. If that ever stopped
        // holding, this pane would be re-entered before this call
        // returns, and the flag below turns that into a diagnostic panic
        // instead of a silent infinite bounce or a stack overflow.
        //
        // This only catches a *synchronous* re-entry on this exact pane
        // instance — there's no pass/frame id on `LayoutContext` for
        // `place_children` to compare against, so a same-frame-but-not-
        // nested double call (were the walk order ever restructured to
        // revisit a dirtied subtree before returning to the caller) would
        // slip past it. `Signal::try_set`'s own debug-only
        // `NotifyDepthGuard` remains the general backstop for a runaway
        // observer feedback loop through these signals.
        debug_assert!(
            !self.in_place_children.get(),
            "GridBodyPane::place_children was re-entered — the single- \
             flush-per-pass invariant its scroll-anchor/total-refresh \
             signal writes rely on no longer holds"
        );
        self.in_place_children.set(true);

        // The allocated height is the authoritative viewport: `build` sizes its
        // realization window from this, and a stale value there costs a
        // permanent rebuild loop (`common::viewport`).
        crate::common::viewport::record_viewport_height(&self.viewport_height, bounds.height);

        // Publish our absolute origin so GridView's keyboard handler can build
        // the focused tile's window rect for the outer-scroll chase.
        self.viewport_origin
            .set(Some(teksilo_canvas::Point::new(bounds.x, bounds.y)));

        self.strategy.set_rtl(ctx.is_rtl());
        let scroll_y = self.scroll_y.get();
        self.laid_out_scroll_y.set(Some(scroll_y));
        let vp_w = bounds.width;
        let measures = self.strategy.measures_tiles();

        // Lookups: tile id → model index, header id → section.
        // Keyed on the layout child — the `DragSurface` when a tile is a drag
        // source, the tile itself otherwise. A surface forwards the tile's
        // measurement and places it at its own bounds, so both passes below
        // read and write exactly what they did before the wrapper existed.
        let tile_of: std::collections::HashMap<WidgetId, usize> = self
            .tile_roots
            .iter()
            .map(|(idx, id)| (*id, *idx))
            .collect();
        let header_of: std::collections::HashMap<WidgetId, usize> = self
            .header_entries
            .iter()
            .map(|(s, id)| (*id, *s))
            .collect();

        // Pass A — measure realized tiles (variable-height strategies only).
        let pre_total = if measures {
            self.strategy.total_content_height((self.len_fn)(), vp_w)
        } else {
            0.0
        };
        let mut measured: Vec<(usize, f32)> = Vec::new();
        if measures {
            measured.reserve(self.tile_entries.len());
            for child in children.iter() {
                if let Some(&model_index) = tile_of.get(&child.id) {
                    let r = self.strategy.tile_rect(model_index, vp_w);
                    let h = ctx
                        .child_size(child.id, SizeProposal::with_width(r.width))
                        .map(|s| s.height)
                        .unwrap_or(r.height);
                    measured.push((model_index, h));
                }
            }
        }

        // Feed measurements back; the strategy updates its height cache and
        // returns the scroll-anchor correction.
        let anchor_delta = if measures {
            self.strategy.observe_measured(&measured, scroll_y, vp_w)
        } else {
            0.0
        };
        // O(1) per-tile height lookup for Pass B (place_children runs every
        // scroll frame — a linear scan here would be O(tiles²)).
        let measured_h: std::collections::HashMap<usize, f32> = measured.into_iter().collect();

        // Pass B — place tiles and headers using the (possibly updated) rects.
        for child in children.iter_mut() {
            if let Some(&model_index) = tile_of.get(&child.id) {
                let r = self.strategy.tile_rect(model_index, vp_w);
                let h = if measures {
                    measured_h.get(&model_index).copied().unwrap_or(r.height)
                } else {
                    r.height
                };
                child.origin = Point::new(bounds.x + r.x, bounds.y + r.y - scroll_y);
                child.size = Size::new(r.width, h);
            } else if let Some(&section) = header_of.get(&child.id) {
                if let Some(r) = self.strategy.header_rect(section, vp_w) {
                    child.origin = Point::new(bounds.x + r.x, bounds.y + r.y - scroll_y);
                    child.size = Size::new(r.width, r.height);
                }
            }
        }

        // Apply scroll-anchor correction — see the invariant documented
        // on the re-entrancy guard at the top of this function.
        if anchor_delta.abs() > 0.01 {
            let new_scroll = (self.scroll_y.get() + anchor_delta).max(0.0);
            self.scroll_y.set(new_scroll);
        }

        // Realization re-check: corrected offsets may reveal viewport
        // tiles the estimated offsets never realized (tiles measured
        // shorter than the estimate previously left a gap at the bottom
        // until the next scroll). Request a pane rebuild for next
        // frame; the strategies' sub-pixel measurement epsilon
        // guarantees convergence. A detail band measured shorter than its
        // estimate leaves the same gap.
        if measures || self.detail.is_some() {
            let len = (self.len_fn)();
            let vr = self.strategy.visible_range(
                self.scroll_y.get(),
                self.viewport_height.get(),
                vp_w,
                len,
            );
            if vr.start < self.prev_built_start.get() || vr.end > self.prev_built_end.get() {
                self.prev_built_start.set(vr.start);
                self.prev_built_end.set(vr.end);
                self.version.set(self.version.get() + 1);
            }

            // Total-refresh poke: the root computed `max_scroll_y` /
            // thumb ratio BEFORE this measure pass. Re-place it next
            // frame when the total changed — otherwise content past the
            // estimated total stays unreachable until the next scroll.
            // (The band is measured by the root, before its total.)
            let post_total = self.strategy.total_content_height(len, vp_w);
            if measures && (post_total - pre_total).abs() > 0.01 {
                self.total_refresh.set(self.total_refresh.get() + 1);
            }
        }

        self.in_place_children.set(false);
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        // A non-hidden generic group between the `Role::Grid` container and
        // the `Role::GridCell` tiles keeps the AT path well-formed.
        builder.set_role(teksilo_core::accesskit::Role::Group);
    }

    /// The tiles, with the detail band read after its own row.
    ///
    /// The band is the grid root's child, so the pane's rebuilds leave it
    /// alone, and a screen reader met it after every realized tile: a reader
    /// walking the grid heard the rows under the open one before the band
    /// that opened above them. Here it goes before the first realized tile
    /// under the open row; with none realized above or below it, first or
    /// last. Closed, it is hidden, and where it sits does not matter.
    fn accessibility_children(&self) -> Option<Vec<WidgetId>> {
        let detail = self.detail.as_ref()?;
        let band = detail.band_id.get()?;
        let width = self.viewport_width.get();
        let open_row = detail
            .open((self.len_fn)())
            .map(|index| self.strategy.tile_rect(index, width).y);
        let mut ids = Vec::with_capacity(self.tile_roots.len() + self.header_entries.len() + 1);
        let mut placed = false;
        for &(index, id) in &self.tile_roots {
            if !placed
                && open_row.is_some_and(|row| self.strategy.tile_rect(index, width).y > row + 0.01)
            {
                ids.push(band);
                placed = true;
            }
            ids.push(id);
        }
        if !placed {
            ids.push(band);
        }
        ids.extend(self.header_entries.iter().map(|(_, id)| *id));
        Some(ids)
    }

    fn children(&self) -> Vec<WidgetId> {
        let mut ids: Vec<WidgetId> = self.tile_roots.iter().map(|(_, id)| *id).collect();
        ids.extend(self.header_entries.iter().map(|(_, id)| *id));
        ids
    }

    fn clips_children(&self) -> bool {
        true
    }
}
