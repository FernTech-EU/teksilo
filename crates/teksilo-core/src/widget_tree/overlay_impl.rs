// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use super::*;

use crate::accessibility::AccessNodeBuilder;

impl WidgetTree {
    /// Attach a tooltip to a widget. The tooltip content widget must already
    /// be in the tree (typically added as a dormant widget during build).
    pub fn attach_tooltip(
        &mut self,
        anchor_id: WidgetId,
        content_id: WidgetId,
        delay: std::time::Duration,
    ) {
        self.attach_tooltip_inner(
            anchor_id,
            content_id,
            delay,
            None,
            None,
            crate::overlay::TooltipPlacement::Below,
        );
    }

    /// Variant of [`attach_tooltip`](Self::attach_tooltip) that opens the
    /// tooltip at the given [`TooltipPlacement`](crate::overlay::TooltipPlacement)
    /// — `Side` for anchors stacked vertically (menu items, a vertical tab
    /// strip, list/tree rows) where `Below` would cover the next sibling.
    pub fn attach_tooltip_with_placement(
        &mut self,
        anchor_id: WidgetId,
        content_id: WidgetId,
        delay: std::time::Duration,
        placement: crate::overlay::TooltipPlacement,
    ) {
        self.attach_tooltip_inner(anchor_id, content_id, delay, None, None, placement);
    }

    /// Attach a tooltip that auto-promotes to "sticky" after
    /// `sticky_after` elapses post-show. Used by rich tooltips
    /// implementing the sticky-on-dwell UX (typically 2 seconds).
    ///
    /// The tooltip is shown normally after `delay`, then each
    /// subsequent layout pass checks whether `sticky_after` has
    /// elapsed since the overlay was shown. When it has, the tree
    /// calls [`promote_tooltip_to_sticky`](Self::promote_tooltip_to_sticky)
    /// — the entry is flagged sticky (so pointer-leave no longer
    /// auto-dismisses) and the overlay's dismiss behavior is
    /// swapped to `EscapeOrClickOutside`.
    pub fn attach_tooltip_with_sticky(
        &mut self,
        anchor_id: WidgetId,
        content_id: WidgetId,
        delay: std::time::Duration,
        sticky_after: Option<std::time::Duration>,
    ) {
        self.attach_tooltip_inner(
            anchor_id,
            content_id,
            delay,
            sticky_after,
            None,
            crate::overlay::TooltipPlacement::Below,
        );
    }

    /// Variant of [`attach_tooltip_with_sticky`](Self::attach_tooltip_with_sticky)
    /// that also takes a shared `Rc<Cell<Option<Instant>>>` "sink"
    /// the tree updates whenever the tooltip is shown or dismissed.
    /// The rich tooltip widget reads from this sink to drive its
    /// dwell indicator without needing a paint-gap heuristic.
    pub fn attach_tooltip_with_sticky_sink(
        &mut self,
        anchor_id: WidgetId,
        content_id: WidgetId,
        delay: std::time::Duration,
        sticky_after: Option<std::time::Duration>,
        shown_at_sink: std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>,
    ) {
        self.attach_tooltip_inner(
            anchor_id,
            content_id,
            delay,
            sticky_after,
            Some(shown_at_sink),
            crate::overlay::TooltipPlacement::Below,
        );
    }

    /// Variant of [`attach_tooltip_with_sticky_sink`](Self::attach_tooltip_with_sticky_sink)
    /// that also carries a [`TooltipPlacement`](crate::overlay::TooltipPlacement)
    /// — the full-featured path used by `MenuItem` / `TabHeader` /
    /// `StandardItem` rich + composite tooltips that want `Side` placement.
    pub fn attach_tooltip_with_sticky_sink_placement(
        &mut self,
        anchor_id: WidgetId,
        content_id: WidgetId,
        delay: std::time::Duration,
        sticky_after: Option<std::time::Duration>,
        shown_at_sink: std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>,
        placement: crate::overlay::TooltipPlacement,
    ) {
        self.attach_tooltip_inner(
            anchor_id,
            content_id,
            delay,
            sticky_after,
            Some(shown_at_sink),
            placement,
        );
    }

    /// Drop every tooltip previously attached to `anchor_id` whose content is
    /// not `keep_content_id`: dismiss a live overlay, destroy the orphaned
    /// content subtree, and remove the entry.
    ///
    /// **An anchor owns at most one tooltip.** `attach_tooltip*` is called from
    /// `build()`, which re-runs on every rebuild with a freshly-`ctx.add`ed
    /// content widget — and `ctx.add` creates a *parentless* node, so the
    /// rebuild teardown (which walks `old_children`) never reaches it. Without
    /// this retirement the entry table would gain one dead row plus one
    /// orphaned arena node per rebuild, forever. That table is not cold
    /// storage: it is scanned on every pointer move, four times per layout
    /// pass, on every event-loop wake (`next_timer_deadline`) and — worst —
    /// once *per widget* during the accessibility walk, so the leak is O(n)
    /// on the hottest paths in the tree.
    fn retire_tooltips_for_anchor(&mut self, anchor_id: WidgetId, keep_content_id: WidgetId) {
        let stale: Vec<(WidgetId, Option<crate::overlay::OverlayId>)> = self
            .tooltips
            .iter()
            .filter(|entry| entry.anchor_id == anchor_id && entry.content_id != keep_content_id)
            .map(|entry| (entry.content_id, entry.overlay_id))
            .collect();
        if stale.is_empty() {
            return;
        }
        self.tooltips
            .retain(|entry| entry.anchor_id != anchor_id || entry.content_id == keep_content_id);
        for (content_id, overlay_id) in stale {
            // Retire the overlay before the widget: `dismiss_overlay` walks the
            // content subtree for focus/hover restoration, which needs the
            // nodes to still exist.
            if let Some(overlay_id) = overlay_id {
                self.dismiss_overlay(overlay_id);
            }
            self.destroy_subtree(content_id);
        }
    }

    /// Reap the tooltip owned by a widget that is being destroyed.
    ///
    /// The anchor's own teardown never reaches the tooltip content — it is a
    /// parentless node (see [`Self::retire_tooltips_for_anchor`]) — so a destroyed
    /// widget would otherwise leave its entry and content node behind for the
    /// lifetime of the tree. Called from `destroy_subtree_inner`.
    pub(super) fn retire_tooltips_of_destroyed_anchor(&mut self, anchor_id: WidgetId) {
        let stale: Vec<(WidgetId, Option<crate::overlay::OverlayId>)> = self
            .tooltips
            .iter()
            .filter(|entry| entry.anchor_id == anchor_id)
            .map(|entry| (entry.content_id, entry.overlay_id))
            .collect();
        if stale.is_empty() {
            return;
        }
        self.tooltips.retain(|entry| entry.anchor_id != anchor_id);
        for (content_id, overlay_id) in stale {
            if let Some(overlay_id) = overlay_id {
                self.dismiss_overlay(overlay_id);
            }
            self.destroy_subtree(content_id);
        }
    }

    fn attach_tooltip_inner(
        &mut self,
        anchor_id: WidgetId,
        content_id: WidgetId,
        delay: std::time::Duration,
        sticky_after: Option<std::time::Duration>,
        shown_at_sink: Option<std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>>,
        placement: crate::overlay::TooltipPlacement,
    ) {
        self.retire_tooltips_for_anchor(anchor_id, content_id);
        // A re-attach with the *same* content id (a widget whose build reuses
        // its tooltip node) updates in place rather than stacking a duplicate.
        if let Some(entry) = self
            .tooltips
            .iter_mut()
            .find(|entry| entry.anchor_id == anchor_id && entry.content_id == content_id)
        {
            entry.delay = delay;
            entry.sticky_after = sticky_after;
            entry.placement = placement;
            if shown_at_sink.is_some() {
                entry.shown_at_sink = shown_at_sink;
            }
            return;
        }
        self.arena.set_dormant(content_id);
        self.tooltips.push(TooltipEntry {
            anchor_id,
            content_id,
            // The historic placement, and the right one for a widget that
            // anchors its tooltip on itself. `BuildContext` overwrites it
            // immediately after for everything else.
            description_owner_id: anchor_id,
            delay,
            hover_start: None,
            real_hover_start: None,
            hover_origin: None,
            overlay_id: None,
            sticky_after,
            is_sticky: false,
            shown_at_sim: None,
            shown_at_real: None,
            shown_at_sink,
            promoted_by_focus: false,
            dwell_promotes: false,
            armed_by_focus: false,
            armed_by_hold: false,
            suppressed_until_focus_leaves: false,
            placement,
        });
    }

    /// Record which widget's accessibility node should carry a tooltip's
    /// description, when that is not the node the overlay hangs off.
    ///
    /// Called by every `BuildContext::attach_tooltip*` wrapper with the widget
    /// that was building, so a composing control gets the right node without a
    /// line in `button.rs`, `toggle.rs` or the two dozen others like them.
    ///
    /// **A claim, not an instruction.** One `build()` can attach many tooltips
    /// -- a list body pane attaches one per visible row -- and `self_id()` is
    /// the same for all of them, so an owner naming itself here may be naming
    /// itself for a dozen rows at once. Which of those claims is honoured is
    /// settled where the whole set can be seen at once, in the accessibility
    /// walk; nothing is resolved at attach time, because at attach time the
    /// second row has not been attached yet.
    ///
    /// Only the accessibility walk reads this. Overlay placement, hover
    /// hit-testing, dwell, focus promotion and retirement all go on reading
    /// `anchor_id`, which is still where the tooltip actually opens.
    pub(crate) fn set_tooltip_description_owner(
        &mut self,
        anchor_id: WidgetId,
        owner_id: WidgetId,
    ) {
        if let Some(entry) = self
            .tooltips
            .iter_mut()
            .find(|entry| entry.anchor_id == anchor_id)
        {
            entry.description_owner_id = owner_id;
        }
    }

    /// Resolve a [`TooltipPlacement`](crate::overlay::TooltipPlacement) to
    /// the concrete [`OverlayPlacement`](crate::overlay::OverlayPlacement) used to position the tooltip
    /// overlay. `Below` keeps the historic tooltip offset; `Side` reuses
    /// the submenu-style `TrailingEdge` (RTL-aware, leading fallback,
    /// viewport-clamped) so the tooltip opens beside — not over — the next
    /// vertically-stacked sibling.
    fn tooltip_overlay_placement(
        placement: crate::overlay::TooltipPlacement,
    ) -> crate::overlay::OverlayPlacement {
        match placement {
            crate::overlay::TooltipPlacement::Below => {
                crate::overlay::OverlayPlacement::NearAnchor {
                    offset: teksilo_canvas::Vec2::new(0.0, 8.0),
                }
            }
            crate::overlay::TooltipPlacement::Side => {
                crate::overlay::OverlayPlacement::TrailingEdge
            }
        }
    }

    pub(super) fn process_tooltips(&mut self) {
        let sim_now = self.sim_clock;
        let session_active = self.tooltip_session_active_sim(sim_now);
        self.process_tooltips_impl(
            |entry| {
                entry
                    .hover_start
                    .map(|start| sim_now.saturating_duration_since(start))
            },
            session_active,
            true,
        );
    }

    pub(super) fn process_tooltips_real(&mut self) {
        let real_now = std::time::Instant::now();
        let session_active = self.tooltip_session_active_real(real_now);
        self.process_tooltips_impl(
            |entry| {
                entry
                    .real_hover_start
                    .map(|start| real_now.saturating_duration_since(start))
            },
            session_active,
            false,
        );
    }

    /// Whether any tooltip is visible *and still part of an active hover
    /// session*.
    ///
    /// A pointer-dwelled **sticky** tooltip is deliberately excluded. It
    /// survives pointer-leave and stays up until Escape or a click outside, so
    /// counting it would keep the reshow session warm for as long as it is
    /// pinned — every other anchor in the window would then fire on the 100 ms
    /// path indefinitely, which is not a "session", it is a stuck state.
    fn any_tooltip_in_session(&self) -> bool {
        self.tooltips
            .iter()
            .any(|e| e.overlay_id.is_some() && !e.is_sticky)
    }

    /// Whether the shortened reshow delay applies right now (sim clock).
    fn tooltip_session_active_sim(&self, now: std::time::Instant) -> bool {
        self.any_tooltip_in_session()
            || self
                .tooltip_session_until_sim
                .is_some_and(|until| now < until)
    }

    /// Whether the shortened reshow delay applies right now (real clock).
    fn tooltip_session_active_real(&self, now: std::time::Instant) -> bool {
        self.any_tooltip_in_session()
            || self
                .tooltip_session_until_real
                .is_some_and(|until| now < until)
    }

    /// Resolve the delay for a pending tooltip: full initial delay, or the
    /// shortened reshow delay while a tooltip session is active.
    ///
    /// The shortening is **proportional**, not a flat floor. Windows derives
    /// `TTDT_RESHOW` as `TTDT_INITIAL / 5` rather than pinning an absolute
    /// number, and that ratio is what the two theme tokens encode (100 ms of
    /// 500 ms). Clamping every entry to the absolute `tooltip_reshow_delay`
    /// instead collapsed `tooltip_delay_heavy` to the light tier's 100 ms
    /// whenever a session happened to be warm — so a composite surface or a
    /// scene-item tip, which exists precisely because heavier content needs a
    /// longer statement of intent, popped after an incidental 100 ms brush.
    /// Scaling keeps the light tier at exactly 100 ms while a 700 ms heavy
    /// entry reshows at 140 ms.
    fn effective_tooltip_delay(
        &self,
        entry_delay: std::time::Duration,
        session_active: bool,
    ) -> std::time::Duration {
        if !session_active {
            return entry_delay;
        }
        let motion = &self.theme.motion;
        let base = motion.tooltip_delay.as_secs_f64();
        if base <= 0.0 {
            // Degenerate theme (no initial delay to take a ratio of) — fall
            // back to the absolute token.
            return entry_delay.min(motion.tooltip_reshow_delay);
        }
        let ratio = motion.tooltip_reshow_delay.as_secs_f64() / base;
        // Never *lengthen* a delay on the warm path, whatever the theme says.
        entry_delay.mul_f64(ratio).min(entry_delay)
    }

    fn process_tooltips_impl(
        &mut self,
        elapsed_fn: impl Fn(&TooltipEntry) -> Option<std::time::Duration>,
        session_active: bool,
        use_sim_clock: bool,
    ) {
        // Reconcile externally-dismissed overlays (audit G12): a shown tooltip's
        // overlay may have been removed by the overlay stack's PointerLeave
        // machinery (pointer left BOTH anchor and tooltip for 100ms). Clear the
        // now-stale overlay_id + shown state so the tooltip can re-show on the
        // next dwell, and reset its "shown at" sink.
        let dismissed_indices: Vec<usize> = self
            .tooltips
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e.overlay_id {
                Some(oid) if !self.overlay_manager.stack.iter().any(|o| o.id == oid) => Some(i),
                _ => None,
            })
            .collect();
        let any_dismissed = !dismissed_indices.is_empty();
        for i in dismissed_indices {
            let e = &mut self.tooltips[i];
            e.overlay_id = None;
            e.is_sticky = false;
            e.promoted_by_focus = false;
            e.armed_by_hold = false;
            e.shown_at_sim = None;
            e.shown_at_real = None;
            e.hover_origin = None;
            if let Some(sink) = e.shown_at_sink.as_ref() {
                sink.set(None);
            }
        }
        // Keep the reshow session warm for a short grace after dismiss so
        // moving to the next toolbar icon does not pay the full initial delay.
        if any_dismissed {
            let grace = super::TOOLTIP_SESSION_GRACE;
            if use_sim_clock {
                self.tooltip_session_until_sim = Some(self.sim_clock + grace);
            } else {
                self.tooltip_session_until_real = Some(std::time::Instant::now() + grace);
            }
        }

        self.retire_tooltips_under_open_popups();

        // Re-evaluate session after dismiss bookkeeping: a still-visible
        // sibling tip, or the grace we just opened, both count. Uses the same
        // sticky-excluding predicate as the two `tooltip_session_active_*`
        // helpers — a pinned tip is not an active session.
        let session_active = session_active
            || self.any_tooltip_in_session()
            || if use_sim_clock {
                self.tooltip_session_active_sim(self.sim_clock)
            } else {
                self.tooltip_session_active_real(std::time::Instant::now())
            };

        let mut to_show = Vec::new();
        // Collect show candidates first so we don't hold a mutable borrow
        // across `arena.is_active` (which needs `&self`).
        let pending: Vec<usize> = self
            .tooltips
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.overlay_id.is_none())
            .filter(|(_, entry)| self.arena.is_active(entry.anchor_id))
            .filter_map(|(i, entry)| {
                let delay = self.effective_tooltip_delay(entry.delay, session_active);
                let elapsed = elapsed_fn(entry)?;
                (elapsed >= delay).then_some(i)
            })
            .collect();
        for index in pending {
            // Tooltip bodies are built lazily (`add_detached_deferred_on_demand`),
            // so materialize this one before anything asks it a question — the
            // `tooltip_has_content` check below reads the content widget, and an
            // unbuilt host would answer for a body that does not exist yet.
            let content_id = self.tooltips[index].content_id;
            self.materialize_deferred(content_id);
            // A tooltip with nothing to say must not open. An unresolved or
            // blank i18n key would otherwise pop an empty chromed bubble,
            // which reads as a rendering fault rather than as "no tip here".
            // The content widget decides — see `Widget::tooltip_has_content`,
            // which defaults to `true` so arbitrary bodies are never
            // suppressed by a check they did not opt into.
            // …and ask the *body*, not the host: once materialized the deferred
            // host has handed its widget value to a real child, so probing the
            // host would consult the default `true` and let an empty bubble
            // through on exactly the second hover.
            let body_id = self.tooltip_content_node(content_id);
            if !self
                .arena
                .get(body_id)
                .is_none_or(|node| node.widget.tooltip_has_content())
            {
                let entry = &mut self.tooltips[index];
                entry.hover_start = None;
                entry.real_hover_start = None;
                entry.hover_origin = None;
                continue;
            }
            let entry = &mut self.tooltips[index];
            to_show.push((
                entry.anchor_id,
                entry.content_id,
                entry.placement,
                entry.armed_by_focus,
                entry.armed_by_hold,
            ));
            entry.hover_start = None;
            entry.real_hover_start = None;
            entry.hover_origin = None;
        }
        let sim_now = self.sim_clock;
        let real_now = std::time::Instant::now();
        // Tooltips fade in over `duration_fast` (~120 ms) — matches the
        // MotionTokens recommendation for "tooltip fade, popup fade".
        // Reduced-motion users get an instant snap, and so does the warm
        // reshow path: on a toolbar sweep the whole point of the ~100 ms
        // reshow is that the next tip is *already there*, and a 120 ms fade
        // on top of it costs more than the delay it just saved.
        let fade_duration = if self.prefers_reduced_motion || session_active {
            None
        } else {
            Some(self.theme.motion.duration_fast)
        };
        for (anchor_id, content_id, placement, by_focus, by_hold) in to_show {
            self.arena.activate(content_id);
            // A tip the keyboard summoned has no pointer to leave, so the
            // pointer-leave grace would never fire and it would hang on screen.
            // It ends the way a keyboard user ends things: Escape, a click
            // outside, or focus moving off the anchor. A tip a **hold**
            // summoned is in the same position — the finger has lifted by the
            // time it appears — with one difference: nothing moves focus off it
            // either, so it also carries its own expiry (see
            // `super::touch_route::TOUCH_TOOLTIP_DISMISS`).
            let dismiss = if by_focus || by_hold {
                crate::overlay::DismissBehavior::EscapeOrClickOutside
            } else {
                crate::overlay::DismissBehavior::PointerLeave {
                    delay: std::time::Duration::from_millis(100),
                }
            };
            let mut request = crate::overlay::OverlayRequest::new(
                content_id,
                anchor_id,
                Self::tooltip_overlay_placement(placement),
                dismiss,
            );
            request.fade_duration = fade_duration;
            let oid = if by_hold {
                self.show_overlay_for(request, super::touch_route::TOUCH_TOOLTIP_DISMISS)
            } else {
                self.show_overlay(request)
            };
            if by_focus && let Some(focused) = self.focused {
                self.record_top_focus_restore(focused);
            }
            if let Some(entry) = self
                .tooltips
                .iter_mut()
                .find(|e| e.content_id == content_id)
            {
                entry.overlay_id = Some(oid);
                entry.shown_at_sim = Some(sim_now);
                entry.shown_at_real = Some(real_now);
                entry.promoted_by_focus = by_focus;
                // A focus rest shows the tip but never pins it, so its dwell
                // indicator has no countdown to show.
                entry.dwell_promotes = !by_focus;
                if let Some(sink) = entry.shown_at_sink.as_ref() {
                    sink.set((!by_focus).then_some(real_now));
                }
            }
        }

        // Sticky-on-dwell sweep:
        //   1. Mark every shown rich tooltip's **subtree** needs_paint
        //      so its `paint()` re-runs each layout pass during the
        //      dwell window AND its children (notably the
        //      `DwellIndicator`) repaint with the freshly-set step.
        //      Marking only the root would leave the indicator's
        //      cached_paint in place and the visible wedge stale.
        //   2. Auto-promote any tooltip whose dwell window has
        //      elapsed: flag the entry sticky and swap the overlay's
        //      dismiss behavior to `EscapeOrClickOutside`. Marking
        //      runs even on the promoting frame so `tick_dwell` can
        //      observe `elapsed >= sticky_after` and flip the
        //      indicator to its pin variant.
        let mut to_mark_paint: Vec<WidgetId> = Vec::new();
        let mut to_promote: Vec<WidgetId> = Vec::new();
        for entry in &self.tooltips {
            let Some(sticky_after) = entry.sticky_after else {
                continue;
            };
            if entry.overlay_id.is_none() || entry.is_sticky || !entry.dwell_promotes {
                continue;
            }
            let elapsed = entry
                .shown_at_real
                .map(|t| real_now.saturating_duration_since(t));
            let elapsed = match elapsed {
                Some(e) => e,
                None => continue,
            };
            // Always mark needs_paint on the dwell window — the
            // promoting frame still needs the widget to repaint so
            // tick_dwell can flip the indicator to its pin variant.
            to_mark_paint.push(entry.content_id);
            if elapsed >= sticky_after {
                to_promote.push(entry.content_id);
            }
        }
        for id in to_mark_paint {
            self.arena.mark_subtree_needs_paint(id);
        }
        for content_id in to_promote {
            self.promote_tooltip_to_sticky(content_id);
        }
    }

    /// Retire the tooltip of every control whose own popup is open: a combo
    /// box's list, a popover, a menu. The tip would be drawn over what the user
    /// opened the control for. A pending one is disarmed, so it does not open
    /// as the popup closes either. A pinned tip stays, as on a press.
    fn retire_tooltips_under_open_popups(&mut self) {
        let covered: Vec<usize> = self
            .tooltips
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.is_sticky && (e.overlay_id.is_some() || e.hover_start.is_some()))
            .filter(|(_, e)| {
                self.overlay_manager.stack.iter().any(|o| {
                    (o.anchor == e.anchor_id || o.anchor == e.description_owner_id)
                        && !o.inert
                        && !o.is_dismissing()
                        && !self.tooltips.iter().any(|t| t.content_id == o.content_id)
                })
            })
            .map(|(index, _)| index)
            .collect();
        for index in covered {
            let entry = &mut self.tooltips[index];
            entry.hover_start = None;
            entry.real_hover_start = None;
            entry.hover_origin = None;
            if let Some(overlay_id) = entry.overlay_id {
                self.dismiss_overlay(overlay_id);
            }
        }
    }

    pub(super) fn process_delayed_overlays(&mut self) {
        let sim_now = self.sim_clock;
        let mut noop = crate::window::NoopWindowOps;
        self.process_delayed_overlays_impl(
            |p| sim_now.saturating_duration_since(p.sim_requested_at),
            &mut noop,
        );
    }

    pub(super) fn process_delayed_overlays_real(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let real_now = std::time::Instant::now();
        self.process_delayed_overlays_impl(
            |p| real_now.saturating_duration_since(p.real_requested_at),
            &mut *ops,
        );
    }

    fn process_delayed_overlays_impl(
        &mut self,
        elapsed_fn: impl Fn(&PendingDelayedOverlay) -> std::time::Duration,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let mut ready_indices = Vec::new();
        for (index, pending) in self.pending_delayed_overlays.iter().enumerate() {
            if elapsed_fn(pending) >= pending.delay {
                ready_indices.push(index);
            }
        }

        let mut ready = Vec::new();
        for &index in ready_indices.iter().rev() {
            ready.push(self.pending_delayed_overlays.remove(index));
        }
        ready.reverse();

        let any_shown = !ready.is_empty();
        for pending in ready {
            let content_id = pending.request.content_id;
            // Deferred hover-switch: the sibling submenu that was open
            // while this one was merely pending goes now, not when the
            // pointer first touched the trigger. `preserve` finds
            // nothing yet (this overlay is not on the stack), which is
            // exactly right — everything below the anchor's own overlay
            // goes, and this one is pushed immediately after.
            if pending.replace_siblings {
                let anchor = pending.request.anchor;
                self.dismiss_child_overlays_for_source(anchor, Some(content_id), &mut *ops);
            }
            self.arena.activate(content_id);
            let current_focus = self.focused;
            self.overlay_manager.show(pending.request);
            if let Some(focus_id) = current_focus {
                self.record_top_focus_restore(focus_id);
            }
            self.arena.mark_needs_paint(content_id);
            // The target is named outright, like `WidgetTree::focus`, so it
            // follows the same rule: a composite that cannot take focus hands
            // it to its first Tab stop.
            if let Some(focus_target) = pending.focus_target
                && self.arena.is_active(focus_target)
            {
                let target = self.exact_focus_target(focus_target);
                self.focus_ops(target, &mut *ops);
            }
        }
        if any_shown {
            self.a11y_dirty = true;
        }
    }

    pub(super) fn overlay_ancestor_for_widget(
        &self,
        widget_id: WidgetId,
    ) -> Option<crate::overlay::OverlayId> {
        self.overlay_manager
            .stack
            .iter()
            .rev()
            .find(|overlay| self.is_descendant_of(widget_id, overlay.content_id))
            .map(|overlay| overlay.id)
    }

    pub(super) fn modal_overlay_for_widget(
        &self,
        widget_id: WidgetId,
    ) -> Option<crate::overlay::OverlayId> {
        let mut current = self.overlay_ancestor_for_widget(widget_id);

        while let Some(overlay_id) = current {
            let overlay = self.overlay_manager.overlay(overlay_id)?;
            if overlay.placement.is_modal() {
                return Some(overlay_id);
            }
            current = overlay.parent_overlay;
        }

        None
    }

    /// Whether a modal is up and `widget_id` is behind it.
    ///
    /// A modal leaves reachable its own content, the content of every overlay
    /// above it (a drop-down or a menu opened from inside it) and of any
    /// overlay in a lower band that is anchored in those (the selection
    /// handles of a field inside it). Everything else, the page and whatever
    /// it had open, is behind its scrim: the pointer cannot reach it and the
    /// Tab cycle does not go there. A modal is a `Centered` overlay, the
    /// discriminator the Tab trap and the pointer's hit test already use, and
    /// it stays modal while it fades out, as focus stays in it until it has
    /// gone.
    ///
    /// An assistive technology's request is the one input nothing else stops.
    /// AccessKit's only word for a modal is `Node::set_modal`, a state every
    /// adapter reports and none acts on (`accesskit_atspi_common`
    /// `node.rs:342-344`, `accesskit_windows` `node.rs:735-741`,
    /// `accesskit_macos` `node.rs:1194-1197`): each goes on routing a request
    /// to any node in the tree, and the page stays in it. Leaving the page out
    /// of the walk, as a browser leaves out what a modal dialog makes inert,
    /// is not an option while a node id outlives its removal: AT-SPI declares
    /// a removed node defunct, libatspi keeps that for its path, and
    /// `tools/reader/` measured Orca 46.1 dropping the focus event of the
    /// opener the page came back with ("Ignoring defunct object").
    ///
    /// A menu bar's window-level keys are the other: F10 and Alt+letter reach
    /// the bar wherever focus is, so `teksilo-app` asks this before acting on
    /// one.
    pub fn is_behind_modal(&self, widget_id: WidgetId) -> bool {
        let Some(modal) = self.overlay_manager.topmost_modal() else {
            return false;
        };
        let stack = &self.overlay_manager.stack;
        let Some(at) = stack.iter().position(|overlay| overlay.id == modal.id) else {
            return false;
        };
        let (below, above) = stack.split_at(at);
        let in_modal = |id: WidgetId| {
            above
                .iter()
                .any(|overlay| self.is_descendant_of(id, overlay.content_id))
        };
        !(in_modal(widget_id)
            || below.iter().any(|overlay| {
                self.is_descendant_of(widget_id, overlay.content_id) && in_modal(overlay.anchor)
            }))
    }

    fn menu_ancestor_for_widget(&self, widget_id: WidgetId) -> Option<WidgetId> {
        let mut current = Some(widget_id);
        while let Some(id) = current {
            if let Some(node) = self.arena.get(id) {
                let mut builder = AccessNodeBuilder::new();
                node.widget.accessibility(&mut builder);
                if builder.role() == accesskit::Role::Menu {
                    return Some(id);
                }
            }
            current = self.arena.parent(id);
        }
        None
    }

    pub(super) fn dismiss_child_overlays_for_source(
        &mut self,
        source_widget: WidgetId,
        preserve_content: Option<WidgetId>,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        if let Some(parent_overlay) = self.overlay_ancestor_for_widget(source_widget) {
            let preserve_overlay = preserve_content
                .and_then(|content_id| self.overlay_manager.find_by_content(content_id));
            let mark = self.dismissal_mark();
            let (dismissed, focus_restore) = self
                .overlay_manager
                .dismiss_descendants_of(parent_overlay, preserve_overlay);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.return_focus_after_dismissal(focus_restore, mark, &mut *ops);
            return;
        }

        let Some(menu_root) = self.menu_ancestor_for_widget(source_widget) else {
            return;
        };
        let preserve_overlay = preserve_content
            .and_then(|content_id| self.overlay_manager.find_by_content(content_id));
        let overlay_ids: Vec<crate::overlay::OverlayId> = self
            .overlay_manager
            .stack
            .iter()
            .filter(|overlay| {
                overlay.parent_overlay.is_none()
                    && self.is_descendant_of(overlay.anchor, menu_root)
                    && !preserve_overlay.is_some_and(|keep| {
                        overlay.id == keep
                            || self.overlay_manager.is_descendant_of(overlay.id, keep)
                    })
            })
            .map(|overlay| overlay.id)
            .collect();

        for overlay_id in overlay_ids {
            let mark = self.dismissal_mark();
            let (dismissed, focus_restore) =
                self.overlay_manager.dismiss_with_focus_restore(overlay_id);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.return_focus_after_dismissal(focus_restore, mark, &mut *ops);
        }
    }

    /// Dismiss the menu chain anchored to `source_widget`. Walks from
    /// the source's containing overlay up the `parent_overlay` chain,
    /// collecting every overlay whose content role is *not* a "stop"
    /// role (`Tooltip`, `Dialog`, `AlertDialog`). Dismisses the
    /// topmost collected overlay — `OverlayManager::dismiss` cascades
    /// to descendants, so the entire menu/popover cascade closes in
    /// one go while a hosting tooltip / dialog is preserved.
    ///
    /// Replacement for `dismiss_all_overlays` in menu / dropdown item
    /// activation handlers, where the popover may be hosted inside a
    /// composite tooltip and "all overlays" is too broad.
    pub(super) fn dismiss_self_overlay_chain_for_source(
        &mut self,
        source_widget: WidgetId,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let Some(start) = self.overlay_ancestor_for_widget(source_widget) else {
            return;
        };

        let mut topmost_to_dismiss: Option<crate::overlay::OverlayId> = None;
        let mut current = Some(start);
        while let Some(overlay_id) = current {
            let Some(overlay) = self.overlay_manager.overlay(overlay_id) else {
                break;
            };
            if self.overlay_is_host_surface(overlay_id) {
                break;
            }
            topmost_to_dismiss = Some(overlay_id);
            current = overlay.parent_overlay;
        }

        if let Some(target) = topmost_to_dismiss {
            let mark = self.dismissal_mark();
            let (dismissed, focus_restore) =
                self.overlay_manager.dismiss_with_focus_restore(target);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.return_focus_after_dismissal(focus_restore, mark, &mut *ops);
        }
    }

    /// Whether an overlay is **positioned relative to its anchor** — a panel
    /// that belongs to a control, rather than to the window.
    ///
    /// This is the line between a disclosure and a notification. `Below`,
    /// `Above`, `TrailingEdge`, `AtPointer`, `NearAnchor` and `BelowPreferred`
    /// all place content *at* the widget that opened it: the anchor is a real
    /// relationship, and "focus left that control" is a meaningful thing to say
    /// about them. The viewport-placed variants are not that — `ViewportCorner`
    /// and `FullViewport` say outright that anchor bounds are ignored,
    /// `BottomCenter` is where a snackbar lives, and `Centered` is the modal.
    /// Their `anchor` field is bookkeeping (whatever widget happened to ask),
    /// not a disclosure they hang off.
    ///
    /// Written as an exhaustive `match` on purpose: a placement variant added
    /// later must not quietly inherit whichever answer happened to be the
    /// default, so the compiler makes it a decision.
    fn overlay_is_anchor_positioned(placement: &crate::overlay::OverlayPlacement) -> bool {
        use crate::overlay::OverlayPlacement as P;
        match placement {
            P::Below
            | P::Above
            | P::TrailingEdge
            | P::AtPointer(_)
            | P::AtPointerAvoiding { .. }
            | P::NearAnchor { .. }
            | P::BelowPreferred => true,
            // `AboveSelection` joins the viewport-placed group: what it hangs
            // off is a range of text, not the widget recorded as its anchor.
            // Its lifetime belongs to the selection controller that raised it,
            // which is also why it lives in the text-affordance band.
            // `BelowSelection` is its mirror and answers the same.
            P::Centered
            | P::TopCenter { .. }
            | P::BottomCenter
            | P::ViewportCorner { .. }
            | P::FullViewport
            | P::AboveSelection { .. }
            | P::BelowSelection { .. } => false,
        }
    }

    /// Whether an overlay is one that keyboard focus leaving it should close.
    ///
    /// Four exclusions, all structural rather than declared:
    ///
    /// * Anything **not positioned at its anchor** (see
    ///   [`Self::overlay_is_anchor_positioned`]). That covers the modal — the
    ///   one surface that legitimately *contains* focus (ARIA's Dialog (Modal)
    ///   pattern), which `cycle_focus` already roots Tab traversal at — its
    ///   full-viewport scrim, and the notification surfaces. A snackbar is the
    ///   sharp case: it is shown *from* a focused button and keeps that button
    ///   focused, so an anchor-aware rule would otherwise tear it down on the
    ///   user's very next keystroke, overriding both its timer and
    ///   `.persistent()`. A toast's lifetime belongs to its timer, never to
    ///   where the keyboard happens to be.
    /// * An overlay **already fading out**. Dismissing it again collapses the
    ///   tween it is mid-way through — and a dismissal is usually what moved
    ///   focus here in the first place, so this is the common case, not a
    ///   corner.
    /// * A **tooltip**, owned end-to-end by `tooltip_focus_leave_outside`,
    ///   which asks a deliberately wider question — it keeps a tip alive while
    ///   focus rests on its *anchor*, which is the normal state of a
    ///   focus-promoted tip. Judging it by content alone would kill it the
    ///   moment it appeared.
    /// * An [**inert**](crate::overlay::OverlayRequest::inert) overlay — a value
    ///   readout over a slider, say. Nothing in it can hold focus or be worked
    ///   from the keyboard, so it is not a disclosure focus can walk out of,
    ///   and the widget that raised it decides when it goes, as a tooltip's
    ///   machinery does for a tip.
    ///
    /// Note what is *not* consulted: [`DismissBehavior`](crate::overlay::DismissBehavior).
    /// That enum picks which of Escape / click-outside / hover-out apply, which
    /// is an orthogonal axis — a popover that opted out of click-outside did not
    /// thereby ask to survive being tabbed away from.
    ///
    /// Deliberately *not* `overlay_is_host_surface` either: that matches
    /// `Role::Dialog`, and `PopoverSurface` announces itself as exactly that,
    /// so host-ness would exempt every popover in the framework — the one
    /// surface this rule exists for. Host-ness still stops the walk *above*
    /// the overlay focus left; see `dismiss_overlays_left_by_focus`.
    fn overlay_follows_focus_out(&self, overlay_id: crate::overlay::OverlayId) -> bool {
        let Some(overlay) = self.overlay_manager.overlay(overlay_id) else {
            return false;
        };
        if !Self::overlay_is_anchor_positioned(&overlay.placement) {
            return false;
        }
        if overlay.is_dismissing() {
            return false;
        }
        if overlay.inert {
            return false;
        }
        !self
            .tooltips
            .iter()
            .any(|entry| entry.content_id == overlay.content_id)
    }

    /// The topmost overlay `widget_id` belongs to for focus purposes — either
    /// because it sits *inside* that overlay's content, or because it is the
    /// **anchor** the overlay hangs off.
    ///
    /// The anchor half is not a nicety. A non-searchable `ComboBox` keeps focus
    /// on its own trigger the whole time its dropdown is open, and a
    /// `SearchField` keeps it in the text input while the suggestion list
    /// floats below — in both cases focus is never inside the overlay at all,
    /// so a content-only test would decide nothing was ever open and leave the
    /// panel behind when the user tabbed away. `tooltip_focus_leave_outside`
    /// reached the same conclusion for tips, for the same reason.
    ///
    /// **One pass over the stack, top down, asking both questions at each
    /// level** — not "by content, else by anchor". Those two orderings differ
    /// exactly when a widget is inside one overlay and the anchor of another,
    /// which is the ordinary shape of a dropdown opened inside a modal: a
    /// content-first lookup answers with the *modal*, whose whole point is that
    /// it does not follow focus out, and the dropdown anchored to the very
    /// widget holding focus never gets considered at all. That left a
    /// `ComboBox` panel open over the Settings dialog after Tab had moved on.
    /// Scanning top down instead lets the nearer, more specific overlay win,
    /// because the stack is already ordered by exactly that.
    fn overlay_orbit_for_widget(&self, widget_id: WidgetId) -> Option<crate::overlay::OverlayId> {
        self.overlay_manager
            .stack
            .iter()
            .rev()
            .find(|overlay| {
                self.is_descendant_of(widget_id, overlay.content_id)
                    || (self.overlay_follows_focus_out(overlay.id)
                        && self.is_descendant_of(widget_id, overlay.anchor))
            })
            .map(|overlay| overlay.id)
    }

    /// Close whatever non-modal overlay the keyboard just walked out of.
    ///
    /// Non-modal overlays do not trap Tab — menus, popovers and dropdown
    /// panels implement patterns (Menu, Disclosure, Combobox) that all treat
    /// Tab as an *exit* gesture, not a navigation one. APG is unqualified
    /// about menus in particular: Tab "moves focus out of the menu or menubar,
    /// and closes all menus and submenus". So rather than contain focus, we
    /// let it go and take the overlay down behind it — which is also what
    /// keeps an open panel from hiding the focus ring that just left it
    /// (WCAG 2.2 SC 2.4.11, Focus Not Obscured).
    ///
    /// **Ancestry here is two different questions, and they use two
    /// identically-named helpers.** A submenu's content is `add_detached`, so
    /// it is never an arena descendant of the menu that opened it — only
    /// [`OverlayManager::is_descendant_of`](crate::overlay::OverlayManager::is_descendant_of),
    /// which walks `parent_overlay`, relates the two. Asking
    /// [`Self::is_descendant_of`] (the arena walk) instead would close a menu
    /// the instant its own submenu took focus.
    ///
    /// Walking *up* the chain and dismissing the outermost eligible level is
    /// what delivers APG's plural "all menus": `dismiss` already cascades back
    /// down to every descendant, so one call closes the whole tree.
    ///
    /// Unlike every other dismissal path this one must **not** restore focus to
    /// the overlay's `focus_restore`. The caller has already installed the new
    /// focus target; re-focusing the trigger here would yank it straight back.
    pub(super) fn dismiss_overlays_left_by_focus(
        &mut self,
        old: Option<WidgetId>,
        new_focus: Option<WidgetId>,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let Some(old) = old else {
            return;
        };
        let Some(old_overlay) = self.overlay_orbit_for_widget(old) else {
            return;
        };
        // Deliberately the *content*-only lookup, not the orbit: arriving on an
        // overlay's own anchor is leaving it. That is the trigger — exactly
        // where Escape would have put you — so Shift+Tab off the front of a
        // popover closes it rather than parking an open panel under the focus
        // ring of the button that owns it.
        // `None` is focus cleared outright (`WidgetTree::clear_focus`), which
        // leaves every overlay it was in.
        let new_overlay = new_focus.and_then(|id| self.overlay_ancestor_for_widget(id));

        // Focus went *deeper* into the same cascade — a submenu opening off its
        // parent, a picker inside a popover. Nothing was left behind.
        if let Some(new_overlay) = new_overlay
            && (new_overlay == old_overlay
                || self
                    .overlay_manager
                    .is_descendant_of(new_overlay, old_overlay))
        {
            return;
        }

        if !self.overlay_follows_focus_out(old_overlay) {
            return;
        }

        let mut topmost = old_overlay;
        let mut current = self
            .overlay_manager
            .overlay(old_overlay)
            .and_then(|overlay| overlay.parent_overlay);
        while let Some(overlay_id) = current {
            // Focus backed out to a shallower level of this same cascade (a
            // submenu handing back to the menu that owns it). That level stays;
            // only what sits below it goes.
            if Some(overlay_id) == new_overlay {
                break;
            }
            // Never let a menu take its hosting dialog, composite tooltip or
            // revealed menubar down with it.
            if self.overlay_is_host_surface(overlay_id) {
                break;
            }
            if !self.overlay_follows_focus_out(overlay_id) {
                break;
            }
            topmost = overlay_id;
            current = self
                .overlay_manager
                .overlay(overlay_id)
                .and_then(|overlay| overlay.parent_overlay);
        }

        let dismissed = self.overlay_manager.dismiss(topmost);
        self.dormant_dismissed_content(&dismissed, &mut *ops);
    }

    /// Dismiss every overlay whose content's role is *not* a host
    /// surface (`Tooltip` / `Dialog` / `AlertDialog`). Targets stay
    /// stable across the loop because we resolve ids first, then
    /// dismiss — `OverlayManager::dismiss` cascades to descendants,
    /// so an already-cascaded id is a no-op.
    ///
    /// Replacement for `dismiss_all_overlays` in popover triggers and
    /// pre-show cleanup paths, where the broad "dismiss everything"
    /// semantics also closed an outer composite tooltip or modal
    /// hosting the trigger.
    ///
    /// Focus held inside one of them goes back where it was when the
    /// lowest of them opened.
    pub(super) fn dismiss_all_overlays_except_hosts(
        &mut self,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let to_dismiss: Vec<crate::overlay::OverlayId> = self
            .overlay_manager
            .stack
            .iter()
            .map(|overlay| overlay.id)
            .filter(|&id| !self.overlay_is_host_surface(id))
            .collect();

        // Focus inside one of them is cleared with it. It goes back where it
        // was when the lowest of them opened (the stack runs bottom to top),
        // as Escape would give it back, rather than being left nowhere: a
        // menu bar's menu replaced by its neighbour, or closed from its
        // title, comes through here.
        // The fallback chain then belongs to that same lowest overlay: the
        // removed entry it reads is the first whose target is `restore`.
        let mark = self.dismissal_mark();
        let mut restore = None;
        for overlay_id in to_dismiss {
            let (dismissed, focus_restore) =
                self.overlay_manager.dismiss_with_focus_restore(overlay_id);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            restore = restore.or(focus_restore);
        }
        // As before this used the chain: only when something held focus
        // before the dismissal and nothing live holds it now.
        if mark.focused_before().is_some() && self.focus_left_nowhere() {
            self.return_focus_after_dismissal(restore, mark, &mut *ops);
        }
    }

    /// Whether `overlay_id` is a "host" surface — a tooltip, dialog,
    /// or alert dialog. Host overlays survive `dismiss_all_except_hosts`
    /// and stop the upward walk in `dismiss_self_overlay_chain_for_source`,
    /// so a popover hosted inside a composite tooltip can dismiss
    /// itself (or its menu cascade) without taking the host with it.
    pub(super) fn overlay_is_host_surface(&self, overlay_id: crate::overlay::OverlayId) -> bool {
        let Some(overlay) = self.overlay_manager.overlay(overlay_id) else {
            return false;
        };
        // A modal (an overlay whose placement `is_modal`, see `modal_overlay_for_widget`) is
        // always a host surface: a dropdown / popover / menu opened *inside* a
        // modal must dismiss only its own cascade, never tear down the hosting
        // modal. Without this, a `ComboBox`/menu inside a modal that closes via
        // `dismiss_all_except_hosts` / `dismiss_self_overlay_chain_for_source`
        // walks past the modal (whose content is not a `Dialog`-role widget) and
        // dismisses it too. Same fix that stopped a `TabWidget` overflow menu
        // from closing its hosting composite tooltip, extended to modals.
        if overlay.placement.is_modal() {
            return true;
        }
        let Some(node) = self.arena.get(overlay.content_id) else {
            return false;
        };
        // Prefer an `.access_role(...)` override (e.g. a collapsible
        // `MenuBar`'s bar-content node marked `Role::MenuBar`) over the
        // widget's own role — the override is what the AccessKit walker
        // surfaces, so it must also decide host-ness here. Without this,
        // the revealed bar would not be recognised as a host and
        // `dismiss_all_except_hosts` (called when a menu opens) would
        // tear it down mid-navigation.
        let role = node
            .access_overrides
            .as_ref()
            .and_then(|o| o.role)
            .unwrap_or_else(|| {
                let mut builder = AccessNodeBuilder::new();
                node.widget.accessibility(&mut builder);
                builder.role()
            });
        matches!(
            role,
            accesskit::Role::Tooltip
                | accesskit::Role::Dialog
                | accesskit::Role::AlertDialog
                | accesskit::Role::MenuBar
        )
    }

    pub(super) fn dismiss_modal_for_source(
        &mut self,
        source_widget: WidgetId,
        ops: &mut dyn crate::window::WindowOps,
    ) -> bool {
        let Some(modal_overlay) = self.modal_overlay_for_widget(source_widget) else {
            return false;
        };
        self.dismiss_modal_overlay(modal_overlay, ops);
        true
    }

    /// Close the topmost in-tree modal that is not already on its way out,
    /// for a `dismiss_modal` whose context has no modal of its own (an async
    /// completion, a post-mount action): `false` when none is open.
    pub(super) fn dismiss_topmost_modal(&mut self, ops: &mut dyn crate::window::WindowOps) -> bool {
        let Some(modal_overlay) = self
            .overlay_manager
            .stack
            .iter()
            .rev()
            .find(|overlay| overlay.placement.is_modal() && !overlay.is_dismissing())
            .map(|overlay| overlay.id)
        else {
            return false;
        };
        self.dismiss_modal_overlay(modal_overlay, ops);
        true
    }

    fn dismiss_modal_overlay(
        &mut self,
        modal_overlay: crate::overlay::OverlayId,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let mark = self.dismissal_mark();
        let (dismissed, focus_restore) = self
            .overlay_manager
            .dismiss_with_focus_restore(modal_overlay);
        self.dormant_dismissed_content(&dismissed, &mut *ops);
        self.return_focus_after_dismissal(focus_restore, mark, &mut *ops);
    }

    pub fn is_descendant_of(&self, widget_id: WidgetId, ancestor: WidgetId) -> bool {
        if widget_id == ancestor {
            return true;
        }
        let mut current = self.arena.parent(widget_id);
        while let Some(parent_id) = current {
            if parent_id == ancestor {
                return true;
            }
            current = self.arena.parent(parent_id);
        }
        false
    }

    /// Whether `widget_id` is the root content node of an active overlay
    /// (an open menu, popover, dialog, …). Menus and popovers move keyboard
    /// focus onto their whole content container while navigating items via
    /// an internal highlight index, so the focus-tooltip path must not treat
    /// that container's focus as a per-item trigger (it would surface every
    /// descendant's rich tooltip at once).
    fn is_overlay_content_root(&self, widget_id: WidgetId) -> bool {
        self.overlay_manager.find_by_content(widget_id).is_some()
    }

    /// Called when a widget gains keyboard focus. For any *rich* tooltip (one
    /// with `sticky_after` set) whose anchor contains `widget_id`, **arm** the
    /// tooltip's ordinary show delay: it appears only if focus comes to rest,
    /// and it is never promoted by that rest. Only a pointer resting on the
    /// anchor (or a hold) makes it sticky, through the dwell sweep, and the
    /// explicit routes (the tip's Focus action, its keys) stay.
    ///
    /// Both halves mirror the pointer deliberately. A tip that appeared the
    /// instant focus arrived strobed across a row of tooltipped buttons as the
    /// user Tabbed through, the same way a tip on pointer-*enter* (rather than
    /// pointer-*pause*) would flicker across a toolbar.
    ///
    /// Focus arriving, or resting, is not a statement of intent to enter the
    /// tip: Tab passes through controls constantly, and a reader resting on
    /// one to hear it is listening, not asking for a panel. A tip promoted by
    /// a focus rest turned that into a persistent `Role::Dialog` that took the
    /// next Tab stop. The surface stays an ephemeral `Role::Tooltip`,
    /// reachable to screen readers through the anchor's own description, and
    /// out of the Tab order (see `cycle_focus`).
    ///
    /// Plain tooltips (no `sticky_after`) are deliberately NOT
    /// auto-shown on focus: their text reaches assistive tech as the
    /// anchor's description, copied onto it by the a11y tree pass while
    /// the tooltip is hidden and written from its `described_by`
    /// relation while it is shown (no AccessKit adapter reads the
    /// relation itself). That is the W3C-recommended pattern for
    /// supplementary hints.
    pub(super) fn tooltip_focus_enter(&mut self, widget_id: WidgetId) {
        // Two ways a registered rich/composite tooltip can relate to the
        // focus target:
        //   • direct  — focus landed ON the anchor or somewhere inside it
        //     (an ordinary focusable control, a self-anchored focusable
        //     widget, and composites whose focus sinks into an inner field).
        //     Always show.
        //   • reverse — the anchor sits strictly *inside* the focused widget.
        //     This exists for composing controls (e.g. `Button`) that keep
        //     focus on their outer node but anchor the tooltip on an inner
        //     body root. Show ONLY when the focused widget is a single
        //     such control — never when it is a *container* that merely
        //     happens to be focusable and owns many tooltip-bearing
        //     descendants (an open `MenuList`, whose whole panel receives
        //     focus while items are navigated by an internal highlight
        //     index), or every descendant's rich tooltip fires at once — the
        //     "wall of tooltips".
        //
        // The two arms are mutually exclusive (`if` / `else if`): a widget
        // that anchors its own tooltip to its `self_id` (`TabHeader`,
        // `ColorSwatch`) satisfies BOTH predicates because `is_descendant_of`
        // is reflexive — routing it to `direct` only avoids a duplicate
        // `show_overlay` (which would leak the first overlay).
        type ToShow = (WidgetId, WidgetId, crate::overlay::TooltipPlacement);
        let mut direct: Vec<ToShow> = Vec::new();
        let mut reverse: Vec<ToShow> = Vec::new();
        for e in &self.tooltips {
            if e.sticky_after.is_none() || e.overlay_id.is_some() || e.suppressed_until_focus_leaves
            {
                continue;
            }
            if self.is_descendant_of(widget_id, e.anchor_id) {
                direct.push((e.anchor_id, e.content_id, e.placement));
            } else if self.is_descendant_of(e.anchor_id, widget_id) {
                reverse.push((e.anchor_id, e.content_id, e.placement));
            }
        }
        let mut to_show = direct;
        // A reverse match is a single composing control only when it resolves
        // to exactly one anchor and the focused node is not itself a menu /
        // popover content root. Otherwise it is a container fan-out — skip it.
        if reverse.len() == 1 && !self.is_overlay_content_root(widget_id) {
            to_show.extend(reverse);
        }

        // Arm the same pending-delay timer the pointer path arms — do not show
        // now. Focus arriving is not intent, and Tab moves fast: showing on
        // arrival made a sweep across a row of tooltipped buttons strobe a tip
        // at every stop. The pointer has always required a *pause* before a tip
        // appears; the keyboard equivalent is focus coming to rest, so it waits
        // out the same `delay` (and gets the same warm-reshow discount inside a
        // session). `hover_origin` stays `None`: there is no pointer to apply
        // the stationary-slop filter to.
        let sim_now = self.sim_clock;
        let real_now = std::time::Instant::now();
        for (_anchor_id, content_id, _placement) in to_show {
            if let Some(entry) = self
                .tooltips
                .iter_mut()
                .find(|e| e.content_id == content_id)
            {
                entry.hover_start = Some(sim_now);
                entry.real_hover_start = Some(real_now);
                entry.hover_origin = None;
                entry.armed_by_focus = true;
                entry.armed_by_hold = false;
            }
        }
    }

    /// Surface the tooltip of a keyboard-highlighted menu item immediately
    /// (no dwell), positioned per its own `TooltipPlacement`, and dismiss the
    /// previously-highlighted item's tooltip. Real keyboard focus stays on the
    /// enclosing `MenuList` (for key handling); this is keyed on `item_id`.
    ///
    /// The tooltip is shown as a `Manual`-dismiss **child overlay of the
    /// enclosing menu**, so closing the menu (Escape / click-outside / the
    /// opener) cascades the tooltip away automatically, and a single Escape
    /// reaches the menu rather than only clearing the tooltip.
    pub(super) fn show_highlight_tooltip(
        &mut self,
        item_id: WidgetId,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // Clear (and reconcile) any currently-shown highlight tooltip first —
        // moving the highlight replaces it; a tooltip-less target clears it.
        self.clear_highlight_tooltip(&mut *ops);

        // Find the single tooltip anchored within the highlighted item's
        // subtree (a `MenuItem` anchors to its inner body root). Skip if it is
        // already shown or the item carries no tooltip.
        let found = self.tooltips.iter().find_map(|e| {
            if e.overlay_id.is_none() && self.is_descendant_of(e.anchor_id, item_id) {
                Some((e.anchor_id, e.content_id, e.placement))
            } else {
                None
            }
        });
        let Some((anchor_id, content_id, placement)) = found else {
            return;
        };

        let parent_overlay = self.overlay_ancestor_for_widget(item_id);
        self.arena.activate(content_id);
        let fade_duration = if self.prefers_reduced_motion {
            None
        } else {
            Some(self.theme.motion.duration_fast)
        };
        let mut request = crate::overlay::OverlayRequest::new(
            content_id,
            anchor_id,
            Self::tooltip_overlay_placement(placement),
            crate::overlay::DismissBehavior::Manual,
        );
        request.parent_overlay = parent_overlay;
        request.fade_duration = fade_duration;
        let oid = self.show_overlay(request);
        let real_now = std::time::Instant::now();
        let sim_now = self.sim_clock;
        if let Some(entry) = self
            .tooltips
            .iter_mut()
            .find(|e| e.content_id == content_id)
        {
            entry.overlay_id = Some(oid);
            entry.shown_at_sim = Some(sim_now);
            entry.shown_at_real = Some(real_now);
            if let Some(sink) = entry.shown_at_sink.as_ref() {
                sink.set(Some(real_now));
            }
        }
        self.highlight_tooltip = Some((oid, content_id));
    }

    /// Dismiss the keyboard-highlight tooltip if one is showing, resetting its
    /// entry so it can re-show later. Safe to call when none is active or when
    /// the overlay was already cascade-dismissed by a menu close (the tracked
    /// id is simply no longer in the stack).
    pub(super) fn clear_highlight_tooltip(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let Some((oid, content_id)) = self.highlight_tooltip.take() else {
            return;
        };
        if self.overlay_manager.stack.iter().any(|o| o.id == oid) {
            let dismissed = self.overlay_manager.dismiss(oid);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
        }
        if let Some(entry) = self
            .tooltips
            .iter_mut()
            .find(|e| e.content_id == content_id)
        {
            entry.overlay_id = None;
            entry.shown_at_sim = None;
            entry.shown_at_real = None;
            if let Some(sink) = entry.shown_at_sink.as_ref() {
                sink.set(None);
            }
        }
    }

    /// Called when focus moves to a new widget. Dismisses every
    /// focus-promoted rich tooltip whose anchor- and tooltip-content
    /// subtrees both fail to contain the new focus — so Tab'ing INTO
    /// a sticky tooltip to click a link keeps it up, but Tab'ing
    /// past it onto unrelated controls closes it (preventing sticky
    /// accumulation as the user navigates through a form).
    ///
    /// Pointer-dwelled stickies (`promoted_by_focus == false`)
    /// survive focus changes intact — they're dismissed only via
    /// Escape or click-outside, matching the existing mouse UX.
    pub(super) fn tooltip_focus_leave_outside(
        &mut self,
        new_focus: Option<WidgetId>,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let to_dismiss: Vec<crate::overlay::OverlayId> = self
            .tooltips
            .iter()
            .filter(|e| e.promoted_by_focus && e.overlay_id.is_some())
            .filter(|e| {
                let in_scope = new_focus
                    .map(|nf| {
                        // In scope when the new focus lands in either
                        // the anchor's subtree or the tooltip content's
                        // subtree — covers Tab-to-anchor, Tab-deeper-
                        // inside-anchor, and Tab-into-tooltip.
                        self.is_descendant_of(nf, e.anchor_id)
                            || self.is_descendant_of(e.anchor_id, nf)
                            || self.is_descendant_of(nf, e.content_id)
                    })
                    .unwrap_or(false);
                !in_scope
            })
            .filter_map(|e| e.overlay_id)
            .collect();

        for oid in to_dismiss {
            let dismissed = self.overlay_manager.dismiss(oid);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
        }

        // Focus moved on before the delay ripened: disarm, or the tip would
        // still open a beat later, over a control the user has already left.
        for e in &mut self.tooltips {
            if e.armed_by_focus && e.overlay_id.is_none() {
                e.hover_start = None;
                e.real_hover_start = None;
                e.armed_by_focus = false;
            }
        }

        // Focus has landed somewhere new: any entry it is now outside of has
        // had its Escape-suppression served. Tabbing away and back must
        // re-summon the tip, or one Escape would mute that anchor forever.
        let served: Vec<usize> = self
            .tooltips
            .iter()
            .enumerate()
            .filter(|(_, e)| e.suppressed_until_focus_leaves)
            .filter(|(_, e)| {
                let still_inside = new_focus
                    .map(|nf| {
                        self.is_descendant_of(nf, e.anchor_id)
                            || self.is_descendant_of(nf, e.content_id)
                    })
                    .unwrap_or(false);
                !still_inside
            })
            .map(|(i, _)| i)
            .collect();
        for i in served {
            self.tooltips[i].suppressed_until_focus_leaves = false;
        }
    }

    /// Whether a pointer hover over `widget_id` should count as a hover
    /// of `anchor_id` for tooltip purposes.
    ///
    /// `widget_id` must be a descendant-or-self of `anchor_id`, AND no
    /// active-overlay boundary may separate them. The second clause is
    /// what stops a tooltip leaking onto overlay content that merely
    /// *remains* an arena child of its anchor: a `ComboBox`'s dropdown
    /// panel, a `PopoverButton`'s popover, a menu — all are kept under
    /// their trigger in the arena (for hit-test / a11y / teardown) but
    /// are shown as overlays. Hovering one of their rows is a hover of
    /// the *overlay*, not of the anchor's own chrome, so the anchor's
    /// (or any ancestor's) tooltip must not fire.
    ///
    /// Concretely: if the hovered widget lives inside an active overlay
    /// whose content subtree does **not** contain the anchor, the hover
    /// is on the overlay and we return `false`. A tooltip attached to a
    /// widget *inside* the overlay (e.g. a dropdown row's own tooltip)
    /// still fires, because that anchor is itself within the overlay's
    /// content subtree.
    fn tooltip_hover_targets_anchor(&self, widget_id: WidgetId, anchor_id: WidgetId) -> bool {
        if !self.is_descendant_of(widget_id, anchor_id) {
            return false;
        }
        if let Some(overlay_id) = self.overlay_ancestor_for_widget(widget_id)
            && let Some(content_id) = self
                .overlay_manager
                .overlay(overlay_id)
                .map(|o| o.content_id)
            && !self.is_descendant_of(anchor_id, content_id)
        {
            return false;
        }
        true
    }

    /// Arm the dwell for the tooltip that owns this hover.
    ///
    /// A hover target can sit inside several tooltip anchors at once (a row
    /// with its own tip inside a panel with a tip). Only the **innermost**
    /// anchor arms: it is the most specific description of what the pointer is
    /// actually over, and arming the outer ones too would let two tooltips
    /// mature and open simultaneously, one on top of the other.
    ///
    /// "Innermost" is measured by arena depth from the hovered widget, so
    /// nesting order — not the order the anchors happened to be attached in —
    /// decides the winner.
    /// The tooltip entry a pointer over `widget_id` should surface: the
    /// **innermost** one whose anchor is `widget_id` or an ancestor of it.
    ///
    /// Shared by the hover arm and by the tree-owned hold route
    /// ([`super::touch_route`]) so a hold and a hover cannot pick different
    /// tips for the same node.
    pub(super) fn tooltip_index_for(&self, widget_id: WidgetId) -> Option<usize> {
        self.tooltips
            .iter()
            .enumerate()
            .filter(|(_, entry)| self.tooltip_hover_targets_anchor(widget_id, entry.anchor_id))
            .filter_map(|(index, entry)| {
                self.ancestor_distance(widget_id, entry.anchor_id)
                    .map(|depth| (depth, index))
            })
            .min()
            .map(|(_, index)| index)
    }

    pub(super) fn tooltip_pointer_enter(&mut self, widget_id: WidgetId) {
        let Some(index) = self.tooltip_index_for(widget_id) else {
            return;
        };
        // Don't restart a timer for a tip that is already showing. A tip focus
        // showed does become a pointer dwell, though: the pointer resting on
        // its anchor earns stickiness over the usual window, from now.
        if self.tooltips[index].overlay_id.is_some() {
            let entry = &mut self.tooltips[index];
            if entry.promoted_by_focus && !entry.is_sticky && !entry.dwell_promotes {
                let real_now = std::time::Instant::now();
                entry.dwell_promotes = true;
                entry.shown_at_sim = Some(self.sim_clock);
                entry.shown_at_real = Some(real_now);
                if let Some(sink) = entry.shown_at_sink.as_ref() {
                    sink.set(Some(real_now));
                }
            }
            return;
        }
        self.tooltips[index].hover_start = Some(self.sim_clock);
        self.tooltips[index].real_hover_start = Some(std::time::Instant::now());
        self.tooltips[index].hover_origin = self.hover_owner_position();
        self.tooltips[index].armed_by_focus = false;
        self.tooltips[index].armed_by_hold = false;
        self.arena.mark_needs_paint(self.tooltips[index].anchor_id);
    }

    /// Number of parent hops from `widget_id` up to `ancestor`, or `None` if
    /// `ancestor` is not on the chain. `0` when they are the same widget.
    fn ancestor_distance(&self, widget_id: WidgetId, ancestor: WidgetId) -> Option<usize> {
        let mut current = widget_id;
        let mut depth = 0usize;
        loop {
            if current == ancestor {
                return Some(depth);
            }
            current = self.arena.parent(current)?;
            depth += 1;
        }
    }

    /// Cancel tooltip activity on a pointer press.
    ///
    /// A press is a statement that the user already knows what the control
    /// does: a pending dwell is cancelled (so a tooltip does not pop *after*
    /// the click that answered it), and a shown non-sticky tooltip is
    /// dismissed (so it stops covering what was just clicked). Re-hovering
    /// restarts the delay from scratch, matching Windows and GTK.
    ///
    /// Pointer-dwelled **sticky** tooltips are left alone — they are an
    /// interactive surface the user deliberately pinned, and they own their
    /// own Escape / click-outside dismissal.
    /// `at` is the press position, when there is one. A press landing *inside*
    /// a tooltip's own surface is the user reaching into it (a rich tooltip's
    /// inline link), not dismissing it, so that tooltip is spared.
    pub(super) fn tooltip_pointer_press(&mut self, at: Option<teksilo_canvas::Point>) {
        // Only a press holds the dwell back: a window deactivation or Escape
        // (no position) retires the tips but says nothing about the hover.
        if at.is_some() {
            self.tooltip_dwell_held = true;
        }
        let mut to_dismiss = Vec::new();
        let candidates: Vec<(usize, Option<crate::overlay::OverlayId>)> = self
            .tooltips
            .iter()
            .enumerate()
            .map(|(i, e)| (i, if e.is_sticky { None } else { e.overlay_id }))
            .collect();
        for (index, overlay_id) in candidates {
            // Content rect only — deliberately NOT `pointer_inside_overlay_region`,
            // which also counts the anchor (it exists to keep the tip alive
            // while the pointer crosses the gap). A press on the *anchor* is
            // exactly the case that must dismiss.
            // A tip that takes no hits (a plain one) has no inside: the press
            // was the covered control's, and the tip it covers must go.
            let body = self.tooltip_content_node(self.tooltips[index].content_id);
            let takes_hits = !self
                .arena
                .get(body)
                .is_some_and(|node| node.hit_transparent);
            let inside = match (overlay_id, at) {
                (Some(oid), Some(pos)) => {
                    takes_hits
                        && self
                            .overlay_content_bounds(oid)
                            .is_some_and(|rect| rect.contains(pos))
                }
                _ => false,
            };
            if inside {
                continue;
            }
            let entry = &mut self.tooltips[index];
            entry.hover_start = None;
            entry.real_hover_start = None;
            entry.hover_origin = None;
            if let Some(oid) = overlay_id {
                to_dismiss.push(oid);
            }
        }
        for overlay_id in to_dismiss {
            self.dismiss_overlay(overlay_id);
        }
    }

    /// Retire shown tooltips on **Escape**, without consuming the key.
    ///
    /// WCAG 1.4.13 (Content on Hover or Focus) requires that hover content can
    /// be dismissed without moving the pointer or focus, and Escape is the
    /// mechanism everyone expects. What it does **not** require is that the
    /// keystroke stop there — and stopping there is a bug with real teeth,
    /// because a tooltip is up far more often than anyone realises. A writer
    /// renaming a table cell, pointer resting where they clicked, presses
    /// Escape to abandon the rename: the tip they were not looking at silently
    /// goes away and the editor stays open. Press it again and it works. It
    /// reads as "Escape does nothing", and it is why an Escape-cancels
    /// affordance anywhere in an app is unreliable rather than plainly broken.
    ///
    /// So this runs *before* the overlay stack's own Escape walk and returns no
    /// verdict: the tips go, and the key carries on to whatever the user
    /// actually meant it for — a menu, a popover, or the focused widget.
    /// Retiring them first also means that walk can no longer pick a tooltip as
    /// its target, which is what used to swallow the press.
    ///
    /// Sticky tooltips are untouched, exactly as on a pointer press: the user
    /// deliberately pinned those, and they own their own Escape handling.
    pub(super) fn tooltip_escape_pressed(&mut self) {
        // No position — the same "every non-sticky tip goes" case as a window
        // deactivation. A key press has nowhere to be "inside".
        self.tooltip_pointer_press(None);
    }

    /// Retire every [inert](crate::overlay::OverlayRequest::inert) overlay Escape may close, without consuming the key
    /// and without moving focus.
    ///
    /// [`tooltip_escape_pressed`](Self::tooltip_escape_pressed)'s rule for
    /// what is not a registered tooltip: a value readout raised by a hovered
    /// control is up while the user types in a field elsewhere, and an Escape
    /// spent on it is an Escape the field never sees. Content shown on hover or
    /// focus still has to be dismissible without moving either (WCAG 2.2 SC
    /// 1.4.13), and this is what dismisses it. Runs ahead of the stack's own
    /// Escape walk, which steps over inert overlays.
    pub(super) fn inert_overlays_escape_pressed(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let dismissed = self.overlay_manager.dismiss_inert_on_escape();
        if !dismissed.is_empty() {
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.a11y_dirty = true;
        }
    }

    /// Retire hover tooltips when the window stops being active.
    ///
    /// Same shape as [`tooltip_pointer_press`](Self::tooltip_pointer_press) —
    /// pending dwells cancelled, shown non-sticky tips dismissed, pinned
    /// stickies preserved — but triggered by the window losing focus rather
    /// than by a click.
    pub(super) fn tooltip_window_deactivated(&mut self) {
        // No position: the window is going away, so every non-sticky tip goes
        // with it regardless of where the pointer happened to be.
        self.tooltip_pointer_press(None);
    }

    /// Cancel every pending (not-yet-shown) tooltip dwell.
    ///
    /// Called when a drag session starts: the pointer is now carrying
    /// something, and a tooltip that pops mid-drag is a stray overlay in the
    /// user's way. `process_tooltips_real` runs from the layout pass, which a
    /// drag keeps driving, so the dwell would otherwise mature and show even
    /// though the pointer-move path is short-circuited for the drag.
    pub(crate) fn tooltip_cancel_pending_dwell(&mut self) {
        for entry in &mut self.tooltips {
            if entry.overlay_id.is_none() {
                entry.hover_start = None;
                entry.real_hover_start = None;
                entry.hover_origin = None;
            }
        }
    }

    /// Restart a pending tooltip's delay when the pointer keeps moving
    /// inside the same anchor beyond the stationary slop. Called from
    /// pointer-move when the hover target has not changed.
    pub(super) fn tooltip_pointer_moved(
        &mut self,
        widget_id: WidgetId,
        position: teksilo_canvas::Point,
    ) {
        let matching: Vec<usize> = self
            .tooltips
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.overlay_id.is_none()
                    && entry.hover_start.is_some()
                    && !entry.armed_by_focus
                    && self.tooltip_hover_targets_anchor(widget_id, entry.anchor_id)
            })
            .map(|(index, _)| index)
            .collect();
        if matching.is_empty() {
            return;
        }
        let now = self.sim_clock;
        let real_now = std::time::Instant::now();
        let slop = super::TOOLTIP_STATIONARY_SLOP;
        let slop_sq = slop * slop;
        for index in matching {
            let origin = match self.tooltips[index].hover_origin {
                Some(o) => o,
                None => {
                    // Enter happened without a recorded position (tests that
                    // call `tooltip_pointer_enter` directly) — adopt this
                    // position as the origin without restarting the timer.
                    self.tooltips[index].hover_origin = Some(position);
                    continue;
                }
            };
            let dx = position.x - origin.x;
            let dy = position.y - origin.y;
            if dx * dx + dy * dy <= slop_sq {
                continue;
            }
            // Pointer has moved meaningfully since hover began — restart.
            self.tooltips[index].hover_start = Some(now);
            self.tooltips[index].real_hover_start = Some(real_now);
            self.tooltips[index].hover_origin = Some(position);
        }
    }

    /// Promote a shown tooltip from "ephemeral hover" to "sticky".
    ///
    /// - Flags the tooltip entry as sticky so
    ///   `tooltip_pointer_press`
    ///   no longer auto-dismisses it,
    /// - Swaps the overlay's dismiss behavior to
    ///   `EscapeOrClickOutside` so clicking anywhere off the tooltip
    ///   (or pressing Escape) closes it.
    ///
    /// The entry is **not** removed: when the user later dismisses
    /// the sticky overlay, `dormant_dismissed_content` resets the
    /// entry back to its initial state so a future hover re-shows
    /// the tooltip from scratch.
    ///
    /// Called by the auto-promote sweep in `process_tooltips_impl` once the
    /// dwell timer reaches its threshold, and reachable from a widget through
    /// `BuildContext::promote_tooltip_to_sticky`.
    pub fn promote_tooltip_to_sticky(&mut self, content_id: WidgetId) {
        let Some(entry) = self
            .tooltips
            .iter_mut()
            .find(|entry| entry.content_id == content_id)
        else {
            return;
        };
        if entry.is_sticky {
            return;
        }
        entry.is_sticky = true;
        let overlay_id = entry.overlay_id;
        if let Some(overlay_id) = overlay_id {
            self.overlay_manager.set_dismiss(
                overlay_id,
                crate::overlay::DismissBehavior::EscapeOrClickOutside,
            );
        }
    }

    pub(super) fn tooltip_pointer_leave(
        &mut self,
        widget_id: WidgetId,
        _ops: &mut dyn crate::window::WindowOps,
    ) {
        let matching: Vec<usize> = self
            .tooltips
            .iter()
            .enumerate()
            .filter(|(_, entry)| self.is_descendant_of(widget_id, entry.anchor_id))
            .map(|(index, _)| index)
            .collect();
        for index in matching {
            // A pointer that only passed over the anchor of a tip focus showed
            // does not leave it to ripen into a sticky one: the tip goes back
            // to not promoting.
            let entry = &mut self.tooltips[index];
            if entry.promoted_by_focus && !entry.is_sticky && entry.dwell_promotes {
                entry.dwell_promotes = false;
                if let Some(sink) = entry.shown_at_sink.as_ref() {
                    sink.set(None);
                }
            }
            // Cancel any pending (not-yet-shown) dwell so re-hovering restarts
            // the delay timer.
            self.tooltips[index].hover_start = None;
            self.tooltips[index].real_hover_start = None;
            self.tooltips[index].hover_origin = None;
            // Audit G12 (WCAG 1.4.13 Hoverable): do NOT dismiss a *shown*
            // tooltip here on anchor-leave — that killed it the instant the
            // pointer crossed the 8px gap toward the tooltip. Dismissal of a
            // shown (non-sticky) tooltip is owned by the overlay stack's
            // `PointerLeave { 100ms }` machinery (process_pointer_leave_overlays_real,
            // run every frame), whose `pointer_inside_overlay_region` keeps the
            // overlay alive while the pointer is over EITHER the anchor or the
            // tooltip and dismisses only after 100ms outside both. Sticky
            // tooltips are dismissed via Escape / click-outside. The stale
            // overlay_id left when that machinery dismisses the overlay is
            // reconciled at the top of `process_tooltips_impl`.
        }
    }

    /// Returns the earliest of every deadline the tree owes the event loop —
    /// pending tooltips and their dwell steps, delayed overlays, overlay
    /// auto-dismiss / pointer-leave / fade removal, animations, animated
    /// quads, input gestures, an explicit wake-at and the per-frame tick
    /// (if any).
    pub fn next_timer_deadline(&self) -> Option<std::time::Instant> {
        self.next_timer_deadline_source().map(|(at, _)| at)
    }

    /// [`next_timer_deadline`](Self::next_timer_deadline), with the name of
    /// the timer that sets it: `tooltip`, `tooltip_dwell`,
    /// `delayed_overlay`, `overlay_auto_dismiss`, `overlay_pointer_leave`,
    /// `overlay_fade`, `animation`, `animated_quad`, `gesture`, `wake_at` (a
    /// caret blink, a held-back accessibility delivery, a toast timer) or
    /// `frame_tick`. The first named when several are due at once. Read by
    /// `TEKSILO_IDLE_TRACE`'s `woken_by` counts.
    #[doc(hidden)]
    pub fn next_timer_deadline_source(&self) -> Option<(std::time::Instant, &'static str)> {
        let now = std::time::Instant::now();
        let session_active = self.tooltip_session_active_real(now);
        let tooltip_deadline = self
            .tooltips
            .iter()
            .filter(|entry| entry.overlay_id.is_none())
            .filter_map(|entry| {
                let start = entry.real_hover_start?;
                let delay = self.effective_tooltip_delay(entry.delay, session_active);
                Some(start + delay)
            })
            .min();

        // Sticky-on-dwell wake-ups: once a rich tooltip is shown, wake once per
        // indicator step (500 ms for the default 2 s promotion) so the step
        // indicator advances and the promotion fires, even with the pointer
        // held still. Without these deadlines the loop would only wake on user
        // input, freezing the dwell counter. The step is derived per entry from
        // its own `sticky_after` rather than hardcoded, so a caller with a
        // non-default promotion window still gets evenly-spaced wake-ups.
        //
        // The step boundary is rounded off `last_frame_time` (the last rendered
        // frame) — NOT `Instant::now()`. The app's `request_redraw_due`
        // re-derives this deadline at each timer wake and only redraws windows
        // whose `deadline <= now`. If we rounded off `now`, then at the instant
        // a 500 ms boundary's wake fires, `elapsed` has just crossed it and the
        // boundary would already have rolled forward to the NEXT step (a future
        // instant) — so `deadline <= now` would never hold and the window would
        // never redraw. The dwell then only advanced when some unrelated input
        // event happened to redraw the window (the "only updates on mouse move"
        // bug). Pinning the boundary to `last_frame_time` keeps the deadline
        // `<= now` at its own wake until a render actually advances the frame
        // time to the next step — one redraw per 500 ms boundary, no free-run.
        let ref_time = self.last_frame_time.unwrap_or_else(std::time::Instant::now);
        let dwell_tooltip_deadline = self
            .tooltips
            .iter()
            .filter_map(|entry| {
                let sticky_after = entry.sticky_after?;
                let shown_at = entry.shown_at_real?;
                if entry.overlay_id.is_none() || entry.is_sticky || !entry.dwell_promotes {
                    return None;
                }
                let dwell_step = sticky_after / super::TOOLTIP_DWELL_STEPS;
                if dwell_step.is_zero() {
                    return None;
                }
                let elapsed = ref_time.saturating_duration_since(shown_at);
                if elapsed >= sticky_after {
                    return None;
                }
                // Round up to the next step boundary so each wake-up lands on a
                // 500 ms / 1 s / 1.5 s / 2 s mark (measured at the last frame).
                let steps_passed = (elapsed.as_millis() / dwell_step.as_millis()) as u32;
                let next_step_at = shown_at + dwell_step * (steps_passed + 1);
                Some(next_step_at.min(shown_at + sticky_after))
            })
            .min();
        let delayed_overlay_deadline = self
            .pending_delayed_overlays
            .iter()
            .map(|pending| pending.real_requested_at + pending.delay)
            .min();
        let auto_dismiss_deadline = self.overlay_manager.next_auto_dismiss_deadline();
        // Hover-opened overlays (every shown tooltip, hover submenus) dismiss
        // on a `PointerLeave { delay }` grace that only advances when a frame
        // runs. The pointer's last motion event is the *start* of that grace,
        // not a reason to wake at its end — so without this term a tooltip the
        // user has walked away from stays on screen for as long as the app
        // stays idle.
        let pointer_leave_deadline = self.overlay_manager.next_pointer_leave_deadline();
        // A fade-out defers the overlay's removal by the tween's duration, and
        // that removal is what parks the content. The tween's own scheduler
        // deadline usually wakes the loop at the same instant, but only while
        // the tween is registered — a fade that is cancelled, completed early
        // or never scheduled (reduced motion) leaves nothing else to wake for,
        // and the surface stays on screen until unrelated input arrives.
        let fade_dismiss_deadline = self.overlay_manager.next_fade_dismiss_deadline();
        let animation_deadline = self
            .animation_scheduler
            .next_deadline(&self.arena, self.paint_epoch);
        // Same pattern for the shader-driven animated-quad registry —
        // without this the event loop sleeps between frame intervals
        // and shader-driven animations only advance on unrelated
        // wakes (mouse move, scroll), producing a visible staircase.
        let animated_quad_deadline = self
            .animated_quads
            .next_deadline(&self.arena, self.paint_epoch);
        // Every deadline the input layer owns — a pending long press, a
        // press-feedback delay, a live fling simulation — folded into the one
        // `WaitUntil` over the one clock. Without the fling term a coast would
        // only advance on unrelated wakes, which is a list that scrolls when
        // the mouse happens to move.
        let gesture_deadline = self.next_input_deadline();
        let wake_at_deadline = self.pending_wake_at.get();
        // Per-frame-effect path (Pulse / Cycle / caret blink / drag
        // auto-scroll): a fixed 60 Hz deadline instead of the old
        // `ControlFlow::Poll` free-run, so continuous animations render
        // at 60 Hz regardless of the display's refresh rate. See
        // `frame_tick_deadline`.
        let frame_tick_deadline = self.frame_tick_deadline();

        [
            (tooltip_deadline, "tooltip"),
            (dwell_tooltip_deadline, "tooltip_dwell"),
            (delayed_overlay_deadline, "delayed_overlay"),
            (auto_dismiss_deadline, "overlay_auto_dismiss"),
            (pointer_leave_deadline, "overlay_pointer_leave"),
            (fade_dismiss_deadline, "overlay_fade"),
            (animation_deadline, "animation"),
            (animated_quad_deadline, "animated_quad"),
            (gesture_deadline, "gesture"),
            (wake_at_deadline, "wake_at"),
            (frame_tick_deadline, "frame_tick"),
        ]
        .into_iter()
        .filter_map(|(at, source)| Some((at?, source)))
        .min_by_key(|&(at, _)| at)
    }

    /// When a tree that is never painted must next be laid out: the part
    /// of [`next_timer_deadline`](Self::next_timer_deadline) that layout
    /// alone moves forward. That is a wake requested with `request_wake_at`,
    /// a running tween (a looping one counts only while its widget is
    /// painted, so never here), and the frame tick, paced from the last
    /// layout.
    ///
    /// Left out: animated quads, which advance only in render and would be
    /// due forever, and the tooltip, overlay and gesture timers, which
    /// pointer input and a window's overlays start, and a tree no window
    /// hosts has neither.
    pub fn next_unpainted_deadline(&self) -> Option<std::time::Instant> {
        let animation_deadline = self
            .animation_scheduler
            .next_deadline(&self.arena, self.paint_epoch);
        [
            self.pending_wake_at.get(),
            animation_deadline,
            self.frame_tick_deadline(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    pub fn overlay_manager(&self) -> &crate::overlay::OverlayManager {
        &self.overlay_manager
    }

    /// Mutable access to the overlay manager. Used by the
    /// modal-presentation pipeline to wire up cascade-dismissal
    /// between paired overlays (e.g. the dialog scrim and the modal
    /// panel) via `OverlayManager::set_parent_overlay`.
    pub fn overlay_manager_mut(&mut self) -> &mut crate::overlay::OverlayManager {
        &mut self.overlay_manager
    }

    pub fn active_overlays(&self) -> Vec<crate::overlay::OverlayId> {
        self.overlay_manager.active_ids()
    }

    /// Laid-out bounds of an open overlay's content surface.
    ///
    /// This is the rectangle the overlay pass placed the content at: its
    /// width measured with an *unbounded* proposal, independent of the host
    /// tree's own proposal, then narrowed or widened by the placement. Its
    /// height is then measured again at that width (a placed width of zero
    /// is left alone), and when that height differs from the open-width one
    /// by more than half a pixel the overlay is placed again with it;
    /// otherwise the open-width height stands. A placement may still shrink
    /// the height to the room it finds, as it does an `Above` panel against
    /// the top of the window. So it is the right thing to assert against for
    /// content that must cap or wrap itself (tooltips against
    /// `TOOLTIP_MAX_WIDTH`, popovers against their max height).
    /// Reading `bounds(content_id)` instead would report whatever the
    /// surrounding layout handed the widget.
    pub fn overlay_content_bounds(
        &self,
        id: crate::overlay::OverlayId,
    ) -> Option<teksilo_canvas::Rect> {
        self.overlay_manager
            .stack
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.bounds)
    }

    pub fn show_overlay(
        &mut self,
        request: crate::overlay::OverlayRequest,
    ) -> crate::overlay::OverlayId {
        let fade_duration = request.fade_duration;
        let content_id = request.content_id;
        let is_modal = request.placement.is_modal();
        let id = self.overlay_manager.show(request);
        self.cancel_pointers_for_modal(is_modal);
        // The overlay's content subtree just entered the active set;
        // the AT tree shape changed and the cached snapshot must be
        // rebuilt. The dismiss path already flips this; we must mirror
        // it here, otherwise a popup show + read AT sequence returns
        // the pre-popup snapshot. The unconditional `a11y_dirty = true`
        // in `layout()` previously masked this gap; now this explicit
        // set is required.
        self.a11y_dirty = true;
        if let Some(duration) = fade_duration {
            self.attach_overlay_fade(id, content_id, duration);
        }
        id
    }

    /// Show an overlay in an explicit z-band.
    ///
    /// [`show_overlay`](Self::show_overlay) is this with
    /// [`OverlayBand::Standard`](crate::overlay::OverlayBand::Standard). The
    /// other band is for the touch text affordances — selection handles, the
    /// magnifier, the selection toolbar — which must render above the editor's
    /// `clips_children` ancestor, below every menu, and outside the
    /// outside-press dismissal that every caret-moving tap would otherwise
    /// trigger. See [`crate::overlay::text_affordance`].
    pub fn show_overlay_in_band(
        &mut self,
        request: crate::overlay::OverlayRequest,
        band: crate::overlay::OverlayBand,
    ) -> crate::overlay::OverlayId {
        let fade_duration = request.fade_duration;
        let content_id = request.content_id;
        let is_modal = request.placement.is_modal();
        let id = self.overlay_manager.show_in_band(request, band);
        self.cancel_pointers_for_modal(is_modal);
        self.a11y_dirty = true;
        if let Some(duration) = fade_duration {
            self.attach_overlay_fade(id, content_id, duration);
        }
        id
    }

    /// Show an overlay relative to a source widget, inheriting the source
    /// overlay ancestry and focus-restore behavior used during event dispatch.
    pub fn show_overlay_from_source(
        &mut self,
        source_widget: WidgetId,
        mut request: crate::overlay::OverlayRequest,
    ) -> crate::overlay::OverlayId {
        if request.parent_overlay.is_none() {
            request.parent_overlay = self.overlay_ancestor_for_widget(source_widget);
        }
        if let Some(existing) = self.overlay_manager.find_by_content(request.content_id) {
            return existing;
        }

        let fade_duration = request.fade_duration;
        let content_id = request.content_id;
        let is_modal = request.placement.is_modal();
        let current_focus = self.focused;
        let id = self.overlay_manager.show(request);
        self.cancel_pointers_for_modal(is_modal);
        self.a11y_dirty = true;
        if let Some(focus_id) = current_focus {
            self.record_top_focus_restore(focus_id);
        }
        if let Some(duration) = fade_duration {
            self.attach_overlay_fade(id, content_id, duration);
        }
        id
    }

    pub fn show_overlay_for(
        &mut self,
        request: crate::overlay::OverlayRequest,
        duration: std::time::Duration,
    ) -> crate::overlay::OverlayId {
        let fade_duration = request.fade_duration;
        let content_id = request.content_id;
        let is_modal = request.placement.is_modal();
        let id = self.overlay_manager.show_for(request, duration);
        self.cancel_pointers_for_modal(is_modal);
        self.overlay_manager.set_shown_at_sim(id, self.sim_clock);
        self.a11y_dirty = true;
        if let Some(fade) = fade_duration {
            self.attach_overlay_fade(id, content_id, fade);
        }
        id
    }

    /// Internal: install an animated opacity scope on `content_id`,
    /// kick off the 0→1 fade-in tween, and register the signal with
    /// the overlay manager so the matching fade-out plays on
    /// dismiss. Owner of the animated signal is `content_id` itself
    /// — the visibility-gate fix from the scheduler ensures the
    /// fade-in still ticks even when the content is freshly inserted
    /// and not yet stamped with a paint epoch.
    fn attach_overlay_fade(
        &mut self,
        overlay_id: crate::overlay::OverlayId,
        content_id: WidgetId,
        duration: std::time::Duration,
    ) {
        let opacity = crate::signal::Signal::<f32>::new_animated(0.0);
        self.register_animated_signal(&opacity, content_id);
        self.set_opacity(content_id, opacity.clone());
        // Audit G16 (WCAG 2.3.3 / EN 301 549 11.7): honour reduced motion —
        // snap the overlay to fully visible with no fade-in tween, and register
        // a zero-duration fade so dismissal snaps to 0 as well.
        if self.prefers_reduced_motion() {
            opacity.set(1.0);
            self.overlay_manager
                .attach_fade(overlay_id, opacity, std::time::Duration::ZERO);
            return;
        }
        let _ = opacity.try_animate_with_options(crate::animation::AnimationRequest {
            target: 1.0,
            duration,
            easing: teksilo_tokens::Easing::EaseOut,
            frame_interval: None,
            looping: false,
            epsilon: 0.0,
            max_duration: None,
        });
        self.overlay_manager
            .attach_fade(overlay_id, opacity, duration);
    }

    /// Dismiss an overlay programmatically. Uses
    /// [`NoopWindowOps`](crate::window::NoopWindowOps) for any
    /// focus-loss handlers it triggers — user code fires these from
    /// outside a dispatch.
    pub fn dismiss_overlay(&mut self, id: crate::overlay::OverlayId) {
        let mut noop = crate::window::NoopWindowOps;
        self.dismiss_overlay_with_ops(id, &mut noop);
    }

    /// Dismiss every overlay, running each one's dismissal callback with
    /// `reason` and `ops`: a dialog in the tree answers as dismissed (a
    /// `MessageBox` reports its escape button). Used by the application
    /// before it closes the window, so a dialog still up answers through
    /// its own Cancel path rather than going with the window unanswered.
    #[doc(hidden)]
    pub fn dismiss_all_overlays_with_ops(
        &mut self,
        reason: crate::overlay::DismissReason,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let mark = self.dismissal_mark();
        let dismissed = self.overlay_manager.dismiss_all_because(reason);
        self.dormant_dismissed_content(&dismissed, &mut *ops);
        self.return_focus_after_dismissal(None, mark, &mut *ops);
    }

    /// Dispatch-path variant that threads `ops` through to the
    /// focus-loss handler fired during dismissal.
    pub fn dismiss_overlay_with_ops(
        &mut self,
        id: crate::overlay::OverlayId,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let mark = self.dismissal_mark();
        let dismissed = self.overlay_manager.dismiss(id);
        self.dormant_dismissed_content(&dismissed, &mut *ops);
        self.return_focus_after_dismissal(None, mark, &mut *ops);
    }

    /// A modal just opened. Every live pointer loses its interaction: the
    /// surface it was working on is now behind a scrim it cannot reach, and
    /// the `Up` that would have completed the press lands on the modal
    /// instead.
    ///
    /// A modal is a `Centered` overlay — the same discriminator
    /// [`modal_overlay_for_widget`](Self::modal_overlay_for_widget) uses, so
    /// the two cannot drift. Every other placement (a menu, a popover, a
    /// tooltip, a drag preview) opens *over* an interaction that legitimately
    /// continues, and must not cancel anything.
    fn cancel_pointers_for_modal(&mut self, is_modal: bool) {
        if !is_modal {
            return;
        }
        let mut noop = crate::window::NoopWindowOps;
        self.cancel_all_pointers(crate::pointer::CancelReason::ModalOpened, &mut noop);
    }

    /// Run the dismissal callbacks the overlay manager parked.
    ///
    /// The manager cannot run them itself: they take an `EventContext` and it
    /// has no tree. It is called from `dormant_dismissed_content`, which every
    /// dismissal path reaches while still holding `ops` and *before* focus
    /// returns to the trigger — so `on_dismiss` keeps the ordering its callers
    /// document and depend on (`present_in_tree_modal_request` restores the
    /// pre-modal `:focus-visible` modality in one, and the trigger must paint
    /// with the restored value).
    pub(super) fn run_pending_dismiss_callbacks(&mut self, ops: &mut dyn crate::window::WindowOps) {
        // A callback is allowed to dismiss another overlay, which parks more
        // and re-enters here through that overlay's own teardown. Bail on the
        // inner call and let the outer loop collect them: one level deep by
        // construction, not by luck.
        if self.draining_dismiss.replace(true) {
            return;
        }
        // Bounded rather than `while`: a pair of callbacks that dismiss each
        // other's overlay would otherwise spin. Eight is far above any real
        // cascade and the excess stays parked rather than being lost.
        for _ in 0..8 {
            let pending = self.overlay_manager.take_pending_dismiss();
            if pending.is_empty() {
                break;
            }
            for (cb, reason) in pending {
                self.run_with_event_context(&mut *ops, |ctx| cb(reason, ctx));
            }
        }
        self.draining_dismiss.set(false);
    }

    pub(super) fn dormant_dismissed_content(
        &mut self,
        content_ids: &[WidgetId],
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // Before anything is parked: the callback may still want to read the
        // content it is being told about, and its documented position is
        // during dismissal, ahead of the focus restore below.
        self.run_pending_dismiss_callbacks(&mut *ops);
        // Reset any tooltip entries that match a dismissed content
        // id so the next hover starts fresh — without this, sticky
        // tooltips dismissed via Escape/click-outside would keep
        // their `is_sticky` flag and stale `overlay_id`, and the
        // next hover would never re-show them.
        let mut any_tooltip_dismissed = false;
        for &id in content_ids {
            if let Some(entry) = self.tooltips.iter_mut().find(|e| e.content_id == id) {
                // A focus-promoted tip is dismissed while the focus that
                // summoned it is still in scope, and the restore below hands
                // that focus straight back to the anchor — which re-enters
                // `tooltip_focus_enter` on an entry whose `overlay_id` this
                // very line has just cleared. Mute it until focus genuinely
                // leaves, or Escape would close and reopen in one keystroke.
                entry.suppressed_until_focus_leaves = entry.promoted_by_focus;
                entry.overlay_id = None;
                entry.is_sticky = false;
                entry.hover_start = None;
                entry.real_hover_start = None;
                entry.hover_origin = None;
                entry.shown_at_sim = None;
                entry.shown_at_real = None;
                entry.promoted_by_focus = false;
                entry.armed_by_focus = false;
                entry.armed_by_hold = false;
                if let Some(sink) = entry.shown_at_sink.as_ref() {
                    sink.set(None);
                }
                any_tooltip_dismissed = true;
            }
        }
        if any_tooltip_dismissed {
            let grace = super::TOOLTIP_SESSION_GRACE;
            self.tooltip_session_until_sim = Some(self.sim_clock + grace);
            self.tooltip_session_until_real = Some(std::time::Instant::now() + grace);
        }
        for &id in content_ids {
            let focused_in_subtree = self
                .focused
                .filter(|focused| self.is_descendant_of(*focused, id));
            let hovered_in_subtree = self
                .hovered_id()
                .filter(|hovered| self.is_descendant_of(*hovered, id));

            if let Some(focused) = focused_in_subtree {
                self.dispatch_to_widget(focused, &WidgetEvent::FocusLost, &mut *ops);
                if self
                    .focused
                    .is_some_and(|current| self.is_descendant_of(current, id))
                {
                    let old = self.focused;
                    self.set_focused(None);
                    self.focus_origin = None;
                    self.update_focus_within_signals(old, None);
                    self.update_view_focus_signals(old, None);
                }
            }

            // A pointer anchored inside the overlay about to be parked would
            // be stranded on a widget that no longer takes events. Cancel it —
            // but only if there is still a press to revoke, which is what lets
            // a tap on a menu item whose own handler closes that menu complete
            // instead of cancelling itself. See `press_is_revocable`.
            self.cancel_pointers_in_subtree(
                id,
                crate::pointer::CancelReason::OverlayDismissed,
                &mut *ops,
            );
            let _parked = self.arena.set_dormant(id);

            if hovered_in_subtree.is_some() {
                let old = self.hovered_id();
                self.set_hovered(None);
                self.update_hover_within_signals(old, None);
            }
        }
        if !content_ids.is_empty() {
            self.cached_frame = None;
            self.a11y_dirty = true;
            // Tell the parked content now, not at the next layout pass: a
            // menu reopened in the same batch of input (Escape, then Down)
            // would otherwise never see itself parked and keep its old row.
            self.flush_activation_signals();
        }
    }

    pub fn is_visible(&self, id: WidgetId) -> bool {
        self.arena.is_active(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_widgets::FillWidget;
    use crate::test_widgets::StackWidget;

    /// The idle trace names what wakes the loop from this, so the name must
    /// be the earliest timer's.
    #[test]
    fn the_next_timer_deadline_is_named_for_its_timer() {
        let mut tree = WidgetTree::new();
        tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(100.0, 50.0));
        assert_eq!(tree.next_timer_deadline_source(), None, "an idle tree");

        let blink = std::time::Instant::now() + std::time::Duration::from_millis(500);
        tree.request_wake_at(blink);
        assert_eq!(tree.next_timer_deadline_source(), Some((blink, "wake_at")));
        assert_eq!(tree.next_timer_deadline(), Some(blink));

        tree.request_frame();
        let (at, source) = tree.next_timer_deadline_source().expect("a frame is due");
        assert_eq!(source, "frame_tick", "the frame is due before the blink");
        assert!(at < blink);
    }

    #[test]
    fn is_visible_reflects_dormancy() {
        let mut tree = WidgetTree::new();
        let widget = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(100.0, 50.0));

        assert!(tree.is_visible(widget));
        tree.set_dormant(widget);
        assert!(!tree.is_visible(widget));
        tree.activate(widget);
        assert!(tree.is_visible(widget));
    }

    #[test]
    fn frame_tick_deadline_caps_per_frame_effects_at_60hz() {
        let mut tree = WidgetTree::new();
        // Not armed → no per-frame-effect deadline.
        assert!(tree.frame_tick_deadline().is_none());

        // Arm the per-frame-effect path (what Pulse / Cycle / caret blink
        // / drag auto-scroll do via `request_frame` or the render re-arm).
        tree.request_frame();
        // Pace from a known frame time so the interval is assertable.
        let t0 = std::time::Instant::now();
        tree.last_frame_time = Some(t0);

        let deadline = tree
            .frame_tick_deadline()
            .expect("an armed per-frame effect must publish a deadline");
        let interval = deadline.saturating_duration_since(t0);
        // 60 Hz == 16.667 ms; the cap replaces the old ControlFlow::Poll
        // free-run (which rendered at the display's full refresh rate).
        assert!(
            interval >= std::time::Duration::from_micros(16_000)
                && interval <= std::time::Duration::from_micros(17_500),
            "per-frame effects must pace at ~60 Hz (got {interval:?})"
        );

        // It must flow through next_timer_deadline so the event loop uses
        // WaitUntil rather than the removed Poll free-run.
        assert_eq!(
            tree.next_timer_deadline(),
            Some(deadline),
            "frame-tick deadline must be surfaced by next_timer_deadline"
        );
    }

    #[test]
    fn throttled_subscriber_stretches_deadline_but_per_frame_wins_min() {
        use crate::test_widgets::{FillWidget, StackWidget};
        let mut tree = WidgetTree::new();
        let w = tree.add(FillWidget::new());
        let w2 = tree.add(FillWidget::new());
        tree.add(StackWidget::new().child(w).child(w2));
        // Cycle-style throttled subscription: wake at most once per 1.5 s.
        let _throttled =
            tree.subscribe_frame_tick_throttled(w, std::time::Duration::from_millis(1500));
        // Armed the way a subscription is, by a render that painted its
        // owner. Not by `request_frame`: that is due at 60 Hz whatever is
        // subscribed (`a_raw_frame_request_is_not_paced_by_a_throttled_subscriber`).
        tree.layout(SizeProposal::exact(200.0, 100.0));
        let _ = tree.render();
        assert!(
            !tree.frame_tick_requested.get(),
            "precondition: nothing but the subscriber wants this frame"
        );
        let t0 = tree.last_frame_time.expect("a frame has run");

        // The render painted the subscriber, so its throttled interval governs.
        let d = tree.frame_tick_deadline().expect("armed");
        let dt = d.saturating_duration_since(t0);
        assert!(
            dt >= std::time::Duration::from_millis(1490)
                && dt <= std::time::Duration::from_millis(1510),
            "a lone throttled subscriber must pace at its interval (~1.5 s), got {dt:?}"
        );

        // A per-frame subscriber pulls the subscribers' deadline back to
        // 60 Hz: it is the minimum interval across visible subscribers, so a
        // Cycle sharing a tree with a Pulse rides the Pulse's cadence. `w2`
        // was painted by the same render, so it counts as visible.
        let _per_frame = tree.subscribe_frame_tick(w2);
        let d2 = tree.frame_tick_deadline().expect("armed");
        let dt2 = d2.saturating_duration_since(t0);
        assert!(
            dt2 <= std::time::Duration::from_millis(20),
            "a per-frame subscriber must pull the shared deadline to 60 Hz, got {dt2:?}"
        );
    }

    /// A throttled subscriber stretches its own wake and nothing else's. A
    /// caret, a drag auto-scroll or the announcer asking for one more frame
    /// is due at the normal 60 Hz pace even while a once-a-minute clock is on
    /// screen, and when that request has been served the clock is back to
    /// pacing alone.
    #[test]
    fn a_raw_frame_request_is_not_paced_by_a_throttled_subscriber() {
        use crate::test_widgets::FillWidget;
        const NORMAL_FRAME: std::time::Duration = std::time::Duration::from_micros(17_500);
        const CLOCK: std::time::Duration = std::time::Duration::from_secs(60);
        fn frame(tree: &mut WidgetTree) {
            tree.layout(SizeProposal::exact(200.0, 100.0));
            let _ = tree.render();
        }
        fn wait(tree: &WidgetTree) -> std::time::Duration {
            let deadline = tree.frame_tick_deadline().expect("armed");
            deadline.saturating_duration_since(tree.last_frame_time.expect("a frame has run"))
        }

        let mut tree = WidgetTree::new();
        let clock = tree.add(FillWidget::new());
        let _tick = tree.subscribe_frame_tick_throttled(clock, CLOCK);
        frame(&mut tree);
        assert!(
            wait(&tree) >= CLOCK - NORMAL_FRAME,
            "precondition: the painted clock paces the loop at its own interval"
        );

        // Both doors a widget reaches the flag by: the tree method, and the
        // shared handle stashed for use inside a tick effect.
        for request in [
            (|tree: &WidgetTree| tree.request_frame()) as fn(&WidgetTree),
            |tree: &WidgetTree| tree.frame_request_handle().set(true),
        ] {
            request(&tree);
            assert!(
                wait(&tree) <= NORMAL_FRAME,
                "a requested frame must not wait on the clock (waited {:?})",
                wait(&tree)
            );
            assert_eq!(tree.next_timer_deadline(), tree.frame_tick_deadline());

            frame(&mut tree);
            assert!(
                wait(&tree) >= CLOCK - NORMAL_FRAME,
                "once the request is served the clock paces alone again, rather than the loop \
                 free-running at 60 Hz (waited {:?})",
                wait(&tree)
            );
        }
    }

    /// The render-end re-arm has a flag of its own, so it needs what the raw
    /// request flag always had: `frame_requested` reports it, and each door
    /// that fires the tick (`layout`, and `advance_time` for a tree on
    /// simulated time) spends it. An arm nothing spends outlives its owner: a
    /// subscriber parked in a hidden `Switcher` branch would go on waking the
    /// loop at 60 Hz, which is the bug the scheduler exists to prevent. No
    /// test in the workspace failed when the arm was left unspent, when
    /// `frame_requested` ignored it, or when `advance_time` skipped it.
    #[test]
    fn the_subscriber_arm_is_spent_by_its_tick_and_ends_with_its_owner() {
        use crate::test_widgets::StackWidget;
        fn frame(tree: &mut WidgetTree) {
            tree.layout(SizeProposal::exact(200.0, 100.0));
            let _ = tree.render();
        }

        let mut tree = WidgetTree::new();
        let owner = tree.add(FillWidget::new());
        let sibling = tree.add(FillWidget::new());
        tree.add(StackWidget::new().child(owner).child(sibling));
        let ticks = std::rc::Rc::new(std::cell::Cell::new(0_u32));
        let _count = tree.frame_tick().observe({
            let ticks = ticks.clone();
            move |_| ticks.set(ticks.get() + 1)
        });
        let _sub = tree.subscribe_frame_tick(owner);

        frame(&mut tree);
        assert!(
            tree.frame_requested(),
            "a render that painted the subscriber arms the next tick"
        );
        assert!(
            !tree.frame_tick_requested.get(),
            "precondition: armed by the subscribers' flag, not by a raw request"
        );

        // The layout door.
        let before = ticks.get();
        tree.layout(SizeProposal::exact(200.0, 100.0));
        assert_eq!(
            ticks.get(),
            before + 1,
            "the armed tick fires on the next layout"
        );
        assert!(
            !tree.frame_requested(),
            "the layout that fired the tick has spent the arm"
        );
        let _ = tree.render();
        assert!(
            tree.frame_requested(),
            "the owner painted again and re-armed"
        );

        // The simulated-time door the automation bridge drives.
        let before = ticks.get();
        tree.advance_time(std::time::Duration::from_millis(16));
        assert_eq!(ticks.get(), before + 1, "advance_time fires an armed tick");
        assert!(
            !tree.frame_requested(),
            "advance_time spends the arm as layout does"
        );
        tree.resume_real_time();

        // Parked, the owner stops painting. The tick it armed while visible
        // still runs, once, and then nothing is left to wake the loop.
        frame(&mut tree);
        tree.set_dormant(owner);
        assert!(
            tree.frame_tick_deadline().is_some(),
            "the tick armed before the owner was parked is still due"
        );
        let before = ticks.get();
        frame(&mut tree);
        assert_eq!(ticks.get(), before + 1);
        assert!(
            !tree.frame_requested(),
            "a parked subscriber must not re-arm the tick"
        );
        assert_eq!(
            tree.next_timer_deadline(),
            None,
            "with its only subscriber parked the loop sleeps"
        );
    }

    #[test]
    fn show_and_dismiss_overlay() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new().label("Overlay"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        assert!(tree.active_overlays().is_empty());

        let id = tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));

        assert_eq!(tree.active_overlays().len(), 1);

        tree.dismiss_overlay(id);
        assert!(tree.active_overlays().is_empty());
        assert!(!tree.is_visible(content));
    }

    /// A modal (an overlay whose placement `is_modal`) must count as a host surface so a
    /// `ComboBox` / menu / popover opened *inside* it — which closes via
    /// `dismiss_all_except_hosts` / `dismiss_self_overlay_chain_for_source` —
    /// dismisses only its own cascade and never tears down the hosting modal.
    #[test]
    fn modal_centered_overlay_is_a_host_surface() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let modal_content = tree.add(FillWidget::new().label("Modal"));
        let dropdown_content = tree.add(FillWidget::new().label("Dropdown"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let modal = tree.show_overlay(crate::overlay::OverlayRequest::new(
            modal_content,
            anchor,
            crate::overlay::OverlayPlacement::Centered,
            crate::overlay::DismissBehavior::EscapeOrClickOutside,
        ));
        let dropdown = tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                dropdown_content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::EscapeOrClickOutside,
            )
            .parent_overlay(modal),
        );

        assert!(
            tree.overlay_is_host_surface(modal),
            "a Centered modal overlay must be treated as a host surface"
        );
        assert!(
            !tree.overlay_is_host_surface(dropdown),
            "a plain dropdown overlay is not a host surface"
        );
    }

    /// A field, and an overlay opened over it with a focusable `inside`.
    fn overlay_over_a_field(tree: &mut WidgetTree) -> (WidgetId, WidgetId, WidgetId) {
        let field = tree.add(FillWidget::new().focusable());
        let inside = tree.add(FillWidget::new().focusable());
        let content = tree.add(StackWidget::new().child(inside));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(field);
        tree.show_overlay_from_source(
            field,
            crate::overlay::OverlayRequest::new(
                content,
                field,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::EscapeOrClickOutside,
            ),
        );
        tree.layout(SizeProposal::exact(200.0, 100.0));
        (field, content, inside)
    }

    fn dismiss_all_except_hosts(tree: &mut WidgetTree) {
        tree.run_with_event_context(&mut crate::window::NoopWindowOps, |ctx| {
            ctx.dismiss_all_except_hosts();
        });
    }

    /// Closing the overlays with `dismiss_all_except_hosts` while focus is in
    /// one gives focus back to where it was when the first of them opened, as
    /// Escape does, rather than leaving the window with nothing focused. A
    /// menu bar's menu replaced by its neighbour, or closed by a click on its
    /// title, goes through here.
    #[test]
    fn dismissing_all_except_hosts_gives_back_the_focus_it_took_away() {
        let mut tree = WidgetTree::new();
        let (field, content, inside) = overlay_over_a_field(&mut tree);
        let nested = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(inside);
        tree.show_overlay_from_source(
            inside,
            crate::overlay::OverlayRequest::new(
                nested,
                inside,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::EscapeOrClickOutside,
            ),
        );
        tree.focus(nested);
        assert!(tree.is_active(content), "precondition");
        dismiss_all_except_hosts(&mut tree);
        assert!(tree.active_overlays().is_empty());
        assert_eq!(tree.focused(), Some(field));
    }

    /// Of several unrelated overlays, focus goes back where it was when the
    /// lowest opened, not where the one holding it would give it back: the
    /// window as it was before any of them, as closing them one by one with
    /// Escape would leave it.
    #[test]
    fn dismissing_all_except_hosts_gives_focus_back_as_the_lowest_overlay_found_it() {
        let mut tree = WidgetTree::new();
        let first_field = tree.add(FillWidget::new().focusable());
        let second_field = tree.add(FillWidget::new().focusable());
        let open_over = |tree: &mut WidgetTree, field: WidgetId| {
            let inside = tree.add(FillWidget::new().focusable());
            let content = tree.add(StackWidget::new().child(inside));
            tree.layout(SizeProposal::exact(200.0, 100.0));
            tree.focus(field);
            // Placed in the viewport, so focus leaving it does not close it.
            tree.show_overlay_from_source(
                field,
                crate::overlay::OverlayRequest::new(
                    content,
                    field,
                    crate::overlay::OverlayPlacement::BottomCenter,
                    crate::overlay::DismissBehavior::Manual,
                ),
            );
            tree.layout(SizeProposal::exact(200.0, 100.0));
            inside
        };
        open_over(&mut tree, first_field);
        let second_inside = open_over(&mut tree, second_field);
        tree.focus(second_inside);
        assert_eq!(tree.active_overlays().len(), 2, "two overlays, unrelated");
        dismiss_all_except_hosts(&mut tree);
        assert!(tree.active_overlays().is_empty());
        assert_eq!(
            tree.focused(),
            Some(first_field),
            "the lowest overlay's focus, not the top one's"
        );
    }

    /// With focus outside the overlays they close, it stays where it is.
    #[test]
    fn dismissing_all_except_hosts_leaves_focus_outside_them_alone() {
        let mut tree = WidgetTree::new();
        let (_field, _content, _inside) = overlay_over_a_field(&mut tree);
        let other = tree.add(FillWidget::new().focusable());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(other);
        dismiss_all_except_hosts(&mut tree);
        assert_eq!(tree.focused(), Some(other));
    }

    #[test]
    fn escape_dismisses_topmost_overlay() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new().focusable());
        let content = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(anchor);

        tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::EscapeOrClickOutside,
        ));

        assert_eq!(tree.active_overlays().len(), 1);

        tree.press_key(Key::Escape, Modifiers::NONE);
        assert!(tree.active_overlays().is_empty());
        assert!(!tree.is_visible(content));
    }

    /// A dialog holding a field inside a container that previews Escape,
    /// shown with `dismiss`. Returns the dialog's content and the field, and
    /// counts the container's Escapes in `seen`.
    fn show_dialog_with_escape_preview(
        tree: &mut WidgetTree,
        takes: bool,
        seen: std::rc::Rc<std::cell::Cell<u32>>,
    ) -> (WidgetId, WidgetId) {
        let anchor = tree.add(FillWidget::new().focusable());
        let field = tree.add(FillWidget::new().focusable());
        let row = tree.add(crate::widget_builder::WidgetBuilder::on_key_preview(
            StackWidget::new().child(field),
            move |event, _ctx| {
                if let WidgetEvent::KeyDown {
                    key: Key::Escape, ..
                } = event
                {
                    seen.set(seen.get() + 1);
                    if takes {
                        return EventResponse::Handled;
                    }
                }
                EventResponse::Ignored
            },
        ));
        let content = tree.add(StackWidget::new().child(row));
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(anchor);
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::EscapeKey,
        ));
        tree.focus(field);
        (content, field)
    }

    /// An Escape preview handler between the focus and the root of the
    /// overlay Escape would close takes the key first: the overlay stays.
    #[test]
    fn escape_taken_inside_an_overlay_keeps_it_open() {
        let mut tree = WidgetTree::new();
        let seen = std::rc::Rc::new(std::cell::Cell::new(0));
        let (content, _) = show_dialog_with_escape_preview(&mut tree, true, seen.clone());

        tree.press_key(Key::Escape, Modifiers::NONE);
        assert_eq!(
            seen.get(),
            1,
            "the handler inside the dialog heard Escape once"
        );
        assert_eq!(tree.active_overlays().len(), 1, "the dialog stays open");
        assert!(tree.is_visible(content));
    }

    /// A preview handler that lets Escape go hears it once, and the overlay
    /// closes as before.
    #[test]
    fn escape_declined_inside_an_overlay_closes_it_once() {
        let mut tree = WidgetTree::new();
        let seen = std::rc::Rc::new(std::cell::Cell::new(0));
        let (content, _) = show_dialog_with_escape_preview(&mut tree, false, seen.clone());

        tree.press_key(Key::Escape, Modifiers::NONE);
        assert_eq!(seen.get(), 1, "heard once, not again after the dismissal");
        assert!(tree.active_overlays().is_empty());
        assert!(!tree.is_visible(content));
    }

    /// A popup over the focused control is the overlay Escape closes, and
    /// the focus is not inside it: the handler around the control is not
    /// asked, and the popup goes first.
    #[test]
    fn escape_closes_a_popup_over_the_focus_before_its_dialog_handler() {
        let mut tree = WidgetTree::new();
        let seen = std::rc::Rc::new(std::cell::Cell::new(0));
        let (dialog, field) = show_dialog_with_escape_preview(&mut tree, true, seen.clone());
        let popup = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            popup,
            field,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::EscapeOrClickOutside,
        ));
        tree.focus(field);

        tree.press_key(Key::Escape, Modifiers::NONE);
        assert_eq!(
            seen.get(),
            0,
            "the popup took Escape before the row was asked"
        );
        assert!(!tree.is_visible(popup));
        assert!(tree.is_visible(dialog));
    }

    /// Build two stacked overlays (a submenu over its parent menu) so the
    /// nested-overlay "back" key path (`overlay_manager.len() > 1`) is live.
    fn show_two_nested_overlays(tree: &mut WidgetTree) -> (WidgetId, WidgetId) {
        let anchor = tree.add(FillWidget::new());
        let c1 = tree.add(FillWidget::new());
        let c2 = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        let o1 = tree.show_overlay(crate::overlay::OverlayRequest::new(
            c1,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));
        tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                c2,
                c1,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            )
            .parent_overlay(o1),
        );
        (c1, c2)
    }

    #[test]
    fn nested_overlay_back_key_dismisses_with_arrow_left_under_ltr() {
        let mut tree = WidgetTree::new();
        let _ = show_two_nested_overlays(&mut tree);
        assert_eq!(tree.active_overlays().len(), 2);

        // Wrong-direction arrow under LTR leaves both overlays open.
        tree.press_key(Key::ArrowRight, Modifiers::NONE);
        assert_eq!(tree.active_overlays().len(), 2);

        // ArrowLeft (inline-start under LTR) closes the top nested overlay.
        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(tree.active_overlays().len(), 1);
    }

    #[test]
    fn nested_overlay_back_key_flips_to_arrow_right_under_rtl() {
        let mut tree = WidgetTree::new();
        tree.set_layout_direction(crate::environment::LayoutDirection::RightToLeft);
        let _ = show_two_nested_overlays(&mut tree);
        assert_eq!(tree.active_overlays().len(), 2);

        // Under RTL, ArrowLeft navigates *into* a submenu — it must NOT
        // dismiss the top overlay.
        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(tree.active_overlays().len(), 2);

        // ArrowRight is the inline-start ("back toward parent") key in RTL.
        tree.press_key(Key::ArrowRight, Modifiers::NONE);
        assert_eq!(tree.active_overlays().len(), 1);
    }

    /// An inert overlay shown over `anchor`: a value readout, say.
    fn show_inert_overlay(tree: &mut WidgetTree, anchor: WidgetId) -> WidgetId {
        let content = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::EscapeKey,
            )
            .inert(),
        );
        content
    }

    /// An inert overlay is no cascade level. Counted, one inert overlay made a
    /// single open menu read as a submenu over its parent, and the back key
    /// closed whichever of the two was on top: the menu when the inert overlay
    /// was shown first, the inert overlay when it was shown last.
    #[test]
    fn back_key_does_not_count_an_inert_overlay_as_a_menu_level() {
        for inert_first in [true, false] {
            let mut tree = WidgetTree::new();
            let anchor = tree.add(FillWidget::new());
            let menu = tree.add(FillWidget::new());
            tree.layout(SizeProposal::exact(200.0, 100.0));
            let show_menu = |tree: &mut WidgetTree| {
                tree.show_overlay(crate::overlay::OverlayRequest::new(
                    menu,
                    anchor,
                    crate::overlay::OverlayPlacement::Below,
                    crate::overlay::DismissBehavior::Manual,
                ));
            };
            let inert = if inert_first {
                let inert = show_inert_overlay(&mut tree, anchor);
                show_menu(&mut tree);
                inert
            } else {
                show_menu(&mut tree);
                show_inert_overlay(&mut tree, anchor)
            };
            assert_eq!(tree.active_overlays().len(), 2);

            tree.press_key(Key::ArrowLeft, Modifiers::NONE);
            assert_eq!(
                tree.active_overlays().len(),
                2,
                "inert shown first: {inert_first}: one menu is not a cascade"
            );
            assert!(tree.is_visible(menu) && tree.is_visible(inert));
        }
    }

    /// Over a submenu, the back key closes the submenu, not an inert overlay
    /// shown after it on top of the stack.
    #[test]
    fn back_key_closes_the_submenu_beneath_an_inert_overlay() {
        let mut tree = WidgetTree::new();
        let (parent, submenu) = show_two_nested_overlays(&mut tree);
        let inert = show_inert_overlay(&mut tree, parent);
        assert_eq!(tree.active_overlays().len(), 3);

        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        assert!(!tree.is_visible(submenu), "the submenu closes");
        assert!(tree.is_visible(parent), "its parent stays open");
        assert!(
            tree.is_visible(inert),
            "the inert overlay is not what closes"
        );
    }

    /// A focusable leaf that records the keys it is handed, so a test can ask
    /// the question the writer actually asks: did the keystroke reach me?
    #[derive(Debug)]
    struct KeyProbe {
        seen: std::rc::Rc<std::cell::RefCell<Vec<Key>>>,
    }

    impl Widget for KeyProbe {
        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &crate::widget::LayoutContext,
        ) -> crate::widget::LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }

        fn build(&mut self, ctx: &mut crate::build_context::BuildContext) -> Vec<WidgetId> {
            let seen = self.seen.clone();
            ctx.apply_self_handlers(
                crate::widget_builder::HandlerSet::new()
                    .focusable(true)
                    .on_key(move |event, _ctx| match event {
                        WidgetEvent::KeyDown { key, .. } => {
                            seen.borrow_mut().push(*key);
                            crate::event::EventResponse::Handled
                        }
                        _ => crate::event::EventResponse::Ignored,
                    }),
            );
            Vec::new()
        }
    }

    /// ⚠ The regression this exists for. Every mounted text editor keeps one
    /// full-viewport affordance host alive in the `TextAffordance` band for its
    /// selection handles. Counting those alongside menus made **two editors on
    /// one page** — a manuscript column and the synopsis beside it — read as a
    /// submenu over its parent menu, so the back key dismissed an affordance
    /// host and returned: ArrowLeft stopped reaching any editor in the window,
    /// and the writer could no longer step the caret left at all.
    ///
    /// A text affordance is not a cascade level, which is exactly what its own
    /// band says — the same distinction `dismissed_by_outside_press` already
    /// makes for presses.
    #[test]
    fn back_key_ignores_text_affordance_overlays_and_reaches_the_editor() {
        let mut tree = WidgetTree::new();
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let editor = tree.add(KeyProbe { seen: seen.clone() });
        let handles_a = tree.add(FillWidget::new());
        let handles_b = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(editor);

        // Two editors on one page: one affordance host apiece.
        for content in [handles_a, handles_b] {
            tree.show_overlay_in_band(
                crate::overlay::OverlayRequest::new(
                    content,
                    editor,
                    crate::overlay::OverlayPlacement::FullViewport,
                    crate::overlay::DismissBehavior::Manual,
                ),
                crate::overlay::OverlayBand::TextAffordance,
            );
        }
        assert_eq!(tree.active_overlays().len(), 2);

        tree.press_key(Key::ArrowLeft, Modifiers::NONE);

        assert_eq!(
            tree.active_overlays().len(),
            2,
            "a text affordance is not a menu cascade level — the back key must \
             leave both hosts standing"
        );
        assert_eq!(
            seen.borrow().as_slice(),
            &[Key::ArrowLeft],
            "ArrowLeft must reach the focused editor; swallowing it is the bug \
             that left the caret unable to step left in any dual-pane tab"
        );
    }

    /// The complement: a real menu cascade still navigates back, even while
    /// affordance hosts are mounted beneath it. The band filter must narrow the
    /// count, not disable the key.
    #[test]
    fn back_key_still_closes_a_submenu_over_a_mounted_text_affordance() {
        let mut tree = WidgetTree::new();
        let affordance = tree.add(FillWidget::new());
        let anchor = tree.add(FillWidget::new());
        let menu = tree.add(FillWidget::new());
        let submenu = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.show_overlay_in_band(
            crate::overlay::OverlayRequest::new(
                affordance,
                anchor,
                crate::overlay::OverlayPlacement::FullViewport,
                crate::overlay::DismissBehavior::Manual,
            ),
            crate::overlay::OverlayBand::TextAffordance,
        );
        let parent = tree.show_overlay(crate::overlay::OverlayRequest::new(
            menu,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));
        tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                submenu,
                menu,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            )
            .parent_overlay(parent),
        );
        assert_eq!(tree.active_overlays().len(), 3);

        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(
            tree.active_overlays().len(),
            2,
            "the submenu must still close: the affordance host narrows the \
             count, it does not disarm the back key"
        );
    }

    /// The back key navigates *menu* cascades only — it must never close a
    /// dialog/alert/modal on top. A modal is a scrim+panel overlay pair, so two
    /// stacked modals put two (non-host) scrims in the stack, which inflates the
    /// "nested menu" count; guard on the *topmost* overlay being back-navigable.
    #[test]
    fn back_key_does_not_dismiss_a_dialog_on_top_of_a_modal() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let scrim1 = tree.add(FillWidget::new());
        let scrim2 = tree.add(FillWidget::new());
        let dialog = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        // Two non-host "scrim" overlays (as the two modals' scrims would be)…
        for c in [scrim1, scrim2] {
            tree.show_overlay(crate::overlay::OverlayRequest::new(
                c,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            ));
        }
        // …with a Centered (host) dialog panel on top.
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            dialog,
            anchor,
            crate::overlay::OverlayPlacement::Centered,
            crate::overlay::DismissBehavior::Manual,
        ));
        assert_eq!(tree.active_overlays().len(), 3);

        // The nested-menu count is 2 (the scrims), but the top is a host dialog,
        // so the back key must leave it alone (Escape / its buttons dismiss it).
        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(
            tree.active_overlays().len(),
            3,
            "the back key must not close a dialog sitting on top of a modal"
        );
    }

    #[test]
    fn escape_does_not_dismiss_manual_overlay() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new().focusable());
        let content = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));
        tree.focus(anchor);

        tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));

        assert_eq!(tree.active_overlays().len(), 1);

        tree.press_key(Key::Escape, Modifiers::NONE);
        // Manual overlays should NOT be dismissed by Escape
        assert_eq!(tree.active_overlays().len(), 1);
    }

    #[test]
    fn click_outside_dismisses_overlay() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let overlay = tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::ClickOutside,
        ));

        tree.overlay_manager
            .set_content_bounds(overlay, teksilo_canvas::Size::new(100.0, 50.0));

        assert_eq!(tree.active_overlays().len(), 1);

        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(500.0, 500.0),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        assert!(tree.active_overlays().is_empty());
        assert!(!tree.is_visible(content));
    }

    #[test]
    fn cascade_dismissal() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content_a = tree.add(FillWidget::new());
        let content_b = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let parent = tree.show_overlay(crate::overlay::OverlayRequest::new(
            content_a,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));
        tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                content_b,
                content_a,
                crate::overlay::OverlayPlacement::TrailingEdge,
                crate::overlay::DismissBehavior::Manual,
            )
            .parent_overlay(parent),
        );

        assert_eq!(tree.active_overlays().len(), 2);

        tree.dismiss_overlay(parent);
        assert!(tree.active_overlays().is_empty());
        assert!(!tree.is_visible(content_a));
        assert!(!tree.is_visible(content_b));
    }

    #[test]
    fn dismissed_overlay_content_is_dormant_and_invisible() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(800.0, 600.0));

        let id = tree.show_overlay(crate::overlay::OverlayRequest::new(
            content,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));

        tree.layout(SizeProposal::exact(800.0, 600.0));

        tree.dismiss_overlay(id);
        assert!(!tree.is_visible(content));

        tree.layout(SizeProposal::exact(800.0, 600.0));

        let center = tree.bounds(content).center();
        let hit = tree.hit_test(center);
        assert_ne!(hit, Some(content));

        let _frame = tree.render();
        assert!(!tree.is_visible(content));
    }

    #[test]
    fn tooltip_appears_after_delay() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tooltip = tree.add(FillWidget::new().label("Tooltip text"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.attach_tooltip(anchor, tooltip, std::time::Duration::from_millis(500));

        let center = tree.bounds(anchor).center();
        tree.pointer_move(center);
        assert!(tree.active_overlays().is_empty());

        tree.advance_time(std::time::Duration::from_millis(600));

        assert_eq!(tree.active_overlays().len(), 1);
        assert!(tree.find_by_label("Tooltip text").is_some());
    }

    #[test]
    fn tooltip_survives_theme_switch() {
        // Regression: switching themes used to wipe the tooltip
        // registry, so subsequent hovers found nothing to show. Theme
        // changes don't rebuild widgets (they only update the theme
        // signal), so the registry must be preserved.
        let mut tree = WidgetTree::new().with_theme(crate::presets::intui::light());
        let anchor = tree.add(FillWidget::new());
        let tooltip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.attach_tooltip(anchor, tooltip, std::time::Duration::from_millis(500));

        tree.set_theme(crate::presets::intui::dark());

        tree.pointer_move(tree.bounds(anchor).center());
        tree.advance_time(std::time::Duration::from_millis(600));

        assert_eq!(tree.active_overlays().len(), 1);
        assert!(tree.find_by_label("Tip").is_some());
    }

    #[test]
    fn tooltip_suppressed_when_hovering_anchor_owned_overlay_content() {
        // Regression: a tooltip attached to an anchor (a ComboBox, a
        // PopoverButton, a menu trigger, …) must not re-trigger while
        // the pointer is over content the anchor opened as an overlay.
        // Those overlays keep their content as an arena child of the
        // anchor (for hit-test / a11y / teardown), so a plain
        // descendant walk would treat hovering a dropdown row as
        // hovering the anchor's own chrome.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        // Overlay content + a row inside it, both arena children of the
        // anchor — exactly the ComboBox dropdown shape.
        let panel = tree.add_child(anchor, FillWidget::new());
        let row = tree.add_child(panel, FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let delay = std::time::Duration::from_millis(100);
        tree.attach_tooltip(anchor, tip, delay);

        // Sanity: hovering the anchor's own chrome starts the timer and
        // the tooltip appears.
        tree.tooltip_pointer_enter(anchor);
        tree.advance_time(delay + std::time::Duration::from_millis(50));
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "tooltip should appear when hovering the anchor itself"
        );
        // Dismiss the first tooltip before the next scenario: move the pointer
        // away and let the 100ms hoverable grace (audit G12) expire.
        tree.pointer_move(Point::new(500.0, 500.0));
        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(tree.active_overlays().is_empty());

        // Open the panel as an overlay anchored to the anchor.
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            panel,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));
        assert_eq!(tree.active_overlays().len(), 1);

        // Hovering a row inside the overlay must NOT start the anchor's
        // tooltip: the hover lands on overlay content, not anchor chrome.
        tree.tooltip_pointer_enter(row);
        tree.advance_time(delay + std::time::Duration::from_millis(50));
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "anchor tooltip must not leak onto its own overlay's rows"
        );
    }

    #[test]
    fn tooltip_inside_overlay_still_fires() {
        // The overlay gate must not over-reach: a tooltip whose anchor
        // is *itself* inside the overlay (a dropdown row with its own
        // tooltip) still fires when that row is hovered.
        let mut tree = WidgetTree::new();
        let host = tree.add(FillWidget::new());
        let panel = tree.add_child(host, FillWidget::new());
        let row = tree.add_child(panel, FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Row tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let delay = std::time::Duration::from_millis(100);
        // Anchor is the row, which lives inside the overlay's content.
        tree.attach_tooltip(row, tip, delay);

        tree.show_overlay(crate::overlay::OverlayRequest::new(
            panel,
            host,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::Manual,
        ));
        assert_eq!(tree.active_overlays().len(), 1);

        tree.tooltip_pointer_enter(row);
        tree.advance_time(delay + std::time::Duration::from_millis(50));
        assert_eq!(
            tree.active_overlays().len(),
            2,
            "a row's own tooltip should still fire inside an overlay"
        );
    }

    #[test]
    fn tooltip_dismissed_on_pointer_leave() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tooltip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.attach_tooltip(anchor, tooltip, std::time::Duration::from_millis(500));

        tree.pointer_move(tree.bounds(anchor).center());
        tree.advance_time(std::time::Duration::from_millis(600));
        assert_eq!(tree.active_overlays().len(), 1);

        // WCAG 1.4.13 (Hoverable, audit G12): leaving the anchor no longer
        // dismisses instantly — the pointer might be heading toward the
        // tooltip. The overlay stack's 100ms PointerLeave grace owns dismissal
        // once the pointer is outside BOTH the anchor and the tooltip.
        tree.pointer_move(Point::new(500.0, 500.0));
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "tooltip persists briefly after anchor-leave (hoverable grace)"
        );
        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(
            tree.active_overlays().is_empty(),
            "tooltip dismissed after the 100ms grace outside anchor+overlay"
        );
    }

    #[test]
    fn tooltip_not_shown_if_pointer_leaves_before_delay() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tooltip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.attach_tooltip(anchor, tooltip, std::time::Duration::from_millis(500));

        tree.pointer_move(tree.bounds(anchor).center());
        tree.advance_time(std::time::Duration::from_millis(200));
        tree.pointer_move(Point::new(500.0, 500.0));

        tree.advance_time(std::time::Duration::from_millis(500));
        assert!(tree.active_overlays().is_empty());
    }

    #[test]
    fn tooltip_reshow_uses_short_delay_after_prior_tip() {
        // Windows TTDT_RESHOW: while a tip is open (or just dismissed), the
        // next anchor pays the short reshow delay, not the full initial delay.
        let mut tree = WidgetTree::new();
        let a = tree.add(FillWidget::new());
        let b = tree.add(FillWidget::new());
        let tip_a = tree.add(FillWidget::new().label("Tip A"));
        let tip_b = tree.add(FillWidget::new().label("Tip B"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        let delay = std::time::Duration::from_millis(500);
        tree.attach_tooltip(a, tip_a, delay);
        tree.attach_tooltip(b, tip_b, delay);

        // First tip: full initial delay (drive via enter so anchors may
        // share layout bounds without hit-test ambiguity).
        tree.tooltip_pointer_enter(a);
        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(
            tree.active_overlays().is_empty(),
            "must not appear before full initial delay"
        );
        tree.advance_time(std::time::Duration::from_millis(400));
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "first tip after initial delay"
        );
        assert!(tree.find_by_label("Tip A").is_some());

        // While A is still shown the reshow session is active — B uses 100 ms.
        let mut noop = crate::window::NoopWindowOps;
        tree.tooltip_pointer_leave(a, &mut noop);
        tree.tooltip_pointer_enter(b);
        tree.advance_time(std::time::Duration::from_millis(120));
        assert!(
            tree.find_by_label("Tip B").is_some(),
            "second tip should use the short reshow delay while session is warm"
        );
    }

    #[test]
    fn reshow_delay_reverts_to_full_after_the_session_grace_expires() {
        // The reshow session is a *session*: once the last tip has been gone
        // for TOOLTIP_SESSION_GRACE, a fresh hover is a new deliberate act and
        // pays the full delay again. Regression guard for a grace that is
        // never cleared (permanent 100 ms flash on every control) or cleared
        // too eagerly (the toolbar sweep loses its snappiness).
        let mut tree = WidgetTree::new();
        // Reduced motion removes the fade-out, so the dismissal — and with it
        // the start of the grace window — lands on the pass that dismisses
        // rather than on the one that finishes the tween.
        tree.set_accessibility_preferences(false, true, 1.0);
        let a = tree.add(FillWidget::new());
        let b = tree.add(FillWidget::new());
        let tip_a = tree.add(FillWidget::new().label("Tip A"));
        let tip_b = tree.add(FillWidget::new().label("Tip B"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        let delay = std::time::Duration::from_millis(500);
        tree.attach_tooltip(a, tip_a, delay);
        tree.attach_tooltip(b, tip_b, delay);

        // Warm the session, then close A and let the grace run out.
        tree.tooltip_pointer_enter(a);
        tree.advance_time(std::time::Duration::from_millis(550));
        assert!(tree.find_by_label("Tip A").is_some(), "first tip shown");

        tree.pointer_move(Point::new(900.0, 900.0));
        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(tree.active_overlays().is_empty(), "A dismissed on leave");

        // Past the 1 s grace with nothing shown, the session is cold.
        tree.advance_time(super::TOOLTIP_SESSION_GRACE + std::time::Duration::from_millis(50));

        tree.tooltip_pointer_enter(b);
        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(
            tree.active_overlays().is_empty(),
            "session went cold — B must pay the FULL delay, not the 100 ms reshow"
        );
        tree.advance_time(std::time::Duration::from_millis(400));
        assert!(
            tree.find_by_label("Tip B").is_some(),
            "B still appears once its full delay elapses"
        );
    }

    #[test]
    fn warm_reshow_scales_the_delay_rather_than_flattening_every_tier() {
        // The reshow shortcut is proportional (Windows TTDT_RESHOW =
        // TTDT_INITIAL / 5), not an absolute floor. A *heavy* 700 ms entry
        // exists because its content needs a longer statement of intent, so on
        // the warm path it must reshow at 140 ms — not collapse to the light
        // tier's 100 ms.
        let mut tree = WidgetTree::new();
        let light = tree.add(FillWidget::new());
        let heavy = tree.add(FillWidget::new());
        let tip_light = tree.add(FillWidget::new().label("Light"));
        let tip_heavy = tree.add(FillWidget::new().label("Heavy"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        tree.attach_tooltip(light, tip_light, std::time::Duration::from_millis(500));
        tree.attach_tooltip(heavy, tip_heavy, std::time::Duration::from_millis(700));

        // Warm the session with the light tip and leave it open.
        tree.tooltip_pointer_enter(light);
        tree.advance_time(std::time::Duration::from_millis(550));
        assert!(tree.find_by_label("Light").is_some(), "session warm");

        let mut noop = crate::window::NoopWindowOps;
        tree.tooltip_pointer_leave(light, &mut noop);
        tree.tooltip_pointer_enter(heavy);

        // 120 ms would have been enough under the old flat 100 ms clamp.
        tree.advance_time(std::time::Duration::from_millis(120));
        assert!(
            tree.find_by_label("Heavy").is_none(),
            "a heavy tooltip must not fire at the light tier's reshow delay"
        );
        // 700 * (100/500) = 140 ms.
        tree.advance_time(std::time::Duration::from_millis(40));
        assert!(
            tree.find_by_label("Heavy").is_some(),
            "heavy reshow is the scaled 140 ms"
        );
    }

    #[test]
    fn a_pinned_sticky_tooltip_does_not_hold_the_session_warm() {
        // A sticky tip survives pointer-leave and stays up until Escape or a
        // click outside. Counting it as an active session would put every
        // other anchor on the 100 ms path for as long as it is pinned.
        let mut tree = WidgetTree::new();
        tree.set_accessibility_preferences(false, true, 1.0); // no fade deferral
        let a = tree.add(FillWidget::new());
        let b = tree.add(FillWidget::new());
        let tip_a = tree.add(FillWidget::new().label("Pinned"));
        let tip_b = tree.add(FillWidget::new().label("Other"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        tree.attach_tooltip_with_sticky(
            a,
            tip_a,
            std::time::Duration::from_millis(500),
            Some(std::time::Duration::from_millis(100)),
        );
        tree.attach_tooltip(b, tip_b, std::time::Duration::from_millis(500));

        tree.tooltip_pointer_enter(a);
        tree.advance_time(std::time::Duration::from_millis(550));
        assert!(tree.find_by_label("Pinned").is_some());
        tree.promote_tooltip_to_sticky(tip_a);

        // Let the dismiss-grace from nothing elapse, then hover B.
        tree.advance_time(super::TOOLTIP_SESSION_GRACE + std::time::Duration::from_millis(50));
        tree.tooltip_pointer_enter(b);
        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(
            tree.find_by_label("Other").is_none(),
            "a pinned sticky must not keep every other anchor on the reshow path"
        );
    }

    #[test]
    fn reattaching_a_tooltip_does_not_grow_the_entry_table() {
        // `attach_tooltip*` is called from `build()`, so it re-runs on every
        // rebuild. An anchor owns at most one tooltip: without retirement the
        // table gains a dead row (and an orphaned, parentless content node) per
        // rebuild, forever — and it is scanned on every pointer move, four
        // times per layout pass, and once per widget in the a11y walk.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let delay = std::time::Duration::from_millis(100);
        for _ in 0..25 {
            // Each "rebuild" mints a fresh content widget, as `ctx.add` does.
            let tip = tree.add(FillWidget::new().label("Tip"));
            tree.attach_tooltip(anchor, tip, delay);
            assert_eq!(
                tree.tooltip_entry_count(),
                1,
                "an anchor must own exactly one tooltip entry across rebuilds"
            );
        }

        // The surviving entry is the newest one and still works.
        tree.tooltip_pointer_enter(anchor);
        tree.advance_time(delay + std::time::Duration::from_millis(50));
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "latest tooltip still shows"
        );
    }

    #[test]
    fn destroying_an_anchor_reaps_its_tooltip_entry() {
        // The content widget is parentless (`ctx.add`), so the anchor's own
        // subtree teardown never reaches it.
        let mut tree = WidgetTree::new();
        let host = tree.add(FillWidget::new());
        let anchor = tree.add_child(host, FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.attach_tooltip(anchor, tip, std::time::Duration::from_millis(100));
        assert_eq!(tree.tooltip_entry_count(), 1);

        tree.destroy_subtree(anchor);
        assert_eq!(
            tree.tooltip_entry_count(),
            0,
            "destroying the anchor must reap its entry and content node"
        );
    }

    #[test]
    fn a_leaving_tooltip_schedules_a_wake_for_its_dismissal() {
        // The pointer's last motion event only *starts* the PointerLeave
        // grace. Without a deadline for its end the loop parks in
        // `ControlFlow::Wait` and the tooltip hangs on screen until unrelated
        // input redraws the window.
        let mut tree = WidgetTree::new();
        tree.set_accessibility_preferences(false, true, 1.0); // no fade deadline
        let anchor = tree.add(FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        tree.attach_tooltip(anchor, tip, std::time::Duration::from_millis(100));
        tree.pointer_move(tree.bounds(anchor).center());
        tree.advance_time(std::time::Duration::from_millis(150));
        assert_eq!(tree.active_overlays().len(), 1, "tooltip shown");

        // Shown, pointer still inside: nothing pending, so no deadline.
        assert!(
            tree.next_timer_deadline().is_none(),
            "a settled tooltip under the pointer schedules nothing"
        );

        // Pointer leaves — now the 100 ms grace is running and MUST be a wake
        // source, or nothing will ever dismiss the tooltip on an idle app.
        tree.pointer_move(Point::new(900.0, 900.0));
        assert!(
            tree.next_timer_deadline().is_some(),
            "the PointerLeave grace must contribute a wake deadline"
        );
    }

    /// A fading-out overlay must be a wake source in its own right.
    ///
    /// Its removal is deferred by the tween's duration and fires from
    /// `process_overlay_fade_dismissals_*`, which only runs when something
    /// wakes the loop. The tween's own scheduler deadline usually is that
    /// something — but the scheduler withholds a deadline for an animation
    /// whose owner is not being painted, and an overlay dismissed before it was
    /// ever rendered is exactly that. Without a term of its own the surface
    /// then stays on the stack, its content held active, until unrelated input
    /// happens to redraw the window.
    #[test]
    fn a_fading_out_overlay_schedules_a_wake_for_its_deferred_removal() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new().label("Faded"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let id = tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            )
            .with_fade(std::time::Duration::from_millis(200)),
        );
        tree.dismiss_overlay(id);
        assert!(
            tree.is_visible(content),
            "precondition: the removal is deferred, so there is something to wake for"
        );

        // `is_some()` would pass on any of the eleven terms the fold carries,
        // so assert the *value*: the deadline the loop will sleep to is this
        // overlay's, at its fade start plus its duration. The tween's own
        // scheduler term is absent here — the content has never been painted,
        // which is the case this term exists for.
        let expected = tree.overlay_manager.next_fade_dismiss_deadline();
        assert!(
            expected.is_some(),
            "precondition: the fade start was stamped, so there is a deadline to compare against"
        );
        assert_eq!(
            tree.next_timer_deadline(),
            expected,
            "the wake deadline must be the deferred removal's own, not merely some deadline"
        );
    }

    #[test]
    fn pressing_cancels_a_pending_dwell_and_dismisses_a_shown_tooltip() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        let delay = std::time::Duration::from_millis(500);
        tree.attach_tooltip(anchor, tip, delay);

        // Press partway through the dwell: the user has answered their own
        // question, so the tip must not arrive afterwards.
        tree.pointer_move(tree.bounds(anchor).center());
        tree.advance_time(std::time::Duration::from_millis(300));
        tree.tooltip_pointer_press(None);
        tree.advance_time(std::time::Duration::from_millis(400));
        assert!(
            tree.active_overlays().is_empty(),
            "a press must cancel the pending dwell, not merely delay it"
        );

        // And a press while one is shown retires it rather than leaving it
        // covering the control that was just clicked.
        tree.tooltip_pointer_enter(anchor);
        tree.advance_time(delay + std::time::Duration::from_millis(50));
        assert_eq!(tree.active_overlays().len(), 1, "tooltip shown again");
        tree.tooltip_pointer_press(Some(tree.bounds(anchor).center()));
        assert!(
            tree.active_overlays().is_empty(),
            "a press must dismiss the shown tooltip"
        );
    }

    #[test]
    fn a_pointer_that_left_the_window_by_a_jump_arms_no_tooltip() {
        // A click on the anchor, then the pointer leaves the window with no
        // move inside it on the way (a fast flick, an injected jump). The next
        // layout pass must not re-derive hover from the last position inside
        // the window and start the dwell again: the tooltip would open under a
        // pointer that is no longer there and nothing would ever dismiss it.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(400.0, 200.0));
        let delay = std::time::Duration::from_millis(300);
        tree.attach_tooltip(anchor, tip, delay);

        let centre = tree.bounds(anchor).center();
        tree.pointer_move(centre);
        tree.dispatch_event(WidgetEvent::pointer_down(
            centre,
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_up(
            centre,
            PointerButton::Primary,
            Modifiers::NONE,
        ));

        let mut noop = crate::window::NoopWindowOps;
        tree.pointer_left_window(&mut noop);
        tree.arena.mark_needs_layout(anchor);
        tree.arena.mark_ancestors_need_layout(anchor);
        tree.layout(SizeProposal::exact(400.0, 200.0));
        tree.advance_time(delay * 3);
        assert!(
            tree.active_overlays().is_empty(),
            "no tooltip may open once the pointer has left the window"
        );
        assert_eq!(
            tree.pending_tooltip_count(),
            0,
            "no dwell may be left running either"
        );

        // Coming back inside restores the ordinary behaviour.
        tree.pointer_move(Point::new(centre.x + 1.0, centre.y));
        tree.advance_time(delay * 2);
        assert_eq!(tree.active_overlays().len(), 1, "a pointer inside arms it");
    }

    #[test]
    fn a_click_that_rebuilds_the_anchor_does_not_start_its_dwell_again() {
        // The click changed something and the toolbar was rebuilt under the
        // stationary pointer: the layout pass recovers hover for the new
        // button, and must not start the tooltip dwell the press just
        // cancelled. A tooltip that opens right after the click is the one
        // that then sits over the button.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(400.0, 200.0));
        let delay = std::time::Duration::from_millis(300);
        tree.attach_tooltip(anchor, tip, delay);

        let centre = tree.bounds(anchor).center();
        tree.pointer_move(centre);
        tree.dispatch_event(WidgetEvent::pointer_down(
            centre,
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_up(
            centre,
            PointerButton::Primary,
            Modifiers::NONE,
        ));

        // What a rebuild of the anchor leaves behind: no hover, a fresh entry.
        tree.set_hovered(None);
        tree.arena.mark_needs_layout(anchor);
        tree.arena.mark_ancestors_need_layout(anchor);
        tree.layout(SizeProposal::exact(400.0, 200.0));
        assert!(tree.hovered_id().is_some(), "hover is recovered");
        tree.advance_time(delay * 3);
        assert!(
            tree.active_overlays().is_empty(),
            "no tooltip right after a click on its anchor"
        );

        // Leaving and coming back is a new hover, and it arms the dwell.
        tree.pointer_left_window(&mut crate::window::NoopWindowOps);
        tree.pointer_move(centre);
        tree.advance_time(delay * 2);
        assert_eq!(tree.active_overlays().len(), 1);
    }

    #[test]
    fn window_deactivation_retires_hover_tooltips() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        tree.attach_tooltip(anchor, tip, std::time::Duration::from_millis(100));
        tree.pointer_move(tree.bounds(anchor).center());
        tree.advance_time(std::time::Duration::from_millis(150));
        assert_eq!(tree.active_overlays().len(), 1);

        tree.set_window_active(false);
        assert!(
            tree.active_overlays().is_empty(),
            "a tooltip must not float over another window's chrome"
        );
    }

    #[test]
    fn only_the_innermost_anchor_arms_its_dwell() {
        // A row inside a panel, both with tooltips. Arming both would mature
        // two tips and stack them on top of each other.
        let mut tree = WidgetTree::new();
        let panel = tree.add(FillWidget::new());
        let row = tree.add_child(panel, FillWidget::new());
        let panel_tip = tree.add(FillWidget::new().label("Panel"));
        let row_tip = tree.add(FillWidget::new().label("Row"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        let delay = std::time::Duration::from_millis(100);
        tree.attach_tooltip(panel, panel_tip, delay);
        tree.attach_tooltip(row, row_tip, delay);

        tree.tooltip_pointer_enter(row);
        tree.advance_time(delay + std::time::Duration::from_millis(50));

        assert_eq!(
            tree.active_overlays().len(),
            1,
            "exactly one tooltip may open for a hover"
        );
        assert!(
            tree.find_by_label("Row").is_some(),
            "the innermost anchor wins"
        );
    }

    #[test]
    fn escape_dismisses_a_hover_tooltip_and_falls_through_to_the_menu_below() {
        // WCAG 2.2 SC 1.4.13(a): hover content must be dismissible without
        // moving the pointer. And a tooltip raised over an open menu must not
        // swallow the Escape meant for the menu underneath.
        let mut tree = WidgetTree::new();
        tree.set_accessibility_preferences(false, true, 1.0); // no fade deferral
        let anchor = tree.add(FillWidget::new());
        let menu = tree.add(FillWidget::new());
        let tip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(400.0, 200.0));

        let menu_overlay = tree.show_overlay(crate::overlay::OverlayRequest::new(
            menu,
            anchor,
            crate::overlay::OverlayPlacement::Below,
            crate::overlay::DismissBehavior::EscapeOrClickOutside,
        ));
        assert_eq!(tree.active_overlays().len(), 1);

        // Raise a tooltip of the menu's own on top of it.
        tree.attach_tooltip(menu, tip, std::time::Duration::from_millis(100));
        tree.tooltip_pointer_enter(menu);
        tree.advance_time(std::time::Duration::from_millis(150));
        assert_eq!(
            tree.active_overlays().len(),
            2,
            "tooltip sits above the menu"
        );

        // First Escape takes the tooltip...
        let dismissed = tree.overlay_manager.try_dismiss_top_on_escape();
        assert!(dismissed.is_some(), "Escape must dismiss the hover tooltip");
        assert_eq!(tree.active_overlays().len(), 1);

        // ...the second reaches the menu, which was previously unreachable.
        let dismissed = tree.overlay_manager.try_dismiss_top_on_escape();
        assert_eq!(
            dismissed.map(|(id, _, _)| id),
            Some(menu_overlay),
            "Escape must then reach the menu underneath"
        );
        assert!(tree.active_overlays().is_empty());
    }

    #[test]
    fn tooltip_timer_restarts_when_pointer_keeps_moving() {
        // Stationary-pointer filter: travel beyond ~4 px from hover origin
        // restarts the delay so a sweeping cursor does not pop tips.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let tooltip = tree.add(FillWidget::new().label("Tip"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.attach_tooltip(anchor, tooltip, std::time::Duration::from_millis(500));

        let start = tree.bounds(anchor).center();
        tree.pointer_move(start);
        tree.advance_time(std::time::Duration::from_millis(300));
        // Still pending; move well past the 4 px slop inside the same anchor.
        tree.pointer_move(Point::new(start.x + 20.0, start.y));
        // Another 300 ms would have completed the *original* 500 ms timer,
        // but the restart means we need a full 500 ms from the move.
        tree.advance_time(std::time::Duration::from_millis(300));
        assert!(
            tree.active_overlays().is_empty(),
            "moving past stationary slop must restart the delay"
        );
        tree.advance_time(std::time::Duration::from_millis(250));
        assert_eq!(
            tree.active_overlays().len(),
            1,
            "tooltip appears after a full delay of stillness"
        );
    }

    #[test]
    fn timed_overlay_auto_dismisses_after_duration() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new().label("Toast"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.show_overlay_for(
            crate::overlay::OverlayRequest::new(
                content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            ),
            std::time::Duration::from_millis(300),
        );

        assert_eq!(tree.active_overlays().len(), 1);

        tree.advance_time(std::time::Duration::from_millis(200));
        assert_eq!(tree.active_overlays().len(), 1);

        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(tree.active_overlays().is_empty());
        assert!(!tree.is_visible(content));
    }

    #[test]
    fn fade_dismiss_keeps_overlay_off_active_list_immediately() {
        // The user-facing `active_overlays()` accessor reports a
        // dismissing-with-fade overlay as gone the moment dismiss is
        // requested — even though the fade-out tween is still
        // playing under the hood. Caller code asking "is this
        // overlay still up?" gets the expected answer; the framework
        // reaps the actual content on the next layout pass past the
        // tween deadline.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new().label("Faded"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let id = tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            )
            .with_fade(std::time::Duration::from_millis(100)),
        );
        assert_eq!(tree.active_overlays().len(), 1);

        tree.dismiss_overlay(id);
        // Reported as gone immediately, even though the content
        // widget is still active and painting the fade-out tween —
        // the deferred removal happens later in
        // process_overlay_fade_dismissals_real.
        assert!(tree.active_overlays().is_empty());
    }

    #[test]
    fn fade_dismiss_defers_content_dormancy_until_sim_tween_completes() {
        // Sim-clock variant of the fade-defer contract: dismiss kicks
        // off the fade-out tween and stamps both real- and sim-time
        // start markers. `advance_time` (sim-clock) past the tween
        // duration flushes the deferred removal via
        // `process_overlay_fade_dismissals_sim`.
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new().label("Faded"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let id = tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            )
            .with_fade(std::time::Duration::from_millis(100)),
        );
        // Move the simulated clock **before** the dismiss. Without this the
        // manager's mirror — seeded with `Instant::now()` at construction —
        // happens to agree with the tree's sim clock, and the fade start is
        // stamped correctly whether or not `advance_time` ever mirrors it.
        // A second of virtual time is what makes the mirror load-bearing.
        tree.advance_time(std::time::Duration::from_secs(1));

        tree.dismiss_overlay(id);
        assert!(
            tree.is_visible(content),
            "content stays active during fade-out"
        );

        // Less than the tween: a stale mirror would have stamped the start a
        // whole second in the past, and this advance would reap the content
        // instead of leaving it up.
        tree.advance_time(std::time::Duration::from_millis(60));
        assert!(
            tree.is_visible(content),
            "60 ms into a 100 ms tween the content is still up"
        );

        tree.advance_time(std::time::Duration::from_millis(90));
        assert!(
            !tree.is_visible(content),
            "after sim-time past the tween window, deferred removal fires"
        );
    }

    /// The sim-clock mirror is refreshed **before** the dismissing passes run,
    /// not after them.
    ///
    /// The test above pins that `advance_time` mirrors the clock at all; this
    /// one pins *where in the call* it does it. An overlay dismissed from
    /// inside `advance_time` — by its own auto-dismiss timer — reads the
    /// mirror as it stands at that moment. Refresh it after the dismissing
    /// passes and the fade start is stamped one whole advance in the past, so
    /// a fade longer than nothing is over before it began: the surface is
    /// reaped in the same virtual frame that started fading it, and the tween
    /// the caller asked for never plays.
    #[test]
    fn an_auto_dismissed_fade_starts_at_the_instant_the_dismiss_ran() {
        let mut tree = WidgetTree::new();
        let anchor = tree.add(FillWidget::new());
        let content = tree.add(FillWidget::new().label("Toast"));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        tree.show_overlay_for(
            crate::overlay::OverlayRequest::new(
                content,
                anchor,
                crate::overlay::OverlayPlacement::Below,
                crate::overlay::DismissBehavior::Manual,
            )
            .with_fade(std::time::Duration::from_millis(100)),
            std::time::Duration::from_millis(500),
        );
        assert_eq!(tree.active_overlays().len(), 1);

        // One advance, well past the auto-dismiss deadline: the auto-dismiss
        // pass fires the dismiss, and the fade pass right after it must find a
        // tween that started *this* instant and has 100 ms to run.
        tree.advance_time(std::time::Duration::from_millis(600));
        assert!(
            tree.active_overlays().is_empty(),
            "precondition: the auto-dismiss fired inside this advance"
        );
        assert!(
            tree.is_visible(content),
            "the fade must start at the instant the dismiss ran, so the \
             content survives the frame that dismissed it"
        );

        tree.advance_time(std::time::Duration::from_millis(150));
        assert!(
            !tree.is_visible(content),
            "and is reaped once the tween's own window has passed"
        );
    }

    // -----------------------------------------------------------------
    // Inert overlays
    // -----------------------------------------------------------------

    /// A leaf of a fixed size, so an overlay showing it has bounds to hit.
    #[derive(Debug)]
    struct Block(f32, f32);

    impl Widget for Block {
        fn layout_response(
            &self,
            _proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> crate::widget::LayoutResponse {
            teksilo_canvas::Size::new(self.0, self.1).into()
        }
    }

    /// A 100 x 60 panel at (20, 20), and above it on the stack a 60 x 40
    /// overlay of `top` at `top_at`, shown [inert](crate::overlay::OverlayRequest::inert)
    /// when `inert` says so. Returns the tree, the panel's content and `top`.
    fn panel_and_an_overlay_above(
        panel_dismiss: crate::overlay::DismissBehavior,
        top: impl Widget + 'static,
        top_dismiss: crate::overlay::DismissBehavior,
        top_at: Point,
        inert: bool,
    ) -> (WidgetTree, WidgetId, WidgetId) {
        let mut tree = WidgetTree::new();
        let panel = tree.add(Block(100.0, 60.0));
        let top = tree.add(top);
        // Added last, so a walk of the arena's roots, back to front, reaches
        // the window before either overlay's content: only the stack can say
        // the panel is above it.
        let beneath = tree.add(FillWidget::new());
        tree.show_overlay(crate::overlay::OverlayRequest::new(
            panel,
            beneath,
            crate::overlay::OverlayPlacement::AtPointer(Point::new(20.0, 20.0)),
            panel_dismiss,
        ));
        let request = crate::overlay::OverlayRequest::new(
            top,
            beneath,
            crate::overlay::OverlayPlacement::AtPointer(top_at),
            top_dismiss,
        );
        tree.show_overlay(if inert { request.inert() } else { request });
        tree.layout(SizeProposal::exact(400.0, 200.0));
        (tree, panel, top)
    }

    /// [`panel_and_an_overlay_above`] with a plain block shown inert: nothing
    /// but the request makes it so.
    fn panel_and_an_inert_overlay(
        panel_dismiss: crate::overlay::DismissBehavior,
        inert_dismiss: crate::overlay::DismissBehavior,
        inert_at: Point,
    ) -> (WidgetTree, WidgetId, WidgetId) {
        panel_and_an_overlay_above(
            panel_dismiss,
            Block(60.0, 40.0),
            inert_dismiss,
            inert_at,
            true,
        )
    }

    #[test]
    fn an_inert_overlay_hands_the_point_to_the_overlay_beneath_it() {
        let (tree, panel, inert) = panel_and_an_inert_overlay(
            crate::overlay::DismissBehavior::Manual,
            crate::overlay::DismissBehavior::EscapeKey,
            Point::new(30.0, 30.0),
        );
        let at = Point::new(40.0, 40.0);
        let over = tree.overlay_manager.find_by_content(inert).unwrap();
        assert!(
            tree.overlay_content_bounds(over).unwrap().contains(at),
            "fixture: the inert overlay covers the point"
        );
        assert_eq!(
            tree.hit_test(at),
            Some(panel),
            "the panel under it takes the point, not the window under both"
        );
    }

    #[test]
    fn a_press_on_an_inert_overlay_is_outside_the_overlays_it_is_outside_of() {
        let (mut tree, panel, inert) = panel_and_an_inert_overlay(
            crate::overlay::DismissBehavior::ClickOutside,
            crate::overlay::DismissBehavior::EscapeKey,
            Point::new(200.0, 100.0),
        );
        let at = Point::new(220.0, 110.0);
        let over = tree.overlay_manager.find_by_content(inert).unwrap();
        assert!(
            tree.overlay_content_bounds(over).unwrap().contains(at),
            "fixture: the press lands on the inert overlay"
        );
        tree.pointer_down_button(at, crate::event::PointerButton::Primary);
        assert_eq!(
            tree.overlay_manager.find_by_content(panel),
            None,
            "the press was outside the panel, whatever floats over that spot",
        );
    }

    #[test]
    fn an_inert_overlay_is_not_an_interactive_rect() {
        // What a title bar carves out of the OS caption: a press there must
        // drag the window, bubble or not.
        let (tree, panel, _inert) = panel_and_an_inert_overlay(
            crate::overlay::DismissBehavior::Manual,
            crate::overlay::DismissBehavior::EscapeKey,
            Point::new(200.0, 100.0),
        );
        let panel_bounds = tree
            .overlay_content_bounds(tree.overlay_manager.find_by_content(panel).unwrap())
            .unwrap();
        assert_eq!(tree.overlay_manager.interactive_rects(), vec![panel_bounds]);
    }

    #[test]
    fn escape_steps_over_an_inert_overlay_to_the_one_beneath() {
        // A `Manual` overlay stops the Escape walk, but an inert one, even a
        // `Manual` one, owns no key: nothing in it can be what the user meant.
        let (mut tree, panel, inert) = panel_and_an_inert_overlay(
            crate::overlay::DismissBehavior::EscapeKey,
            crate::overlay::DismissBehavior::Manual,
            Point::new(200.0, 100.0),
        );
        tree.press_key(Key::Escape, Modifiers::NONE);
        assert_eq!(
            tree.overlay_manager.find_by_content(panel),
            None,
            "the panel beneath took the Escape"
        );
        assert!(
            tree.overlay_manager.find_by_content(inert).is_some(),
            "and the inert one, which Escape may not close, is still up"
        );
    }

    #[test]
    fn an_inert_overlay_over_the_window_hands_the_point_to_the_window() {
        // No overlay beneath to take the point, so it goes to the walk of the
        // arena's roots, and the inert content is a root that walk reaches
        // first: added after the page, it is walked before it.
        let mut tree = WidgetTree::new();
        let page = tree.add(FillWidget::new());
        let inert = tree.add(Block(60.0, 40.0));
        tree.show_overlay(
            crate::overlay::OverlayRequest::new(
                inert,
                page,
                crate::overlay::OverlayPlacement::AtPointer(Point::new(200.0, 100.0)),
                crate::overlay::DismissBehavior::EscapeKey,
            )
            .inert(),
        );
        tree.layout(SizeProposal::exact(400.0, 200.0));
        let at = Point::new(220.0, 110.0);
        assert!(
            tree.overlay_content_bounds(tree.overlay_manager.find_by_content(inert).unwrap())
                .unwrap()
                .contains(at),
            "fixture: the inert overlay covers the point"
        );
        assert_eq!(tree.hit_test(at), Some(page));
        tree.pointer_move(at);
        assert_eq!(tree.hovered(), Some(page), "and so does a hover");
    }

    #[test]
    fn a_root_that_is_hit_transparent_and_pass_through_is_not_inert() {
        use crate::widget_builder::WidgetBuilder;

        // The two node flags keep their own meanings, and an overlay is inert
        // only when its request says so. Each assertion is the counterpart of
        // one of the inert tests above.
        let flagged = || {
            Block(60.0, 40.0)
                .hit_transparent(true)
                .event_pass_through(true)
        };
        let at = Point::new(220.0, 110.0);

        let (mut tree, panel, top) = panel_and_an_overlay_above(
            crate::overlay::DismissBehavior::ClickOutside,
            flagged(),
            crate::overlay::DismissBehavior::Manual,
            Point::new(200.0, 100.0),
            false,
        );
        let over = tree.overlay_manager.find_by_content(top).unwrap();
        assert!(
            tree.overlay_content_bounds(over).unwrap().contains(at),
            "fixture: the press lands on the flagged overlay"
        );
        assert_eq!(
            tree.overlay_manager.hit_test(at),
            Some(over),
            "the stack still answers with the overlay"
        );
        assert_eq!(
            tree.overlay_manager.interactive_rects().len(),
            2,
            "which is an interactive rect"
        );
        tree.pointer_down_button(at, crate::event::PointerButton::Primary);
        tree.pointer_up_button(at, crate::event::PointerButton::Primary);
        assert!(
            tree.overlay_manager.find_by_content(panel).is_some(),
            "a press on it is inside the stack, so the panel beneath stays"
        );

        let (mut tree, panel, top) = panel_and_an_overlay_above(
            crate::overlay::DismissBehavior::EscapeKey,
            flagged(),
            crate::overlay::DismissBehavior::Manual,
            Point::new(200.0, 100.0),
            false,
        );
        tree.press_key(Key::Escape, Modifiers::NONE);
        assert!(
            tree.overlay_manager.find_by_content(panel).is_some()
                && tree.overlay_manager.find_by_content(top).is_some(),
            "a `Manual` overlay owns the Escape: nothing beneath it closes"
        );

        let (mut tree, panel, top) = panel_and_an_overlay_above(
            crate::overlay::DismissBehavior::EscapeKey,
            flagged(),
            crate::overlay::DismissBehavior::EscapeKey,
            Point::new(200.0, 100.0),
            false,
        );
        tree.press_key(Key::Escape, Modifiers::NONE);
        assert_eq!(
            tree.overlay_manager.find_by_content(top),
            None,
            "an `EscapeKey` one is what the Escape closes"
        );
        assert!(
            tree.overlay_manager.find_by_content(panel).is_some(),
            "and it is spent there"
        );
    }

    #[test]
    fn an_inert_overlay_records_no_focus_to_give_back_on_any_show_path() {
        type Show = fn(&mut WidgetTree, crate::overlay::OverlayRequest, WidgetId);
        fn from_a_handler(
            tree: &mut WidgetTree,
            show: impl FnOnce(&mut crate::widget::EventContext),
        ) {
            tree.run_with_event_context(&mut crate::window::NoopWindowOps, show);
        }
        let paths: [(&str, Show); 5] = [
            ("show_overlay", |tree, request, _| {
                from_a_handler(tree, |ctx| ctx.show_overlay(request))
            }),
            ("show_overlay_for", |tree, request, _| {
                from_a_handler(tree, |ctx| {
                    ctx.show_overlay_for(request, std::time::Duration::from_secs(60))
                })
            }),
            ("show_overlay_with_reveal", |tree, request, _| {
                from_a_handler(tree, |ctx| {
                    ctx.show_overlay_with_reveal(
                        request,
                        crate::signal::Signal::new(0.0),
                        std::time::Duration::from_millis(100),
                    )
                })
            }),
            ("show_overlay_after", |tree, request, _| {
                from_a_handler(tree, |ctx| {
                    ctx.show_overlay_after(request, std::time::Duration::ZERO)
                });
                tree.layout(SizeProposal::exact(400.0, 200.0));
            }),
            ("show_overlay_from_source", |tree, request, field| {
                tree.show_overlay_from_source(field, request);
            }),
        ];
        for (path, show) in paths {
            let mut tree = WidgetTree::new();
            let field = tree.add(FillWidget::new().focusable());
            let inert = tree.add(Block(60.0, 40.0));
            let ordinary = tree.add(Block(60.0, 40.0));
            tree.layout(SizeProposal::exact(400.0, 200.0));
            tree.focus(field);
            for (content, inert) in [(inert, true), (ordinary, false)] {
                let request = crate::overlay::OverlayRequest::new(
                    content,
                    field,
                    crate::overlay::OverlayPlacement::AtPointer(Point::new(20.0, 20.0)),
                    crate::overlay::DismissBehavior::EscapeKey,
                );
                show(
                    &mut tree,
                    if inert { request.inert() } else { request },
                    field,
                );
            }
            let restore = |content: WidgetId| {
                tree.overlay_manager
                    .stack
                    .iter()
                    .find(|o| o.content_id == content)
                    .map(|o| o.focus_restore)
            };
            assert_eq!(
                restore(ordinary),
                Some(Some(field)),
                "{path}: an ordinary one does"
            );
            assert_eq!(
                restore(inert),
                Some(None),
                "{path}: an inert one took no focus"
            );
        }
    }
}
