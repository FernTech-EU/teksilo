// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use crate::pointer::touch_action::TouchAction;
use crate::widget_id::WidgetId;

use super::CursorIcon;

/// Selects which overlay-dismissal pathway runs after a handler
/// returns. Last-write-wins: each `dismiss_*_overlays()` setter
/// overwrites the previous choice. `None` (the default) falls
/// through to draining individual ids from `overlay_dismissals`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DismissScope {
    /// Dismiss every overlay in the stack, including hosts.
    All,
    /// Dismiss every overlay whose content is *not* a host surface
    /// (`Tooltip`, `Dialog`, `AlertDialog`). Used by popover triggers
    /// and pre-show cleanup.
    AllExceptHosts,
    /// Walk up from the source widget's containing overlay,
    /// dismissing menu-like overlays and stopping at the first host
    /// surface. Used by menu / dropdown item activation.
    SelfChain,
    /// Dismiss the topmost overlay only.
    Top,
}

/// One queued "reveal this rectangle" request, drained after the handler
/// returns and turned into a [`WidgetEvent::ScrollIntoView`] per clipping
/// ancestor.
///
/// A struct rather than a tuple because the three modifiers (margin, alignment,
/// motion) are independent and positional tuples of that width stop being
/// readable at the call site.
///
/// [`WidgetEvent::ScrollIntoView`]: crate::event::WidgetEvent::ScrollIntoView
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ScrollRevealRequest {
    /// The target, in absolute tree (window) coordinates.
    pub(crate) rect: teksilo_canvas::Rect,
    /// Breathing room to keep around the target, in logical pixels.
    pub(crate) margin: f32,
    /// Where the target should come to rest vertically.
    pub(crate) align: crate::event::ScrollAlign,
    /// Whether to jump or glide.
    pub(crate) motion: crate::event::ScrollMotion,
    /// **Whose** ancestors to walk, when that is not the widget whose handler
    /// queued this.
    ///
    /// `None` means the source widget, which is right whenever a widget reveals
    /// something inside itself. It is wrong — silently — whenever the rect belongs
    /// to a *different* widget: a find banner's Next button asking for a match in
    /// the prose, a toolbar revealing a row in the list below it. Those walk the
    /// button's ancestors, which do not include the scroll container the rect lives
    /// in, so nothing scrolls and the reveal is a no-op no error reports.
    pub(crate) from: Option<crate::widget_id::WidgetId>,
}

/// What a handler said about the cursor during one dispatch.
///
/// A handler either names a cursor or withdraws, and the two are distinct
/// answers: withdrawing is not "show `Default`", it is "the node's own
/// declaration applies again". One slot, so the last call in a dispatch wins,
/// the way it did when this was a bare `Option<CursorIcon>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CursorRequest {
    /// Override the cursor with this icon.
    Set(CursorIcon),
    /// Give the cursor back to whatever the hovered node declared.
    Release,
}

/// Context available during event handling.
pub struct EventContext<'ops> {
    /// A handler's word on the cursor for this dispatch, if it said one.
    pub(crate) cursor_request: Option<CursorRequest>,
    /// The cursor the **node** declared, written only by the router's
    /// `PointerEnter` / `PointerLeave` arms. Kept apart from
    /// [`cursor_request`](Self::cursor_request) so that a handler which also
    /// speaks during the same dispatch overrides the declared cursor without
    /// erasing the tree's memory of what it was — which is the value
    /// [`release_cursor`](Self::release_cursor) hands back to.
    pub(crate) declared_cursor_request: Option<CursorIcon>,
    pub(crate) tree_mutations: Vec<TreeMutation>,
    pub(crate) idle_callbacks: Vec<crate::idle::IdleCallback>,
    pub(crate) modal_requests: Vec<crate::modal::ModalRequest>,
    pub(crate) dismiss_modal: bool,
    pub(crate) overlay_requests: Vec<crate::overlay::OverlayRequest>,
    pub(crate) overlay_dismissals: Vec<crate::overlay::OverlayId>,
    /// Content widget ids whose currently-shown overlay (if any) should
    /// be dismissed. Resolved to an `OverlayId` via
    /// `OverlayManager::find_by_content` at drain time. Lets a handler
    /// dismiss an overlay it can only identify by content (e.g. a single
    /// reusable tooltip surface) — the symmetric companion to
    /// [`cancel_delayed_overlay`](EventContext::cancel_delayed_overlay).
    pub(crate) overlay_content_dismissals: Vec<crate::widget_id::WidgetId>,
    /// Overlay requests that name a z-band other than the default. Kept apart
    /// from [`overlay_requests`](Self::overlay_requests) rather than carried on
    /// `OverlayRequest` itself: the band is a property of the *show*, not of
    /// the request, and every existing construction site of the struct would
    /// otherwise have to name it.
    pub(crate) overlay_band_requests:
        Vec<(crate::overlay::OverlayRequest, crate::overlay::OverlayBand)>,
    /// New placements for overlays named by their content root. A
    /// caret-anchored overlay has to be re-placed as the caret moves, and
    /// `position_overlays` re-reads the placement it was shown with — so
    /// without this an affordance follows nothing.
    pub(crate) overlay_placement_updates:
        Vec<(crate::widget_id::WidgetId, crate::overlay::OverlayPlacement)>,
    /// Placement functions for overlays named by their content root, re-run
    /// against the anchor on every layout pass. See
    /// [`track_overlay_placement_by_content`](EventContext::track_overlay_placement_by_content).
    pub(crate) overlay_placement_sources: Vec<(
        crate::widget_id::WidgetId,
        crate::overlay::OverlayPlacementSource,
    )>,
    /// Overlay ids whose `auto_dismiss_after` timer should be paused
    /// or resumed after the handler returns (`true` = pause, `false`
    /// = resume). Drained by `WidgetTree::collect_from_ctx` against
    /// `OverlayManager::pause_auto_dismiss` / `resume_auto_dismiss`,
    /// after the dismissals in the same drain: a pause aimed at an
    /// overlay the same handler dismissed is silently dropped. Used
    /// by `ToastHost` for hover-pause.
    pub(crate) overlay_pause_requests: Vec<(crate::overlay::OverlayId, bool)>,
    /// The dismissal scope chosen by the handler, if any. Set by
    /// `dismiss_all_overlays()` / `dismiss_all_except_hosts()` /
    /// `dismiss_self_overlay_chain()` / `dismiss_top_overlay()` —
    /// last setter wins. `None` falls through to draining the
    /// per-id `overlay_dismissals` vec instead.
    pub(crate) dismiss_scope: Option<DismissScope>,
    /// Request to capture (`true`) or release (`false`) a pointer, and which
    /// one. `None` for the pointer means the one whose sample this handler is
    /// serving — the default, and what every pre-multi-touch call site means.
    pub(crate) pointer_capture: Option<(Option<crate::pointer::PointerId>, bool)>,
    /// The widget currently holding the capture of the pointer being
    /// dispatched, as the tree knew it when this context was made. Read by
    /// [`owns_pointer`](EventContext::owns_pointer).
    pub(crate) pointer_captor: Option<WidgetId>,
    /// Whether the capture request above came from a **widget handler** rather
    /// than from framework plumbing.
    ///
    /// The distinction is the whole of A4's "explicit capture is an
    /// arbitration act": the gesture arena and the drag pipeline both capture
    /// the pointer for their own bookkeeping, and neither is a widget staking
    /// a claim. Only a `capture_pointer()` written in a handler enrols its
    /// caller as a [`MemberRole::RawDrag`](crate::gesture::MemberRole::RawDrag)
    /// competitor.
    pub(crate) explicit_capture: bool,
    /// A recognizer on this node produced a gesture that **owns the rest of
    /// the press** — a drag or a swipe, as opposed to a tap, which completes
    /// the press rather than claiming it. Set by `dispatch_recognized_gesture`
    /// and read by `collect_from_ctx`, which decides the pointer's sequence in
    /// the recognizer's favour.
    pub(crate) recognized_owning_gesture: bool,
    /// A drag has just started on this node, which asked for
    /// `.endless_drag()`. Read by `collect_from_ctx`, which records it for
    /// the tree to hold the pointer once the dispatch is over.
    pub(crate) endless_drag_started: bool,
    /// A press-time [`DragActivation`](teksilo_tokens::DragActivation) chosen
    /// for this node by its own press handler, overriding its build-time
    /// declaration for this press alone. Applied by `collect_from_ctx` onto the
    /// pointer's sequence, which the enrolment walk reads immediately
    /// afterwards. See [`EventContext::set_drag_activation`].
    pub(crate) drag_activation_override: Option<teksilo_tokens::DragActivation>,
    /// Arbitration acts the handler performed on the sequence owning the
    /// pointer it is serving, in the order it performed them. Applied by
    /// `WidgetTree::collect_from_ctx` against that sequence.
    pub(crate) gesture_acts: Vec<GestureAct>,
    /// The handler asked for its pointer's whole interaction to be revoked.
    /// Queued by `WidgetTree::collect_from_ctx` onto the cancel funnel, so it
    /// runs after this dispatch rather than under it. Last reason wins.
    pub(crate) cancel_pointer_request: Option<crate::pointer::CancelReason>,
    /// The node whose handler is running, when the dispatcher knows it.
    /// `None` for a context made outside per-node dispatch (a gesture timer, a
    /// key-capture callback, an async completion).
    pub(crate) dispatch_node: Option<WidgetId>,
    /// The language of the content of `dispatch_node`. See
    /// [`content_language`](EventContext::content_language).
    pub(crate) content_language: Option<crate::language::LanguageTag>,
    /// The handler space of `dispatch_node`: the frame its pointer positions
    /// were localised into. Read by [`to_local`](EventContext::to_local).
    pub(crate) local_frame: Option<crate::arena::LocalFrame>,
    /// The node the router resolved as this dispatch's **target** — the
    /// innermost node the arena's hit walk accepted. Read by
    /// [`dispatch_target`](EventContext::dispatch_target).
    pub(crate) dispatch_target: Option<WidgetId>,
    /// How the focus being delivered was acquired, set only while an
    /// `on_focus(true, …)` handler runs. Read by
    /// [`focus_origin`](EventContext::focus_origin).
    pub(crate) focus_origin: Option<crate::focus::FocusOrigin>,
    /// Delayed overlay requests (request, delay, optional focus target,
    /// whether to dismiss sibling overlays when it finally shows).
    pub(crate) delayed_overlay_requests: Vec<(
        crate::overlay::OverlayRequest,
        std::time::Duration,
        Option<crate::widget_id::WidgetId>,
        bool,
    )>,
    /// Timed overlay requests (request, auto-dismiss delay).
    pub(crate) timed_overlay_requests: Vec<(crate::overlay::OverlayRequest, std::time::Duration)>,
    /// Reveal overlay requests (request, caller-owned animated progress
    /// signal, tween duration). The framework shows the overlay, then
    /// drives `progress` 0 → 1 on show and 1 → 0 on dismiss, deferring
    /// the actual stack removal until the roll-back tween completes —
    /// the same deferral the fade path uses, minus the opacity scope.
    /// The caller applies `progress` however it wants (e.g. an `Unroll`
    /// width). See [`show_overlay_with_reveal`](EventContext::show_overlay_with_reveal).
    pub(crate) reveal_overlay_requests: Vec<(
        crate::overlay::OverlayRequest,
        crate::signal::Signal<f32>,
        std::time::Duration,
    )>,
    /// Dismiss descendant overlays of the source widget's containing overlay.
    /// Optionally preserve the subtree rooted at a specific content widget ID.
    pub(crate) dismiss_descendant_overlays: Vec<Option<crate::widget_id::WidgetId>>,
    /// Cancel pending delayed overlays by content widget ID.
    pub(crate) cancel_delayed_overlays: Vec<crate::widget_id::WidgetId>,
    /// Overlays whose safe triangle should be armed at the current
    /// pointer position once this handler returns. See
    /// [`EventContext::arm_overlay_safe_region`].
    pub(crate) safe_region_arm_requests: Vec<crate::widget_id::WidgetId>,
    /// Widget IDs that need repainting (cross-widget signal propagation).
    pub(crate) repaint_requests: Vec<crate::widget_id::WidgetId>,
    /// Synthetic clicks to dispatch on target widgets after event processing.
    pub(crate) synthetic_clicks: Vec<crate::widget_id::WidgetId>,
    /// Focus requests — transfer focus to a specific widget (e.g., overlay content on open).
    pub(crate) focus_requests: Vec<crate::widget_id::WidgetId>,
    /// Focus-into requests — move focus to the *first focusable descendant* of
    /// the given widget, with no fallback to the widget itself when the subtree
    /// has none. The "dive into this region's content" intent (Enter on a tab
    /// header → into the tab panel), distinct from `focus_requests` which
    /// focuses the container itself as a last resort.
    pub(crate) focus_into_requests: Vec<crate::widget_id::WidgetId>,
    /// Drop keyboard focus once this handler returns. Applied before
    /// `focus_requests` / `focus_into_requests`, which
    /// [`clear_focus`](EventContext::clear_focus) empties as it is queued, so
    /// the order of the calls is the order of the effects.
    pub(crate) clear_focus_requested: bool,
    /// Rect-based "scroll this into view" requests, stated in the **queuing
    /// widget's own bounds space** — window coordinates everywhere except
    /// inside a content transform (a `SceneView`'s scene coordinates), which
    /// the ancestor walk carries outward one space at a time.
    /// Queued by [`ensure_visible`](EventContext::ensure_visible)
    /// / [`ensure_visible_with_margin`](EventContext::ensure_visible_with_margin).
    /// Drained in `collect_from_ctx`, which walks the ancestors of the widget
    /// whose handler queued the request and dispatches
    /// [`WidgetEvent::ScrollIntoView`](crate::event::WidgetEvent::ScrollIntoView)
    /// to every `clips_children` scroll container that doesn't already fully
    /// contain the rect — the same ancestor-walk the focus path uses, but
    /// with a caller-supplied rectangle instead of a widget's own bounds
    /// (so a caret, a virtualized row, or a scrolled-off tab header can be
    /// revealed even though it is not itself a distinct focused node).
    pub(crate) scroll_into_view_requests: Vec<ScrollRevealRequest>,
    /// Widget-id-based "scroll this into view" requests, queued by
    /// [`ensure_widget_visible`](EventContext::ensure_widget_visible) /
    /// [`ensure_widget_visible_with_margin`](EventContext::ensure_widget_visible_with_margin).
    /// Drained in `collect_from_ctx`, which resolves each id to its current
    /// absolute arena bounds and walks *that widget's* ancestors (the target
    /// widget itself excluded) dispatching
    /// [`WidgetEvent::ScrollIntoView`](crate::event::WidgetEvent::ScrollIntoView);
    /// a target in a hidden branch is held on the tree and revealed at the
    /// end of the next layout pass if that pass wakes it
    /// (`request_widget_reveal`).
    /// The convenience form of the rect API for a target that is a real
    /// mounted, non-virtualized child (a radio tile, a tab header) whose bounds
    /// the framework already knows — the caller need not compute the rect.
    pub(crate) scroll_widget_into_view_requests: Vec<(crate::widget_id::WidgetId, f32)>,
    /// Keyboard-highlight tooltip requests: surface the tooltip of the given
    /// (menu) item immediately and dismiss the previously-highlighted one.
    /// Drained after the handler (see `pointer_router::collect_from_ctx`).
    /// Only the last entry per handler is honoured — a handler sets one
    /// highlight per key.
    pub(crate) highlight_tooltip_requests: Vec<crate::widget_id::WidgetId>,
    /// Drag start request: (source_widget_id, payload, optional_preview_widget).
    pub(crate) drag_start_request: Option<(
        crate::widget_id::WidgetId,
        crate::drag_payload::DragPayload,
        Option<Box<dyn crate::widget::Widget>>,
    )>,
    /// Cancel any active drag session.
    pub(crate) cancel_drag: bool,
    /// Whether the drag session active while this context is live was
    /// started by an external (OS) drag. Read via `drag_is_external()`.
    /// `false` for hand-constructed contexts and when no drag is active.
    pub(crate) drag_is_external: bool,
    /// The identity of the key event being dispatched (the physical key when
    /// the window manager noted one). Read via `key_identity()`.
    pub(crate) key_identity: Option<u64>,
    /// Replace the tree-level theme. Drained after dispatch; triggers a
    /// composite-widget rebuild and full repaint.
    pub(crate) theme_request: Option<crate::styles::Theme>,
    /// Request that the app follow the OS theme (native / system mode).
    /// Drained after dispatch; the app switches to `ThemeMode::Native` and
    /// recomputes the theme from the current OS colours. Parameterless so
    /// `teksilo-widgets` never needs the app-layer `ThemeMode` enum.
    pub(crate) follow_system_request: bool,
    /// Replace the tree-level locale identifier. Drained after dispatch;
    /// triggers a composite-widget rebuild and full repaint.
    pub(crate) locale_request: Option<String>,
    /// Set the user-controlled text-scale factor. Drained after dispatch and
    /// fanned out to every window; grows all text without a rebuild.
    pub(crate) text_scale_request: Option<f32>,
    /// Set by `request_frame()`; consumed by the event dispatcher which
    /// forwards it to `WidgetTree::request_frame()` so the next layout
    /// pass advances the per-frame tick signal.
    pub(crate) frame_requested: bool,
    /// Optional reference to the tree's app-state registry, so handlers
    /// can look up application-scoped values via `app_state::<T>()`.
    /// Populated by the dispatcher before running each handler; `None`
    /// for hand-constructed contexts in tests.
    pub(crate) app_context: Option<std::rc::Rc<crate::event_source::TreeAppContext>>,
    /// App-level window-ops sink. Injected by the dispatcher so
    /// handlers can reach the multi-window API (`open_window`,
    /// `focus_window`, …) synchronously. For `EventContext`
    /// instances constructed outside a dispatch (standalone trees,
    /// tests) this is `None` and the multi-window methods no-op /
    /// return `None`.
    pub(crate) window_ops: Option<&'ops mut dyn crate::window::WindowOps>,
    /// [`WindowState`](crate::window::WindowState) for the window
    /// this tree belongs to. Cloned from the tree at construction.
    /// `None` for standalone trees.
    pub(crate) current_window: Option<crate::window::WindowState>,
    /// Snapshot of the tree's occlusion-aware window-active state
    /// (`focused AND not occluded`) at construction time. Distinct from
    /// `current_window.focused()` (raw OS focus, no occlusion). Read by
    /// [`window_active`](Self::window_active). Defaults `true` (matches the
    /// tree's initial value) for standalone / test contexts.
    pub(crate) tree_window_active: bool,
    /// Snapshot of the tree's OS screen-reader state at construction time.
    /// Read by [`screen_reader_state`](Self::screen_reader_state). `Unknown`
    /// for standalone / test contexts.
    pub(crate) tree_screen_reader: crate::environment::ScreenReaderState,
    /// Last `PointerMove` position observed by the tree. Snapshotted
    /// at handler-invocation time so widgets that don't see the live
    /// pointer event (e.g. an `on_hover` callback that fires on the
    /// boundary edge) can still query "where is the cursor right
    /// now". Read by the safe-triangle submenu hover gate.
    pub(crate) tree_pointer_position: Option<teksilo_canvas::Point>,
    /// True when the in-flight pointer press's hit target is a strict
    /// descendant of the widget whose handler is currently running and that
    /// descendant carries its own tap gesture (a chevron, checkbox, inline
    /// button). Set per-node by the dispatcher for `PointerDown`/`PointerUp`.
    /// Read via [`press_claimed_by_interactive_child`](Self::press_claimed_by_interactive_child).
    pub(crate) press_claimed_by_interactive_child: bool,
    /// Per-content-widget overlay bounds — and armed safe-triangle apex,
    /// when the overlay has one — snapshotted at handler invocation. A
    /// flat vec is fine: open overlays are typically 0–3 per tree. Read
    /// by [`EventContext::overlay_bounds_for_content`] and
    /// [`EventContext::overlay_safe_region_armed`].
    pub(crate) overlay_bounds_snapshot: Vec<(
        WidgetId,
        teksilo_canvas::Rect,
        Option<teksilo_canvas::Point>,
    )>,
    /// The widget holding focus when this batch began. Part of the same
    /// per-dispatch snapshot as the two above, and read by
    /// [`focused`](EventContext::focused).
    pub(crate) focused_widget: Option<WidgetId>,
    /// Intents queued by handlers via `send_intent`. Drained by the
    /// tree after event dispatch and routed source-widget → root.
    pub(crate) pending_intents: Vec<crate::intent::Intent>,
    /// Intents queued via `send_intent_from_focus`: routed from the focus
    /// the tree holds once this handler's effects, a modal dismissal among
    /// them, have been applied.
    pub(crate) pending_focus_intents: Vec<crate::intent::Intent>,
    /// The name of the intent whose action is running this handler, if it
    /// is an action's. See [`handling_intent`](EventContext::handling_intent).
    pub(crate) handling_intent: Option<&'static str>,
    /// The dispatcher sets this to the appropriate
    /// [`IntentSource`](crate::telemetry::IntentSource) before
    /// invoking a typed handler (menu select → `Menu`, AccessKit
    /// action → `Accessibility`, on_tap / button activation →
    /// `Handler`, …). `send_intent` reads it and stamps the intent
    /// before queuing. `None` outside a managed handler — bare
    /// programmatic sends keep their `Intent::source` value
    /// (default `Programmatic`).
    pub(crate) current_source: Option<crate::telemetry::IntentSource>,
    /// Key-capture callback armed via `ctx.begin_key_capture(...)`.
    /// The callback + its shared slot are installed on the tree by
    /// `collect_from_ctx`. Only one per ctx; the last caller wins.
    pub(crate) pending_key_capture: Option<crate::shortcut::KeyCaptureSlot>,
    /// Set to request cancellation of any armed key capture.
    pub(crate) cancel_key_capture: bool,
    /// Deferred mutations to the tree's [`ShortcutRegistry`](crate::shortcut::ShortcutRegistry),
    /// typically issued by settings-UI buttons to rebind or clear
    /// overrides. Applied in `collect_from_ctx` after the handler
    /// returns.
    pub(crate) pending_shortcut_mutations: Vec<ShortcutMutation>,
    /// Requests that the app-level event loop close the window this
    /// tree belongs to. Drained after dispatch via
    /// `WidgetTree::take_close_window_request`. Routed through the
    /// window's close guard (if any) — see
    /// [`WindowConfig::on_close_requested`](crate::window::WindowConfig::on_close_requested).
    pub(crate) close_window_requested: bool,
    /// Like [`close_window_requested`](Self::close_window_requested), but
    /// **bypasses** the window's close guard. Set by
    /// [`close_window_forced`](Self::close_window_forced). Drained after
    /// dispatch via `WidgetTree::take_force_close_request`. The escape
    /// hatch a confirmation dialog uses once the user confirms.
    pub(crate) force_close_requested: bool,
    /// Whether an in-window modal was open when this context was made. Read
    /// by [`give_close_request_to_modal`](Self::give_close_request_to_modal).
    pub(crate) modal_open: bool,
    /// Set by [`give_close_request_to_modal`](Self::give_close_request_to_modal);
    /// answered in `collect_from_ctx` as a close request with a modal open.
    pub(crate) close_request_to_modal: bool,
    /// Set by [`request_accessibility_update`](EventContext::request_accessibility_update);
    /// drained in `collect_from_ctx` to set `WidgetTree::a11y_dirty`, forcing the
    /// next `sync_accessibility` to re-walk the AccessKit tree. The general lever for a
    /// composing widget that restructured its subtree in a way that changes the AT tree
    /// (relayout alone no longer re-walks AT).
    pub(crate) request_a11y_update: bool,
    /// Set by [`request_soft_keyboard`](EventContext::request_soft_keyboard);
    /// drained in `collect_from_ctx` onto the tree, from where the app layer
    /// takes it once per dispatch — after the IME-allowance reconcile, which
    /// is the only place that knows whether re-asserting would cancel a live
    /// composition.
    pub(crate) soft_keyboard_request: Option<bool>,
    /// Messages queued by [`announce`](EventContext::announce) /
    /// [`announce_with`](EventContext::announce_with), drained into the tree's
    /// own live regions by `collect_from_ctx`. See [`crate::announcer`].
    pub(crate) announcements: Vec<(String, crate::announcer::Politeness)>,
    /// Layout direction (LTR/RTL) of the hosting tree, snapshotted at
    /// handler-invocation time by `make_event_context`. Read via
    /// [`is_rtl`](EventContext::is_rtl) so pointer / keyboard / drag
    /// handlers can mirror their x-axis logic live — a runtime locale
    /// switch dirties the tree but does **not** rebuild, so direction
    /// must be read here rather than captured at `build()` time.
    /// Defaults to `LeftToRight` for hand-constructed (test) contexts.
    pub(crate) layout_direction: crate::environment::LayoutDirection,
    /// What the tree knows about the sample being dispatched: which pointer
    /// produced it, where it was, and — for a scroll — its phase and source.
    /// Snapshotted by `make_event_context` from the tree's in-flight sample.
    /// Holds its default (a mouse at the epoch) for hand-constructed contexts
    /// and for handlers run outside a pointer dispatch (a timer, an
    /// accessibility action).
    pub(crate) input: crate::pointer::InputSnapshot,
    /// The frozen [`TouchAction`] for the gesture being handled. Populated by
    /// `make_event_context` from the pressed pointer's sequence; defaults to
    /// [`TouchAction::AUTO`] for a hand-constructed context and for a handler
    /// running outside a press — see
    /// [`touch_action`](EventContext::touch_action) and
    /// `crate::pointer::touch_action`.
    pub(crate) touch_action: TouchAction,
    /// The framework press held by the pointer being dispatched, as the router
    /// tracks it: `(inside, pending)`. `None` when that pointer holds no press
    /// — every handler outside a press, and every hand-constructed context.
    /// Read by [`is_pressed`](EventContext::is_pressed) and its two siblings.
    pub(crate) press: Option<(bool, bool)>,
    /// Debug-only WCAG 3.2.1 guard: `Some(flag)` where `flag` is set while a
    /// focus-change dispatch is running. `open_window` / `focus_window` warn if
    /// invoked while it reads `true` (a focus handler changing context). `None`
    /// for hand-constructed (test) contexts.
    pub(crate) in_focus_dispatch: Option<std::rc::Rc<std::cell::Cell<bool>>>,
    /// What asked for the context menu whose factory this context is serving.
    /// Set by `show_context_menu_for` only; `None` everywhere else. Read by
    /// [`context_menu_trigger`](EventContext::context_menu_trigger).
    pub(crate) context_menu_trigger: Option<crate::widget_builder::ContextMenuTrigger>,
    /// Whether the focus loss being delivered moved focus into a context menu
    /// opened for the widget that had it. Set by the dispatch of that one
    /// `FocusLost`; `false` everywhere else. Read by
    /// [`focus_lost_to_own_menu`](EventContext::focus_lost_to_own_menu).
    pub(crate) focus_lost_to_own_menu: bool,
}

/// One arbitration act a handler performed on its pointer's sequence.
///
/// Queued on the context and applied in order by
/// `WidgetTree::collect_from_ctx`, so a handler that claims and then rejects
/// leaves the sequence in the state its last word describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GestureAct {
    /// [`EventContext::claim_gesture`].
    Claim,
    /// [`EventContext::reject_gesture`].
    Reject,
    /// [`EventContext::hold_gesture`].
    Hold,
    /// [`EventContext::release_gesture`].
    Release,
}

/// Deferred edit to the tree's shortcut registry, queued on an
/// `EventContext` and applied in `collect_from_ctx`.
#[derive(Debug, Clone)]
pub(crate) enum ShortcutMutation {
    RebindPrimary {
        id: String,
        keystroke: Option<crate::shortcut::KeyStroke>,
    },
    RebindSecondary {
        id: String,
        keystroke: Option<crate::shortcut::KeyStroke>,
    },
    ClearOverride {
        id: String,
    },
}

/// A structural change to the widget tree, deferred until after event dispatch.
pub(crate) enum TreeMutation {
    SetDormant(WidgetId),
    Activate(WidgetId),
    Destroy(WidgetId),
    /// Typed mutable access to a mounted widget, applied in
    /// `apply_tree_mutations` where `&mut arena` is live. The boxed closure
    /// downcasts the node's `as_any_mut()` to the requested concrete type;
    /// `dirty` selects the post-mutation re-render level.
    WithWidgetMut {
        id: WidgetId,
        dirty: crate::binding::BindingLevel,
        apply: Box<dyn FnOnce(&mut dyn std::any::Any)>,
    },
    /// Re-run one widget's `build()` **now**, inside `apply_tree_mutations`,
    /// rather than marking it for the next layout pass. See
    /// [`EventContext::materialize_now`].
    MaterializeNow(WidgetId),
    /// `Space` on a data view's focused row: run the keyboard-toggle action
    /// published inside `row`, or `fallback` when the row publishes none.
    ///
    /// Deferred rather than resolved in the handler because finding the action
    /// means walking the row's subtree, and `EventContext` is a command buffer
    /// with no view of the arena. Carrying the fallback keeps the decision in
    /// one place: whether a row has a checkbox is a fact about the tree, not
    /// something the key handler can know.
    RowSpaceActivate {
        row: WidgetId,
        fallback: std::rc::Rc<dyn Fn(&mut EventContext)>,
    },
}

// Manual `Debug`: the `WithWidgetMut` closure is not `Debug`.
impl std::fmt::Debug for TreeMutation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SetDormant(id) => f.debug_tuple("SetDormant").field(id).finish(),
            Self::Activate(id) => f.debug_tuple("Activate").field(id).finish(),
            Self::MaterializeNow(id) => f.debug_tuple("MaterializeNow").field(id).finish(),
            Self::Destroy(id) => f.debug_tuple("Destroy").field(id).finish(),
            Self::WithWidgetMut { id, dirty, .. } => f
                .debug_struct("WithWidgetMut")
                .field("id", id)
                .field("dirty", dirty)
                .finish_non_exhaustive(),
            Self::RowSpaceActivate { row, .. } => f
                .debug_struct("RowSpaceActivate")
                .field("row", row)
                .finish_non_exhaustive(),
        }
    }
}

impl<'ops> EventContext<'ops> {
    pub(crate) fn new() -> Self {
        Self {
            cursor_request: None,
            declared_cursor_request: None,
            tree_mutations: Vec::new(),
            idle_callbacks: Vec::new(),
            modal_requests: Vec::new(),
            dismiss_modal: false,
            overlay_requests: Vec::new(),
            overlay_dismissals: Vec::new(),
            overlay_content_dismissals: Vec::new(),
            overlay_band_requests: Vec::new(),
            overlay_placement_updates: Vec::new(),
            overlay_placement_sources: Vec::new(),
            overlay_pause_requests: Vec::new(),
            dismiss_scope: None,
            pointer_capture: None,
            pointer_captor: None,
            dispatch_node: None,
            content_language: None,
            local_frame: None,
            dispatch_target: None,
            focus_origin: None,
            delayed_overlay_requests: Vec::new(),
            timed_overlay_requests: Vec::new(),
            reveal_overlay_requests: Vec::new(),
            dismiss_descendant_overlays: Vec::new(),
            cancel_delayed_overlays: Vec::new(),
            safe_region_arm_requests: Vec::new(),
            repaint_requests: Vec::new(),
            synthetic_clicks: Vec::new(),
            focus_requests: Vec::new(),
            focus_into_requests: Vec::new(),
            clear_focus_requested: false,
            scroll_into_view_requests: Vec::new(),
            scroll_widget_into_view_requests: Vec::new(),
            highlight_tooltip_requests: Vec::new(),
            drag_start_request: None,
            cancel_drag: false,
            drag_is_external: false,
            key_identity: None,
            theme_request: None,
            follow_system_request: false,
            locale_request: None,
            text_scale_request: None,
            frame_requested: false,
            app_context: None,
            pending_intents: Vec::new(),
            pending_focus_intents: Vec::new(),
            handling_intent: None,
            current_source: None,
            pending_key_capture: None,
            cancel_key_capture: false,
            pending_shortcut_mutations: Vec::new(),
            close_window_requested: false,
            force_close_requested: false,
            modal_open: false,
            close_request_to_modal: false,
            request_a11y_update: false,
            soft_keyboard_request: None,
            announcements: Vec::new(),
            window_ops: None,
            current_window: None,
            tree_window_active: true,
            tree_screen_reader: crate::environment::ScreenReaderState::Unknown,
            tree_pointer_position: None,
            press_claimed_by_interactive_child: false,
            overlay_bounds_snapshot: Vec::new(),
            focused_widget: None,
            layout_direction: crate::environment::LayoutDirection::LeftToRight,
            input: crate::pointer::InputSnapshot::default(),
            touch_action: TouchAction::AUTO,
            press: None,
            in_focus_dispatch: None,
            context_menu_trigger: None,
            focus_lost_to_own_menu: false,
            explicit_capture: false,
            recognized_owning_gesture: false,
            endless_drag_started: false,
            drag_activation_override: None,
            gesture_acts: Vec::new(),
            cancel_pointer_request: None,
        }
    }

    /// Record the [`TouchAction`] frozen at press for the sequence owning the
    /// pointer being dispatched. Called by `make_event_context`.
    pub(crate) fn with_touch_action(mut self, action: TouchAction) -> Self {
        self.touch_action = action;
        self
    }

    /// Record the framework press held by the pointer being dispatched, as
    /// `(inside, pending)`. Called by `make_event_context`.
    pub(crate) fn with_press(mut self, press: Option<(bool, bool)>) -> Self {
        self.press = press;
        self
    }

    /// Whether the pointer being dispatched holds a press whose visual is
    /// showing — inside its tap boundary and past any press-feedback delay.
    ///
    /// The framework already drives the pressed node's own
    /// [`pressed_signal`](crate::BuildContext::pressed_signal) from the same
    /// state; this is for a handler that has to *branch* on the press rather
    /// than paint it. `false` outside a press.
    pub fn is_pressed(&self) -> bool {
        matches!(self.press, Some((true, false)))
    }

    /// Whether the pointer being dispatched holds a press that has not left
    /// its tap boundary. Unlike [`is_pressed`](Self::is_pressed) this is still
    /// true during the press-feedback delay: the press is real, only its
    /// visual is being withheld.
    pub fn press_is_inside(&self) -> bool {
        matches!(self.press, Some((true, _)))
    }

    /// Whether the pointer being dispatched holds a press whose feedback delay
    /// has not elapsed — the press is inside a pan claimant and the framework
    /// is waiting to see whether it becomes a scroll.
    pub fn press_pending(&self) -> bool {
        matches!(self.press, Some((_, true)))
    }

    /// Record what the tree knows about the sample being dispatched. Called by
    /// `make_event_context` once per event batch.
    pub(crate) fn with_input_snapshot(mut self, input: crate::pointer::InputSnapshot) -> Self {
        self.input = input;
        self
    }

    /// Record who holds the capture of the pointer being dispatched, so
    /// [`owns_pointer`](Self::owns_pointer) can answer without a tree lookup.
    pub(crate) fn with_pointer_captor(mut self, captor: Option<WidgetId>) -> Self {
        self.pointer_captor = captor;
        self
    }

    /// Record the node the arena picked for this event — the *target*, which is
    /// not in general the node whose handler is running (a preview fires on
    /// every strict ancestor of it).
    pub(crate) fn with_dispatch_target(mut self, target: WidgetId) -> Self {
        self.dispatch_target = Some(target);
        self
    }

    /// Record which node's handler is about to run.
    pub(crate) fn with_dispatch_node(mut self, node: WidgetId) -> Self {
        self.dispatch_node = Some(node);
        self
    }

    /// Record the language of the content of the node whose handler is about
    /// to run.
    pub(crate) fn with_content_language(
        mut self,
        language: Option<crate::language::LanguageTag>,
    ) -> Self {
        self.content_language = language;
        self
    }

    /// The language of the content of the widget whose handler is running:
    /// its own
    /// [`content_language`](crate::widget_builder::WidgetBuilder::content_language)
    /// declaration, else its nearest ancestor's, else, inside an overlay, that
    /// of the widget the overlay is attached to.
    ///
    /// `None` when nothing declares one (the content is in the application's
    /// locale), and in a context made outside per-node dispatch (a gesture
    /// timer, an action, an async completion), which belongs to no widget.
    pub fn content_language(&self) -> Option<&crate::language::LanguageTag> {
        self.content_language.as_ref()
    }

    /// Record the handler space of the node whose handler is about to run —
    /// the frame its event was localised into.
    pub(crate) fn with_local_frame(mut self, frame: crate::arena::LocalFrame) -> Self {
        self.local_frame = Some(frame);
        self
    }

    /// A window-logical point in the space this handler receives positions
    /// in: the conversion the dispatcher applied to the event's own position.
    ///
    /// For the positions a handler is handed in window space —
    /// [`WidgetEvent::Scroll`](crate::event::WidgetEvent::Scroll)'s and
    /// [`WidgetEvent::PointerCancel`](crate::event::WidgetEvent::PointerCancel)'s
    /// `window_position`, the [`coalesced`](Self::coalesced) samples,
    /// [`tree_pointer_position`](Self::tree_pointer_position) — when the
    /// handler works in its own: exact under a `Scale`, a `Rotate` or a
    /// `SceneView`, where subtracting the widget's origin is not.
    /// [`WidgetTree::window_to_local`](crate::WidgetTree::window_to_local) is
    /// the same conversion outside a handler.
    ///
    /// `None` for a context made outside per-node dispatch (a gesture timer, a
    /// key-capture callback, an async completion): there is no widget to be
    /// local to.
    pub fn to_local(&self, window_point: teksilo_canvas::Point) -> Option<teksilo_canvas::Point> {
        self.local_frame.map(|frame| frame.to_local(window_point))
    }

    /// What asked for the context menu, inside a
    /// [`ContextMenuFactory`](crate::widget_builder::ContextMenuFactory); `None`
    /// in any other handler.
    ///
    /// The factory's point is where the user pointed only for
    /// [`Pointer`](crate::widget_builder::ContextMenuTrigger::Pointer). A menu
    /// the keyboard or an assistive technology asked for is anchored on the
    /// widget it is about, so a factory that moves a caret or picks an item
    /// from the point does that for a pointer alone.
    pub fn context_menu_trigger(&self) -> Option<crate::widget_builder::ContextMenuTrigger> {
        self.context_menu_trigger
    }

    /// Whether the focus loss an `on_focus(false, …)` handler is being told
    /// about moved focus into a context menu opened for this widget, or for a
    /// part of it (a data view's row): the menu a right-click, the menu key,
    /// Shift+F10 or an assistive technology opened while the widget had focus.
    ///
    /// Focus is only lent to that menu. Escape, or a row that runs, hands it
    /// back to the widget, which then receives a focus gain; so does Tab when
    /// the widget is the window's only stop, since Tab from the menu goes where
    /// Tab from the widget goes. If focus goes to another widget from the menu
    /// (Tab, a click on another control, a row that focuses something else),
    /// the framework first gives it back to the widget and then moves it on. A
    /// widget that was disabled meanwhile, or whose menu closed giving focus to
    /// nobody, is sent an ordinary loss alone. Either way the widget ends with
    /// a gain or an ordinary loss, for which this returns `false`. A widget that ends an edit when focus
    /// leaves it (a text field commits there) skips that work when this is
    /// `true`, so the edit outlives its own menu, as it does in a native line
    /// edit.
    ///
    /// `false` in any other handler, including one run by work that handler
    /// queued (an intent it sent), and for a menu opened for an ancestor of the
    /// focused widget, which is about something else.
    pub fn focus_lost_to_own_menu(&self) -> bool {
        self.focus_lost_to_own_menu
    }

    /// The pointer that produced the event being handled.
    ///
    /// Two dispatches have a pointer without having a sample, and both report
    /// it: a gesture the timer recognised — a hold — reports the **contact that
    /// held**, and a drag-and-drop handler (`on_drag_hover` / `on_drag_tick` /
    /// `on_drag_leave` / `on_drop`) reports the pointer **that started the
    /// drag**, which is what makes it right inside a tick fired from a layout
    /// pass or an OS drag phase delivered from a platform thread. Outside any
    /// pointer, scroll, gesture or drag dispatch — an assistive-technology
    /// action, a hand-constructed test context — this is the mouse at the tree
    /// epoch, which is the same answer every such handler got before pointers
    /// were distinguishable.
    pub fn pointer(&self) -> crate::pointer::PointerInfo {
        self.input.pointer
    }

    /// What kind of device is pointing: mouse, finger, stylus.
    ///
    /// The one question most handlers actually need — it is what decides
    /// whether a hover affordance is reachable, whether a target needs slop,
    /// and which gesture profile governs.
    pub fn pointer_kind(&self) -> teksilo_tokens::PointerKind {
        self.input.pointer.kind
    }

    /// Where the pointer was, in window-logical coordinates, when the event
    /// being handled was produced.
    ///
    /// `None` for an event that carries no position — a keyboard-driven
    /// scroll, a wheel notch (which routes by hover rather than by position),
    /// anything dispatched outside a pointer sample. Distinct from
    /// [`tree_pointer_position`](Self::tree_pointer_position), which reports
    /// where the pointer is *at this instant* regardless of what is being
    /// dispatched.
    pub fn pointer_position(&self) -> Option<teksilo_canvas::Point> {
        self.input.position
    }

    /// The positions the OS batched into the packet being dispatched, oldest
    /// first and **excluding** the packet's own
    /// ([`pointer_position`](Self::pointer_position), which is the newest).
    ///
    /// A backend whose device outruns the window's message rate hands over one
    /// sample per *message* and puts the intermediate positions here, each with
    /// the [`PointerAxes`](crate::pointer::PointerAxes) it was sampled at and
    /// its own [`EventTime`](crate::pointer::EventTime). A surface that must
    /// see every position a stylus produced — an ink tool is the case this
    /// exists for — iterates these and *then* handles
    /// [`pointer_position`](Self::pointer_position), and is correct whether or
    /// not the backend batches, because a backend that does not returns an
    /// empty slice.
    ///
    /// **Window**-logical coordinates, like
    /// [`WidgetEvent::Scroll`](crate::event::WidgetEvent::Scroll)'s `window_position` and
    /// for the same reason: a batch has no single widget to localise against.
    /// A handler working in its own space converts at the use site.
    ///
    /// Empty on every dispatch that is not a pointer sample — a gesture the
    /// timer recognised, a drag-and-drop tick, an assistive-technology action.
    /// Those batched nothing, and reporting whichever sample arrived last would
    /// attribute its positions to a gesture that did not produce them.
    pub fn coalesced(&self) -> &[crate::pointer::CoalescedSample] {
        &self.input.coalesced
    }

    /// Where in a continuous scroll gesture the event being handled sits.
    ///
    /// [`ScrollPhase::Discrete`](crate::pointer::ScrollPhase::Discrete) — a
    /// self-contained wheel notch — for everything that is not a phased
    /// gesture, which is every scroll Teksilo produced before the touch
    /// programme.
    pub fn scroll_phase(&self) -> crate::pointer::ScrollPhase {
        self.input.scroll_phase
    }

    /// What produced the scroll being handled: a notched wheel, a precision
    /// trackpad, a synthesised touch pan, or the app itself.
    pub fn scroll_source(&self) -> crate::pointer::ScrollSource {
        self.input.scroll_source
    }

    /// The [`TouchAction`] governing the gesture being handled.
    ///
    /// The value is **frozen at press** for the whole gesture's lifetime: the
    /// router computes it once, from `WidgetTree::effective_touch_action` of
    /// the pressed target, and stores it on that pointer's
    /// [`PointerSequence`](crate::gesture::PointerSequence), so a handler never
    /// re-reads a subtree that may have rebuilt mid-gesture.
    ///
    /// [`TouchAction::AUTO`] — the neutral value — outside a press, and for a
    /// hand-constructed context. A mouse never consults this at all. See
    /// `crate::pointer::touch_action`.
    pub fn touch_action(&self) -> TouchAction {
        self.touch_action
    }

    /// Snapshot the hosting tree's layout direction. Called by
    /// `make_event_context` once per event batch so x-axis handlers
    /// (resize, drag-reorder, arrow-key navigation) can mirror under
    /// RTL without a rebuild.
    pub(crate) fn with_layout_direction(
        mut self,
        direction: crate::environment::LayoutDirection,
    ) -> Self {
        self.layout_direction = direction;
        self
    }

    /// Layout direction of the hosting tree at dispatch time.
    pub fn layout_direction(&self) -> crate::environment::LayoutDirection {
        self.layout_direction
    }

    /// Whether the hosting tree is laid out right-to-left. Mirrors
    /// [`LayoutContext::is_rtl`](crate::widget::LayoutContext::is_rtl)
    /// for the event-dispatch side.
    pub fn is_rtl(&self) -> bool {
        self.layout_direction == crate::environment::LayoutDirection::RightToLeft
    }

    /// The widget that held focus when this event batch began.
    ///
    /// A snapshot, not a live read: it answers what the tree's focus was at
    /// dispatch time, so a handler that has already called
    /// [`request_focus`](EventContext::request_focus) still sees the old
    /// value. That is the useful reading for a handler deciding *whether* to
    /// act on the focused widget.
    ///
    /// `None` when nothing is focused, and also for an `EventContext` built
    /// outside `WidgetTree::make_event_context`, which is what a hand-made
    /// test context is. Treat it as `None`-safe, like the other snapshots.
    ///
    /// The reason this exists: a widget-scoped shortcut fires before the
    /// focused widget sees the key, so a container that binds a key which its
    /// own children also handle has no other way to yield to them.
    /// `MessageBox` is the case that asked for it, where Enter is bound to the
    /// default button and must not answer for the button the user has actually
    /// tabbed to.
    pub fn focused(&self) -> Option<WidgetId> {
        self.focused_widget
    }

    /// Attach a per-dispatch snapshot of read-only tree query state
    /// (current pointer position, overlay bounds, focus). Called by
    /// `WidgetTree::make_event_context` once per event batch. Test
    /// `EventContext`s that don't go through that path stay with
    /// empty snapshots — handlers must treat every read as `None`-
    /// safe.
    pub(crate) fn with_query_snapshot(
        mut self,
        pointer: Option<teksilo_canvas::Point>,
        overlays: Vec<(
            WidgetId,
            teksilo_canvas::Rect,
            Option<teksilo_canvas::Point>,
        )>,
        focused: Option<WidgetId>,
    ) -> Self {
        self.tree_pointer_position = pointer;
        self.overlay_bounds_snapshot = overlays;
        self.focused_widget = focused;
        self
    }

    /// Attach the app-level window-ops sink and the hosting tree's
    /// [`WindowState`](crate::window::WindowState). Called by the
    /// dispatcher once per event batch so handlers can reach the
    /// multi-window API synchronously.
    pub(crate) fn with_window_context(
        mut self,
        ops: &'ops mut dyn crate::window::WindowOps,
        current_window: Option<crate::window::WindowState>,
    ) -> Self {
        self.window_ops = Some(ops);
        self.current_window = current_window;
        self
    }

    /// Snapshot the tree's occlusion-aware window-active state. Called by
    /// `make_event_context` once per event batch so handlers can read
    /// [`window_active`](Self::window_active).
    pub(crate) fn with_window_active(mut self, active: bool) -> Self {
        self.tree_window_active = active;
        self
    }

    /// Snapshot the tree's OS screen-reader state. Called by
    /// `make_event_context` once per event batch so handlers can read
    /// [`screen_reader_state`](Self::screen_reader_state).
    pub(crate) fn with_screen_reader_state(
        mut self,
        state: crate::environment::ScreenReaderState,
    ) -> Self {
        self.tree_screen_reader = state;
        self
    }

    /// Record whether an in-window modal is open in the tree.
    pub(crate) fn with_modal_open(mut self, open: bool) -> Self {
        self.modal_open = open;
        self
    }

    /// Attach the tree's shared "inside focus dispatch" flag (WCAG 3.2.1
    /// debug guard). See [`EventContext::open_window`].
    pub(crate) fn with_focus_dispatch_flag(
        mut self,
        flag: std::rc::Rc<std::cell::Cell<bool>>,
    ) -> Self {
        self.in_focus_dispatch = Some(flag);
        self
    }

    /// Debug-only: warn (once per call) if a context change is being made from
    /// inside a focus-change dispatch — a WCAG 3.2.1 (On Focus) anti-pattern.
    /// Compiled out entirely in release builds.
    #[inline]
    fn warn_if_context_change_in_focus_dispatch(&self, what: &str) {
        #[cfg(debug_assertions)]
        if self.in_focus_dispatch.as_ref().is_some_and(|f| f.get()) {
            eprintln!(
                "[teksilo a11y] WCAG 3.2.1 (On Focus): `{what}` was called from \
                 inside an on_focus handler. Changing context (opening/focusing a \
                 window, navigating) merely because a control received focus \
                 surprises keyboard users tabbing through the UI. Move this to an \
                 explicit activation handler (on_tap / on_activate / a shortcut)."
            );
        }
        let _ = what;
    }

    /// Attach the tree's app-state registry so handlers can look up
    /// application-scoped values (`ClipboardHandle`, `SharedTypesetter`,
    /// …). Called by the dispatcher once per event batch.
    pub(crate) fn with_app_context(
        mut self,
        ctx: std::rc::Rc<crate::event_source::TreeAppContext>,
    ) -> Self {
        self.app_context = Some(ctx);
        self
    }

    /// Record whether the drag session active while this context is live
    /// originated from an external (OS) drag. Set by `make_event_context`.
    pub(crate) fn with_drag_external(mut self, is_external: bool) -> Self {
        self.drag_is_external = is_external;
        self
    }

    pub(crate) fn with_key_identity(mut self, identity: Option<u64>) -> Self {
        self.key_identity = identity;
        self
    }

    /// The identity of the key whose `KeyDown` or `KeyUp` is being handled:
    /// the physical key when the window manager reported one, so a press
    /// and its release match even when their logical keys differ ("€"
    /// pressed, "2" released once Shift is up), else a hash of the logical
    /// key. `None` outside a key event. For a widget that forwards keys and
    /// must release what it pressed (a web view).
    #[doc(hidden)]
    pub fn key_identity(&self) -> Option<u64> {
        self.key_identity
    }

    /// Whether a drag is currently in flight that was started by an external
    /// (OS) drag-and-drop (files / text / URLs from another application),
    /// rather than by an in-app `start_drag`. Useful in `on_drag_leave` /
    /// `on_drag_tick` handlers, which don't receive the payload directly;
    /// in `on_drag_hover` / `on_drop` prefer `payload.is_external()`.
    pub fn drag_is_external(&self) -> bool {
        self.drag_is_external
    }

    /// Look up an application-scoped value by type. Mirrors
    /// `BuildContext::app_state`. Returns `None` when the handler was
    /// invoked without a registry (hand-constructed `EventContext` in
    /// tests, or when no value of that type was registered).
    pub fn app_state<T: 'static>(&self) -> Option<&T> {
        self.app_context
            .as_ref()
            .and_then(|ctx| ctx.app_state::<T>())
    }

    /// Borrow the [`AppEventPoster`](crate::AppEventPoster) installed
    /// by the framework. Used by integrations that need to post
    /// typed payloads back to the UI loop from a worker thread
    /// (`teksilo_platform::file_dialog`'s `RfdAsyncBackend`, future
    /// async-result features). Returns `None` for hand-constructed
    /// `EventContext`s in tests.
    pub fn poster(&self) -> Option<&std::sync::Arc<dyn crate::AppEventPoster>> {
        self.app_context.as_ref().and_then(|ctx| ctx.poster())
    }

    /// Ask the tree to pump one more frame after this handler returns.
    /// Use from event handlers that kick off per-frame work (pending
    /// document events to drain, drag-select auto-scroll, caret blink
    /// restart on focus). See `WidgetTree::request_frame` for the
    /// draw-when-needed contract.
    pub fn request_frame(&mut self) {
        self.frame_requested = true;
    }

    /// Dispatch an [`Intent`](crate::intent::Intent) as if the source
    /// widget pressed its keyboard shortcut. The framework walks
    /// source-widget → root after the current handler returns,
    /// invoking any matching [`Action`](crate::action::Action) it
    /// finds. From inside an open modal presented in the window, what
    /// nothing in the modal takes walks on to the page behind it, from the
    /// widget the modal was opened from. Unmatched intents are silently
    /// dropped.
    ///
    /// The intent's `source` is overridden by the dispatcher's
    /// current handler-source label (`current_source`) when one is
    /// active. This is how the framework distinguishes
    /// `IntentSource::Handler` (button taps, generic on_tap) from
    /// `IntentSource::Menu`, `IntentSource::Accessibility`, etc.
    /// Programmatic callers outside any handler pass through with
    /// `IntentSource::Programmatic` (the default).
    pub fn send_intent(&mut self, intent: impl Into<crate::intent::Intent>) {
        let mut intent: crate::intent::Intent = intent.into();
        if let Some(src) = self.current_source {
            intent.source = src;
        }
        self.pending_intents.push(intent);
    }

    /// Queue `intent` to be dispatched from the widget that holds keyboard
    /// focus once this handler's other effects have been applied, the way a
    /// keyboard shortcut is dispatched. [`send_intent`](Self::send_intent)
    /// dispatches from the widget whose handler is running instead.
    ///
    /// The difference matters for a surface that runs commands on behalf of
    /// whatever the user was working in and then closes, such as a command
    /// palette: it calls [`dismiss_modal`](Self::dismiss_modal), focus goes
    /// back to the editor the palette was opened over, and the intent then
    /// walks from that editor, so the actions it registered answer. Sent with
    /// `send_intent`, the same intent would start from the palette, which is
    /// gone by the time the walk runs, and walk on from the widget the palette
    /// was attached to rather than from the editor.
    ///
    /// A menu row is the other such surface. It closes its menu
    /// ([`dismiss_self_overlay_chain`](Self::dismiss_self_overlay_chain)),
    /// which gives focus back to the widget the menu was opened over, and its
    /// command starts there: a menu bar's Edit ▸ Copy copies in the focused
    /// field. The focus is read after every overlay this handler closes has
    /// given focus back, whatever order the handler asked for things in.
    ///
    /// With nothing focused, it starts in the topmost modal overlay that is
    /// up when this handler is not in one (as if focus were there: a dialog
    /// is in front of the page), and otherwise falls back to this handler's
    /// widget, its walk crossing the overlays it was in as they were when the
    /// handler ran; when the handler closed the modal it was in (a palette
    /// opened with nothing focused), to the window's root instead, where an
    /// intent with no source widget starts.
    pub fn send_intent_from_focus(&mut self, intent: impl Into<crate::intent::Intent>) {
        let mut intent: crate::intent::Intent = intent.into();
        if let Some(src) = self.current_source {
            intent.source = src;
        }
        self.pending_focus_intents.push(intent);
    }

    /// The name of the intent this handler is the action of, `None` outside
    /// an [`Action`](crate::action::Action)'s handler. What a surface opened
    /// by a command reads to know which command opened it: the command
    /// palette closes again on the chord of the command that presented it.
    #[doc(hidden)]
    pub fn handling_intent(&self) -> Option<&'static str> {
        self.handling_intent
    }

    /// Run a closure with the given `IntentSource` active. Any
    /// `ctx.send_intent(...)` issued from within the closure will
    /// be tagged with this source instead of the dispatcher's
    /// default (`Handler` / `Shortcut` / `Accessibility`).
    ///
    /// The previous source is restored after the closure returns.
    /// Panic during the closure unwinds the dispatcher's whole
    /// frame, so the EventContext is destroyed before the next
    /// dispatch — no need for a panic-safe drop guard.
    ///
    /// Used by framework widgets that want a more specific source
    /// label than the default — `MenuItem` wraps its activation
    /// handler to emit `IntentSource::Menu`, etc.
    pub fn with_intent_source<R>(
        &mut self,
        source: crate::telemetry::IntentSource,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let prev = self.current_source.replace(source);
        let r = f(self);
        self.current_source = prev;
        r
    }

    /// Arm a one-shot key-capture callback, returning a
    /// [`CaptureHandle`](crate::shortcut::CaptureHandle) whose `Drop`
    /// cancels the capture if it hasn't fired yet. The next `KeyDown`
    /// bypasses shortcut resolution and invokes the callback with:
    /// - the captured [`KeyStroke`](crate::shortcut::KeyStroke)
    /// - mutable access to the registry (rebinds in-place)
    /// - a mutable [`EventContext`] (emit commands, send intents,
    ///   dismiss overlays, …)
    ///
    /// The handle must be stored somewhere with an appropriate
    /// lifetime (typically in the calling widget's state) or the
    /// capture will be cancelled immediately when the returned
    /// handle drops at end of scope.
    pub fn begin_key_capture(
        &mut self,
        callback: impl FnOnce(
            crate::shortcut::KeyStroke,
            &mut crate::shortcut::ShortcutRegistry,
            &mut EventContext,
        ) + 'static,
    ) -> crate::shortcut::CaptureHandle {
        let slot: crate::shortcut::KeyCaptureSlot =
            std::rc::Rc::new(std::cell::RefCell::new(Some(Box::new(callback))));
        self.pending_key_capture = Some(slot.clone());
        self.cancel_key_capture = false;
        crate::shortcut::CaptureHandle::new(slot)
    }

    /// Cancel any key capture armed earlier in this handler or via
    /// `WidgetTree::begin_key_capture` before the handler ran.
    pub fn cancel_key_capture(&mut self) {
        self.pending_key_capture = None;
        self.cancel_key_capture = true;
    }

    /// Queue a deferred rebind of the primary keystroke for the
    /// registered shortcut with the given id. Applied by the tree
    /// after the current handler returns. Use `None` to explicitly
    /// unbind the slot.
    pub fn rebind_shortcut_primary(
        &mut self,
        id: impl Into<String>,
        keystroke: Option<crate::shortcut::KeyStroke>,
    ) {
        self.pending_shortcut_mutations
            .push(ShortcutMutation::RebindPrimary {
                id: id.into(),
                keystroke,
            });
    }

    /// Queue a deferred rebind of the secondary keystroke for the
    /// registered shortcut with the given id.
    pub fn rebind_shortcut_secondary(
        &mut self,
        id: impl Into<String>,
        keystroke: Option<crate::shortcut::KeyStroke>,
    ) {
        self.pending_shortcut_mutations
            .push(ShortcutMutation::RebindSecondary {
                id: id.into(),
                keystroke,
            });
    }

    /// Queue a deferred clear of any user override for the given
    /// shortcut id, restoring its declared defaults.
    pub fn clear_shortcut_override(&mut self, id: impl Into<String>) {
        self.pending_shortcut_mutations
            .push(ShortcutMutation::ClearOverride { id: id.into() });
    }

    /// Request that the application close the window this tree
    /// belongs to. Drained by the app event loop after the handler
    /// returns. Typical use: title-bar close button handlers.
    ///
    /// This is a *guarded* close: if the window declared a close guard
    /// via
    /// [`WindowConfig::on_close_requested`](crate::window::WindowConfig::on_close_requested)
    /// or [`can_close`](crate::window::WindowConfig::can_close), that
    /// guard runs first and may veto the close or defer its answer. While a
    /// modal dialog window blocks this window, the request brings the dialog
    /// forward and closes nothing, as a click on its close button does. To
    /// skip the guard, use [`close_window_forced`](Self::close_window_forced).
    pub fn close_window(&mut self) {
        self.close_window_requested = true;
    }

    /// Request that the application close this tree's window
    /// **unconditionally**, bypassing any close guard declared via
    /// [`WindowConfig::on_close_requested`](crate::window::WindowConfig::on_close_requested)
    /// / [`can_close`](crate::window::WindowConfig::can_close).
    ///
    /// It closes the window this context belongs to, which for the answer
    /// of a dialog is not always the window it is about: a `MessageBox` is
    /// a native modal window of its own on macOS and Windows, and its answer
    /// runs there. A close guard that asks the user answers through its
    /// [`CloseDecision`](crate::window::CloseDecision) instead, which knows
    /// the window it is for; to close another window from an answer, name it
    /// with [`close_window_by_id`](Self::close_window_by_id).
    pub fn close_window_forced(&mut self) {
        self.force_close_requested = true;
    }

    /// Whether a modal overlay is open in this window: a dialog presented in
    /// the window or the command palette. For a handler or a post-mount
    /// action that would move focus programmatically: moving it under the
    /// modal's scrim would leave the user in a page they cannot reach.
    // Shared plumbing for teksilo-widgets (`DockingModel::focus_dock`);
    // whether to document it is open.
    #[doc(hidden)]
    pub fn is_modal_open(&self) -> bool {
        self.modal_open
    }

    /// Give the window's close button's request to the in-window modal open
    /// in it, if one is: the modal does what Escape does there, and the window
    /// is not asked to close, as with Alt+F4 or the OS close button. Returns
    /// `false`, doing nothing, when no in-window modal is open, and the caller
    /// closes the window as it would.
    ///
    /// For a title bar's close button, which stays live under a modal's scrim;
    /// [`close_window`](Self::close_window) asks the window's guard with the
    /// modal still up.
    #[doc(hidden)]
    pub fn give_close_request_to_modal(&mut self) -> bool {
        self.close_request_to_modal |= self.modal_open;
        self.modal_open
    }

    // -------------------- Multi-window API --------------------

    /// Cursor position at the moment this handler was invoked. `None`
    /// when no `PointerMove` has reached the tree yet, or when the
    /// context was constructed without a tree-side snapshot (e.g.
    /// hand-built `EventContext`s in tests). Used by the safe-triangle
    /// submenu hover gate.
    pub fn tree_pointer_position(&self) -> Option<teksilo_canvas::Point> {
        self.tree_pointer_position
    }

    /// True when the in-flight pointer press's hit target is a strict
    /// descendant of THIS handler's widget that carries its own tap gesture
    /// (chevron, checkbox, inline button). A row/container that selects on
    /// press should early-return `EventResponse::Ignored` when this is set, so
    /// the press belongs to the inner control, not the row. Only meaningful
    /// inside `on_pointer_event` handlers for `PointerDown`/`PointerUp`.
    pub fn press_claimed_by_interactive_child(&self) -> bool {
        self.press_claimed_by_interactive_child
    }

    /// The node this dispatch is **addressed to** — the innermost node the
    /// arena's hit walk accepted for this pointer sample, with
    /// [`hit_transparent`](crate::widget_builder::HandlerSet::hit_transparent),
    /// [`Widget::hit_shape`](crate::widget::Widget::hit_shape),
    /// [`Widget::accepts_child_hit`](crate::widget::Widget::accepts_child_hit)
    /// and `event_pass_through` all already applied.
    ///
    /// The point of it is the **preview** pass. `on_pointer_event` fires on
    /// every strict ancestor of the target during preview and on the target
    /// itself during the bubble, so an ancestor handler cannot otherwise tell
    /// "a descendant won the walk" from "I am the one that was hit". A widget
    /// that owns a second picking system over the same area needs exactly that
    /// distinction, to know whether to yield: comparing this against its own id
    /// reads the arena's verdict instead of re-deriving it from a rectangle,
    /// which is what keeps the two pickers from answering in different orders.
    ///
    /// `None` for a context made outside pointer dispatch (a gesture timer, a
    /// key-capture callback, an async completion). Treat `None` as "no verdict
    /// available", not as "not the target".
    pub fn dispatch_target(&self) -> Option<WidgetId> {
        self.dispatch_target
    }

    /// How the focus an `on_focus(true, …)` handler is being told about was
    /// acquired: the origin [`FocusGained`](crate::event::WidgetEvent::FocusGained)
    /// carries, which the `bool` handler signature does not.
    ///
    /// `None` everywhere else, including focus *loss*. The case that needs it
    /// is [`FocusOrigin::Restored`](crate::focus::FocusOrigin::Restored): a
    /// widget whose focus arrived because a rebuild replaced its predecessor
    /// must not run its arrival behaviour (a text field selecting all of its
    /// text) as if the user had just tabbed in.
    pub fn focus_origin(&self) -> Option<crate::focus::FocusOrigin> {
        self.focus_origin
    }

    /// Look up the bounds rect of an open overlay by its root content
    /// widget id. Returns `None` when no such overlay is currently
    /// active. The snapshot is taken once per dispatch; mid-handler
    /// `show_overlay` calls will not appear here. Used by the
    /// safe-triangle submenu hover gate.
    pub fn overlay_bounds_for_content(&self, content_id: WidgetId) -> Option<teksilo_canvas::Rect> {
        self.overlay_bounds_snapshot
            .iter()
            .find(|(cid, _, _)| *cid == content_id)
            .map(|(_, r, _)| *r)
    }

    /// Whether a safe-triangle traversal toward the overlay rooted at
    /// `content_id` is still live — i.e. whether the user may still be on
    /// their way to that submenu.
    ///
    /// A widget whose hover would otherwise tear the overlay down (a
    /// sibling menu row switching the selection) asks this first and
    /// stands aside while it is `true`, leaving the dismissal to the
    /// overlay's own pointer-leave grace — which tests the cone on every
    /// sample and closes the overlay one `delay` after the pointer stops
    /// heading there.
    ///
    /// **This is deliberately the armed window, not a point-in-cone
    /// test.** A sibling row's hover fires exactly once, at the instant
    /// the pointer crosses onto it — a pixel or two from the apex, where
    /// the cone is a needle — so answering "is this one sample inside the
    /// cone" made a single quantized step final, and any departure
    /// steeper than the cone (which is most of them, for a wide menu with
    /// a short submenu) killed the submenu the moment the pointer left
    /// the trigger row. Whether *this* sample is inside the cone is the
    /// framework's question, asked continuously; the widget's question is
    /// only whether to get out of the way.
    ///
    /// `false` when no region is armed and when its budget is spent.
    ///
    /// Arm the region with
    /// [`arm_overlay_safe_region`](Self::arm_overlay_safe_region).
    pub fn overlay_safe_region_armed(&self, content_id: WidgetId) -> bool {
        self.overlay_bounds_snapshot
            .iter()
            .find(|(cid, _, _)| *cid == content_id)
            .is_some_and(|(_, _, apex)| apex.is_some())
    }

    pub fn window(&self) -> Option<&crate::window::WindowState> {
        self.current_window.as_ref()
    }

    /// Whether the host window is currently active (`focused AND not
    /// occluded`) — the occlusion-aware companion to
    /// `self.window().map(|w| w.focused())` (raw OS focus). Snapshotted at
    /// context construction. Matches [`BuildContext::window_active`].
    ///
    /// [`BuildContext::window_active`]: crate::build_context::BuildContext::window_active
    pub fn window_active(&self) -> bool {
        self.tree_window_active
    }

    /// Whether the operating system says a screen reader is running, as it
    /// was when this event batch was dispatched (a snapshot). Only `Active`
    /// means a reader is present. See
    /// [`BuildContext::screen_reader_signal`] for the contract and the
    /// reactive form.
    ///
    /// [`BuildContext::screen_reader_signal`]: crate::build_context::BuildContext::screen_reader_signal
    pub fn screen_reader_state(&self) -> crate::environment::ScreenReaderState {
        self.tree_screen_reader
    }

    /// Open a new window, creating the winit-level surface
    /// synchronously. The returned id is immediately valid for
    /// [`focus_window`](Self::focus_window),
    /// [`window_state`](Self::window_state), and
    /// [`find_window`](Self::find_window).
    ///
    /// Panics when called from a handler on a standalone `WidgetTree`
    /// (no app context) — tests should not invoke this method.
    pub fn open_window(
        &mut self,
        config: crate::window::WindowConfig,
    ) -> crate::window::TeksiloWindowId {
        self.warn_if_context_change_in_focus_dispatch("open_window");
        self.window_ops
            .as_deref_mut()
            .expect("open_window called outside of a dispatch")
            .open_window(config)
    }

    /// Find a window by the string id assigned via
    /// [`WindowConfig::id`](crate::window::WindowConfig::id). Returns
    /// `None` if no open window carries that id.
    pub fn find_window(&self, string_id: &str) -> Option<crate::window::TeksiloWindowId> {
        self.window_ops.as_deref()?.find_window(string_id)
    }

    /// Change the string id of the open window `window` to `new_id`.
    ///
    /// For a window whose id names what it shows, when what it shows moves:
    /// a document window keyed by its file's path after Save As, after a
    /// backup is restored into it, or when it switches to another document
    /// in place. Without it the window keeps the old id:
    /// [`find_window`](Self::find_window) still finds it under the old path
    /// (so opening the file left behind raises the moved window instead of
    /// opening it), and its geometry is still saved under the old id (so
    /// after a restart the document at its new place opens at the default
    /// size).
    ///
    /// Once it returns `Ok`:
    ///
    /// - [`find_window`](Self::find_window) finds the window under `new_id`
    ///   and no longer under its old id, and
    ///   [`WindowState::string_id`](crate::window::WindowState::string_id)
    ///   reads `new_id`. A window opened later with the old id is a new
    ///   window, as for an id no window has.
    /// - When the app saves window geometry (a `SettingsBundle` with
    ///   `with_window_state(true)`), the window's current geometry is saved
    ///   under `new_id`, replacing any row already there, the row under the
    ///   old id is forgotten, and every later move or resize is saved under
    ///   `new_id`. A window opened with `new_id` after a restart comes back
    ///   where this one was left.
    /// - The exception is an old id another open window still has, which
    ///   happens when two windows were opened with one id (nothing refuses
    ///   that at open). Then [`find_window`](Self::find_window) finds that
    ///   other window under the old id, and the row under the old id stays:
    ///   it is that window's row, and it goes on saving there.
    ///
    /// A window opened without an id gets one this way, and from then on is
    /// found by it and, when the app saves window geometry, saved under it.
    ///
    /// Renaming a window to the id it already has changes nothing and is
    /// `Ok`. It refuses, changing nothing, with
    /// [`WindowStringIdError::HeldByAnotherWindow`](crate::window::WindowStringIdError::HeldByAnotherWindow)
    /// when another open window has `new_id`, with
    /// [`NoSuchWindow`](crate::window::WindowStringIdError::NoSuchWindow)
    /// when `window` is not open, and with
    /// [`Unsupported`](crate::window::WindowStringIdError::Unsupported)
    /// outside an application (a standalone tree).
    ///
    /// To rename the window a handler runs in, pass its own id:
    ///
    /// ```ignore
    /// if let Some(me) = ctx.window().map(|w| w.id()) {
    ///     ctx.set_window_string_id(me, window_id_for(&new_path))?;
    /// }
    /// ```
    pub fn set_window_string_id(
        &mut self,
        window: crate::window::TeksiloWindowId,
        new_id: impl Into<String>,
    ) -> Result<(), crate::window::WindowStringIdError> {
        match self.window_ops.as_deref_mut() {
            Some(ops) => ops.set_window_string_id(window, new_id.into()),
            None => Err(crate::window::WindowStringIdError::Unsupported),
        }
    }

    /// Read the [`WindowState`](crate::window::WindowState) for a
    /// specific window.
    pub fn window_state(
        &self,
        id: crate::window::TeksiloWindowId,
    ) -> Option<crate::window::WindowState> {
        self.window_ops.as_deref()?.window_state(id)
    }

    /// Snapshot of every live window's state.
    pub fn windows(&self) -> Vec<crate::window::WindowState> {
        self.window_ops
            .as_deref()
            .map(|o| o.windows())
            .unwrap_or_default()
    }

    /// Ask the application to quit, the way a Quit menu item does: the
    /// guarded quit, as [`close_window`](Self::close_window) is the guarded
    /// close.
    ///
    /// The application's quit guard (`TeksiloAppBuilder::on_quit_requested`)
    /// is asked first, then every open window in turn, as if the user closed
    /// it: its close guard
    /// ([`WindowConfig::on_close_requested`](crate::window::WindowConfig::on_close_requested),
    /// [`can_close`](crate::window::WindowConfig::can_close)) runs, and a
    /// window that agrees closes. Modal windows are asked before the windows
    /// they block, then the rest from the most recently used. The
    /// application quits once no window is left, whatever its quit policy
    /// (`teksilo_app::QuitPolicy`).
    ///
    /// A guard that vetoes abandons the quit at once. A guard that defers
    /// ([`CloseResponse::Defer`](crate::window::CloseResponse::Defer)) holds
    /// the quit at its window, brought to the front, until its
    /// [`CloseDecision`](crate::window::CloseDecision) is answered: `proceed`
    /// closes the window and the quit goes on, `cancel` abandons the quit.
    /// A window whose own close is already waiting on such an answer is not
    /// asked again; the quit waits on that answer. [`cancel_quit`](Self::cancel_quit)
    /// abandons it from anywhere.
    ///
    /// Requesting a quit while one is under way changes nothing; use
    /// [`quit_forced`](Self::quit_forced) to stop asking.
    pub fn quit(&mut self) {
        match self.window_ops.as_deref_mut() {
            Some(ops) => ops.quit(),
            None => Self::warn_without_ops("quit"),
        }
    }

    /// Quit the application without asking any close guard: every window
    /// closes, and the application quits. The forced quit, as
    /// [`close_window_forced`](Self::close_window_forced) is the forced
    /// close. Also turns a [`quit`](Self::quit) under way into this one,
    /// which is what a guard's "Quit anyway" answer calls.
    pub fn quit_forced(&mut self) {
        match self.window_ops.as_deref_mut() {
            Some(ops) => ops.quit_forced(),
            None => Self::warn_without_ops("quit_forced"),
        }
    }

    /// Whether a quit is under way, requested and neither finished nor
    /// abandoned. A close guard reads it to word its question for the whole
    /// application ("Quit anyway?") rather than for its window.
    pub fn quit_in_progress(&self) -> bool {
        self.window_ops
            .as_deref()
            .is_some_and(|ops| ops.quit_in_progress())
    }

    /// The source of the quit under way, `None` when no quit is under way
    /// (or in a context with no application behind it). A window the user
    /// closes by its own button while a quit is under way reads the quit's
    /// source too.
    ///
    /// A close guard, or the guard of
    /// [`on_quit_requested`](https://docs.rs/teksilo/latest/teksilo/struct.TeksiloAppBuilder.html#method.on_quit_requested),
    /// reads it to decide whether to ask. When the session is ending
    /// ([`SessionEnd`](crate::window::QuitSource::SessionEnd)) or the
    /// process was told to terminate
    /// ([`Signal`](crate::window::QuitSource::Signal)) nobody is there to
    /// answer a "Save changes?" dialog, so the guard can save directly and
    /// return [`Close`](crate::window::CloseResponse::Close), as AppKit and
    /// Qt applications do.
    ///
    /// ```ignore
    /// .on_close_requested(move |ctx| {
    ///     if !dirty.get() {
    ///         return CloseResponse::Close;
    ///     }
    ///     if matches!(ctx.quit_source(), Some(QuitSource::SessionEnd | QuitSource::Signal)) {
    ///         save();
    ///         return CloseResponse::Close;
    ///     }
    ///     // ... ask the user, and defer
    /// })
    /// ```
    pub fn quit_source(&self) -> Option<crate::window::QuitSource> {
        self.window_ops.as_deref().and_then(|ops| ops.quit_source())
    }

    /// Abandon the quit under way, if it is a guarded one
    /// ([`quit`](Self::quit), the App menu's Quit, the macOS Dock's Quit or
    /// a logout). A quit no guard may refuse goes on: a forced one
    /// ([`quit_forced`](Self::quit_forced)) and one for a source that leaves
    /// no time to ask (a termination signal, a Windows session ending now),
    /// so a guard, or a dialog's Cancel arm run as its window closes, cannot
    /// stop it half done. A close guard's own dialog answers through its
    /// [`CloseDecision`](crate::window::CloseDecision) instead.
    pub fn cancel_quit(&mut self) {
        if let Some(ops) = self.window_ops.as_deref_mut() {
            ops.cancel_quit();
        }
    }

    /// A quit asked of a context with no application behind it goes
    /// nowhere; say so in a debug build rather than lose it silently.
    fn warn_without_ops(what: &str) {
        #[cfg(debug_assertions)]
        eprintln!(
            "teksilo-core: EventContext::{what} called outside a dispatch with \
             window operations; ignored"
        );
        #[cfg(not(debug_assertions))]
        let _ = what;
    }

    /// Raise a window to the front and give it keyboard focus, restoring it
    /// first if it is minimised.
    pub fn focus_window(&mut self, id: crate::window::TeksiloWindowId) {
        self.warn_if_context_change_in_focus_dispatch("focus_window");
        if let Some(ops) = self.window_ops.as_deref_mut() {
            ops.focus_window(id);
        }
    }

    /// Request an xdg-activation token for `id` (see
    /// [`WindowOps::request_activation_token`](crate::window::WindowOps::request_activation_token)).
    /// `cb` fires once with the token string, or `None` where the platform can't
    /// provide one — used to hand a token to a child process ("open in new
    /// window") or an IPC peer that will raise itself on Wayland.
    pub fn request_activation_token(
        &mut self,
        id: crate::window::TeksiloWindowId,
        cb: Box<dyn FnOnce(Option<String>)>,
    ) {
        if let Some(ops) = self.window_ops.as_deref_mut() {
            ops.request_activation_token(id, cb);
        } else {
            cb(None);
        }
    }

    /// Request an activation token for the **current** window (see
    /// [`WindowOps::request_activation_token_self`](crate::window::WindowOps::request_activation_token_self)).
    /// Use this from a widget handler to mint a token from *this* focused window
    /// to hand to another window or process — it works mid-dispatch, unlike the
    /// id-based variant.
    pub fn request_activation_token_self(&mut self, cb: Box<dyn FnOnce(Option<String>)>) {
        if let Some(ops) = self.window_ops.as_deref_mut() {
            ops.request_activation_token_self(cb);
        } else {
            cb(None);
        }
    }

    /// Close a specific window by id, unconditionally: its close guard is
    /// not asked, as for [`close_window_forced`](Self::close_window_forced).
    pub fn close_window_by_id(&mut self, id: crate::window::TeksiloWindowId) {
        if let Some(ops) = self.window_ops.as_deref_mut() {
            ops.close_window_by_id(id);
        }
    }

    /// Report the focused text widget's caret rectangle (window-logical
    /// pixels) so the platform can position the OS IME candidate window at
    /// the insertion point. Text-editing widgets call this whenever the
    /// caret moves. No-op outside a dispatch / on a standalone tree.
    pub fn set_ime_cursor_area(&mut self, area: teksilo_canvas::Rect) {
        if let Some(ops) = self.window_ops.as_deref_mut() {
            ops.set_ime_cursor_area(area);
        }
    }

    /// Tell the platform's input method that the focused field's composition
    /// is over (a click elsewhere, a focus change), and get the text the input
    /// method committed for it, which the field keeps in place of what the
    /// composition showed; `None` keeps what it showed. Call it while the
    /// field still holds the composition, and keep the text right after: see
    /// [`WindowOps::finish_ime_composition`](crate::window::WindowOps::finish_ime_composition).
    /// `None` outside a dispatch / on a standalone tree.
    pub fn finish_ime_composition(&mut self) -> Option<String> {
        self.window_ops.as_deref_mut()?.finish_ime_composition()
    }

    /// Resolve the platform parent handle of the window currently
    /// dispatching the event. Used by native-dialog integrations
    /// (`teksilo_platform::file_dialog`) to parent OS dialogs to the
    /// originating Teksilo window.
    ///
    /// Returns `None` when called from a standalone `WidgetTree` (no
    /// app-level `WindowOps` sink), or when the platform refuses to
    /// surface a handle (rare; mostly during teardown).
    pub fn parent_window_handle(&self) -> Option<crate::raw_handle::ParentHandle> {
        self.window_ops.as_deref()?.current_parent_handle()
    }

    /// Request a cursor icon change.
    ///
    /// This is an **override**: it outranks the cursor the hovered node
    /// declared with [`WidgetBuilder::cursor`], and it outlives the dispatch
    /// that set it. The tree's cursor moves only when something writes to it,
    /// and the node-declared cursor is written on `PointerEnter` /
    /// `PointerLeave` alone — so a handler that sets a cursor while the
    /// pointer is inside a node owns the cursor until the pointer leaves that
    /// node, or until the handler gives it back with
    /// [`release_cursor`](Self::release_cursor).
    ///
    /// [`WidgetBuilder::cursor`]: crate::widget_builder::WidgetBuilder::cursor
    pub fn set_cursor(&mut self, cursor: CursorIcon) {
        self.cursor_request = Some(CursorRequest::Set(cursor));
    }

    /// Withdraw this handler's cursor override, so the cursor the hovered
    /// node declared applies again.
    ///
    /// The cursor counterpart of returning [`EventResponse::Ignored`]: it says
    /// "I have nothing to say about the cursor", which is *not* the same as
    /// saying [`CursorIcon::Default`] and not the same as staying silent.
    ///
    /// Silence is only safe for a handler that has never spoken. A handler
    /// which re-decides the cursor on every move — a scene arbitrating a
    /// lightweight item's cursor against the card underneath it, a chart's
    /// overlay marks, a terminal's link layer — reaches points where it has no
    /// answer while the pointer is still inside the same node. No hover
    /// transition fires there, so nothing re-applies the node's declared
    /// cursor, and going quiet leaves the handler's *last* word standing. This
    /// is how it takes that word back.
    ///
    /// Restores exactly what the `PointerEnter` walk resolved for the current
    /// hover chain (or [`CursorIcon::Default`] if that chain declared none),
    /// so it can never disagree with the declared-cursor mechanism it defers
    /// to. Calling it when nothing was overridden is a no-op.
    ///
    /// [`EventResponse::Ignored`]: crate::event::EventResponse::Ignored
    pub fn release_cursor(&mut self) {
        self.cursor_request = Some(CursorRequest::Release);
    }

    /// Set a widget subtree as dormant (preserves state, releases rendering).
    pub fn set_dormant(&mut self, id: WidgetId) {
        self.tree_mutations.push(TreeMutation::SetDormant(id));
    }

    /// Activate a dormant widget subtree.
    pub fn activate(&mut self, id: WidgetId) {
        self.tree_mutations.push(TreeMutation::Activate(id));
    }

    /// Destroy a widget subtree (removes from arena entirely, state is gone).
    pub fn destroy(&mut self, id: WidgetId) {
        self.tree_mutations.push(TreeMutation::Destroy(id));
    }

    /// Imperatively mutate a mounted widget by id, downcasting to the
    /// concrete type `W`.
    ///
    /// The mutation is **deferred**: the closure runs after the handler
    /// returns, inside `apply_tree_mutations`, where the framework holds
    /// `&mut` arena access (a handler cannot re-borrow the arena to reach
    /// another node, so this is the only safe channel — the same model as
    /// [`destroy`](Self::destroy)). After the closure runs, the target is
    /// dirty-marked at `dirty` so the mutation takes visual effect.
    ///
    /// The target widget must override `Widget::as_any_mut` to return
    /// `Some(self)`. If the id is gone or is not a `W`, the closure is a
    /// no-op in release and a `debug_assert` failure in debug — it never
    /// silently mutates the wrong widget.
    ///
    /// Use it for per-view state a handler can't otherwise reach — e.g.
    /// `SceneView::ensure_visible(...)` (camera) after the view is mounted:
    /// ```ignore
    /// ctx.with_widget_mut::<SceneView>(view_id, BindingLevel::Relayout, |v| {
    ///     v.ensure_visible(card_rect, 40.0);
    /// });
    /// ```
    /// For scene *content*, prefer the shared `SceneModel` handle (`view.model()`)
    /// — its mutators are `&self`, so a handler holding a clone can drive the
    /// scene directly and every attached view reconciles, no `with_widget_mut`
    /// needed.
    pub fn with_widget_mut<W: 'static>(
        &mut self,
        id: WidgetId,
        dirty: crate::binding::BindingLevel,
        f: impl FnOnce(&mut W) + 'static,
    ) {
        self.tree_mutations.push(TreeMutation::WithWidgetMut {
            id,
            dirty,
            apply: Box::new(move |any| match any.downcast_mut::<W>() {
                Some(w) => f(w),
                None => debug_assert!(
                    false,
                    "with_widget_mut: widget {id:?} is not the requested type (or does not \
                     override Widget::as_any_mut)"
                ),
            }),
        });
    }

    /// Re-run one widget's `build()` **during this handler's drain**, before
    /// overlays are shown and before focus requests are applied — rather than
    /// dirty-marking it for the next layout pass, which is what every other
    /// rebuild trigger does.
    ///
    /// It exists for one shape:
    /// [`DeferredSubtree`](crate::deferred_subtree::DeferredSubtree) content
    /// that a handler is *about to depend on*. Opening a popover activates its
    /// content, shows an overlay anchored to it, and moves focus into it — all
    /// three inside the same drain (see `collect_from_ctx`). A deferred panel
    /// marked for rebuild would not exist yet at any of those points: the
    /// overlay would be measured against an empty node and
    /// `first_focusable_descendant` would find nothing to focus, so the popover
    /// would open in the wrong place and swallow the keyboard. Materializing
    /// here closes that window, and makes deferred content behave exactly like
    /// the eagerly-built content it replaces.
    ///
    /// Cheap to call redundantly: a `DeferredSubtree` that is already
    /// materialized returns its existing child, so a second open costs one
    /// `build()` of the host and nothing below it.
    ///
    /// Not a general "rebuild this widget now" door — reach for
    /// [`with_widget_mut`](Self::with_widget_mut) or a `Rebuild` binding for
    /// ordinary reactive updates, which are correctly served by the next
    /// layout pass.
    /// `Space` on a data view's focused row: activate the row's published
    /// keyboard toggle — the checkbox `StandardListItem` embeds, most often —
    /// or run `fallback` when the row publishes none.
    ///
    /// A row's controls are out of the Tab order, so this is the only keyboard
    /// route to them; `fallback` is what `Space` means on a row without one,
    /// which for the data views is "toggle the selection".
    pub fn row_space_activate(
        &mut self,
        row: WidgetId,
        fallback: std::rc::Rc<dyn Fn(&mut EventContext)>,
    ) {
        self.tree_mutations
            .push(TreeMutation::RowSpaceActivate { row, fallback });
    }

    pub fn materialize_now(&mut self, id: WidgetId) {
        self.tree_mutations.push(TreeMutation::MaterializeNow(id));
    }

    /// Request that the AccessKit tree be re-walked after this handler
    /// returns. Use after a mutation that changes the accessibility tree
    /// **shape** in a way the framework doesn't already detect (relayout
    /// alone no longer re-walks AT; only events that change the AT tree
    /// — focus, overlays, locale/shortcut rebinds — set the dirty flag).
    /// The companion `BuildContext::request_accessibility_update` covers
    /// the build-time path.
    pub fn request_accessibility_update(&mut self) {
        self.request_a11y_update = true;
    }

    /// Ask the platform to raise its on-screen keyboard.
    ///
    /// For the case the desktop convention has no answer for: a *finger*
    /// landing in a text field, where there is no physical keyboard and no
    /// focus change the accessibility layer would notice on its own.
    ///
    /// The request is honoured **only where it can do no harm**. Where the
    /// platform's keyboard follows the framework's IME-allowance reconcile
    /// ([`SoftKeyboardSupport::ViaAccessibility`](crate::window::SoftKeyboardSupport::ViaAccessibility)),
    /// the request resolves to nothing — always, not merely while a composition
    /// happens to be live. That reconcile *is* the request, and the only thing
    /// an explicit ask could add is a re-assertion of IME allowance, which is
    /// what cancels a composition mid-word. Nothing on this path calls
    /// `set_ime_allowed`, and that is what makes placing a caret with a finger
    /// mid-composition safe. Where the framework has no keyboard request to
    /// send at all the request is dropped; ask
    /// [`soft_keyboard_support`](Self::soft_keyboard_support) first if the
    /// widget needs to offer a fallback.
    pub fn request_soft_keyboard(&mut self) {
        self.soft_keyboard_request = Some(true);
    }

    /// Ask the platform to dismiss its on-screen keyboard.
    ///
    /// Only a platform reporting
    /// [`SoftKeyboardSupport::Explicit`](crate::window::SoftKeyboardSupport::Explicit)
    /// can honour this; elsewhere there is no dismiss request to send, and a
    /// keyboard that rose on the IME enable goes away on the matching disable
    /// when focus leaves the text surface.
    pub fn dismiss_soft_keyboard(&mut self) {
        self.soft_keyboard_request = Some(false);
    }

    /// What the host platform can do about an on-screen keyboard.
    ///
    /// [`SoftKeyboardSupport::None`](crate::window::SoftKeyboardSupport::None)
    /// on a standalone tree and on every platform the framework has no keyboard
    /// request to send on — which, on the desktop, is most of them.
    pub fn soft_keyboard_support(&self) -> crate::window::SoftKeyboardSupport {
        self.window_ops
            .as_deref()
            .map(|ops| ops.soft_keyboard_support())
            .unwrap_or_default()
    }

    /// Speak `message` to the screen reader, politely.
    ///
    /// For anything the user needs told that is not the name of a widget: a
    /// completed action, a new count, the result of an undo, a row that moved.
    /// Sighted users read those off the screen; a screen-reader user is told
    /// only what the framework says out loud.
    ///
    /// ```ignore
    /// ctx.announce(tr!(event_added(title = title.clone())));
    /// ```
    ///
    /// Takes `impl Into<String>`, so `tr!(…)` works directly.
    /// `LocalizedString` is deliberately not the parameter type: an
    /// announcement is an event, not a label, and
    /// re-resolving it on a later language switch would re-speak it. See
    /// [`crate::announcer`].
    ///
    /// **Do not pair this with a toast on the same path.** `Toast` is already a
    /// correct live region, so doing both says everything twice.
    pub fn announce(&mut self, message: impl Into<String>) {
        self.announce_with(message, crate::announcer::Politeness::Polite);
    }

    /// Speak `message` to the screen reader at the given urgency.
    ///
    /// [`Politeness::Assertive`](crate::announcer::Politeness::Assertive)
    /// interrupts whatever is being spoken. Reserve it for something the user
    /// must not miss and cannot recover by re-reading the screen — a failure, a
    /// refusal, a destructive result. Everything else is
    /// [`Polite`](crate::announcer::Politeness::Polite), which is what
    /// [`announce`](Self::announce) uses.
    pub fn announce_with(
        &mut self,
        message: impl Into<String>,
        politeness: crate::announcer::Politeness,
    ) {
        self.announcements.push((message.into(), politeness));
    }

    /// Show an overlay (tooltip, menu, popover).
    pub fn show_overlay(&mut self, request: crate::overlay::OverlayRequest) {
        self.overlay_requests.push(request);
    }

    /// Show an overlay in an explicit z-band.
    ///
    /// [`show_overlay`](Self::show_overlay) is this with
    /// [`Standard`](crate::overlay::OverlayBand::Standard). The other band is
    /// for the touch text affordances, which must render above the editor's
    /// `clips_children` ancestor, below every menu, and outside the
    /// outside-press dismissal that every caret-moving tap would otherwise
    /// trigger. Their lifetime is the controller's — see
    /// [`TouchSelection::dismiss`](crate::text_touch::TouchSelection::dismiss).
    ///
    /// Showing content that is already up is a no-op, so a host may call this
    /// on every raise without tracking whether it has.
    pub fn show_overlay_in_band(
        &mut self,
        request: crate::overlay::OverlayRequest,
        band: crate::overlay::OverlayBand,
    ) {
        self.overlay_band_requests.push((request, band));
    }

    /// Re-place the currently-shown overlay whose content root is `content_id`.
    ///
    /// Content-keyed for the same reason
    /// [`dismiss_overlay_by_content`](Self::dismiss_overlay_by_content) is:
    /// [`show_overlay`](Self::show_overlay) returns nothing, so a handler
    /// cannot learn the [`OverlayId`](crate::overlay::OverlayId) it created. A
    /// no-op when no overlay is showing that content.
    pub fn update_overlay_placement_by_content(
        &mut self,
        content_id: crate::widget_id::WidgetId,
        placement: crate::overlay::OverlayPlacement,
    ) {
        self.overlay_placement_updates.push((content_id, placement));
    }

    /// Keep the currently-shown overlay whose content root is `content_id`
    /// placed by `placement`, re-run on every layout pass for as long as that
    /// overlay is up.
    ///
    /// `placement` receives the anchor's bounds, in window coordinates, as the
    /// pass placing the overlay laid the anchor out, and the layout direction.
    /// It is for an overlay that hangs off a *part* of its anchor that no
    /// [`OverlayPlacement`](crate::overlay::OverlayPlacement) names — a
    /// slider's thumb — and so is shown with a rectangle the handler computed:
    /// [`update_overlay_placement_by_content`](Self::update_overlay_placement_by_content)
    /// moves such an overlay only when a handler runs, and a scroll, a resize
    /// or a reflow moves the anchor with no handler running at all.
    ///
    /// Applied after the shows of the same dispatch, like a placement update.
    /// A no-op when no overlay is showing that content; a later call replaces
    /// the function.
    pub fn track_overlay_placement_by_content(
        &mut self,
        content_id: crate::widget_id::WidgetId,
        placement: impl Fn(
            teksilo_canvas::Rect,
            crate::environment::LayoutDirection,
        ) -> crate::overlay::OverlayPlacement
        + 'static,
    ) {
        self.overlay_placement_sources
            .push((content_id, std::rc::Rc::new(placement)));
    }

    /// Show an overlay whose reveal/dismiss is animated by a
    /// caller-owned progress signal.
    ///
    /// `progress` must be an animated `Signal<f32>` (created with
    /// [`Signal::new_animated`](crate::signal::Signal::new_animated) or
    /// [`BuildContext::animated_signal`](crate::build_context::BuildContext::animated_signal)).
    /// The framework shows the overlay, tweens `progress` 0 → 1 over
    /// `duration`, and on any dismiss path tweens it 1 → 0 while
    /// **deferring** the overlay's removal (and its content's dormancy)
    /// until the roll-back completes — the same window the fade path
    /// uses, but with no opacity applied. The caller binds `progress`
    /// to whatever paints the reveal (e.g. an
    /// [`Unroll`](https://docs.rs/teksilo) width), and is responsible for
    /// resetting it to `0.0` before the show if a prior reveal left it
    /// at `1.0`.
    ///
    /// Under `prefers-reduced-motion`, skip this and use
    /// [`show_overlay`](Self::show_overlay) with the progress pinned at
    /// `1.0` so there is no tween and dismissal is immediate.
    pub fn show_overlay_with_reveal(
        &mut self,
        request: crate::overlay::OverlayRequest,
        progress: crate::signal::Signal<f32>,
        duration: std::time::Duration,
    ) {
        self.reveal_overlay_requests
            .push((request, progress, duration));
    }

    /// Show an overlay that dismisses automatically after `duration`.
    pub fn show_overlay_for(
        &mut self,
        request: crate::overlay::OverlayRequest,
        duration: std::time::Duration,
    ) {
        self.timed_overlay_requests.push((request, duration));
    }

    /// Dismiss an overlay by ID.
    pub fn dismiss_overlay(&mut self, id: crate::overlay::OverlayId) {
        self.overlay_dismissals.push(id);
    }

    /// Dismiss the currently-shown overlay whose content root is
    /// `content_id`, if one is active. No-op when no overlay is showing
    /// that content. Use this to dismiss an overlay you can only name by
    /// its content widget — the symmetric companion to
    /// [`cancel_delayed_overlay`](Self::cancel_delayed_overlay), which
    /// cancels a *pending* delayed show for the same content. Together
    /// they let a caller fully retract a reusable tooltip surface
    /// (shown or pending) without tracking the `OverlayId`.
    pub fn dismiss_overlay_by_content(&mut self, content_id: crate::widget_id::WidgetId) {
        self.overlay_content_dismissals.push(content_id);
    }

    /// Queue a request to pause an overlay's `auto_dismiss_after`
    /// timer. Drained by the framework after this handler returns —
    /// equivalent to calling
    /// [`OverlayManager::pause_auto_dismiss`](crate::overlay::OverlayManager::pause_auto_dismiss)
    /// at the next safe point. Idempotent.
    ///
    /// Used by `ToastHost` for hover-pause: on pointer-enter the
    /// host queues `pause_overlay_auto_dismiss(id)` for every live
    /// toast; on pointer-leave it queues `resume_overlay_auto_dismiss`.
    pub fn pause_overlay_auto_dismiss(&mut self, id: crate::overlay::OverlayId) {
        self.overlay_pause_requests.push((id, true));
    }

    /// Queue a request to resume an overlay's `auto_dismiss_after`
    /// timer paused via
    /// [`pause_overlay_auto_dismiss`](Self::pause_overlay_auto_dismiss).
    /// Idempotent on un-paused overlays.
    pub fn resume_overlay_auto_dismiss(&mut self, id: crate::overlay::OverlayId) {
        self.overlay_pause_requests.push((id, false));
    }

    /// Dismiss all active overlays (e.g., after a menu item is activated).
    pub fn dismiss_all_overlays(&mut self) {
        self.dismiss_scope = Some(DismissScope::All);
    }

    /// Dismiss the source widget's containing overlay and any ancestor
    /// overlays in the chain that are menu-like (anything that isn't a
    /// `Role::Tooltip`, `Role::Dialog`, or `Role::AlertDialog`),
    /// preserving an outer composite tooltip or modal hosting the
    /// popover. Use for menu / dropdown item activation that wants to
    /// close the menu cascade without disturbing the host surface.
    pub fn dismiss_self_overlay_chain(&mut self) {
        self.dismiss_scope = Some(DismissScope::SelfChain);
    }

    /// Dismiss every overlay whose content is *not* a host surface
    /// (`Role::Tooltip`, `Role::Dialog`, `Role::AlertDialog`),
    /// preserving an outer composite tooltip or modal hosting the
    /// trigger. Use for popover triggers and pre-show cleanup that
    /// want to close stale popovers / menus without taking a hosting
    /// surface with them.
    pub fn dismiss_all_except_hosts(&mut self) {
        self.dismiss_scope = Some(DismissScope::AllExceptHosts);
    }

    /// Dismiss the topmost overlay only (e.g., closing a submenu while
    /// keeping the parent menu open).
    pub fn dismiss_top_overlay(&mut self) {
        self.dismiss_scope = Some(DismissScope::Top);
    }

    /// Dismiss descendant overlays of the source widget's containing overlay.
    /// Useful for closing sibling submenu branches while keeping the current
    /// parent menu open.
    pub fn dismiss_child_overlays(&mut self) {
        self.dismiss_descendant_overlays.push(None);
    }

    /// Dismiss descendant overlays of the source widget's containing overlay,
    /// preserving the subtree rooted at `content_id` if it is already open.
    pub fn dismiss_child_overlays_except(&mut self, content_id: crate::widget_id::WidgetId) {
        self.dismiss_descendant_overlays.push(Some(content_id));
    }

    /// Request an idle callback to be run during the next idle period.
    /// Use this for incremental work that takes 5-50ms — too short for a
    /// background thread, too long for a single frame.
    pub fn request_idle_callback(
        &mut self,
        callback: impl FnOnce(crate::idle::IdleDeadline) + 'static,
    ) {
        self.idle_callbacks.push(Box::new(callback));
    }

    /// Request framework-owned modal presentation.
    ///
    /// The widget tree records the request together with the originating
    /// widget, and the application layer can later resolve `Auto` into a
    /// concrete presentation backend.
    pub fn present_modal(&mut self, request: crate::modal::ModalRequest) {
        self.modal_requests.push(request);
    }

    /// Synchronously open a modal as a native window — the single
    /// unified path for native-window modals. Callers that don't
    /// care whether the modal lands in-tree or in a native window
    /// use [`present_modal`](Self::present_modal), which routes
    /// `ModalPresentation::Auto` through the framework's picker.
    ///
    /// Returns the new window's id, or `None` when called outside a
    /// dispatch context (standalone trees). The window's parent is
    /// the current window; focus target and title / size from the
    /// request are honored.
    ///
    /// Only `ModalContent::Deferred` is supported here — an
    /// `ExistingWidget` id wouldn't make sense in a fresh tree.
    pub fn open_modal(
        &mut self,
        request: crate::modal::ModalRequest,
    ) -> Option<crate::window::TeksiloWindowId> {
        let parent = self.current_window.as_ref()?.id();
        let crate::modal::ModalContent::Deferred(builder) = request.content else {
            return None;
        };
        let mut config = crate::window::WindowConfig::new().modal(crate::window::ModalConfig {
            parent,
            focus_target: request.focus_target,
        });
        if let Some(title) = request.title {
            config = config.title(title);
        }
        if let Some((w, h)) = request.size {
            config = config.size(w, h);
        }
        let config = config.root(move |tree, _state| builder(tree));
        Some(self.open_window(config))
    }

    /// Dismiss the current framework-owned modal presentation.
    ///
    /// Which one closes depends on where this context comes from:
    ///
    /// - From a widget inside an in-tree modal (a `Centered` or `TopCenter`
    ///   overlay: a dialog, a message box, the command palette, any
    ///   [`ModalRequest`](crate::modal::ModalRequest) presented in the
    ///   window), that modal closes.
    /// - From a context outside any modal (an async completion, a
    ///   [`run_after_mount`](crate::BuildContext::run_after_mount) action, a
    ///   widget on the page), the topmost in-tree modal of this window
    ///   closes, when one is open.
    /// - Otherwise the window itself is asked to close when it is a native
    ///   modal window; in any other window nothing closes (a debug build
    ///   says so on stderr).
    ///
    /// An in-tree modal closes the same way on every route: its dismiss
    /// callback runs with [`DismissReason::Programmatic`](crate::overlay::DismissReason::Programmatic)
    /// and focus goes back to where it was taken from. To close one dialog
    /// whatever else is open, close it by identity with
    /// [`dismiss_overlay_by_content`](Self::dismiss_overlay_by_content).
    ///
    /// For a modal presented in the window, an intent this handler sends is
    /// dispatched once the modal has closed, so the modal's own actions no
    /// longer take it: [`send_intent`](Self::send_intent) walks on from the
    /// widget the modal was attached to, as it would from the open modal once
    /// nothing in it had taken it, and
    /// [`send_intent_from_focus`](Self::send_intent_from_focus) starts at the
    /// focus the modal gave back.
    pub fn dismiss_modal(&mut self) {
        self.dismiss_modal = true;
    }

    /// Show an overlay after a delay. The widget tree checks pending delayed
    /// overlays during `layout()` and shows them once the delay elapses.
    /// Use this for submenu hover-open delays.
    ///
    /// The content widget should already be added to the tree (typically
    /// dormant). It will be activated automatically when the delay elapses.
    pub fn show_overlay_after(
        &mut self,
        request: crate::overlay::OverlayRequest,
        delay: std::time::Duration,
    ) {
        self.delayed_overlay_requests
            .push((request, delay, None, false));
    }

    /// Show an overlay after a delay and move focus when it opens.
    ///
    /// `focus_target` is focused as
    /// [`WidgetTree::focus`](crate::widget_tree::WidgetTree::focus) focuses a
    /// node: one that cannot take focus hands it to its first Tab stop. A
    /// `focus_target` that is not a live, active node when the overlay opens
    /// moves nothing, which is what the null id (`WidgetId::default()`) asks
    /// for.
    pub fn show_overlay_after_with_focus(
        &mut self,
        request: crate::overlay::OverlayRequest,
        delay: std::time::Duration,
        focus_target: crate::widget_id::WidgetId,
    ) {
        self.delayed_overlay_requests
            .push((request, delay, Some(focus_target), false));
    }

    /// Show an overlay after a delay, move focus when it opens, and
    /// dismiss the anchor's sibling overlays **at that moment** rather
    /// than when the request was made.
    ///
    /// This is the hover-switch between two submenu triggers in the same
    /// menu. Dismissing eagerly at hover-enter closes the submenu the
    /// user is still walking toward as soon as the pointer crosses a
    /// neighbouring trigger; deferring the dismissal to the moment the
    /// new submenu actually opens means a pointer merely passing through
    /// costs nothing, and one that settles gets the swap on the same
    /// frame — no window with two submenus on screen.
    ///
    /// `focus_target` follows the rule of
    /// [`show_overlay_after_with_focus`](Self::show_overlay_after_with_focus):
    /// a node that cannot take focus hands it to its first Tab stop, and one
    /// that is not a live, active node when the overlay opens (the null id,
    /// `WidgetId::default()`) moves nothing. A submenu opened by hover passes
    /// the null id, so the keyboard stays in the menu the pointer is in.
    pub fn show_overlay_after_replacing_siblings(
        &mut self,
        request: crate::overlay::OverlayRequest,
        delay: std::time::Duration,
        focus_target: crate::widget_id::WidgetId,
    ) {
        self.delayed_overlay_requests
            .push((request, delay, Some(focus_target), true));
    }

    /// Request a repaint on a specific widget. Use this when an event handler
    /// on one widget changes state that affects a different widget's appearance
    /// (e.g., keyboard navigation highlighting items in an overlay).
    pub fn request_repaint(&mut self, id: crate::widget_id::WidgetId) {
        self.repaint_requests.push(id);
    }

    /// Programmatically click a widget (synthetic PointerDown + PointerUp at
    /// its center). Use this for keyboard activation of a child widget, e.g.,
    /// Enter on a keyboard-focused menu item.
    pub fn synthetic_click(&mut self, id: crate::widget_id::WidgetId) {
        self.synthetic_clicks.push(id);
    }

    /// Transfer focus to a specific widget. Use this when opening overlay
    /// content (menus, dialogs) that should receive keyboard events.
    ///
    /// The request is applied when the handler returns. If `id` is
    /// **dormant** at that moment — a `Switcher` page or a `visible_when`
    /// branch the same handler has just asked to show — focus moves when the
    /// next layout pass has woken it, and the request is dropped if that pass
    /// leaves it hidden. A later focus move, or
    /// [`clear_focus`](Self::clear_focus), cancels a request still waiting.
    pub fn request_focus(&mut self, id: crate::widget_id::WidgetId) {
        self.focus_requests.push(id);
    }

    /// Drop keyboard focus once this handler returns, so that nothing is
    /// focused.
    ///
    /// A click on space that holds no focusable widget leaves focus where it
    /// was — the desktop convention (Qt, AppKit), and what keeps a caret alive
    /// while the user clicks a label or a toolbar's empty stretch. An app that
    /// wants the browser behaviour instead, where a click on empty space drops
    /// focus, puts this on its background:
    ///
    /// ```ignore
    /// background.on_tap(|_, ctx| ctx.clear_focus())
    /// ```
    ///
    /// It is a focus move to nothing, with everything a move carries:
    /// `FocusLost` on the node that had focus, `focus_within` signals turned
    /// `false`, the focus ring hidden, a non-modal overlay focus was in closed,
    /// the accessibility tree updated. It also cancels a focus request still
    /// waiting for a dormant target (see [`request_focus`](Self::request_focus)),
    /// and any `request_focus` / `request_focus_into` this handler queued
    /// before it; one queued after it still applies.
    ///
    /// The immediate form, for tests and code outside a handler, is
    /// [`WidgetTree::clear_focus`](crate::widget_tree::WidgetTree::clear_focus).
    pub fn clear_focus(&mut self) {
        self.focus_requests.clear();
        self.focus_into_requests.clear();
        self.clear_focus_requested = true;
    }

    /// Move focus **into** the content of `id`: focus its first focusable
    /// descendant in tab order. Unlike [`request_focus`](Self::request_focus),
    /// this does **not** fall back to focusing `id` itself when the subtree has
    /// no focusable descendant — it is a no-op in that case, so an empty region
    /// never traps focus on a non-interactive container.
    ///
    /// Use this for "dive into this region" gestures, e.g. pressing Enter on a
    /// focused tab header to move focus into the tab's content panel. A panel
    /// with focusable content lands on its first control; a panel that opted
    /// into focusability itself (no inner controls) lands on the panel; a bare
    /// panel with neither leaves focus where it was.
    ///
    /// A dormant `id` is handled as in [`request_focus`](Self::request_focus):
    /// the first focusable descendant is chosen once the next layout pass has
    /// woken it.
    pub fn request_focus_into(&mut self, id: crate::widget_id::WidgetId) {
        self.focus_into_requests.push(id);
    }

    /// Scroll the given rectangle into view inside every enclosing scroll
    /// container, walking outward from the widget whose handler is running.
    ///
    /// `rect` is in **absolute tree (window) coordinates** — the same space
    /// the arena stores widget bounds in. It is where the **last layout** put
    /// the target: built from arena bounds, or from a widget's own laid-out
    /// origin plus its own interior scroll. Not from an ancestor container's
    /// live offset, which a scroll since that layout may have moved. After the
    /// handler returns, the framework walks the current widget's ancestors and,
    /// for each `clips_children` scroll container whose viewport does not
    /// already fully contain `rect`, or that a scroll or a reveal has moved
    /// since the last layout, dispatches
    /// [`WidgetEvent::ScrollIntoView`](crate::event::WidgetEvent::ScrollIntoView)
    /// so the container adjusts its offset. Nested scroll areas each get a
    /// turn (outermost included), exactly like the focus-driven path.
    ///
    /// Unlike the automatic focus follow — which can only reveal a *focused
    /// widget's own bounds* — this lets a widget reveal an arbitrary interior
    /// rectangle it computed itself: a text caret, a virtualized list/table
    /// row (which is not a distinct focusable node), or a scrolled-off tab
    /// header. The widget remains responsible for scrolling its *own* interior
    /// viewport; `ensure_visible` handles the enclosing containers. It is a
    /// no-op when there is no scroll container above the widget, or when every
    /// container already shows the rect.
    ///
    /// See [`ensure_visible_with_margin`](Self::ensure_visible_with_margin) to
    /// keep breathing room around the target.
    pub fn ensure_visible(&mut self, rect: teksilo_canvas::Rect) {
        self.scroll_into_view_requests.push(ScrollRevealRequest {
            rect,
            margin: 0.0,
            align: crate::event::ScrollAlign::Minimal,
            motion: crate::event::ScrollMotion::Instant,
            from: None,
        });
    }

    /// [`ensure_visible`](Self::ensure_visible), for a rect that belongs to
    /// **another** widget.
    ///
    /// The framework walks `owner`'s ancestors rather than the handling widget's.
    /// That distinction is the whole of it, and getting it wrong fails silently:
    /// a find banner's Next button sits *beside* the scrolling page, not inside
    /// it, so a reveal walked from the button climbs out through the banner and
    /// never meets the scroll container the match is in. The match is selected,
    /// the counter moves, and the viewport does not follow.
    ///
    /// The same reasoning [`ensure_widget_visible`](Self::ensure_widget_visible)
    /// already records for the id-based form; this is its rect-based twin, for a
    /// target that is an interior span rather than a mounted child.
    ///
    /// `rect` is in absolute tree (window) coordinates.
    pub fn ensure_visible_from(
        &mut self,
        owner: crate::widget_id::WidgetId,
        rect: teksilo_canvas::Rect,
    ) {
        self.scroll_into_view_requests.push(ScrollRevealRequest {
            rect,
            margin: 0.0,
            align: crate::event::ScrollAlign::Minimal,
            motion: crate::event::ScrollMotion::Instant,
            from: Some(owner),
        });
    }

    /// Like [`ensure_visible`](Self::ensure_visible), but keeps `margin`
    /// logical pixels of breathing room around `rect` on every edge, so the
    /// target does not sit flush against the viewport boundary (the caret at
    /// the bottom line, the selected row at the fold). `rect` is in absolute
    /// tree (window) coordinates.
    pub fn ensure_visible_with_margin(&mut self, rect: teksilo_canvas::Rect, margin: f32) {
        self.scroll_into_view_requests.push(ScrollRevealRequest {
            rect,
            margin: margin.max(0.0),
            align: crate::event::ScrollAlign::Minimal,
            motion: crate::event::ScrollMotion::Instant,
            from: None,
        });
    }

    /// **Pin** `rect` at `fraction` of the way down the innermost enclosing
    /// scroll container — `0.0` flush with the top, `0.5` centred, `1.0` flush
    /// with the bottom — instead of merely revealing it.
    ///
    /// The difference from [`ensure_visible`](Self::ensure_visible) is that this
    /// scrolls **even when the target is already visible**. That is what makes
    /// it usable for typewriter scrolling: a caret that only moved the view once
    /// it fell off the edge would not be pinned to anything.
    ///
    /// Only the **innermost** scroll container aligns; any further ancestors
    /// out fall back to a minimal reveal, since an outer container's job is to
    /// bring the inner viewport on screen, not to align a rectangle it does not
    /// own. A clipping wrapper that does not scroll (a `MaxSize` capping the
    /// column, say) sits between them without taking the pin.
    ///
    /// `fraction` is clamped to `0.0..=1.0`. The container additionally clamps
    /// to its own scroll range, so a target near the start or end of the content
    /// lands as close to `fraction` as the range permits — see the scroll
    /// container's `scroll_past_end` for buying range past the content's end so
    /// the last line can still reach the pin.
    ///
    /// `rect` is in absolute tree (window) coordinates.
    pub fn ensure_visible_aligned(
        &mut self,
        rect: teksilo_canvas::Rect,
        fraction: f32,
        motion: crate::event::ScrollMotion,
    ) {
        self.scroll_into_view_requests.push(ScrollRevealRequest {
            rect,
            margin: 0.0,
            align: crate::event::ScrollAlign::Fraction(fraction.clamp(0.0, 1.0)),
            motion,
            from: None,
        });
    }

    /// [`ensure_visible_aligned`](Self::ensure_visible_aligned), for a rect that
    /// belongs to **another** widget — see [`ensure_visible_from`](Self::ensure_visible_from)
    /// for why the distinction exists and how it fails when it is missed.
    pub fn ensure_visible_aligned_from(
        &mut self,
        owner: crate::widget_id::WidgetId,
        rect: teksilo_canvas::Rect,
        fraction: f32,
        motion: crate::event::ScrollMotion,
    ) {
        self.scroll_into_view_requests.push(ScrollRevealRequest {
            rect,
            margin: 0.0,
            align: crate::event::ScrollAlign::Fraction(fraction.clamp(0.0, 1.0)),
            motion,
            from: Some(owner),
        });
    }

    /// Scroll a specific mounted widget into view inside every enclosing
    /// scroll container — the id-based companion to
    /// [`ensure_visible`](Self::ensure_visible).
    ///
    /// The framework resolves `id` to its current absolute bounds after the
    /// handler returns and walks *that widget's* ancestors (never `id`
    /// itself), dispatching
    /// [`WidgetEvent::ScrollIntoView`](crate::event::WidgetEvent::ScrollIntoView)
    /// to each `clips_children` container that doesn't already show it.
    ///
    /// Use this when the target you want revealed is a real, non-virtualized
    /// child whose bounds the arena already knows — a selected radio tile, a
    /// tab header — so you don't have to compute a rect. For a target that has
    /// no distinct node (a text caret) or that may not be realized (a
    /// virtualized list/table row), use [`ensure_visible`](Self::ensure_visible)
    /// with an analytic rect instead.
    ///
    /// **A target on a hidden page is revealed when the page wakes, not
    /// now.** If `id` sits in a parked `Switcher` page or a
    /// `visible_when(false)` branch, its bounds are stale, so the request is
    /// held until the end of the next layout pass, as
    /// [`request_focus`](Self::request_focus) is, and that pass runs right
    /// after the handler even if nothing else needs it: if the pass has made
    /// `id` active, it is revealed then, against the bounds the pass gave it;
    /// if `id` is still hidden, or gone, the request is dropped and never
    /// comes back. This is what lets one handler select a page and reveal a
    /// control on it. Several targets can wait at once; a later request for
    /// the same `id` replaces the earlier one.
    ///
    /// An active target is revealed as soon as the handler returns, against
    /// the bounds of the last layout pass, and so is a child that a
    /// [`culls_children`](crate::widget::Widget::culls_children) parent parked
    /// (a `SceneView` card far off screen): its parent keeps its position
    /// current, and the reveal is what moves the camera that wakes it. Either
    /// one waits instead when an earlier request is still held, so that the
    /// reveals land in the order they were asked. No-op if `id` is not in the
    /// tree (destroyed, or on a lazy `Switcher` page that was never selected
    /// and so never built).
    pub fn ensure_widget_visible(&mut self, id: crate::widget_id::WidgetId) {
        self.scroll_widget_into_view_requests.push((id, 0.0));
    }

    /// Like [`ensure_widget_visible`](Self::ensure_widget_visible), but keeps
    /// `margin` logical pixels of breathing room around the widget. A held
    /// request keeps its margin.
    pub fn ensure_widget_visible_with_margin(
        &mut self,
        id: crate::widget_id::WidgetId,
        margin: f32,
    ) {
        self.scroll_widget_into_view_requests
            .push((id, margin.max(0.0)));
    }

    /// Surface the tooltip of a keyboard-highlighted item immediately (no
    /// dwell), dismissing the previously-highlighted item's tooltip. Used by
    /// `MenuList` on arrow-key navigation so a menu item's rich/composite
    /// tooltip is reachable by keyboard — real focus stays on the menu panel,
    /// so this is keyed on the item id rather than on focus. Pass the item's
    /// own widget id; a tooltip-less item simply dismisses the previous one.
    pub fn show_highlight_tooltip(&mut self, id: crate::widget_id::WidgetId) {
        self.highlight_tooltip_requests.push(id);
    }

    /// Cancel a pending delayed overlay by its content widget ID.
    /// Call this when the hover ends before the delay elapses.
    pub fn cancel_delayed_overlay(&mut self, content_id: crate::widget_id::WidgetId) {
        self.cancel_delayed_overlays.push(content_id);
    }

    /// Arm the "safe triangle" of the open overlay rooted at
    /// `content_id`, with its apex at the current pointer position.
    ///
    /// Call this from the anchor's hover-leave handler: the pointer is
    /// then exactly at the point the diagonal toward the overlay
    /// starts. While the pointer sits inside the triangle spanned by
    /// that apex and the overlay's near edge, the overlay's
    /// pointer-leave grace is held off; leaving the triangle starts the
    /// grace and re-entering it cancels the grace again, so a wobble
    /// mid-diagonal costs nothing. Throughout — cone or no cone, until
    /// the pointer arrives or the framework's budget runs out —
    /// [`overlay_safe_region_armed`](Self::overlay_safe_region_armed)
    /// reports `true` so sibling widgets stand aside and let that one
    /// re-evaluated grace own the dismissal.
    ///
    /// No-ops when the overlay is not open (a submenu whose hover-open
    /// delay was cancelled before it ever showed) or when no pointer
    /// position is known.
    pub fn arm_overlay_safe_region(&mut self, content_id: crate::widget_id::WidgetId) {
        self.safe_region_arm_requests.push(content_id);
    }

    /// Choose, **from this press's `PointerDown` handler**, when this node's own
    /// drag may begin — overriding its declared
    /// [`DragActivation`](teksilo_tokens::DragActivation) for this press alone.
    ///
    /// `.drag_activation(..)` is a node property, decided at build time. That is
    /// the right grain when a node's `on_drag` means one thing. It is the wrong
    /// grain when one handler means several: a scene viewport's single `on_drag`
    /// is its marquee *and* its item grab *and* its magnet port drag, and which
    /// of the three a press is cannot be known until the press has been
    /// hit-tested. This is the per-press door — the press handler has already
    /// done that hit test, so it can say "this one landed on an item, arm it
    /// immediately" while leaving an empty-space press to defer to the pan.
    ///
    /// Stashed on the pointer's sequence, **not** written back onto the node, so
    /// it dies with the press that chose it. That matters here more than
    /// hygiene usually does: `on_pointer_event` previews root-first over every
    /// strict ancestor of the press target, so a node that answers from it also
    /// answers for presses an interactive descendant owns, and a node write
    /// would leave the declaration changed for the *next* press.
    ///
    /// Read by the enrolment walk, which runs immediately after the press
    /// dispatch. Called from anything but a press handler it is inert for the
    /// press in flight — there is no enrolment left to read it — and applies to
    /// nothing else.
    ///
    /// Last writer wins: answering twice on one press means the second answer.
    pub fn set_drag_activation(&mut self, activation: teksilo_tokens::DragActivation) {
        self.drag_activation_override = Some(activation);
    }

    /// Capture **the pointer this handler is serving**: its subsequent
    /// `PointerMove` and `PointerUp` are routed to this widget regardless of
    /// hit test, until the capture is released.
    ///
    /// Capture is per pointer. Two fingers pressing two widgets hold two
    /// independent captures, and each is released only by its own Up or
    /// Cancel — so a second contact lifting can no longer steal the first
    /// one's stream. A mouse call site is unaffected: there is one mouse, and
    /// this captures it.
    /// **Also an arbitration act.** Taking the pointer from an undecided
    /// [`PointerSequence`](crate::gesture::PointerSequence) enrols this widget
    /// as a [`MemberRole::RawDrag`](crate::gesture::MemberRole::RawDrag)
    /// competitor, and for a precise pointer with no eligible pan competitor
    /// it decides the sequence outright — which is what makes the splitter
    /// handle, the dock resize handle and the table column grip (all of which
    /// answer `Ignored` from `on_pointer_event` and work from `PointerMove`
    /// with no recognizer at all) first-class competitors rather than widgets
    /// the arbitration cannot see.
    pub fn capture_pointer(&mut self) {
        self.pointer_capture = Some((None, true));
        self.explicit_capture = true;
    }

    /// Capture a *named* pointer, for a handler driving a pointer other than
    /// the one whose sample it is serving.
    pub fn capture_pointer_id(&mut self, pointer: crate::pointer::PointerId) {
        self.pointer_capture = Some((Some(pointer), true));
        self.explicit_capture = true;
    }

    /// Capture the pointer as **framework plumbing**, without staking an
    /// arbitration claim.
    ///
    /// The gesture arena takes the pointer for the Down..Up window so a
    /// recognizer keeps seeing moves that leave the widget's bounds, and the
    /// drag pipeline takes it for the life of a drag. Neither is a widget
    /// saying "this press is mine"; routing them through the public
    /// [`capture_pointer`](Self::capture_pointer) would enrol every
    /// arena-bearing node as a `RawDrag` member and decide every mouse
    /// sequence at press.
    pub(crate) fn capture_pointer_implicit(&mut self) {
        self.pointer_capture = Some((None, true));
    }

    /// Claim the pointer sequence for the widget whose handler is running:
    /// arbitration ends, every other competitor is cancelled.
    ///
    /// The explicit form of what a recognizer does when it recognizes. Use it
    /// from an application recognizer that decides by its own rules.
    pub fn claim_gesture(&mut self) {
        self.gesture_acts.push(GestureAct::Claim);
    }

    /// Withdraw the widget whose handler is running from the sequence. It can
    /// no longer win this press; its peers carry on.
    pub fn reject_gesture(&mut self) {
        self.gesture_acts.push(GestureAct::Reject);
    }

    /// Defer this widget's own decision without withdrawing: no peer may win
    /// while a member is holding.
    ///
    /// **The framework never holds.** This exists for an application
    /// recognizer awaiting an answer it does not have yet (a hit test against
    /// an off-thread model, a network round trip). The hold auto-releases at
    /// [`GestureProfile::max_hold`](teksilo_tokens::GestureProfile::max_hold)
    /// — 250 ms — so a holder that never answers cannot strand the press.
    pub fn hold_gesture(&mut self) {
        self.gesture_acts.push(GestureAct::Hold);
    }

    /// End this widget's hold, putting it back in the running.
    pub fn release_gesture(&mut self) {
        self.gesture_acts.push(GestureAct::Release);
    }

    /// Revoke the whole interaction of the pointer this handler is serving,
    /// for `reason`.
    ///
    /// The widget's own way into the cancel funnel, for a widget that knows
    /// the interaction can no longer mean anything — the document under a text
    /// drag was reloaded, the row being reordered was deleted by a peer. Every
    /// competitor is cancelled, the capture is given back, and a
    /// [`PointerCancel`](crate::event::WidgetEvent::PointerCancel) is
    /// delivered, all **after** this handler returns: a cancel taken inline
    /// would unwind the very sample the handler is standing on.
    ///
    /// Distinct from [`reject_gesture`](Self::reject_gesture), which withdraws
    /// only *this* widget and lets its peers carry on with a pointer that is
    /// still perfectly alive.
    pub fn cancel_pointer_sequence(&mut self, reason: crate::pointer::CancelReason) {
        self.cancel_pointer_request = Some(reason);
    }

    /// Release the capture of the pointer this handler is serving. Its events
    /// resume normal hit-test dispatch.
    pub fn release_pointer(&mut self) {
        self.pointer_capture = Some((None, false));
    }

    /// Whether the widget whose handler is running already holds the capture
    /// of the pointer it is serving.
    ///
    /// `true` also immediately after a [`capture_pointer`](Self::capture_pointer)
    /// in the same handler, even though the tree does not apply the request
    /// until the handler returns — asking "do I own this pointer?" after
    /// claiming it must not answer no.
    pub fn owns_pointer(&self) -> bool {
        match self.pointer_capture {
            Some((None, capture)) => capture,
            _ => self.dispatch_node.is_some() && self.dispatch_node == self.pointer_captor,
        }
    }

    /// Start a drag-and-drop operation from the given source widget.
    ///
    /// The `payload` carries the data being dragged. During the drag:
    /// - `PointerMove` events update the drag position and fire `on_drag_hover`
    ///   on widgets under the pointer that have drop handlers
    /// - `PointerUp` fires `on_drop` on the target widget (if any)
    /// - `Escape` cancels the drag
    pub fn start_drag(
        &mut self,
        source_widget: crate::widget_id::WidgetId,
        payload: crate::drag_payload::DragPayload,
    ) {
        self.drag_start_request = Some((source_widget, payload, None));
    }

    /// Start a drag-and-drop with a preview widget that follows the pointer.
    pub fn start_drag_with_preview(
        &mut self,
        source_widget: crate::widget_id::WidgetId,
        payload: crate::drag_payload::DragPayload,
        preview: Box<dyn crate::widget::Widget>,
    ) {
        self.drag_start_request = Some((source_widget, payload, Some(preview)));
    }

    /// Cancel the active drag-and-drop session (if any).
    pub fn cancel_drag(&mut self) {
        self.cancel_drag = true;
    }

    /// Replace the tree-level theme. All widgets are marked dirty for
    /// relayout and repaint; nothing is rebuilt (see
    /// `WidgetTree::set_theme`), so focus, scroll offsets and other
    /// interaction state survive.
    ///
    /// An explicit theme also turns **off** OS-following: the app's theme
    /// mode is reset to manual, so a later OS light/dark change won't
    /// override the chosen theme.
    pub fn set_theme(&mut self, theme: crate::styles::Theme) {
        self.theme_request = Some(theme);
    }

    /// Switch the application to follow the OS theme (native / system mode):
    /// the app adopts the OS's colours and tracks OS light/dark changes at
    /// runtime. On platforms without OS-colour support it falls back to
    /// following the built-in light/dark presets.
    ///
    /// This is the counterpart to [`set_theme`](Self::set_theme): calling
    /// `set_theme` pins a fixed theme (manual mode), while this resumes
    /// OS-following. Parameterless by design, so widgets need not reference
    /// the app-layer theme-mode enum.
    ///
    /// Calling it while the app already follows the OS resolves the theme
    /// again, asking the app's native theme factory once more. That is how
    /// an app whose factory would now answer differently (the user edited
    /// the palette it builds from) brings the new answer to its open windows.
    pub fn follow_system_theme(&mut self) {
        self.follow_system_request = true;
    }

    /// Replace the tree-level locale identifier. Composite widgets are
    /// rebuilt so any tr! lookups picked up at build time are re-evaluated
    /// against the new locale.
    pub fn set_locale(&mut self, locale: impl Into<String>) {
        self.locale_request = Some(locale.into());
    }

    /// Set the user-controlled global text-scale factor (`1.0` = 100 %).
    ///
    /// The change is applied app-wide (every window) after the handler returns,
    /// mirroring [`set_theme`](Self::set_theme) / [`set_locale`](Self::set_locale).
    /// All text grows uniformly without a rebuild. Persist the value through
    /// `ctx.settings()` (e.g. `teksilo_settings::TEXT_SCALE_KEY`) so it survives
    /// a restart — the `TextScaleControl` widget does both for you.
    pub fn set_text_scale(&mut self, factor: f32) {
        self.text_scale_request = Some(factor);
    }
}

#[cfg(test)]
mod multi_window_tests {
    use super::*;
    use crate::window::state::WindowStateInit;
    use crate::window::{
        NoopWindowOps, TeksiloWindowId, WindowConfig, WindowOps, WindowPlacement, WindowState,
    };
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Recording implementation of `WindowOps` so tests can assert
    /// that `EventContext` routes each method through the trait.
    #[derive(Default)]
    struct RecordingOps {
        open_calls: RefCell<Vec<WindowConfig>>,
        focus_calls: RefCell<Vec<TeksiloWindowId>>,
        close_calls: RefCell<Vec<TeksiloWindowId>>,
        rename_calls: RefCell<Vec<(TeksiloWindowId, String)>>,
        /// Each quit asked for, `true` for a forced one, in order.
        quit_calls: RefCell<Vec<bool>>,
        cancel_quit_calls: RefCell<usize>,
        source: RefCell<Option<crate::window::QuitSource>>,
        next_id: RefCell<u64>,
        // A fake registry so `find_window` / `window_state` / `windows`
        // can return values.
        states: RefCell<Vec<WindowState>>,
    }

    impl RecordingOps {
        fn alloc_id(&self) -> TeksiloWindowId {
            let mut n = self.next_id.borrow_mut();
            *n += 1;
            TeksiloWindowId::new(*n)
        }
    }

    impl WindowOps for RecordingOps {
        fn open_window(&mut self, config: WindowConfig) -> TeksiloWindowId {
            let id = self.alloc_id();
            let state = WindowState::new(WindowStateInit {
                id,
                string_id: config.string_id.clone(),
                placement: config.initial_placement,
                title: config.title.clone(),
                size: config.size,
                position: config.position.unwrap_or((0, 0)),
                focused: true,
                resizable: config.resizable,
                always_on_top: config.always_on_top,
            });
            self.states.borrow_mut().push(state);
            self.open_calls.borrow_mut().push(config);
            id
        }

        fn find_window(&self, string_id: &str) -> Option<TeksiloWindowId> {
            self.states
                .borrow()
                .iter()
                .find(|s| s.string_id().as_deref() == Some(string_id))
                .map(|s| s.id())
        }

        fn set_window_string_id(
            &mut self,
            window: TeksiloWindowId,
            new_id: String,
        ) -> Result<(), crate::window::WindowStringIdError> {
            self.rename_calls
                .borrow_mut()
                .push((window, new_id.clone()));
            let states = self.states.borrow();
            let state = states
                .iter()
                .find(|s| s.id() == window)
                .ok_or(crate::window::WindowStringIdError::NoSuchWindow(window))?;
            state.string_id_signal().set(Some(new_id));
            Ok(())
        }

        fn window_state(&self, id: TeksiloWindowId) -> Option<WindowState> {
            self.states.borrow().iter().find(|s| s.id() == id).cloned()
        }

        fn windows(&self) -> Vec<WindowState> {
            self.states.borrow().clone()
        }

        fn focus_window(&mut self, id: TeksiloWindowId) {
            self.focus_calls.borrow_mut().push(id);
        }

        fn close_window_by_id(&mut self, id: TeksiloWindowId) {
            self.close_calls.borrow_mut().push(id);
        }

        fn quit(&mut self) {
            self.quit_calls.borrow_mut().push(false);
        }

        fn quit_forced(&mut self) {
            self.quit_calls.borrow_mut().push(true);
        }

        fn quit_in_progress(&self) -> bool {
            let quits = self.quit_calls.borrow().len();
            quits > *self.cancel_quit_calls.borrow()
        }

        fn quit_source(&self) -> Option<crate::window::QuitSource> {
            *self.source.borrow()
        }

        fn cancel_quit(&mut self) {
            *self.cancel_quit_calls.borrow_mut() += 1;
        }
    }

    /// `quit` asks with the guards, `quit_forced` without, as `close_window`
    /// and `close_window_forced` do, and both reach the application through
    /// the ops sink, as do the query and the cancel.
    #[test]
    fn quit_requests_route_through_ops() {
        let mut ops = RecordingOps::default();
        {
            let mut ctx =
                EventContext::new().with_window_context(&mut ops, Some(make_state(1, None)));
            assert!(!ctx.quit_in_progress());
            ctx.quit();
            assert!(ctx.quit_in_progress());
            ctx.cancel_quit();
            assert!(!ctx.quit_in_progress());
            ctx.quit_forced();
        }
        assert_eq!(*ops.quit_calls.borrow(), [false, true]);
        assert_eq!(*ops.cancel_quit_calls.borrow(), 1);
    }

    /// `quit_source` reads the source the sink reports, and is `None` when
    /// no quit is under way or no application stands behind the context.
    #[test]
    fn quit_source_reads_what_the_ops_sink_reports() {
        let mut ops = RecordingOps::default();
        *ops.source.borrow_mut() = Some(crate::window::QuitSource::SessionEnd);
        let ctx = EventContext::new().with_window_context(&mut ops, Some(make_state(1, None)));
        assert_eq!(
            ctx.quit_source(),
            Some(crate::window::QuitSource::SessionEnd)
        );
        let mut ops = RecordingOps::default();
        let ctx = EventContext::new().with_window_context(&mut ops, Some(make_state(1, None)));
        assert_eq!(ctx.quit_source(), None);
        assert_eq!(EventContext::new().quit_source(), None);
    }

    /// With no application behind the context there is nothing to quit, and
    /// nothing to panic about either.
    #[test]
    fn quit_without_ops_is_a_harmless_no_op() {
        let mut ctx = EventContext::new();
        ctx.quit();
        ctx.quit_forced();
        ctx.cancel_quit();
        assert!(!ctx.quit_in_progress());
    }

    fn make_state(id: u64, string_id: Option<&str>) -> WindowState {
        WindowState::new(WindowStateInit {
            id: TeksiloWindowId::new(id),
            string_id: string_id.map(String::from),
            placement: WindowPlacement::Floating,
            title: "Test".into(),
            size: (800, 600),
            position: (0, 0),
            focused: true,
            resizable: true,
            always_on_top: false,
        })
    }

    #[test]
    fn window_returns_current_window_state() {
        let state = make_state(1, Some("main"));
        let mut noop = NoopWindowOps;
        let ctx = EventContext::new().with_window_context(&mut noop, Some(state.clone()));
        assert_eq!(ctx.window().unwrap().id(), TeksiloWindowId::new(1));
        assert_eq!(ctx.window().unwrap().string_id().as_deref(), Some("main"));
    }

    #[test]
    fn window_is_none_without_context() {
        let ctx = EventContext::new();
        assert!(ctx.window().is_none());
    }

    #[test]
    fn open_window_routes_through_ops() {
        let mut ops = RecordingOps::default();
        let main_state = make_state(1, Some("main"));
        let returned_id = {
            let mut ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
            ctx.open_window(WindowConfig::new().id("help").title("Help"))
        };
        assert_eq!(ops.open_calls.borrow().len(), 1);
        assert_eq!(
            ops.open_calls.borrow()[0].string_id.as_deref(),
            Some("help")
        );
        // Recording ops allocates ids 2+; 1 was reserved for `main`
        // only in this test — Recording's counter starts from 0, so the
        // first alloc yields 1.
        assert_eq!(returned_id, TeksiloWindowId::new(1));
    }

    #[test]
    fn find_window_routes_through_ops() {
        let mut ops = RecordingOps::default();
        ops.states.borrow_mut().push(make_state(7, Some("foo")));
        let main_state = make_state(1, Some("main"));
        let ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
        assert_eq!(ctx.find_window("foo"), Some(TeksiloWindowId::new(7)));
        assert!(ctx.find_window("missing").is_none());
    }

    /// The rename reaches the window operations with the window and the id
    /// asked for, and comes back as they answer.
    #[test]
    fn set_window_string_id_routes_through_ops() {
        let mut ops = RecordingOps::default();
        let main_state = make_state(1, Some("old"));
        ops.states.borrow_mut().push(main_state.clone());
        {
            let mut ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
            let me = ctx.window().map(|w| w.id()).unwrap();
            assert_eq!(ctx.set_window_string_id(me, "new"), Ok(()));
            assert_eq!(ctx.find_window("new"), Some(me));
            assert_eq!(ctx.find_window("old"), None);
        }
        assert_eq!(
            ops.rename_calls.borrow().as_slice(),
            &[(TeksiloWindowId::new(1), "new".to_string())]
        );
    }

    /// Window operations that predate the method, and a context with none,
    /// say they cannot rename instead of pretending they did.
    #[test]
    fn set_window_string_id_is_unsupported_without_an_application() {
        let mut noop = NoopWindowOps;
        let mut ctx = EventContext::new().with_window_context(&mut noop, Some(make_state(1, None)));
        assert_eq!(
            ctx.set_window_string_id(TeksiloWindowId::new(1), "doc"),
            Err(crate::window::WindowStringIdError::Unsupported)
        );
        assert_eq!(
            EventContext::new().set_window_string_id(TeksiloWindowId::new(1), "doc"),
            Err(crate::window::WindowStringIdError::Unsupported)
        );
    }

    #[test]
    fn focus_window_records_via_ops() {
        let mut ops = RecordingOps::default();
        let main_state = make_state(1, None);
        {
            let mut ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
            ctx.focus_window(TeksiloWindowId::new(42));
        }
        assert_eq!(
            ops.focus_calls.borrow().as_slice(),
            &[TeksiloWindowId::new(42)]
        );
    }

    #[test]
    fn close_window_by_id_records_via_ops() {
        let mut ops = RecordingOps::default();
        let main_state = make_state(1, None);
        {
            let mut ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
            ctx.close_window_by_id(TeksiloWindowId::new(9));
        }
        assert_eq!(
            ops.close_calls.borrow().as_slice(),
            &[TeksiloWindowId::new(9)]
        );
    }

    #[test]
    fn close_window_sets_guarded_flag_only() {
        let mut ctx = EventContext::new();
        ctx.close_window();
        assert!(
            ctx.close_window_requested,
            "close_window must raise the guarded-close flag"
        );
        assert!(
            !ctx.force_close_requested,
            "close_window must NOT raise the forced-close flag"
        );
    }

    #[test]
    fn close_window_forced_sets_force_flag_only() {
        let mut ctx = EventContext::new();
        ctx.close_window_forced();
        assert!(
            ctx.force_close_requested,
            "close_window_forced must raise the forced-close flag"
        );
        assert!(
            !ctx.close_window_requested,
            "close_window_forced must NOT raise the guarded-close flag"
        );
    }

    /// End-to-end: a handler calling `close_window_forced` during
    /// dispatch must transfer the flag onto the `WidgetTree` (the
    /// `collect_from_ctx` teardown), where the app loop drains it via
    /// `take_force_close_request` — separately from the guarded
    /// `take_close_window_request` flag.
    #[test]
    fn forced_close_flag_propagates_to_tree_and_drains_independently() {
        use crate::test_widgets::FillWidget;
        use crate::widget_tree::WidgetTree;

        // `run_with_event_context` only runs the `collect_from_ctx`
        // teardown (which transfers ctx flags onto the tree) when the
        // tree has a root to anchor on, so give it one.
        let mut tree = WidgetTree::new();
        tree.add(FillWidget::new());
        tree.run_with_event_context(&mut NoopWindowOps, |ctx| ctx.close_window_forced());
        assert!(
            tree.take_force_close_request(),
            "forced-close flag must reach the tree"
        );
        assert!(
            !tree.take_close_window_request(),
            "a forced close must not also raise the guarded flag"
        );

        // And the guarded path stays on its own channel.
        let mut tree = WidgetTree::new();
        tree.add(FillWidget::new());
        tree.run_with_event_context(&mut NoopWindowOps, |ctx| ctx.close_window());
        assert!(tree.take_close_window_request());
        assert!(!tree.take_force_close_request());
    }

    #[test]
    fn windows_enumerates_via_ops() {
        let mut ops = RecordingOps::default();
        ops.states.borrow_mut().push(make_state(1, Some("a")));
        ops.states.borrow_mut().push(make_state(2, Some("b")));
        let main_state = make_state(1, Some("a"));
        let ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
        let ids: Vec<_> = ctx.windows().iter().map(|s| s.id()).collect();
        assert_eq!(ids, vec![TeksiloWindowId::new(1), TeksiloWindowId::new(2)]);
    }

    #[test]
    fn standalone_context_returns_empty_windows_and_none_lookups() {
        let ctx = EventContext::new();
        assert!(ctx.find_window("anything").is_none());
        assert!(ctx.window_state(TeksiloWindowId::new(1)).is_none());
        assert!(ctx.windows().is_empty());
    }

    #[test]
    #[should_panic(expected = "open_window called outside of a dispatch")]
    fn open_window_on_standalone_context_panics() {
        let mut ctx = EventContext::new();
        let _ = ctx.open_window(WindowConfig::new());
    }

    #[test]
    fn open_modal_builds_window_config_from_request() {
        use crate::modal::{ModalContent, ModalRequest};
        let mut ops = RecordingOps::default();
        let main_state = make_state(1, Some("main"));
        let built_widget = Rc::new(RefCell::new(false));
        let built_widget_flag = built_widget.clone();
        let request = ModalRequest {
            content: ModalContent::Deferred(Box::new(move |_tree| {
                *built_widget_flag.borrow_mut() = true;
                // Return a dummy WidgetId — not used in this test since
                // the RecordingOps doesn't actually build the tree.
                crate::widget_id::WidgetId::default()
            })),
            presentation: crate::modal::ModalPresentation::NativeWindow,
            close_behavior: crate::modal::ModalCloseBehavior::default(),
            title: Some("Confirm".to_string()),
            size: Some((420, 180)),
            placement: crate::modal::ModalPlacement::Centered,
            focus_target: None,
            on_dismiss: None,
        };
        {
            let mut ctx = EventContext::new().with_window_context(&mut ops, Some(main_state));
            let id = ctx.open_modal(request);
            assert!(id.is_some());
        }
        // open_modal is a thin wrapper over open_window — the config
        // it built must reach RecordingOps::open_window.
        let calls = ops.open_calls.borrow();
        assert_eq!(calls.len(), 1);
        let cfg = &calls[0];
        assert_eq!(cfg.title, "Confirm");
        assert_eq!(cfg.size, (420, 180));
        assert!(cfg.is_modal());
        assert_eq!(cfg.modal_parent(), Some(TeksiloWindowId::new(1)));
        // Cell is just to let us observe something reachable via cfg.root_builder;
        // the builder hasn't been called yet (RecordingOps records the config
        // but doesn't build the tree).
        let _ = built_widget;
    }

    #[test]
    fn open_modal_requires_current_window() {
        use crate::modal::{ModalContent, ModalRequest};
        let mut ops = RecordingOps::default();
        let mut ctx = EventContext::new().with_window_context(&mut ops, None);
        let request = ModalRequest {
            content: ModalContent::Deferred(Box::new(|_tree| {
                crate::widget_id::WidgetId::default()
            })),
            presentation: crate::modal::ModalPresentation::NativeWindow,
            close_behavior: crate::modal::ModalCloseBehavior::default(),
            title: None,
            size: None,
            placement: crate::modal::ModalPlacement::Centered,
            focus_target: None,
            on_dismiss: None,
        };
        assert!(ctx.open_modal(request).is_none());
    }
}
