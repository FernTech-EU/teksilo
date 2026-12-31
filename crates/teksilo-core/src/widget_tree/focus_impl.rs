// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use super::*;

impl WidgetTree {
    /// Set focus to a specific widget with the given origin, invoking
    /// `on_focus_lost` / `on_focus_gained` handlers through the
    /// caller-supplied [`WindowOps`](crate::window::WindowOps) sink.
    ///
    /// `teksilo-app` drives in-dispatch focus changes through this method so
    /// that focus-triggered handlers *can* synchronously call
    /// `ctx.open_window(...)`. Standalone callers (programmatic focus from
    /// framework code paths, tests) use
    /// [`focus_with_origin`](Self::focus_with_origin) which wraps with
    /// [`NoopWindowOps`](crate::window::NoopWindowOps).
    ///
    /// **WCAG 3.2.1 (On Focus).** The capability above is a footgun: an
    /// `on_focus` handler that opens a window, navigates, or otherwise changes
    /// context *merely because a control received focus* is a Success Criterion
    /// 3.2.1 failure — keyboard users tabbing through the UI would trigger it
    /// unexpectedly. `on_focus` should only update local visual/reactive state.
    /// A debug-only guard ([`EventContext::open_window`]) warns if a synchronous
    /// context change is attempted from inside focus dispatch.
    pub fn focus_with_origin_ops(
        &mut self,
        id: WidgetId,
        origin: crate::focus::FocusOrigin,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // Every focus move passes through here, so this is where a deferred
        // request for a dormant node is superseded: whatever the user or the
        // app did since that request, it is newer. Before the early return,
        // because naming the node that already has focus is a request too.
        self.pending_focus_request = None;
        if self.focused == Some(id) {
            return;
        }
        // Focus a context menu holds on loan goes back to its widget before it
        // moves anywhere outside that menu. Before the guard below, because it
        // is a focus move of its own.
        self.end_focus_lend(Some(id), &mut *ops);
        if self.focused == Some(id) {
            return;
        }
        // Debug-only WCAG 3.2.1 guard: flag that we're inside focus dispatch so
        // `EventContext::open_window`/`focus_window` can warn if a focus handler
        // synchronously changes context. RAII-cleared so a panicking handler
        // (in tests) still resets the flag; the guard owns an `Rc` clone so it
        // doesn't borrow `self`.
        struct ClearOnDrop(std::rc::Rc<std::cell::Cell<bool>>);
        impl Drop for ClearOnDrop {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        self.in_focus_dispatch.set(true);
        let _focus_dispatch_guard = ClearOnDrop(self.in_focus_dispatch.clone());

        let previously_focused = self.focused;
        if let Some(old) = self.focused {
            let old_overlay = self.overlay_ancestor_for_widget(old);
            let new_overlay = self.overlay_ancestor_for_widget(id);
            let moving_into_descendant_overlay = match (old_overlay, new_overlay) {
                (Some(old_overlay), Some(new_overlay)) => self
                    .overlay_manager
                    .is_descendant_of(new_overlay, old_overlay),
                _ => false,
            };

            // The loss that lends focus to a context menu opened for `old`
            // says so to its handlers (`EventContext::focus_lost_to_own_menu`).
            // Cleared on drop, so a handler that panics leaves no later loss
            // reading as a loan.
            let lending = self
                .focus_lend
                .is_some_and(|lend| lend.owner == old && self.is_in_lent_menu(id, lend));
            struct ClearLending(std::rc::Rc<std::cell::Cell<Option<WidgetId>>>);
            impl Drop for ClearLending {
                fn drop(&mut self) {
                    self.0.set(None);
                }
            }
            self.lending_to.set(lending.then_some(old));
            let _lending_guard = ClearLending(self.lending_to.clone());
            if moving_into_descendant_overlay {
                self.dispatch_to_widget_direct(old, &WidgetEvent::FocusLost, &mut *ops);
            } else {
                self.dispatch_to_widget(old, &WidgetEvent::FocusLost, &mut *ops);
            }
        }
        self.set_focused(Some(id));
        self.focus_origin = Some(origin);
        // `:focus-visible` is one tree-level signal, so the assignment itself
        // has to declare the modality: a direct pointer's focus lands on the
        // release, an event kind the dispatch root's modality sniff does not
        // name, and an assistive `Action::Focus` carries no input event at all.
        // Keying the write on the origin makes "the ring moved" and "focus
        // moved" the same event. `Programmatic` declares nothing — a scripted
        // focus leaves the ring where the user's last real interaction left it,
        // which is what `:focus-visible` does for `element.focus()`.
        if let Some(visible) = origin.focus_visible()
            && self.focus_visible.get() != visible
        {
            self.focus_visible.set(visible);
        }
        self.a11y_dirty = true;
        self.update_focus_within_signals(previously_focused, Some(id));
        self.update_view_focus_signals(previously_focused, Some(id));
        self.dispatch_to_widget(id, &WidgetEvent::FocusGained { origin }, &mut *ops);
        // Non-modal overlays do not contain focus — they follow it out. A menu,
        // popover or dropdown panel the keyboard has walked out of closes here,
        // rather than lingering over the focus ring that left it. Runs after
        // `set_focused` on purpose: `dormant_dismissed_content` re-fires
        // `FocusLost` and clears focus only for a widget *inside* the subtree it
        // parks, and the rule below never dismisses the overlay the new target
        // lives in — so the focus just installed is never disturbed. Running it
        // before the tooltip pass also means that pass sees already-reset
        // `self.tooltips` entries instead of chasing a dismissed overlay id.
        self.dismiss_overlays_left_by_focus(previously_focused, Some(id), &mut *ops);
        // Focus-driven tooltip machinery: close any previously-shown
        // focus-promoted rich tooltip whose scope no longer contains
        // the focus target, then immediately surface+sticky the rich
        // tooltip (if any) attached to the new focus target. See
        // `tooltip_focus_enter` / `tooltip_focus_leave_outside` for
        // the full rationale.
        self.tooltip_focus_leave_outside(Some(id), &mut *ops);
        // Not for a pointer's focus: the press answered what the tip would have
        // said, and what it opened would be under the tip.
        if !origin.is_pointer() {
            self.tooltip_focus_enter(id);
        }
        // A pointer press focuses a widget the user just clicked — it is already
        // visible, so auto-scrolling is wrong: it yanks a tall, own-scroll-
        // suppressed editor to its far end on the stale pre-click caret (the
        // pointer sets the real caret *after* focus, and the widget's own
        // caret-chase then keeps it visible). Reveal only for keyboard /
        // programmatic focus, where the newly-focused target may be off-screen.
        if !origin.is_pointer() {
            self.scroll_focused_into_view(id, &mut *ops);
        }
    }

    /// Set focus using [`NoopWindowOps`](crate::window::NoopWindowOps).
    /// Programmatic / framework-internal callers. Handlers triggered
    /// from this path cannot `ctx.open_window(...)`.
    pub fn focus_with_origin(&mut self, id: WidgetId, origin: crate::focus::FocusOrigin) {
        let mut noop = crate::window::NoopWindowOps;
        self.focus_with_origin_ops(id, origin, &mut noop);
    }

    /// After setting focus, ensure the focused widget is visible inside
    /// all ancestor scroll areas (clips_children containers).
    fn scroll_focused_into_view(
        &mut self,
        focused_id: WidgetId,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let focused_bounds = self.arena.bounds(focused_id);
        // Let the focused widget nominate a sub-rectangle to reveal instead of
        // its whole box (a caret line, a selected row). A tall widget — e.g. a
        // `RichTextEditor` grown inside a page `ScrollArea` — would otherwise
        // scroll the page to its bottom on a click that only placed the caret.
        let reveal = self
            .arena
            .get(focused_id)
            .and_then(|node| node.widget.focus_reveal_rect(focused_bounds))
            .unwrap_or(focused_bounds);
        self.scroll_rect_into_view(
            focused_id,
            reveal,
            0.0,
            crate::event::ScrollAlign::Minimal,
            crate::event::ScrollMotion::Instant,
            &mut *ops,
        );
    }

    /// Reveal `rect` — stated in `from`'s own bounds space, which is window
    /// coordinates everywhere except inside a content transform, where it is
    /// that node's content space — inside every
    /// `clips_children` scroll container above `from`, walking strictly
    /// outward (`from` itself is excluded). For each such container whose
    /// viewport does not already contain the margin-expanded rect, dispatch
    /// [`WidgetEvent::ScrollIntoView`] so it adjusts its offset; nested scroll
    /// areas each get a turn (outermost included).
    ///
    /// This is the shared engine behind both the focus follow
    /// ([`scroll_focused_into_view`](Self::scroll_focused_into_view), which
    /// passes the focused widget's own bounds and a zero margin) and the
    /// caller-driven [`EventContext::ensure_visible`](crate::widget::EventContext::ensure_visible),
    /// which passes an arbitrary interior rectangle (a caret, a virtualized
    /// row, a scrolled-off tab header) queued from a handler and drained in
    /// `collect_from_ctx`. Excluding `from` is deliberate: a scrollable widget
    /// is responsible for revealing an interior rect inside its *own*
    /// viewport, so `ensure_visible` only touches the containers enclosing it
    /// — no double-scroll, no feedback loop with the widget's internal follow.
    ///
    /// **Nested scroll areas.** Each handling container reports how far it
    /// scrolled through the `applied_scroll` back-channel on the
    /// [`ScrollIntoView`](crate::event::WidgetEvent::ScrollIntoView) event; the
    /// walk shifts `rect` by the negated delta before asking the next (outer)
    /// container, so the outer targets where the child will land once the
    /// inner's deferred scroll applies — not its pre-scroll position. A handler
    /// that doesn't report a delta (leaves the cell zero) simply gets no
    /// re-targeting, which is exact for the common single-enclosing-scroller
    /// case.
    ///
    /// **Coordinate spaces.** The walk carries `rect` from one ancestor's
    /// space into the next as it climbs, so each container is asked in the
    /// space it can act in and compared against its viewport in the space that
    /// viewport is stated in. Those two differ for a *content* transform (a
    /// fixed window onto moving content, whose own bounds stay in its parent's
    /// space) and coincide for a *self* transform and for the identity case
    /// that is the rest of the tree. Without that bookkeeping a focused card
    /// inside a panned `SceneView` tested as already visible however far the
    /// camera had gone, and anything further out received a rectangle from a
    /// coordinate system it had never heard of.
    ///
    /// **Containers that judge live.** The test above compares `rect`, where
    /// the last layout put the target, with the container's bounds, where the
    /// last layout put its viewport: visibility at the offset that layout
    /// used. A scroll since then (a wheel notch, an offset the application
    /// wrote, a glide, an earlier reveal of the same turn such as the focus
    /// follow ahead of a handler's own `ensure_visible`) puts the container at
    /// another offset, so a target that looks visible here may not be. A
    /// container marked with
    /// [`BuildContext::judge_reveals_live`](crate::build_context::BuildContext::judge_reveals_live)
    /// compares the target with its live viewport itself, so it is asked
    /// whatever the test says (`ScrollArea` and `GridView` are marked). An
    /// unmarked container keeps the test, as before; for a `SceneView` the
    /// test is already live, through its camera transform.
    ///
    /// **Alignment applies to the innermost scrolling ancestor only.** A
    /// [`ScrollAlign::Fraction`] request names a height in *one* viewport; the
    /// containers further out have their own, differently-sized viewports and no
    /// claim on where the rect should sit inside them, so they fall back to
    /// [`ScrollAlign::Minimal`] — their job is to bring the inner viewport on
    /// screen. A `Fraction` request also bypasses the already-visible gate on
    /// that innermost container: pinning is unconditional by definition, whereas
    /// `Minimal` keeps the "don't scroll what's already visible" behaviour.
    ///
    /// "Scrolling" means a clipping ancestor with an `on_scroll` handler, the
    /// only kind of node `ScrollIntoView` can reach at all. A clipper without
    /// one (a `MaxSize` capping a text column, an animation wrapper) is deaf to
    /// the event, so it neither holds the pin nor spends it: the pin passes
    /// through to the scroller above it. Spending it there would degrade every
    /// pin under such a wrapper to a plain reveal, with nothing reporting it.
    ///
    /// [`ScrollAlign::Fraction`]: crate::event::ScrollAlign::Fraction
    /// [`ScrollAlign::Minimal`]: crate::event::ScrollAlign::Minimal
    pub(super) fn scroll_rect_into_view(
        &mut self,
        from: WidgetId,
        rect: Rect,
        margin: f32,
        align: crate::event::ScrollAlign,
        motion: crate::event::ScrollMotion,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // Shared back-channel: each handling scroll container reports how far it
        // scrolled, so we can shift `rect` for the next (outer) ancestor to
        // where the target will land once the inner's deferred scroll applies.
        // `Arc<Mutex>` (not `Rc<Cell>`) keeps `WidgetEvent: Send`; always
        // uncontended (single-threaded dispatch).
        let applied = std::sync::Arc::new(std::sync::Mutex::new(Point::ZERO));
        // An open overlay's content is in window space, whatever it hangs
        // under: leaving it, the rect goes into the space of the arena parent
        // the walk continues from. Changes nothing with no transform above.
        let leave_overlay = |arena: &WidgetArena, id: WidgetId, rect: Rect| match arena.parent(id) {
            Some(parent) if arena.is_overlay_root(id) => Some(arena.effective_transform(parent))
                .filter(|t| !t.is_identity())
                .and_then(|t| t.inverse())
                .map_or(rect, |from_window| from_window.apply_rect(rect)),
            _ => rect,
        };
        let mut rect = leave_overlay(&self.arena, from, rect);
        let mut current = self.arena.parent(from);
        // Consumed by the first scrolling ancestor reached; every one after it
        // reveals minimally.
        let mut pending_align = align;
        while let Some(ancestor_id) = current {
            // The transform between this ancestor's children and its parent.
            // Identity for the overwhelming majority of the tree; a `SceneView`
            // (content) or a `Scale` / `Rotate` (self) makes it real.
            //
            // `rect` arrives in `ancestor_id`'s **content** space — the space
            // its children's bounds are stated in — because that is the space
            // the widget below it was measured in and every step of this walk
            // restores the invariant on its way out. Without that bookkeeping a
            // focused card inside a panned `SceneView` was compared, scene
            // coordinates against window coordinates, with the view's own
            // viewport: a card at scene (100, 100) under a −90 px pan tested as
            // "already visible" and the reveal never fired, and any outer
            // scroller then received a rectangle from a coordinate system it
            // had never heard of.
            let to_parent = self
                .arena
                .get(ancestor_id)
                .and_then(|n| n.transform_prop.as_ref())
                .map(|t| t.get())
                .filter(|t| !t.is_identity());
            let content_transform = self
                .arena
                .get(ancestor_id)
                .is_some_and(|n| n.content_transform);

            // Only a node with an `on_scroll` handler can act on
            // `ScrollIntoView`, so a clipper without one is passed over rather
            // than asked. Asking would reach no handler and change nothing, but
            // it would spend the pin, and every scroller above would then be
            // handed a plain reveal. That is how a `MaxSize` capping a text
            // column turned typewriter scrolling into ordinary caret-following.
            if let Some(node) = self.arena.get(ancestor_id)
                && node.clips_children
                && (node.handlers.on_scroll.is_some() || node.external_handlers.on_scroll.is_some())
            {
                let viewport = node.bounds;
                // Which space the viewport is stated in decides which rectangle
                // it is comparable with. A **content** transform is a fixed
                // window onto moving content, so its own bounds stay in its
                // parent's space and the target has to be projected to meet
                // them. A **self** transform moves with its own bounds, so both
                // are already in the same space.
                let against = match (content_transform, to_parent.as_ref()) {
                    (true, Some(t)) => t.apply_rect(rect),
                    _ => rect,
                };
                let align =
                    std::mem::replace(&mut pending_align, crate::event::ScrollAlign::Minimal);
                // A pin must re-assert itself every time, so it never consults
                // whether the target already happens to be on screen. Nor is a
                // container that judges against its live viewport tested here,
                // against bounds from the last layout: see "Containers that
                // judge live".
                let needs_scroll = matches!(align, crate::event::ScrollAlign::Fraction(_))
                    || node.judges_reveals_live
                    || against.y - margin < viewport.y
                    || against.bottom() + margin > viewport.bottom()
                    || against.x - margin < viewport.x
                    || against.right() + margin > viewport.right();

                if needs_scroll {
                    *applied.lock().unwrap() = Point::ZERO;
                    // Addressed, not bubbled. `dispatch_to_widget` previews the
                    // event through the target's own ancestors first, which
                    // hands every outer container the *inner* one's reveal —
                    // out of order, before the inner has scrolled, and (now
                    // that a content transform is in the picture) in a
                    // coordinate system that is not the outer container's. This
                    // walk already visits each clipping ancestor in turn, in
                    // its own space and after re-targeting by what the one
                    // inside it actually scrolled, so the preview pass was a
                    // second, worse copy of the same job. Every widget in the
                    // framework that handles `WidgetEvent::ScrollIntoView` —
                    // `ScrollArea` and `SceneView` — clips, so each is reached
                    // by the walk itself either way.
                    self.dispatch_to_widget_direct(
                        ancestor_id,
                        &WidgetEvent::ScrollIntoView {
                            // The handler's own content space, which is the
                            // only one it can act in: a `ScrollArea` subtracts
                            // its viewport origin from this, and a `SceneView`
                            // hands it to `ensure_visible`, which is scene
                            // coordinates by signature.
                            target_bounds: rect,
                            margin,
                            align,
                            motion,
                            applied_scroll: Some(applied.clone()),
                        },
                        &mut *ops,
                    );
                    // The container scrolled its content by `+delta`, moving the
                    // target `-delta` — in the same space the event was stated
                    // in, since that is the space the handler worked in.
                    let delta = *applied.lock().unwrap();
                    if delta != Point::ZERO {
                        rect =
                            Rect::new(rect.x - delta.x, rect.y - delta.y, rect.width, rect.height);
                    }
                }
            }
            // Leaving this ancestor: restore the invariant for the next one up.
            // Both kinds of transform map this node's content into its parent's
            // space — they differ only in whether the node's *own* bounds went
            // with it, which is what the comparison above had to know and this
            // does not.
            if let Some(t) = to_parent {
                rect = t.apply_rect(rect);
            }
            rect = leave_overlay(&self.arena, ancestor_id, rect);
            current = self.arena.parent(ancestor_id);
        }
    }

    /// Set focus to a specific widget (programmatic origin, no ops).
    ///
    /// **A node that cannot take focus hands it to its first Tab stop.** When
    /// `id` is not declared focusable (a composite such as a `SearchField` or a
    /// `TextInput`, whose outer node is structure and whose inner field holds
    /// the keys), focus moves to the first Tab stop inside it, the node Tab
    /// would reach first. A focusable `id` is focused itself, never a
    /// descendant of it. A node with no Tab stop inside it, or one under a
    /// disabled ancestor, is still focused as named: nothing is refused, so a
    /// test can focus a bare node to drive its handlers. This does not make a
    /// node reachable from the keyboard: only
    /// [`tab_stops_within`](Self::tab_stops_within) proves that.
    ///
    /// An assistive technology's `Focus` action on the same node is refused
    /// instead, on purpose: the application named this node, the assistive
    /// technology did not, so the two rules differ.
    ///
    /// **A dormant target is focused when it wakes, not now.** If `id` sits in
    /// a parked `Switcher` page or a `visible_when(false)` branch, focus stays
    /// where it is and the request is held until the end of the next
    /// [`layout`](Self::layout): if that pass has made `id` active, focus moves
    /// there; if `id` is still dormant, or gone, the request is dropped. Any
    /// focus move in between, and [`clear_focus`](Self::clear_focus), cancel
    /// it. This is what lets one handler show a page and focus a control on it.
    pub fn focus(&mut self, id: WidgetId) {
        let mut noop = crate::window::NoopWindowOps;
        self.request_focus_with_ops(id, FocusRequestMode::Exact, &mut noop);
    }

    /// Drop keyboard focus: afterwards nothing is focused.
    ///
    /// It is a focus move to nothing, with everything a move carries: the
    /// node that had focus receives `FocusLost`, every `focus_within` signal on
    /// its ancestors turns `false`, a data view stops showing its selection as
    /// focused, the focus ring is hidden (`focus_visible` resets to `false`),
    /// a non-modal overlay that focus was inside or anchored at closes as it
    /// would on Tab-away, and the accessibility tree is marked for a rebuild.
    /// A focus request still waiting for a dormant target (see
    /// [`focus`](Self::focus)) is cancelled.
    ///
    /// A no-op, apart from that cancellation, when nothing is focused.
    ///
    /// From a handler, use
    /// [`EventContext::clear_focus`](crate::widget::EventContext::clear_focus),
    /// which is applied after the handler returns like every other focus
    /// request.
    pub fn clear_focus(&mut self) {
        let mut noop = crate::window::NoopWindowOps;
        self.clear_focus_ops(&mut noop);
    }

    /// [`clear_focus`](Self::clear_focus), threading `ops` through to the
    /// `FocusLost` handler and to any overlay the move dismisses.
    pub(crate) fn clear_focus_ops(&mut self, ops: &mut dyn crate::window::WindowOps) {
        self.pending_focus_request = None;
        if self.focused.is_none() {
            return;
        }
        // Focus a context menu holds on loan goes back to its widget first, so
        // that the widget is the one that loses it.
        self.end_focus_lend(None, &mut *ops);
        let Some(old) = self.focused else {
            return;
        };
        // Same WCAG 3.2.1 guard as `focus_with_origin_ops`: a `FocusLost`
        // handler is focus dispatch too.
        struct ClearOnDrop(std::rc::Rc<std::cell::Cell<bool>>);
        impl Drop for ClearOnDrop {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        self.in_focus_dispatch.set(true);
        let _focus_dispatch_guard = ClearOnDrop(self.in_focus_dispatch.clone());

        // The tree lets go first and tells the widget second, so a `FocusLost`
        // handler that puts focus somewhere else makes an ordinary move from
        // nothing, rather than re-entering a move away from itself.
        self.set_focused(None);
        self.focus_origin = None;
        if self.focus_visible.get() {
            self.focus_visible.set(false);
        }
        self.a11y_dirty = true;
        self.update_focus_within_signals(Some(old), None);
        self.update_view_focus_signals(Some(old), None);
        self.dispatch_to_widget(old, &WidgetEvent::FocusLost, &mut *ops);
        // Then what a move away from `old` closes, measured against wherever
        // focus is now: nowhere, unless that handler redirected it.
        let now = self.focused;
        self.dismiss_overlays_left_by_focus(Some(old), now, &mut *ops);
        self.tooltip_focus_leave_outside(now, &mut *ops);
    }

    /// Focus `id` the way `mode` says — or, when `id` exists but is dormant,
    /// hold the request for the end of the next layout pass. See
    /// [`focus`](Self::focus) for the deferred contract.
    ///
    /// The one door for the *requests* (`WidgetTree::focus`,
    /// `BuildContext::focus` / `focus_into`, `EventContext::request_focus` /
    /// `request_focus_into`). The framework's own focus restores go straight to
    /// [`focus_ops`](Self::focus_ops): they already check that their target is
    /// active, and a restore aimed at something dormant has nothing to wait for.
    ///
    /// An id that is not in the arena at all is passed through as before; only
    /// a node that exists and is parked is deferred.
    pub(crate) fn request_focus_with_ops(
        &mut self,
        id: WidgetId,
        mode: FocusRequestMode,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // A newer request replaces an older one, whether or not it moves focus.
        self.pending_focus_request = None;
        if self.arena.get(id).is_some() && !self.arena.is_active(id) {
            self.pending_focus_request = Some(PendingFocusRequest { id, mode });
            return;
        }
        self.resolve_focus_request(id, mode, ops);
    }

    /// Whether a focus request is waiting for a dormant target to wake.
    #[cfg(test)]
    pub(crate) fn has_pending_focus_request(&self) -> bool {
        self.pending_focus_request.is_some()
    }

    /// Apply a focus request against an active (or absent) target.
    fn resolve_focus_request(
        &mut self,
        id: WidgetId,
        mode: FocusRequestMode,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        match mode {
            FocusRequestMode::Exact => {
                let target = self.exact_focus_target(id);
                self.focus_ops(target, ops);
            }
            FocusRequestMode::SelfOrDescendant => {
                let target = self.first_focusable_descendant(id).unwrap_or(id);
                self.focus_ops(target, ops);
            }
            FocusRequestMode::Into => {
                if let Some(target) = self.first_focusable_descendant(id) {
                    self.focus_ops(target, ops);
                }
            }
        }
    }

    /// Where a request naming `id` itself puts focus: `id` when it can take
    /// focus, else its first Tab stop, else `id` anyway.
    ///
    /// A focusable `id` is never routed through
    /// [`first_focusable_descendant`](Self::first_focusable_descendant), which
    /// sorts by tab index and could pick a descendant over the node itself. An
    /// `id` that is not enabled keeps the exact behaviour too: its subtree is
    /// disabled with it, so there is nothing better to move to.
    ///
    /// Shared by [`focus`](Self::focus) and the focus target of a delayed
    /// overlay, the two places an application names a node to focus outright.
    pub(crate) fn exact_focus_target(&self, id: WidgetId) -> WidgetId {
        let Some(node) = self.arena.get(id) else {
            return id;
        };
        if self.is_node_focusable(node) || !self.arena.is_active(id) || !self.arena.is_enabled(id) {
            return id;
        }
        self.first_focusable_descendant(id).unwrap_or(id)
    }

    /// Honour the focus request a dormant target deferred, now that the layout
    /// pass has settled activation: focus it if it woke, drop it otherwise.
    ///
    /// Runs at the tail of `layout_with_ops` — after the culling parents have
    /// woken what they wake and the bounds are fresh, so the focus-driven
    /// scroll-into-view has real geometry — and before `pending_focus_restore`,
    /// so a rebuild's restore never overrides an explicit request. Also runs on
    /// the pass's idle early return, where activation is just as settled.
    pub(super) fn settle_pending_focus_request(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let Some(request) = self.pending_focus_request.take() else {
            return;
        };
        // A `*_into` / resolving request re-resolves its descendant here, so
        // it lands on what the page holds *now*.
        if self.arena.is_active(request.id) {
            self.resolve_focus_request(request.id, request.mode, ops);
        }
    }

    /// Reveal `id` inside every enclosing scroll container, the drain of
    /// [`EventContext::ensure_widget_visible`](crate::widget::EventContext::ensure_widget_visible),
    /// or, when `id` sits in a hidden branch, hold the request for the end of
    /// the next layout pass, as [`request_focus_with_ops`](Self::request_focus_with_ops)
    /// does for focus.
    ///
    /// A target whose bounds can be trusted (see
    /// [`has_revealable_bounds`](Self::has_revealable_bounds)) is revealed now,
    /// against the bounds of the last pass, exactly as before deferral existed,
    /// unless a held request is already waiting: then this one waits behind
    /// it, so that the reveals land in the order they were asked. Revealing it
    /// now and the held one after the pass would let the earlier request undo
    /// the later one when both move the same scroll container. An id that is
    /// not in the arena is a no-op. A later request for the same id replaces a
    /// held one, whichever branch it takes, so a target is never revealed twice
    /// for one intent.
    pub(super) fn request_widget_reveal(
        &mut self,
        id: WidgetId,
        margin: f32,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        self.pending_widget_reveals.retain(|&(held, _)| held != id);
        if self.arena.get(id).is_none() {
            return;
        }
        if !self.pending_widget_reveals.is_empty() || !self.has_revealable_bounds(id) {
            self.pending_widget_reveals.push((id, margin));
            return;
        }
        self.reveal_widget(id, margin, ops);
    }

    /// Whether `id`'s arena bounds say where it is, so that a reveal can be
    /// answered from them now.
    ///
    /// An active node's bounds are the last pass's. So are those of a node
    /// that is dormant only because a `culls_children` parent parked it (or
    /// parked an ancestor of it), such as a `SceneView` card outside the
    /// retention region: the layout walk writes a parked child's position on
    /// every pass precisely so that a reveal can read it, and revealing it is
    /// what moves the camera that wakes it. Waiting for the next pass would be
    /// wrong for such a node, because nothing would have moved by then, the
    /// pass would park it again and the request would be dropped.
    ///
    /// Any other dormancy is a hidden branch: a `visible_when(false)` gate, a
    /// `Switcher` page or an overlay's content parked with `set_dormant`.
    /// Nobody lays such a branch out, so its bounds are stale or were never
    /// set, and the answer is `false`. So it is for an id not in the arena.
    fn has_revealable_bounds(&self, id: WidgetId) -> bool {
        if self.arena.is_active(id) {
            return true;
        }
        // Walk up the dormant chain. Every node on it must be asleep only
        // because of the node above it, until the top of the chain, whose
        // parent is active and so is the one that parked it.
        let mut node = id;
        loop {
            let Some(entry) = self.arena.get(node) else {
                return false;
            };
            if entry
                .visible_state
                .as_ref()
                .is_some_and(|visible| !visible.get())
            {
                return false;
            }
            let parent = entry.parent;
            let parent_culls = parent
                .and_then(|p| self.arena.get(p))
                .is_some_and(|p| p.widget.culls_children());
            // Parked on its own account by anything but a culling parent.
            if entry.self_dormant && !parent_culls {
                return false;
            }
            match parent {
                Some(p) if !self.arena.is_active(p) => node = p,
                _ => return parent_culls,
            }
        }
    }

    /// Walk `id`'s clipping ancestors with its current arena bounds.
    fn reveal_widget(&mut self, id: WidgetId, margin: f32, ops: &mut dyn crate::window::WindowOps) {
        let bounds = self.arena.bounds(id);
        self.scroll_rect_into_view(
            id,
            bounds,
            margin,
            crate::event::ScrollAlign::Minimal,
            crate::event::ScrollMotion::Instant,
            ops,
        );
    }

    /// Whether an `ensure_widget_visible` request is held for the next layout
    /// pass.
    #[cfg(test)]
    pub(crate) fn has_pending_widget_reveal(&self) -> bool {
        !self.pending_widget_reveals.is_empty()
    }

    /// Honour the reveals that were held, now that the layout pass has settled
    /// activation: reveal each target whose bounds the pass made reliable
    /// (it woke it, or it was waiting only behind another request), against
    /// the bounds it was just given, in the order they were asked, and drop
    /// every target still in a hidden branch.
    ///
    /// Runs in the same two places as
    /// [`settle_pending_focus_request`](Self::settle_pending_focus_request)
    /// (the tail of `layout_with_ops` and its idle early return), after it and
    /// after every other focus move of the pass. Focus first, because that is
    /// the order the drain in `collect_from_ctx` uses for a handler that both
    /// focuses and reveals, and because a focus move that is not a pointer's
    /// scrolls by itself (`focus_with_origin_ops` reveals the newly focused
    /// node, or the rect it nominates, `Minimal` and `Instant` like this). The
    /// two cannot fight: a scroll container judges a reveal against its live
    /// offset, which already includes the move focus made, so a reveal of what
    /// focus brought into view moves nothing, and a reveal of something else
    /// moves only as far as that target needs. Last, so that no focus restore
    /// later in the pass scrolls the explicitly requested target away again.
    pub(super) fn settle_pending_widget_reveals(&mut self, ops: &mut dyn crate::window::WindowOps) {
        if self.pending_widget_reveals.is_empty() {
            return;
        }
        for (id, margin) in std::mem::take(&mut self.pending_widget_reveals) {
            if self.has_revealable_bounds(id) {
                self.reveal_widget(id, margin, &mut *ops);
            }
        }
    }

    /// Record that `owner`, which has focus, is about to lend it to the context
    /// menu `menu` opened for it or for a part of it. Called by the context
    /// menu path just before it focuses the menu. A loan still running for a
    /// menu that is open is kept: a context menu opened from inside that menu
    /// is parented under it (see `show_context_menu_for`), so it is part of
    /// the same loan.
    pub(crate) fn lend_focus_to_menu(&mut self, owner: WidgetId, menu: crate::overlay::OverlayId) {
        if self
            .focus_lend
            .is_some_and(|lend| self.overlay_manager.overlay(lend.menu).is_some())
        {
            return;
        }
        self.focus_lend = Some(FocusLend { owner, menu });
    }

    /// The overlay a context menu opened for `owner` is to be parented under:
    /// the innermost overlay of a running loan that `owner` is inside (a row
    /// of the lent menu, or of a submenu of it), so that the new menu is part
    /// of that loan. `None` otherwise, as every context menu was before.
    pub(crate) fn lent_menu_parent_for(
        &self,
        owner: WidgetId,
    ) -> Option<crate::overlay::OverlayId> {
        let lend = self.focus_lend?;
        if !self.is_in_lent_menu(owner, lend) {
            return None;
        }
        self.overlay_ancestor_for_widget(owner)
    }

    /// Whether the dispatch of `event` to `target` is the focus loss that
    /// lends focus to a context menu opened for `target`.
    pub(super) fn is_lending_loss(&self, target: WidgetId, event: &WidgetEvent) -> bool {
        matches!(event, WidgetEvent::FocusLost) && self.lending_to.get() == Some(target)
    }

    /// Whether `id` is inside the loaned menu, or inside an overlay opened
    /// from it (a submenu). `false` once the menu has closed.
    fn is_in_lent_menu(&self, id: WidgetId, lend: FocusLend) -> bool {
        if self.overlay_manager.overlay(lend.menu).is_none() {
            return false;
        }
        self.overlay_ancestor_for_widget(id).is_some_and(|overlay| {
            overlay == lend.menu || self.overlay_manager.is_descendant_of(overlay, lend.menu)
        })
    }

    /// Where Tab and Shift+Tab step from: the focused widget, or, while focus
    /// is inside a loaned menu, the widget that lent it, so that Tab from the
    /// menu goes where Tab from that widget goes.
    pub(super) fn tab_origin(&self) -> Option<WidgetId> {
        match self.focus_lend {
            Some(lend)
                if self.arena.is_active(lend.owner)
                    && self
                        .focused
                        .is_some_and(|focused| self.is_in_lent_menu(focused, lend)) =>
            {
                Some(lend.owner)
            }
            _ => self.focused,
        }
    }

    /// End a loan of focus to a context menu, if one is running and `target`,
    /// where focus is about to go (`None`: nowhere), is outside that menu.
    ///
    /// Focus coming back to the owner needs nothing more: the owner gains it,
    /// as from any menu. Focus going anywhere else from inside the menu is
    /// first handed back to the owner, when it can still take focus, so the
    /// move that follows takes it from the owner: the owner gains focus and
    /// then loses it in the ordinary way, and a field ends its edit there, as
    /// it would had its menu closed before the move.
    ///
    /// An owner that cannot take focus back (disabled), or whose menu has
    /// already closed without handing focus back to it (focus is then on
    /// nothing, or already elsewhere), is sent an ordinary `FocusLost` instead,
    /// with no gain before it: the loss it lent ends there. An owner that is
    /// gone gets nothing.
    fn end_focus_lend(&mut self, target: Option<WidgetId>, ops: &mut dyn crate::window::WindowOps) {
        let Some(lend) = self.focus_lend else {
            return;
        };
        if target.is_some_and(|id| self.is_in_lent_menu(id, lend)) {
            return;
        }
        self.focus_lend = None;
        let owner = lend.owner;
        if target == Some(owner) || self.focused == Some(owner) || !self.arena.is_active(owner) {
            return;
        }
        let focus_in_menu = self
            .focused
            .is_some_and(|focused| self.is_in_lent_menu(focused, lend));
        if focus_in_menu && self.arena.is_enabled(owner) {
            self.focus_with_origin_ops(owner, crate::focus::FocusOrigin::Programmatic, &mut *ops);
        } else {
            self.dispatch_to_widget(owner, &WidgetEvent::FocusLost, &mut *ops);
        }
    }

    /// End a loan whose menu has closed while focus went back to no one, and
    /// that no focus move has ended yet: the owner gets its ordinary loss now,
    /// rather than at whatever focus move comes next. Run after a dismissal
    /// has given focus back, and at the end of a layout pass.
    pub(crate) fn settle_focus_lend(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let Some(lend) = self.focus_lend else {
            return;
        };
        if self.overlay_manager.overlay(lend.menu).is_some() {
            return;
        }
        self.end_focus_lend(self.focused, ops);
    }

    /// Set focus — the dispatch-path variant that threads `ops` through
    /// to any on_focus_lost / on_focus_gained handlers.
    pub fn focus_ops(&mut self, id: WidgetId, ops: &mut dyn crate::window::WindowOps) {
        self.focus_with_origin_ops(id, crate::focus::FocusOrigin::Programmatic, ops);
    }

    /// Get the currently focused widget.
    pub fn focused(&self) -> Option<WidgetId> {
        self.focused
    }

    /// The OS-IME descriptor of the currently focused widget, if it is a
    /// text-input surface. `None` when nothing is focused or the focused
    /// node is not text-editing. The platform layer reads this at
    /// focus-change time to enable/disable the OS input method and pick its
    /// purpose. See [`crate::ime`].
    pub fn ime_context_for_focused(&self) -> Option<crate::ime::ImeContext> {
        self.focused.and_then(|id| self.arena.ime_context(id))
    }

    /// Find the first focusable widget within a subtree, in **traversal
    /// order** — the widget Tab would land on first. Respects nested
    /// `FocusScope`s and scoped `tab_index` (not merely raw DFS order), so a
    /// modal's initial focus matches its Tab order.
    pub fn first_focusable_descendant(&self, root: WidgetId) -> Option<WidgetId> {
        if !self.arena.is_active(root) {
            return None;
        }
        let mut entries = Vec::new();
        self.collect_scope_entries(root, &mut entries);
        sort_scope_entries(&mut entries);
        let scope = ScopeNode {
            policy: crate::focus::TraversalScopePolicy::Cycle,
            entries,
        };
        enter_scope_edge(&scope, false)
    }

    /// Every Tab stop within a subtree, `root` included, in **traversal
    /// order**: the order Tab visits them in, nested `FocusScope`s and scoped
    /// `tab_index` respected, as
    /// [`first_focusable_descendant`](Self::first_focusable_descendant) reads
    /// its first.
    pub(crate) fn tab_stops_in_order(&self, root: WidgetId) -> Vec<WidgetId> {
        fn flatten(entries: &[ScopeEntry], out: &mut Vec<WidgetId>) {
            for entry in entries {
                match &entry.kind {
                    ScopeEntryKind::Focusable(id) => out.push(*id),
                    ScopeEntryKind::Scope(child) => flatten(&child.entries, out),
                }
            }
        }
        if !self.arena.is_active(root) {
            return Vec::new();
        }
        let mut entries = Vec::new();
        self.collect_scope_entries(root, &mut entries);
        sort_scope_entries(&mut entries);
        let mut out = Vec::new();
        flatten(&entries, &mut out);
        out
    }

    /// Every widget within a subtree, `root` included, that can take focus
    /// now (active, enabled, declared focusable), in **Tab order**: the order
    /// Tab would visit them if each were a Tab stop. Tab-stop flags are not
    /// consulted and nothing is changed, so a roving item out of the Tab
    /// order still has its place. See
    /// [`BuildContext::focusables_in_tab_order`](crate::build_context::BuildContext::focusables_in_tab_order).
    #[doc(hidden)]
    pub fn focusables_in_tab_order(&self, root: WidgetId) -> Vec<WidgetId> {
        fn flatten(entries: &[ScopeEntry], out: &mut Vec<WidgetId>) {
            for entry in entries {
                match &entry.kind {
                    ScopeEntryKind::Focusable(id) => out.push(*id),
                    ScopeEntryKind::Scope(scope) => flatten(&scope.entries, out),
                }
            }
        }
        let mut entries = Vec::new();
        self.collect_scope_entries_with(root, &mut entries, false);
        sort_scope_entries(&mut entries);
        let mut out = Vec::new();
        flatten(&entries, &mut out);
        out
    }

    /// Every widget within a subtree, `root` included, that can take focus
    /// now, in depth-first tree order: active, under no disabled ancestor,
    /// declared focusable. Tab-stop flags are not consulted, so a node that
    /// holds focus without being a Tab stop (a roving-focus item) still has
    /// a position here.
    ///
    /// Read on both sides of a rebuild to put focus back at the position it
    /// had (see `pending_focus_restore`), which needs only the two readings to
    /// agree, not to match Tab order.
    pub(crate) fn focusable_descendants(&self, root: WidgetId) -> Vec<WidgetId> {
        fn walk(tree: &WidgetTree, id: WidgetId, out: &mut Vec<WidgetId>) {
            if !tree.arena.is_active(id) {
                return;
            }
            let Some(node) = tree.arena.get(id) else {
                return;
            };
            if node.enabled_state.as_ref().is_some_and(|s| !s.get()) {
                return;
            }
            if tree.is_node_focusable(node) {
                out.push(id);
            }
            for &child in tree.arena.children(id) {
                walk(tree, child, out);
            }
        }
        let mut out = Vec::new();
        walk(self, root, &mut out);
        out
    }

    /// The first widget within a subtree, in depth-first order, that is
    /// declared focusable, whether or not it can take focus right now. See
    /// [`BuildContext::first_focus_capable_descendant`](crate::build_context::BuildContext::first_focus_capable_descendant).
    pub(crate) fn first_focus_capable_descendant(&self, root: WidgetId) -> Option<WidgetId> {
        if !self.arena.is_active(root) {
            return None;
        }
        let node = self.arena.get(root)?;
        if self.is_node_focusable(node) {
            return Some(root);
        }
        node.children
            .iter()
            .find_map(|&child| self.first_focus_capable_descendant(child))
    }

    /// Whether the given widget id currently exists and is active in the
    /// tree (not dormant, not destroyed). Callers that need to validate a
    /// user-supplied `WidgetId` before acting on it — e.g. the modal
    /// presentation path validating `ModalRequest::focus_target` — use
    /// this.
    pub fn is_active(&self, id: WidgetId) -> bool {
        self.arena.is_active(id)
    }

    /// Walk the subtree rooted at `id` in depth-first order, returning
    /// the first widget-reported `initial_focus_hint` that resolves to
    /// an active descendant of `id`.
    ///
    /// Used by the modal presentation pipeline to let a deferred-built
    /// content widget (e.g. `MessageBox`) direct focus to a specific
    /// descendant after build — even when wrapped in a surface widget
    /// like `ModalContainer` that doesn't itself know the default
    /// button's id. The framework walks in to find the first hint
    /// under the content root, which is tighter than falling all the
    /// way back to `first_focusable_descendant`.
    ///
    /// Hints pointing at inactive or out-of-subtree ids are ignored;
    /// the walk continues so a shallow wrapper's stale hint doesn't
    /// hide a deeper child's valid one.
    pub fn widget_initial_focus_hint(&self, id: WidgetId) -> Option<WidgetId> {
        if !self.arena.is_active(id) {
            return None;
        }
        if let Some(node) = self.arena.get(id) {
            if let Some(target) = node.widget.initial_focus_hint()
                && self.arena.is_active(target)
                && self.is_descendant_of(target, id)
            {
                return Some(target);
            }
            for &child in &node.children {
                if let Some(found) = self.widget_initial_focus_hint(child) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// How the currently focused widget gained focus.
    pub fn focus_origin(&self) -> Option<crate::focus::FocusOrigin> {
        self.focus_origin
    }

    /// Input-modality "focus-visible" signal: `true` after keyboard input,
    /// `false` after pointer input. Focus rings observe this so they show only
    /// during keyboard navigation. See [`BuildContext::focus_visible`](crate::BuildContext::focus_visible).
    pub fn focus_visible_signal(&self) -> crate::signal::Signal<bool> {
        self.focus_visible.clone()
    }

    /// The scope Tab walks: the topmost modal's content when a modal is up,
    /// else every root of the window, each sticky tooltip next to its anchor.
    /// [`cycle_focus`](Self::cycle_focus) and
    /// [`first_tab_stop_in_scope`](Self::first_tab_stop_in_scope) both read
    /// it, so the first Tab stop a fallback lands on is the one Tab would.
    fn focus_scope_root(&self) -> ScopeNode {
        let mut entries = Vec::new();
        if let Some(modal_overlay) = self.overlay_manager.topmost_modal() {
            let content_id = modal_overlay.content_id;
            self.collect_scope_entries(content_id, &mut entries);
            // An overlay opened from inside the modal (a date field's calendar
            // popup) is often detached: its content is no arena descendant of
            // the modal, so the walk above never meets it. With focus inside
            // one, collect its content too, or Tab would find focus in no
            // entry, enter the modal from its edge, and close the popup as
            // focus left it, whatever traversal scope the popup declares.
            let modal_id = modal_overlay.id;
            let above: Vec<WidgetId> = {
                let stack = &self.overlay_manager.stack;
                stack
                    .iter()
                    .position(|overlay| overlay.id == modal_id)
                    .map(|at| {
                        stack[at + 1..]
                            .iter()
                            .map(|overlay| overlay.content_id)
                            .collect()
                    })
                    .unwrap_or_default()
            };
            for overlay_content in above {
                // A tooltip surface is spliced in next to its anchor below
                // (`splice_sticky_tooltips_after_anchors`); collected here as
                // well it would be in the list twice, and Tab would loop
                // between its own two copies.
                if self.tooltip_content_root(overlay_content).is_some() {
                    continue;
                }
                let holds_focus = self
                    .focused
                    .is_some_and(|f| self.is_descendant_of(f, overlay_content));
                if holds_focus && !self.is_descendant_of(overlay_content, content_id) {
                    self.collect_scope_entries(overlay_content, &mut entries);
                }
            }
        } else {
            let roots = self.arena.roots();
            for root in roots {
                // Tooltip surfaces are spliced in below, next to the anchor
                // they belong to — never collected as bare roots. A tooltip's
                // content is `ctx.add`-ed parentless, so collecting it here put
                // it in the Tab cycle at whatever position it happened to be
                // inserted at: `sort_scope_entries` orders by explicit
                // `tab_index` only, and entries without one compare `Equal`,
                // so a stable sort leaves insertion order to decide. That made
                // a tooltip's slot in the cycle an emergent property of build
                // order rather than of the control it describes.
                if self.tooltip_content_root(root).is_some() {
                    continue;
                }
                self.collect_scope_entries(root, &mut entries);
            }
        }
        sort_scope_entries(&mut entries);
        self.splice_sticky_tooltips_after_anchors(&mut entries);
        ScopeNode {
            policy: crate::focus::TraversalScopePolicy::Cycle,
            entries,
        }
    }

    /// The first Tab stop of the current focus scope (the topmost modal, else
    /// the window): where focus goes when nothing nearer can take it.
    pub(super) fn first_tab_stop_in_scope(&self) -> Option<WidgetId> {
        enter_scope_edge(&self.focus_scope_root(), false)
    }

    /// Where focus goes from `marker`, a focused node that has just become
    /// disabled: the first enabled Tab stop after it, else the last one before
    /// it.
    ///
    /// The walk is confined to the scope the marker lives in: the content of
    /// the overlay holding it (a popover, a modal), else the topmost modal,
    /// else the window's roots that are neither tooltips nor overlays; and
    /// inside that, to the innermost `Cycle` traversal scope holding it, so a
    /// dialog-like region is never left. It does not wrap. `None` when there is
    /// nowhere to go, or the marker is not in that scope.
    pub(super) fn enabled_stop_around(&self, marker: WidgetId) -> Option<WidgetId> {
        let mut entries = Vec::new();
        let holder = self
            .overlay_manager
            .stack
            .iter()
            .rev()
            .find(|o| self.is_descendant_of(marker, o.content_id))
            .map(|o| o.content_id);
        if let Some(content) = holder.or_else(|| {
            self.overlay_manager
                .topmost_modal()
                .map(|modal| modal.content_id)
        }) {
            self.collect_marked(content, marker, false, &mut entries);
        } else {
            for root in self.arena.roots() {
                if self.tooltip_content_root(root).is_some()
                    || self.overlay_manager.find_by_content(root).is_some()
                {
                    continue;
                }
                self.collect_marked(root, marker, false, &mut entries);
            }
        }
        sort_marked(&mut entries);
        let scope = innermost_cycle_holding_marker(&entries).unwrap_or(&entries);
        let mut flat = Vec::new();
        flatten_marked(scope, &mut flat);
        let at = flat.iter().position(Option::is_none)?;
        flat[at + 1..]
            .iter()
            .find_map(|stop| *stop)
            .or_else(|| flat[..at].iter().rev().find_map(|stop| *stop))
    }

    /// [`collect_scope_entries`](Self::collect_scope_entries) that also
    /// records `marker` at its place, though it is disabled, and walks a
    /// disabled subtree only to find it, never offering a node in one.
    fn collect_marked(
        &self,
        id: WidgetId,
        marker: WidgetId,
        disabled_above: bool,
        out: &mut Vec<(Option<i32>, Marked)>,
    ) {
        if !self.arena.is_active(id) {
            return;
        }
        let Some(node) = self.arena.get(id) else {
            return;
        };
        if id == marker {
            out.push((node.node_tab_index, Marked::Marker));
            return;
        }
        let disabled = disabled_above
            || node
                .enabled_state
                .as_ref()
                .is_some_and(|state| !state.get());
        if disabled && !self.is_descendant_of(marker, id) {
            return;
        }
        if let Some(policy) = node.node_traversal_scope {
            let mut child_entries = Vec::new();
            for &child in &node.children {
                self.collect_marked(child, marker, disabled, &mut child_entries);
            }
            sort_marked(&mut child_entries);
            out.push((node.node_tab_index, Marked::Scope(policy, child_entries)));
            return;
        }
        if !disabled && self.is_node_focusable(node) && self.tab_stop_effective(id) {
            out.push((node.node_tab_index, Marked::Stop(id)));
        }
        for &child in &node.children {
            self.collect_marked(child, marker, disabled, out);
        }
    }

    /// Cycle focus to the next/previous focusable widget (Tab/Shift-Tab),
    /// honoring nested **traversal scopes** (`FocusScope`).
    ///
    /// Builds a scope tree on demand (depth-first; `tab_index` scoped per
    /// scope), then walks it with [`navigate_scope`]. The root is an implicit
    /// `Cycle` scope (whole-tree last↔first wrap). A centered modal overlay
    /// folds into the same mechanism: its content subtree becomes the root
    /// `Cycle` scope, so Tab is confined to the modal.
    pub(super) fn cycle_focus(&mut self, reverse: bool, ops: &mut dyn crate::window::WindowOps) {
        let root_scope = self.focus_scope_root();
        // From a loaned context menu, Tab goes where it would from the widget
        // that lent focus. Landing on that widget again (the only stop) is the
        // menu handing focus back, as Escape does: no arrival by Tab, so a
        // field does not select its text.
        let from = self.tab_origin();
        let from_menu = from != self.focused;
        let mut step = navigate_scope(&root_scope, from, reverse, true);
        // The menu's own rows are stops of the window too: stepping from the
        // widget passes over them, as Tab out of the menu leaves it.
        if from_menu {
            let mut left = 64;
            while let StepResult::Found(id) = step
                && left > 0
                && self
                    .focus_lend
                    .is_some_and(|lend| self.is_in_lent_menu(id, lend))
            {
                step = navigate_scope(&root_scope, Some(id), reverse, true);
                left -= 1;
            }
        }
        let next = match step {
            StepResult::Found(next_id) => Some(next_id),
            // A single stop stays put, which from the menu is a step back to it.
            _ => from.filter(|_| from_menu),
        };
        if let Some(next_id) = next {
            let origin = if from_menu && Some(next_id) == from {
                crate::focus::FocusOrigin::Programmatic
            } else {
                crate::focus::FocusOrigin::Keyboard
            };
            self.focus_with_origin_ops(next_id, origin, &mut *ops);
        }
        // `Escaped` only reaches here for an empty tree (the root Cycle scope
        // wraps at its ends) — nothing to focus, so leave focus unchanged.
    }

    /// The tooltip entry whose content root is `id`, if any.
    fn tooltip_content_root(&self, id: WidgetId) -> Option<usize> {
        self.tooltips.iter().position(|e| e.content_id == id)
    }

    /// Place every **sticky** tooltip surface immediately after the entry
    /// holding its anchor, and leave every non-sticky one out entirely.
    ///
    /// Two rules, one place:
    ///
    /// * An *unpromoted* tip is informational. It appeared because the pointer
    ///   paused or focus arrived — not because the user asked to enter it — so
    ///   it takes no Tab stop, matching the ARIA tooltip pattern (its text
    ///   reaches assistive tech through the anchor's description instead).
    /// * A *promoted* one was earned, by a 2 s pointer dwell, a hold or the
    ///   tip's Focus action (never by a focus rest), and its whole point is
    ///   that its content is reachable. It belongs directly
    ///   after the control it describes, the way a disclosure's panel follows
    ///   its button — never at some position decided by arena insertion order.
    ///
    /// Anchors nested inside a traversal scope are handled by locating the
    /// top-level entry that *contains* the anchor, so the panel still lands
    /// immediately after that whole group rather than being dropped.
    fn splice_sticky_tooltips_after_anchors(&self, entries: &mut Vec<ScopeEntry>) {
        let sticky: Vec<(WidgetId, WidgetId)> = self
            .tooltips
            .iter()
            .filter(|e| e.is_sticky && e.overlay_id.is_some())
            .map(|e| (e.anchor_id, e.content_id))
            .collect();

        for (anchor_id, content_id) in sticky {
            let mut panel = Vec::new();
            self.collect_scope_entries(content_id, &mut panel);
            if panel.is_empty() {
                continue;
            }
            sort_scope_entries(&mut panel);

            // The anchor is often not itself the Tab stop: composing controls
            // (`Button`) keep focus on their outer node and attach the tip to
            // an inner body root, so resolve to the focusable that actually
            // appears in the cycle before looking for its entry.
            let stop = self
                .find_focusable_at_or_above(anchor_id)
                .unwrap_or(anchor_id);
            let at = entries
                .iter()
                .position(|entry| scope_entry_contains(entry, stop))
                // An anchor with no Tab stop above it at all (a plain container
                // that merely carries a tip) has no entry to follow; put the
                // panel at the end rather than dropping it, so its content
                // stays reachable.
                .map_or(entries.len(), |i| i + 1);

            for (offset, item) in panel.into_iter().enumerate() {
                entries.insert(at + offset, item);
            }
        }
    }

    /// Whether `id` participates in Tab traversal, honoring a `tab_stop`
    /// flag set anywhere on its ancestor chain. Walks up to the nearest
    /// node (including `id`) carrying an explicit `tab_stop` prop and
    /// returns its current value; defaults to `true` when no ancestor
    /// constrains it. This makes `set_tab_stop` on a composite control
    /// (whose focusable node is an inner leaf) govern the whole subtree —
    /// the basis of the roving-tabindex pattern in `Toolbar` / `TabBar`.
    pub(super) fn tab_stop_effective(&self, id: WidgetId) -> bool {
        let mut current = Some(id);
        while let Some(cur) = current {
            let Some(node) = self.arena.get(cur) else {
                break;
            };
            if let Some(prop) = node.tab_stop.as_ref() {
                return prop.get();
            }
            current = node.parent;
        }
        true
    }

    /// Check if a node is focusable (set via HandlerSet `.focusable(true)` in build).
    pub(super) fn is_node_focusable(&self, node: &crate::arena::WidgetNode) -> bool {
        node.node_focusable.unwrap_or(false)
    }

    /// Find the nearest focusable widget at or above the given ID.
    pub(super) fn find_focusable_at_or_above(&self, id: WidgetId) -> Option<WidgetId> {
        let mut current = Some(id);
        while let Some(current_id) = current {
            if let Some(node) = self.arena.get(current_id)
                && self.is_node_focusable(node)
            {
                return Some(current_id);
            }
            current = self.arena.parent(current_id);
        }
        None
    }

    /// Collect the traversal entries of the subtree rooted at `id`, in
    /// depth-first (document) order, into the current scope's `out` list.
    ///
    /// - A node carrying `node_traversal_scope` becomes a single
    ///   [`ScopeEntryKind::Scope`] — its descendants are collected into a *nested*
    ///   ordered list and the recursion does not flow past it at this level.
    ///   (The scope node itself is never a focusable; the `FocusScope` wrapper
    ///   forces `node_focusable = false`.)
    /// - Any other node that is focusable and an effective Tab stop becomes a
    ///   [`ScopeEntryKind::Focusable`].
    ///
    /// Disabled subtrees and dormant/destroyed nodes are skipped entirely, as
    /// in the previous flat collector. The `tab_stop` ancestor-walk
    /// (`tab_stop_effective`) is applied here at collection time rather than as
    /// a post-pass `retain`.
    fn collect_scope_entries(&self, id: WidgetId, out: &mut Vec<ScopeEntry>) {
        self.collect_scope_entries_with(id, out, true);
    }

    /// [`collect_scope_entries`](Self::collect_scope_entries), with the
    /// Tab-stop test made optional: `tab_stops == false` keeps every enabled
    /// focusable node in its Tab-order place, a Tab stop now or not.
    fn collect_scope_entries_with(&self, id: WidgetId, out: &mut Vec<ScopeEntry>, tab_stops: bool) {
        if !self.arena.is_active(id) {
            return;
        }
        let Some(node) = self.arena.get(id) else {
            return;
        };
        if node
            .enabled_state
            .as_ref()
            .map(|s| !s.get())
            .unwrap_or(false)
        {
            return;
        }
        // A closed Tab gate holds its whole subtree out of Tab traversal. The
        // listing that ignores Tab stops sees through it.
        if tab_stops && node.tab_gate.as_ref().is_some_and(|gate| !gate.get()) {
            return;
        }

        // A traversal-scope boundary: collect its subtree as an independent,
        // internally-ordered group; do not descend past it into `out`.
        if let Some(policy) = node.node_traversal_scope {
            let mut child_entries = Vec::new();
            for &child in &node.children {
                self.collect_scope_entries_with(child, &mut child_entries, tab_stops);
            }
            sort_scope_entries(&mut child_entries);
            out.push(ScopeEntry {
                tab_index: node.node_tab_index,
                kind: ScopeEntryKind::Scope(ScopeNode {
                    policy,
                    entries: child_entries,
                }),
            });
            return;
        }

        // A normal node: a Tab stop iff focusable and not tab_stop-suppressed.
        if self.is_node_focusable(node) && (!tab_stops || self.tab_stop_effective(id)) {
            out.push(ScopeEntry {
                tab_index: node.node_tab_index,
                kind: ScopeEntryKind::Focusable(id),
            });
        }
        for &child in &node.children {
            self.collect_scope_entries_with(child, out, tab_stops);
        }
    }

    /// Build the chain of strict ancestors of `id` (i.e. starting at
    /// the parent of `id`, walking up to a root). Returns an empty
    /// vector when `id` is `None` or has no parent. Used by the
    /// `focus_within` / `hover_within` chain-diff helpers.
    pub(super) fn strict_ancestors_of(&self, id: Option<WidgetId>) -> Vec<WidgetId> {
        let mut chain = Vec::new();
        if let Some(start) = id {
            let mut current = self.arena.parent(start);
            while let Some(parent) = current {
                chain.push(parent);
                current = self.arena.parent(parent);
            }
        }
        chain
    }

    /// Update every `focus_within_signal` whose owning node moved
    /// in or out of the focused widget's strict-ancestor chain
    /// between `old` and `new`. Strict ancestors only — the
    /// focused widget's own signal (if any) is never written.
    pub(crate) fn update_focus_within_signals(
        &mut self,
        old: Option<WidgetId>,
        new: Option<WidgetId>,
    ) {
        let old_chain = self.strict_ancestors_of(old);
        let new_chain = self.strict_ancestors_of(new);
        // Nodes leaving the chain → false.
        for &id in &old_chain {
            if !new_chain.contains(&id)
                && let Some(node) = self.arena.get(id)
                && let Some(sig) = node.focus_within_signal.clone()
            {
                sig.set(false);
            }
        }
        // Nodes entering the chain → true.
        for &id in &new_chain {
            if !old_chain.contains(&id)
                && let Some(node) = self.arena.get(id)
                && let Some(sig) = node.focus_within_signal.clone()
            {
                sig.set(true);
            }
        }
    }

    /// Inclusive ancestor chain of `id`: `id` itself, then its strict
    /// ancestors. Empty when `id` is `None`.
    pub(super) fn inclusive_ancestors_of(&self, id: Option<WidgetId>) -> Vec<WidgetId> {
        let mut chain = Vec::new();
        if let Some(start) = id {
            chain.push(start);
            chain.extend(self.strict_ancestors_of(Some(start)));
        }
        chain
    }

    /// Mirror of [`update_focus_within_signals`](Self::update_focus_within_signals)
    /// for `view_focus_signal`, using *inclusive* ancestor chains — so a node
    /// that is itself the focused widget (e.g. a data view holding focus
    /// directly) sees its own scope signal flip `true`.
    pub(crate) fn update_view_focus_signals(
        &mut self,
        old: Option<WidgetId>,
        new: Option<WidgetId>,
    ) {
        let old_chain = self.inclusive_ancestors_of(old);
        let new_chain = self.inclusive_ancestors_of(new);
        for &id in &old_chain {
            if !new_chain.contains(&id)
                && let Some(node) = self.arena.get(id)
                && let Some(sig) = node.view_focus_signal.clone()
            {
                sig.set(false);
            }
        }
        for &id in &new_chain {
            if !old_chain.contains(&id)
                && let Some(node) = self.arena.get(id)
                && let Some(sig) = node.view_focus_signal.clone()
            {
                sig.set(true);
            }
        }
    }

    /// Get-or-create the `view_focus_signal` on `node_id`, initialised to the
    /// node's current focus-containment (`focused` is `node_id` or a descendant).
    pub(crate) fn view_focus_signal_for(
        &mut self,
        node_id: WidgetId,
    ) -> crate::signal::Signal<bool> {
        if let Some(node) = self.arena.get(node_id)
            && let Some(sig) = node.view_focus_signal.clone()
        {
            return sig;
        }
        let active = self.inclusive_ancestors_of(self.focused).contains(&node_id);
        let sig = crate::signal::Signal::new(active);
        if let Some(node) = self.arena.get_mut(node_id) {
            node.view_focus_signal = Some(sig.clone());
        }
        sig
    }

    /// Reactive signal that is `true` when the nearest focusable ancestor of
    /// `node_id` (its "focus scope" — e.g. the enclosing data view) holds
    /// keyboard focus. With no focusable ancestor, returns a constant-`true`
    /// signal so selection renders active (the legacy behaviour for items
    /// outside any focus scope). Drives focus-aware selection in `StandardItem`.
    pub fn view_focus_active_for(&mut self, node_id: WidgetId) -> crate::signal::Signal<bool> {
        match self.find_focusable_at_or_above(node_id) {
            Some(scope) => self.view_focus_signal_for(scope),
            None => crate::signal::Signal::new(true),
        }
    }

    /// Push `node_id`'s focus scope onto the build-time scope stack (creating its
    /// `view_focus_signal` if absent) so descendants built before arena
    /// parenting is wired (docked / virtualized rows) still read the correct
    /// view focus. Pair with [`end_view_focus`](Self::end_view_focus).
    pub fn begin_view_focus(&mut self, node_id: WidgetId) -> crate::signal::Signal<bool> {
        let sig = self.view_focus_signal_for(node_id);
        self.view_focus_stack.push(sig.clone());
        sig
    }

    /// Pop the innermost focus scope pushed by [`begin_view_focus`](Self::begin_view_focus).
    pub fn end_view_focus(&mut self) {
        self.view_focus_stack.pop();
    }

    /// The innermost active build-time focus scope, if any.
    pub fn current_view_focus(&self) -> Option<crate::signal::Signal<bool>> {
        self.view_focus_stack.last().cloned()
    }

    /// Single point of mutation for the hovered widget. Writes it onto the
    /// **hover owner**'s entry in the pointer table and updates the
    /// externally-observable Signal so debug tooling (the inspector's hover
    /// tooltip) doesn't have to poll.
    ///
    /// Hover is hover-owner-only, so this is a no-op on the table side when no
    /// hovering-capable pointer is live — a touch-only device has nothing that
    /// hovers, and writing a contact's target here would make every hover
    /// affordance fire on tap. The signal is still kept honest.
    ///
    /// Does **not** call `update_hover_within_signals` — call sites remain in
    /// charge of dispatching enter/leave because some sites (e.g. post-layout
    /// hover recovery) intentionally skip it.
    pub(crate) fn set_hovered(&mut self, value: Option<WidgetId>) {
        if let Some(entry) = self.pointers.hover_owner_mut() {
            entry.hovered = value;
        }
        if self.hovered_signal.get() != value {
            self.hovered_signal.set(value);
        }
    }

    /// Single point of mutation for `self.focused`. Mirror of
    /// `set_hovered` for the focused chain. Drives the inspector's
    /// Focus tab without requiring the tab to poll, and records the new
    /// focus as the remembered focus of its innermost focus region. Does not touch
    /// `focus_origin` or focus-within signals — call sites remain
    /// responsible for those (the bookkeeping varies by mutation
    /// path, e.g. focus loss vs. arena destruction).
    pub(crate) fn set_focused(&mut self, value: Option<WidgetId>) {
        self.focused = value;
        // The focus F6 comes back to in the region it is in.
        if let Some(focused) = value {
            self.remember_region_focus(focused);
        }
        if self.focused_signal.get() != value {
            self.focused_signal.set(value);
        }
    }

    /// Mirror of [`update_focus_within_signals`](Self::update_focus_within_signals)
    /// for the hovered chain.
    pub(crate) fn update_hover_within_signals(
        &mut self,
        old: Option<WidgetId>,
        new: Option<WidgetId>,
    ) {
        let old_chain = self.strict_ancestors_of(old);
        let new_chain = self.strict_ancestors_of(new);
        // Record the chain on the hover owner's entry: it is the pointer that
        // put those signals to `true`, so it is the one whose teardown (and
        // whose post-rebuild scrub) has to know about them.
        if let Some(entry) = self.pointers.hover_owner_mut() {
            entry.hover_within = new_chain.clone();
        }
        for &id in &old_chain {
            if !new_chain.contains(&id)
                && let Some(node) = self.arena.get(id)
                && let Some(sig) = node.hover_within_signal.clone()
            {
                sig.set(false);
            }
        }
        for &id in &new_chain {
            if !old_chain.contains(&id)
                && let Some(node) = self.arena.get(id)
                && let Some(sig) = node.hover_within_signal.clone()
            {
                sig.set(true);
            }
        }
    }
}

/// How a focus request picks its target, kept with a request that had to wait
/// for a dormant node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusRequestMode {
    /// The named node itself when it can take focus, else its first Tab stop,
    /// else the named node anyway (`WidgetTree::focus`, `BuildContext::focus`).
    /// See `WidgetTree::exact_focus_target`.
    Exact,
    /// The named node's first focusable descendant, or the node itself when it
    /// has none (`EventContext::request_focus`).
    SelfOrDescendant,
    /// The first focusable descendant only; nothing when there is none
    /// (`EventContext::request_focus_into`, `BuildContext::focus_into`).
    Into,
}

/// The focus a widget lent to a context menu opened for it (or for a part of it,
/// such as a data view's row), while the menu holds it.
///
/// The widget's focus loss says so
/// ([`EventContext::focus_lost_to_own_menu`](crate::widget::EventContext::focus_lost_to_own_menu)),
/// and the loan ends when focus leaves the menu: back to the widget, or, by way
/// of the widget, anywhere else (`WidgetTree::end_focus_lend`). That is what
/// lets a field keep its edit through its own Cut, Copy and Paste.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FocusLend {
    /// The widget that had focus when the menu opened.
    owner: WidgetId,
    /// The menu's overlay.
    menu: crate::overlay::OverlayId,
}

/// A focus request whose target was dormant when it was made. See
/// `WidgetTree::pending_focus_request`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PendingFocusRequest {
    id: WidgetId,
    mode: FocusRequestMode,
}

// ─── Traversal scope tree ────────────────────────────────────────────────
//
// `cycle_focus` builds a transient tree of these on each Tab press. A
// `ScopeNode` is an ordered list of `ScopeEntry`s; an entry is either a
// focusable leaf or a nested `ScopeNode`. Within a node, entries are ordered
// by `tab_index` (scoped — only compared among siblings) then DFS order.
// `navigate_scope` walks this tree, applying each scope's `policy` at its ends.

/// One member of a traversal scope: a focusable leaf or a nested scope, plus
/// the `tab_index` used to position it among its siblings (`None` sorts last,
/// preserving DFS order).
struct ScopeEntry {
    tab_index: Option<i32>,
    kind: ScopeEntryKind,
}

enum ScopeEntryKind {
    Focusable(WidgetId),
    Scope(ScopeNode),
}

/// An ordered group of entries with a boundary policy.
struct ScopeNode {
    policy: crate::focus::TraversalScopePolicy,
    entries: Vec<ScopeEntry>,
}

/// Outcome of stepping within a scope.
enum StepResult {
    /// Focus should move to this widget.
    Found(WidgetId),
    /// Tab ran off this scope's end and the policy permits leaving — the
    /// caller (parent scope) should continue stepping from this scope's slot.
    /// Never produced by a `Cycle` scope or the root scope (they wrap).
    Escaped,
}

/// Whether a scope wraps (vs. lets focus escape) when Tab hits its boundary.
/// The root scope always wraps; otherwise only `Cycle` scopes do.
fn scope_wraps(policy: crate::focus::TraversalScopePolicy, is_root: bool) -> bool {
    is_root || matches!(policy, crate::focus::TraversalScopePolicy::Cycle)
}

/// Sort entries by scoped `tab_index`: `Some` before `None` (ascending);
/// stable, so the DFS order is preserved within each group.
fn sort_scope_entries(entries: &mut [ScopeEntry]) {
    entries.sort_by(|a, b| match (a.tab_index, b.tab_index) {
        (Some(ia), Some(ib)) => ia.cmp(&ib),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
}

/// Whether the focused widget `f` lies anywhere within `entry`.
fn scope_entry_contains(entry: &ScopeEntry, f: WidgetId) -> bool {
    match &entry.kind {
        ScopeEntryKind::Focusable(id) => *id == f,
        ScopeEntryKind::Scope(child) => child.entries.iter().any(|e| scope_entry_contains(e, f)),
    }
}

/// First focusable when entering `scope` from its leading (forward) or
/// trailing (reverse) edge, descending into nested scopes and skipping empty
/// ones. `None` if the scope holds no focusable members.
fn enter_scope_edge(scope: &ScopeNode, reverse: bool) -> Option<WidgetId> {
    let n = scope.entries.len();
    for k in 0..n {
        let idx = if reverse { n - 1 - k } else { k };
        match &scope.entries[idx].kind {
            ScopeEntryKind::Focusable(id) => return Some(*id),
            ScopeEntryKind::Scope(child) => {
                if let Some(id) = enter_scope_edge(child, reverse) {
                    return Some(id);
                }
            }
        }
    }
    None
}

/// Move focus to the next/previous focusable within `scope`, recursing into
/// the nested scope that currently holds focus before stepping to siblings.
/// `is_root` marks the implicit top scope (always wraps, never escapes).
fn navigate_scope(
    scope: &ScopeNode,
    focused: Option<WidgetId>,
    reverse: bool,
    is_root: bool,
) -> StepResult {
    if scope.entries.is_empty() {
        return StepResult::Escaped;
    }

    let cur = focused.and_then(|f| {
        scope
            .entries
            .iter()
            .position(|e| scope_entry_contains(e, f))
    });

    let from = match cur {
        None => {
            // Focus is not in this scope (root with nothing focused, or the
            // focused widget was destroyed): enter from the edge.
            return match enter_scope_edge(scope, reverse) {
                Some(id) => StepResult::Found(id),
                None => StepResult::Escaped,
            };
        }
        Some(i) => i,
    };

    // Focus is inside a nested scope: try to advance within it first.
    // (Escaped — fall through and step to the sibling after this scope.)
    if let ScopeEntryKind::Scope(child) = &scope.entries[from].kind
        && let StepResult::Found(id) = navigate_scope(child, focused, reverse, false)
    {
        return StepResult::Found(id);
    }

    step_to_sibling(scope, from, reverse, is_root)
}

/// One entry of the walk [`WidgetTree::enabled_stop_around`] makes.
enum Marked {
    /// An enabled Tab stop.
    Stop(WidgetId),
    /// The disabled node focus has to leave.
    Marker,
    /// A traversal scope, with its entries.
    Scope(
        crate::focus::TraversalScopePolicy,
        Vec<(Option<i32>, Marked)>,
    ),
}

/// [`sort_scope_entries`] for the marked walk.
fn sort_marked(entries: &mut [(Option<i32>, Marked)]) {
    entries.sort_by(|a, b| match (a.0, b.0) {
        (Some(ia), Some(ib)) => ia.cmp(&ib),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
}

fn marked_holds_marker(entry: &Marked) -> bool {
    match entry {
        Marked::Stop(_) => false,
        Marked::Marker => true,
        Marked::Scope(_, entries) => entries.iter().any(|(_, e)| marked_holds_marker(e)),
    }
}

/// The entries of the innermost `Cycle` scope holding the marker, or `None`
/// when no nested `Cycle` scope holds it (the caller's own scope applies).
fn innermost_cycle_holding_marker(
    entries: &[(Option<i32>, Marked)],
) -> Option<&[(Option<i32>, Marked)]> {
    entries.iter().find_map(|(_, entry)| match entry {
        Marked::Scope(policy, inner) if marked_holds_marker(entry) => {
            innermost_cycle_holding_marker(inner).or_else(|| {
                matches!(policy, crate::focus::TraversalScopePolicy::Cycle)
                    .then_some(inner.as_slice())
            })
        }
        _ => None,
    })
}

/// The walk in order, each Tab stop as `Some`, the marker as `None`.
fn flatten_marked(entries: &[(Option<i32>, Marked)], out: &mut Vec<Option<WidgetId>>) {
    for (_, entry) in entries {
        match entry {
            Marked::Stop(id) => out.push(Some(*id)),
            Marked::Marker => out.push(None),
            Marked::Scope(_, inner) => flatten_marked(inner, out),
        }
    }
}

/// Step from entry `from` to the next/previous *non-empty* sibling, applying
/// the boundary policy (wrap vs. escape) and entering the chosen entry from
/// its near edge. Bounded to one full lap.
fn step_to_sibling(scope: &ScopeNode, from: usize, reverse: bool, is_root: bool) -> StepResult {
    let n = scope.entries.len();
    let mut idx = from;
    for _ in 0..n {
        let next = if reverse {
            if idx == 0 {
                if scope_wraps(scope.policy, is_root) {
                    n - 1
                } else {
                    return StepResult::Escaped;
                }
            } else {
                idx - 1
            }
        } else if idx + 1 >= n {
            if scope_wraps(scope.policy, is_root) {
                0
            } else {
                return StepResult::Escaped;
            }
        } else {
            idx + 1
        };

        match &scope.entries[next].kind {
            ScopeEntryKind::Focusable(id) => return StepResult::Found(*id),
            ScopeEntryKind::Scope(child) => {
                if let Some(id) = enter_scope_edge(child, reverse) {
                    return StepResult::Found(id);
                }
                // Empty nested scope: keep stepping past it.
                idx = next;
            }
        }
    }
    StepResult::Escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_widgets::FillWidget;
    use crate::widget_builder::WidgetBuilder;

    /// **A reveal walks the rect's owner's ancestors, not the asker's.**
    ///
    /// The default — walk from whoever handled the event — is right whenever a widget
    /// reveals something inside itself, and silently wrong the moment the rect belongs
    /// elsewhere. A find banner's Next button sits *beside* the scrolling page, so a walk
    /// from the button climbs out through the banner and never meets the scroll container
    /// the match is in: the match is selected, the counter moves, and the viewport does
    /// not follow. Naming the owner is what fixes that, and this pins both halves.
    #[test]
    fn a_reveal_walks_the_ancestors_of_whoever_owns_the_rect() {
        use crate::event::{EventResponse, ScrollAlign, ScrollMotion};
        use std::cell::Cell;
        use std::rc::Rc;

        let asked = Rc::new(Cell::new(0usize));
        let mut tree = WidgetTree::new();
        // A clipping container that records every reveal it is asked for.
        let viewport = {
            let asked = asked.clone();
            tree.add(
                // `on_scroll` first: `clips_children` is also a `Widget` trait *method*,
                // so calling it on the bare widget resolves to the getter.
                FillWidget::new()
                    .on_scroll(move |event, _ctx| {
                        if matches!(event, WidgetEvent::ScrollIntoView { .. }) {
                            asked.set(asked.get() + 1);
                        }
                        EventResponse::Ignored
                    })
                    .clips_children(true),
            )
        };
        let inside = tree.add_child(viewport, FillWidget::new());
        // The "button": a sibling of the viewport, not a descendant — the banner's shape.
        let button = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(400.0, 300.0));

        // Far below the viewport, so a container that hears about it must scroll.
        let target = Rect::new(0.0, 5_000.0, 10.0, 10.0);
        let mut ops = crate::window::NoopWindowOps;

        tree.scroll_rect_into_view(
            button,
            target,
            0.0,
            ScrollAlign::Minimal,
            ScrollMotion::Instant,
            &mut ops,
        );
        assert_eq!(
            asked.get(),
            0,
            "walking from the asker never reaches a viewport it is not inside"
        );

        tree.scroll_rect_into_view(
            inside,
            target,
            0.0,
            ScrollAlign::Minimal,
            ScrollMotion::Instant,
            &mut ops,
        );
        assert_eq!(
            asked.get(),
            1,
            "walking from the rect's owner reaches the viewport enclosing it"
        );
    }

    /// A `clips_children` container around `child`, recording every reveal it
    /// is asked for and the rectangle it was asked with.
    fn recorder(
        tree: &mut WidgetTree,
        child: WidgetId,
        seen: std::rc::Rc<std::cell::RefCell<Vec<Rect>>>,
    ) -> WidgetId {
        use crate::event::EventResponse;
        use crate::test_widgets::StackWidget;
        tree.add(
            StackWidget::new()
                .child(child)
                .on_scroll(move |event, _ctx| {
                    if let WidgetEvent::ScrollIntoView { target_bounds, .. } = event {
                        seen.borrow_mut().push(*target_bounds);
                    }
                    EventResponse::Ignored
                })
                .clips_children(true),
        )
    }

    /// **The reveal walk crosses a content transform.**
    ///
    /// A `SceneView` is a fixed viewport over content in a coordinate system of
    /// its own: a card at scene (100, 100) keeps arena bounds of (100, 100)
    /// however far the camera has panned. The walk used to compare that
    /// rectangle directly against the view's *window* viewport and conclude
    /// there was nothing to reveal — which is why focus-follow inside an
    /// embedded editor never fired at a non-zero pan, and why anything further
    /// out then received a rectangle from a coordinate system it had never
    /// heard of.
    #[test]
    fn a_reveal_projects_the_rect_as_it_climbs_out_of_a_content_transform() {
        use crate::event::{ScrollAlign, ScrollMotion};
        use std::cell::RefCell;
        use std::rc::Rc;
        use teksilo_canvas::Transform2D;

        let outer_seen: Rc<RefCell<Vec<Rect>>> = Rc::new(RefCell::new(Vec::new()));
        let view_seen: Rc<RefCell<Vec<Rect>>> = Rc::new(RefCell::new(Vec::new()));

        let mut tree = WidgetTree::new();
        let card = tree.add(FillWidget::new());
        let view = recorder(&mut tree, card, view_seen.clone());
        let _outer = recorder(&mut tree, view, outer_seen.clone());
        tree.layout(SizeProposal::exact(400.0, 300.0));
        // The camera: panned 90 px left, so scene x = 100 paints at window
        // x = 10 — inside the viewport, and not where the arena says it is.
        tree.set_content_transform(view, Transform2D::translate(-90.0, 0.0));

        let card_rect = Rect::new(100.0, 100.0, 50.0, 50.0);
        let mut ops = crate::window::NoopWindowOps;
        tree.scroll_rect_into_view(
            card,
            card_rect,
            0.0,
            ScrollAlign::Minimal,
            ScrollMotion::Instant,
            &mut ops,
        );

        assert!(
            view_seen.borrow().is_empty(),
            "the card paints at window x = 10, inside the 400×300 viewport — \
             comparing its scene rect against the viewport is what used to \
             produce a spurious verdict here, in either direction"
        );
        assert!(
            outer_seen.borrow().is_empty(),
            "and nothing outside it has a reason to scroll either"
        );

        // Now pan so the card is genuinely off-screen to the left. Its arena
        // bounds have not moved — only the camera has — so a walk that ignores
        // the transform still sees a card at (100, 100) and does nothing.
        tree.set_content_transform(view, Transform2D::translate(-600.0, 0.0));
        tree.scroll_rect_into_view(
            card,
            card_rect,
            0.0,
            ScrollAlign::Minimal,
            ScrollMotion::Instant,
            &mut ops,
        );
        assert_eq!(
            view_seen.borrow().as_slice(),
            &[card_rect],
            "the view is asked to reveal the card, in the view's own content \
             space — the space `SceneView::ensure_visible` takes by signature"
        );
        assert_eq!(
            outer_seen.borrow().as_slice(),
            &[Rect::new(-500.0, 100.0, 50.0, 50.0)],
            "and everything further out is asked in window space, which is the \
             only space it can compare against its own viewport"
        );
    }

    /// The control for the test above: with no transform in the chain the walk
    /// is unchanged, which is the case the whole rest of the framework is.
    #[test]
    fn a_reveal_with_no_transform_in_the_chain_passes_the_rect_through() {
        use crate::event::{ScrollAlign, ScrollMotion};
        use std::cell::RefCell;
        use std::rc::Rc;

        let seen: Rc<RefCell<Vec<Rect>>> = Rc::new(RefCell::new(Vec::new()));
        let mut tree = WidgetTree::new();
        let inside = tree.add(FillWidget::new());
        let _viewport = recorder(&mut tree, inside, seen.clone());
        tree.layout(SizeProposal::exact(400.0, 300.0));

        let target = Rect::new(0.0, 5_000.0, 10.0, 10.0);
        let mut ops = crate::window::NoopWindowOps;
        tree.scroll_rect_into_view(
            inside,
            target,
            0.0,
            ScrollAlign::Minimal,
            ScrollMotion::Instant,
            &mut ops,
        );
        assert_eq!(seen.borrow().as_slice(), &[target]);
    }

    #[test]
    fn focus_widget() {
        let mut tree = WidgetTree::new();
        let widget = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(100.0, 50.0));
        tree.focus(widget);
        assert_eq!(tree.focused(), Some(widget));
    }

    #[test]
    fn focus_change() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new());
        let b = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(100.0, 50.0));
        tree.focus(a);
        assert_eq!(tree.focused(), Some(a));
        tree.focus(b);
        assert_eq!(tree.focused(), Some(b));
    }

    /// A container that rebuilds its focusable children whenever `epoch` bumps
    /// — the shape of every data-driven view: a `ListView` on a model update, a
    /// popover re-scanning its content when it opens.
    #[derive(Debug)]
    struct RebuildingRows {
        epoch: crate::signal::Signal<u64>,
        rows: Vec<WidgetId>,
    }

    impl Widget for RebuildingRows {
        fn build(&mut self, ctx: &mut crate::build_context::BuildContext) -> Vec<WidgetId> {
            let sid = ctx.self_id();
            let reg = ctx.binding_registry();
            self.epoch
                .bind_to(sid, reg, crate::binding::BindingLevel::Rebuild);
            self.rows = (0..3)
                .map(|_| ctx.add(FillWidget::new().focusable()))
                .collect();
            self.rows.clone()
        }

        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> crate::widget::LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }

        fn children(&self) -> Vec<WidgetId> {
            self.rows.clone()
        }
    }

    /// A rebuild must keep focus **inside the subtree that owned it**.
    ///
    /// A rebuild destroys its children and allocates fresh `WidgetId`s, so the
    /// focused node dies. Dropping focus to `None` there (what
    /// `revalidate_interaction_state` does with any dead focus) kicks the user
    /// clean out of the widget they were in — most visibly, a popover that
    /// refreshes its content when it opens would throw away the very row the
    /// popover had just focused, and the menu would come up with no keyboard
    /// focus at all: no arrow keys, no Enter.
    #[test]
    fn a_rebuild_keeps_focus_inside_the_subtree_that_had_it() {
        let mut tree = WidgetTree::new();
        let epoch = crate::signal::Signal::new(0u64);
        let root = tree.add(RebuildingRows {
            epoch: epoch.clone(),
            rows: Vec::new(),
        });
        tree.layout(SizeProposal::exact(100.0, 60.0));

        let first_row = tree
            .first_focusable_descendant(root)
            .expect("the rows are focusable");
        tree.focus(first_row);
        assert_eq!(tree.focused(), Some(first_row));

        // Rebuild: every row is destroyed and re-allocated.
        epoch.set(1);
        tree.layout(SizeProposal::exact(100.0, 60.0));

        let focused = tree
            .focused()
            .expect("a rebuild must not drop focus out of the rebuilt subtree");
        assert_ne!(
            focused, first_row,
            "the old row is dead — focus must have moved to a freshly built one"
        );
        assert!(
            tree.is_descendant_of(focused, root),
            "focus must land back inside the rebuilt subtree"
        );
        assert!(tree.is_active(focused), "the focused node must be live");
    }

    /// The restore lands where focus was, not on the first focusable: focus on
    /// the third row comes back to the third row, and the widget hears that it
    /// was put back (`Restored`), not that something moved it.
    ///
    /// It used to land on the rebuilt subtree's first focusable whatever the
    /// user had been in, so typing after a rebuild of a form went on in its
    /// first field.
    #[test]
    fn a_rebuild_restores_focus_to_the_position_it_had() {
        let mut tree = WidgetTree::new();
        let epoch = crate::signal::Signal::new(0u64);
        let root = tree.add(RebuildingRows {
            epoch: epoch.clone(),
            rows: Vec::new(),
        });
        tree.layout(SizeProposal::exact(100.0, 60.0));
        let third = tree.children(root)[2];
        tree.focus(third);

        epoch.set(1);
        tree.layout(SizeProposal::exact(100.0, 60.0));

        let rows = tree.children(root);
        assert_ne!(rows[2], third, "precondition: the rows were rebuilt");
        assert_eq!(tree.focused(), Some(rows[2]), "the third row again");
        assert_eq!(
            tree.focus_origin(),
            Some(crate::focus::FocusOrigin::Restored)
        );
    }

    /// The restore is scoped: a rebuild that did *not* own focus must leave
    /// focus exactly where it was, rather than yanking it into the rebuilt
    /// subtree. Otherwise any background list update would steal the caret out
    /// of whatever the user was typing in.
    #[test]
    fn a_rebuild_elsewhere_does_not_steal_focus() {
        let mut tree = WidgetTree::new();
        let epoch = crate::signal::Signal::new(0u64);
        let outsider = tree.add(FillWidget::new().focusable());
        let _rows = tree.add(RebuildingRows {
            epoch: epoch.clone(),
            rows: Vec::new(),
        });
        tree.layout(SizeProposal::exact(100.0, 60.0));

        tree.focus(outsider);
        assert_eq!(tree.focused(), Some(outsider));

        epoch.set(1);
        tree.layout(SizeProposal::exact(100.0, 60.0));

        assert_eq!(
            tree.focused(),
            Some(outsider),
            "a rebuild that never held focus must not pull focus into itself"
        );
    }

    /// A reconciling container: it builds its groups once and re-attaches the
    /// same ones on every later build, the shape of a toast host keeping one
    /// surface per live toast, or a tab widget keeping its pages.
    #[derive(Debug)]
    struct KeepingGroups {
        epoch: crate::signal::Signal<u64>,
        group_epochs: Vec<crate::signal::Signal<u64>>,
        groups: Vec<WidgetId>,
    }

    impl Widget for KeepingGroups {
        fn build(&mut self, ctx: &mut crate::build_context::BuildContext) -> Vec<WidgetId> {
            let sid = ctx.self_id();
            let reg = ctx.binding_registry();
            self.epoch
                .bind_to(sid, reg, crate::binding::BindingLevel::Rebuild);
            if self.groups.is_empty() {
                self.groups = self
                    .group_epochs
                    .iter()
                    .map(|epoch| {
                        ctx.add(RebuildingRows {
                            epoch: epoch.clone(),
                            rows: Vec::new(),
                        })
                    })
                    .collect();
            }
            self.groups.clone()
        }

        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> crate::widget::LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }

        fn children(&self) -> Vec<WidgetId> {
            self.groups.clone()
        }

        fn preserves_children_on_rebuild(&self) -> bool {
            true
        }
    }

    /// When the focused node dies in a rebuild, focus goes back into the
    /// **innermost** ancestor that survived it, not into the outermost root
    /// that was rebuilt.
    ///
    /// A reconciling container keeps its children across its own rebuild, so
    /// the group that held focus is still there when one of its rows is
    /// replaced. Restoring into the container's first focusable descendant
    /// put a keyboard user in the *first* group whatever group they were in:
    /// in a toast stack that is the oldest toast, so a reader on the Cancel
    /// of a progress toast was thrown onto another toast at every step.
    #[test]
    fn a_rebuild_restores_focus_into_the_innermost_ancestor_that_survived() {
        let mut tree = WidgetTree::new();
        let epoch = crate::signal::Signal::new(0u64);
        let group_epochs = vec![
            crate::signal::Signal::new(0u64),
            crate::signal::Signal::new(0u64),
        ];
        let root = tree.add(KeepingGroups {
            epoch: epoch.clone(),
            group_epochs: group_epochs.clone(),
            groups: Vec::new(),
        });
        tree.layout(SizeProposal::exact(100.0, 60.0));

        let groups = tree.children(root);
        let second_group = groups[1];
        let row = tree
            .first_focusable_descendant(second_group)
            .expect("the second group's rows are focusable");
        tree.focus(row);

        // The container and the second group rebuild in the same pass: the
        // group survives (the container re-attaches it), the row does not.
        epoch.set(1);
        group_epochs[1].set(1);
        tree.layout(SizeProposal::exact(100.0, 60.0));

        assert_eq!(
            tree.children(root),
            groups,
            "the container kept both groups (the premise of this test)"
        );
        let focused = tree.focused().expect("focus must not be dropped");
        assert_ne!(focused, row, "the old row is dead");
        assert!(
            tree.is_descendant_of(focused, second_group),
            "focus must land back in the group that held it, the innermost \
             ancestor that survived, not in the first group of the container"
        );
    }

    #[test]
    fn first_focusable_descendant_prefers_first_focusable_child() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let _not_focusable = tree.add(FillWidget::new());
        let b = tree.add(FillWidget::new().focusable());
        let root = tree.add(crate::test_widgets::StackWidget::new().child(a).child(b));
        tree.layout(SizeProposal::exact(100.0, 50.0));

        assert_eq!(tree.first_focusable_descendant(root), Some(a));
    }

    #[test]
    fn tab_cycles_through_focusable_widgets() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let b = tree.add(FillWidget::new().focusable());
        let c = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        assert_eq!(tree.focused(), None);

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(a));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(b));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(c));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(a));
    }

    #[test]
    fn tab_stop_on_composite_excludes_focusable_descendant() {
        // The roving-tabindex case: a composite control (here a StackWidget
        // standing in for ComboBox / IconButton) carries the `tab_stop` flag
        // on its composing node, but its real focusable node is an inner
        // leaf. Suppressing the composite must remove that leaf from Tab.
        let mut tree = WidgetTree::new();
        let leaf = tree.add(FillWidget::new().focusable());
        let composite = tree.add(crate::test_widgets::StackWidget::new().child(leaf));
        let other = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        tree.set_tab_stop(composite, false);

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(
            tree.focused(),
            Some(other),
            "Tab must skip the suppressed composite's inner leaf"
        );
        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(
            tree.focused(),
            Some(other),
            "only the un-suppressed control participates in Tab"
        );

        // Re-enabling the composite brings its inner leaf back into Tab.
        tree.set_tab_stop(composite, true);
        tree.set_focused(None);
        tree.press_key(Key::Tab, Modifiers::NONE);
        let first = tree.focused();
        tree.press_key(Key::Tab, Modifiers::NONE);
        let second = tree.focused();
        assert_ne!(
            first, second,
            "with the composite re-enabled, Tab visits both controls"
        );
    }

    #[test]
    fn shift_tab_cycles_backwards() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let b = tree.add(FillWidget::new().focusable());
        let c = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(a));

        tree.press_key(Key::Tab, Modifiers::SHIFT);
        assert_eq!(tree.focused(), Some(c));

        tree.press_key(Key::Tab, Modifiers::SHIFT);
        assert_eq!(tree.focused(), Some(b));
    }

    #[test]
    fn tab_skips_non_focusable_widgets() {
        let mut tree = WidgetTree::new();
        let _not_focusable = tree.add(FillWidget::new());
        let a = tree.add(FillWidget::new().focusable());
        let _also_not = tree.add(FillWidget::new());
        let b = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(a));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(b));
    }

    /// `focus` is a command, not a query: it moves focus to the node it is
    /// handed without asking whether traversal could ever land there.
    ///
    /// This is why a test claiming **keyboard reachability** has to read the
    /// traversal graph — `tab_stops_within` — rather than focus its subject and
    /// press a key. The latter is green for a control no keyboard user can
    /// reach, which is how a widget once lost `focusable(true)` with all six of
    /// its tests still passing. If this behaviour ever grows a guard, the
    /// reachability recipe in `docs/a11y/non-drag-alternatives.md` and the
    /// comments citing it are what to revisit.
    #[test]
    fn focus_does_not_check_that_the_node_is_focusable() {
        let mut tree = WidgetTree::new();
        let inert = tree.add(FillWidget::new()); // no `.focusable()`
        tree.layout(SizeProposal::exact(100.0, 50.0));
        assert!(
            tree.tab_stops_within(inert).is_empty(),
            "the subject has to be unreachable for the point to be made"
        );

        tree.focus(inert);
        assert_eq!(
            tree.focused(),
            Some(inert),
            "focus lands on a node Tab traversal can never offer"
        );
    }

    #[test]
    fn tab_focus_has_keyboard_origin() {
        let mut tree = WidgetTree::new();
        tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(
            tree.focus_origin(),
            Some(crate::focus::FocusOrigin::Keyboard)
        );
    }

    #[test]
    fn tab_skips_focusable_inside_disabled_ancestor() {
        use crate::signal::Signal;
        use crate::test_widgets::StackWidget;

        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let inner = tree.add(FillWidget::new().focusable());
        let disabled_container = tree.add(StackWidget::new().child(inner));
        let c = tree.add(FillWidget::new().focusable());
        tree.enabled_when(disabled_container, Signal::new(false));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(a));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(
            tree.focused(),
            Some(c),
            "tab should skip the focusable widget nested inside the disabled container"
        );
    }

    #[test]
    fn dormant_widget_not_in_focus_cycle() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let b = tree.add(FillWidget::new().focusable());
        let c = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.focus(a);
        tree.set_dormant(b);

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(c));
    }

    /// Parking a focused widget dormant (Switcher / `visible_when`) must
    /// deliver `FocusLost` so the widget clears local focus state. Without
    /// that, a rich-text editor keeps `has_focus` and schedules caret wakes
    /// forever — the multi-tab CPU creep Skribisto hit on rapid tab switches.
    #[test]
    fn revalidate_delivers_focus_lost_when_focused_widget_goes_dormant() {
        use std::cell::Cell;
        use std::rc::Rc;

        let lost = Rc::new(Cell::new(0_u32));
        let gained = Rc::new(Cell::new(0_u32));
        let lost_c = lost.clone();
        let gained_c = gained.clone();

        let mut tree = WidgetTree::new();
        let editor = tree.add(
            FillWidget::new()
                .focusable()
                .on_focus(move |is_gained, _ctx| {
                    if is_gained {
                        gained_c.set(gained_c.get() + 1);
                    } else {
                        lost_c.set(lost_c.get() + 1);
                    }
                }),
        );
        let _other = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.focus(editor);
        assert_eq!(tree.focused(), Some(editor));
        assert_eq!(gained.get(), 1, "focus() delivers FocusGained");
        assert_eq!(lost.get(), 0);

        // Park the focused editor dormant — the Switcher / tab-switch path.
        tree.set_dormant(editor);
        // Revalidate is what layout runs after the visibility pass.
        let mut noop = crate::window::NoopWindowOps;
        tree.revalidate_interaction_state(&mut noop);

        assert_eq!(
            tree.focused(),
            None,
            "tree focus must clear when the target is dormant"
        );
        assert_eq!(
            lost.get(),
            1,
            "FocusLost must reach the dormant widget so it can clear has_focus / caret blink"
        );
    }

    #[test]
    fn tab_cycles_focus_in_tree_order() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let b = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 80.0));

        tree.focus(a);
        assert_eq!(tree.focused(), Some(a));

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(tree.focused(), Some(b));

        tree.press_key(Key::Tab, Modifiers::SHIFT);
        assert_eq!(tree.focused(), Some(a));
    }

    #[test]
    fn focus_survives_theme_switch() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let _b = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 80.0));

        tree.focus(a);
        assert_eq!(tree.focused(), Some(a));

        tree.set_theme(crate::presets::intui::dark());
        tree.layout(SizeProposal::exact(200.0, 80.0));

        assert_eq!(
            tree.focused(),
            Some(a),
            "theme switch must not clobber focus"
        );
    }

    #[test]
    fn focus_survives_locale_switch() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 80.0));

        tree.focus(a);
        tree.set_locale("fr-FR".to_string());
        tree.layout(SizeProposal::exact(200.0, 80.0));

        assert_eq!(
            tree.focused(),
            Some(a),
            "locale switch must not clobber focus"
        );
    }

    // ── focus_within / hover_within ─────────────────────────────

    #[test]
    fn focus_within_flips_when_descendant_takes_focus() {
        use crate::signal::Signal;
        use crate::test_widgets::StackWidget;
        use crate::widget_builder::WidgetBuilder;

        let halo = Signal::new(false);

        let mut tree = WidgetTree::new();
        let leaf = tree.add(FillWidget::new().focusable());
        let mid = tree.add(StackWidget::new().child(leaf));
        let _outer = tree.add(StackWidget::new().child(mid).focus_within(halo.clone()));

        tree.layout(SizeProposal::exact(100.0, 50.0));
        assert!(!halo.get(), "no focus yet → signal is false");

        tree.focus(leaf);
        assert!(halo.get(), "leaf now focused, outer is its strict ancestor");
    }

    #[test]
    fn focus_within_strict_ancestors_only() {
        // A widget that is itself focused must NOT see its own
        // focus_within signal flipped to true.
        use crate::signal::Signal;
        use crate::widget_builder::WidgetBuilder;

        let halo = Signal::new(false);

        let mut tree = WidgetTree::new();
        let widget = tree.add(FillWidget::new().focusable().focus_within(halo.clone()));
        tree.layout(SizeProposal::exact(100.0, 50.0));
        tree.focus(widget);

        assert!(
            !halo.get(),
            "focusing the widget itself must not set its own focus_within"
        );
    }

    #[test]
    fn view_focus_active_is_inclusive_for_the_view_itself() {
        // A non-focusable item inside a focusable "view" reads the view's scope
        // focus: true when the view OR a descendant holds focus (inclusive),
        // unlike `focus_within` (strict descendants only). This is what powers
        // focus-aware selection — the data view holds focus directly, yet its
        // selected rows must still render "active".
        use crate::test_widgets::StackWidget;
        use crate::widget_builder::WidgetBuilder;

        let mut tree = WidgetTree::new();
        let item = tree.add(FillWidget::new()); // a row item — NOT focusable
        let view = tree.add(StackWidget::new().child(item).focusable(true));
        let outside = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        let active = tree.view_focus_active_for(item);
        assert!(!active.get(), "no focus yet → scope inactive");

        tree.focus(view);
        assert!(
            active.get(),
            "view focused directly → scope active (focus_within would be false here)"
        );

        tree.focus(outside);
        assert!(
            !active.get(),
            "focus moved outside the view → scope inactive"
        );
    }

    #[test]
    fn begin_view_focus_for_keys_on_the_view_root_not_the_building_pane() {
        // TableView / TreeTableView / GridView build their rows inside a
        // separate, non-focusable body *pane*; keyboard focus lands on the
        // focusable view *root* (the pane's ancestor). A row's focus scope must
        // therefore be keyed on the root via `begin_view_focus_for(root)`, so
        // its selection reads "active" when the view is focused. Keying on the
        // pane — which never holds focus and is not an ancestor of the focused
        // root — would read constant-false (the latent bug this fixes).
        use crate::test_widgets::StackWidget;
        use crate::widget_builder::WidgetBuilder;

        let mut tree = WidgetTree::new();
        let row = tree.add(FillWidget::new()); // row item — NOT focusable
        let pane = tree.add(StackWidget::new().child(row)); // body pane — NOT focusable
        let root = tree.add(StackWidget::new().child(pane).focusable(true));
        tree.layout(SizeProposal::exact(100.0, 50.0));

        // What the pane opens for its rows: a scope keyed on the root.
        let keyed_on_root = tree.begin_view_focus(root);
        tree.end_view_focus();
        // What keying on the pane itself would have produced (the bug).
        let keyed_on_pane = tree.view_focus_signal_for(pane);

        assert!(!keyed_on_root.get(), "no focus yet → inactive");
        tree.focus(root);
        assert!(keyed_on_root.get(), "view root focused → row scope active");
        assert!(
            !keyed_on_pane.get(),
            "pane-keyed scope stays false: the focused root is the pane's ancestor, not its descendant",
        );
    }

    #[test]
    fn focus_visible_tracks_input_modality() {
        // `:focus-visible` — keyboard input reveals focus rings, pointer input
        // hides them. The recipe gates the row focus ring on this signal.
        use crate::event::{Key, Modifiers};
        let mut tree = WidgetTree::new();
        let w = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));
        let vis = tree.focus_visible_signal();
        assert!(!vis.get(), "starts not focus-visible");

        tree.press_key(Key::Tab, Modifiers::NONE);
        assert!(vis.get(), "keyboard input turns focus-visible ON");

        tree.click(w);
        assert!(!vis.get(), "pointer input turns focus-visible OFF");

        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        assert!(vis.get(), "keyboard input turns it back ON");
    }

    #[test]
    fn view_focus_active_without_focusable_ancestor_is_constant_true() {
        // An item with no focusable ancestor (e.g. a static list) always reads
        // active, so its selection chrome is never muted.
        let mut tree = WidgetTree::new();
        let item = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(100.0, 50.0));
        assert!(tree.view_focus_active_for(item).get());
    }

    #[test]
    fn focus_within_diff_across_siblings() {
        // Tree: root → mid_a [sig_a] → leaf_a, root → mid_b [sig_b] → leaf_b.
        // Move focus from leaf_a to leaf_b: sig_a → false, sig_b → true.
        use crate::signal::Signal;
        use crate::test_widgets::StackWidget;
        use crate::widget_builder::WidgetBuilder;

        let sig_a = Signal::new(false);
        let sig_b = Signal::new(false);

        let mut tree = WidgetTree::new();
        let leaf_a = tree.add(FillWidget::new().focusable());
        let leaf_b = tree.add(FillWidget::new().focusable());
        let mid_a = tree.add(StackWidget::new().child(leaf_a).focus_within(sig_a.clone()));
        let mid_b = tree.add(StackWidget::new().child(leaf_b).focus_within(sig_b.clone()));
        let _root = tree.add(StackWidget::new().child(mid_a).child(mid_b));

        tree.layout(SizeProposal::exact(100.0, 50.0));
        tree.focus(leaf_a);
        assert!(sig_a.get(), "sig_a true after focusing leaf_a");
        assert!(!sig_b.get(), "sig_b false: leaf_a is not its descendant");

        tree.focus(leaf_b);
        assert!(!sig_a.get(), "sig_a flipped to false on focus move");
        assert!(sig_b.get(), "sig_b flipped to true on focus move");
    }

    #[test]
    fn focus_within_clears_when_focused_widget_destroyed() {
        use crate::signal::Signal;
        use crate::test_widgets::StackWidget;
        use crate::widget_builder::WidgetBuilder;

        let halo = Signal::new(false);

        let mut tree = WidgetTree::new();
        let leaf = tree.add(FillWidget::new().focusable());
        let _outer = tree.add(StackWidget::new().child(leaf).focus_within(halo.clone()));

        tree.layout(SizeProposal::exact(100.0, 50.0));
        tree.focus(leaf);
        assert!(halo.get());

        tree.destroy_subtree(leaf);
        assert!(
            !halo.get(),
            "destroying the focused widget must clear focus_within on its ancestors"
        );
    }

    #[test]
    fn hover_within_flips_via_pointer_move() {
        use crate::signal::Signal;
        use crate::test_widgets::StackWidget;
        use crate::widget_builder::WidgetBuilder;
        use teksilo_canvas::Point;

        let glow = Signal::new(false);

        let mut tree = WidgetTree::new();
        let leaf = tree.add(FillWidget::new());
        let _outer = tree.add(StackWidget::new().child(leaf).hover_within(glow.clone()));

        tree.layout(SizeProposal::exact(100.0, 50.0));
        assert!(!glow.get());

        tree.pointer_move(Point::new(50.0, 25.0));
        assert!(glow.get(), "pointer over leaf → outer.hover_within = true");

        tree.pointer_move(Point::new(500.0, 500.0));
        assert!(
            !glow.get(),
            "pointer moves outside the tree → hover_within clears"
        );
    }

    #[test]
    fn hover_within_strict_ancestors_only() {
        use crate::signal::Signal;
        use crate::widget_builder::WidgetBuilder;
        use teksilo_canvas::Point;

        let glow = Signal::new(false);

        let mut tree = WidgetTree::new();
        let _w = tree.add(FillWidget::new().hover_within(glow.clone()));
        tree.layout(SizeProposal::exact(100.0, 50.0));
        tree.pointer_move(Point::new(50.0, 25.0));

        assert!(
            !glow.get(),
            "hovering the widget itself must not set its own hover_within"
        );
    }
}

#[cfg(test)]
mod tests_scope {
    //! Scope-aware Tab traversal (`FocusScope` / `set_traversal_scope`).
    //! These drive the scope marker directly via `WidgetTree::set_traversal_scope`
    //! so the algorithm is exercised with no dependency on the widgets crate.

    use super::*;
    use crate::focus::TraversalScopePolicy::{Continue, Cycle};
    use crate::test_widgets::{FillWidget, StackWidget};
    use crate::widget_builder::WidgetBuilder;

    /// A focusable leaf with an explicit scoped `tab_index`.
    fn indexed(tree: &mut WidgetTree, idx: i32) -> WidgetId {
        tree.add(FillWidget::new().focusable().tab_index(idx))
    }

    fn tab(tree: &mut WidgetTree) {
        tree.press_key(Key::Tab, Modifiers::NONE);
    }
    fn shift_tab(tree: &mut WidgetTree) {
        tree.press_key(Key::Tab, Modifiers::SHIFT);
    }

    #[test]
    fn a_closed_tab_gate_holds_its_subtree_out_of_tab_whatever_its_props_say() {
        // root[a, gated[inner (its own tab_stop(true))], b]
        use crate::signal::Signal;
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let inner = tree.add(FillWidget::new().focusable());
        let gated = tree.add(StackWidget::new().child(inner));
        let b = tree.add(FillWidget::new().focusable());
        let root = tree.add(StackWidget::new().child(a).child(gated).child(b));
        tree.set_tab_stop(inner, true);
        let open = Signal::new(false);
        tree.set_tab_gate(gated, open.clone());
        tree.layout(SizeProposal::exact(100.0, 100.0));

        assert_eq!(tree.tab_stops_within(root), vec![a, b]);
        assert_eq!(tree.first_focusable_descendant(gated), None);
        tab(&mut tree);
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(b), "Tab steps over the gated subtree");
        assert_eq!(
            tree.focusables_in_tab_order(gated),
            vec![inner],
            "the listing that ignores Tab stops sees through the gate"
        );
        let snapshot = tree.accessibility_tree_snapshot();
        let node = crate::accessibility::widget_id_to_node_id(inner);
        assert!(
            snapshot.nodes.iter().any(|(id, _)| *id == node),
            "and assistive technology still sees the control"
        );
        tree.focus(inner);
        assert_eq!(tree.focused(), Some(inner), "a direct request still lands");

        open.set(true);
        assert_eq!(tree.tab_stops_within(root), vec![a, inner, b]);
    }

    #[test]
    fn focusables_in_tab_order_keeps_roving_items_and_changes_nothing() {
        // root[scope(Continue)[a2, a1], off, disabled[d], b]: Tab order is
        // a1, a2 (scoped tab_index), off (not a Tab stop, still listed), b;
        // the disabled one is left out.
        use crate::signal::Signal;
        let mut tree = WidgetTree::new();
        let a2 = indexed(&mut tree, 2);
        let a1 = indexed(&mut tree, 1);
        let scope = tree.add(StackWidget::new().child(a2).child(a1));
        let off = tree.add(FillWidget::new().focusable());
        let d = tree.add(FillWidget::new().focusable());
        let disabled = tree.add(StackWidget::new().child(d));
        let b = tree.add(FillWidget::new().focusable());
        let root = tree.add(
            StackWidget::new()
                .child(scope)
                .child(off)
                .child(disabled)
                .child(b),
        );
        tree.set_traversal_scope(scope, Continue);
        tree.set_tab_stop(off, false);
        tree.enabled_when(disabled, Signal::new(false));
        tree.layout(SizeProposal::exact(100.0, 100.0));

        assert_eq!(tree.focusables_in_tab_order(root), vec![a1, a2, off, b]);
        assert_eq!(
            tree.tab_stops_within(root),
            vec![a2, a1, b],
            "and the Tab stops are as they were"
        );
    }

    #[test]
    fn overlapping_tab_index_in_sibling_scopes_does_not_interleave() {
        let mut tree = WidgetTree::new();
        let a1 = indexed(&mut tree, 1);
        let a2 = indexed(&mut tree, 2);
        let scope_a = tree.add(StackWidget::new().child(a1).child(a2));
        let b1 = indexed(&mut tree, 1);
        let b2 = indexed(&mut tree, 2);
        let scope_b = tree.add(StackWidget::new().child(b1).child(b2));
        let _root = tree.add(StackWidget::new().child(scope_a).child(scope_b));
        tree.set_traversal_scope(scope_a, Continue);
        tree.set_traversal_scope(scope_b, Continue);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        // Grouped: a1,a2 then b1,b2 — never a1,b1,a2,b2.
        for expected in [a1, a2, b1, b2, a1] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected));
        }
    }

    #[test]
    fn continue_scope_flows_out_at_the_ends() {
        // root[A, scopeC(Continue)[c1,c2], B] — no tab_index, DFS order.
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let c1 = tree.add(FillWidget::new().focusable());
        let c2 = tree.add(FillWidget::new().focusable());
        let scope_c = tree.add(StackWidget::new().child(c1).child(c2));
        let b = tree.add(FillWidget::new().focusable());
        let _root = tree.add(StackWidget::new().child(a).child(scope_c).child(b));
        tree.set_traversal_scope(scope_c, Continue);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        for expected in [a, c1, c2, b, a] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected));
        }
        // Reverse: from c1, Shift+Tab leaves the scope to A (not c2).
        tree.focus(c1);
        shift_tab(&mut tree);
        assert_eq!(tree.focused(), Some(a));
    }

    #[test]
    fn cycle_scope_wraps_and_never_escapes() {
        // root[A, scopeD(Cycle)[d1,d2]].
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let d1 = tree.add(FillWidget::new().focusable());
        let d2 = tree.add(FillWidget::new().focusable());
        let scope_d = tree.add(StackWidget::new().child(d1).child(d2));
        let _root = tree.add(StackWidget::new().child(a).child(scope_d));
        tree.set_traversal_scope(scope_d, Cycle);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        tree.focus(d1);
        for _ in 0..10 {
            tab(&mut tree);
            let f = tree.focused();
            assert!(
                f == Some(d1) || f == Some(d2),
                "Cycle scope must trap Tab inside {{d1,d2}}, got {f:?}"
            );
        }
        // Forward d1→d2→d1 and reverse d1→d2 (wrap at the start).
        tree.focus(d1);
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(d2));
        shift_tab(&mut tree);
        assert_eq!(tree.focused(), Some(d1));
        shift_tab(&mut tree);
        assert_eq!(tree.focused(), Some(d2), "Shift+Tab at start wraps to last");
    }

    #[test]
    fn empty_scope_is_skipped() {
        // root[A, emptyScope(Continue)[], B].
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let empty = tree.add(StackWidget::new());
        let b = tree.add(FillWidget::new().focusable());
        let _root = tree.add(StackWidget::new().child(a).child(empty).child(b));
        tree.set_traversal_scope(empty, Continue);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        for expected in [a, b, a] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected));
        }
    }

    #[test]
    fn single_member_cycle_scope_stays_put() {
        let mut tree = WidgetTree::new();
        let e = tree.add(FillWidget::new().focusable());
        let scope_e = tree.add(StackWidget::new().child(e));
        tree.set_traversal_scope(scope_e, Cycle);
        tree.layout(SizeProposal::exact(100.0, 50.0));

        tree.focus(e);
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(e));
        shift_tab(&mut tree);
        assert_eq!(tree.focused(), Some(e));
    }

    #[test]
    fn nested_continue_in_cycle_flows_out_to_outer() {
        // outer(Cycle)[X, inner(Continue)[i1,i2], Y] — outer is the only root.
        let mut tree = WidgetTree::new();
        let x = tree.add(FillWidget::new().focusable());
        let i1 = tree.add(FillWidget::new().focusable());
        let i2 = tree.add(FillWidget::new().focusable());
        let inner = tree.add(StackWidget::new().child(i1).child(i2));
        let y = tree.add(FillWidget::new().focusable());
        let outer = tree.add(StackWidget::new().child(x).child(inner).child(y));
        tree.set_traversal_scope(inner, Continue);
        tree.set_traversal_scope(outer, Cycle);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        for expected in [x, i1, i2, y, x] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected));
        }
        // Shift+Tab from i1 escapes inner to X.
        tree.focus(i1);
        shift_tab(&mut tree);
        assert_eq!(tree.focused(), Some(x));
    }

    #[test]
    fn nested_cycle_in_cycle_traps_in_the_inner_scope() {
        // outer(Cycle)[X, inner(Cycle)[i1,i2], Y]: once inside inner, Y is
        // unreachable via Tab.
        let mut tree = WidgetTree::new();
        let x = tree.add(FillWidget::new().focusable());
        let i1 = tree.add(FillWidget::new().focusable());
        let i2 = tree.add(FillWidget::new().focusable());
        let inner = tree.add(StackWidget::new().child(i1).child(i2));
        let y = tree.add(FillWidget::new().focusable());
        let outer = tree.add(StackWidget::new().child(x).child(inner).child(y));
        tree.set_traversal_scope(inner, Cycle);
        tree.set_traversal_scope(outer, Cycle);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        tree.focus(i1);
        for _ in 0..6 {
            tab(&mut tree);
            let f = tree.focused();
            assert!(
                f == Some(i1) || f == Some(i2),
                "inner Cycle must trap Tab; reached {f:?}"
            );
        }
    }

    #[test]
    fn scoped_tab_index_orders_within_a_scope() {
        // scopeF(Cycle)[f3#3, f1#1, f2#2] added out of order → visited 1,2,3.
        let mut tree = WidgetTree::new();
        let f3 = indexed(&mut tree, 3);
        let f1 = indexed(&mut tree, 1);
        let f2 = indexed(&mut tree, 2);
        let scope_f = tree.add(StackWidget::new().child(f3).child(f1).child(f2));
        tree.set_traversal_scope(scope_f, Cycle);
        tree.layout(SizeProposal::exact(100.0, 100.0));

        for expected in [f1, f2, f3, f1] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected));
        }
    }

    #[test]
    fn destroyed_focused_widget_re_enters_at_first() {
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new().focusable());
        let b = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        tree.focus(b);
        tree.destroy_subtree(b);
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(a), "Tab after destroy enters at first");
    }

    #[test]
    fn set_traversal_scope_forces_node_non_focusable() {
        // A scope marker on an otherwise-focusable node must drop it from Tab
        // (it is a boundary, not a stop).
        let mut tree = WidgetTree::new();
        let inner = tree.add(FillWidget::new().focusable());
        let scope = tree.add(StackWidget::new().child(inner).focusable(true));
        tree.set_traversal_scope(scope, Continue);
        tree.layout(SizeProposal::exact(100.0, 50.0));

        // Only `inner` is a Tab stop; the scope node itself never gets focus.
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(inner));
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(inner));
    }

    #[test]
    fn no_scopes_behaves_like_a_flat_cycle() {
        // Regression: without any scopes, traversal is a flat wrapping ring,
        // ordered by tab_index then DFS — identical to the pre-scope behavior.
        let mut tree = WidgetTree::new();
        let a = indexed(&mut tree, 2);
        let b = indexed(&mut tree, 1);
        let c = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        // b(#1), a(#2), then c(no index) — wrapping.
        for expected in [b, a, c, b] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected));
        }
    }

    #[test]
    fn centered_modal_confines_tab_to_its_content() {
        // A centered overlay folds into the traversal model as an implicit
        // Cycle scope rooted at its content — Tab must stay inside it.
        let mut tree = WidgetTree::new();
        let outside1 = tree.add(FillWidget::new().focusable());
        let outside2 = tree.add(FillWidget::new().focusable());
        let m1 = tree.add(FillWidget::new().focusable());
        let m2 = tree.add(FillWidget::new().focusable());
        let content = tree.add(StackWidget::new().child(m1).child(m2));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            outside1,
            crate::overlay::OverlayPlacement::Centered,
            crate::overlay::DismissBehavior::Manual,
        ));

        for _ in 0..6 {
            tab(&mut tree);
            let f = tree.focused();
            assert!(
                f == Some(m1) || f == Some(m2),
                "modal must trap Tab inside its content, reached {f:?}"
            );
        }
        assert_ne!(tree.focused(), Some(outside1));
        assert_ne!(tree.focused(), Some(outside2));
    }

    /// A sticky tooltip that holds focus above a modal, on an anchor with no
    /// Tab stop of its own, is one run of stops in the cycle, not two: Tab
    /// from its last control leaves it (WCAG 2.1.2).
    #[test]
    fn a_sticky_tooltip_above_a_modal_does_not_trap_tab() {
        let mut tree = WidgetTree::new();
        tree.set_accessibility_preferences(false, true, 1.0);
        let outside = tree.add(FillWidget::new().focusable());
        let m1 = tree.add(FillWidget::new().focusable());
        let anchor = tree.add(FillWidget::new());
        let modal = tree.add(StackWidget::new().child(m1).child(anchor));
        let t_a = tree.add(FillWidget::new().focusable());
        let t_b = tree.add(FillWidget::new().focusable());
        let tip = tree.add(StackWidget::new().child(t_a).child(t_b));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            modal,
            outside,
            crate::overlay::OverlayPlacement::Centered,
            crate::overlay::DismissBehavior::Manual,
        ));
        tree.attach_tooltip_with_sticky(
            anchor,
            tip,
            std::time::Duration::from_millis(500),
            Some(std::time::Duration::from_millis(100)),
        );
        tree.tooltip_pointer_enter(anchor);
        tree.advance_time(std::time::Duration::from_millis(550));
        tree.promote_tooltip_to_sticky(tip);
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(t_a);
        assert_eq!(tree.focused(), Some(t_a), "focus is in the sticky tooltip");

        let mut reached = Vec::new();
        for _ in 0..4 {
            tab(&mut tree);
            reached.push(tree.focused());
        }
        assert!(
            reached.contains(&Some(m1)),
            "Tab leaves the tooltip for the modal, reached {reached:?}"
        );
    }

    /// A handler or a post-mount action can tell whether a modal is open, so
    /// it can refuse to move focus under the modal's scrim.
    #[test]
    fn an_event_context_says_whether_a_modal_is_open() {
        let mut tree = WidgetTree::new();
        let outside = tree.add(FillWidget::new().focusable());
        let m1 = tree.add(FillWidget::new().focusable());
        let content = tree.add(StackWidget::new().child(m1));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        let ask = |tree: &mut WidgetTree| {
            let seen = std::rc::Rc::new(std::cell::Cell::new(None));
            let out = seen.clone();
            tree.run_with_event_context(&mut crate::window::NoopWindowOps, move |ctx| {
                out.set(Some(ctx.is_modal_open()));
            });
            seen.get()
        };
        assert_eq!(ask(&mut tree), Some(false));
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            outside,
            crate::overlay::OverlayPlacement::Centered,
            crate::overlay::DismissBehavior::Manual,
        ));
        assert_eq!(ask(&mut tree), Some(true));
    }

    /// A popup opened from inside a modal, with its own Cycle scope, keeps Tab
    /// inside it. Its content is detached (no arena descendant of the modal),
    /// as a date field's calendar is, so the modal's walk alone never met it:
    /// Tab entered the modal from its edge and the popup closed as focus left.
    #[test]
    fn a_cycle_popup_above_a_modal_keeps_tab_inside_it() {
        let mut tree = WidgetTree::new();
        let outside = tree.add(FillWidget::new().focusable());
        let field = tree.add(FillWidget::new().focusable());
        let after = tree.add(FillWidget::new().focusable());
        let modal = tree.add(StackWidget::new().child(field).child(after));
        let p1 = tree.add(FillWidget::new().focusable());
        let p2 = tree.add(FillWidget::new().focusable());
        let popup = tree.add(StackWidget::new().child(p1).child(p2));
        tree.set_traversal_scope(popup, Cycle);
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            modal,
            outside,
            crate::overlay::OverlayPlacement::Centered,
            crate::overlay::DismissBehavior::Manual,
        ));
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            popup,
            field,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::EscapeOrClickOutside,
        ));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(p1);

        for expected in [p2, p1, p2] {
            tab(&mut tree);
            assert_eq!(tree.focused(), Some(expected), "Tab wraps inside the popup");
        }
        tree.press_key(Key::Tab, Modifiers::SHIFT);
        assert_eq!(tree.focused(), Some(p1), "Shift+Tab too");
        assert_eq!(tree.active_overlays().len(), 2, "the popup is still open");

        // Focus in the modal itself: the popup takes no part in its cycle.
        tree.focus(field);
        tab(&mut tree);
        assert_eq!(tree.focused(), Some(after));
    }
}

#[cfg(test)]
mod tests_focus_out_dismissal {
    //! Non-modal overlays follow focus out instead of trapping it.
    //!
    //! Driven against bare `OverlayRequest`s so the rule is exercised with no
    //! dependency on the widgets crate; the real `MenuBar` / `PopoverButton` /
    //! `ComboBox` behaviour is pinned over in `teksilo-widgets`.

    use super::*;
    use crate::overlay::{DismissBehavior, OverlayPlacement, OverlayRequest};
    use crate::test_widgets::{FillWidget, StackWidget};

    fn tab(tree: &mut WidgetTree) {
        tree.press_key(Key::Tab, Modifiers::NONE);
    }

    /// Show `content` anchored to `anchor`, the way a popover or menu does.
    fn show_anchored(
        tree: &mut WidgetTree,
        content: WidgetId,
        anchor: WidgetId,
        parent: Option<crate::overlay::OverlayId>,
    ) -> crate::overlay::OverlayId {
        let mut request = OverlayRequest::new(
            content,
            anchor,
            OverlayPlacement::Below,
            DismissBehavior::EscapeOrClickOutside,
        );
        request.parent_overlay = parent;
        tree.show_overlay(request)
    }

    #[test]
    fn tab_out_of_a_non_modal_overlay_dismisses_it() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new().focusable());
        let after = tree.add(FillWidget::new().focusable());
        let inner = tree.add(FillWidget::new().focusable());
        let content = tree.add(StackWidget::new().child(inner));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        show_anchored(&mut tree, content, anchor, None);

        tree.focus(inner);
        tab(&mut tree);

        assert_ne!(tree.focused(), Some(inner), "focus genuinely left");
        assert!(
            tree.active_overlays().is_empty(),
            "an overlay must not stay open over the focus ring that left it"
        );
        assert!(tree.focused() == Some(after) || tree.focused() == Some(anchor));
    }

    /// The centered modal keeps its trap — that pattern *does* contain focus.
    #[test]
    fn a_centered_modal_is_never_dismissed_by_focus_moving() {
        let mut tree = WidgetTree::new();
        let outside = tree.add(FillWidget::new().focusable());
        let m1 = tree.add(FillWidget::new().focusable());
        let content = tree.add(StackWidget::new().child(m1));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay(OverlayRequest::new(
            content,
            outside,
            OverlayPlacement::Centered,
            DismissBehavior::Manual,
        ));

        tree.focus(m1);
        // Force focus out programmatically. Tab could not do this, and an
        // AccessKit request behind the modal is refused (`is_behind_modal`),
        // but app code can, and the modal must survive it.
        tree.focus(outside);

        assert_eq!(
            tree.active_overlays().len(),
            1,
            "a modal is the one overlay that legitimately contains focus"
        );
    }

    /// The scrim is anchored to whatever opened the modal, so an anchor-aware
    /// rule could mistake it for a panel orbiting that widget. `FullViewport`
    /// is what tells it apart.
    #[test]
    fn the_modal_scrim_survives_focus_moving_inside_the_modal() {
        let mut tree = WidgetTree::new();
        let opener = tree.add(FillWidget::new().focusable());
        let m1 = tree.add(FillWidget::new().focusable());
        let m2 = tree.add(FillWidget::new().focusable());
        let scrim = tree.add(FillWidget::new());
        let content = tree.add(StackWidget::new().child(m1).child(m2));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.show_overlay(OverlayRequest::new(
            scrim,
            opener,
            OverlayPlacement::FullViewport,
            DismissBehavior::Manual,
        ));
        tree.show_overlay(OverlayRequest::new(
            content,
            opener,
            OverlayPlacement::Centered,
            DismissBehavior::Manual,
        ));

        tree.focus(opener);
        tree.focus(m1);
        tab(&mut tree);

        assert_eq!(
            tree.active_overlays().len(),
            2,
            "scrim and modal both stand while focus moves within the modal"
        );
    }

    /// A submenu is a *sibling* arena subtree linked only by `parent_overlay`.
    /// Ask the arena instead and the parent dies the moment its own child opens.
    #[test]
    fn focus_moving_into_a_child_overlay_keeps_the_parent_open() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new().focusable());
        let parent_item = tree.add(FillWidget::new().focusable());
        let parent_content = tree.add(StackWidget::new().child(parent_item));
        let child_item = tree.add(FillWidget::new().focusable());
        let child_content = tree.add(StackWidget::new().child(child_item));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let parent = show_anchored(&mut tree, parent_content, anchor, None);
        show_anchored(&mut tree, child_content, parent_item, Some(parent));

        tree.focus(parent_item);
        tree.focus(child_item);

        assert_eq!(
            tree.active_overlays().len(),
            2,
            "opening a submenu is not leaving the menu that owns it"
        );
    }

    /// Backing out to a shallower level of the same cascade closes only what
    /// sits below it.
    #[test]
    fn focus_back_to_the_parent_overlay_closes_only_the_child() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new().focusable());
        let parent_item = tree.add(FillWidget::new().focusable());
        let parent_content = tree.add(StackWidget::new().child(parent_item));
        let child_item = tree.add(FillWidget::new().focusable());
        let child_content = tree.add(StackWidget::new().child(child_item));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let parent = show_anchored(&mut tree, parent_content, anchor, None);
        show_anchored(&mut tree, child_content, parent_item, Some(parent));

        tree.focus(child_item);
        tree.focus(parent_item);

        assert_eq!(
            tree.active_overlays(),
            vec![parent],
            "the submenu goes, the menu that owns it stays"
        );
    }

    /// Leaving the whole cascade closes every level in one move — APG's
    /// "closes all menus and submenus", plural and unqualified.
    #[test]
    fn leaving_a_nested_cascade_closes_every_level() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new().focusable());
        let away = tree.add(FillWidget::new().focusable());
        let parent_item = tree.add(FillWidget::new().focusable());
        let parent_content = tree.add(StackWidget::new().child(parent_item));
        let child_item = tree.add(FillWidget::new().focusable());
        let child_content = tree.add(StackWidget::new().child(child_item));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let parent = show_anchored(&mut tree, parent_content, anchor, None);
        show_anchored(&mut tree, child_content, parent_item, Some(parent));

        tree.focus(child_item);
        tree.focus(away);

        assert!(
            tree.active_overlays().is_empty(),
            "one move out of the cascade must leave nothing behind"
        );
    }

    /// A dropdown opened *inside a modal* still follows focus out.
    ///
    /// The regression this pins: a `ComboBox` keeps focus on its own trigger
    /// while its panel is up, so the rule has to find that panel through its
    /// **anchor**. But when the trigger lives inside a modal — Settings, say —
    /// the by-content lookup succeeds first and answers with the *modal*, whose
    /// whole point is that it does not follow focus out. That shadowed the
    /// anchor lookup entirely, and the dropdown was left open over the
    /// Settings pane after Tab had moved on.
    #[test]
    fn a_dropdown_inside_a_modal_still_follows_focus_out() {
        let mut tree = WidgetTree::new();
        let opener = tree.add(FillWidget::new().focusable());
        let trigger = tree.add(FillWidget::new().focusable());
        let next = tree.add(FillWidget::new().focusable());
        let modal_content = tree.add(StackWidget::new().child(trigger).child(next));
        let panel = tree.add(StackWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.show_overlay(OverlayRequest::new(
            modal_content,
            opener,
            OverlayPlacement::Centered,
            DismissBehavior::Manual,
        ));
        // The dropdown, anchored to a trigger that sits *within* the modal.
        show_anchored(&mut tree, panel, trigger, None);

        tree.focus(trigger);
        assert_eq!(
            tree.active_overlays().len(),
            2,
            "precondition: modal + panel"
        );

        tab(&mut tree);

        assert_eq!(
            tree.focused(),
            Some(next),
            "Tab moves on within the modal, as it should"
        );
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "the dropdown must go — only the modal hosting it stays"
        );
    }

    /// A snackbar is shown *from* a focused button and leaves that button
    /// focused — so an anchor-aware rule would tear it down on the user's very
    /// next keystroke. Its lifetime belongs to its timer, not to the keyboard.
    ///
    /// This is why eligibility asks whether an overlay is positioned *at* its
    /// anchor rather than merely whether it has one: `BottomCenter` is placed
    /// against the viewport, and its anchor is bookkeeping.
    #[test]
    fn a_viewport_placed_notification_ignores_focus_moving() {
        let mut tree = WidgetTree::new();
        let trigger = tree.add(FillWidget::new().focusable());
        let elsewhere = tree.add(FillWidget::new().focusable());
        let snack = tree.add(StackWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay(OverlayRequest::new(
            snack,
            trigger,
            OverlayPlacement::BottomCenter,
            DismissBehavior::Manual,
        ));

        tree.focus(trigger);
        tab(&mut tree);

        assert_eq!(
            tree.active_overlays().len(),
            1,
            "a snackbar outlives the keystroke that moved focus off its trigger"
        );
        assert_ne!(tree.focused(), Some(trigger), "and focus did move");
        assert_eq!(tree.focused(), Some(elsewhere));
    }

    /// A menu must never take its host down with it. The upward walk stops at
    /// a host surface — a hosting dialog, composite tooltip, or revealed
    /// menubar — so tabbing out of the inner menu closes the menu alone.
    #[test]
    fn leaving_a_hosted_menu_spares_the_host() {
        let mut tree = WidgetTree::new();
        let opener = tree.add(FillWidget::new().focusable());
        let away = tree.add(FillWidget::new().focusable());
        let modal_item = tree.add(FillWidget::new().focusable());
        let modal_content = tree.add(StackWidget::new().child(modal_item));
        let menu_item = tree.add(FillWidget::new().focusable());
        let menu_content = tree.add(StackWidget::new().child(menu_item));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        // A centered modal is unconditionally a host surface.
        let host = tree.show_overlay(OverlayRequest::new(
            modal_content,
            opener,
            OverlayPlacement::Centered,
            DismissBehavior::Manual,
        ));
        show_anchored(&mut tree, menu_content, modal_item, Some(host));

        tree.focus(menu_item);
        tree.focus(away);

        assert_eq!(
            tree.active_overlays(),
            vec![host],
            "the menu goes; the modal hosting it stays"
        );
    }

    /// An overlay whose focus never enters it is still reachable through its
    /// **anchor** — the non-searchable `ComboBox` / `SearchField` shape, where
    /// focus stays on the trigger the whole time the panel is up.
    #[test]
    fn leaving_the_anchor_dismisses_a_panel_focus_never_entered() {
        let mut tree = WidgetTree::new();
        let trigger = tree.add(FillWidget::new().focusable());
        let after = tree.add(FillWidget::new().focusable());
        let content = tree.add(StackWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        show_anchored(&mut tree, content, trigger, None);

        tree.focus(trigger);
        assert_eq!(tree.active_overlays().len(), 1, "precondition: panel is up");

        tree.focus(after);
        assert!(
            tree.active_overlays().is_empty(),
            "leaving the trigger is leaving the dropdown it owns"
        );
    }
}
