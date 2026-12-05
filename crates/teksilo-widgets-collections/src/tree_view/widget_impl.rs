// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The [`Widget`] trait implementation for [`TreeView`]: build,
//! layout, placement, paint, and accessibility.

use super::*;

use crate::common::{list_nav, tree_expand};

impl<T: 'static> TreeView<T> {
    /// The realized row the keyboard is on: the navigation cursor when there
    /// is one, else the first selected row.
    ///
    /// `None` when that row is outside the virtualization window, which is the
    /// honest answer: there is no widget for it, so there is no node to point
    /// at and nothing on screen for a menu or an announcement to be about.
    ///
    /// The index is the **flat** (visible) row index, the same coordinate
    /// `focused_index` and `row_map` are keyed on, so a collapsed branch's
    /// descendants simply are not in it.
    fn current_row_widget(&self) -> Option<WidgetId> {
        let index = self
            .focused_index
            .get()
            .or_else(|| self.row_selection.as_ref().and_then(|s| s.first_selected()))?;
        let map = self.row_map.borrow();
        map.iter().find(|(i, _)| *i == index).map(|(_, id)| *id)
    }

    /// In a single selection, keep the keyboard cursor seated on the selected
    /// row, whoever moved the selection — see `ListView`'s method of the same
    /// name for why the two must not part.
    ///
    /// Seated rather than cleared, as `ListView` does, because a tree needs
    /// the cursor's identity anchor: it is what the source version effect
    /// resolves after a structural change, and what carries an index
    /// selection along with its row there (see that effect). Seated once at
    /// build as well, so a selection made before the view existed has an
    /// anchor from the start.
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
        seat_the_cursor_on_the_selection(
            &selection,
            &self.source,
            &self.focused_index,
            &self.focused_anchor,
        );
        let source = self.source.clone();
        let focused_index = self.focused_index.clone();
        let focused_anchor = self.focused_anchor.clone();
        let observed = selection.clone();
        let handle = observed.observe_for_rebuild(move || {
            seat_the_cursor_on_the_selection(&selection, &source, &focused_index, &focused_anchor);
        });
        ctx.own_handle(handle);
    }

    /// What the keyboard does to show the row it moved the cursor to: scroll
    /// the tree's own viewport the least that shows flat row `index`, then
    /// chase the row into any enclosing scroll area. Shared by the navigation
    /// keys, find-as-you-type, the reorder chords and an assistive `Focus` on
    /// a row, so a row reached any of these ways ends up in the same place.
    fn row_reveal(&self) -> Rc<dyn Fn(usize, &mut teksilo_core::widget::EventContext)> {
        let metrics = self.metrics.clone();
        let scroll_y = self.scroll_y.clone();
        let viewport_height = self.viewport_height.clone();
        let max_scroll_y = self.max_scroll_y.clone();
        let viewport_bounds = self.viewport_bounds.clone();
        Rc::new(move |index, ctx| {
            let scroll = scroll_y.get();
            let new_scroll = metrics.borrow_mut().scroll_for_ensure_visible(
                index,
                scroll,
                viewport_height.get(),
                max_scroll_y.get(),
            );
            if (new_scroll - scroll).abs() > f32::EPSILON {
                scroll_y.set(new_scroll);
            }
            crate::common::row_metrics::chase_row_into_outer_view(
                ctx,
                &metrics,
                viewport_bounds.get(),
                index,
                new_scroll,
            );
        })
    }

    /// Scroll the row the keyboard is on into view when this tree takes focus.
    ///
    /// Only the rows near the viewport are realized, so on a tree taller than
    /// the window the current row frequently has no widget. Everything that
    /// speaks for it then has nothing to speak about: no node carries
    /// `selected`, [`Self::current_row_widget`] resolves to `None` so no active
    /// descendant is nominated, and a screen reader taking focus here is told
    /// nothing at all. Worse, the first arrow press steps *past* that row,
    /// because the cursor was somewhere the user was never shown.
    ///
    /// `ensure_index_visible` rather than `scroll_to_index`: a row already on
    /// screen must not jump under somebody who can see it.
    ///
    /// The handles are cloned into the handler rather than reaching through
    /// `self`, which the closure cannot borrow.
    fn reveal_current_row_on_focus(
        &self,
        ctx: &mut teksilo_core::build_context::BuildContext,
    ) -> impl FnMut(bool, &mut teksilo_core::widget::EventContext) + 'static {
        let metrics = self.metrics.clone();
        let scroll_y = self.scroll_y.clone();
        let viewport_height = self.viewport_height.clone();
        let max_scroll_y = self.max_scroll_y.clone();
        let focused_index = self.focused_index.clone();
        let selection = self.row_selection.clone();

        // The root's own `on_focus`, which knows how focus came. Not for a
        // pointer: a click focuses the root before the pressed row becomes
        // the cursor, so revealing the old cursor would scroll away from the
        // row clicked, which is on screen already, and the release would land
        // on another row. Not for a restore after a rebuild either, which is
        // no arrival. The check on the focused id keeps out a focus bubbling
        // here from a descendant with no `on_focus` of its own.
        let root = ctx.self_id();
        //
        // Nor for focus given back as a menu, popover or dialog closes, or as
        // a field inside a row lets go. That return is a programmatic focus,
        // as an application's own `request_focus` is, and the tree marks the
        // two alike; what tells them apart here is that the row has not
        // changed since focus left the root. The user is put back where they
        // were, and an application that wants a row shown sets the cursor on
        // it before focusing.
        let row_at_blur = self.row_at_blur.clone();
        move |gained, ctx| {
            let current = focused_index.get().or_else(|| {
                selection
                    .as_ref()
                    .and_then(|s| s.selected_indices().first().copied())
            });
            if !gained {
                row_at_blur.set(Some(current));
                return;
            }
            if ctx.focused() != Some(root) {
                return;
            }
            let given_back = row_at_blur.take() == Some(current);
            match ctx.focus_origin() {
                Some(
                    teksilo_core::focus::FocusOrigin::Pointer(_)
                    | teksilo_core::focus::FocusOrigin::Restored,
                ) => return,
                Some(teksilo_core::focus::FocusOrigin::Programmatic) if given_back => return,
                _ => {}
            }
            let Some(index) = current else {
                return;
            };
            let scroll = scroll_y.get();
            let target = metrics.borrow_mut().scroll_for_ensure_visible(
                index,
                scroll,
                viewport_height.get(),
                max_scroll_y.get(),
            );
            if (target - scroll).abs() > f32::EPSILON {
                scroll_y.set(target);
            }
        }
    }
}

/// In a single selection, put the keyboard cursor on the selected row, with
/// the identity anchor that lets it follow that row through a structural
/// change.
///
/// A selection with no row this view shows — emptied, or keyed on a node
/// inside a collapsed branch — leaves the cursor alone: there is no row to
/// put it on.
fn seat_the_cursor_on_the_selection<T: 'static>(
    selection: &crate::data_views::RowSelection,
    source: &crate::tree_source::TreeSource<T>,
    focused_index: &Signal<Option<usize>>,
    focused_anchor: &RefCell<Option<crate::data_views::RowAnchor>>,
) {
    let Some(&selected) = selection.selected_indices().first() else {
        return;
    };
    if focused_index.get() != Some(selected) {
        focused_index.set(Some(selected));
        *focused_anchor.borrow_mut() = Some(source.anchor(selected));
    }
}

impl<T: 'static> Widget for TreeView<T> {
    fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
        let self_id = ctx.self_id();
        ctx.enabled_when(self_id, self.enabled.clone());

        // The root builds exactly two children — the body pane and the
        // scrollbar — and neither depends on the source, the selection or the
        // scroll offset. So it declares no `Rebuild`-level binding at all:
        // row realization is the pane's job (see `body_pane`'s module docs for
        // why that separation is load-bearing), and what the root still owns
        // resolves at `Relayout` / `RepaintOnly`.

        // Scrollbar totals + the content-width decision live in the root's
        // `place_children`; a source change or a pane measurement that moves
        // the content total re-places the root through this.
        self.layout_refresh.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::Relayout,
        );
        // A handle's reveal is applied by the body pane, which binds the same
        // request; the root binds it too so the pass also refreshes the
        // scroll range the pane clamps against.
        self.reveal.bind(ctx);
        // Container focus ring: painted only while nothing is selected, so a
        // selection change has to reach the root's paint — without rebuilding
        // it and taking the scrollbar down with it.
        self.paint_refresh.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::RepaintOnly,
        );

        // The keyboard cursor names the active descendant (`accessibility`),
        // so any write of it — the keys, a click, a handle's `set_cursor` —
        // re-walks the AT tree. A cursor-only move (the accelerator with an
        // arrow in a multiple selection) changes nothing else the walk would
        // notice. Neither a rebuild nor a relayout: no row is drawn from it.
        self.focused_index.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::AccessibilityOnly,
        );

        // Bind scroll_y at Relayout so place_children runs on every scroll
        // position change (re-clamps and refreshes the thumb) without a
        // rebuild. The pane holds the matching binding for its rows.
        self.scroll_y.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::Relayout,
        );

        // Register the animated signal for smooth scrolling on the ROOT and
        // only the root: the scheduler keys an animation to the widget that
        // registered its signal last and cancels it when that widget rebuilds,
        // so registering from the pane too would make every buffer-exit
        // rebuild abort an in-flight fling.
        ctx.register_animated_signal(&self.scroll_y);

        // Bind drop_feedback at RepaintOnly so `set(...)` calls from
        // on_drag_hover / on_drag_leave dirty the TreeView's paint cache
        // without triggering a rebuild.
        self.drop_feedback.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::RepaintOnly,
        );

        // Focus signals for the container ring. `begin_view_focus` keys the
        // scope signal on this root id directly (independent of the arena
        // focusable flag, not yet wired here): a plain `view_focus_active()`
        // would find no focusable ancestor and fall back to the constant-`true`
        // "outside any scope" signal — lighting the ring whenever ANY other
        // widget takes keyboard focus. Pop straight back; the real row scope
        // below resolves the same cached signal. `focus_visible` is the
        // keyboard/pointer modality. Bound `RepaintOnly` so focus-in/out
        // redraws the ring. (Selection-emptiness changes arrive on
        // `paint_refresh`, so paint re-reads the selection without extra
        // binding.)
        self.view_focused = ctx.begin_view_focus();
        ctx.end_view_focus();
        self.focus_visible = ctx.focus_visible();
        self.follow_the_selection_in_single_mode(ctx);
        let reveal_on_focus = self.reveal_current_row_on_focus(ctx);
        self.view_focused.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::RepaintOnly,
        );
        self.focus_visible.bind_to(
            ctx.self_id(),
            ctx.binding_registry(),
            BindingLevel::RepaintOnly,
        );

        // --- Observe source version (covers both data mutations and expand/collapse) ---
        // One observer, root-owned, doing the bookkeeping the pane can't
        // (metrics divergence, selection prune, keyboard cursor) and then
        // fanning out: rebuild the pane (row content changed) and re-place the
        // root (the content total, hence the thumb, changed).
        let source_version = self.source.version_signal();
        let pane_version_for_data = self.pane_version.clone();
        let layout_refresh_for_data = self.layout_refresh.clone();
        let data_ver = Rc::new(Cell::new(0_u64));
        ctx.effect(&source_version, {
            let dv = data_ver.clone();
            let ver = pane_version_for_data.clone();
            let layout = layout_refresh_for_data.clone();
            let metrics = self.metrics.clone();
            let source = self.source.clone();
            let row_sel = self.row_selection.clone();
            let focused = self.focused_index.clone();
            let focused_anchor = self.focused_anchor.clone();
            move |_| {
                // Read before anything below moves either of them: in a single
                // selection, was the cursor on the selected row?
                let single_selection = row_sel
                    .as_ref()
                    .filter(|rs| rs.mode() == teksilo_data::SelectionMode::Single);
                let was_on_selection = single_selection
                    .is_some_and(|rs| focused.get().is_some_and(|i| rs.is_selected(i)));
                // Source version observers fire synchronously per reflatten, so
                // `first_changed_index()` describes exactly this change:
                // heights of flat rows before it (e.g. above an
                // expand/collapse point) stay valid.
                metrics
                    .borrow_mut()
                    .apply_divergence(source.first_changed_index(), source.visible_count());
                // Drop any keyed selection whose node was deleted (no-op for
                // the index model). A collapse does not delete, so a collapsed
                // node's selection survives.
                if let Some(ref rs) = row_sel {
                    rs.prune();
                    // Index-based selection has no identity to track by, so
                    // it cannot follow a moved row — but it must not keep
                    // pointing past the shrunk end either.
                    rs.prune_out_of_range(source.visible_count());
                }
                // The keyboard cursor: a version bump carries no `DataChange`
                // delta to shift it by (it covers expand/collapse too, which
                // has none), so it is tracked by identity instead. The anchor
                // captured the last time `focused_index` moved is resolved
                // against the now-current source and the cursor rewritten to
                // wherever that row landed, or dropped if the row is gone —
                // the same dance `reconcile_editing_row` runs for
                // `TableView`'s `editing_cell`.
                // Snapshot-then-drop the borrow before the `None` arm below
                // takes it mutably — an `if let focused_anchor.borrow()...`
                // scrutinee keeps the immutable `Ref` alive for the whole
                // block (temporary lifetime extension), which would panic
                // on that `borrow_mut()`.
                let anchor_snapshot = focused_anchor.borrow().clone();
                if let Some(anchor) = anchor_snapshot {
                    match anchor.index() {
                        Some(idx) => {
                            if focused.get() != Some(idx) {
                                focused.set(Some(idx));
                            }
                        }
                        None => {
                            focused.set(None);
                            *focused_anchor.borrow_mut() = None;
                        }
                    }
                }
                // In a single selection the selection follows its row too.
                // The cursor has just followed the row by identity. A keyed
                // selection did the same on its own; an index selection has
                // no identity and kept its position, now some other row. So a
                // cursor that was on the selection and is off it now takes
                // the selection with it — the row the user was on stays the
                // row selected, as it would in a `ListView`, whose index
                // selection shifts with an insert. A row that is gone leaves
                // the selection where it is, and the cursor is seated there.
                if let Some(rs) = single_selection {
                    if was_on_selection
                        && let Some(index) = focused.get()
                        && !rs.is_selected(index)
                    {
                        rs.select(index);
                    }
                    seat_the_cursor_on_the_selection(rs, &source, &focused, &focused_anchor);
                }

                let next = dv.get() + 1;
                dv.set(next);
                ver.set(next);
                layout.set(next);
            }
        });

        // --- Observe selection changes ---
        // The pane runs its own selection observer for the delegate's
        // `selected` argument; the root only needs its container focus ring
        // repainted, since that ring is suppressed once anything is selected.
        if let Some(ref rs) = self.row_selection {
            let paint_refresh_for_sel = self.paint_refresh.clone();
            let sel_ver = Rc::new(Cell::new(0_u64));
            let handle = rs.observe_for_rebuild(move || {
                let next = sel_ver.get() + 1;
                sel_ver.set(next);
                paint_refresh_for_sel.set(next);
            });
            ctx.own_handle(handle);
        }

        // Scroll-buffer exit is deliberately NOT observed here. It rebuilds
        // the body pane and nothing else — the root's own children are
        // unaffected by which rows are realized, and a root rebuild during a
        // scrollbar thumb drag is exactly the one the framework defers.

        // --- Scroll event handler + DnD ---
        // The wheel arithmetic, the pan and the claim that puts this node on a
        // finger's claimant chain all come from `common::scrollable`. A wheel
        // still takes the path it always did — `handle_scroll_event` branches
        // on the scroll *source*, not the phase.
        let mut handlers = HandlerSet::new()
            .on_focus(reveal_on_focus)
            .clips_children(true)
            .focusable(true);
        {
            let behavior = crate::common::scrollable::ScrollableBehavior::new(
                crate::common::scrollable::ScrollableAxes::vertical(
                    self.scroll_y.clone(),
                    self.max_scroll_y.clone(),
                ),
            )
            .with_scroller(self.scroller.clone())
            // Vertical only: this view owns no horizontal offset, so a
            // horizontal pan is declined and chains outward.
            .axes(PanAxes::Y)
            .overscroll(self.overscroll_behavior)
            .smooth(self.smooth_scrolling)
            .smooth_duration(self.smooth_scroll_duration)
            .line_height(self.item_height)
            .reduced_motion(ctx.prefers_reduced_motion())
            .physics(ctx.theme().input.scroll_physics);
            handlers = behavior.install(handlers);
        }

        // --- The non-drag reorder, all four routes at once ---
        //
        // The row drag can do two things here: move a row among its siblings
        // (`OrderedMove`) and reparent it (`TreeMove`, the drag's
        // `DropPosition::Into`). Both are committed through the source's own
        // `accept_drop`, and both closures are shared by the chord below, the
        // row's context menu and the row's AccessKit custom actions — see
        // `common::ordered_move`.
        let (reorder_perform, reparent_perform) = if self.reorderable {
            let follow = {
                let sel = self.row_selection.clone();
                let fi = self.focused_index.clone();
                let fi_anchor = self.focused_anchor.clone();
                let source = self.source.clone();
                let reveal = self.row_reveal();
                Rc::new(
                    move |new_flat: usize, ctx: &mut teksilo_core::widget::EventContext| {
                        fi.set(Some(new_flat));
                        *fi_anchor.borrow_mut() = Some(source.anchor(new_flat));
                        if let Some(ref sel) = sel {
                            sel.select(new_flat);
                        }
                        reveal(new_flat, ctx);
                    },
                )
            };
            // The row's name for the utterance, from the same resolver
            // find-as-you-type uses. `None` where the application gave none.
            let name_of: Rc<dyn Fn(usize) -> Option<String>> = {
                let source = self.source.clone();
                let label = self.type_ahead_label.clone();
                Rc::new(move |index: usize| {
                    let label = label.as_ref()?;
                    source.with_row_str(index, &|item| label(item))
                })
            };
            let sibling = {
                let source = self.source.clone();
                let follow = follow.clone();
                let name_of = name_of.clone();
                Rc::new(
                    move |mv: crate::common::ordered_move::OrderedMove,
                          flat: usize,
                          ctx: &mut teksilo_core::widget::EventContext| {
                        let name = (name_of)(flat);
                        let Some(new_flat) = source.sibling_move(flat, mv) else {
                            return;
                        };
                        follow(new_flat, ctx);
                        let (pos, size) = source.sibling_position(new_flat);
                        ctx.announce(crate::common::ordered_move::move_announcement(
                            name.as_deref(),
                            pos.saturating_sub(1),
                            size,
                        ));
                    },
                ) as crate::common::ordered_move::MoveRow
            };
            let reparent = {
                let source = self.source.clone();
                let follow = follow.clone();
                Rc::new(
                    move |mv: crate::common::ordered_move::TreeMove,
                          flat: usize,
                          ctx: &mut teksilo_core::widget::EventContext| {
                        let name = (name_of)(flat);
                        let Some(new_flat) = source.reparent(flat, mv) else {
                            return;
                        };
                        follow(new_flat, ctx);
                        // `set_level` is 1-based, and so is what an adapter
                        // announces, so the depth becomes a level here.
                        let level = source.meta(new_flat).map_or(1, |m| m.depth + 1);
                        ctx.announce(crate::common::ordered_move::reparent_announcement(
                            name.as_deref(),
                            level,
                        ));
                    },
                ) as crate::common::ordered_move::TreeReparentRow
            };
            (Some(sibling), Some(reparent))
        } else {
            (None, None)
        };

        // --- Select all visible rows, through the rebindable
        // `edit.select_all` (Multi only) ---
        {
            let source = self.source.clone();
            let sel = self.row_selection.clone();
            crate::common::standard_edit::register_standard_edit_action(
                ctx,
                teksilo_core::shortcut::StandardEdit::SelectAll,
                move |_ctx| {
                    let visible_count = source.visible_count();
                    match sel {
                        Some(ref sel)
                            if visible_count > 0
                                && sel.mode() == teksilo_data::SelectionMode::Multi =>
                        {
                            sel.select_all(visible_count);
                            true
                        }
                        _ => false,
                    }
                },
            );
        }

        // --- Keyboard navigation + expand/collapse + Alt+Arrow reorder ---
        {
            let source = self.source.clone();
            let sel_for_key = self.row_selection.clone();
            let activate_key = self.on_activate.clone();
            let fi = self.focused_index.clone();
            let fi_anchor = self.focused_anchor.clone();
            let reorder_key = reorder_perform.clone();
            let reparent_key = reparent_perform.clone();
            let metrics_for_nav = self.metrics.clone();
            let vh_for_nav = self.viewport_height.clone();
            let reveal_for_nav = self.row_reveal();
            let ta_state = self.type_ahead.clone();
            // Visible index → realized row id, so `Space` can ask the row
            // whether it publishes a keyboard toggle.
            let row_map_for_key = self.row_map.clone();
            let ta_label = self.type_ahead_label.clone();
            let ta_timeout = self.type_ahead_timeout;

            handlers = handlers.on_key(move |event, ctx| {
                if let teksilo_core::event::WidgetEvent::KeyDown { key, modifiers, .. } = event {
                    use teksilo_core::event::Key;
                    let visible_count = source.visible_count();
                    if visible_count == 0 {
                        return teksilo_core::event::EventResponse::Ignored;
                    }

                    // The keyboard cursor: `focused_index` once the user has
                    // navigated or clicked, else the current selection (a tree
                    // can be handed a selected row before it is ever focused).
                    // `None` = "no cursor yet", which is NOT "cursor on row 0" —
                    // see the arrow keys below.
                    let cursor = fi
                        .get()
                        .or_else(|| {
                            sel_for_key
                                .as_ref()
                                .and_then(|s| s.selected_indices().first().copied())
                        })
                        .map(|i| i.min(visible_count - 1));
                    // Anchor for the keys that compute *from* a row (expand /
                    // collapse / paging / activation) rather than step in a
                    // direction.
                    let current = cursor.unwrap_or(0);

                    // Move the keyboard cursor AND refresh the `RowAnchor` it
                    // resolves through on the next structural change — every
                    // site below that moves `fi` must go through this, or the
                    // cursor silently stops following its row (see the
                    // `source_version` effect in `build`).
                    let set_focus = |idx: usize| {
                        fi.set(Some(idx));
                        *fi_anchor.borrow_mut() = Some(source.anchor(idx));
                    };

                    // Deselect all — GTK's Ctrl+Shift+A, which no other
                    // toolkit spends on anything else (Multi only). Select all
                    // is the `edit.select_all` action registered below, so a
                    // plain Ctrl+A only gets here when it is not bound to it.
                    if modifiers.command() && matches!(key, Key::A) {
                        if modifiers.shift()
                            && let Some(ref sel) = sel_for_key
                            && sel.mode() == teksilo_data::SelectionMode::Multi
                        {
                            sel.clear();
                            return teksilo_core::event::EventResponse::Handled;
                        }
                        return teksilo_core::event::EventResponse::Ignored;
                    }

                    // The three recursive / one-level expand chords, read
                    // *before* type-ahead: `Key::to_char` answers for `*`, `+`
                    // and `-`, so a view that searched first would swallow them
                    // and hunt for a row named "*".
                    if let Some(chord) = list_nav::tree_chord(*key, *modifiers) {
                        let handled = with_subtree_ops(&source, |ops| match chord {
                            list_nav::TreeChord::ExpandSubtree => {
                                tree_expand::expand_subtree(ops, current)
                            }
                            list_nav::TreeChord::CollapseSubtree => {
                                tree_expand::collapse_subtree(ops, current)
                            }
                            list_nav::TreeChord::ExpandOne => match source.meta(current) {
                                Some(m) if m.has_children && !m.is_expanded => {
                                    source.set_expanded_at(current, true);
                                    true
                                }
                                _ => false,
                            },
                            list_nav::TreeChord::CollapseOne => match source.meta(current) {
                                Some(m) if m.is_expanded => {
                                    source.set_expanded_at(current, false);
                                    true
                                }
                                _ => false,
                            },
                        });
                        return if handled {
                            teksilo_core::event::EventResponse::Handled
                        } else {
                            teksilo_core::event::EventResponse::Ignored
                        };
                    }

                    // Type-ahead: a printable char (no Ctrl/Alt/Super) jumps the
                    // selection to the next visible row whose label starts with
                    // the accumulated term. Opt-in via `type_ahead_label`.
                    if ta_label.is_some()
                        && !modifiers.ctrl()
                        && !modifiers.alt()
                        && !modifiers.super_key()
                        && let Some(c) = key.to_char()
                    {
                        let label = ta_label.as_ref().unwrap();
                        let source_ref = &source;
                        if let Some(idx) =
                            ta_state.search(c, current, visible_count, ta_timeout, |i| {
                                source_ref.with_row_str(i, &|item| label(item))
                            })
                        {
                            set_focus(idx);
                            if let Some(ref sel) = sel_for_key {
                                sel.select(idx);
                            }
                            reveal_for_nav(idx, ctx);
                            return teksilo_core::event::EventResponse::Handled;
                        }
                        return teksilo_core::event::EventResponse::Ignored;
                    }

                    // The keyboard route to the row drag. `Alt` plus the
                    // vertical arrows and the ends move the row among its
                    // siblings; the accelerator plus `]` / `[` — and, off macOS,
                    // `Alt` plus the horizontal arrows — indent and outdent,
                    // which is the same drag's reparenting drop. Decoding and
                    // commit are both `common::ordered_move`, shared with the
                    // row's context menu and its AccessKit custom actions.
                    if (modifiers.alt() || modifiers.command())
                        && let Some(ref sibling) = reorder_key
                        && let Some(ref reparent) = reparent_key
                    {
                        let flat_idx = sel_for_key
                            .as_ref()
                            .and_then(|s| s.selected_indices().first().copied())
                            .or(fi.get())
                            .unwrap_or(current);
                        if let Some(mv) = crate::common::ordered_move::OrderedMove::from_key(
                            *key,
                            *modifiers,
                            crate::common::ordered_move::MoveAxis::Vertical,
                            ctx.is_rtl(),
                        ) {
                            sibling(mv, flat_idx, ctx);
                            return teksilo_core::event::EventResponse::Handled;
                        }
                        if let Some(mv) = crate::common::ordered_move::TreeMove::from_key(
                            *key,
                            *modifiers,
                            ctx.is_rtl(),
                        ) {
                            reparent(mv, flat_idx, ctx);
                            return teksilo_core::event::EventResponse::Handled;
                        }
                        // Falls THROUGH rather than swallowing: on macOS `⌥→` /
                        // `⌥←` are the subtree expand pair
                        // (`list_nav::mac_alias`), and the reorder decoders
                        // deliberately decline them there. Returning `Ignored`
                        // here made those two dead in any reorderable tree.
                    }

                    // Move the cursor to `to`, selecting and revealing it the
                    // way every other focus-moving key does.
                    let move_to = |to: usize, ctx: &mut teksilo_core::widget::EventContext| {
                        set_focus(to);
                        if let Some(ref sel) = sel_for_key {
                            sel.select(to);
                        }
                        reveal_for_nav(to, ctx);
                    };

                    // Expand a closed node; on one already open, move into its
                    // first child. Both halves are required by the ARIA tree
                    // pattern, and Windows documents the same two-stage rule
                    // ("display the current selection, or select the first
                    // subfolder") — so descending takes two presses, which is
                    // what makes the first press safe on a large subtree.
                    let expand_or_descend = |ctx: &mut teksilo_core::widget::EventContext| {
                        let Some(meta) = source.meta(current) else {
                            return false;
                        };
                        if meta.has_children && !meta.is_expanded {
                            source.set_expanded_at(current, true);
                            return true;
                        }
                        match with_subtree_ops(&source, |ops| {
                            crate::common::tree_expand::first_child(ops, current)
                        }) {
                            Some(child) => {
                                move_to(child, ctx);
                                true
                            }
                            None => false,
                        }
                    };

                    // Collapse an open node; on a leaf or a closed one, ascend
                    // to the parent. Shared with the macOS ⌘↑ alias below,
                    // which means exactly this.
                    let collapse_or_ascend = |ctx: &mut teksilo_core::widget::EventContext| {
                        let Some(meta) = source.meta(current) else {
                            return false;
                        };
                        if meta.is_expanded {
                            source.set_expanded_at(current, false);
                            return true;
                        }
                        match source.parent_index(current) {
                            Some(parent) => {
                                move_to(parent, ctx);
                                true
                            }
                            None => false,
                        }
                    };

                    // The chevron points along the reading direction, so the
                    // two arrows swap under RTL — `TreeTableView` has read
                    // `is_rtl()` here since it shipped; this one did not, so a
                    // right-to-left tree collapsed on the wrong key.
                    //
                    // Only the unmodified arrows expand: with Shift held the
                    // key belongs to the range extension below, and with the
                    // accelerator to the cursor-only move. ⌘ is excluded too,
                    // or a macOS ⌘←/⌘→ — which the platform spends on history,
                    // never on an outline — would silently open and close rows.
                    if !modifiers.shift()
                        && !modifiers.ctrl()
                        && !modifiers.alt()
                        && !modifiers.super_key()
                    {
                        let rtl = ctx.is_rtl();
                        let expand_key = if rtl { Key::ArrowLeft } else { Key::ArrowRight };
                        let collapse_key = if rtl { Key::ArrowRight } else { Key::ArrowLeft };
                        if *key == expand_key && expand_or_descend(ctx) {
                            return teksilo_core::event::EventResponse::Handled;
                        }
                        if *key == collapse_key && collapse_or_ascend(ctx) {
                            return teksilo_core::event::EventResponse::Handled;
                        }
                    }

                    // macOS spends a few chords on a tree that the other
                    // desktops spend elsewhere, and all of them are dead here
                    // otherwise: ⌘↓ opens the row, ⌘↑ ascends to the parent
                    // (Finder's "enclosing folder", VS Code's `list.collapse`),
                    // and ⌥→/⌥← expand or collapse a whole subtree — AppKit's
                    // own `expandItem:expandChildren:`, documented as the
                    // Option-click twin. Off macOS this is `None` and free.
                    if let Some(alias) = list_nav::mac_alias(*key, *modifiers, ctx.is_rtl()) {
                        let handled = match alias {
                            list_nav::MacAlias::Activate => {
                                if let Some(ref sel) = sel_for_key {
                                    sel.select(current);
                                }
                                if let Some(ref cb) = activate_key {
                                    cb(current, crate::data_views::Activation::Keyboard, ctx);
                                }
                                true
                            }
                            list_nav::MacAlias::CollapseOrParent => collapse_or_ascend(ctx),
                            list_nav::MacAlias::ExpandSubtree => with_subtree_ops(&source, |ops| {
                                tree_expand::expand_subtree(ops, current)
                            }),
                            list_nav::MacAlias::CollapseSubtree => {
                                with_subtree_ops(&source, |ops| {
                                    tree_expand::collapse_subtree(ops, current)
                                })
                            }
                        };
                        return if handled {
                            teksilo_core::event::EventResponse::Handled
                        } else {
                            teksilo_core::event::EventResponse::Ignored
                        };
                    }

                    // Navigation keys. With no cursor yet, the first Down lands ON
                    // the first row and the first Up on the last one — stepping
                    // to row 1 would silently skip the row the user is looking at
                    // (see `ListView`, same rule).
                    // The edge-and-page family, resolved once in
                    // `common::list_nav`. `End` is the last **visible** row,
                    // not the model's last leaf — the ARIA tree pattern states
                    // it outright ("the last node that is focusable without
                    // opening a node"), and Qt and GTK both scan the current
                    // flattening rather than the model.
                    let nav = list_nav::nav_chord(*key, *modifiers, list_nav::ViewKind::Linear);
                    let new_idx = if let Some(chord) = nav {
                        Some(match chord.movement {
                            list_nav::NavMove::First | list_nav::NavMove::RowFirst => 0,
                            list_nav::NavMove::Last | list_nav::NavMove::RowLast => {
                                visible_count - 1
                            }
                            list_nav::NavMove::Page { down } => {
                                let vh = vh_for_nav.get();
                                let r = {
                                    let mut m = metrics_for_nav.borrow_mut();
                                    m.resize(visible_count);
                                    let target = if down {
                                        m.row_top(current) + vh
                                    } else {
                                        (m.row_top(current) - vh).max(0.0)
                                    };
                                    m.row_at(target)
                                };
                                if r == current && down {
                                    (current + 1).min(visible_count - 1)
                                } else if r == current {
                                    current.saturating_sub(1)
                                } else {
                                    r.min(visible_count - 1)
                                }
                            }
                        })
                    } else {
                        match key {
                            Key::ArrowDown => Some(match cursor {
                                None => 0,
                                Some(c) => (c + 1).min(visible_count - 1),
                            }),
                            Key::ArrowUp => Some(match cursor {
                                None => visible_count - 1,
                                Some(c) => c.saturating_sub(1),
                            }),
                            Key::Enter => {
                                // Enter activates the focused row (open / commit).
                                if let Some(ref sel) = sel_for_key {
                                    sel.select(current);
                                }
                                if let Some(ref cb) = activate_key {
                                    cb(current, crate::data_views::Activation::Keyboard, ctx);
                                }
                                return teksilo_core::event::EventResponse::Handled;
                            }
                            Key::Space if modifiers.ctrl() => {
                                // Ctrl+Space toggles the focused row's selection —
                                // the keyboard equivalent of Ctrl+click. In a
                                // multiple selection it pairs with Ctrl+Arrow's
                                // cursor-only move so a user can
                                // walk the cursor without disturbing the existing
                                // selection, then Ctrl+Space to add rows one at a
                                // time.
                                //
                                // Both halves stay on literal `ctrl()`, macOS
                                // included: ⌘Space is Spotlight and never reaches
                                // an app, and ⌘↑/⌘↓ already mean something else in
                                // a Finder list. This Explorer-style cursor pair
                                // has no ⌘ counterpart, so Control keeps it
                                // reachable and out of the platform's way.
                                if let Some(ref sel) = sel_for_key {
                                    sel.toggle(current);
                                }
                                set_focus(current);
                                return teksilo_core::event::EventResponse::Handled;
                            }
                            Key::Space => {
                                // A row carrying a checkbox reads Space as
                                // "check this" — see the `ListView` sibling for
                                // why. Ctrl+Space above keeps toggling the
                                // selection, and a row without a checkbox
                                // publishes no toggle, so it falls through to
                                // the selection exactly as before.
                                if let Some(row_id) = row_map_for_key
                                    .borrow()
                                    .iter()
                                    .find(|(i, _)| *i == current)
                                    .map(|(_, id)| *id)
                                {
                                    let sel_fallback = sel_for_key.clone();
                                    ctx.row_space_activate(
                                        row_id,
                                        std::rc::Rc::new(
                                            move |_ctx: &mut teksilo_core::widget::EventContext| {
                                                if let Some(ref sel) = sel_fallback {
                                                    if sel.mode()
                                                        == teksilo_data::SelectionMode::Multi
                                                    {
                                                        sel.toggle(current);
                                                    } else {
                                                        sel.select(current);
                                                    }
                                                }
                                            },
                                        ),
                                    );
                                    set_focus(current);
                                    return teksilo_core::event::EventResponse::Handled;
                                }
                                if let Some(ref sel) = sel_for_key {
                                    if sel.mode() == teksilo_data::SelectionMode::Multi {
                                        sel.toggle(current);
                                    } else {
                                        sel.select(current);
                                    }
                                }
                                set_focus(current);
                                return teksilo_core::event::EventResponse::Handled;
                            }
                            _ => None,
                        }
                    };

                    if let Some(idx) = new_idx {
                        set_focus(idx);
                        // What the chord does to the selection — see the
                        // `ListView` sibling for the full rationale. The
                        // edge-and-page keys carry their own answer from
                        // `list_nav`; the arrows keep reading literal `ctrl()`,
                        // which is what leaves ⌘↑/⌘↓ free for the macOS
                        // aliases above. A single selection moves with the
                        // cursor either way (`for_cardinality`).
                        let op = match nav {
                            Some(chord) => chord.selection,
                            None if modifiers.ctrl()
                                && !modifiers.shift()
                                && matches!(key, Key::ArrowUp | Key::ArrowDown) =>
                            {
                                list_nav::SelectionOp::Suppress
                            }
                            None if modifiers.shift() => list_nav::SelectionOp::Extend,
                            None => list_nav::SelectionOp::Replace,
                        };
                        if let Some(ref sel) = sel_for_key {
                            match op.for_cardinality(sel.mode().into()) {
                                list_nav::SelectionOp::Replace => sel.select(idx),
                                list_nav::SelectionOp::Suppress => {}
                                list_nav::SelectionOp::Extend => sel.extend_to(idx),
                                list_nav::SelectionOp::ExtendAdditive => {
                                    sel.extend_to_additive(idx)
                                }
                            }
                        }
                        reveal_for_nav(idx, ctx);
                        return teksilo_core::event::EventResponse::Handled;
                    }
                }
                teksilo_core::event::EventResponse::Ignored
            });
        }

        // --- DnD: register as drop target when reorderable OR accept foreign
        // rows. The source's `can_accept` decides per-hover whether the drop is
        // allowed (and a forbidden verdict shows no insertion line / highlight);
        // a foreign exported row that the source itself rejects can still be
        // accepted via the `accept_foreign_rows` sugar (shown as a plain
        // between-rows insertion — a foreign source has no Into/reparent
        // semantics). ---
        if self.export.is_drop_target(self.reorderable) {
            let my_view_id = self.tree_id;

            // Shared across hover / tick / leave: the visible row index under the
            // pointer + when first seen, for spring-loaded folder expansion.
            // Reset whenever the hovered row changes or the drag leaves.
            let hovered_row: Rc<Cell<Option<(usize, std::time::Instant)>>> =
                Rc::new(Cell::new(None));

            // ----- hover: geometry → (target, position) → source.can_accept -----
            let metrics_for_hover = self.metrics.clone();
            let scroll_for_hover = self.scroll_y.clone();
            let source_for_hover = self.source.clone();
            let feedback_for_hover = self.drop_feedback.clone();
            let width_for_hover = self.placed_content_width.clone();
            let hr_for_hover = hovered_row.clone();
            let export_for_hover = self.export.clone();
            handlers = handlers.on_drag_hover(move |payload, position, ctx| {
                let line_width = width_for_hover.get();
                let vc = source_for_hover.visible_count();
                if vc == 0 {
                    feedback_for_hover.set_if_changed(None);
                    hr_for_hover.set(None);
                    return DropFeedback::NoFeedback;
                }
                let scroll = scroll_for_hover.get().max(0.0);
                let content_y = position.y + scroll;
                let (insertion_top, row_idx, row_top, row_h) = {
                    let mut m = metrics_for_hover.borrow_mut();
                    m.resize(vc);
                    let ins = m.insertion_index(content_y);
                    let r = m.row_at(content_y);
                    let insertion_top = m.row_top(ins);
                    let row_top = m.row_top(r);
                    let row_h = m.row_height(r);
                    (insertion_top, r, row_top, row_h)
                };
                // Spring-load tracking (dwell-to-expand the hovered branch).
                match hr_for_hover.get() {
                    Some((p, t)) if p == row_idx => hr_for_hover.set(Some((row_idx, t))),
                    _ => hr_for_hover.set(Some((row_idx, std::time::Instant::now()))),
                }
                // Drop position from Y within the row (top third Before / middle
                // Into / bottom After). The source's `can_accept` is the verdict
                // — a Reject shows NO line (the pre-commit forbidden affordance).
                // Before / Into / After from the y within the row. The bands
                // are plain thirds for a cursor and widen at the edges for a
                // finger — `common::drop_bands` owns the rule, and the hover
                // affordance and the drop itself both read it, so the line the
                // user sees cannot promise a position the drop does not take.
                let y_in_row = content_y - row_top;
                let drop_pos = crate::common::drop_bands::drop_position_in_row(
                    y_in_row,
                    row_h,
                    ctx.pointer_kind(),
                );
                // The source's verdict decides the *effective* position: a
                // `Redirect` (e.g. Into-a-leaf → After) overrides the raw zone.
                // `depth` rides along so `paint` can indent the affordance to
                // the level the dropped row actually lands at — `Before` /
                // `After` are documented as *siblings* of the target, so both
                // take the target's own depth, and so does the `Into` box,
                // which frames that very row.
                let (effective, depth) = match (source_for_hover.dnd.can_accept_fn)(
                    payload, row_idx, drop_pos, my_view_id,
                ) {
                    DropResponse::Reject => {
                        // The source itself won't take this drop — fall back to
                        // the foreign-export sugar, shown as a plain between-rows
                        // insertion (a foreign source has no Into/reparent
                        // semantics to honor). It lands at a flat index with no
                        // nesting the view can promise, so it claims none:
                        // depth 0.
                        let foreign_ok =
                            export_for_hover.accepts_foreign_export(payload, my_view_id);
                        if !foreign_ok {
                            feedback_for_hover.set_if_changed(None);
                            return DropFeedback::NoFeedback;
                        }
                        (DropPosition::Before, 0)
                    }
                    DropResponse::Accept => (drop_pos, source_for_hover.depth(row_idx)),
                    DropResponse::Redirect(p) => (p, source_for_hover.depth(row_idx)),
                };
                if effective == DropPosition::Into {
                    // Drop *into* the hovered container → highlight its whole row.
                    let top = row_top - scroll;
                    feedback_for_hover.set_if_changed(Some(DropViz::Rect {
                        top,
                        height: row_h,
                        width: line_width,
                        depth,
                    }));
                    DropFeedback::HighlightRect {
                        rect: Rect::new(0.0, top, line_width, row_h),
                        color: teksilo_tokens::Color::from_rgba(0.25, 0.47, 0.85, 0.25),
                    }
                } else {
                    let insertion_y = insertion_top - scroll;
                    feedback_for_hover.set_if_changed(Some(DropViz::Line {
                        y: insertion_y,
                        width: line_width,
                        depth,
                    }));
                    DropFeedback::InsertionLine {
                        y: insertion_y,
                        width: line_width,
                    }
                }
            });

            // ----- drop: re-derive (target, position), route to accept_drop -----
            let metrics_for_drop = self.metrics.clone();
            let scroll_for_drop = self.scroll_y.clone();
            let source_for_drop = self.source.clone();
            let feedback_for_drop = self.drop_feedback.clone();
            let export_for_drop = self.export.clone();
            let reorderable_for_drop = self.reorderable;
            handlers = handlers.on_drop(move |mut payload, position, ctx| {
                feedback_for_drop.set_if_changed(None);
                let vc = source_for_drop.visible_count();
                if vc == 0 {
                    return false;
                }
                let scroll = scroll_for_drop.get().max(0.0);
                let content_y = position.y + scroll;
                let (row_idx, row_top, row_h, ins) = {
                    let mut m = metrics_for_drop.borrow_mut();
                    m.resize(vc);
                    let r = m.row_at(content_y);
                    let ins = m.insertion_index(content_y);
                    (r, m.row_top(r), m.row_height(r), ins)
                };
                // Before / Into / After from the y within the row. The bands
                // are plain thirds for a cursor and widen at the edges for a
                // finger — `common::drop_bands` owns the rule, and the hover
                // affordance and the drop itself both read it, so the line the
                // user sees cannot promise a position the drop does not take.
                let y_in_row = content_y - row_top;
                let drop_pos = crate::common::drop_bands::drop_position_in_row(
                    y_in_row,
                    row_h,
                    ctx.pointer_kind(),
                );
                let is_same_view = payload
                    .get_typed::<RowDragData<T>>()
                    .is_some_and(|rd| rd.source == my_view_id);
                // Route the drop to the source's accept_drop first. A same-view
                // reorder/reparent only happens when the view is `reorderable`;
                // a foreign payload the source itself recognises is the
                // source's call.
                if (reorderable_for_drop || !is_same_view)
                    && (source_for_drop.dnd.accept_drop_fn)(&payload, row_idx, drop_pos, my_view_id)
                {
                    // Only suppress our OWN move-out for a genuine same-view drop.
                    if is_same_view {
                        export_for_drop.note_self_reorder();
                    }
                    return true;
                }
                // Otherwise, the shared foreign-receive sugar (peek-before-take):
                // accept exported rows from a different view/source without a
                // custom TreeDataSource, at the flat insertion index.
                export_for_drop.foreign_receive(&mut payload, my_view_id, ins, ctx)
            });

            // Clear insertion line + spring-load timer whenever the drag leaves.
            let feedback_for_leave = self.drop_feedback.clone();
            let hr_for_leave = hovered_row.clone();
            handlers = handlers.on_drag_leave(move |_ctx| {
                feedback_for_leave.set_if_changed(None);
                hr_for_leave.set(None);
            });

            // Per-frame tick: viewport-edge auto-scroll plus spring-loaded
            // folders. The tick fires regardless of pointer movement, so
            // edge-scroll and spring-open still progress when the hand is
            // stationary.
            let scroll_for_tick = self.scroll_y.clone();
            let max_scroll_for_tick = self.max_scroll_y.clone();
            let viewport_for_tick = self.viewport_height.clone();
            let hr_for_tick = hovered_row.clone();
            let source_for_tick = self.source.clone();
            const SPRING_DELAY_MS: u64 = 700;
            handlers = handlers.on_drag_tick(move |pos, ctx| {
                // --- 1. Edge auto-scroll ---
                let h = viewport_for_tick.get();
                let band = crate::common::drag_autoscroll::band_for(ctx.pointer_kind());
                let delta = crate::common::drag_autoscroll::step(pos.y, h, band);
                if delta.abs() > 0.01 {
                    let max = max_scroll_for_tick.get();
                    let new_y = (scroll_for_tick.get() + delta).clamp(0.0, max);
                    scroll_for_tick.set(new_y);
                }

                // --- 2. Spring-loaded folders ---
                if let Some((row_idx, first_seen)) = hr_for_tick.get() {
                    let elapsed_ms = first_seen.elapsed().as_millis() as u64;
                    let has_children = source_for_tick
                        .meta(row_idx)
                        .map(|m| m.has_children)
                        .unwrap_or(false);
                    if elapsed_ms >= SPRING_DELAY_MS
                        && has_children
                        && !source_for_tick.is_expanded_at(row_idx)
                    {
                        source_for_tick.set_expanded_at(row_idx, true);
                        // Reset so we don't keep re-firing on the same row.
                        hr_for_tick.set(None);
                    }
                }
            });
        }

        // --- Export completion: remove rows moved out to a FOREIGN target. The
        // handler fires on the drag source (this view's root id, the stable id
        // start_drag was given). A same-view reorder called
        // `export.note_self_reorder()`, so it is skipped here (already applied).
        //
        // FIXED (was a known limitation): move-out no longer resolves the
        // dragged rows from flat indices at completion time. `build_payload`
        // captures a stable-key removal thunk via `source.dnd.snapshot_out_fn`
        // at drag-start, so a Move that dwelled over a collapsing/expanding
        // folder mid-drag (spring-load auto-expand reshuffling flat indices)
        // still removes the correct node.
        handlers = self.export.install_completion(handlers);

        // An assistive `Focus` on a realized row (each one advertises it, see
        // `list_item_a11y`) makes it the current row and shows it, as
        // Ctrl+arrow would, and gives the view keyboard focus.
        {
            let rows = self.row_map.clone();
            let handle = self.handle();
            let reveal = self.row_reveal();
            handlers = handlers.on_access_action_request(crate::common::item_focus::on_item_focus(
                self_id,
                move |item, ctx| {
                    let found = rows
                        .borrow()
                        .iter()
                        .find(|&&(_, row)| row == item)
                        .map(|&(index, _)| index);
                    let Some(index) = found else {
                        return false;
                    };
                    handle.set_cursor(Some(index));
                    reveal(index, ctx);
                    true
                },
            ));
        }

        ctx.apply_self_handlers(handlers);

        // --- Body pane ---
        // Hoisted into its own widget so that scroll-buffer-exit rebuilds
        // (which happen mid-thumb-drag once the user scrolls past the buffered
        // range) target a SIBLING of the scrollbar rather than the scrollbar's
        // ancestor. Rebuilding the ancestor would be deferred by the framework
        // to preserve the captured drag, leaving the tree blank until the user
        // released the thumb. See `body_pane`'s module docs.
        let pane = super::body_pane::TreeViewBodyPane::<T> {
            source: self.source.clone(),
            row_delegate: self.row_delegate.clone(),
            row_tooltips: self.row_tooltips.clone(),
            metrics: self.metrics.clone(),
            row_selection: self.row_selection.clone(),
            focused_index: self.focused_index.clone(),
            focused_anchor: self.focused_anchor.clone(),
            reorderable: self.reorderable,
            reorder_perform: reorder_perform.clone(),
            reparent_perform: reparent_perform.clone(),
            row_click_expands: self.row_click_expands,
            export: self.export.clone(),
            on_activate: self.on_activate.clone(),
            activate_on: self.activate_on,
            tree_id: self.tree_id,
            root_id: self_id,
            scroll_y: self.scroll_y.clone(),
            viewport_height: self.viewport_height.clone(),
            version: self.pane_version.clone(),
            total_refresh: self.layout_refresh.clone(),
            prev_built_start: self.pane_built_start.clone(),
            prev_built_end: self.pane_built_end.clone(),
            item_entries: Vec::new(),
            row_roots: Vec::new(),
            row_map: self.row_map.clone(),
            reveal: self.reveal.clone(),
            type_ahead_label: self.type_ahead_label.clone(),
            at: Default::default(),
        };
        self.body_pane_id = Some(ctx.add(pane));

        // --- Scrollbar ---
        let scrollbar = ScrollBar::new(
            ScrollBarOrientation::Vertical,
            self.scroll_y.clone(),
            self.max_scroll_y.clone(),
            self.viewport_ratio_y.clone(),
        )
        .visual(match self.scroll_bar_style {
            ScrollBarMode::Permanent => ScrollBarVisual::Permanent,
            ScrollBarMode::Overlay => ScrollBarVisual::Overlay,
            ScrollBarMode::Thin => ScrollBarVisual::Thin,
        });
        self.scrollbar_id = Some(ctx.add(scrollbar));

        self.child_ids()
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        // Only an allocation may seed the cached viewport — see
        // `common::viewport` for what a measurement pass does to `build`'s
        // realization window otherwise.
        crate::common::viewport::viewport_size(
            proposal,
            &self.viewport_height,
            Size::new(300.0, 200.0),
        )
        .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        // Cache our own absolute bounds for the keyboard handler's
        // outer-scroll chase (`ensure_visible`), before the empty-children bail.
        self.viewport_bounds.set(bounds);
        // The allocated height is the authoritative viewport: `build` sizes its
        // realization window from this, and a stale value there costs a
        // permanent rebuild loop (`common::viewport`).
        crate::common::viewport::record_viewport_height(&self.viewport_height, bounds.height);
        // The rubber band's resistance is a fraction of the viewport. This
        // view does not band, but the scroller reads the extent either way and
        // this is the only pass that knows it.
        self.scroller
            .borrow_mut()
            .set_viewport(teksilo_canvas::Vec2::new(bounds.width, bounds.height));

        if children.is_empty() {
            return;
        }

        let viewport_height = bounds.height;
        // Permanent reserves a column for the bar; Overlay / Thin float
        // over the content, so rows span the full width.
        let reserves_bar = self.scroll_bar_style == ScrollBarMode::Permanent;
        let content_width = if reserves_bar {
            (bounds.width - SCROLLBAR_THICKNESS).max(0.0)
        } else {
            bounds.width
        };
        self.placed_content_width.set(content_width);

        // Totals for the scrollbar. In auto-measure mode these are computed
        // BEFORE the pane measures its rows (parent-before-child ordering), so
        // the pane pokes `layout_refresh` when a measurement moves the total
        // and we re-place next frame with the corrected value.
        let total_height = self.total_content_height();
        let max_y = (total_height - viewport_height).max(0.0);
        self.max_scroll_y.set(max_y);
        let ratio = if total_height > 0.0 {
            (viewport_height / total_height).clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.viewport_ratio_y.set(ratio);
        self.clamp_scroll();

        // Two children in a fixed order (see `child_ids`): the body pane fills
        // the content column and positions its own rows; the scrollbar sits
        // alongside it.
        let mut next = 0;
        if self.body_pane_id.is_some() {
            if let Some(child) = children.get_mut(next) {
                child.origin = bounds.origin();
                child.size = Size::new(content_width, bounds.height);
            }
            next += 1;
        }
        if self.scrollbar_id.is_some()
            && let Some(sb_child) = children.get_mut(next)
        {
            let needs_scrollbar = total_height > viewport_height + 0.5;
            if needs_scrollbar {
                sb_child.origin =
                    Point::new(bounds.x + bounds.width - SCROLLBAR_THICKNESS, bounds.y);
                sb_child.size = Size::new(SCROLLBAR_THICKNESS, bounds.height);
            } else {
                sb_child.origin = bounds.origin();
                sb_child.size = Size::ZERO;
            }
        }
    }

    fn paint(
        &self,
        bounds: Rect,
        canvas: &mut teksilo_canvas::Canvas,
        ctx: &teksilo_core::widget::PaintContext,
    ) {
        // Draw the drop affordance during drag hover — recipe-driven role +
        // thickness via `ListContainerStyle::insertion()` / `drop_into()`.
        if let Some(viz) = self.drop_feedback.get() {
            let slot = ctx.theme.style_slots.list_container.as_ref();
            let recipe = slot.map(|s| s.insertion()).unwrap_or_default();
            let color = recipe.role.resolve(&ctx.theme.colors);
            // Own paint isn't covered by `clips_children` — clip so feedback at
            // the after-last boundary can't bleed past the widget's bottom edge.
            canvas.set_clip(bounds);
            match viz {
                DropViz::Line { y, width, depth } => {
                    let line_y = bounds.y + y;
                    let half = recipe.thickness * 0.5;
                    let indent = (depth as f32 * recipe.indent_step).min(width);
                    canvas.fill_rect(
                        Rect::new(
                            bounds.x + indent,
                            line_y - half,
                            width - indent,
                            recipe.thickness,
                        ),
                        color,
                    );
                }
                DropViz::Rect {
                    top,
                    height,
                    width,
                    depth,
                } => {
                    // Into-container highlight. Inset on every side — see
                    // `ListDropIntoRecipe::inset`: flush to the row, its top and
                    // bottom edges would be the very pixels a Before / After
                    // line occupies, and the affordance would stop saying
                    // anything the line doesn't.
                    let into = slot.map(|s| s.drop_into()).unwrap_or_default();
                    let color = into.role.resolve(&ctx.theme.colors);
                    let indent = (depth as f32 * recipe.indent_step).min(width);
                    let rect = Rect::new(
                        bounds.x + indent + into.inset,
                        bounds.y + top + into.inset,
                        (width - indent - into.inset * 2.0).max(0.0),
                        (height - into.inset * 2.0).max(0.0),
                    );
                    let radius = teksilo_tokens::CornerRadius::uniform(into.corner_radius);
                    canvas.fill_rounded_rect(rect, radius, color.with_alpha(into.fill_alpha));
                    canvas.stroke_rounded_rect(rect, radius, color, into.thickness);
                }
            }
            canvas.clear_clip();
        }

        // Container focus ring. When the view is Tab-focused (keyboard modality)
        // but nothing is selected, no row paints a ring — so outline the whole
        // view, giving the user a visible focus landing point before they arrow.
        // Once a row is selected its own ring takes over and this clears.
        let has_selection = self
            .row_selection
            .as_ref()
            .is_some_and(|s| s.has_selection());
        if self.view_focused.get() && self.focus_visible.get() && !has_selection {
            let color = BorderRole::Focused.resolve(&ctx.theme.colors);
            let inset = 1.0_f32;
            let rect = Rect::new(
                bounds.x + inset,
                bounds.y + inset,
                (bounds.width - inset * 2.0).max(0.0),
                (bounds.height - inset * 2.0).max(0.0),
            );
            canvas.stroke_rect(rect, color, 1.5);
        }
    }

    /// The context-menu key opens the *current row's* menu, not the tree's.
    ///
    /// A `TreeView` is focusable and its rows deliberately are not — the
    /// container owns focus and `set_selected` is what tells assistive
    /// technology which row is current (see `list_item_a11y`, which says so
    /// explicitly). So the dispatcher's default of "the focused widget" would
    /// open the tree's own menu, in the widget family where a per-row menu
    /// matters most.
    ///
    /// The row the user means is the keyboard cursor if they have navigated,
    /// else the first selected row. Only realized rows have a widget, so a
    /// cursor scrolled outside the virtualization window resolves to nothing
    /// and the menu falls back to the tree — right, because there is no row on
    /// screen for it to be about.
    fn context_menu_key_target(&self) -> Option<WidgetId> {
        self.current_row_widget()
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_role(teksilo_core::accesskit::Role::Tree);
        // Whether the selection takes more than one row. A real property on
        // both platforms that have one: UIA's `SelectionCanSelectMultiple`
        // and AT-SPI's multiselectable state. Left unset it reads false, so a
        // multi-select view was telling every screen reader that one row was
        // the most it would ever hold.
        //
        // Gated on the mode, and the gate matters beyond tidiness:
        // `accesskit_windows` picks the event it raises on a selection change
        // from this property (`adapter.rs:189-199`), firing
        // `ElementAddedToSelection` when it is true and `ElementSelected` when
        // it is false. A single-select view publishing `true` would trade the
        // right event for the wrong one.
        if self
            .row_selection
            .as_ref()
            .is_some_and(|selection| selection.mode() == teksilo_data::SelectionMode::Multi)
        {
            builder.set_multiselectable(true);
        }

        // The role above is left exactly as it was found. It is not what makes
        // the nomination below work: `focus_id` is the raw stored value
        // (`accesskit_consumer-0.39.0/src/tree.rs:534-536`) and neither it nor
        // the `active_descendant` resolution beneath it consults `common_filter`
        // at all, so a container the filter drops can still be the node whose
        // active descendant an adapter reads.
        //
        // No `size_of_set` here, deliberately. A flattened tree cannot express
        // "the 2nd of 5 siblings" from a single container value, and the reason
        // is argued in full at `list_item_a11y.rs:278-291`: AccessKit resolves
        // an item's set size by walking *up* from it, so the only number this
        // node could carry is one shared by every row at every depth. Doing it
        // correctly needs a real `Role::Group` per expanded branch. Writing the
        // number anyway would make a missing feature look like a working one.

        // The current row, as the container's active descendant.
        //
        // Keyboard focus stays here, on the tree, and the row is marked
        // `selected`. On AT-SPI that is the whole story: Orca announces the
        // selection change. On Windows it is not, because UIA has no
        // active-descendant property at all. What it has is a focused element,
        // and for a tree that element is the item.
        //
        // AccessKit bridges the two in the consumer rather than in each
        // adapter: `accesskit_consumer` resolves the focused node as
        // `focused.active_descendant().unwrap_or(focused)` (`tree.rs:541`) and
        // `accesskit_windows::focus_moved` (`adapter.rs:341-345`) raises
        // `UIA_AutomationFocusChangedEventId` on whatever comes out. So this
        // one property turns every arrow press into the focus change a screen
        // reader announces, and `is_focused` (`consumer node.rs:89-105`) moves
        // from this container to the row, which is what the ARIA tree pattern
        // says should happen.
        //
        // Without it, arrowing through any Teksilo tree is silent to NVDA:
        // there is no focus change to announce. The mouse still reads rows
        // correctly, because hit-testing does not go through events at all,
        // which is exactly how this hid for so long.
        //
        // Only while this view actually holds focus. A container that does not
        // have focus has no active descendant to speak of, and publishing one
        // anyway puts a second relation in the tree for a client to follow.
        if self.view_focused.get()
            && let Some(row) = self.current_row_widget()
        {
            builder.set_active_descendant(teksilo_core::accessibility::widget_id_to_node_id(row));
        }
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn children(&self) -> Vec<WidgetId> {
        self.child_ids()
    }

    fn clips_children(&self) -> bool {
        true
    }
}

/// Run `f` against a [`SubtreeOps`](crate::common::tree_expand::SubtreeOps) view of `source`.
///
/// The recursive expand walks the *live* flattening, so it needs the three
/// closures rebuilt against this source rather than a snapshot — expanding a
/// row changes what the next read returns, which is the whole point.
fn with_subtree_ops<T: 'static, R>(
    source: &std::rc::Rc<crate::tree_source::TreeSource<T>>,
    f: impl FnOnce(&crate::common::tree_expand::SubtreeOps) -> R,
) -> R {
    let count = || source.visible_count();
    let row = |i: usize| {
        source
            .meta(i)
            .map(|m| (m.depth, m.has_children, m.is_expanded))
    };
    let set = |i: usize, on: bool| source.set_expanded_at(i, on);
    f(&crate::common::tree_expand::SubtreeOps {
        visible_count: &count,
        row: &row,
        set_expanded: &set,
    })
}
