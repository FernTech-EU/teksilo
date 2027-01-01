// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::cell::RefCell;
use std::rc::Rc;

use crate::styles::Theme;
use teksilo_canvas::{Canvas, Point, Rect, RenderFrame, SizeProposal};

use crate::arena::WidgetArena;
use crate::event::{EventResponse, Key, Modifiers, PointerButton, WidgetEvent};
use crate::widget::{EventContext, LayoutContext, PaintContext, Widget, WidgetPlacement};
use crate::widget_id::WidgetId;

mod accessibility_cell_name_impl;
mod accessibility_description_impl;
#[cfg(test)]
mod accessibility_description_tests;
mod accessibility_emit_impl;
mod accessibility_impl;
mod accessibility_language_impl;
#[cfg(test)]
mod accessibility_language_tests;
mod accessibility_placeholder_impl;
#[cfg(test)]
mod accessibility_proxy_tests;
#[cfg(test)]
mod adapter_ids_tests;
#[cfg(test)]
mod announcement_ring_tests;
#[cfg(test)]
mod announcer_tests;
#[cfg(test)]
mod can_handle_tests;
#[cfg(test)]
mod context_menu_contribution_tests;
#[cfg(test)]
mod device_scale_tests;
#[cfg(test)]
mod dismissed_content_tests;
mod drag_drop_impl;
mod focus_fallback_impl;
#[cfg(test)]
mod focus_fallback_tests;
mod focus_impl;
#[cfg(test)]
mod focus_lend_tests;
#[cfg(test)]
mod focus_on_click_tests;
mod focus_region_impl;
#[cfg(test)]
mod focus_region_tests;
#[cfg(test)]
mod focus_request_tests;
#[cfg(test)]
mod widget_reveal_request_tests;
pub(crate) use focus_impl::FocusRequestMode;
mod gesture_dispatch_impl;
#[cfg(test)]
mod hit_targeting_tests;
#[cfg(test)]
mod intent_routing_tests;
#[cfg(test)]
mod key_release_tests;
mod layout_impl;
mod lazy_theme;
#[cfg(test)]
mod live_image_tests;
#[cfg(test)]
mod local_frame_tests;
#[cfg(test)]
mod modal_tests;
mod overlay_impl;
#[cfg(test)]
mod overlay_intent_tests;
pub mod pan_arbiter;
mod pointer_cancel;
mod pointer_hold;
mod pointer_router;
pub(crate) use pointer_router::is_context_menu_chord;
mod pointer_state;
mod query_impl;
#[cfg(test)]
mod redraw_waker_tests;
mod rendering_impl;
#[cfg(test)]
mod repaint_trigger_tests;
mod test_api;
#[cfg(test)]
mod tooltip_dwell_tests;
pub mod touch_route;
#[cfg(test)]
mod window_chrome_tests;
#[cfg(test)]
mod window_name_tests;
#[cfg(test)]
mod window_space_tests;
#[cfg(test)]
mod windowless_contract_tests;

struct AnimatedRegistration {
    weak: crate::signal::WeakAnimatedSignal,
    owner: WidgetId,
}

impl AnimatedRegistration {
    fn same_signal(&self, signal: &crate::signal::Signal<f32>) -> bool {
        self.weak.same_signal(signal)
    }

    fn is_alive(&self) -> bool {
        self.weak.upgrade().is_some()
    }

    fn take_pending_animation(
        &self,
    ) -> Option<(
        crate::signal::Signal<f32>,
        crate::animation::AnimationRequest,
        WidgetId,
    )> {
        let signal = self.weak.upgrade()?;
        let request = signal.take_pending_animation()?;
        Some((signal, request, self.owner))
    }

    /// Non-consuming counterpart to [`take_pending_animation`](Self::take_pending_animation),
    /// for [`WidgetTree::needs_reconcile`] — which must be able to ask
    /// "is there work here?" without doing any.
    fn has_pending_animation(&self) -> bool {
        self.weak
            .upgrade()
            .is_some_and(|signal| signal.has_pending_animation())
    }
}

/// How many crossings between trees a chain of intents may make: an intent
/// that many crossings led to is not kept for another tree. Two actions in
/// two trees that answer each other's intents would otherwise go on, a few
/// rounds each turn, for as long as the application runs.
pub(crate) const MAX_INTENT_CROSSINGS: usize = 64;

/// An intent waiting for [`WidgetTree::drain_pending_intents`].
struct PendingIntent {
    /// The widget its walk starts at.
    source: WidgetId,
    intent: crate::intent::Intent,
    /// The firing shortcut's `propagate_when_disabled` policy.
    propagate_when_disabled: bool,
    /// The overlays the walk from `source` crossed when the intent was sent,
    /// the open modals on its way included: a modal that has closed by the
    /// time the intent is dispatched is crossed as it would have been.
    crossings: Vec<OverlayCrossing>,
}

/// A step an intent's walk takes from an overlay's content root, which has
/// no parent, to the widget the overlay is attached to (for a modal, where
/// what it leaves goes on to). See [`WidgetTree::intent_walk`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OverlayCrossing {
    pub(crate) content: WidgetId,
    pub(crate) anchor: WidgetId,
}

/// The way an intent goes: [legs](IntentLeg) in order, and every overlay
/// crossing they make. See [`WidgetTree::intent_route`].
pub(crate) struct IntentRoute {
    pub(crate) legs: Vec<IntentLeg>,
    pub(crate) crossings: Vec<OverlayCrossing>,
}

/// One [walk](WidgetTree::intent_walk) of an [`IntentRoute`]: the widgets it
/// passes, and the content of the open modal it stopped at, if any.
pub(crate) struct IntentLeg {
    pub(crate) chain: Vec<WidgetId>,
    pub(crate) modal: Option<WidgetId>,
}

impl IntentRoute {
    /// The content of every open modal the route stopped at, in order.
    fn modals(&self) -> impl Iterator<Item = WidgetId> + '_ {
        self.legs.iter().filter_map(|leg| leg.modal)
    }

    /// Whether the route ends at an open modal it does not go past: a key's,
    /// or one whose way on to the page is lost.
    fn ends_at_a_modal(&self) -> bool {
        self.legs.last().is_some_and(|leg| leg.modal.is_some())
    }
}

// (line 33, above `struct AnimatedRegistration`) — remove entirely
// (line 71, above `#[allow(clippy::type_complexity)]` / `pub struct WidgetTree`)
/// The main widget tree orchestrating arena, layout, events, accessibility, and paint.
/// Provides both the runtime API and the headless test API.
#[allow(clippy::type_complexity)]
pub struct WidgetTree {
    pub(crate) arena: WidgetArena,
    /// Current theme value cached for `&Theme` accessors used by layout/paint
    /// contexts and by widgets that need an immediate read. The reactive source
    /// of truth is `theme_signal`; both are updated in lockstep by `set_theme`.
    theme: Theme,
    /// Reactive theme signal. Widgets that want their visual or derived state
    /// to track theme changes bind to this signal or build derived signals via
    /// `zip`/`map`. `set_theme` updates the signal (firing observers) without
    /// rebuilding the widget tree, so interaction state (focus, scroll, expanded
    /// panels, …) survives theme switches.
    theme_signal: crate::signal::Signal<Theme>,
    /// How the active [`TargetDensity`](teksilo_tokens::TargetDensity) is chosen. `Fixed(Compact)` by default,
    /// so nothing switches density unless the app asks.
    ///
    /// `FollowLastPointer` is **stored and read by nobody**. The pointer
    /// ingress it was written for exists — the app event loop routes contacts
    /// into `dispatch_pointer_with_ops` — but honouring the policy means
    /// deciding what a stray tap costs (a density switch discards every widget
    /// id in the tree), whether a pen counts as coarse, and how the hysteresis
    /// commits when the user simply stops touching. None of that is settled, so
    /// the policy is a declaration the framework does not yet act on.
    density_policy: teksilo_tokens::DensityPolicy,
    /// User-controlled global text-scale factor (`1.0` = 100 %). Layered on top
    /// of the OS `text_scale_factor`: the two multiply. Set via
    /// `set_user_text_scale`; persisted by the application through
    /// `teksilo_settings::TEXT_SCALE_KEY`.
    user_text_scale: f32,
    /// Cached projection of `theme` whose `typography` is scaled by
    /// `user_text_scale * text_scale_factor`. Recomputed by
    /// `recompute_effective_theme` whenever the theme or either scale factor
    /// changes; the layout and paint walkers read this instead of `theme` so
    /// all text grows uniformly, and whose mouse double-click time is
    /// `desktop_double_click` when one is set. Equal to `theme` when the
    /// combined factor is 1 and no desktop double-click time is set.
    effective_theme: Theme,
    /// The desktop's double-click time, set by the application layer from
    /// the platform's setting. `None` (the default, and what every tree with
    /// no application layer keeps) leaves the theme's own mouse
    /// `multi_tap_interval`. See [`Self::set_desktop_double_click_interval`].
    desktop_double_click: Option<std::time::Duration>,
    /// The combined `user_text_scale * text_scale_factor`, cached so the
    /// layout/paint context construction sites don't recompute it. The single
    /// scalar published to widgets that size from a source *other* than
    /// `Theme.typography` (icons, the rich-text engine, calendar constants,
    /// scene text). Written alongside `effective_theme` in
    /// `recompute_effective_theme`.
    effective_text_scale: f32,
    /// Reactive mirror of `effective_text_scale`, for build-time binders that
    /// must react to a scale change without a rebuild path of their own (e.g.
    /// `Calendar` binds this at `Rebuild` level). Fired by
    /// `recompute_effective_theme`.
    text_scale_signal: crate::signal::Signal<f32>,
    /// Reactive window-active state (`focused AND not occluded`), the
    /// occlusion-aware companion to `WindowState::focused` (which is raw OS
    /// focus only). The single source of truth for "is this window active",
    /// read by `is_window_active()` and published to widgets via
    /// `window_active_signal()` / `BuildContext::window_active*` /
    /// `PaintContext::window_active`. Drives caret hiding, selection
    /// desaturation and `DimWhenInactive`. Starts `true` — winit may not send
    /// `Focused(true)` for the first window, so a window must not be born
    /// inactive. Mutated only by `set_window_active`.
    window_active_signal: crate::signal::Signal<bool>,
    text_backend: Option<Rc<RefCell<dyn teksilo_canvas::TextBackend>>>,
    /// The widget the window's own root builder made, when a wrapper (the
    /// debug inspector's shell, the toast host) is the tree's first root
    /// instead. Set through [`Self::set_content_root`]; read through
    /// [`Self::intent_anchor`].
    content_root: Option<WidgetId>,
    focused: Option<WidgetId>,
    /// Reactive mirror of `focused`. Same pattern as `hovered_signal`
    /// — kept in sync via `set_focused`. Drives the inspector's Focus
    /// tab without polling.
    focused_signal: crate::signal::Signal<Option<WidgetId>>,
    /// Every pointer the tree currently knows about, plus the primary and
    /// hover-owner elections.
    ///
    /// Replaces the singular `hovered` / `last_pointer_position` /
    /// `pointer_captured_by` this tree used to carry. Hover lives on the
    /// **hover owner**'s entry (a contact never hovers), position and the
    /// legacy singular accessors read the **primary**, and capture is per
    /// pointer — two contacts hold independent captures, each released only by
    /// its own Up or Cancel. See [`crate::pointer::table`].
    pointers: crate::pointer::table::PointerTable,
    /// Reactive mirror of the hover owner's hovered widget. Set whenever it
    /// changes during dispatch / hit-test recovery so external observers
    /// (notably the debug inspector's hover tooltip) can react without
    /// polling. Held by handle so the field is a cheap clone.
    hovered_signal: crate::signal::Signal<Option<WidgetId>>,
    /// Reactive mirror of the kind of the pointer that most recently produced
    /// a sample. Lets a widget switch an affordance between the mouse and the
    /// touch form without a rebuild, and without every widget having to
    /// remember an `on_pointer_event` of its own just to learn the modality.
    last_pointer_kind_signal: crate::signal::Signal<teksilo_tokens::PointerKind>,
    /// The pointer position *before* the move currently being
    /// dispatched — i.e. the last sample that was still over the
    /// previously-hovered widget. Read when arming an overlay's safe
    /// triangle: the apex belongs at the point the pointer left the
    /// anchor, not at the first sample past it (they coincide for a
    /// real mouse, but the distinction is what keeps the cone from
    /// degenerating to "the apex is wherever I am, so I am always
    /// inside it").
    previous_pointer_position: Option<teksilo_canvas::Point>,
    /// The hover owner left the window ([`WidgetTree::pointer_left_window`])
    /// and has not been seen inside it since. Its cached position is then the
    /// last one inside, not where it is, so the layout pass must not re-derive
    /// hover (or a tooltip dwell) from it. Cleared by the next sample of a
    /// pointer that can hover.
    hover_owner_outside_window: bool,
    /// A press cancelled the tooltip dwell and the pointer has not yet left
    /// and re-entered a widget: the hover recovery at the end of a layout pass
    /// (a click that rebuilt the anchor under a stationary pointer) must not
    /// start the dwell again. Desktop convention: a click answers the question
    /// the tooltip would have, until the pointer goes away and comes back.
    tooltip_dwell_held: bool,
    /// A rebuild destroyed the focused widget: the ancestors it had inside the
    /// subtree that owned focus, innermost first, remembered so the end of the
    /// layout pass can land focus back inside the innermost one still alive.
    ///
    /// A rebuild allocates fresh `WidgetId`s for its children, so the focused
    /// node dies and `revalidate_interaction_state` drops focus to `None`.
    /// Leaving it there kicks the user out of the widget they were in — most
    /// visibly, a popover that refreshes its content when it opens would throw
    /// away the very row the popover had just focused, so the menu comes up with
    /// no keyboard focus at all. Focus is re-entered *after* the layout walk
    /// (see the tail of `layout_with_ops`), once the fresh children have real
    /// bounds for the focus-driven scroll-into-view — the same shape as the
    /// post-layout hover refresh next to it.
    ///
    /// The innermost survivor, not the rebuilt root: a reconciling rebuild
    /// keeps the children it re-attaches, so the group that held focus is often
    /// still there, and the root's first focusable descendant is the *first*
    /// group, whichever one the user was in.
    ///
    /// Each ancestor carries the focused node's position among its focusable
    /// descendants, in tree order. The restore lands on whatever holds that
    /// position after the rebuild, so focus in the second of two fields comes
    /// back to the second field, not the first.
    pending_focus_restore: Vec<(WidgetId, usize)>,
    /// A focus request whose target was **dormant** when it was made: a page
    /// of a `Switcher`, a `visible_when` branch, that the same handler is
    /// about to show. Focusing a dormant node outright does not survive the
    /// next layout — `revalidate_interaction_state` runs before the pass wakes
    /// the page, finds the target inactive, and drops focus — so the request
    /// waits here instead, and the tail of `layout_with_ops` honours it once
    /// activation has settled (see `settle_pending_focus_request`).
    ///
    /// One slot, last request wins. Any focus move that actually happens in
    /// the meantime (`focus_with_origin_ops`, which every move goes through)
    /// and [`WidgetTree::clear_focus`] cancel it; a target still dormant, or
    /// gone, when the pass ends drops it.
    pending_focus_request: Option<focus_impl::PendingFocusRequest>,
    /// `EventContext::ensure_widget_visible` requests whose target was in a
    /// **hidden branch** when they were drained, with the margin each asked for:
    /// the same case as [`pending_focus_request`](Self::pending_focus_request),
    /// a control on a `Switcher` page the handler has just selected. A dormant
    /// node's bounds are whatever its last pass left (or nothing, for a page
    /// never laid out), so revealing them then would scroll to the wrong place.
    /// The tail of `layout_with_ops` reveals each target that the pass woke,
    /// against fresh bounds, and drops the rest (see
    /// `settle_pending_widget_reveals`). A card that a `culls_children`
    /// parent parked is not in a hidden branch: its parent keeps its position
    /// current, so it is revealed at once (`has_revealable_bounds`).
    ///
    /// A request whose target can be revealed at once also waits here, behind
    /// a held one, so that the reveals land in the order they were asked.
    ///
    /// One entry per target: a later request for the same id replaces the
    /// earlier one. Every entry is decided by the next pass, so none outlives
    /// it, and a held entry makes
    /// [`needs_structural_layout`](Self::needs_structural_layout) ask for that
    /// pass at once, so that it is the pass right after the handler and not
    /// a later, unrelated one.
    pending_widget_reveals: Vec<(WidgetId, f32)>,
    /// The interaction anchors as of the last layout walk — the focused node,
    /// each live pointer's captor, and an in-flight drag's source.
    ///
    /// A `culls_children` parent is told to keep what the user is in the
    /// middle of, and it is only asked during layout. So the anchor set is an
    /// *input* to that decision, and when it changes the decision is stale —
    /// even though nothing moved and nothing resized, which is what the
    /// idle-pass early-return keys off. Kept here so the pass can notice the
    /// change and re-ask the culling parents it affects; see
    /// `invalidate_culls_for_moved_interaction`.
    last_interaction_anchors: Vec<WidgetId>,
    last_proposal: SizeProposal,
    /// How many times [`layout_with_ops`](Self::layout_with_ops) has run on
    /// this tree; read through [`layout_passes`](Self::layout_passes).
    layout_passes: u64,
    /// The arena's rebuild-mark count when the last layout pass ended: a
    /// count past it is a rebuild no pass has seen. See
    /// [`needs_structural_layout`](Self::needs_structural_layout).
    rebuild_marks_laid_out: u64,
    /// The last pass left a rebuild undone because a pointer capture held
    /// it back ([`captures_defer_rebuilds`](Self::captures_defer_rebuilds)).
    /// Its mark is already counted in `rebuild_marks_laid_out`, so this is
    /// what tells [`needs_structural_layout`](Self::needs_structural_layout)
    /// that the release must be followed by a pass.
    rebuild_deferred: bool,
    /// The focused widget the last pass found disabled with no enabled Tab
    /// stop to hand focus to, so focus stayed on it. While focus is still
    /// there, [`needs_structural_layout`](Self::needs_structural_layout) does
    /// not ask for the pass again on every event. An `enabled_when` binding
    /// firing in the binding flush clears it, since a stop may have been
    /// enabled, and every pass tries anew.
    disabled_focus_stays: Option<WidgetId>,
    /// A binding flush found a `visible_when` gate that no longer matches its
    /// node's activation; the next `process_state_changes` settles it. See
    /// [`needs_structural_layout`](Self::needs_structural_layout).
    activation_pending: bool,
    pending_modal_requests: Vec<crate::modal::QueuedModalRequest>,
    pending_modal_dismissal: bool,
    shortcut_registry: crate::shortcut::ShortcutRegistry,
    /// Queue of intents awaiting dispatch. Populated either by the
    /// keystroke interception path (`dispatch_event` for KeyDown) or
    /// by handlers calling `ctx.send_intent(...)`. Drained between
    /// event-handler calls by [`WidgetTree::drain_pending_intents`].
    pending_intents: Vec<PendingIntent>,
    /// Intents this tree's drain dispatched and no action took, kept for
    /// the application layer to offer to another tree; `None` (the
    /// default) keeps none. See
    /// [`set_records_unclaimed_intents`](Self::set_records_unclaimed_intents).
    unclaimed_intents: Option<Vec<crate::intent::Intent>>,
    /// What the application tree takes, read by a shortcut nothing in this
    /// tree takes. See
    /// [`set_application_scope`](Self::set_application_scope).
    application_scope: Option<crate::action::ApplicationScope>,
    /// What [`command_available_signal`](Self::command_available_signal)
    /// handed out: the widget it is for, the intent name, and the signal
    /// kept equal to `can_handle(name)` while the widget is active.
    command_watchers: Vec<(WidgetId, &'static str, crate::signal::Signal<bool>)>,
    /// While a routed intent's actions run, the crossings that led to the
    /// intents they send. See
    /// [`dispatch_routed_intent`](Self::dispatch_routed_intent).
    routed_crossings: Option<usize>,
    /// Window-global actions registered via
    /// [`BuildContext::register_action_global`](crate::BuildContext::register_action_global).
    /// Consulted as a fallback at the end of every intent dispatch — *after* the
    /// source→root walk finds no consuming node action — so an app-global command
    /// is reachable no matter where the intent originated (a menu-bar dropdown
    /// overlay, deep content, a global shortcut anchored at the root). Each entry
    /// is owned by the registering widget and torn down on its rebuild/destroy,
    /// mirroring `register_shortcut_global`.
    global_actions: Vec<(WidgetId, crate::action::Action)>,
    /// The widgets that edit text, registered via
    /// [`BuildContext::register_text_surface`](crate::BuildContext::register_text_surface).
    ///
    /// Owned by the registering widget and torn down on its rebuild/destroy,
    /// exactly like `global_actions` above. Read through
    /// [`WidgetTree::focused_text_surface`] by a host that has taken a text
    /// chord — `Ctrl+Z`, `Ctrl+C` — for itself and owes every text widget in the
    /// tree an answer about what happens to it. See
    /// [`crate::text_surface`] for why the framework is the only place that
    /// question can be answered completely.
    text_surfaces: crate::text_surface::TextSurfaces,
    /// Currently-armed key-capture slot. `Some` when
    /// [`WidgetTree::begin_key_capture`] has been called and the
    /// returned [`CaptureHandle`](crate::shortcut::CaptureHandle)
    /// is still alive. The slot is shared (via `Rc`) with the handle
    /// so dropping the handle cancels the capture, and calling
    /// `begin_key_capture` again creates a fresh slot without
    /// touching the previous one (whose handle, if dropped later,
    /// only clears its own orphaned slot).
    key_capture: Option<crate::shortcut::KeyCaptureSlot>,
    binding_registry: crate::binding::BindingRegistry,
    idle_queue: crate::idle::IdleQueue,
    /// Simulated clock for deterministic time-dependent testing.
    ///
    /// Its initial value is the tree's **epoch**, and [`Self::input_clock`] is
    /// seeded from the very same `Instant` — so `EventTime::ZERO` and this
    /// field's starting value name one moment, and the input timeline and the
    /// animation timeline are one axis. See
    /// [`crate::pointer::clock`] for why that matters.
    sim_clock: std::time::Instant,
    /// The one source of [`EventTime`](crate::pointer::EventTime)s for this
    /// tree. A [`MonotonicClock`](crate::pointer::clock::MonotonicClock)
    /// anchored at the tree epoch by default; a test swaps in a
    /// [`ManualClock`](crate::pointer::clock::ManualClock) via
    /// [`set_input_clock`](Self::set_input_clock).
    input_clock: std::rc::Rc<dyn crate::pointer::clock::InputClock>,
    /// What is known about the sample currently being dispatched, snapshotted
    /// onto every [`EventContext`] built while it
    /// runs. Holds its default — a mouse at the epoch — outside a pointer or
    /// scroll dispatch.
    current_input: crate::pointer::InputSnapshot,
    /// Whether simulated time is *currently* what this tree measures against —
    /// i.e. whether [`Self::sim_clock`], rather than the wall clock, is what
    /// [`Self::animation_clock`] answers with and what freezes the input
    /// timeline.
    ///
    /// Set by `enter_simulated_mode`, which
    /// [`advance_time`](Self::advance_time) calls before it moves anything, and
    /// cleared by [`resume_real_time`](Self::resume_real_time). Both axes turn
    /// on this one flag, so the tree has one notion of "is time simulated right
    /// now" rather than two that can disagree.
    ///
    /// It is not a latch. A headless test never hands the clock back, so for a
    /// test it behaves like one: an animation may then only progress by
    /// advancing the clock, never by the test taking a long time. A host
    /// sharing a live tree with a real event loop — the debug automation bridge
    /// — hands it back after every operation, and real time drives the tree
    /// again until the next advance.
    ///
    /// What each axis does across the two transitions differs, because the two
    /// carry different state. The animation scheduler holds absolute instants,
    /// so switching axes **rebases** them (`AnimationScheduler::rebase`) and the
    /// reading itself is simply whichever clock is in charge. The input axis
    /// holds none, so it is the *reading* that is carried: see
    /// [`Self::sim_input_origin`] and [`Self::sim_input_offset`].
    sim_time_frozen: bool,
    /// Where the input timeline stood when this tree entered simulated mode,
    /// as `(the reading then, the `sim_clock` then)`.
    ///
    /// The input axis cannot simply become `sim_clock - epoch`: samples
    /// dispatched *before* the switch were stamped from the wall clock, which
    /// by then is ahead of `sim_clock`, so every one of them would sit in the
    /// virtual future and no interval measured from them would ever elapse.
    /// Continuing the axis from where it stood instead makes every stamp taken
    /// before the switch lie in the past and every interval after it exactly
    /// the duration advanced.
    ///
    /// `None` while the tree runs on real time, and also under a clock that has
    /// no wall-clock anchor — a
    /// [`ManualClock`](crate::pointer::clock::ManualClock) *is* the virtual
    /// axis already, and is moved directly by `advance_time`.
    ///
    /// Cleared by [`resume_real_time`](Self::resume_real_time), which hands the
    /// axis back to the wall clock with what was advanced carried forward in
    /// [`Self::sim_input_offset`].
    sim_input_origin: Option<(crate::pointer::EventTime, std::time::Instant)>,
    /// How far ahead of the raw input clock this tree's input timeline runs,
    /// having been advanced and then handed back to real time.
    ///
    /// Added to every reading of the clock, and **re-measured** (not
    /// accumulated) at each hand-back as `frozen reading − raw reading`, floored
    /// at zero. That is what makes the axis monotone across the hand-back: the
    /// reading at the instant of
    /// [`resume_real_time`](Self::resume_real_time) is the later of the frozen
    /// reading it had and the raw one, and it moves with the wall clock from
    /// there. Without it
    /// the axis would jump *backwards* by everything that was advanced, and a
    /// monotone [`EventTime`](crate::pointer::EventTime) is a platform
    /// conformance invariant.
    ///
    /// So it is not monotone in itself: a tree that spent longer on the wall
    /// clock than it was ever advanced is already ahead of its frozen reading
    /// and the right offset is then zero, which is what the floor is for. It is
    /// also dropped outright by
    /// [`set_input_clock`](Self::set_input_clock) — it is a distance measured
    /// against one clock's readings and means nothing against another's.
    ///
    /// It is also what keeps a deadline schedulable: `instant_for` subtracts it
    /// again, so a long press armed after an advance is reported to the event
    /// loop at a *future* `Instant` rather than one in the past that can never
    /// ripen.
    sim_input_offset: std::time::Duration,
    /// Since when the input being dispatched may have been waiting unread;
    /// see [`set_input_pending_since`](Self::set_input_pending_since).
    input_pending_since: Option<std::time::Instant>,
    /// Overlay manager for tooltips, menus, popovers.
    pub(crate) overlay_manager: crate::overlay::OverlayManager,
    /// Re-entrancy guard for the dismissal-callback drain. A callback may
    /// dismiss another overlay, whose teardown drains again; the inner drain
    /// returns at once and the outer loop picks up whatever it parked, so the
    /// recursion is one level deep by construction rather than by luck.
    pub(crate) draining_dismiss: std::cell::Cell<bool>,
    /// Tooltip attachments, one per anchor. See [`TooltipEntry`].
    tooltips: Vec<TooltipEntry>,
    /// Simulated-clock end of the tooltip "reshow session". While any tip is
    /// visible, or until this instant after the last tip dismissed, subsequent
    /// anchors use `MotionTokens::tooltip_reshow_delay` instead of the full
    /// initial delay (Windows `TTDT_RESHOW` behaviour).
    tooltip_session_until_sim: Option<std::time::Instant>,
    /// Real-clock counterpart of [`Self::tooltip_session_until_sim`].
    tooltip_session_until_real: Option<std::time::Instant>,
    /// The tooltip currently surfaced by keyboard menu navigation
    /// (`show_highlight_tooltip`): `(overlay_id, content_id)`. At most one
    /// is shown at a time; moving the highlight or closing the menu clears
    /// it. Distinct from the hover/focus tooltip paths — this one is a
    /// `Manual`-dismiss child of the menu overlay so a single Escape closes
    /// the menu (and cascades the tooltip) rather than only the tooltip.
    highlight_tooltip: Option<(crate::overlay::OverlayId, WidgetId)>,
    /// How the currently focused widget gained focus.
    focus_origin: Option<crate::focus::FocusOrigin>,
    /// The widget that lent focus to a context menu opened for it, and that
    /// menu: see [`focus_impl::FocusLend`].
    focus_lend: Option<focus_impl::FocusLend>,
    /// The widget being sent the `FocusLost` that lends focus to such a menu,
    /// while that dispatch runs, for
    /// [`EventContext::focus_lost_to_own_menu`](crate::widget::EventContext::focus_lost_to_own_menu).
    /// Shared so that a drop guard can clear it, as `in_focus_dispatch` is.
    lending_to: std::rc::Rc<std::cell::Cell<Option<WidgetId>>>,
    /// Every live pointer press, keyed by the node whose gesture arena took it.
    /// The framework's press visual — see [`crate::press`] for the four things
    /// a widget's own `PointerDown`/`PointerUp` bookkeeping cannot see.
    presses: crate::press::PressTable,
    /// Input-modality "focus-visible" state: `true` after keyboard input,
    /// `false` after pointer input. Focus rings (e.g. `StandardItem`'s current
    /// row) show only while this is `true`, the standard `:focus-visible`
    /// behaviour — so a mouse click selects without a ring, and keyboard
    /// navigation reveals it.
    focus_visible: crate::signal::Signal<bool>,
    /// Active focus-scope stack during build. A data view pushes its scope
    /// (`begin_view_focus`) around its row loop so each row reads *its view's*
    /// focus deterministically — independent of arena parenting, which may not
    /// be wired yet while rows build (docked / virtualized content). Drives
    /// focus-aware selection + focus rings in `StandardItem`.
    view_focus_stack: Vec<crate::signal::Signal<bool>>,
    /// Layout direction for RTL/LTR support.
    pub(crate) layout_direction: crate::environment::LayoutDirection,
    /// Animation scheduler for smooth animated state and signal transitions.
    animation_scheduler: crate::animation::AnimationScheduler,
    /// Weakly tracked animated values from both state and signal APIs.
    animated_values: Vec<AnimatedRegistration>,
    /// Registry of shader-driven animated quads (opt-in alternative to
    /// `Signal<f32>::animate_looping` for decorative motion — progress
    /// sweeps, sprite-atlas frame cycling, future pulse/shimmer). The
    /// scheduler-style signal path stays for everything else. Per-slot
    /// `AnimParams` are ticked and attached to every `RenderFrame`
    /// produced by `render()` — the renderer reads them from there.
    animated_quads: crate::animated_quad::AnimatedQuadRegistry,
    /// Per-frame-effect scheduler. Owns the registry of widgets that
    /// asked for a frame-tick subscription (Pulse, Cycle, …). Sits
    /// alongside `animation_scheduler` and `animated_quads` as the
    /// third visibility-aware motion source — they all consult the
    /// same [`motion_visibility`](crate::motion_visibility) helpers.
    /// After every `render()` the tree calls
    /// `FrameTickScheduler::should_arm_frame_tick` and re-arms
    /// `frame_tick_armed_by_subscribers` if any subscriber's owner was
    /// painted this frame.
    pub(crate) frame_tick_scheduler: crate::frame_tick_scheduler::FrameTickScheduler,
    /// Live pans, live coasts, the window's pinch, and the palm watches — the
    /// whole touch-motion layer, in one field. See
    /// [`pan_arbiter`].
    touch_motion: pan_arbiter::TouchMotion,
    /// The claimant chain the next synthesised scroll is to walk.
    ///
    /// Armed immediately before that scroll is pushed through
    /// [`dispatch_scroll`](Self::dispatch_scroll) and taken by the router arm
    /// that routes it, because the two producers know different things: a pan
    /// has a live session to read, a coast has only the chain it was launched
    /// with. `None` for every scroll from a backend, which derives its own
    /// chain from the sample's position.
    armed_chain: Option<Vec<(WidgetId, crate::pointer::touch_action::PanClaim)>>,
    /// Monotonic counter bumped at the start of each `render()` call.
    /// Each widget's `last_painted_epoch` is set to this value whenever
    /// the paint pass (or the cache-hit early-out) confirms the widget
    /// intersects the window viewport. The animation scheduler uses it
    /// to detect and pause animations for widgets that have scrolled
    /// off-screen. Starts at `0`, which serves as the "never painted"
    /// sentinel; tests that only call `layout()` see the gate bypass.
    pub(crate) paint_epoch: u64,
    /// Cached accessibility tree update, rebuilt only when something that
    /// changes the AT tree has happened, not on every layout.
    cached_a11y: Option<accesskit::TreeUpdate>,
    /// Whether the accessibility tree needs rebuilding. Set by focus moves,
    /// overlay changes, widget rebuilds, active↔dormant transitions,
    /// `AccessibilityOnly` binding flips and `request_accessibility_update()`;
    /// a plain relayout does not set it.
    a11y_dirty: bool,
    /// Snapshot of `shortcut_registry.version()` at the last
    /// `sync_accessibility` call. When the live version differs the
    /// AT cache is dirtied, so widgets that bound their announced
    /// shortcut via `access_shortcut_id(id)` track user rebinds
    /// without any explicit signaling from the settings UI.
    last_synced_shortcut_version: u64,
    /// Snapshot of `locale_signal` at the last `sync_accessibility`
    /// call. When the locale differs the AT cache is dirtied, so
    /// `access_label(tr!(...))` (stored as a locale-bound
    /// `Prop<String>`) re-resolves into the announced node — even on a
    /// same-direction switch that doesn't rebuild the composite.
    last_synced_locale: Option<String>,
    /// The window title the last accessibility walk named the root after.
    /// A new title re-walks the tree, as a locale switch does, so the
    /// window's name follows it. See `accessibility_emit_impl`.
    last_synced_window_title: Option<String>,
    /// Reverse map from synthetic (widget-emitted) AccessKit NodeIds
    /// to the WidgetId that owns them. Rebuilt on every full
    /// accessibility walk. `handle_accessibility_actions` uses this
    /// to route an `ActionRequest` targeting a TextRun child back
    /// to the owning rich-text editor, since synthetic NodeIds
    /// can't be decoded back to a WidgetId by value alone.
    pub(crate) synthetic_parent_map: std::collections::HashMap<accesskit::NodeId, WidgetId>,
    /// Where each synthetic child sits inside its owner, for the ones that
    /// declared their bounds in the owner's own space (a label's line
    /// boxes, an editor's rows). A pure translation re-places them from
    /// here; a synthetic node absent from this map — a scene item under a
    /// view transform, which reports absolute rects — is moved by the
    /// owner's delta instead.
    pub(crate) synthetic_local_bounds:
        std::collections::HashMap<accesskit::NodeId, teksilo_canvas::Rect>,
    /// Monotonic count of accessibility walks. A consumer that has not
    /// seen the latest one is holding a tree whose *shape* may be stale,
    /// not merely its geometry.
    pub(crate) a11y_walk_generation: u64,
    /// Cached full render frame — reused when no widget needs painting.
    /// `Rc<RenderFrame>` rather than `RenderFrame` so cache-hit frames
    /// cost an atomic refcount bump instead of a deep clone of every
    /// draw-command Vec. `render()` uses `Rc::make_mut` to update
    /// `anim_params` in place when the tree is the sole owner (the
    /// common case — the caller usually drops the previous frame
    /// before calling render() again).
    cached_frame: Option<std::rc::Rc<RenderFrame>>,
    /// Dispatches that arrived while another dispatch was in flight, replayed
    /// once the outer one completes.
    ///
    /// A handler that dispatches (a synthetic click, an AT action re-entering
    /// the door) must not observe half-updated pointer state, and must not be
    /// able to unwind the sample the outer dispatch is still standing on. So a
    /// nested dispatch is queued here rather than run inline, and drained —
    /// faithfully, event *and* input snapshot — after the outer sample
    /// completes. From the caller's side nothing changes: the queue is empty
    /// again before the top-level `dispatch_*` call returns.
    pending_dispatch: std::collections::VecDeque<pointer_router::QueuedDispatch>,
    /// How many dispatches are on the stack. Non-zero means "queue, do not
    /// re-enter"; see [`Self::pending_dispatch`].
    dispatch_depth: u32,
    /// Pointers whose current press was cancelled and which have not pressed
    /// again since.
    ///
    /// `PointerCancel` is terminal: the interaction was taken away, so an `Up`
    /// arriving for the same press afterwards must not complete it. A platform
    /// can genuinely send both (Windows delivers a `WM_POINTERUP` after a
    /// capture loss), so the `Up` is swallowed rather than asserted against.
    /// An entry is dropped by that swallowed `Up`, or by the pointer's next
    /// press — a fresh press is a fresh interaction. Bounded by the contact
    /// cap plus the mouse.
    cancelled_pointers: Vec<crate::pointer::PointerId>,
    /// The drag under way on a node that asked for `.endless_drag()`, and
    /// whether the system pointer is held for it. See `pointer_hold`.
    endless_drag: Option<pointer_hold::EndlessDrag>,
    /// Current cursor selected by hover/interaction routing.
    current_cursor: crate::widget::CursorIcon,
    /// What the **node-declared** cursor mechanism last resolved for the
    /// hovered chain — the value `PointerEnter` wrote, or `Default` after the
    /// `PointerLeave` that undid it.
    ///
    /// Kept so a handler can hand the cursor back
    /// ([`EventContext::release_cursor`]) after having overridden it, without
    /// having to re-derive the chain's declaration and risk disagreeing with
    /// the walk that produced it. It is exactly as fresh as `current_cursor`:
    /// both move only when the enter/leave pair fires, so a node whose
    /// `.cursor(..)` changes under a stationary pointer is stale in the same
    /// way, and by the same mechanism.
    ///
    /// [`EventContext::release_cursor`]: crate::widget::EventContext::release_cursor
    node_declared_cursor: crate::widget::CursorIcon,
    /// Delayed overlay requests (e.g., submenu hover-open delay).
    pending_delayed_overlays: Vec<PendingDelayedOverlay>,
    /// Reusable scratch buffer for active-id snapshots taken on hot
    /// paths that mutate per-widget state inside the loop
    /// (`tick_gestures_with_ops`, post-render dirty-bit clear,
    /// post-layout `needs_layout` clear). Cleared and refilled on
    /// every use via `WidgetArena::fill_active_ids`. Previously these
    /// sites called the allocating `arena.active_ids()` per frame,
    /// which `perf record` ranked at ~13 % of CPU on the
    /// `widget_catalog --tab animations` scene.
    active_ids_scratch: Vec<WidgetId>,
    /// Widgets currently carrying a non-`None` `EventHandlers::gesture_arena`.
    /// Updated on attach (`ensure_gesture_arena` install) and on
    /// teardown (rebuild / destroy / handler-clear). Every per-frame
    /// gesture pass (`tick_gestures_with_ops`, `next_gesture_deadline`)
    /// iterates this set instead of every active widget — most active
    /// widgets have `gesture_arena = None`, so the savings come from
    /// not even visiting them. Filtered by `arena.is_active(id)` at
    /// iteration time so dormant entries don't fire (a widget can be
    /// dormant while still holding its handlers).
    gesture_owners: std::collections::HashSet<WidgetId>,
    /// OS-level accessibility preferences (high contrast, reduced motion, text scale).
    /// High contrast is a signal so a colour baked at build time (a recipe's
    /// `ColorProp::Bound`) can follow it the way it follows window activation;
    /// mutated only by `set_accessibility_preferences`.
    prefers_high_contrast: crate::signal::Signal<bool>,
    prefers_reduced_motion: bool,
    text_scale_factor: f64,
    /// Whether an assistive technology is reading the tree, as reported by the
    /// *operating system* — not by AccessKit. See
    /// [`Self::set_screen_reader_state`] for why the distinction matters.
    /// A signal so an application can follow it; written only through
    /// `set_if_changed`, so an observer fires on a real change.
    screen_reader: crate::signal::Signal<crate::environment::ScreenReaderState>,
    /// The app's explore-by-touch policy. See [`Self::set_explore_by_touch`].
    explore_by_touch: crate::environment::ExploreByTouch,
    /// Whether an AccessKit client is currently attached to this window's
    /// adapter. Written by `teksilo-app` from the platform adapter's
    /// activation / deactivation handlers.
    at_client_attached: bool,
    /// How a density switch should be worded to a screen reader, if the
    /// application wants one announced. See
    /// [`Self::set_density_announcement`].
    density_announcement: Option<std::rc::Rc<dyn Fn(teksilo_tokens::TargetDensity) -> String>>,
    /// How "a context menu opened" should be worded to a screen reader when a
    /// **hold** opened it, if the application wants one announced. See
    /// [`Self::set_context_menu_announcement`].
    context_menu_announcement: Option<std::rc::Rc<dyn Fn() -> String>>,
    /// The tree-owned long press the router is waiting out, if any. One at a
    /// time: two fingers holding two different controls is not a gesture any
    /// desktop idiom assigns a meaning to, and the second contact's arrival
    /// replaces the first's route rather than racing it. See
    /// [`touch_route`].
    pending_touch_route: Option<touch_route::PendingTouchRoute>,
    /// Host window HiDPI device scale (physical px per logical px), fed by
    /// `teksilo-app` before each layout. Surfaced to widgets via
    /// `LayoutContext::scale_factor`. The widget tree is otherwise fully
    /// logical (the renderer applies this scale at the vertex stage); this is
    /// the escape hatch for widgets that must size a device-pixel OS resource
    /// (e.g. a `WebView`'s native subview). 1.0 in headless / test contexts.
    device_scale_factor: f32,
    /// Reactive mirror of `device_scale_factor`, for the widgets whose layout
    /// reads it: see [`Self::device_scale_signal`].
    device_scale_signal: crate::signal::Signal<f32>,
    /// What the tree's widgets attached for content updated off the UI
    /// thread (`RepaintTrigger`), and the waker their requests wake. See
    /// [`crate::off_thread`].
    pub(crate) off_thread: crate::off_thread::OffThreadRegistry,
    /// Platform safe-area insets for the host window — a notch, a rounded
    /// corner, a home indicator — in logical pixels, fed by `teksilo-app`
    /// after every window resize. Reaches overlay placement through
    /// [`OverlayViewport::safe_area`](crate::overlay::OverlayViewport::safe_area).
    /// `ZERO` on every platform that reports nothing, which is every desktop
    /// platform but macOS.
    safe_area: teksilo_canvas::EdgeInsets,
    /// A rectangle of the window currently covered by something outside the
    /// tree — a soft keyboard, a platform IME candidate window — in
    /// window-logical pixels. Reaches overlay placement through
    /// [`OverlayViewport::occluded`](crate::overlay::OverlayViewport::occluded).
    /// `None` on every frame where nothing is covering the window.
    occluded_inset: Option<Rect>,
    /// A pending `EventContext::request_soft_keyboard` call, taken by the app
    /// layer once per dispatch. `Some(true)` asks for the keyboard,
    /// `Some(false)` asks it to go away.
    soft_keyboard_request: Option<bool>,
    /// Active drag-and-drop session, if any.
    pub(crate) active_drag: Option<crate::drag_state::DragSession>,
    /// Source widget of an in-flight OS (outbound) drag that escalated past
    /// the window boundary. Set only on the window that *started* the drag.
    /// The in-app `active_drag` session is torn down at escalation (the OS owns
    /// the pointer); this remembers who started it so the eventual `DragEnded`
    /// can fire the source's `on_drag_ended`.
    pub(crate) outbound_drag_source: Option<WidgetId>,
    /// True while *this* window currently holds the re-entered internal session
    /// for an in-flight app-originated OS drag (the OS drag wandered back over
    /// this window — possibly a different window than the source — and we
    /// restored the original typed payload). Distinguishes that session from a
    /// plain internal drag so leaving again re-stashes instead of starting a
    /// second OS drag, and dropping doesn't double-fire `on_drag_ended`.
    pub(crate) os_drag_reentered: bool,
    /// True while the platform has been asked to start a native drag for the
    /// in-app `active_drag` and answered
    /// [`OsDragStart::Pending`](crate::OsDragStart::Pending): the in-app session
    /// stays alive (preview, capture, hover) until the platform confirms the
    /// start, and a release meanwhile ends the drag as `Cancelled`.
    pub(crate) os_drag_pending: Option<crate::drag_payload::OsDragId>,
    /// The id of the native drag this window started and handed its session
    /// to after a confirmed [`OsDragStart::Pending`](crate::OsDragStart::Pending),
    /// so a tagged end of another drag is not taken for this one's. `None`
    /// for a drag the platform started at once (it posts untagged events).
    pub(crate) outbound_drag_id: Option<crate::drag_payload::OsDragId>,
    /// The in-app outcome of our own OS drag dropped back on the window that
    /// started it, held until the platform's terminal `DragEnded` so the
    /// source hears `InApp { accepted }` instead of the platform's `OsCopy`.
    pub(crate) reentered_drop_outcome: Option<crate::drag_payload::DropOutcome>,
    /// The accept state last pushed to the platform for an inbound OS drag, so
    /// the same answer is not re-sent on every motion sample.
    ///
    /// `None` outside an OS drag, and reset when one ends — a fresh drag must
    /// push its first verdict even if it happens to match the last drag's.
    pub(crate) os_drop_accepted: Option<bool>,
    /// Optional platform host for custom window chrome (set when the
    /// application opts in via `WindowConfig::custom_chrome(true)`). Stored
    /// here so that the root-builder closure has access during widget
    /// construction; the same `Rc` is also held by `WindowManager` so it
    /// outlives the widget tree if needed.
    title_bar_host: Option<Rc<dyn crate::PlatformTitleBarHost>>,
    /// App-level subscription state: registered event source adapter,
    /// proxy poster, UI-side subscription callbacks. Default is empty;
    /// teksilo-app installs a populated context when an event source is
    /// registered on the builder.
    pub(crate) app_context: Rc<crate::event_source::TreeAppContext>,
    /// Active locale identifier. Cached for `Option<&str>` accessors; the
    /// reactive source of truth is `locale_signal`. Both are updated in
    /// lockstep by `set_locale`.
    pub(crate) locale: Option<String>,
    /// Reactive locale signal. Widgets and `LocalizedString` adapters bind to
    /// this signal to react to locale changes; `set_locale` updates the signal
    /// without rebuilding the widget tree.
    pub(crate) locale_signal: crate::signal::Signal<Option<String>>,
    /// Per-frame delta-seconds signal, advanced by `layout()` **only when
    /// a frame was asked for**: through `request_frame()`, or by the
    /// render-end re-arm for a painted frame-tick subscriber. This
    /// preserves Teksilo's draw-when-needed model: idle trees stay idle
    /// even if widgets have registered observers on this signal.
    pub(crate) frame_tick: crate::signal::Signal<f32>,
    /// Set by `request_frame()`; consumed by `advance_frame_tick()` on
    /// the next `layout()`. Observers that need another tick after the
    /// current one must re-request. Stored as `Rc<Cell>` so observers
    /// fired from inside the layout pass (`ctx.effect` closures on
    /// `frame_tick`) can chain-request without needing &mut access
    /// to the tree — see [`frame_request_handle`](Self::frame_request_handle).
    pub(crate) frame_tick_requested: std::rc::Rc<std::cell::Cell<bool>>,
    /// Set after a render in which a frame-tick subscriber's owner was
    /// painted; consumed alongside `frame_tick_requested` by
    /// `advance_frame_tick()`.
    ///
    /// A flag of its own so that [`frame_tick_deadline`](Self::frame_tick_deadline)
    /// knows *why* a frame is wanted. A throttled subscriber may stretch the
    /// wait for its own tick to its interval; a frame asked for through
    /// `frame_tick_requested` (the announcer's follow-up syncs, a caret, a
    /// drag auto-scroll) is due at 60 Hz whatever is on screen. When both
    /// reasons shared one flag they could not be told apart, and a
    /// once-a-minute clock anywhere in the window made every requested frame
    /// wait a minute.
    pub(crate) frame_tick_armed_by_subscribers: bool,
    /// Debug-only re-entrancy flag: `true` while a focus-change dispatch
    /// (`FocusGained` / `FocusLost` handlers) is running. Threaded into each
    /// `EventContext` so `open_window` / `focus_window` can warn if a handler
    /// changes context merely because a control gained focus (WCAG 3.2.1). A
    /// shared `Rc<Cell<bool>>` (like `frame_tick_requested`) so the flag is
    /// readable from an `EventContext` that holds no `&mut` to the tree.
    pub(crate) in_focus_dispatch: std::rc::Rc<std::cell::Cell<bool>>,
    /// Shared "accessibility re-walk requested" flag. Set via
    /// [`request_accessibility_update`](Self::request_accessibility_update)
    /// (or its `BuildContext` / `EventContext` wrappers) and drained at the
    /// top of [`sync_accessibility`](Self::sync_accessibility) into
    /// `a11y_dirty`. A relayout no longer re-walks the AT tree on its own, so
    /// widgets that restructure their subtree in an AT-affecting way (e.g.
    /// `SceneView` materialising / destroying scene widgets) need this lever.
    /// `Rc<Cell>` so the shared `&self` paths can toggle it like
    /// `frame_tick_requested`.
    pub(crate) a11y_update_requested: std::rc::Rc<std::cell::Cell<bool>>,
    /// The widgets that have [`AccessObjects`](crate::AccessObjects), asked at
    /// each accessibility update whether theirs are due. Destroyed ones leave
    /// it there.
    access_object_owners: Vec<(WidgetId, crate::access_objects::AccessObjects)>,
    /// Messages queued through an [`AnnouncerHandle`](crate::announcer::AnnouncerHandle),
    /// handed to the announcers at the next accessibility update.
    pub(crate) deferred_announcements: crate::announcer::DeferredAnnouncements,
    /// Delayed frame wake-up deadline. Widgets that need to schedule
    /// a future frame without pumping at full framerate (caret blink,
    /// etc.) store the target instant here via
    /// [`wake_at_handle`](Self::wake_at_handle). `next_timer_deadline`
    /// rolls it into the event loop's WaitUntil; when reached, the
    /// next `layout()` automatically re-arms `frame_tick_requested`
    /// so the frame-tick effects run on the wake-up pass.
    pub(crate) pending_wake_at: std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>,
    /// One-shot post-mount actions enqueued during `build()` via
    /// [`BuildContext::run_after_mount`](crate::BuildContext::run_after_mount), drained by the app loop (and by
    /// tests) through [`WidgetTree::run_mount_actions`] with a real
    /// [`EventContext`] — the only place a widget
    /// can read the OS parent handle / app-state / poster together after it is
    /// mounted. Used by widgets that own a native resource needing a window
    /// handle to initialise (a `WebView`'s engine subview).
    pub(crate) pending_mount_actions: Vec<Box<dyn FnOnce(&mut crate::widget::EventContext)>>,
    /// Keys to give to an editor once it is mounted. See
    /// [`BuildContext::type_over_after_mount`](crate::BuildContext::type_over_after_mount).
    pending_typing: Vec<(WidgetId, Rc<RefCell<Vec<WidgetEvent>>>)>,
    /// Wall-clock time of the previous `layout()` call (for delta computation).
    pub(crate) last_frame_time: Option<std::time::Instant>,
    /// Set by [`EventContext::close_window`] during dispatch; drained
    /// by the application event loop after each event via
    /// [`WidgetTree::take_close_window_request`]. A *guarded* close
    /// request — the app routes it through the window's close guard.
    pub(crate) close_window_requested: bool,
    /// Set by [`EventContext::close_window_forced`] during dispatch;
    /// drained via [`WidgetTree::take_force_close_request`]. An
    /// *unconditional* close request that bypasses the window's close
    /// guard.
    pub(crate) force_close_requested: bool,
    /// Raised by [`EventContext::set_locale`] during dispatch; drained by
    /// the application event loop (see
    /// `WindowManager::drain_pending_locale_requests`) so the switch can be
    /// routed through the `I18nManager` (active locale + version signal +
    /// RTL direction). `WidgetTree::set_locale` alone would only update the
    /// tree's local locale signal — the i18n thread-local would stay put
    /// and `tr!` lookups would not re-resolve.
    pub(crate) pending_locale_request: Option<String>,
    /// Raised by [`EventContext::set_theme`] during dispatch; drained by
    /// the application event loop (see
    /// `WindowManager::drain_pending_theme_requests`) so the switch is
    /// routed through `WindowManager::set_theme`, which fans the new theme
    /// out to *every* window. Applying via `WidgetTree::set_theme` inline
    /// would only re-theme the originating window — the rest of the app
    /// would stay on the old theme. Mirrors `pending_locale_request`.
    pub(crate) pending_theme_request: Option<crate::styles::Theme>,
    /// Raised by [`EventContext::follow_system_theme`] during dispatch;
    /// drained by the application event loop (see
    /// `WindowManager::drain_pending_follow_system_requests`), which switches
    /// the app to `ThemeMode::Native` and recomputes the theme from current
    /// OS colours. Mirrors `pending_theme_request`.
    pub(crate) pending_follow_system_request: bool,
    /// Raised by [`EventContext::set_text_scale`] during dispatch; drained by
    /// the application event loop (see
    /// `WindowManager::drain_pending_text_scale_requests`) so the change is
    /// routed through `WindowManager::set_text_scale`, fanning the new factor
    /// out to *every* window. Mirrors `pending_theme_request`.
    pub(crate) pending_text_scale_request: Option<f32>,
    /// Monotonic version counter bumped after every *real* accessibility
    /// rebuild in [`Self::sync_accessibility`] (cache hits don't bump).
    /// Mirror of [`crate::shortcut::ShortcutRegistry::version`]: an
    /// automation / test harness can poll it to know whether the AT tree
    /// changed without diffing the whole `TreeUpdate`.
    at_version: crate::signal::Signal<u64>,
    /// The framework's own live regions, one per politeness level. See
    /// [`crate::announcer`]: each speaks every message from a node the tree
    /// has never had, which is the only mechanism all three platform adapters
    /// agree announces, and never in an update that moves focus.
    announcer_polite: crate::announcer::Announcer,
    announcer_assertive: crate::announcer::Announcer,
    /// Where both announcers draw the id of each message's node from, so no
    /// message is spoken from an id the tree has used before.
    announcer_ids: crate::announcer::AnnouncerIds,
    /// The announcements the platform adapters would have made from the
    /// updates `sync_accessibility` returned (see
    /// [`crate::accessibility::Announcement`]), drained by
    /// [`Self::announcements_since`], while the tree records them
    /// ([`Self::set_records_announcements`]).
    announcement_ring: crate::accessibility::announcements::AnnouncementRing,
    /// The ids the window's platform adapter holds, which differ from the
    /// tree's own for a node that left the tree a reader sees and came back.
    /// See [`crate::accessibility::adapter_ids`] and
    /// [`Self::deliver_accessibility`].
    adapter_ids: crate::accessibility::adapter_ids::AdapterIds,
    /// What the last delivered update said about descriptions and live
    /// regions, which is what the next one's descriptions are measured
    /// against. See [`accessibility_description_impl`].
    description_memory: accessibility_description_impl::DescriptionMemory,
    /// Whether the `WidgetEvent::AccessAction` currently being dispatched was
    /// consumed by a handler. Written by the dispatcher's `AccessAction` arm,
    /// read (and reset) by [`Self::dispatch_access_action`], which is the only
    /// caller that can answer "did anything happen?" to its own caller.
    ///
    /// A side channel because `dispatch_event_with_ops` returns `()` for every
    /// event kind, and routing AT actions through the *same* path as everything
    /// else is load-bearing (it is what lets an action open a window). The
    /// alternative — reporting success whenever a live widget merely *existed*
    /// at the target — is how an unhandled action came to look like a
    /// successful one to every automation client.
    access_action_handled: bool,
    /// The `WindowState` for this tree's hosting window. Populated
    /// by the app-level window manager when the tree is registered;
    /// `None` for standalone trees. Cloned into every `EventContext`
    /// and `BuildContext` so widgets can bind to the current window's
    /// signals via `ctx.window()`.
    pub(crate) window_state: Option<crate::window::WindowState>,
    /// The widget each held key's press was delivered to, by key identity
    /// (see `pointer_router`'s key-release redirect): a release goes there,
    /// not to whatever focus moved to while the key was down.
    key_presses: Vec<(u64, WidgetId)>,
    /// The identity of the key event being dispatched, and whether it is an
    /// auto-repeat.
    current_key: Option<(u64, bool)>,
}

/// How long the shortened reshow delay stays active after the last tooltip
/// dismisses. Long enough to cover moving between adjacent toolbar icons;
/// short enough that a later, deliberate hover still pays the full initial
/// delay. Not a theme token — it is session bookkeeping, not a visual feel.
const TOOLTIP_SESSION_GRACE: std::time::Duration = std::time::Duration::from_millis(1000);

/// Number of visible steps a sticky-on-dwell tooltip's promotion window is
/// divided into.
///
/// The tree uses this only to decide *how often to wake* while a dwell is
/// running — one redraw per step boundary rather than a free-run — but it must
/// match the step count the content widget actually renders, or the indicator
/// would advance on a different beat from the wake-ups driving it.
/// `teksilo-widgets`' `DWELL_STEPS` is defined *as* this constant, so the two
/// cannot drift; the per-step *duration* is derived from each entry's own
/// `sticky_after`, so a caller that picks a non-default promotion window still
/// gets correctly-spaced wake-ups.
pub const TOOLTIP_DWELL_STEPS: u32 = 4;

/// Max pointer travel (logical px) from the hover-origin before a pending
/// tooltip timer restarts. Mirrors Windows hover-tracking slop
/// (`SPI_GETMOUSEHOVERWIDTH` / height, typically ~4 px): the tip waits for a
/// *paused* pointer, not merely "entered the bounds."
const TOOLTIP_STATIONARY_SLOP: f32 = 4.0;

/// A tooltip attachment managed by the WidgetTree.
struct TooltipEntry {
    anchor_id: WidgetId,
    content_id: WidgetId,
    /// The widget whose accessibility node should carry this tooltip's
    /// description, which is not always the node the overlay hangs off.
    ///
    /// A composing control anchors the *overlay* on an inner chrome node it
    /// built -- the thing with the right bounds to open a tooltip against --
    /// while its role, its name and its focusability live on its own outer
    /// node. A description on the inner one is a description an assistive
    /// technology never reads, because it never lands there.
    ///
    /// Recorded by `BuildContext`'s `attach_tooltip*` wrappers as the widget
    /// that was building at the time. Defaults to `anchor_id`, which is both
    /// the historic behaviour and the right answer for a widget that anchors
    /// its tooltip on itself.
    ///
    /// Naming an owner is a *claim*, not a guarantee: the accessibility walk
    /// honours it only where exactly one tooltip claims that node. See
    /// `WidgetTree::build_accessibility_recursive`.
    description_owner_id: WidgetId,
    delay: std::time::Duration,
    /// Simulated hover start (for deterministic tests via advance_time).
    hover_start: Option<std::time::Instant>,
    /// Real hover start (for windowed apps via layout).
    real_hover_start: Option<std::time::Instant>,
    /// Pointer position when the current pending hover started. Used to
    /// restart the delay if the pointer keeps moving inside the anchor
    /// (stationary-pointer intent filter).
    hover_origin: Option<teksilo_canvas::Point>,
    overlay_id: Option<crate::overlay::OverlayId>,
    /// When set, the tooltip auto-promotes to "sticky" after this
    /// much elapsed time since it was shown. The entry stays in the
    /// table and is just flagged sticky — the difference is that
    /// pointer-leave no longer dismisses it and the overlay's
    /// dismiss behavior is swapped to `EscapeOrClickOutside`.
    sticky_after: Option<std::time::Duration>,
    /// True when the dwell timer reached `sticky_after`. Causes
    /// `tooltip_pointer_leave` to skip the dismissal and lets the
    /// overlay survive pointer-leave until the user explicitly
    /// dismisses it via Escape or a click outside.
    is_sticky: bool,
    /// When the overlay was shown (simulated). Together with
    /// `sticky_after` drives auto-promotion.
    shown_at_sim: Option<std::time::Instant>,
    /// When the overlay was shown (real).
    shown_at_real: Option<std::time::Instant>,
    /// Optional shared sink the tooltip widget can read from to
    /// compute its own dwell progress. Mirrors `shown_at_real`:
    /// set on show, cleared on dismissal. Used by `RichTooltipWidget`
    /// to drive the dwell indicator without relying on a fragile
    /// paint-gap heuristic.
    shown_at_sink: Option<std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>>,
    /// True when the tooltip was *shown* by the keyboard-focus path rather
    /// than the pointer-hover path (the name is historical: such a tip is no
    /// longer promoted by its focus rest, see `dwell_promotes`). Focus-shown
    /// tooltips dismiss when focus moves outside both the anchor and the
    /// tooltip content subtree (preventing accumulation as the user Tabs
    /// through a form); pointer-dwelled stickies survive focus changes and
    /// only dismiss via Escape or click-outside.
    promoted_by_focus: bool,
    /// Whether the dwell sweep may promote this shown tip to sticky once
    /// `sticky_after` has run. True for a tip a pointer rest or a hold
    /// showed; false for one focus showed, until a pointer comes over its
    /// anchor (and false again when it leaves before the dwell ends). A
    /// focus rest is not a request to enter the tip: its text reaches a
    /// screen reader through the anchor's description, and it takes no Tab
    /// stop.
    dwell_promotes: bool,
    /// Set while this entry's pending delay was started by keyboard focus
    /// rather than by the pointer. Decides, at show time, that the surface
    /// dismisses on `Escape`/click-outside rather than on pointer-leave (there
    /// is no pointer in the story), that it counts as focus-shown, and that
    /// its dwell does not promote it.
    armed_by_focus: bool,
    /// Set while this entry's pending delay was started by a **hold** — the
    /// tree-owned long-press route in [`touch_route`].
    ///
    /// Decides two things at show time that neither the hover nor the focus arm
    /// wants: the surface dismisses on `Escape` / a press outside (a finger has
    /// already lifted, so there is no pointer left to leave), and it carries an
    /// auto-dismiss of [`touch_route::TOUCH_TOOLTIP_DISMISS`] — because with no
    /// pointer to leave and no focus to move, nothing else would ever retire it.
    armed_by_hold: bool,
    /// Set when the tip was dismissed while the focus that summoned it is
    /// still inside its anchor — i.e. Escape on a focus-promoted tooltip.
    ///
    /// Escape restores focus to the anchor, and that restore runs the ordinary
    /// focus path, which ends in `tooltip_focus_enter`. Without this flag the
    /// tip the user just dismissed re-opens on the same keystroke, because
    /// `dormant_dismissed_content` has already cleared `overlay_id` by then and
    /// the entry looks eligible again. Cleared when focus genuinely leaves the
    /// anchor (`tooltip_focus_leave_outside`), so Tabbing away and back
    /// re-summons it normally. The hover path needs no equivalent: a stationary
    /// pointer never re-fires `tooltip_pointer_enter`.
    suppressed_until_focus_leaves: bool,
    /// Where the tooltip opens relative to its anchor. `Below` (default)
    /// for the common case; `Side` for anchors stacked vertically (menu
    /// items, a vertical tab strip, list/tree rows) so the tooltip does
    /// not cover the next sibling. Consulted at show time in both the
    /// hover (`process_tooltips_impl`) and focus (`tooltip_focus_enter`)
    /// paths.
    placement: crate::overlay::TooltipPlacement,
}

/// A delayed overlay request (e.g., submenu hover-open delay).
struct PendingDelayedOverlay {
    request: crate::overlay::OverlayRequest,
    delay: std::time::Duration,
    focus_target: Option<WidgetId>,
    /// Dismiss the anchor's sibling overlays when this one finally
    /// shows, instead of when it was requested. See
    /// [`EventContext::show_overlay_after_replacing_siblings`](crate::widget::EventContext::show_overlay_after_replacing_siblings).
    replace_siblings: bool,
    /// When the request was made (real time, for windowed apps).
    real_requested_at: std::time::Instant,
    /// When the request was made (simulated time, for tests).
    sim_requested_at: std::time::Instant,
}

impl WidgetTree {
    pub fn new() -> Self {
        let initial_theme = crate::presets::intui::light();
        // One signal, shared: the field the tree writes and the registry the
        // application reads must be the same one, or a host mirroring "is the
        // caret in a text widget" would never see focus move.
        let focused_signal = crate::signal::Signal::new(None);
        // ONE epoch. `sim_clock` starts here and the input clock is anchored
        // here, so a single `advance_time` moves gesture deadlines, tooltips,
        // overlays and animations against the same origin.
        let epoch = std::time::Instant::now();
        // ONE scheduler. The fling pump shares the tree's per-frame table
        // rather than making a second one, so a coast wakes the loop through
        // the same path a `Pulse` does.
        let scheduler = crate::frame_tick_scheduler::FrameTickScheduler::new();
        Self {
            arena: WidgetArena::new(),
            theme: initial_theme.clone(),
            theme_signal: crate::signal::Signal::new(initial_theme.clone()),
            density_policy: teksilo_tokens::DensityPolicy::default(),
            user_text_scale: 1.0,
            effective_theme: initial_theme,
            desktop_double_click: None,
            effective_text_scale: 1.0,
            text_scale_signal: crate::signal::Signal::new(1.0),
            // Starts active: winit may not send `Focused(true)` for the first
            // window, so a window must not be born inactive (caret hidden,
            // selection muted) before the first focus event arrives.
            window_active_signal: crate::signal::Signal::new(true),
            text_backend: None,
            content_root: None,
            focused: None,
            focused_signal: focused_signal.clone(),
            pointers: crate::pointer::table::PointerTable::new(),
            hovered_signal: crate::signal::Signal::new(None),
            last_pointer_kind_signal: crate::signal::Signal::new(
                teksilo_tokens::PointerKind::Mouse,
            ),
            focus_visible: crate::signal::Signal::new(false),
            presses: crate::press::PressTable::default(),
            view_focus_stack: Vec::new(),
            previous_pointer_position: None,
            hover_owner_outside_window: false,
            tooltip_dwell_held: false,
            pending_focus_restore: Vec::new(),
            pending_focus_request: None,
            pending_widget_reveals: Vec::new(),
            last_interaction_anchors: Vec::new(),
            last_proposal: SizeProposal::exact(800.0, 600.0),
            layout_passes: 0,
            rebuild_marks_laid_out: 0,
            rebuild_deferred: false,
            disabled_focus_stays: None,
            activation_pending: false,
            pending_modal_requests: Vec::new(),
            pending_modal_dismissal: false,
            shortcut_registry: {
                let mut registry = crate::shortcut::ShortcutRegistry::new();
                crate::shortcut::register_standard_shortcuts(&mut registry);
                crate::shortcut::register_focus_region_shortcuts(&mut registry);
                registry
            },
            pending_intents: Vec::new(),
            unclaimed_intents: None,
            application_scope: None,
            command_watchers: Vec::new(),
            routed_crossings: None,
            global_actions: Vec::new(),
            text_surfaces: crate::text_surface::TextSurfaces::new(focused_signal.clone()),
            key_capture: None,
            binding_registry: crate::binding::BindingRegistry::new(),
            idle_queue: crate::idle::IdleQueue::new(),
            sim_clock: epoch,
            input_clock: std::rc::Rc::new(crate::pointer::clock::MonotonicClock::new(epoch)),
            current_input: crate::pointer::InputSnapshot::default(),
            sim_time_frozen: false,
            sim_input_origin: None,
            sim_input_offset: std::time::Duration::ZERO,
            input_pending_since: None,
            focus_origin: None,
            focus_lend: None,
            lending_to: std::rc::Rc::default(),
            overlay_manager: crate::overlay::OverlayManager::new(),
            draining_dismiss: std::cell::Cell::new(false),
            tooltips: Vec::new(),
            tooltip_session_until_sim: None,
            tooltip_session_until_real: None,
            highlight_tooltip: None,
            layout_direction: crate::environment::LayoutDirection::default(),
            animation_scheduler: crate::animation::AnimationScheduler::new(),
            animated_values: Vec::new(),
            animated_quads: crate::animated_quad::AnimatedQuadRegistry::new(),
            frame_tick_scheduler: scheduler.clone(),
            touch_motion: pan_arbiter::TouchMotion::new(scheduler),
            armed_chain: None,
            paint_epoch: 0,
            cached_a11y: None,
            a11y_dirty: true,
            last_synced_shortcut_version: 0,
            last_synced_locale: None,
            last_synced_window_title: None,
            synthetic_parent_map: std::collections::HashMap::new(),
            synthetic_local_bounds: std::collections::HashMap::new(),
            a11y_walk_generation: 0,
            cached_frame: None,
            pending_dispatch: std::collections::VecDeque::new(),
            cancelled_pointers: Vec::new(),
            endless_drag: None,
            dispatch_depth: 0,
            current_cursor: crate::widget::CursorIcon::Default,
            node_declared_cursor: crate::widget::CursorIcon::Default,
            pending_delayed_overlays: Vec::new(),
            active_ids_scratch: Vec::new(),
            gesture_owners: std::collections::HashSet::new(),
            prefers_high_contrast: crate::signal::Signal::new(false),
            prefers_reduced_motion: false,
            text_scale_factor: 1.0,
            screen_reader: crate::signal::Signal::new(
                crate::environment::ScreenReaderState::default(),
            ),
            explore_by_touch: crate::environment::ExploreByTouch::default(),
            at_client_attached: false,
            density_announcement: None,
            context_menu_announcement: None,
            pending_touch_route: None,
            device_scale_factor: 1.0,
            device_scale_signal: crate::signal::Signal::new(1.0),
            off_thread: crate::off_thread::OffThreadRegistry::default(),
            safe_area: teksilo_canvas::EdgeInsets::ZERO,
            occluded_inset: None,
            soft_keyboard_request: None,
            active_drag: None,
            outbound_drag_source: None,
            os_drag_reentered: false,
            os_drag_pending: None,
            outbound_drag_id: None,
            reentered_drop_outcome: None,
            os_drop_accepted: None,
            title_bar_host: None,
            app_context: Rc::new(crate::event_source::TreeAppContext::empty()),
            locale: None,
            locale_signal: crate::signal::Signal::new(None),
            frame_tick: crate::signal::Signal::new(0.0_f32),
            frame_tick_requested: std::rc::Rc::new(std::cell::Cell::new(false)),
            frame_tick_armed_by_subscribers: false,
            in_focus_dispatch: std::rc::Rc::new(std::cell::Cell::new(false)),
            a11y_update_requested: std::rc::Rc::new(std::cell::Cell::new(false)),
            access_object_owners: Vec::new(),
            deferred_announcements: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
            pending_wake_at: std::rc::Rc::new(std::cell::Cell::new(None)),
            pending_mount_actions: Vec::new(),
            pending_typing: Vec::new(),
            last_frame_time: None,
            close_window_requested: false,
            force_close_requested: false,
            pending_locale_request: None,
            pending_theme_request: None,
            pending_follow_system_request: false,
            pending_text_scale_request: None,
            at_version: crate::signal::Signal::new(0),
            announcer_polite: crate::announcer::Announcer::new(
                crate::announcer::Politeness::Polite,
            ),
            announcer_assertive: crate::announcer::Announcer::new(
                crate::announcer::Politeness::Assertive,
            ),
            announcer_ids: crate::announcer::AnnouncerIds::new(),
            announcement_ring: crate::accessibility::announcements::AnnouncementRing::new(),
            adapter_ids: crate::accessibility::adapter_ids::AdapterIds::new(),
            description_memory: Default::default(),
            access_action_handled: false,
            window_state: None,
            key_presses: Vec::new(),
            current_key: None,
        }
    }

    /// Construct an [`EventContext`]
    /// pre-populated with the tree's app-state registry, hosting
    /// `WindowState`, and a `&mut dyn WindowOps` handle so handlers
    /// can synchronously reach the multi-window API. Used by every
    /// dispatch site.
    pub(crate) fn make_event_context<'ops>(
        &self,
        ops: &'ops mut dyn crate::window::WindowOps,
    ) -> crate::widget::EventContext<'ops> {
        let drag_is_external = self.active_drag.as_ref().is_some_and(|d| d.is_external);
        // Read-only snapshot of tree query state that handlers may
        // need synchronously: the last pointer position and a
        // (content_id, bounds) slice of open overlays, both read by the
        // safe-triangle submenu hover gate, and the focused widget, read
        // by a container deciding whether a shortcut of its own should
        // yield to the widget the user is standing on.
        let overlay_snapshot: Vec<(
            crate::widget_id::WidgetId,
            teksilo_canvas::Rect,
            Option<teksilo_canvas::Point>,
        )> = self
            .overlay_manager
            .active_content_ids()
            .into_iter()
            .filter_map(|cid| {
                self.overlay_manager
                    .bounds_for_content(cid)
                    .map(|r| (cid, r, self.unexpired_safe_apex_for_content(cid)))
            })
            .collect();
        crate::widget::EventContext::new()
            .with_app_context(self.app_context.clone())
            .with_window_context(ops, self.window_state.clone())
            .with_drag_external(drag_is_external)
            .with_key_identity(self.current_key.map(|(identity, _)| identity))
            .with_query_snapshot(
                self.last_pointer_position(),
                overlay_snapshot,
                self.focused(),
            )
            .with_pointer_captor(self.current_pointer_capture())
            .with_layout_direction(self.layout_direction)
            .with_window_active(self.is_window_active())
            .with_screen_reader_state(self.screen_reader.get())
            .with_modal_open(self.overlay_manager.has_open_modal())
            .with_input_snapshot(self.current_input.clone())
            .with_touch_action(self.current_frozen_touch_action())
            .with_press(self.current_press_snapshot())
            .with_focus_dispatch_flag(self.in_focus_dispatch.clone())
    }

    /// Run a closure with a fresh [`EventContext`] anchored at this
    /// tree, then collect any pending operations queued through the
    /// context. Intents are dispatched before returning; modal requests,
    /// frame requests and idle callbacks are collected for the event loop.
    ///
    /// Used by the `teksilo-app` event-loop dispatcher to deliver
    /// async-result callbacks (file dialogs, future background
    /// tasks) on the main thread with full handler-equivalent
    /// semantics. There is no source widget for app-level events,
    /// so intents start at the window's [content root](Self::set_content_root)
    /// (or are silently dropped when the tree is empty). A callback that
    /// gives the user's command (a native menu item) sends it with
    /// [`EventContext::send_intent_from_focus`](crate::widget::EventContext::send_intent_from_focus)
    /// so that it starts at the focused widget, while its other effects stay
    /// anchored at the root.
    pub fn run_with_event_context<F>(&mut self, ops: &mut dyn crate::window::WindowOps, f: F)
    where
        F: FnOnce(&mut crate::widget::EventContext),
    {
        let anchor = self.intent_anchor();
        self.run_with_event_context_from(anchor, ops, f);
    }

    /// Record `id` as the widget the window's own root builder made, when
    /// the tree's first root is a wrapper around it (the debug inspector's
    /// shell, the toast host, any post-root hook). `teksilo-app` sets it as
    /// it builds the window.
    ///
    /// Intents with no source widget (app callbacks, a global shortcut or a
    /// native menu item with nothing focused, an intent routed from another
    /// tree with nothing focused) start there rather than at the wrapper: the walk up from the wrapper never reaches an action
    /// the app registered on its own root, which made such an action
    /// unreachable in every debug build that installed the inspector.
    #[doc(hidden)]
    pub fn set_content_root(&mut self, id: WidgetId) {
        self.content_root = Some(id);
    }

    /// Where an intent with no source widget starts its walk to the root:
    /// the [content root](Self::set_content_root) while it is in the tree,
    /// else the tree's first root. `None` for an empty tree.
    pub(crate) fn intent_anchor(&self) -> Option<WidgetId> {
        self.content_root
            .filter(|&id| self.arena.get(id).is_some())
            .or_else(|| self.arena.roots().first().copied())
    }

    fn run_with_event_context_from<F>(
        &mut self,
        anchor: Option<WidgetId>,
        ops: &mut dyn crate::window::WindowOps,
        f: F,
    ) where
        F: FnOnce(&mut crate::widget::EventContext),
    {
        let mut ctx = self.make_event_context(ops);
        f(&mut ctx);
        if let Some(anchor_id) = anchor {
            self.collect_from_ctx(ctx, anchor_id);
            // App callbacks (including close guards) have no enclosing input
            // dispatch to drain this queue. Waiting for another key or pointer
            // event can leave a vetoed close with no confirmation dialog.
            self.drain_pending_intents(ops);
        } else {
            // Empty tree — nothing to anchor intents on. Drop ctx;
            // its only side effects (frame requests, cursor) are
            // not meaningful for an empty tree.
            drop(ctx);
        }
    }

    /// Enqueue a one-shot action to run with a real
    /// [`EventContext`] after the current build,
    /// once the tree is mounted under its window. Used via
    /// [`BuildContext::run_after_mount`](crate::BuildContext::run_after_mount). Drained by
    /// [`Self::run_mount_actions`].
    pub(crate) fn queue_mount_action(
        &mut self,
        action: Box<dyn FnOnce(&mut crate::widget::EventContext)>,
    ) {
        self.pending_mount_actions.push(action);
    }

    /// See [`BuildContext::type_over_after_mount`](crate::BuildContext::type_over_after_mount).
    pub(crate) fn queue_typing(&mut self, within: WidgetId, keys: Rc<RefCell<Vec<WidgetEvent>>>) {
        self.pending_typing.push((within, keys));
    }

    /// Give the keys kept for an editor to the widget that has the focus, when
    /// it is inside the subtree they were kept for; drop them otherwise.
    pub(crate) fn deliver_pending_typing(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let pending = std::mem::take(&mut self.pending_typing);
        if pending.is_empty() {
            return;
        }
        let mut keys = Vec::new();
        for (within, kept) in &pending {
            let inside = self
                .focused()
                .is_some_and(|f| f == *within || self.is_descendant_of(f, *within));
            if inside {
                keys.append(&mut kept.borrow_mut());
            }
        }
        // Before the keys go: one of them may open the next editor.
        for (_, kept) in pending {
            kept.borrow_mut().clear();
        }
        if keys.is_empty() {
            return;
        }
        if let Some(surface) = self.text_surfaces.focused() {
            surface.select_all();
        }
        // The release of each key belongs to the widget that had its press, as
        // if it had not been given again.
        let presses = self.key_presses.clone();
        for key in keys {
            self.dispatch_event_with_ops(key, &mut *ops);
        }
        self.key_presses = presses;
    }

    /// Whether any post-mount actions are waiting to run.
    pub fn has_pending_mount_actions(&self) -> bool {
        !self.pending_mount_actions.is_empty() || !self.pending_typing.is_empty()
    }

    /// Drain and run every queued post-mount action with a fresh
    /// [`EventContext`] built over `ops`. The app
    /// loop calls this each iteration with a real `WindowOps` sink (so
    /// `ctx.parent_window_handle()` resolves); headless tests call it with a
    /// `NoopWindowOps`. Actions enqueued *by* an action (rare) are left for the
    /// next drain rather than run re-entrantly.
    pub fn run_mount_actions(&mut self, ops: &mut dyn crate::window::WindowOps) {
        if !self.pending_mount_actions.is_empty() {
            let actions = std::mem::take(&mut self.pending_mount_actions);
            self.run_with_event_context(ops, move |ctx| {
                for action in actions {
                    action(ctx);
                }
            });
        }
        self.deliver_pending_typing(ops);
    }

    /// Attach the [`WindowState`](crate::window::WindowState) for this
    /// tree's hosting window. Called by `WindowManager::create_window`.
    pub fn set_window_state(&mut self, state: crate::window::WindowState) {
        self.window_state = Some(state);
    }

    pub fn window_state(&self) -> Option<&crate::window::WindowState> {
        self.window_state.as_ref()
    }

    /// The window's title as its accessible name: `None` without a window
    /// state or with a blank title, since a name that is empty is still a
    /// name to every adapter.
    pub(crate) fn window_title_for_accessibility(&self) -> Option<String> {
        let title = self.window_state.as_ref()?.title().get();
        (!title.trim().is_empty()).then_some(title)
    }

    /// Clone the shared "frame requested" flag. Widgets stash this
    /// in their state and call `.set(true)` from inside frame-tick
    /// closures to chain-request another frame without needing
    /// mutable access to the tree. See `RichTextEditor` for the
    /// canonical use (caret blink, drag-select auto-scroll).
    pub fn frame_request_handle(&self) -> std::rc::Rc<std::cell::Cell<bool>> {
        self.frame_tick_requested.clone()
    }

    /// Clone the shared wake-at deadline cell. Widgets stash this in
    /// their state and pass it to [`crate::wake::request_wake_at`] from
    /// frame-tick effects to schedule a one-shot deadline without keeping
    /// the event loop in `Poll` mode. Never write a deadline into the cell
    /// with `set(Some(..))`: the cell is shared by every timer in the
    /// window, and a later deadline written that way drops an earlier
    /// one. See [`crate::wake`]. On the next `layout()` at or past the deadline,
    /// the tree auto-arms `frame_tick_requested` so the effect runs on
    /// the wake-up pass. Canonical use: the rich text editor's caret
    /// blink schedules a 500 ms wake instead of pumping every frame.
    pub fn wake_at_handle(&self) -> std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>> {
        self.pending_wake_at.clone()
    }

    /// Schedule a one-shot frame wake at `at`. Merges with any existing
    /// deadline — keeps the earlier instant so the most urgent wake
    /// wins.
    pub fn request_wake_at(&self, at: std::time::Instant) {
        crate::wake::request_wake_at(&self.pending_wake_at, at);
    }

    /// The per-frame delta-seconds signal. Observers fire **only on frames
    /// the tree was asked to pump** via [`request_frame`](Self::request_frame);
    /// merely observing the signal does not keep the event loop awake.
    /// See `BuildContext::frame_tick` for widget-side access and
    /// `BuildContext::request_frame` for the opt-in request side.
    pub fn frame_tick(&self) -> crate::signal::Signal<f32> {
        self.frame_tick.clone()
    }

    /// Ask the tree to pump exactly one more frame. `needs_redraw()`
    /// returns true until the request is consumed by the next
    /// `layout()` call, which fires the per-frame tick signal and
    /// clears the flag. Observers that still need more frames (drag
    /// auto-scroll, caret blink, pending document events) must call
    /// `request_frame()` again from inside their tick closure.
    ///
    /// Takes `&self` on purpose: widget handlers and per-frame effects
    /// receive a shared reference to the tree via `EventContext` /
    /// `BuildContext`, and the request flag is a `Cell` specifically so
    /// those shared paths can toggle it without ceremony.
    pub fn request_frame(&self) {
        self.frame_tick_requested.set(true);
    }

    /// Request that the AccessKit tree be re-walked on the next
    /// [`sync_accessibility`](Self::sync_accessibility). Takes `&self` (the
    /// flag is a `Cell`) so handlers and `build()` closures reaching the tree
    /// through a shared reference can request a re-walk without `&mut` access.
    /// The drain at the top of `sync_accessibility` flips `a11y_dirty`.
    pub fn request_accessibility_update(&self) {
        self.a11y_update_requested.set(true);
    }

    /// Speak `message` to the screen reader, politely.
    ///
    /// For anything the user needs told that is not the name of a widget: a
    /// completed action, a changed count, the result of an undo. The message is
    /// delivered on the next two accessibility syncs, which this schedules.
    ///
    /// Prefer `EventContext::announce` inside a handler and
    /// `BuildContext::announce` inside a build; this is the tree-level entry
    /// point both of those reach.
    ///
    /// Takes `impl Into<String>`, so `tr!(…)` works directly. See
    /// [`crate::announcer`] for why it is a `String` and not a
    /// `LocalizedString`, and for why an announcement beside a `Toast` says
    /// everything twice.
    pub fn announce(&mut self, message: impl Into<String>) {
        self.announce_with(message, crate::announcer::Politeness::Polite);
    }

    /// Speak `message` to the screen reader at the given urgency.
    ///
    /// [`Politeness::Assertive`](crate::announcer::Politeness::Assertive)
    /// interrupts whatever is being spoken; reserve it for something the user
    /// must not miss and cannot recover by re-reading the screen.
    pub fn announce_with(
        &mut self,
        message: impl Into<String>,
        politeness: crate::announcer::Politeness,
    ) {
        match politeness {
            crate::announcer::Politeness::Polite => self.announcer_polite.push(message.into()),
            crate::announcer::Politeness::Assertive => {
                self.announcer_assertive.push(message.into())
            }
        }
        // A message is put in the tree by a sync, and a sync only happens on
        // a frame. Without both of these a message queued from a handler that
        // changed nothing visible would sit unspoken until something else
        // happened to redraw.
        self.request_accessibility_update();
        self.request_frame();
    }

    /// A handle that speaks to the screen reader from code that holds no
    /// context. See [`AnnouncerHandle`](crate::announcer::AnnouncerHandle).
    pub fn announcer_handle(&self) -> crate::announcer::AnnouncerHandle {
        crate::announcer::AnnouncerHandle::new(
            self.deferred_announcements.clone(),
            self.a11y_update_requested.clone(),
            self.frame_tick_requested.clone(),
        )
    }

    /// Clone the shared "accessibility re-walk requested" flag, for the same
    /// stash-and-toggle pattern as [`frame_request_handle`](Self::frame_request_handle).
    pub fn a11y_request_handle(&self) -> std::rc::Rc<std::cell::Cell<bool>> {
        self.a11y_update_requested.clone()
    }

    /// Whether the next `layout()` will fire the per-frame tick: a frame
    /// was requested, or a render painted a frame-tick subscriber's owner
    /// and re-armed the chain. Exposed for tests and for the event-loop
    /// driver that decides when to schedule the next wake-up; *when* that
    /// frame is due is [`frame_tick_deadline`](Self::frame_tick_deadline).
    pub fn frame_requested(&self) -> bool {
        self.frame_tick_requested.get() || self.frame_tick_armed_by_subscribers
    }

    /// Consume both reasons for a frame tick at once, returning whether
    /// there was one. Every path that fires `frame_tick` goes through here,
    /// so neither flag can outlive the tick it asked for.
    pub(crate) fn take_frame_tick_request(&mut self) -> bool {
        let requested = self.frame_tick_requested.replace(false);
        let armed = std::mem::take(&mut self.frame_tick_armed_by_subscribers);
        requested || armed
    }

    /// The next wake-up deadline for the per-frame-effect path, or
    /// `None` when no per-frame effect is armed.
    ///
    /// This is the **60 Hz cap** for continuous per-frame animations
    /// (`Pulse`, caret blink, drag auto-scroll, `--cycle` drivers). The
    /// per-frame-effect path used to force `ControlFlow::Poll`, which
    /// free-runs at the display's refresh rate — so on a 300 Hz panel a
    /// single `Pulse`/`Cycle` rendered at 300 fps (measured ~45 % CPU) for
    /// motion that looks identical at 60 fps. Routing it through a fixed
    /// 16.667 ms deadline (folded into
    /// [`next_timer_deadline`](Self::next_timer_deadline)) makes it pace at
    /// 60 Hz regardless of refresh rate, matching the signal-tween
    /// [`AnimationScheduler`](crate::animation::AnimationScheduler) and
    /// shader-quad [`AnimatedQuadRegistry`](crate::animated_quad::AnimatedQuadRegistry),
    /// which already share the same interval.
    ///
    /// A **throttled** subscriber (registered via
    /// [`FrameTickScheduler::subscribe_throttled`](crate::frame_tick_scheduler::FrameTickScheduler::subscribe_throttled),
    /// e.g. `Cycle`, whose visible child only changes once per period)
    /// stretches the wait for **its own** tick to its interval: the loop
    /// then sleeps to the period instead of rendering identical 60 fps
    /// frames in between. The interval for the subscribers' re-arm is the
    /// **minimum across all currently-visible subscribers**, so a `Cycle`
    /// next to a `Pulse` still ticks at 60 Hz while a lone `Cycle` sleeps to
    /// its period.
    ///
    /// A frame asked for through [`request_frame`](Self::request_frame) or
    /// [`frame_request_handle`](Self::frame_request_handle) is due at 60 Hz
    /// whatever subscribers are visible, and the earlier of the two
    /// deadlines wins. The announcer, a caret, a drag auto-scroll and the
    /// bootstrap frame of a new subscription all ask that way, and none of
    /// them can be made to wait on somebody else's clock: an announcement
    /// queued behind a once-a-minute clock was spoken a minute late, or at
    /// the user's next key press.
    ///
    /// Paces from `last_frame_time` so the cadence is drift-free; before
    /// the first render it fires on the next loop turn.
    pub fn frame_tick_deadline(&self) -> Option<std::time::Instant> {
        const DEFAULT_INTERVAL: std::time::Duration = std::time::Duration::from_micros(16_667);
        // Each reason for a frame brings its own pace. A subscriber re-arm
        // with no visible subscriber left keeps the 60 Hz fallback, so the
        // one frame that finds nothing to re-arm still runs and the flag
        // does not linger.
        let requested = self.frame_tick_requested.get().then_some(DEFAULT_INTERVAL);
        let subscribed = self.frame_tick_armed_by_subscribers.then(|| {
            self.frame_tick_scheduler
                .min_visible_interval(&self.arena, self.paint_epoch)
                .unwrap_or(DEFAULT_INTERVAL)
        });
        let interval = requested.into_iter().chain(subscribed).min()?;
        Some(match self.last_frame_time {
            Some(prev) => prev + interval,
            None => std::time::Instant::now(),
        })
    }

    /// Subscribe `owner` to the per-frame-effect scheduler. The
    /// returned [`FrameTickSubscription`](crate::frame_tick_scheduler::FrameTickSubscription)
    /// is an RAII guard — drop it (typically by replacing the field on
    /// the owning widget on rebuild, or letting the widget's `Drop`
    /// run) to remove the subscription. While the guard is alive, the
    /// tree will keep re-arming the frame tick after every render
    /// in which `owner` was painted, and stop on frames where it
    /// wasn't — so a subscribed widget hidden inside a non-selected
    /// `Switcher` branch contributes zero idle frames.
    ///
    /// Apps should not call this directly — use
    /// [`BuildContext::subscribe_frame_tick`](crate::build_context::BuildContext::subscribe_frame_tick)
    /// from inside `Widget::build`.
    pub fn subscribe_frame_tick(
        &self,
        owner: WidgetId,
    ) -> crate::frame_tick_scheduler::FrameTickSubscription {
        self.frame_tick_scheduler.subscribe(owner)
    }

    /// Like [`subscribe_frame_tick`](Self::subscribe_frame_tick), but the
    /// owner only needs to wake **at most once per `interval`** while
    /// visible. Same visibility gate; between wakes the event loop sleeps
    /// to the interval deadline instead of rendering identical 60 fps
    /// frames. Use for effects whose visible output changes far less often
    /// than 60 Hz — e.g. `Cycle`'s once-per-period index advance.
    ///
    /// Apps should not call this directly — use
    /// [`BuildContext::subscribe_frame_tick_throttled`](crate::build_context::BuildContext::subscribe_frame_tick_throttled)
    /// from inside `Widget::build`.
    pub fn subscribe_frame_tick_throttled(
        &self,
        owner: WidgetId,
        interval: std::time::Duration,
    ) -> crate::frame_tick_scheduler::FrameTickSubscription {
        self.frame_tick_scheduler
            .subscribe_throttled(owner, interval)
    }

    /// Advance the frame tick signal when (and only when) a frame was
    /// requested. Called by `layout()` before the scheduler tick so the
    /// per-frame observers fire on the same frame they asked for.
    pub(crate) fn advance_frame_tick(&mut self, now: std::time::Instant) {
        if !self.take_frame_tick_request() {
            self.last_frame_time = Some(now);
            return;
        }
        let delta = match self.last_frame_time {
            Some(prev) => {
                let d = now.saturating_duration_since(prev).as_secs_f32();
                // Clamp absurd deltas (pause/breakpoint) so observers never see a spike.
                d.clamp(0.0, 0.1)
            }
            None => 0.0,
        };
        self.last_frame_time = Some(now);
        self.frame_tick.set(delta);
    }

    /// Replace the per-tree app context. Called by `teksilo-app` when
    /// constructing a window so the widget tree can reach the registered
    /// event source adapter and post subscription events through the
    /// event-loop proxy.
    pub fn set_app_context(&mut self, app_context: Rc<crate::event_source::TreeAppContext>) {
        self.app_context = app_context;
    }

    /// Get the per-tree app context. Used by `BuildContext::subscribe_event`
    /// and by the event-loop handler when dispatching incoming
    /// `AppEvent::SubscriptionEvent`.
    pub fn app_context(&self) -> &Rc<crate::event_source::TreeAppContext> {
        &self.app_context
    }

    /// Switch the tree-level locale at runtime.
    ///
    /// Updates `locale_signal` (a reactive `Signal<Option<String>>`) and marks
    /// all widgets dirty for relayout and repaint. Widgets are **not** rebuilt:
    /// per-string reactivity flows through `LocalizedString::to_signal()` which
    /// observes the teksilo-i18n manager, and anything else that depends on the
    /// tree-level locale can bind to `locale_signal()`.
    pub fn set_locale(&mut self, locale: String) {
        if self.locale.as_deref() == Some(locale.as_str()) {
            return;
        }
        let new = Some(locale);
        self.locale = new.clone();
        self.locale_signal.set(new);
        self.arena.mark_all_dirty();
    }

    /// Currently active locale identifier, if any.
    pub fn locale(&self) -> Option<&str> {
        self.locale.as_deref()
    }

    /// Reactive handle on the current locale. Mirrors `locale()` but updates
    /// observers when `set_locale` is called.
    pub fn locale_signal(&self) -> &crate::signal::Signal<Option<String>> {
        &self.locale_signal
    }

    fn pointer_inside_overlay_region(
        &self,
        overlay_id: crate::overlay::OverlayId,
        position: Point,
    ) -> bool {
        let Some(overlay) = self
            .overlay_manager
            .stack
            .iter()
            .find(|overlay| overlay.id == overlay_id)
        else {
            return false;
        };

        if self.arena.is_active(overlay.anchor)
            && self.arena.window_bounds(overlay.anchor).contains(position)
        {
            return true;
        }

        self.overlay_manager.stack.iter().any(|candidate| {
            (candidate.id == overlay_id
                || self
                    .overlay_manager
                    .is_descendant_of(candidate.id, overlay_id))
                && candidate.bounds.contains(position)
        })
    }

    /// Whether the overlay's safe region is armed and still within
    /// [`SAFE_REGION_BUDGET`](crate::overlay::SAFE_REGION_BUDGET).
    ///
    /// Both clocks are consulted and either expiring is enough: the real
    /// one drives a running app, the simulated one drives headless tests
    /// (`advance_time`), and an overlay armed in one and aged in the
    /// other must still expire.
    fn safe_region_unexpired(
        &self,
        overlay_id: crate::overlay::OverlayId,
        real_now: std::time::Instant,
        sim_now: std::time::Instant,
    ) -> bool {
        let Some(overlay) = self
            .overlay_manager
            .stack
            .iter()
            .find(|overlay| overlay.id == overlay_id)
        else {
            return false;
        };
        if overlay.safe_apex.is_none() {
            return false;
        }
        let budget = crate::overlay::SAFE_REGION_BUDGET;
        let real_ok = overlay
            .safe_apex_started_real
            .is_none_or(|started| real_now.saturating_duration_since(started) < budget);
        let sim_ok = overlay
            .safe_apex_started_sim
            .is_none_or(|started| sim_now.saturating_duration_since(started) < budget);
        real_ok && sim_ok
    }

    /// The armed safe-triangle apex of the overlay rooted at
    /// `content_id`, or `None` when no region is armed or its budget is
    /// spent.
    ///
    /// This is the form the per-dispatch `EventContext` snapshot carries,
    /// because a widget asking "is a traversal toward that submenu still
    /// live?" must get the same answer the dismissal path acts on — an
    /// unfiltered apex outlives the region by up to a frame and makes a
    /// sibling row stand aside for a submenu the framework has already
    /// stopped protecting.
    fn unexpired_safe_apex_for_content(
        &self,
        content_id: crate::widget_id::WidgetId,
    ) -> Option<teksilo_canvas::Point> {
        // Cheap short-circuit first: nothing is armed in the common case,
        // and this runs once per node per pointer dispatch.
        let apex = self.overlay_manager.safe_apex_for_content(content_id)?;
        let id = self.overlay_manager.find_by_content(content_id)?;
        self.safe_region_unexpired(id, std::time::Instant::now(), self.sim_clock)
            .then_some(apex)
    }

    fn update_pointer_leave_overlays(
        &mut self,
        position: Point,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let overlay_ids: Vec<crate::overlay::OverlayId> = self
            .overlay_manager
            .stack
            .iter()
            .filter(|overlay| {
                matches!(
                    overlay.dismiss,
                    crate::overlay::DismissBehavior::PointerLeave { .. }
                )
            })
            .map(|overlay| overlay.id)
            .collect();

        let real_now = std::time::Instant::now();
        let sim_now = self.sim_clock;

        for overlay_id in overlay_ids {
            let inside = self.pointer_inside_overlay_region(overlay_id, position);
            // A pointer travelling the safe triangle toward this overlay
            // is still "inside" as far as dismissal is concerned — that
            // is the whole point of the triangle. Without this the
            // grace period runs for the entire diagonal and closes the
            // submenu mid-flight, no matter what the hover handlers do.
            // See `overlay::safe_triangle`.
            let armed = self.safe_region_unexpired(overlay_id, real_now, sim_now);
            let travelling = !inside
                && armed
                && self
                    .overlay_manager
                    .point_in_safe_region(overlay_id, position);
            // Arrived, or returned to the trigger row: the traversal is
            // over and the ordinary rules apply again.
            //
            // Straying out of the cone deliberately does NOT disarm. The
            // cone is a needle at its apex — the first sample after the
            // pointer leaves the trigger row is a pixel or two away, so
            // whether it lands inside is one quantized step's direction
            // rather than the user's intent. Disarming there made that
            // sample final, because a region is only ever armed as the
            // pointer leaves the row and the pointer has already left:
            // nothing could re-arm it. Keeping it armed makes the cone a
            // per-sample hold that the grace below re-evaluates instead,
            // so a wobble mid-diagonal costs nothing while a real change
            // of mind still closes the submenu one close-delay later. The
            // budget is what retires a region for good; the frame pass
            // spends it even for a pointer that stopped moving entirely.
            if armed && inside {
                self.overlay_manager.clear_safe_region(overlay_id);
            }
            if let Some(overlay) = self
                .overlay_manager
                .stack
                .iter_mut()
                .find(|overlay| overlay.id == overlay_id)
            {
                if inside || travelling {
                    overlay.pointer_leave_started_real = None;
                    overlay.pointer_leave_started_sim = None;
                } else if overlay.pointer_leave_started_real.is_none() {
                    overlay.pointer_leave_started_real = Some(real_now);
                    overlay.pointer_leave_started_sim = Some(sim_now);
                    self.arena.mark_needs_paint(overlay.anchor);
                }
            }
        }

        self.process_pointer_leave_overlays_real(&mut *ops);
    }

    fn process_pointer_leave_overlays(&mut self) {
        let sim_now = self.sim_clock;
        let mut noop = crate::window::NoopWindowOps;
        self.process_pointer_leave_overlays_impl(
            |overlay| {
                overlay
                    .pointer_leave_started_sim
                    .map(|started| sim_now.saturating_duration_since(started))
            },
            &mut noop,
        );
    }

    fn process_pointer_leave_overlays_real(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let real_now = std::time::Instant::now();
        self.process_pointer_leave_overlays_impl(
            |overlay| {
                overlay
                    .pointer_leave_started_real
                    .map(|started| real_now.saturating_duration_since(started))
            },
            &mut *ops,
        );
    }

    fn process_auto_dismiss_overlays(&mut self) {
        let sim_now = self.sim_clock;
        let mut noop = crate::window::NoopWindowOps;
        self.process_auto_dismiss_overlays_impl(
            |overlay| {
                overlay
                    .auto_dismiss_after
                    .map(|_| sim_now.saturating_duration_since(overlay.shown_at_sim))
            },
            &mut noop,
        );
    }

    fn process_auto_dismiss_overlays_real(&mut self, ops: &mut dyn crate::window::WindowOps) {
        let real_now = std::time::Instant::now();
        self.process_auto_dismiss_overlays_impl(
            |overlay| {
                overlay
                    .auto_dismiss_after
                    .map(|_| real_now.saturating_duration_since(overlay.shown_at_real))
            },
            &mut *ops,
        );
    }

    /// Drain overlays whose fade-out tween has completed (set up by
    /// `OverlayRequest::with_fade`). Parks the content as the normal
    /// dismiss path does, and hands focus back only when that leaves it
    /// nowhere ([`restore_focus_left_behind`](Self::restore_focus_left_behind)):
    /// the dismissal that started the fade may have meant to leave focus
    /// alone, and the user may have moved it on since; called once per layout pass
    /// after `process_auto_dismiss_overlays_real` so an overlay that
    /// hits its auto-dismiss deadline kicks off its fade-out tween
    /// in the same pass.
    pub(crate) fn process_overlay_fade_dismissals_real(
        &mut self,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let now = std::time::Instant::now();
        let mark = self.dismissal_mark();
        let pending = self.overlay_manager.process_pending_fade_dismissals(now);
        for (_id, dismissed, focus_restore) in pending {
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.restore_focus_left_behind(focus_restore, mark, &mut *ops);
        }
    }

    /// Sim-clock variant for headless tests. Same shape as
    /// [`process_overlay_fade_dismissals_real`](Self::process_overlay_fade_dismissals_real)
    /// but reads `dismissing_started_sim`.
    pub(crate) fn process_overlay_fade_dismissals_sim(&mut self) {
        let mut noop = crate::window::NoopWindowOps;
        let mark = self.dismissal_mark();
        let pending = self
            .overlay_manager
            .process_pending_fade_dismissals_sim(self.sim_clock);
        for (_id, dismissed, focus_restore) in pending {
            self.dormant_dismissed_content(&dismissed, &mut noop);
            self.restore_focus_left_behind(focus_restore, mark, &mut noop);
        }
    }

    /// Hand focus to `restore` after an overlay has gone of its own accord
    /// (its auto-dismiss timer ran out, or its fade-out ended), but only when
    /// focus is left nowhere: the overlay held it and
    /// [`dormant_dismissed_content`](Self::dormant_dismissed_content) has just
    /// taken it away with the content, or nothing held it. Focus the user has
    /// moved elsewhere since the overlay opened stays where they put it. A tip
    /// that focus summoned holds its anchor as `restore`, and restoring that
    /// whatever held focus sent a reader who had Tabbed on back to the control
    /// they had just left. When `restore` cannot take focus, the fallback
    /// chain of `return_focus_after_dismissal` runs, under the same rule.
    fn restore_focus_left_behind(
        &mut self,
        restore: Option<WidgetId>,
        mark: focus_fallback_impl::DismissMark,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        if self.focus_left_nowhere() {
            self.return_focus_after_dismissal(restore, mark, ops);
        }
    }

    fn process_auto_dismiss_overlays_impl(
        &mut self,
        elapsed_fn: impl Fn(&crate::overlay::ActiveOverlay) -> Option<std::time::Duration>,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        let mut to_dismiss = Vec::new();

        for overlay in self.overlay_manager.stack.iter().rev() {
            let Some(delay) = overlay.auto_dismiss_after else {
                continue;
            };

            if to_dismiss
                .iter()
                .any(|ancestor| self.overlay_manager.is_descendant_of(overlay.id, *ancestor))
            {
                continue;
            }

            if let Some(elapsed) = elapsed_fn(overlay)
                && elapsed >= delay
            {
                to_dismiss.push(overlay.id);
            }
        }

        for overlay_id in to_dismiss {
            let mark = self.dismissal_mark();
            let (dismissed, focus_restore) =
                self.overlay_manager.dismiss_with_focus_restore(overlay_id);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.restore_focus_left_behind(focus_restore, mark, &mut *ops);
        }
    }

    fn process_pointer_leave_overlays_impl(
        &mut self,
        elapsed_fn: impl Fn(&crate::overlay::ActiveOverlay) -> Option<std::time::Duration>,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // Retire safe regions whose budget is spent. `update_pointer_leave_overlays`
        // does this too, but only when the pointer moves — and a pointer parked
        // inside the cone generates no moves at all, so without this pass the
        // submenu would stay open indefinitely. Expiring here also starts the
        // ordinary grace, so the overlay closes `delay` later exactly as if the
        // triangle had never been armed.
        let real_now = std::time::Instant::now();
        let sim_now = self.sim_clock;
        let expired: Vec<crate::overlay::OverlayId> = self
            .overlay_manager
            .stack
            .iter()
            .filter(|overlay| overlay.safe_apex.is_some())
            .map(|overlay| overlay.id)
            .filter(|id| !self.safe_region_unexpired(*id, real_now, sim_now))
            .collect();
        let budget = crate::overlay::SAFE_REGION_BUDGET;
        for id in expired {
            if let Some(overlay) = self
                .overlay_manager
                .stack
                .iter_mut()
                .find(|overlay| overlay.id == id)
                && overlay.pointer_leave_started_real.is_none()
            {
                // Backdate to the instant the budget ran out: the
                // pointer stopped counting as "inside" then, not when a
                // frame got around to noticing. Otherwise the grace
                // silently restarts from zero and the total wait
                // depends on the frame rate.
                let backdate = |started: Option<std::time::Instant>, now: std::time::Instant| {
                    started
                        .and_then(|s| s.checked_add(budget))
                        .map(|deadline| deadline.min(now))
                        .unwrap_or(now)
                };
                overlay.pointer_leave_started_real =
                    Some(backdate(overlay.safe_apex_started_real, real_now));
                overlay.pointer_leave_started_sim =
                    Some(backdate(overlay.safe_apex_started_sim, sim_now));
            }
            self.overlay_manager.clear_safe_region(id);
        }

        let mut to_dismiss = Vec::new();

        for overlay in self.overlay_manager.stack.iter().rev() {
            let crate::overlay::DismissBehavior::PointerLeave { delay } = overlay.dismiss else {
                continue;
            };

            if to_dismiss
                .iter()
                .any(|ancestor| self.overlay_manager.is_descendant_of(overlay.id, *ancestor))
            {
                continue;
            }

            if let Some(elapsed) = elapsed_fn(overlay)
                && elapsed >= delay
            {
                to_dismiss.push(overlay.id);
            }
        }

        for overlay_id in to_dismiss {
            let mark = self.dismissal_mark();
            let (dismissed, focus_restore) =
                self.overlay_manager.dismiss_with_focus_restore(overlay_id);
            self.dormant_dismissed_content(&dismissed, &mut *ops);
            self.return_focus_after_dismissal(focus_restore, mark, &mut *ops);
        }
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        // Update both the cached `Theme` AND the reactive
        // `theme_signal` — widgets that observe the signal (e.g.
        // `TextInputField` resetting the rich-text engine's default
        // text colour) would otherwise see the constructor's
        // `presets::intui::light()` initial value forever, even when
        // `TeksiloAppBuilder.theme(crate::presets::intui::dark())` was used.
        // `set_theme` already does this; `with_theme` was the
        // builder-time analogue that forgot to keep them aligned.
        self.theme = theme.clone();
        self.theme_signal.set(theme);
        self.recompute_effective_theme();
        self
    }

    pub fn with_text_backend(
        mut self,
        backend: Rc<RefCell<dyn teksilo_canvas::TextBackend>>,
    ) -> Self {
        self.text_backend = Some(backend);
        self
    }

    /// Attach a platform host for custom window chrome. Set by the
    /// `WindowManager` when the application opts in via
    /// `WindowConfig::custom_chrome(true)`. Widgets like `TitleBar` retrieve
    /// it from inside the root-builder closure via [`Self::title_bar_host`].
    pub fn with_title_bar_host(mut self, host: Rc<dyn crate::PlatformTitleBarHost>) -> Self {
        self.title_bar_host = Some(host);
        self
    }

    pub fn set_title_bar_host(&mut self, host: Rc<dyn crate::PlatformTitleBarHost>) {
        self.title_bar_host = Some(host);
    }

    /// Get the platform title bar host, if one was attached. Returns `None`
    /// when the application did not opt into custom chrome, or when the
    /// platform does not support it (X11 without an EWMH-capable window
    /// manager, or a headless build).
    pub fn title_bar_host(&self) -> Option<Rc<dyn crate::PlatformTitleBarHost>> {
        self.title_bar_host.clone()
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Reactive handle on the current theme. Updates fire when `set_theme`
    /// is called; widgets that want theme-derived values to stay live should
    /// build derived signals via `theme_signal.map(...)` or combine with
    /// other inputs using `.zip(...)`.
    pub fn theme_signal(&self) -> &crate::signal::Signal<Theme> {
        &self.theme_signal
    }

    /// Whether any widget needs layout or paint (i.e., a redraw would be useful).
    ///
    /// Uses `has_running` rather than `has_active` so that animations
    /// parked by the window-inactive gate stop forcing the event loop
    /// into `ControlFlow::WaitUntil`. Without this, an unfocused window
    /// would still wake at the animation frame interval and the
    /// pause would save nothing. Both the signal scheduler AND the
    /// shader-driven animated-quad registry are consulted — a
    /// ProgressBar::indeterminate whose widget has no pending paint
    /// dirt still needs the loop to keep waking at the animation
    /// frame interval so its phase advances.
    pub fn needs_redraw(&self) -> bool {
        self.arena.any_needs_layout()
            || self.arena.any_needs_paint()
            || self.animation_scheduler.has_running()
            || self.animated_quads.has_running()
            || self.frame_requested()
    }

    /// Whether a tree that is never painted has a logic frame to run now
    /// (`now` on the real clock): reactive work to reconcile, a node to lay
    /// out, an idle callback, or a [timer](Self::next_unpainted_deadline)
    /// due. Unlike [`needs_render`](Self::needs_render), which such a tree
    /// always reports, it turns false once a frame has run.
    pub fn needs_logic_frame(&self, now: std::time::Instant) -> bool {
        self.needs_reconcile()
            || self.arena.any_needs_layout()
            || self.has_idle_work()
            || self
                .next_unpainted_deadline()
                .is_some_and(|deadline| deadline <= now)
    }

    /// Whether a handler asked for something the application layer carries
    /// out after the dispatch: a locale, a theme, following the system
    /// theme, a text scale, a close, a modal to present or dismiss, or a
    /// mount action to run. A tree whose handlers run outside a window event
    /// tells the event loop this way that a drain is owed.
    pub fn has_pending_app_requests(&self) -> bool {
        self.has_pending_dispatch_requests() || self.has_pending_mount_actions()
    }

    /// [`has_pending_app_requests`](Self::has_pending_app_requests) less the
    /// mount actions, which a window blocked by a modal keeps queued on
    /// purpose until the modal closes.
    pub fn has_pending_dispatch_requests(&self) -> bool {
        self.pending_locale_request.is_some()
            || self.pending_theme_request.is_some()
            || self.pending_follow_system_request
            || self.pending_text_scale_request.is_some()
            || self.close_window_requested
            || self.force_close_requested
            || !self.pending_modal_requests.is_empty()
            || self.pending_modal_dismissal
    }

    /// Whether a render pass is needed (any widget needs layout or paint).
    pub fn needs_render(&self) -> bool {
        self.arena.any_needs_layout() || self.arena.any_needs_paint()
    }

    /// Whether the next layout pass changes which widgets exist, which are
    /// active or which one has focus, so an event dispatched before it would
    /// reach the wrong widget:
    ///
    /// - a focus request waits for a dormant target to wake (see
    ///   [`focus`](Self::focus)): until a pass runs, keys go to the widget
    ///   focused before it;
    /// - an `ensure_widget_visible` request waits for a hidden target to wake:
    ///   only a pass decides it, and a pass that came later, for an unrelated
    ///   reason, would find the target shown by then and scroll to it long
    ///   after the user asked; until a pass runs, a wheel or a click lands on
    ///   the content the scroll container shows before the reveal;
    /// - an active widget was marked for a rebuild since the last pass: until
    ///   then its old children take the events;
    /// - a rebuild the last pass held back for a pointer capture
    ///   ([`captures_defer_rebuilds`](Self::captures_defer_rebuilds)) can go
    ///   ahead, the capture being over: the release must not leave the next
    ///   click on the old children;
    /// - a binding flush ([`reconcile`](Self::reconcile)) found a
    ///   `visible_when` gate that disagrees with its node: a node to park,
    ///   still active and focusable until then, or one to wake under an
    ///   active parent;
    /// - the focused control has become disabled, unless the last pass
    ///   found nowhere to send focus and no enabled state has changed since:
    ///   until a pass hands focus on, a key reaches the disabled control,
    ///   which refuses it.
    ///
    /// Paint and relayout marks are not in it. Until the pass, the widgets
    /// and the focus stay as they are, and hit-testing uses the geometry on
    /// screen, which is what the user aimed at. Asking reads a few fields,
    /// compares two counters, scans the live pointers for a capture and
    /// asks whether the focused widget is enabled (a walk up its ancestors):
    /// no arena walk. A layout pass settles every term, or, for a deferred
    /// rebuild under a capture and a focus with nowhere to go, records why it
    /// could not, so none of them asks for a layout per event.
    #[doc(hidden)]
    pub fn needs_structural_layout(&self) -> bool {
        self.pending_focus_request.is_some()
            || !self.pending_widget_reveals.is_empty()
            || self.activation_pending
            || self.arena.rebuild_marks() != self.rebuild_marks_laid_out
            || (self.rebuild_deferred && !self.captures_defer_rebuilds())
            || self.focus_waits_to_leave_a_disabled_control()
    }

    /// Whether a layout pass leaves a captured widget and its ancestors
    /// unrebuilt: some pointer holds a capture and no drag session owns the
    /// pointer. Rebuilding the captor would tear down the node the gesture's
    /// next move and its release are delivered to; a drag session routes by
    /// itself, so it does not need the guard.
    pub(crate) fn captures_defer_rebuilds(&self) -> bool {
        self.active_drag.is_none()
            && self
                .pointers
                .iter()
                .any(|entry| entry.captured_by.is_some())
    }

    /// Whether focus sits on an active control that has become disabled and
    /// a pass could move it on: a pass that found nowhere to send it recorded
    /// the widget in `disabled_focus_stays`.
    fn focus_waits_to_leave_a_disabled_control(&self) -> bool {
        self.focused.is_some_and(|focused| {
            self.disabled_focus_stays != Some(focused)
                && self.arena.is_active(focused)
                && !self.arena.is_enabled(focused)
        })
    }

    /// Whether this tree has reactive work that only [`reconcile`](Self::reconcile)
    /// or a `layout()` pass can turn into arena dirt, that is, whether
    /// reconciling it right now could change what
    /// [`needs_render`](Self::needs_render) reports.
    ///
    /// Read-only and cheap: `O(unique bound sources)` `u64` comparisons
    /// plus one peek per registered animated signal. No arena walk, no
    /// rebuilds, no geometry. Asking does not consume the answer, so it
    /// can be asked every dispatch.
    ///
    /// # Why this is exactly the right question, and no broader
    ///
    /// `teksilo_app::WindowManager::request_redraw_needing_render` exists
    /// for ONE case: a handler in window A wrote a `Signal` that window
    /// B's widgets also bind, and B — which never saw the event — must be
    /// reconciled before anyone can tell it needs repainting. Every OTHER
    /// thing `layout_with_ops` drives already has its own scheduling
    /// path and does not need this sweep:
    ///
    /// - tooltip dwell + sticky steps, delayed overlays, auto-dismiss,
    ///   overlay fades, the animation scheduler, animated quads,
    ///   gestures, `wake_at` and the 60 Hz frame tick are all timing
    ///   driven, and every one of them contributes to
    ///   [`next_timer_deadline`](Self::next_timer_deadline) — which
    ///   `request_redraw_due` polls to wake precisely the due windows;
    /// - drag ticks ask for the frame tick while the drop target has a tick
    ///   handler, so they too run on a deadline;
    /// - a handler that called `request_rebuild` marked the arena
    ///   directly, so `needs_render()` is already true without any
    ///   reconcile.
    ///
    /// So the two terms below are what the sweep uniquely covers:
    /// binding-registry staleness (the whole point), and a *pending*
    /// `animate_to` — which the scheduler has not started yet, so it
    /// contributes no deadline, and which only `process_pending_animations`
    /// (inside `reconcile` and `layout`) can promote into one. The second term is
    /// belt-and-braces: arming an animation also advances the signal's
    /// generation, so a bound animated signal is already covered by the
    /// first — but an animated signal registered without being bound
    /// would not be, and this makes that impossible to get wrong.
    pub fn needs_reconcile(&self) -> bool {
        self.binding_registry.any_dirty()
            || self
                .animated_values
                .iter()
                .any(AnimatedRegistration::has_pending_animation)
    }

    /// Register a `Signal<f32>` for animation support. The framework
    /// checks registered signals each frame for pending `animate_to`
    /// requests. Called automatically by `BuildContext::animated_signal()`
    /// — `owner` is `ctx.self_id()` of the widget whose `build()` created
    /// the signal. Used by the scheduler to pause/cancel animations when
    /// the owning widget is offscreen, dormant, or destroyed.
    pub fn register_animated_signal(
        &mut self,
        signal: &crate::signal::Signal<f32>,
        owner: WidgetId,
    ) {
        self.animated_values
            .retain(|registration| registration.is_alive());
        if let Some(existing) = self
            .animated_values
            .iter_mut()
            .find(|registration| registration.same_signal(signal))
        {
            // Signal may have been registered earlier with a placeholder
            // owner (e.g. a widget field constructed pre-build and
            // re-registered during build()) — prefer the latest owner.
            existing.owner = owner;
            return;
        }
        if let Some(weak_signal) = signal.weak_handle() {
            self.animated_values.push(AnimatedRegistration {
                weak: weak_signal,
                owner,
            });
        }
    }

    /// Whether any animation is currently running.
    pub fn has_active_animations(&self) -> bool {
        self.animation_scheduler.has_active()
    }

    /// Pick up pending `animate_to` requests from registered signals
    /// and start them on the animation scheduler.
    fn process_pending_animations(&mut self) {
        let now = self.animation_clock();
        self.process_pending_animations_at(now);
    }

    /// Pick up pending animations using the given time (for sim clock).
    fn process_pending_animations_at(&mut self, now: std::time::Instant) {
        let mut pending = Vec::new();
        self.animated_values.retain(|registration| {
            if let Some(animation) = registration.take_pending_animation() {
                pending.push(animation);
                true
            } else {
                registration.is_alive()
            }
        });

        for (signal, req, owner) in pending {
            if req.looping {
                let start = signal.get();
                self.animation_scheduler.animate_looping(
                    &signal,
                    owner,
                    start,
                    req.target,
                    req.duration,
                    req.easing,
                    req.frame_interval,
                    req.epsilon,
                    req.max_duration,
                    now,
                );
            } else {
                self.animation_scheduler.animate_with_options(
                    &signal,
                    owner,
                    req.target,
                    req.duration,
                    req.easing,
                    req.frame_interval,
                    req.epsilon,
                    req.max_duration,
                    now,
                );
            }
        }
    }

    /// Mark every node paint-dirty (no relayout, no rebuild) so the next
    /// render re-runs their `paint()`. A widget whose content changes off the
    /// UI thread attaches a
    /// [`RepaintTrigger`](crate::RepaintTrigger) instead, which repaints that
    /// widget alone.
    pub fn mark_all_needs_paint_only(&mut self) {
        self.arena.mark_all_needs_paint_only();
    }

    /// Mark a widget as needing repaint.
    pub fn mark_needs_paint(&mut self, id: WidgetId) {
        self.arena.mark_needs_paint(id);
    }

    /// Invalidate all per-widget paint caches (paint AND post-paint) and
    /// the assembled frame cache. Forces every widget to repaint on the
    /// next `render()` call. Used by the glyph-atlas eviction recovery:
    /// after an eviction, any retained frame may hold quads whose atlas
    /// UVs now point at recycled slots.
    pub fn invalidate_all_paints(&mut self) {
        for id in self.arena.active_ids() {
            if let Some(node) = self.arena.get_mut(id) {
                node.dirty.needs_paint = true;
                node.cached_paint = None;
                node.cached_post_paint = None;
            }
        }
        self.cached_frame = None;
    }

    /// Mark the owning window as active (focused AND not occluded) or
    /// inactive. Propagates to the animation scheduler and to the
    /// animated-quad registry, which do not pause the same things:
    ///
    /// - The scheduler pauses only its **looping** animations: they stop
    ///   ticking and stop waking frames, and resume where they were when the
    ///   window is active again. A one-shot tween keeps running to its end,
    ///   and keeps the frame clock awake until it does, so whatever it
    ///   drives (a `Collapse` opened by an assistive technology, say) does
    ///   not stop partway. See
    ///   [`AnimationScheduler::set_window_active`](crate::animation::AnimationScheduler::set_window_active).
    /// - The animated-quad registry pauses all of its shader loops: no ticks,
    ///   no frame wakes and no GPU submits until the window is active again.
    ///
    /// On an actual state change it also fires `window_active_signal`
    /// (so build-time binders and `DimWhenInactive` react) and issues a
    /// global paint-only dirty mark, so every widget that reads
    /// `PaintContext::window_active` (caret gates, selection bands) repaints
    /// once. This is a repaint, not a relayout: geometry never changes when
    /// the window's active state flips (the caret keeps its space). Window
    /// focus changes are rare and user-driven, so the O(n) mark is cheap and
    /// strictly lighter than `set_theme`'s `mark_all_dirty` (layout + paint).
    pub fn set_window_active(&mut self, active: bool) {
        let mut noop = crate::window::NoopWindowOps;
        self.set_window_active_with_ops(active, &mut noop);
    }

    /// [`set_window_active`](Self::set_window_active) with the caller's
    /// app-level [`WindowOps`](crate::window::WindowOps) sink, so the
    /// `on_pointer_cancel` handlers a deactivation fires can reach the
    /// multi-window API like any other handler.
    pub fn set_window_active_with_ops(
        &mut self,
        active: bool,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        // The scheduler is measured on the tree's animation axis, so its pause
        // mark has to be taken there too — a pause stamped on the wall clock
        // while time is simulated would rebase every animation by the gap
        // between the axes on resume. The shader-driven quad registry has no
        // simulated door at all (it is ticked from `render()`), so it keeps the
        // wall clock.
        self.animation_scheduler
            .set_window_active(active, self.animation_clock());
        self.animated_quads
            .set_window_active(active, std::time::Instant::now());
        if self.window_active_signal.get() != active {
            self.window_active_signal.set(active);
            self.arena.mark_all_needs_paint_only();
            // Presses recorded before the window last lost the focus have had
            // their releases (the platform makes them up as the focus goes);
            // any left over is stale, and must not take a later release.
            if active {
                self.key_presses.clear();
            }
            if !active {
                // A held pointer first, before any other state is cleared: a
                // widget that captured the pointer for a drag (a column-resize
                // grip, a splitter divider, a scrollbar thumb, a slider) will
                // never see the matching `PointerUp` — the user releases the
                // button over the window that took focus, and this window is
                // told nothing. Releasing the capture silently, which is what
                // this used to do, strands the widget instead: it keeps the
                // half of the interaction it owns, with no event left that
                // could clear it. The cancel funnel releases the capture *and*
                // tells it, so it can let go.
                self.cancel_all_pointers(
                    crate::pointer::CancelReason::WindowDeactivated,
                    &mut *ops,
                );
                // The pointer has left for another window; the OS sends no
                // leave event we can rely on, so a tooltip shown at the moment
                // of the switch would float over the newly-focused window's
                // chrome with nothing left to dismiss it. Retire tips and
                // cancel pending dwells — but leave *sticky* ones, which the
                // user pinned deliberately and expects to find on return.
                self.tooltip_window_deactivated();
            }
        }
    }

    /// Whether the owning window is currently active (`focused AND not
    /// occluded`). The reactive companion is [`Self::window_active_signal`].
    pub fn is_window_active(&self) -> bool {
        self.window_active_signal.get()
    }

    /// Reactive handle on window-active state. Fires when the window gains or
    /// loses active status. Bind at [`BindingLevel::RepaintOnly`] — an
    /// active-state flip never affects geometry. Starts `true`.
    ///
    /// [`BindingLevel::RepaintOnly`]: crate::binding::BindingLevel::RepaintOnly
    pub fn window_active_signal(&self) -> crate::signal::Signal<bool> {
        self.window_active_signal.clone()
    }

    /// Register a new animated quad for the currently-building widget.
    /// Called by [`crate::build_context::BuildContext::animated_quad`];
    /// returns an opaque handle the widget stashes for its `paint()`
    /// call.
    pub fn register_animated_quad(
        &mut self,
        owner: WidgetId,
        kind: crate::animated_quad::AnimatedQuadKind,
    ) -> crate::animated_quad::AnimatedQuadHandle {
        self.animated_quads
            .register(owner, kind, std::time::Instant::now())
    }

    /// Active animated-quad slot count. Test / debug helper.
    pub fn animated_quad_count(&self) -> usize {
        self.animated_quads.active_count()
    }

    /// Advance animations by simulated time (for deterministic testing).
    ///
    /// An **alias** of [`advance_time`](Self::advance_time), not a second door.
    /// It was one once, and the two moved disjoint halves of the tree from
    /// clocks they each advanced independently: a caller that wanted both had
    /// to call both, which advanced simulated time twice, and a caller that
    /// wanted one silently froze the other — an animation and the fling it was
    /// racing could not be moved to the same instant by any sequence of calls.
    /// Kept as a name rather than folded away because it reads correctly at
    /// its ~120 call sites, all of which mean "advance the clock".
    pub fn tick_animations(&mut self, duration: std::time::Duration) {
        self.advance_time(duration);
    }

    /// Switch the tree-level theme at runtime.
    ///
    /// Updates `theme_signal` (a reactive `Signal<Theme>`) and marks all widgets
    /// dirty for relayout and repaint. Widgets are **not** rebuilt: the
    /// `LayoutContext` and `PaintContext` already resolve the current theme on
    /// every pass, and any widget that derives state from theme tokens should
    /// do so through a `theme_signal()` subscription rather than a build-time
    /// capture. Preserves focus, scroll offsets, and other interaction state.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme.clone();
        self.theme_signal.set(theme);
        self.recompute_effective_theme();
        self.arena.mark_all_dirty();
        // A theme change re-resolves typography, so every label re-shapes —
        // inside bounds the layout pass may leave untouched, which means no
        // resize is recorded and nothing else would dirty the tree. The
        // label's lines, and therefore its text runs, can be a different
        // set at the same size.
        self.a11y_dirty = true;
    }

    /// The [`TargetDensity`] the active theme was projected onto.
    ///
    /// [`TargetDensity`]: teksilo_tokens::TargetDensity
    pub fn input_density(&self) -> teksilo_tokens::TargetDensity {
        self.theme.input.density
    }

    /// Project the active theme onto another density and **rebuild** the tree.
    ///
    /// A rebuild, not [`Self::set_theme`]'s `mark_all_dirty()`: a target size is
    /// baked in `build()` (a `MinSize` wrapper, a recipe's `Rc<dyn FooStyle>`,
    /// the number of `Toolbar` items that fit), and marking layout + paint
    /// cannot re-bake it. This reuses the exact path a
    /// `BindingLevel::Rebuild` binding takes — `mark_needs_rebuild` on each
    /// root plus `mark_ancestors_need_layout` — so the next layout pass drains
    /// it through `process_rebuilds`, which already handles focus restoration,
    /// the a11y re-walk and interaction-state revalidation.
    ///
    /// A no-op when the density is already the requested one: a density switch
    /// throws away every widget id in the tree, so it must not fire on a
    /// repeated set.
    ///
    /// [`TargetDensity`]: teksilo_tokens::TargetDensity
    pub fn set_input_density(&mut self, density: teksilo_tokens::TargetDensity) {
        if self.theme.input.density == density {
            return;
        }
        // Exactly one utterance per switch, guaranteed by the guard above:
        // every widget id in the tree is about to be thrown away, so a screen
        // reader that was reading one is about to lose its place and needs to
        // be told what happened.
        if let Some(wording) = self.density_announcement.clone() {
            self.announce(wording(density));
        }
        self.set_theme(self.theme.with_density(density));
        // The `BindingLevel::Rebuild` arm of `process_state_changes`
        // (`widget_tree/layout_impl.rs`), applied at every root.
        for root in self.arena.roots() {
            self.arena.mark_needs_rebuild(root);
            self.arena.mark_ancestors_need_layout(root);
        }
    }

    /// Announce density switches to a screen reader, in the application's own
    /// words.
    ///
    /// A density switch rebuilds the entire tree, so a screen reader loses its
    /// place and the user hears no explanation for it. Registering a wording
    /// makes [`Self::set_input_density`] speak once — and only once — per real
    /// switch, through the same [`Self::announce`] path everything else uses.
    ///
    /// The wording is the application's because it cannot be the framework's:
    /// `teksilo-i18n` depends on this crate, so nothing here can name
    /// `LocalizedString` or reach a translation bundle, and a hardcoded English
    /// sentence spoken into a French screen reader is worse than silence. Pass
    /// a closure that resolves `tr!(…)`:
    ///
    /// ```ignore
    /// tree.set_density_announcement(Some(std::rc::Rc::new(|d| match d {
    ///     TargetDensity::Compact => tr!(layout_compact()).into(),
    ///     TargetDensity::Comfortable => tr!(layout_comfortable()).into(),
    ///     TargetDensity::Touch => tr!(layout_touch()).into(),
    /// })));
    /// ```
    ///
    /// `None` — the default — announces nothing.
    pub fn set_density_announcement(
        &mut self,
        wording: Option<std::rc::Rc<dyn Fn(teksilo_tokens::TargetDensity) -> String>>,
    ) {
        self.density_announcement = wording;
    }

    /// How to word "a context menu opened" for a screen reader, when the menu
    /// was opened by a **hold**.
    ///
    /// The other three routes need nothing: a secondary press, `Shift+F10` and
    /// the AccessKit `ShowContextMenu` action are all deliberate, and the menu
    /// takes focus, which is announcement enough. A hold is the one route whose
    /// user cannot see the menu appear — a finger is on top of where it opens —
    /// and which they may not have meant.
    ///
    /// The wording is the application's for the same reason
    /// [`Self::set_density_announcement`]'s is: `teksilo-i18n` depends on this
    /// crate, so nothing here can name a `LocalizedString`, and a hardcoded
    /// English sentence spoken into a French screen reader is worse than
    /// silence.
    ///
    /// ```ignore
    /// tree.set_context_menu_announcement(Some(std::rc::Rc::new(|| {
    ///     tr!(context_menu_opened()).into()
    /// })));
    /// ```
    ///
    /// `None` — the default — announces nothing. Where it is set, the
    /// announcement is still suppressed if the **pressed node's** own subtree
    /// already carries a live region — the widget speaking for itself, so the
    /// framework does not speak over it — through
    /// [`Self::announce_unless_widget_speaks`]. The menu's own subtree is not
    /// consulted: it is raised by this very call and has not been walked yet.
    pub fn set_context_menu_announcement(
        &mut self,
        wording: Option<std::rc::Rc<dyn Fn() -> String>>,
    ) {
        self.context_menu_announcement = wording;
    }

    /// Speak `message`, unless `widget` already speaks for itself.
    ///
    /// A framework announcement that lands beside a widget's own live region
    /// says everything twice — the failure mode [`crate::announcer`] warns
    /// about for `Toast`. This is the check that avoids it: if the last
    /// accessibility tree carried a live region *inside* `widget`'s subtree
    /// that the platform adapters would speak for (in the filtered tree, with
    /// a name), the widget is already talking and this stays quiet. A live
    /// region that is hidden, or that carries its text where its role takes
    /// no name from, is silent on every platform and does not count.
    /// Returns whether the message was queued.
    ///
    /// It necessarily reads **one tree behind**. An announcement is queued
    /// during event dispatch; the live-region text it would duplicate is
    /// whatever the *last* built update carried, because the next one has not
    /// been built yet. A widget that speaks for the first time in the same
    /// dispatch is therefore not yet visible here — which is the right bias:
    /// it errs toward saying something rather than toward silence.
    pub fn announce_unless_widget_speaks(
        &mut self,
        widget: WidgetId,
        message: impl Into<String>,
    ) -> bool {
        if self.widget_subtree_speaks(widget) {
            return false;
        }
        self.announce(message);
        true
    }

    /// Whether the last delivered accessibility tree had a live node in
    /// `widget`'s subtree that the platform adapters would speak for.
    ///
    /// Read through `accesskit_consumer`, so by the adapters' rules, whether
    /// or not this tree records announcements: the node is in the filtered
    /// tree (not hidden, not inside a hidden subtree), it is live, itself or
    /// through an ancestor, and it has a name, which for a `Status` is its
    /// label and not its value.
    /// A live region no platform can hear does not speak, and must not keep
    /// the framework quiet. The politeness must be set inside the subtree,
    /// too: a widget that is live only because it sits in somebody else's
    /// live region is not the one speaking.
    ///
    /// Synthetic children count too, resolved to their owning widget through
    /// the same parent map the AccessKit action router uses. `teksilo-scene`
    /// can mark a scene item as a live region, and a live region is a live
    /// region wherever it was emitted from.
    fn widget_subtree_speaks(&self, widget: WidgetId) -> bool {
        let mut wanted: std::collections::HashSet<accesskit::NodeId> =
            std::collections::HashSet::new();
        let mut stack = vec![widget];
        while let Some(id) = stack.pop() {
            if self.arena.get(id).is_none() {
                continue;
            }
            wanted.insert(crate::accessibility::widget_id_to_node_id(id));
            stack.extend_from_slice(self.arena.children(id));
        }
        let Some(update) = &self.cached_a11y else {
            return false;
        };
        crate::accessibility::announcements::speaks_within(update, |node_id| {
            wanted.contains(&node_id)
                || self
                    .synthetic_parent_map
                    .get(&node_id)
                    .is_some_and(|owner| {
                        wanted.contains(&crate::accessibility::widget_id_to_node_id(*owner))
                    })
        })
    }

    /// How the active density is chosen. See [`DensityPolicy`].
    ///
    /// [`DensityPolicy`]: teksilo_tokens::DensityPolicy
    pub fn density_policy(&self) -> teksilo_tokens::DensityPolicy {
        self.density_policy
    }

    /// Set the density-selection policy.
    ///
    /// Storing a `Fixed(d)` policy does **not** by itself switch the density —
    /// call [`Self::set_input_density`] for that. `FollowLastPointer` is not
    /// acted on either: it is state and an accessor, and the field's own
    /// documentation says what is still undecided about honouring it.
    pub fn set_density_policy(&mut self, policy: teksilo_tokens::DensityPolicy) {
        self.density_policy = policy;
    }

    /// Whether touch input is accepted. See
    /// [`InputTokens::touch_enabled`](teksilo_tokens::InputTokens::touch_enabled).
    pub fn touch_enabled(&self) -> bool {
        self.theme.input.touch_enabled
    }

    /// The runtime touch kill switch. With `false`, the platform translator
    /// drops touch input and the router installs no touch-only recognizers,
    /// so an app can fall back to mouse-only behaviour at runtime.
    ///
    /// Repaint-level only: turning touch off changes which events are accepted,
    /// never a dimension, so nothing is rebuilt or relaid out here. (The
    /// translator and router honour it from P08 / P15; this is the state.)
    pub fn set_touch_enabled(&mut self, enabled: bool) {
        if self.theme.input.touch_enabled == enabled {
            return;
        }
        let mut theme = self.theme.clone();
        theme.input.touch_enabled = enabled;
        self.theme = theme.clone();
        self.theme_signal.set(theme);
        self.recompute_effective_theme();
    }

    /// The desktop's double-click time, when the application layer set one.
    /// See [`Self::set_desktop_double_click_interval`].
    pub fn desktop_double_click_interval(&self) -> Option<std::time::Duration> {
        self.desktop_double_click
    }

    /// Use `interval`, the desktop's double-click time, as the mouse's
    /// multi-tap interval: the longest gap between two clicks (release to
    /// release) that still makes a double-click, and between the second and
    /// third of a triple-click. Every reader of the mouse profile follows it:
    /// the double- and triple-tap recognizers, so a tree row, a text editor's
    /// word and paragraph selection and the terminal agree on one window.
    ///
    /// Called by `teksilo-app` with what the platform reports, at startup and
    /// when the desktop's settings change. The value is kept between
    /// [`GestureProfile::DESKTOP_DOUBLE_CLICK_MIN`] and
    /// [`GestureProfile::DESKTOP_DOUBLE_CLICK_MAX`]. It wins over the theme's
    /// own mouse `multi_tap_interval`, and survives a theme change. `None`
    /// goes back to the theme's value, which is
    /// [`GestureProfile::MOUSE`]'s 400 ms unless the theme retuned it; a tree
    /// with no application layer (a headless test, the automation bridge's
    /// own tree) never has one set, so it never depends on the machine it
    /// runs on. Touch and pen keep their own interval.
    ///
    /// [`GestureProfile::DESKTOP_DOUBLE_CLICK_MIN`]: teksilo_tokens::GestureProfile::DESKTOP_DOUBLE_CLICK_MIN
    /// [`GestureProfile::DESKTOP_DOUBLE_CLICK_MAX`]: teksilo_tokens::GestureProfile::DESKTOP_DOUBLE_CLICK_MAX
    /// [`GestureProfile::MOUSE`]: teksilo_tokens::GestureProfile::MOUSE
    pub fn set_desktop_double_click_interval(&mut self, interval: Option<std::time::Duration>) {
        let interval = interval.map(teksilo_tokens::GestureProfile::clamp_desktop_double_click);
        if self.desktop_double_click == interval {
            return;
        }
        self.desktop_double_click = interval;
        // Only gesture timing changes: nothing is laid out or painted
        // differently, and the recognizers read the profile per dispatch, so
        // the one field is patched rather than the whole projection redone
        // (which would also re-publish the text scale).
        self.effective_theme.input.gestures.mouse.multi_tap_interval =
            interval.unwrap_or(self.theme.input.gestures.mouse.multi_tap_interval);
    }

    /// Recompute [`Self::effective_theme`] from the current `theme`, the
    /// combined text scale (`user_text_scale * text_scale_factor`) and the
    /// desktop's double-click time. Callers that change the theme or a text
    /// scale are responsible for `mark_all_dirty()`.
    fn recompute_effective_theme(&mut self) {
        let combined = (self.user_text_scale as f64 * self.text_scale_factor) as f32;
        self.effective_theme = if (combined - 1.0).abs() < f32::EPSILON {
            self.theme.clone()
        } else {
            let mut t = self.theme.clone();
            t.typography = t.typography.scaled(combined);
            t
        };
        if let Some(interval) = self.desktop_double_click {
            self.effective_theme.input.gestures.mouse.multi_tap_interval = interval;
        }
        // Single source: every downstream consumer (the layout/paint context
        // `text_scale` field, the reactive `text_scale_signal`) reads from here.
        self.effective_text_scale = combined;
        self.text_scale_signal.set(combined);
    }

    /// The combined effective text scale (`user_text_scale * OS text_scale_factor`).
    /// Read by the layout/paint walkers to populate `ctx.text_scale` for widgets
    /// that size from a source other than `Theme.typography`.
    pub fn effective_text_scale(&self) -> f32 {
        self.effective_text_scale
    }

    /// Reactive handle on [`Self::effective_text_scale`]. Build-time binders that
    /// must react to a scale change without their own rebuild path bind this
    /// (e.g. `Calendar` binds it at `Rebuild` level so its fixed cell constants
    /// recompute). Fires on `set_user_text_scale` / theme / OS-pref change.
    pub fn text_scale_signal(&self) -> crate::signal::Signal<f32> {
        self.text_scale_signal.clone()
    }

    /// Set the user-controlled global text-scale factor (`1.0` = 100 %).
    ///
    /// The factor multiplies with the OS accessibility text-scale preference to
    /// produce the rendered scale. Recomputes the effective theme and marks all
    /// widgets dirty so every text widget grows on the next pass; no rebuild,
    /// so focus/scroll/interaction state survive. Values outside `[0.25, 8.0]`
    /// are clamped. Persisted by the application via
    /// `teksilo_settings::TEXT_SCALE_KEY`.
    pub fn set_user_text_scale(&mut self, factor: f32) {
        let clamped = factor.clamp(0.25, 8.0);
        if (self.user_text_scale - clamped).abs() < f32::EPSILON {
            return;
        }
        self.user_text_scale = clamped;
        self.recompute_effective_theme();
        self.arena.mark_all_dirty();
        // Same reasoning as `set_theme`: bigger text re-wraps inside a box
        // whose size the parent may hold fixed.
        self.a11y_dirty = true;
    }

    /// Lay out and paint every widget again because the metrics text is
    /// measured with changed outside the tree: the text backend now fits
    /// glyphs to the pixel grid differently (crisp or natural), which moves
    /// every advance. Focus, scroll offsets and widget state are kept; no
    /// widget is rebuilt.
    pub fn text_metrics_changed(&mut self) {
        self.arena.mark_all_dirty();
        self.invalidate_all_paints();
        // Text that re-measures may re-wrap: the accessibility tree's text
        // runs and bounds follow.
        self.a11y_dirty = true;
    }

    /// The current user-controlled text-scale factor (`1.0` = 100 %).
    pub fn user_text_scale(&self) -> f32 {
        self.user_text_scale
    }

    /// After a rebuild that destroyed subtrees — or after a `visible_when` /
    /// `Switcher` pass parks the focused widget dormant — drop any interaction
    /// state (focus, hover) whose target `WidgetId` is no longer active.
    ///
    /// **FocusLost is load-bearing.** Clearing `self.focused` alone leaves the
    /// widget's own `on_focus` / `has_focus` / caret-blink state thinking it is
    /// still focused. A rich-text editor in that state keeps scheduling
    /// `wake_at` caret toggles and re-arming `frame_request` from its tick
    /// effect — and because `frame_tick` observers are **not** gated on
    /// dormancy, every open tab's editor (TabWidget mounts them all) still runs
    /// on those wakes. Rapid tab switches that park a focused editor without a
    /// real focus move (programmatic selection, race with pointer focus) used
    /// to accumulate stuck "focused" editors and unbounded frame work. Dispatch
    /// `FocusLost` first so widgets clear that state, then drop the tree's
    /// focus pointer.
    ///
    /// Preserves state when the target still exists *and* is active. Called from
    /// data-driven rebuild paths (`process_state_changes`) and after every
    /// rebuild drain; theme and locale switches no longer rebuild.
    pub(crate) fn revalidate_interaction_state(&mut self, ops: &mut dyn crate::window::WindowOps) {
        if let Some(id) = self.focused
            && !self.arena.is_active(id)
        {
            let old = self.focused;
            // Deliver FocusLost while the node still exists (dormant or about to
            // be torn down). Skip if the node is already gone — destroy paths
            // take care of bookkeeping without a deliverable target.
            if self.arena.get(id).is_some() {
                // Direct: no bubble through dormant ancestors, no overlay
                // dismiss side-effects — this is a teardown signal, not a
                // user-driven focus move.
                self.dispatch_to_widget_direct(
                    id,
                    &crate::event::WidgetEvent::FocusLost,
                    &mut *ops,
                );
            }
            self.set_focused(None);
            self.focus_origin = None;
            self.update_focus_within_signals(old, None);
            self.update_view_focus_signals(old, None);
            self.a11y_dirty = true;
        }
        if self.focused.is_none() {
            self.focus_origin = None;
        }
        if let Some(id) = self.hovered_id()
            && !self.arena.is_active(id)
        {
            let old = self.hovered_id();
            self.set_hovered(None);
            self.update_hover_within_signals(old, None);
        }
        // Pointer capture anchored at a destroyed widget would otherwise
        // swallow every subsequent Move/Up — dispatch_to_widget rejects
        // inactive targets. Drop the capture so events resume normal
        // hit-test dispatch. Same for any in-flight drag session whose
        // source was torn down: the user sees the drag "stick".
        self.pointers.retain_active(&self.arena);
        // External (OS) drags have no in-app source widget, so they are never
        // torn down by source destruction — only internal drags are salvaged.
        let source_gone = self
            .active_drag
            .as_ref()
            .and_then(|s| s.source_widget)
            .is_some_and(|sw| !self.arena.is_active(sw));
        if source_gone {
            // `cancel_active_drag` fires on_drag_leave on the current
            // target before cleanup — the same contract as Escape.
            self.cancel_active_drag(&mut *ops);
        } else {
            // The drag *source* survived but its current hover **target** was
            // torn down by the rebuild (e.g. a side disabled / collapsed
            // mid-drag destroyed the panel under the pointer). Clear the stale
            // target id so a subsequent drop doesn't resolve to a destroyed
            // widget (and silently vanish); the next move — or the drop's own
            // re-hit-test — re-engages a live target.
            let stale_target = self
                .active_drag
                .as_ref()
                .and_then(|d| d.current_target)
                .is_some_and(|t| !self.arena.is_active(t));
            if stale_target && let Some(drag) = self.active_drag.as_mut() {
                drag.current_target = None;
            }
        }
    }

    /// Rebuild a single composite widget: destroy old children, re-run `build()`,
    /// and wire up new children. Called from `process_state_changes()` when a
    /// binding at `BindingLevel::Rebuild` fires (data-driven rebuild). Theme
    /// and locale changes do **not** rebuild — they update reactive signals
    /// that widgets bind to via `theme_signal()` / `locale_signal()`.
    /// Test-only: force-mark a widget for rebuild on the next layout
    /// pass. Lets regression tests exercise the rebuild path without
    /// needing to trip a Signal binding. Exposed cross-crate (not
    /// `#[cfg(test)]`-gated) so widget-crate tests in `teksilo-widgets`
    /// and elsewhere can also drive rebuilds; the `_for_testing`
    /// suffix marks it as not intended for application code.
    pub fn arena_mark_needs_rebuild_for_testing(&mut self, id: WidgetId) {
        self.arena.mark_needs_rebuild(id);
    }

    /// Force a [`DeferredSubtree`](crate::deferred_subtree::DeferredSubtree) at
    /// `id` to build its content now. A no-op for any other widget.
    ///
    /// The framework's own door into deferred content, for the case where the
    /// decision to show is the tree's rather than a widget's: a tooltip whose
    /// dwell has just matured has no open signal anyone could have handed over.
    pub(crate) fn materialize_deferred(&mut self, id: WidgetId) {
        let forced = self
            .arena
            .get_mut(id)
            .and_then(|n| n.widget.as_any_mut())
            .and_then(|any| any.downcast_mut::<crate::deferred_subtree::DeferredSubtree>())
            .map(|deferred| {
                let needed = !deferred.is_materialized();
                deferred.force();
                needed
            })
            .unwrap_or(false);
        if forced {
            self.rebuild_single_widget(id);
        }
    }

    pub(crate) fn rebuild_single_widget(&mut self, widget_id: WidgetId) {
        // Per §9.4.5, drop the source handle first (stops further source-side
        // dispatch) and then remove the UI-side callback. Either order gives
        // the same user-visible outcome for events that get posted between
        // the two steps, but dropping the source handle first stops the
        // publisher thread's work sooner.
        //
        // ⚠ That reasoning is about the two steps below, and it used to be
        // read as covering the whole problem. It does not. The dangerous gap
        // is not the microseconds between these two lines, it is the whole
        // span from *publish* to *dispatch*: a backend event is posted with
        // the id its publisher captured and is handled by the UI thread
        // frames later, so any rebuild in between used to strand it. The ids
        // are therefore carried across into the new build (see
        // `BuildContext::reusable_sub_ids`) rather than being retired here.
        // Skribisto's Analysis pane hit this every time it was the restored
        // view at project open: it starts a long operation in `build()` and
        // sets its own `Rebuild`-bound state signal, the operation finished
        // inside its own rebuild, and the pane sat on "Reading the
        // manuscript…" for the rest of the session with nothing logged.
        // Cancel any looping/one-shot animations owned by this widget
        // before build() runs. Without this, a widget that creates a
        // fresh `animated_signal` in build() would leak the previous
        // instance's scheduler entry: the old Signal<f32> clone lives
        // in `animations` forever, ticking against an orphaned signal
        // (silent CPU waste) and, for looping animations, doubling up
        // when the new one registers.
        self.animation_scheduler.cancel_by_widget(widget_id);
        // Same pattern for shader-driven animated quads: free the
        // widget's slot(s) so `build()` can allocate fresh handles.
        // The old cached_paint (if any) carries stale slot indices —
        // clear it so paint() re-runs and re-emits DrawCommands with
        // the newly-allocated slot.
        self.animated_quads.cancel_by_widget(widget_id);
        // Its off-thread attachments: `build()` attaches its triggers and
        // sets its hook again. The wake state stays, with whatever was
        // requested and not yet taken: a request is posted with nothing that
        // names the build it was meant for, as a subscription id is above.
        self.off_thread.begin_rebuild(widget_id);

        let drained_subs = if let Some(node) = self.arena.get_mut(widget_id) {
            node.effect_handles.clear();
            node.actions.clear();
            node.dirty.needs_rebuild = false;
            node.cached_paint = None;
            node.dirty.needs_paint = true;
            // Reset only the OWN handler bucket so `apply_self_handlers`
            // during this build's fresh build() starts from empty and
            // doesn't stack N-fold handler chains across rebuilds.
            // `external_handlers` — set by the `WidgetBuilder` chain at
            // creation time or by a composing parent's
            // `apply_handlers(child_id, ...)` — persists: those handlers
            // come from outside the widget and aren't re-emitted by its
            // own `build()`.
            //
            // `node_focusable` / `node_tab_index` / `node_cursor` /
            // `clips_children` / `context_menu_factory` are simple
            // values, not accumulating closures. Leave them alone —
            // apply_self_handlers rewrites them if the new build
            // specifies non-None values; otherwise values from the
            // creation site survive the rebuild.
            //
            // The gesture arena goes with the own bucket, but its tap streak
            // is carried over to the arena the next press installs, so a
            // double click whose first click rebuilt the node still counts
            // two. Only when an arena exists: with none, no press happened
            // since the last carry and the carried value is still the latest.
            // A contact live at this rebuild loses its release (it will find
            // no arena), so nothing is carried then: the earlier count would
            // turn a later single tap into a double one.
            if let Some(set) = node.handlers.gesture_arena.as_mut() {
                node.carried_tap_streak = if set.is_live() {
                    None
                } else {
                    Some(set.take_streak())
                };
            }
            node.handlers = crate::event_handlers::EventHandlers::new();
            std::mem::take(&mut node.subscription_handles)
        } else {
            Vec::new()
        };
        // Rebuild wiped the OWN handler bucket above (the gesture arena
        // lived there), so the widget no longer owns any recognizers.
        // The next pointer hit re-runs `ensure_gesture_arena` and
        // re-inserts if the new build still wires gesture handlers, seeding
        // the new arena with the tap streak carried in `carried_tap_streak`.
        // External handlers (set via the builder chain at creation time)
        // persist, but `external_handlers` never carries a gesture arena
        // directly — it's always built by `ensure_gesture_arena` into
        // the OWN bucket.
        self.gesture_owners.remove(&widget_id);
        // Shortcuts the widget declared are torn down too — they will
        // be re-registered during the upcoming `build()` call. User
        // overrides live in a separate map keyed by id, so user
        // rebindings survive this round-trip (see ShortcutRegistry
        // graveyard semantics).
        self.shortcut_registry.unregister_all_for_owner(widget_id);
        self.global_actions.retain(|(owner, _)| *owner != widget_id);
        self.text_surfaces.remove(widget_id);
        // Re-apply `Widget::declare_shortcuts` so the static metadata
        // survives the rebuild (the unregister above wiped both
        // declared and build-registered entries; build() will refill
        // the handler-bearing ones, but it can't be relied on to
        // refill the metadata-only declarations).
        self.apply_declared_shortcuts(widget_id);
        // Drop any signal→widget bindings from the previous build
        // cycle so `build()` can re-register a fresh set without
        // accumulating duplicates across rebuilds.
        self.binding_registry.unregister_for_widget(widget_id);
        // Kept, in order, and handed to the upcoming `build()` so it re-subscribes under
        // the same ids. A subscription's id is what a publisher captured and posted with;
        // minting new ones here would leave every event already queued for this widget
        // naming an id nothing answers to. See `BuildContext::reusable_sub_ids`.
        let mut reusable_sub_ids = Vec::with_capacity(drained_subs.len());
        for (sub_id, handle) in drained_subs {
            drop(handle);
            self.app_context
                .subscription_callbacks
                .borrow_mut()
                .remove(&sub_id);
            self.app_context
                .subscription_ctx_callbacks
                .borrow_mut()
                .remove(&sub_id);
            reusable_sub_ids.push(sub_id);
        }

        // Decide how to treat the existing children. Two modes:
        //
        // * Default (`preserves_children_on_rebuild() == false`): the widget
        //   re-derives its whole subtree, so tear down every old child up
        //   front and let `build()` produce a fresh set.
        //
        // * Reconcile (`preserves_children_on_rebuild() == true`): the widget
        //   re-attaches the children it keeps (by id) and drops the rest. We
        //   snapshot the old children, run `build()`, then destroy only the
        //   old children the new build did NOT re-attach and did NOT re-parent
        //   elsewhere. Re-attached children keep their state (focus, scroll,
        //   text, subscriptions); dropped children are reaped rather than left
        //   as stranded, still-active orphans.
        let preserve_children = self
            .arena
            .get(widget_id)
            .map(|n| n.widget.preserves_children_on_rebuild())
            .unwrap_or(false);
        let old_children: Vec<WidgetId> = self.arena.children(widget_id).to_vec();
        if !preserve_children {
            // The widget being rebuilt is marked for layout and paint
            // already, which covers what its old children drew.
            for child_id in &old_children {
                self.destroy_subtree_inner(*child_id, false);
            }
        }

        // The parentless nodes the *previous* build owned. Taken now so
        // `build()` records its new set into an empty list, and destroyed after
        // it returns — by then the widget's own fields point at the new nodes,
        // so tearing the old ones down cannot strand a live id in the widget.
        // Both the `preserve_children` reconcile and the plain path want this:
        // detached content is rebuilt wholesale either way (it is not addressed
        // by id from the outside, so there is nothing to preserve).
        let old_detached: Vec<WidgetId> = self
            .arena
            .get_mut(widget_id)
            .map(|node| std::mem::take(&mut node.detached))
            .unwrap_or_default();

        let mut widget_box = match self.arena.take_widget(widget_id) {
            Some(widget) => widget,
            None => {
                self.finish_off_thread_rebuild(widget_id);
                return;
            }
        };

        let mut build_ctx = crate::build_context::BuildContext {
            tree: self,
            composite_id: Some(widget_id),
            effect_handles: Vec::new(),
            subscription_handles: Vec::new(),
            reusable_sub_ids,
        };
        let new_children = widget_box.build(&mut build_ctx);
        let effect_handles = std::mem::take(&mut build_ctx.effect_handles);
        let subscription_handles = std::mem::take(&mut build_ctx.subscription_handles);

        self.arena.restore_widget(widget_id, widget_box);
        self.finish_off_thread_rebuild(widget_id);

        for &child_id in &new_children {
            if let Some(child_node) = self.arena.get_mut(child_id) {
                child_node.parent = Some(widget_id);
            }
        }

        // Reconcile the preserve path: reap any old child the new build
        // dropped (not in `new_children`) and did not re-parent elsewhere
        // (its `parent` still points here). Authoritative parent pointers mean
        // a kept subtree re-parented out of a dropped sibling survives. Runs
        // before `node.children` is overwritten so the destroy walk can't see
        // the new list. Re-parented survivors already have their new parent by
        // now (`ctx.add` builds nested widgets synchronously and re-homes their
        // children), so the `parent == widget_id` test correctly excludes them.
        if preserve_children {
            let new_set: std::collections::HashSet<WidgetId> =
                new_children.iter().copied().collect();
            for &old_c in &old_children {
                if !new_set.contains(&old_c) && self.arena.parent(old_c) == Some(widget_id) {
                    self.destroy_subtree_inner(old_c, true);
                }
            }
        }

        if let Some(node) = self.arena.get_mut(widget_id) {
            node.children = new_children;
            node.effect_handles = effect_handles;
            node.subscription_handles = subscription_handles;
        }

        // Reap the previous build's parentless content, now that the fresh set
        // is recorded and the widget points at it.
        for id in old_detached {
            self.destroy_subtree_inner(id, false);
        }
    }

    /// Record that `owner` created and owns the parentless node `detached` —
    /// pre-built overlay content that is deliberately not a child. See
    /// [`BuildContext::add_detached`](crate::build_context::BuildContext::add_detached)
    /// and [`WidgetNode::detached`](crate::arena::WidgetNode).
    pub(crate) fn record_detached(&mut self, owner: WidgetId, detached: WidgetId) {
        if let Some(node) = self.arena.get_mut(owner) {
            node.detached.push(detached);
        }
    }

    /// Destroy every parentless node `owner` owns, and forget them.
    ///
    /// Taken out of the node first: the destroy walk below can re-enter this
    /// function (a detached node may own detached nodes of its own — a rich
    /// tooltip's cascade children each pre-build their own), and it must not
    /// see a list it is halfway through consuming.
    fn destroy_detached_of(&mut self, owner: WidgetId) {
        let detached = self
            .arena
            .get_mut(owner)
            .map(|node| std::mem::take(&mut node.detached))
            .unwrap_or_default();
        for id in detached {
            self.destroy_subtree_inner(id, false);
        }
    }

    /// Recursively destroy a subtree, dropping per-widget subscription
    /// handles and removing their UI-side callbacks. Use this in place of
    /// `arena.destroy()` whenever a widget that may have subscribed to
    /// events is being torn down.
    ///
    /// What the subtree drew is in the composed frame, and its ancestors'
    /// layouts made room for it: both are recomputed, as for a subtree made
    /// dormant. Without that the next frame, where nothing else changed,
    /// replayed the destroyed widgets' drawing, and a live picture among
    /// them kept its texture until something repainted their parent.
    pub(crate) fn destroy_subtree(&mut self, widget_id: WidgetId) {
        self.arena.mark_ancestors_need_layout(widget_id);
        self.cached_frame = None;
        self.a11y_dirty = true;
        self.destroy_subtree_inner(widget_id, false);
    }

    /// Shared teardown for [`destroy_subtree`](Self::destroy_subtree) and the
    /// reconciling rebuild path. When `reparent_aware` is `true`, recursion
    /// descends into a child only if that child's `parent` still points at
    /// `widget_id`.
    ///
    /// A reconciling rebuild (a [`preserves_children_on_rebuild`] widget) may
    /// re-parent a kept subtree *out* of a dropped sibling and *into* the new
    /// tree. The dropped sibling's `children` list still lists that subtree
    /// (stale), so following it would tear down a node that is actually alive
    /// elsewhere. Following the authoritative `parent` pointer instead stops
    /// at the boundary of what genuinely still belongs to the node being
    /// destroyed. The per-node teardown ends with `arena.remove_node` (a
    /// single-node removal), NOT `arena.destroy` (which would re-recurse the
    /// stale `children` list and undo the skip).
    ///
    /// [`preserves_children_on_rebuild`]: crate::widget::Widget::preserves_children_on_rebuild
    fn destroy_subtree_inner(&mut self, widget_id: WidgetId, reparent_aware: bool) {
        // See the matching cancel in `rebuild_single_widget` — the
        // scheduler holds strong Signal<f32> clones, so the animation
        // would outlive its widget without this explicit cancellation.
        self.animation_scheduler.cancel_by_widget(widget_id);
        // Release the animated-quad slot(s) too.
        self.animated_quads.cancel_by_widget(widget_id);
        // And what it attached for off-thread content.
        self.off_thread.cancel_by_widget(widget_id);
        // A tooltip's content widget is parentless (`ctx.add`), so the child
        // walk below never reaches it — reap it explicitly or the entry and
        // its node outlive the anchor for the lifetime of the tree.
        self.retire_tooltips_of_destroyed_anchor(widget_id);
        // Same reasoning, one level up: every *other* parentless node this
        // widget built (a dropdown menu, a calendar, a tooltip's nested
        // cascade children) is unreachable from the child walk and dies here
        // or never.
        self.destroy_detached_of(widget_id);

        let children: Vec<WidgetId> = self.arena.children(widget_id).to_vec();
        for child in children {
            if reparent_aware && self.arena.parent(child) != Some(widget_id) {
                // Re-parented into the surviving tree by this rebuild — leave it.
                continue;
            }
            self.destroy_subtree_inner(child, reparent_aware);
        }
        let drained_subs = self
            .arena
            .get_mut(widget_id)
            .map(|node| std::mem::take(&mut node.subscription_handles))
            .unwrap_or_default();
        for (sub_id, handle) in drained_subs {
            drop(handle);
            self.app_context
                .subscription_callbacks
                .borrow_mut()
                .remove(&sub_id);
            self.app_context
                .subscription_ctx_callbacks
                .borrow_mut()
                .remove(&sub_id);
        }
        // Drop any shortcuts the destroyed widget owned. Unlike
        // `rebuild_single_widget`, destruction is permanent; if the
        // user had overrides, they stay in the graveyard.
        self.shortcut_registry.unregister_all_for_owner(widget_id);
        self.global_actions.retain(|(owner, _)| *owner != widget_id);
        self.text_surfaces.remove(widget_id);
        // Bindings from this widget stop being relevant; clean them
        // up so the registry doesn't leak dead entries for the
        // lifetime of the app.
        self.binding_registry.unregister_for_widget(widget_id);
        // Keep `gesture_owners` honest — destroying the widget tears
        // down its handlers, so the per-frame gesture pass must stop
        // visiting it.
        self.gesture_owners.remove(&widget_id);
        // If focus pointed at the widget about to disappear, drop it
        // so later dispatch doesn't anchor intent walks at a dead id
        // (which would silently swallow the intent).
        if self.focused == Some(widget_id) {
            let old = self.focused;
            self.set_focused(None);
            self.focus_origin = None;
            self.update_focus_within_signals(old, None);
            self.update_view_focus_signals(old, None);
        }
        if self.hovered_id() == Some(widget_id) {
            let old = self.hovered_id();
            self.set_hovered(None);
            self.update_hover_within_signals(old, None);
        }
        // Symmetric with focus/hover above: a pointer capture anchored at the
        // widget about to disappear would otherwise swallow every subsequent
        // Move/Up (dispatch rejects inactive targets) until the next layout
        // pass runs `revalidate_interaction_state`. Drop it eagerly so capture
        // never outlives its owner, even when a destroy happens mid-gesture.
        self.pointers.release_captures_of(widget_id);
        // Single-node removal: this function already recursed into the
        // children above (honouring re-parenting when `reparent_aware`).
        // `arena.destroy` would re-recurse the now-stale `children` list and
        // tear down a survivor re-homed out of this subtree.
        self.arena.remove_node(widget_id);
    }

    /// Set the layout direction (LTR/RTL). Marks all widgets as needing layout.
    pub fn set_layout_direction(&mut self, direction: crate::environment::LayoutDirection) {
        // A name can depend on the direction (a docking side is "Left panel"
        // or "Right panel" by where it is drawn), and a relayout alone does
        // not re-walk the accessibility tree.
        if self.layout_direction != direction {
            self.a11y_dirty = true;
        }
        self.layout_direction = direction;
        self.arena.mark_all_dirty();
    }

    /// The current layout direction.
    pub fn layout_direction(&self) -> crate::environment::LayoutDirection {
        self.layout_direction
    }

    /// Set OS-level accessibility preferences.
    ///
    /// Called by `teksilo-app` after querying the platform layer. Updates the
    /// values fed into `PaintContext` and `Environment` on subsequent frames.
    /// Marks all widgets dirty so the new preferences take effect immediately.
    pub fn set_accessibility_preferences(
        &mut self,
        high_contrast: bool,
        reduced_motion: bool,
        text_scale_factor: f64,
    ) {
        let changed = self.prefers_high_contrast.get() != high_contrast
            || self.prefers_reduced_motion != reduced_motion
            || (self.text_scale_factor - text_scale_factor).abs() > f64::EPSILON;

        if changed {
            if self.prefers_high_contrast.get() != high_contrast {
                self.prefers_high_contrast.set(high_contrast);
            }
            self.prefers_reduced_motion = reduced_motion;
            self.text_scale_factor = text_scale_factor;
            // The OS factor feeds the effective text scale (multiplied with the
            // user factor), so refresh the cached scaled typography.
            self.recompute_effective_theme();
            self.arena.mark_all_dirty();
        }
    }

    /// Whether the OS has requested high-contrast mode.
    pub fn prefers_high_contrast(&self) -> bool {
        self.prefers_high_contrast.get()
    }

    /// Reactive handle on the high-contrast preference. Fires when
    /// [`set_accessibility_preferences`](Self::set_accessibility_preferences)
    /// changes it. Bind at [`BindingLevel::RepaintOnly`]: the preference only
    /// changes colours. Starts `false`.
    ///
    /// [`BindingLevel::RepaintOnly`]: crate::binding::BindingLevel::RepaintOnly
    pub fn high_contrast_signal(&self) -> crate::signal::Signal<bool> {
        self.prefers_high_contrast.clone()
    }

    /// The [`PaintState`](crate::styles::PaintState) this tree paints under:
    /// its window-active state and the high-contrast preference. The paint
    /// walker hands it to [`Theme::for_paint_state`](crate::styles::Theme::for_paint_state).
    pub fn paint_state(&self) -> crate::styles::PaintState {
        crate::styles::PaintState {
            window_active: self.is_window_active(),
            high_contrast: self.prefers_high_contrast(),
        }
    }

    /// Whether the OS has requested reduced motion.
    pub fn prefers_reduced_motion(&self) -> bool {
        self.prefers_reduced_motion
    }

    /// OS text scaling factor (1.0 = normal).
    pub fn text_scale_factor(&self) -> f64 {
        self.text_scale_factor
    }

    /// Report whether the *operating system* says an assistive technology is
    /// reading the screen.
    ///
    /// Fed by `teksilo-app` from `teksilo_platform::AccessibilityPreferences`,
    /// which asks Windows for `SPI_GETSCREENREADER`, AT-SPI for
    /// `org.a11y.Status.ScreenReaderEnabled`, and macOS for
    /// `NSWorkspace::isVoiceOverEnabled`. A platform that cannot answer leaves
    /// it [`ScreenReaderState::Unknown`], which behaves as "no".
    ///
    /// [`ScreenReaderState::Unknown`]: crate::environment::ScreenReaderState::Unknown
    ///
    /// **Not** AccessKit activation. An AccessKit adapter activates for
    /// anything that walks the tree — a screen magnifier, a voice-control front
    /// end, a UI-automation inspector, a tree browser like Accerciser — none of
    /// which want a touch to become a probe. Treating activation as evidence of
    /// a screen reader is how explore-by-touch gets switched on under an
    /// inspector and makes the app untouchable.
    ///
    /// Observers of [`Self::screen_reader_signal`] fire when the value
    /// changes. Nothing is marked dirty here: a binding chooses its own
    /// [`BindingLevel`](crate::binding::BindingLevel).
    ///
    /// [`ScreenReaderState`]: crate::environment::ScreenReaderState
    pub fn set_screen_reader_state(&mut self, state: crate::environment::ScreenReaderState) {
        self.screen_reader.set_if_changed(state);
    }

    /// The screen-reader state most recently reported by the platform.
    ///
    /// [`ScreenReaderState::Unknown`] until something reports one.
    ///
    /// [`ScreenReaderState::Unknown`]: crate::environment::ScreenReaderState::Unknown
    pub fn screen_reader_state(&self) -> crate::environment::ScreenReaderState {
        self.screen_reader.get()
    }

    /// Reactive handle on the operating system's screen-reader state, the
    /// companion of [`Self::high_contrast_signal`]. Starts
    /// [`ScreenReaderState::Unknown`].
    ///
    /// It is the OS flag, not AccessKit attachment: attaching a client
    /// changes nothing, and a client detaching forces `Inactive`. Only
    /// `Active` means a reader is present; `Unknown` (cannot tell) and
    /// `Inactive` both mean the framework does not treat one as present, so
    /// an application must never remove or disable anything unless the
    /// state is `Active`.
    ///
    /// A new window starts with the window manager's last reading (taken at
    /// startup or when a window last took the focus). The reading is taken
    /// again when a window takes the focus, and a detaching AccessKit client
    /// forces `Inactive`, which then holds until the OS flag itself changes.
    /// The value is per window tree, so two windows can briefly disagree.
    ///
    /// Read it, do not write it: the framework writes it, and a write to the
    /// signal would also switch the `Auto` explore-by-touch gate. The type is
    /// `teksilo_core::ScreenReaderState` (`teksilo::core::ScreenReaderState`
    /// from the umbrella crate); it is not in the prelude.
    ///
    /// Nothing is marked dirty when it changes: bind at the level you need
    /// ([`BindingLevel::Rebuild`](crate::binding::BindingLevel::Rebuild) to
    /// swap widgets, `AccessibilityOnly` for an accessibility property,
    /// `RepaintOnly` for colour). An effect does not replay the current
    /// value: read [`Self::screen_reader_state`] once, then subscribe.
    ///
    /// Use it for additive presentation (longer status wording, a one-time
    /// offer the user can refuse). It is not a switch for a second, reduced
    /// interface, not a gate on semantics, focus or the AccessKit tree, and
    /// not a substitute for the reduced-motion preference. Many readers
    /// never set the OS flag.
    ///
    /// [`ScreenReaderState::Unknown`]: crate::environment::ScreenReaderState::Unknown
    pub fn screen_reader_signal(
        &self,
    ) -> crate::signal::Signal<crate::environment::ScreenReaderState> {
        self.screen_reader.clone()
    }

    /// Choose how explore-by-touch is decided for this window.
    ///
    /// [`ExploreByTouch::Off`] is the default and today's behaviour;
    /// [`ExploreByTouch::Auto`] follows [`Self::screen_reader_state`];
    /// [`ExploreByTouch::On`] forces it regardless. Read the resolved answer
    /// with [`Self::explore_by_touch_active`].
    ///
    /// [`ExploreByTouch::Off`]: crate::environment::ExploreByTouch::Off
    /// [`ExploreByTouch::Auto`]: crate::environment::ExploreByTouch::Auto
    /// [`ExploreByTouch::On`]: crate::environment::ExploreByTouch::On
    pub fn set_explore_by_touch(&mut self, mode: crate::environment::ExploreByTouch) {
        self.explore_by_touch = mode;
    }

    /// The explore-by-touch policy most recently set.
    pub fn explore_by_touch(&self) -> crate::environment::ExploreByTouch {
        self.explore_by_touch
    }

    /// Whether explore-by-touch is in force right now.
    ///
    /// `On` is unconditional; `Auto` requires the platform to have reported an
    /// active screen reader; `Off` is never in force. Nothing in the framework
    /// consumes this yet — the touch-as-probe interaction it gates has no
    /// owner — so it is a supply, a policy and a query, and no pointer path
    /// branches on it.
    pub fn explore_by_touch_active(&self) -> bool {
        use crate::environment::{ExploreByTouch, ScreenReaderState};
        match self.explore_by_touch {
            ExploreByTouch::Off => false,
            ExploreByTouch::On => true,
            ExploreByTouch::Auto => self.screen_reader.get() == ScreenReaderState::Active,
        }
    }

    /// Report whether an AccessKit client is attached to this window.
    ///
    /// Written by `teksilo-app` from the platform adapter's activation and
    /// deactivation handlers, and used **asymmetrically** on purpose:
    ///
    /// * Attaching proves nothing. Magnifier, Voice Access and a UI-automation
    ///   inspector all activate the adapter, so this never sets
    ///   [`ScreenReaderState::Active`].
    /// * Detaching proves something. When the last client goes away there is
    ///   no screen reader either, so a `true` → `false` transition forces
    ///   [`ScreenReaderState::Inactive`] and an
    ///   [`ExploreByTouch::Auto`](crate::environment::ExploreByTouch::Auto)
    ///   window stops exploring immediately, without waiting for the next OS
    ///   query. A later OS query is free to say `Active` again.
    ///
    /// [`ScreenReaderState::Active`]: crate::environment::ScreenReaderState::Active
    /// [`ScreenReaderState::Inactive`]: crate::environment::ScreenReaderState::Inactive
    pub fn set_at_client_attached(&mut self, attached: bool) {
        if self.at_client_attached && !attached {
            self.screen_reader
                .set_if_changed(crate::environment::ScreenReaderState::Inactive);
        }
        self.at_client_attached = attached;
    }

    /// Whether an AccessKit client is currently attached to this window.
    pub fn at_client_attached(&self) -> bool {
        self.at_client_attached
    }

    /// Set the host window HiDPI device scale (physical px per logical px).
    /// Written by `teksilo-app` when the window is created and again on
    /// `WindowEvent::ScaleFactorChanged`. Surfaced to widgets via
    /// `LayoutContext::scale_factor` and [`Self::device_scale_signal`].
    ///
    /// A scale change relayouts nothing by itself: the tree is logical, and
    /// when the window's logical size stays the same the next layout pass
    /// finds nothing to do. A widget whose layout reads the scale binds
    /// [`Self::device_scale_signal`] at `Relayout`, which this sets. The
    /// accessibility tree is marked here, because the scale is the root
    /// node's transform (AccessKit wants physical coordinates, the tree emits
    /// logical ones): dragging a window between a 1x and a 2x monitor would
    /// otherwise leave every reported rectangle at the old display's scale.
    pub fn set_device_scale_factor(&mut self, scale_factor: f32) {
        if self.device_scale_factor != scale_factor {
            self.device_scale_factor = scale_factor;
            self.device_scale_signal.set(scale_factor);
            self.a11y_dirty = true;
        }
    }

    /// The host window HiDPI device scale most recently set (1.0 by default).
    pub fn device_scale_factor(&self) -> f32 {
        self.device_scale_factor
    }

    /// Reactive handle on [`Self::device_scale_factor`]. A scale change
    /// relayouts nothing by itself; a widget whose layout or placement reads
    /// `LayoutContext::scale_factor` binds this at `BindingLevel::Relayout`.
    pub fn device_scale_signal(&self) -> crate::signal::Signal<f32> {
        self.device_scale_signal.clone()
    }

    /// Set the waker content updated off the UI thread uses to wake this
    /// tree's window (see [`teksilo_canvas::wake`]). teksilo-app installs each
    /// window's before its root widget is built, so a source attached in
    /// `build()` already has it. `None`, the default, wakes nobody: a headless
    /// tree renders when its owner says so.
    pub fn set_redraw_waker(
        &mut self,
        waker: Option<std::sync::Arc<dyn teksilo_canvas::wake::RedrawWaker>>,
    ) {
        self.off_thread.set_waker(waker);
    }

    /// The waker [`set_redraw_waker`](Self::set_redraw_waker) installed.
    #[doc(hidden)]
    pub fn redraw_waker(&self) -> Option<&std::sync::Arc<dyn teksilo_canvas::wake::RedrawWaker>> {
        self.off_thread.waker()
    }

    /// Report the host window's platform safe-area insets — the region the
    /// window owns but a person cannot fully see or touch (a display cutout, a
    /// rounded corner, a home indicator).
    ///
    /// Fed by `teksilo-app` from
    /// `teksilo_platform::safe_area`, which reads the window on macOS and
    /// answers `ZERO` everywhere else because no other desktop platform
    /// reports one. Overlays clamp into what is left; the root layout
    /// proposal is deliberately **not** shrunk — a safe area moves what floats
    /// over the content, not the content.
    pub fn set_safe_area(&mut self, insets: teksilo_canvas::EdgeInsets) {
        if self.safe_area != insets {
            self.safe_area = insets;
            // Overlay placement is recomputed from scratch by every layout
            // pass, so the change reaches the screen as soon as one runs; the
            // frame request is what guarantees one does.
            self.request_frame();
        }
    }

    /// The safe-area insets most recently set (`ZERO` by default).
    pub fn safe_area(&self) -> teksilo_canvas::EdgeInsets {
        self.safe_area
    }

    /// Report a rectangle of the window currently covered from outside the
    /// tree — a soft keyboard, a platform IME candidate window — in
    /// window-logical pixels, or `None` when nothing covers it.
    ///
    /// A **rectangle**, not a named edge, because that is what a platform
    /// reports and because the placement code resolves it by keeping the
    /// largest free slab rather than by insetting an edge: a keyboard at the
    /// bottom gives the band above it, a candidate window at a side gives the
    /// band beside it, and neither needs the platform to say which edge it
    /// came from.
    ///
    /// Scope: like the safe area, this reaches **overlay placement only**. The
    /// root layout proposal keeps the whole window, so a scroll container
    /// still extends behind the keyboard and nothing reflows when one rises —
    /// which is what the desktop convention wants, and what keeps a keyboard
    /// appearing from being a full relayout of the document. Bringing a
    /// focused field out from behind the band is a scroll, against
    /// [`usable_viewport`](Self::usable_viewport), not a resize.
    pub fn set_occluded_inset(&mut self, occluded: Option<Rect>) {
        if self.occluded_inset != occluded {
            self.occluded_inset = occluded;
            self.request_frame();
        }
    }

    /// The occluding rectangle most recently set (`None` by default).
    pub fn occluded_inset(&self) -> Option<Rect> {
        self.occluded_inset
    }

    /// The viewport overlays are placed into: the last laid-out window size,
    /// less the safe area, less anything covering it.
    ///
    /// The same rectangle `position_overlays` clamps into, exposed so a
    /// consumer that must put something *in front of* a keyboard — a
    /// scroll-into-view for the focused field — can ask for it rather than
    /// re-deriving it.
    pub fn usable_viewport(&self) -> Rect {
        let proposal = self.last_proposal();
        let size = teksilo_canvas::Size::new(
            proposal.width.unwrap_or(0.0),
            proposal.height.unwrap_or(0.0),
        );
        self.overlay_viewport_for(size)
            .usable(self.layout_direction)
    }

    /// Build the overlay viewport for a window of `size`, folding in the
    /// safe area and the occluding rectangle.
    pub(crate) fn overlay_viewport_for(
        &self,
        size: teksilo_canvas::Size,
    ) -> crate::overlay::OverlayViewport {
        crate::overlay::OverlayViewport::new(size)
            .with_safe_area(self.safe_area)
            .with_occluded(self.occluded_inset)
    }

    /// Ask the platform to show (`true`) or hide (`false`) its on-screen
    /// keyboard.
    ///
    /// Recorded here rather than pushed straight at the window because the one
    /// thing the request must not do is re-assert IME allowance while a
    /// composition is live, and the IME-allowance state lives in the app
    /// layer's per-window reconcile. `teksilo-app` takes the request once per
    /// dispatch, after that reconcile, and applies it against the platform's
    /// [`SoftKeyboardSupport`](crate::window::SoftKeyboardSupport) answer.
    pub fn request_soft_keyboard(&mut self, visible: bool) {
        self.soft_keyboard_request = Some(visible);
    }

    /// Take the pending soft-keyboard request, if any. Called by the app layer
    /// once per dispatch.
    pub fn take_soft_keyboard_request(&mut self) -> Option<bool> {
        self.soft_keyboard_request.take()
    }

    /// Mark a widget as clipping its children to its bounds (scroll areas).
    pub fn set_clips_children(&mut self, id: WidgetId, clips: bool) {
        self.arena.set_clips_children(id, clips);
    }

    /// Apply a `HandlerSet` to an existing node in the arena, routed
    /// into the rebuild-cleared `handlers` slot (the widget's own
    /// self-applied handlers).
    /// Register any *bound* builder-level accessibility Props
    /// (`access_hidden` / `access_label` / `access_description` /
    /// `access_value`) at `BindingLevel::AccessibilityOnly`, so that a change
    /// to the underlying signal flips `a11y_dirty` and the AccessKit tree
    /// re-walks — re-resolving the announced hidden-state / name / description
    /// / value — without a visual relayout. Static Props are ignored by
    /// `register_if_bound`. Takes the registry explicitly (rather than `&self`)
    /// so insertion-path callers can keep a disjoint `&mut self.arena` borrow
    /// on the node alive.
    fn register_access_prop_bindings(
        access: &crate::widget_builder::AccessibilityOverrides,
        id: WidgetId,
        registry: &crate::binding::BindingRegistry,
    ) {
        use crate::binding::BindingLevel::AccessibilityOnly;
        if let Some(p) = access.hidden.as_ref() {
            p.register_if_bound(id, registry, AccessibilityOnly);
        }
        if let Some(p) = access.label.as_ref() {
            p.register_if_bound(id, registry, AccessibilityOnly);
        }
        if let Some(p) = access.description.as_ref() {
            p.register_if_bound(id, registry, AccessibilityOnly);
        }
        if let Some(p) = access.value.as_ref() {
            p.register_if_bound(id, registry, AccessibilityOnly);
        }
    }

    pub(crate) fn apply_self_handler_set(
        &mut self,
        id: WidgetId,
        mut handler_set: crate::widget_builder::HandlerSet,
    ) {
        // `visible_when` needs the binding registry (which the arena lacks), so
        // pull it out here and apply it via `self.visible_when` after.
        let visible_when = handler_set.visible_when.take();
        let content_language = handler_set.content_language.take();
        let access_objects = handler_set.access_objects.take();
        // Same reason for the reactive access Props: the arena can't reach the
        // registry, so register them here before handing the set to the arena.
        if let Some(access) = handler_set.access.as_ref() {
            Self::register_access_prop_bindings(access, id, &self.binding_registry);
        }
        self.arena
            .apply_handler_set(id, handler_set, crate::arena::HandlerScope::Own);
        if let Some(prop) = visible_when {
            self.visible_when(id, prop);
        }
        if let Some(language) = content_language {
            self.install_content_language(id, language);
        }
        if let Some(objects) = access_objects {
            self.install_access_objects(id, objects);
        }
    }

    /// Apply a `HandlerSet` to an existing node as *external* handlers —
    /// the kind attached by a composing parent via
    /// `BuildContext::apply_handlers(child_id, ...)` or by the
    /// `WidgetBuilder` chain at insertion time. These persist across
    /// the target widget's own rebuilds.
    pub(crate) fn apply_external_handler_set(
        &mut self,
        id: WidgetId,
        mut handler_set: crate::widget_builder::HandlerSet,
    ) {
        // See `apply_self_handler_set`: route `visible_when`, the language and
        // the reactive access Props through the registry (the arena can't
        // reach it).
        let visible_when = handler_set.visible_when.take();
        let content_language = handler_set.content_language.take();
        let access_objects = handler_set.access_objects.take();
        if let Some(access) = handler_set.access.as_ref() {
            Self::register_access_prop_bindings(access, id, &self.binding_registry);
        }
        self.arena
            .apply_handler_set(id, handler_set, crate::arena::HandlerScope::External);
        if let Some(prop) = visible_when {
            self.visible_when(id, prop);
        }
        if let Some(language) = content_language {
            self.install_content_language(id, language);
        }
        if let Some(objects) = access_objects {
            self.install_access_objects(id, objects);
        }
    }

    /// Append an accessibility `labelled_by` relation onto an already-mounted
    /// node, *preserving* any overrides the widget already carries — unlike
    /// `apply_external_handler_set`, which replaces the whole override struct.
    /// Used by container widgets (e.g. `FormLayout`) to name a field after its
    /// label once both ids are known. Idempotent: re-adding the same target is
    /// a no-op, so a composite may re-register the relation on every rebuild.
    ///
    /// Both ends are resolved through layout wrappers first (see
    /// [`labelled_field_end`](Self::labelled_field_end) and
    /// [`labelled_label_end`](Self::labelled_label_end)), because the
    /// container only knows the ids it was handed, and a `FixedSize` or a
    /// `VStack` around a field or a label is a node no reader keeps.
    pub(crate) fn push_access_labelled_by(&mut self, id: WidgetId, label_id: WidgetId) {
        let id = self.labelled_field_end(id);
        let label_id = self.labelled_label_end(label_id);
        if let Some(node) = self.arena.get_mut(id) {
            let overrides = node.access_overrides.get_or_insert_with(|| {
                Box::new(crate::widget_builder::AccessibilityOverrides::default())
            });
            // A composite that names itself from its content re-registers the
            // relation on every rebuild. Appending blindly would concatenate the
            // title into the name once per rebuild.
            if overrides.labelled_by.contains(&label_id) {
                return;
            }
            overrides.labelled_by.push(label_id);
            self.a11y_dirty = true;
        }
    }

    /// The node a `labelled_by` relation pushed onto `id` should sit on.
    ///
    /// `id` itself when it holds focus or hands its node to a proxy
    /// ([`Widget::accessibility_proxy`]),
    /// or when its own node is one a reader keeps. Otherwise `id` is a layout
    /// wrapper the consumer prunes, and a relation on it names nothing; the
    /// relation goes to the one control inside it instead: the outermost
    /// descendant that holds focus or has a proxy, so a composite such as a
    /// `DateEdit` takes it and hands it on to its field at walk time, and a
    /// rebuild of the composite's inside does not strand it. With no such
    /// control, or several (a field and a browse button), `id` is kept and
    /// nothing is guessed. Only descendants already built are found.
    fn labelled_field_end(&self, id: WidgetId) -> WidgetId {
        // A composite asking about itself from its own `build()` is a
        // placeholder in the arena at that moment: its node and proxy are
        // unknown, so the id stays as it is.
        if self.is_mid_build(id) {
            return id;
        }
        let speaks = |w: WidgetId| {
            self.arena
                .get(w)
                .is_some_and(|node| self.is_node_focusable(node))
                || self.live_accessibility_proxy(w).is_some()
        };
        if !self.arena.is_active(id) || speaks(id) || !self.is_pruned_wrapper(id) {
            return id;
        }
        let found = self.outermost_descendants(id, speaks);
        match found.as_slice() {
            [only] => *only,
            _ => id,
        }
    }

    /// The node a `labelled_by` relation should point at to name something
    /// with `label_id`.
    ///
    /// `label_id` itself when its node has a name or a value to give (see
    /// `has_name_to_give`). Otherwise, the one descendant that has: a label
    /// text inside a `FixedSize` or a `Padding`. With none, or several,
    /// `label_id` is kept.
    fn labelled_label_end(&self, label_id: WidgetId) -> WidgetId {
        if self.is_mid_build(label_id) {
            return label_id;
        }
        // A label that is a node a reader keeps (a control, a group) is
        // pointed at as it is, named or not: only a layout wrapper is seen
        // through, never into a control's parts.
        if !self.arena.is_active(label_id)
            || self.has_name_to_give(label_id)
            || !self.is_pruned_wrapper(label_id)
        {
            return label_id;
        }
        let found = self.outermost_descendants(label_id, |w| self.has_name_to_give(w));
        match found.as_slice() {
            [only] => *only,
            _ => label_id,
        }
    }

    /// Whether `id` is being built right now: its widget is out of the arena,
    /// a placeholder in its place.
    fn is_mid_build(&self, id: WidgetId) -> bool {
        self.arena
            .get(id)
            .is_some_and(|node| node.widget.type_name().ends_with("PlaceholderWidget"))
    }

    /// Whether `id`'s own node is one the consumer drops: a
    /// `GenericContainer` or `Unknown` role with no name and no value.
    fn is_pruned_wrapper(&self, id: WidgetId) -> bool {
        use accesskit::Role;
        let builder = self.build_overridden_builder(id);
        let empty = |s: Option<&str>| s.is_none_or(|s| s.trim().is_empty());
        matches!(builder.role(), Role::GenericContainer | Role::Unknown)
            && empty(builder.name())
            && empty(builder.value())
    }

    /// The active strict descendants of `id` that match `hit`, without
    /// descending into one once found, in document order.
    fn outermost_descendants(&self, id: WidgetId, hit: impl Fn(WidgetId) -> bool) -> Vec<WidgetId> {
        let mut found = Vec::new();
        let mut stack: Vec<WidgetId> = self.arena.children(id).iter().rev().copied().collect();
        while let Some(w) = stack.pop() {
            if !self.arena.is_active(w) {
                continue;
            }
            if hit(w) {
                found.push(w);
                continue;
            }
            stack.extend(self.arena.children(w).iter().rev().copied());
        }
        found
    }

    /// Append an accessibility `described_by` relation onto an already-mounted
    /// node, preserving existing overrides (the `described_by` counterpart of
    /// [`push_access_labelled_by`](Self::push_access_labelled_by)).
    pub(crate) fn push_access_described_by(&mut self, id: WidgetId, target_id: WidgetId) {
        if let Some(node) = self.arena.get_mut(id) {
            let overrides = node.access_overrides.get_or_insert_with(|| {
                Box::new(crate::widget_builder::AccessibilityOverrides::default())
            });
            if overrides.described_by.contains(&target_id) {
                return;
            }
            overrides.described_by.push(target_id);
            self.a11y_dirty = true;
        }
    }

    /// Set a per-child alignment override on a widget.
    pub fn set_alignment(&mut self, id: WidgetId, alignment: teksilo_tokens::Alignment) {
        self.arena.set_alignment_override(id, alignment);
    }

    /// Get the binding registry for registering State→Widget bindings.
    pub fn binding_registry(&self) -> &crate::binding::BindingRegistry {
        &self.binding_registry
    }

    /// Shared access to the shortcut registry. Widgets register their
    /// default shortcuts through here during `build()` (via
    /// `BuildContext::register_shortcut`); settings UIs and
    /// persistence layers read and mutate overrides directly.
    pub fn shortcut_registry(&self) -> &crate::shortcut::ShortcutRegistry {
        &self.shortcut_registry
    }

    pub fn shortcut_registry_mut(&mut self) -> &mut crate::shortcut::ShortcutRegistry {
        &mut self.shortcut_registry
    }

    /// Install a one-shot key-capture callback, returning a
    /// [`CaptureHandle`](crate::shortcut::CaptureHandle) whose `Drop`
    /// cancels the capture if it hasn't already fired. The next
    /// `KeyDown` the tree receives bypasses shortcut-registry lookup
    /// and invokes the callback with:
    /// - the captured [`KeyStroke`](crate::shortcut::KeyStroke)
    /// - mutable access to the registry (rebind in-place)
    /// - a mutable [`EventContext`] (so the handler can also emit
    ///   commands, send intents, dismiss overlays, …)
    ///
    /// Calling this while a previous capture is armed creates a
    /// **separate** slot; the prior handle, when eventually dropped,
    /// cancels only its own (now-orphaned) slot. The new capture
    /// wins.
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
        self.key_capture = Some(slot.clone());
        crate::shortcut::CaptureHandle::new(slot)
    }

    /// Cancel any currently-armed key capture without invoking it.
    /// Equivalent to dropping the [`CaptureHandle`](crate::shortcut::CaptureHandle),
    /// but exposed here so callers that lost the handle (or never
    /// kept one) can still bail out.
    pub fn cancel_key_capture(&mut self) {
        if let Some(slot) = self.key_capture.take() {
            slot.borrow_mut().take();
        }
    }

    /// Whether a key-capture callback is currently armed.
    pub fn is_capturing_keys(&self) -> bool {
        self.key_capture
            .as_ref()
            .map(|slot| slot.borrow().is_some())
            .unwrap_or(false)
    }

    /// Consume any pending key-capture callback. Used internally by
    /// the dispatch path — returns the boxed closure so the caller
    /// can invoke it once the KeyStroke has been constructed. Also
    /// drops the outer `Option<Rc<...>>` so `is_capturing_keys` goes
    /// back to `false`.
    pub(crate) fn take_key_capture(&mut self) -> Option<crate::shortcut::KeyCaptureCallback> {
        let slot = self.key_capture.take()?;
        slot.borrow_mut().take()
    }

    /// Append an [`Action`](crate::action::Action) to a widget's arena
    /// node. Invoked by `BuildContext::register_action`; not meant
    /// to be called directly.
    /// Record that `widget_id` edits text. Replaces any previous registration
    /// from the same widget, so a rebuild re-points rather than accumulating.
    pub(crate) fn push_text_surface(
        &mut self,
        widget_id: WidgetId,
        surface: std::rc::Rc<dyn crate::text_surface::TextSurface>,
    ) {
        self.text_surfaces.insert(widget_id, surface);
    }

    /// A cloneable view of this tree's text surfaces, for a caller that must ask
    /// the question later, without a `&WidgetTree` in hand.
    ///
    /// What a host hands a window's platform text-input bridge, which the
    /// platform calls back while no tree is in reach: it answers for the
    /// focused widget with
    /// [`TextSurfaces::with_focused_input_document`](crate::text_surface::TextSurfaces::with_focused_input_document).
    pub fn text_surfaces(&self) -> crate::text_surface::TextSurfaces {
        self.text_surfaces.clone()
    }

    /// The text-editing widget that currently holds the keyboard focus.
    ///
    /// `None` when focus is elsewhere — or nowhere — which is exactly what a
    /// host needs in order to know that a text chord is safe to route itself.
    pub fn focused_text_surface(
        &self,
    ) -> Option<std::rc::Rc<dyn crate::text_surface::TextSurface>> {
        self.text_surfaces.focused()
    }

    /// Is the keyboard focus inside a widget that edits text?
    ///
    /// The cheap half of [`focused_text_surface`](Self::focused_text_surface),
    /// for a host that only needs to decide whether to step aside.
    pub fn focused_is_text_surface(&self) -> bool {
        self.text_surfaces.focused_is_text_surface()
    }

    pub(crate) fn push_action(&mut self, widget_id: WidgetId, action: crate::action::Action) {
        if let Some(node) = self.arena.get_mut(widget_id) {
            node.actions.push(action);
        }
    }

    /// Telemetry dispatch tap. Looks up a registered
    /// [`crate::telemetry::TelemetryContext`] in `app_state` and emits
    /// an `intent.dispatched` event with the intent's name. No-op when
    /// no telemetry is configured. Errors and consent gating are
    /// handled inside the reporter — this site only needs to call
    /// `record`.
    fn tap_intent_dispatched(&self, intent: &crate::intent::Intent) {
        let Some(tcx) = self
            .app_context()
            .app_state::<crate::telemetry::TelemetryContext>()
        else {
            return;
        };
        let install_id = tcx.reporter.install_id();
        let props = [
            crate::telemetry::Prop {
                key: "name",
                value: crate::telemetry::PropValue::StaticStr(intent.name),
            },
            crate::telemetry::Prop {
                key: "source",
                value: crate::telemetry::PropValue::Enum {
                    variant: intent.source.as_str(),
                },
            },
        ];
        let event = crate::telemetry::Event {
            name: "intent.dispatched",
            category: crate::telemetry::EventCategory::Intent,
            timestamp: std::time::SystemTime::now(),
            install_id,
            session_id: &tcx.session_id,
            schema_version: tcx.schema_version,
            props: &props,
        };
        tcx.reporter.record(&event);
    }

    /// Histogram of widget concrete-type names across the active
    /// arena. Used by the `widget.census` telemetry emitter to surface
    /// "which widgets does this app actually use" data back to the
    /// framework. Keyed by
    /// `std::any::type_name::<T>()` of the concrete widget — a
    /// dotted, fully-qualified path like
    /// `teksilo_widgets::button::Button`.
    ///
    /// `&'static str` keys: `type_name_of_val` returns a
    /// compile-time string, so the histogram preserves the static
    /// lifetime all the way to the wire-format prop. This avoids
    /// any allocation for the type-name strings themselves.
    ///
    /// Cost: one `Box<dyn Widget>` indirection per active node plus
    /// a `HashMap` insert. Sub-millisecond on arenas with thousands
    /// of widgets. Safe to call every frame in tests; in production
    /// gate behind a periodic ticker (hourly or on-idle).
    pub fn widget_type_histogram(&self) -> std::collections::HashMap<&'static str, u32> {
        let mut out = std::collections::HashMap::<&'static str, u32>::new();
        for id in self.arena.active_ids_iter() {
            if let Some(node) = self.arena.get(id) {
                // `Widget::type_name` is monomorphized per impl, so
                // calling through the vtable correctly resolves to
                // the concrete type — `type_name_of_val(&*widget)`
                // alone would collapse to `"dyn teksilo_core::widget::Widget"`.
                let name: &'static str = node.widget.type_name();
                *out.entry(name).or_insert(0) += 1;
            }
        }
        out
    }

    /// Number of active widgets in the arena. Cheap; matches the
    /// totals returned by `widget_type_histogram` when summed.
    pub fn active_widget_count(&self) -> usize {
        self.arena.active_ids_iter().count()
    }

    /// Enqueue an intent for dispatch from `source`. Called from
    /// `collect_from_ctx` after a handler runs `ctx.send_intent(...)`
    /// and from the KeyDown shortcut-interception path.
    ///
    /// The overlays the walk from `source` crosses are recorded now, so
    /// the intent still reaches the widget an overlay is attached to when
    /// the handler that sent it also closed that overlay.
    pub(crate) fn enqueue_intent(
        &mut self,
        source: WidgetId,
        intent: crate::intent::Intent,
        propagate_when_disabled: bool,
    ) {
        let crossings = self.intent_route(source, &[], true).crossings;
        self.enqueue_intent_crossing(source, intent, propagate_when_disabled, crossings);
    }

    /// [`enqueue_intent`](Self::enqueue_intent) with the overlay crossings
    /// recorded earlier, before the overlays they name were closed.
    pub(crate) fn enqueue_intent_crossing(
        &mut self,
        source: WidgetId,
        intent: crate::intent::Intent,
        propagate_when_disabled: bool,
        crossings: Vec<OverlayCrossing>,
    ) {
        let mut intent = intent;
        if let Some(routed) = self.routed_crossings {
            intent.note_crossings(routed);
        }
        self.pending_intents.push(PendingIntent {
            source,
            intent,
            propagate_when_disabled,
            crossings,
        });
    }

    /// The widgets an intent sent from `source` walks through, `source`
    /// first, the overlays the walk crosses on the way (with the open modal
    /// it stopped at, if any), and the content of that modal.
    ///
    /// From a widget the walk goes to its parent. From the content root of
    /// an open overlay, which has none, it goes on to the widget the overlay
    /// is attached to (its [anchor](crate::overlay::OverlayRequest::anchor)),
    /// so a menu row or a popover's button reaches the actions of the
    /// widget the popup belongs to and of its ancestors, up to
    /// the window's root; nested overlays are crossed the same way (a
    /// submenu's anchor is a row of its parent menu). A content root whose
    /// overlay has closed is crossed by `recorded`, the crossings noted when
    /// the intent was sent. The anchor, not the widget focus goes back to
    /// when the overlay closes: that one may be unrelated to the popup (a
    /// context menu opened on a row while a search field has focus), and an
    /// overlay that took no focus has none.
    ///
    /// The walk stops at a root with no overlay, at a widget it has already
    /// passed (an overlay attached to a widget of its own content), and at
    /// the content of an open [modal](crate::overlay::OverlayPlacement::is_modal)
    /// overlay (a dialog in the window, a command palette), which goes first
    /// while it is open, as a native modal window does: its own actions take
    /// what is sent inside it, then of the window-global actions those
    /// registered inside it ([`global_applies_after`](Self::global_applies_after)), and
    /// only what they leave goes on to the page
    /// ([`intent_route`](Self::intent_route)). Its crossing is recorded, to
    /// where its leftovers go on from
    /// ([`modal_resume_point`](Self::modal_resume_point)), so an intent sent
    /// as the modal closes (a dialog's button closing the dialog, then asking
    /// the page for something) walks on from there once it has closed, as
    /// one it leaves while open does.
    pub(crate) fn intent_walk(
        &self,
        source: WidgetId,
        recorded: &[OverlayCrossing],
    ) -> (Vec<WidgetId>, Vec<OverlayCrossing>, Option<WidgetId>) {
        let mut chain = vec![source];
        let mut crossings = Vec::new();
        let mut modal = None;
        let mut current = source;
        loop {
            let next = match self.arena.parent(current) {
                Some(parent) => parent,
                None => {
                    let open = self
                        .overlay_manager
                        .find_by_content(current)
                        .and_then(|id| self.overlay_manager.overlay(id));
                    // An open modal ends this walk, as a native modal window's
                    // tree ends; its crossing is noted for the route on to
                    // the page, and for when it has closed.
                    if let Some(overlay) = open.filter(|overlay| overlay.placement.is_modal()) {
                        crossings.push(OverlayCrossing {
                            content: current,
                            anchor: self.modal_resume_point(overlay),
                        });
                        modal = Some(current);
                        break;
                    }
                    let anchor = open.map(|overlay| overlay.anchor).or_else(|| {
                        recorded
                            .iter()
                            .find(|crossing| crossing.content == current)
                            .map(|crossing| crossing.anchor)
                    });
                    let Some(anchor) = anchor else { break };
                    crossings.push(OverlayCrossing {
                        content: current,
                        anchor,
                    });
                    anchor
                }
            };
            // Only a crossing can lead back into the chain; a tree's own
            // parent links cannot.
            if !crossings.is_empty() && chain.contains(&next) {
                break;
            }
            chain.push(next);
            current = next;
        }
        (chain, crossings, modal)
    }

    /// Where what an open modal leaves goes on to the page from: the widget
    /// it is attached to; when that one is not up any more (a row of the
    /// closed menu that opened the dialog), the widget focus goes back to
    /// when it closes; else the [content root](Self::set_content_root).
    fn modal_resume_point(&self, overlay: &crate::overlay::ActiveOverlay) -> WidgetId {
        [Some(overlay.anchor), overlay.focus_restore]
            .into_iter()
            .flatten()
            .find(|id| self.arena.is_active(*id))
            .or_else(|| self.intent_anchor())
            .unwrap_or(overlay.anchor)
    }

    /// The way an intent sent from `source` goes: the [walk](Self::intent_walk)
    /// from `source`, and, while `past_modals`, from each open modal it stops
    /// at, a further walk from where the modal's leftovers go on
    /// ([`modal_resume_point`](Self::modal_resume_point)): a dialog opened
    /// over the page leaves the page what it does not take, and a dialog
    /// opened over another leaves it to that one first. A key's intent stays
    /// in the first modal (`past_modals` false), as a key pressed in a modal
    /// window reaches nothing of the window it blocks, and so does a row of
    /// the native menu bar's
    /// ([`Intent::kept_in_modal`](crate::intent::Intent::kept_in_modal)). The route stops where
    /// it would walk again through a widget it has passed.
    pub(crate) fn intent_route(
        &self,
        source: WidgetId,
        recorded: &[OverlayCrossing],
        past_modals: bool,
    ) -> IntentRoute {
        let mut route = IntentRoute {
            legs: Vec::new(),
            crossings: Vec::new(),
        };
        let mut start = source;
        loop {
            let (chain, crossings, modal) = self.intent_walk(start, recorded);
            route.crossings.extend(crossings);
            route.legs.push(IntentLeg { chain, modal });
            if modal.is_none() || !past_modals {
                break;
            }
            // The last crossing is the modal's, to where its leftovers go.
            let Some(next) = route.crossings.last().map(|crossing| crossing.anchor) else {
                break;
            };
            if route.legs.iter().any(|leg| leg.chain.contains(&next)) {
                break;
            }
            start = next;
        }
        route
    }

    /// The content of the first open modal on the walk from `owner`, if any:
    /// the modal a window-global action or shortcut registered by `owner`
    /// belongs to.
    fn modal_of(&self, owner: WidgetId) -> Option<WidgetId> {
        self.intent_walk(owner, &[]).2
    }

    /// Whether a window-global shortcut registered by `owner` applies to a
    /// key whose walk stopped at the modal `modal`: always with no modal, and
    /// otherwise only when `owner` sits inside that modal (on the walk from
    /// `owner`, which crosses popovers opened inside it). A native modal
    /// window's tree has the shortcuts of its own widgets and none of the
    /// window it blocks; an in-tree modal behaves the same for keys. An
    /// intent goes on past the modal ([`intent_route`](Self::intent_route)).
    ///
    /// Not asked for the tree's own shortcuts (the standard edits), which
    /// apply in a modal whoever re-registered them
    /// (`select_shortcut_for_focus`).
    pub(crate) fn global_applies(&self, owner: WidgetId, modal: Option<WidgetId>) -> bool {
        modal.is_none_or(|modal| self.modal_of(owner) == Some(modal))
    }

    /// The window-global actions an intent on `route` is offered after the
    /// walk `leg` (an index into `route.legs`): those registered inside the
    /// modal the leg stopped at; after the last leg, unless the route ends at
    /// a modal, every one not offered yet (all of them for a route with no
    /// modal on its way).
    fn global_applies_after(&self, owner: WidgetId, route: &IntentRoute, leg: usize) -> bool {
        let owner_modal = self.modal_of(owner);
        match route.legs[leg].modal {
            Some(modal) if owner_modal == Some(modal) => true,
            _ if leg + 1 < route.legs.len() || route.ends_at_a_modal() => false,
            _ => owner_modal.is_none_or(|owner_modal| !route.modals().any(|m| m == owner_modal)),
        }
    }

    /// Dispatch every queued intent. Handlers may call
    /// `ctx.send_intent(...)` to enqueue more; the loop consumes
    /// those too until the queue drains. No ordering guarantee
    /// beyond "first-enqueued is first-dispatched"; the `pop` path
    /// uses `remove(0)` to keep that FIFO behavior.
    ///
    /// With [`set_records_unclaimed_intents`](Self::set_records_unclaimed_intents)
    /// on, an intent no action took is kept for
    /// [`take_unclaimed_intents`](Self::take_unclaimed_intents). One with a
    /// shortcut's source is kept on the shortcut's terms
    /// ([`keeps_unclaimed`](Self::keeps_unclaimed)): only when the
    /// application tree takes it. Shortcuts do not dispatch through this
    /// drain; the check covers an intent re-sent with the shortcut's source.
    pub(crate) fn drain_pending_intents(&mut self, ops: &mut dyn crate::window::WindowOps) {
        while !self.pending_intents.is_empty() {
            let PendingIntent {
                source,
                intent,
                propagate_when_disabled,
                crossings,
            } = self.pending_intents.remove(0);
            let intent = self.sent_here(intent);
            let keep = self.keeps_unclaimed(&intent).then(|| intent.clone());
            let consumed = self.dispatch_intent_with(
                source,
                intent,
                propagate_when_disabled,
                &mut *ops,
                true,
                &crossings,
            );
            if !consumed && let Some(intent) = keep {
                self.keep_unclaimed(intent, &mut *ops);
            }
        }
    }

    /// Whether `intent`, once no action of this tree takes it, is kept for
    /// [`take_unclaimed_intents`](Self::take_unclaimed_intents): always while
    /// recording is on, except a shortcut's. That one is kept only when the
    /// [application scope](Self::set_application_scope) takes it; otherwise
    /// its key falls through to the focused widget (`Ctrl+C` copies in an
    /// editor), and acting on it in another tree as well would run two
    /// things for one chord.
    pub(crate) fn keeps_unclaimed(&self, intent: &crate::intent::Intent) -> bool {
        self.unclaimed_intents.is_some()
            && (intent.source != crate::telemetry::IntentSource::Shortcut
                || self
                    .application_scope
                    .as_ref()
                    .is_some_and(|scope| scope.takes(intent.name)))
    }

    /// Keep `intent`, which no action of this tree took, for
    /// [`take_unclaimed_intents`](Self::take_unclaimed_intents), with the
    /// activation token of the event being dispatched while `ops` still
    /// holds it unused, taken from `ops`, so the tree it crosses to can
    /// activate a window with it and nothing else uses it twice.
    pub(crate) fn keep_unclaimed(
        &mut self,
        mut intent: crate::intent::Intent,
        ops: &mut dyn crate::window::WindowOps,
    ) {
        if intent.crossings() >= MAX_INTENT_CROSSINGS {
            // In every build, once each time a chain reaches the bound (the
            // chain ends here): the symptom, a command that runs over and
            // over or stops, is the user's in a release build too.
            eprintln!(
                "teksilo: intent `{}` was not offered to another tree: {MAX_INTENT_CROSSINGS} \
                 crossings between trees led to it, so two actions in two trees are likely \
                 answering each other's intents",
                intent.name
            );
            return;
        }
        if let Some(unclaimed) = self.unclaimed_intents.as_mut() {
            intent.note_activation_token(ops.take_activation_token());
            unclaimed.push(intent);
        }
    }

    /// `intent`, sent in this tree, with this tree's window noted as
    /// [the one it was sent in](crate::intent::Intent::origin_window) unless
    /// it names one already.
    pub(crate) fn sent_here(&self, mut intent: crate::intent::Intent) -> crate::intent::Intent {
        intent.note_origin_window(self.window_state.as_ref().map(|state| state.id()));
        intent
    }

    /// Share `scope`, what the application tree takes, with this tree: a
    /// shortcut whose intent nothing in this tree takes is kept for the
    /// application tree when the scope takes it, and its key falls through
    /// to the focused widget otherwise. `None` (the default) offers no
    /// shortcut to the application tree. `teksilo-app` sets one scope on
    /// every window's tree.
    #[doc(hidden)]
    pub fn set_application_scope(&mut self, scope: Option<crate::action::ApplicationScope>) {
        self.application_scope = scope;
    }

    /// Fill `scope` with what this tree, as the application tree, takes:
    /// the actions an intent [routed](Self::dispatch_routed_intent) here
    /// would be offered (on the walk from the focused widget, or from the
    /// content root, to the root, then the global actions), as
    /// [`can_handle_from`](Self::can_handle_from) would find them. Call it again
    /// whenever this tree may have changed its actions or its focus;
    /// `teksilo-app` does each time the application tree has run.
    #[doc(hidden)]
    pub fn publish_application_scope(&self, scope: &crate::action::ApplicationScope) {
        let actions = self
            .routed_anchor()
            .map(|anchor| {
                self.actions_on_route(anchor, &[], true)
                    .into_iter()
                    .map(|action| {
                        (
                            action.intent,
                            action.enabled_when.clone(),
                            action.availability(),
                            action.pass_on(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        scope.replace(actions);
    }

    /// Where an intent routed from another tree starts: the focused widget,
    /// else the [content root](Self::set_content_root).
    fn routed_anchor(&self) -> Option<WidgetId> {
        self.focused
            .filter(|id| self.arena.is_active(*id))
            .or_else(|| self.intent_anchor())
    }

    /// The actions an intent sent from `source` is offered, in the order
    /// [`dispatch_intent`](Self::dispatch_intent) offers them, along its
    /// [route](Self::intent_route): on each active, enabled widget of each
    /// walk, the first action of each intent name (a second one for the
    /// same name on the same widget is never reached), after a walk stopped
    /// at an open modal the window-global actions registered inside it, and
    /// last the other window-global actions. `past_modals` false asks for an
    /// intent an open modal keeps (a shortcut's, a native menu bar row's),
    /// which ends at the first one. Enabled or not, available or not: the
    /// caller reads
    /// [`Action::is_enabled`](crate::action::Action::is_enabled) (a
    /// dispatch's question) or `Action::is_available` (a menu row's) when it
    /// needs to.
    pub(crate) fn actions_on_route(
        &self,
        source: WidgetId,
        crossings: &[OverlayCrossing],
        past_modals: bool,
    ) -> Vec<&crate::action::Action> {
        let mut actions = Vec::new();
        let route = self.intent_route(source, crossings, past_modals);
        for (leg, IntentLeg { chain, .. }) in route.legs.iter().enumerate() {
            for &id in chain {
                if !self.arena.is_active(id) || !self.arena.is_enabled(id) {
                    continue;
                }
                let Some(node) = self.arena.get(id) else {
                    continue;
                };
                for (index, action) in node.actions.iter().enumerate() {
                    if node.actions[..index]
                        .iter()
                        .all(|earlier| earlier.intent != action.intent)
                    {
                        actions.push(action);
                    }
                }
            }
            actions.extend(
                self.global_actions
                    .iter()
                    .filter(|(owner, _)| self.global_applies_after(*owner, &route, leg))
                    .map(|(_, action)| action),
            );
        }
        actions
    }

    /// Whether an intent named `name`, sent from the focused widget, would be
    /// handled, by the same lookup a dispatch makes and without running
    /// anything: an enabled action on the walk from the logical focus to the
    /// root (crossing from a popup to the widget it is attached to, and from
    /// an open modal, after its own actions and the window-global ones
    /// registered inside it, on to the page), a window-global one, or, for a
    /// window with an [application scope](Self::set_application_scope), one
    /// of the application tree's. What a menu row asks to grey itself out.
    ///
    /// The logical focus is where a command chosen in an in-window menu is
    /// sent from: the focused widget, except while focus is in an open menu
    /// or popup, where it is the widget the outermost menu of that chain
    /// names as its command source, else the one it gives focus back to when
    /// it closes (the editor under a menu bar's dropdown, whether a click
    /// opened it or F10 did: after F10 focus goes back to the bar's title,
    /// but the bar names the editor focused before it as the command
    /// source, and a chosen command goes there); the focused widget itself
    /// when that one is gone; with nothing focused, the content of the
    /// topmost open modal overlay, as if focus were in it, else the
    /// [content root](Self::set_content_root). To ask from the focused
    /// widget as it is, inside a popup included, as the native menu bar
    /// sends, pass [`live_command_focus`](Self::live_command_focus) to
    /// [`can_handle_from`](Self::can_handle_from).
    ///
    /// The answer is the one of the action a dispatch would stop at: the
    /// first on the route that is enabled (a disabled one is passed by, as
    /// a dispatch passes it) and does not
    /// [pass the intent on](crate::action::ActionBuilder::passes_on_when)
    /// now (a read-only field's Cut). That action handles it when it
    /// [has something to act on](crate::action::ActionBuilder::available_when);
    /// when it has not (a text field's `edit.copy` with nothing selected),
    /// the intent is not handled, though a page's own Copy further up would
    /// be: a Copy chosen there stops at the field, which a dispatch would
    /// still run. With no such action on the route, the application tree's
    /// answer counts. Two answers are approximate, and say "handled": an
    /// action built with
    /// [`on_invoke_with_response`](crate::action::ActionBuilder::on_invoke_with_response)
    /// that may decline when it runs without saying when, and an application
    /// action, as the application tree last published it.
    #[doc(hidden)]
    pub fn can_handle(&self, name: &str) -> bool {
        self.command_focus()
            .is_some_and(|source| self.can_handle_from(source, name))
    }

    /// Every intent name [`can_handle_from`](Self::can_handle_from) answers
    /// true for from `source`, sorted, each once: one walk, for a caller
    /// that would otherwise ask for many names (the native menu bar's rows),
    /// and an answer two turns can compare to see that nothing changed.
    #[doc(hidden)]
    pub fn handled_intents_from(&self, source: WidgetId) -> Vec<&'static str> {
        self.handled_intents_on_route(source, true)
    }

    /// [`handled_intents_from`](Self::handled_intents_from) for an intent an
    /// open modal overlay keeps, as it keeps a key's
    /// ([`Intent::kept_in_modal`](crate::intent::Intent::kept_in_modal)):
    /// with focus in a dialog presented in the window, what the dialog and
    /// the application tree take, none of the page's. What the native menu
    /// bar's rows ask, which are input as a key is.
    #[doc(hidden)]
    pub fn handled_intents_kept_in_modal_from(&self, source: WidgetId) -> Vec<&'static str> {
        self.handled_intents_on_route(source, false)
    }

    fn handled_intents_on_route(&self, source: WidgetId, past_modals: bool) -> Vec<&'static str> {
        // Each name is decided by the action a dispatch would stop at.
        let mut decided: Vec<(&'static str, bool)> = Vec::new();
        for action in self.actions_on_route(source, &[], past_modals) {
            if !action.passes_on() && decided.iter().all(|(name, _)| *name != action.intent) {
                decided.push((action.intent, action.is_available()));
            }
        }
        // The tree's own focus region commands, when no action decided them.
        // Either direction has a target exactly when one region in scope has a
        // focusable of its own, so one walk answers both.
        let undecided: Vec<&'static str> = [
            crate::shortcut::NEXT_REGION,
            crate::shortcut::PREVIOUS_REGION,
        ]
        .into_iter()
        .filter(|name| decided.iter().all(|(decided, _)| decided != name))
        .collect();
        if !undecided.is_empty() && self.region_cycle_target_from(Some(source), true).is_some() {
            decided.extend(undecided.into_iter().map(|name| (name, true)));
        }
        let mut names: Vec<&'static str> = decided
            .iter()
            .filter_map(|(name, available)| available.then_some(*name))
            .collect();
        if let Some(scope) = &self.application_scope {
            names.extend(
                scope
                    .taken()
                    .into_iter()
                    .filter(|name| decided.iter().all(|(decided, _)| decided != name)),
            );
        }
        names.sort_unstable();
        names.dedup();
        names
    }

    /// Where an intent sent from focus by a handler outside every overlay
    /// (an app callback, an item of the native menu bar) starts: the focused
    /// widget as it is, inside an open popup included; with nothing focused,
    /// the content of the topmost open modal overlay, else the
    /// [content root](Self::set_content_root). Pass it to
    /// [`can_handle_from`](Self::can_handle_from) to ask what such an intent
    /// would find. [`can_handle`](Self::can_handle) asks from the logical
    /// focus instead, where a row of an in-window menu sends from.
    #[doc(hidden)]
    pub fn live_command_focus(&self) -> Option<WidgetId> {
        self.focus_or_modal().or_else(|| self.intent_anchor())
    }

    /// [`can_handle`](Self::can_handle), for an intent sent from `source`.
    #[doc(hidden)]
    pub fn can_handle_from(&self, source: WidgetId, name: &str) -> bool {
        self.can_handle_on_route(source, name, true)
    }

    /// [`can_handle_from`](Self::can_handle_from) for an intent an open
    /// modal overlay keeps, as
    /// [`handled_intents_kept_in_modal_from`](Self::handled_intents_kept_in_modal_from)
    /// answers.
    #[doc(hidden)]
    pub fn can_handle_kept_in_modal_from(&self, source: WidgetId, name: &str) -> bool {
        self.can_handle_on_route(source, name, false)
    }

    fn can_handle_on_route(&self, source: WidgetId, name: &str, past_modals: bool) -> bool {
        match self
            .actions_on_route(source, &[], past_modals)
            .into_iter()
            .find(|action| action.intent == name && !action.passes_on())
        {
            Some(action) => action.is_available(),
            None => {
                crate::shortcut::region_direction(name).is_some_and(|forward| {
                    self.region_cycle_target_from(Some(source), forward)
                        .is_some()
                }) || self
                    .application_scope
                    .as_ref()
                    .is_some_and(|scope| scope.offers(name))
            }
        }
    }

    /// A signal that says whether an intent named `name` would be handled,
    /// as [`can_handle`](Self::can_handle) answers, for widget `id`: a menu
    /// row that greys out when nothing on its route takes its command.
    ///
    /// The tree keeps it current at the start of every layout pass while
    /// `id` is active, before the bindings are flushed, so a row bound to it
    /// is right on the frame it is first drawn and follows focus, the
    /// actions on the route and the application scope from then on. While
    /// `id` is dormant (a closed menu) the signal keeps its last value.
    /// Asked again for the same widget and name, it returns the same signal;
    /// it goes with the widget.
    #[doc(hidden)]
    pub fn command_available_signal(
        &mut self,
        id: WidgetId,
        name: &'static str,
    ) -> crate::signal::Signal<bool> {
        if let Some((_, _, signal)) = self
            .command_watchers
            .iter()
            .find(|(watcher, intent, _)| *watcher == id && *intent == name)
        {
            return signal.clone();
        }
        let signal = crate::signal::Signal::new(self.can_handle(name));
        self.command_watchers.push((id, name, signal.clone()));
        signal
    }

    /// Bring every active widget's
    /// [`command_available_signal`](Self::command_available_signal) in line
    /// with what [`can_handle`](Self::can_handle) answers now, and forget
    /// the widgets that are gone. Values are computed first and set
    /// afterwards, as `flush_effective_enabled_signals` does: an observer may
    /// change the tree.
    pub(crate) fn flush_command_availability(&mut self) {
        let arena = &self.arena;
        self.command_watchers
            .retain(|(id, _, _)| arena.get(*id).is_some());
        if self.command_watchers.is_empty() {
            return;
        }
        let source = self.command_focus();
        let updates: Vec<(crate::signal::Signal<bool>, bool)> = self
            .command_watchers
            .iter()
            .filter(|(id, _, _)| self.arena.is_active(*id))
            .filter_map(|(_, name, signal)| {
                let now = source.is_some_and(|source| self.can_handle_from(source, name));
                (signal.get() != now).then(|| (signal.clone(), now))
            })
            .collect();
        for (signal, value) in updates {
            signal.set(value);
        }
    }

    /// The logical focus of [`can_handle`](Self::can_handle): where
    /// `send_intent_from_focus` from a menu row would start once the row's
    /// menu chain (up to a modal or a host surface such as a menu bar) has
    /// closed and given focus back.
    fn command_focus(&self) -> Option<WidgetId> {
        let Some(focus) = self.focus_or_modal() else {
            return self.intent_anchor();
        };
        let mut outermost = None;
        let mut current = self.overlay_ancestor_for_widget(focus);
        while let Some(id) = current {
            let Some(overlay) = self.overlay_manager.overlay(id) else {
                break;
            };
            if self.overlay_is_host_surface(id) {
                break;
            }
            outermost = Some(overlay);
            current = overlay.parent_overlay;
        }
        Some(
            outermost
                .and_then(|overlay| {
                    overlay
                        .command_source
                        .filter(|id| self.arena.is_active(*id))
                        .or(overlay.focus_restore)
                })
                .filter(|id| self.arena.is_active(*id))
                .unwrap_or(focus),
        )
    }

    /// Keep the intents no action takes, for
    /// [`take_unclaimed_intents`](Self::take_unclaimed_intents). Off by
    /// default, so a tree nobody drains keeps nothing; `teksilo-app` turns
    /// it on for every window's tree and the application tree, and offers
    /// what one tree leaves to another. Turning it off drops what is kept.
    pub fn set_records_unclaimed_intents(&mut self, on: bool) {
        self.unclaimed_intents = on.then(Vec::new);
    }

    /// Whether intents are kept for
    /// [`take_unclaimed_intents`](Self::take_unclaimed_intents).
    pub fn has_unclaimed_intents(&self) -> bool {
        self.unclaimed_intents
            .as_ref()
            .is_some_and(|kept| !kept.is_empty())
    }

    /// Take the intents kept since the last call, oldest first: each was
    /// sent in this tree, and neither an action on its way to the root nor
    /// a global one took it (a shortcut's, only when the
    /// [application scope](Self::set_application_scope) takes it). Empty
    /// when recording is off.
    pub fn take_unclaimed_intents(&mut self) -> Vec<crate::intent::Intent> {
        self.unclaimed_intents
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Dispatch an intent another tree sent and left unclaimed, as if sent
    /// here: from the focused widget to the root, then the global actions;
    /// from the [content root](Self::set_content_root) when nothing is
    /// focused. Returns whether an action took it.
    ///
    /// It is not counted again by telemetry, which counted it where it was
    /// sent, and it is not kept as unclaimed here: an intent is offered to
    /// one other tree at most. An intent its actions send counts this
    /// crossing, and one that 64 crossings led to is not kept for another
    /// tree, so two trees whose actions answer each
    /// other stop. It keeps the
    /// [window it was sent in](crate::intent::Intent::origin_window). Its
    /// [activation token](crate::intent::Intent::activation_token), if any,
    /// is held through `ops` for the first window its actions open or
    /// raise, and released once they have run. Intents its handlers send
    /// are this tree's own, dispatched before this returns.
    pub fn dispatch_routed_intent(
        &mut self,
        mut intent: crate::intent::Intent,
        ops: &mut dyn crate::window::WindowOps,
    ) -> bool {
        let Some(anchor) = self.routed_anchor() else {
            return false;
        };
        let token = intent.take_activation_token();
        let holds = token.is_some();
        if let Some(token) = token {
            ops.hold_activation_token(token);
        }
        // What its actions send was led to by one more crossing.
        let outer = self.routed_crossings.replace(intent.crossings() + 1);
        // Sent in another tree, so not a key of this one: it goes on past the
        // modals of this one (no tap).
        let consumed = self.dispatch_intent_with(anchor, intent, true, &mut *ops, false, &[]);
        self.drain_pending_intents(&mut *ops);
        self.routed_crossings = outer;
        if holds {
            ops.release_activation_token();
        }
        consumed
    }

    /// Walk `source → root` invoking any [`Action`](crate::action::Action)
    /// whose `intent` name matches, crossing from an overlay's content to
    /// the widget the overlay is attached to (see
    /// [`intent_walk`](Self::intent_walk)), and from an open modal on to the
    /// page behind it once its own actions and the window-global ones
    /// registered inside it have passed it by, except for a shortcut's
    /// intent and one [kept in a modal](crate::intent::Intent::kept_in_modal),
    /// which stay in the modal (see
    /// [`intent_route`](Self::intent_route)); then the other window-global
    /// actions. The first enabled, `Handled` response stops the walk. A
    /// `Propagated` or disabled action (when the shortcut's
    /// `propagate_when_disabled` is true) lets the walk continue. A disabled action with
    /// `propagate_when_disabled == false` consumes the intent at that
    /// level without invoking a handler.
    ///
    /// Returns whether the intent was consumed: `false` when the walk and the
    /// window-global fallback both ran out, which is what lets a shortcut's
    /// key reach the focused widget after all.
    pub(crate) fn dispatch_intent(
        &mut self,
        source: WidgetId,
        intent: crate::intent::Intent,
        propagate_when_disabled: bool,
        ops: &mut dyn crate::window::WindowOps,
    ) -> bool {
        self.dispatch_intent_with(source, intent, propagate_when_disabled, ops, true, &[])
    }

    /// [`dispatch_intent`](Self::dispatch_intent), telemetry tap optional,
    /// crossing the overlays `crossings` recorded when the intent was sent.
    /// An intent with the tap is this tree's own, and a shortcut's among
    /// them, or one [kept in a modal](crate::intent::Intent::kept_in_modal),
    /// stops at the first open modal on its way: it is offered the
    /// actions inside it and the window-global ones registered inside it
    /// only. One without is [routed](Self::dispatch_routed_intent) from
    /// another tree, which counted it: no key of this one, it goes on past
    /// every modal.
    fn dispatch_intent_with(
        &mut self,
        source: WidgetId,
        intent: crate::intent::Intent,
        propagate_when_disabled: bool,
        ops: &mut dyn crate::window::WindowOps,
        tap: bool,
        crossings: &[OverlayCrossing],
    ) -> bool {
        // Telemetry tap. Single insertion point catches every intent
        // (shortcut-driven, programmatic via `send_intent`, etc.)
        // because every dispatch funnels through here, once, in the
        // tree that sent it. A no-op when no `TelemetryContext` is
        // registered.
        if tap {
            self.tap_intent_dispatched(&intent);
        }
        let intent = if tap { self.sent_here(intent) } else { intent };

        // Pre-compute the route so the walk doesn't need to hold any arena
        // borrow while invoking handlers. A modal on the way goes first only
        // while it is open, so it is read now; a key stays in it.
        let is_key = tap && intent.stays_in_modal();
        let route = self.intent_route(source, crossings, !is_key);

        for leg in 0..route.legs.len() {
            if let Some(consumed) =
                self.offer_leg(&route, leg, &intent, propagate_when_disabled, &mut *ops)
            {
                return consumed;
            }
        }
        // F6 / Shift+F6, from a key, a menu row, the palette or a handler:
        // no action took it, so the tree moves between its focus regions,
        // before the application tree is offered it. With no region to go
        // to, it is not consumed.
        if tap && let Some(forward) = crate::shortcut::region_direction(intent.name) {
            return self.cycle_focus_region(Some(source), forward, ops);
        }
        false
    }

    /// Offer `intent` to the actions of the walk `leg` of `route`, then to
    /// the window-global actions that follow it
    /// ([`global_applies_after`](Self::global_applies_after)). `Some` with
    /// whether it was consumed when the offer ends there, `None` when it
    /// goes on.
    fn offer_leg(
        &mut self,
        route: &IntentRoute,
        leg: usize,
        intent: &crate::intent::Intent,
        propagate_when_disabled: bool,
        ops: &mut dyn crate::window::WindowOps,
    ) -> Option<bool> {
        for &id in &route.legs[leg].chain {
            if !self.arena.is_active(id) || !self.arena.is_enabled(id) {
                continue;
            }

            // Take out the first matching action by intent name so
            // we can invoke its FnMut handler without holding an
            // arena-wide borrow. The action is reinserted at its
            // original position so declaration order is preserved
            // for any follow-on dispatch.
            let Some((mut action, idx, enabled)) = self.arena.get_mut(id).and_then(|node| {
                let idx = node.actions.iter().position(|a| a.intent == intent.name)?;
                let enabled = node.actions[idx].is_enabled();
                Some((node.actions.remove(idx), idx, enabled))
            }) else {
                continue;
            };

            if !enabled {
                // Return the action untouched.
                if let Some(node) = self.arena.get_mut(id) {
                    node.actions.insert(idx, action);
                }
                if propagate_when_disabled {
                    continue;
                }
                return Some(true);
            }

            let mut ctx = self.make_event_context(&mut *ops);
            ctx.handling_intent = Some(intent.name);
            let response = (action.handler)(intent, &mut ctx);
            if let Some(node) = self.arena.get_mut(id) {
                node.actions.insert(idx, action);
            }
            self.collect_from_ctx(ctx, id);

            match response {
                crate::intent::IntentResponse::Handled => return Some(true),
                crate::intent::IntentResponse::Propagated => continue,
            }
        }

        // Fallback: window-global actions (registered via
        // `register_action_global`). The walk found no consuming node
        // action, so consult the window's commands, reachable wherever in
        // the window the intent originated (menu-bar overlay, content,
        // shortcut): after a walk that stopped at a modal, those registered
        // inside it; after the last walk, the others.
        let mut i = 0;
        while i < self.global_actions.len() {
            let matches = {
                let (owner, action) = &self.global_actions[i];
                action.intent == intent.name
                    && action.is_enabled()
                    && self.global_applies_after(*owner, route, leg)
            };
            if !matches {
                i += 1;
                continue;
            }
            // Take the action out so the FnMut handler can run without holding a
            // borrow on `self`; reinsert at its slot afterwards.
            let (owner, mut action) = self.global_actions.remove(i);
            let mut ctx = self.make_event_context(&mut *ops);
            ctx.handling_intent = Some(intent.name);
            let response = (action.handler)(intent, &mut ctx);
            self.global_actions.insert(i, (owner, action));
            self.collect_from_ctx(ctx, owner);
            match response {
                crate::intent::IntentResponse::Handled => return Some(true),
                crate::intent::IntentResponse::Propagated => {
                    i += 1;
                    continue;
                }
            }
        }
        None
    }

    /// Register a window-global [`Action`](crate::action::Action) owned by
    /// `owner`. Consulted as a dispatch fallback (see [`Self::dispatch_intent`]);
    /// torn down when `owner` rebuilds or is destroyed. Backs
    /// [`BuildContext::register_action_global`](crate::BuildContext::register_action_global).
    pub(crate) fn push_global_action(&mut self, owner: WidgetId, action: crate::action::Action) {
        self.global_actions.push((owner, action));
    }

    // --- Window-close request (drained by the app loop) ---

    /// Drain the "close this window" flag set by
    /// [`EventContext::close_window`] during dispatch. A *guarded* close
    /// — the app routes it through the window's close guard.
    pub fn take_close_window_request(&mut self) -> bool {
        std::mem::replace(&mut self.close_window_requested, false)
    }

    /// Drain the "close this window, no questions asked" flag set by
    /// [`EventContext::close_window_forced`] during dispatch. An
    /// *unconditional* close that bypasses the window's close guard.
    pub fn take_force_close_request(&mut self) -> bool {
        std::mem::replace(&mut self.force_close_requested, false)
    }

    /// Drain the pending locale switch raised by
    /// [`EventContext::set_locale`] during dispatch. The app layer
    /// (`WindowManager::drain_pending_locale_requests`) parses the
    /// result and routes it through `WindowManager::set_locale` so the
    /// `I18nManager`'s active locale, version signal, and layout
    /// direction all stay in sync with the tree.
    pub fn take_pending_locale_request(&mut self) -> Option<String> {
        self.pending_locale_request.take()
    }

    /// Drain the pending theme switch raised by
    /// [`EventContext::set_theme`] during dispatch. The app layer
    /// (`WindowManager::drain_pending_theme_requests`) routes it through
    /// `WindowManager::set_theme` so the new theme is applied to every
    /// window, not just the one whose handler requested it.
    pub fn take_pending_theme_request(&mut self) -> Option<crate::styles::Theme> {
        self.pending_theme_request.take()
    }

    /// Drain the pending "follow OS theme" request raised by
    /// [`EventContext::follow_system_theme`] during dispatch. The app layer
    /// (`WindowManager::drain_pending_follow_system_requests`) switches to
    /// `ThemeMode::Native` and recomputes the theme from the OS for every
    /// window. Returns `true` if a request was pending.
    pub fn take_pending_follow_system_request(&mut self) -> bool {
        std::mem::take(&mut self.pending_follow_system_request)
    }

    /// Drain the pending text-scale change raised by
    /// [`EventContext::set_text_scale`] during dispatch. The app layer
    /// (`WindowManager::drain_pending_text_scale_requests`) routes it through
    /// `WindowManager::set_text_scale` so the new factor is applied to every
    /// window, not just the one whose handler requested it.
    pub fn take_pending_text_scale_request(&mut self) -> Option<f32> {
        self.pending_text_scale_request.take()
    }

    /// Drain all pending modal requests recorded during event handling.
    ///
    /// Each request includes the originating widget so higher layers can
    /// resolve routing and focus behavior relative to the source tree.
    pub fn drain_pending_modal_requests(&mut self) -> Vec<crate::modal::QueuedModalRequest> {
        std::mem::take(&mut self.pending_modal_requests)
    }

    /// Drain whether the current native modal window should be dismissed.
    pub fn drain_pending_modal_dismissal(&mut self) -> bool {
        std::mem::replace(&mut self.pending_modal_dismissal, false)
    }

    // --- Widget insertion ---

    /// Walk `Widget::declare_shortcuts` for an already-inserted widget
    /// and register every returned shortcut with the registry, owned
    /// by `id`. Called at insertion AND at rebuild so the declared
    /// metadata survives across rebuilds (which `unregister_all_for_owner`
    /// would otherwise wipe). Build-time `ctx.register_shortcut` calls
    /// upsert handlers on top; the registry is idempotent on id.
    pub(crate) fn apply_declared_shortcuts(&mut self, id: WidgetId) {
        let declared = self
            .arena
            .get(id)
            .map(|n| n.widget.declare_shortcuts())
            .unwrap_or_default();
        for shortcut in declared {
            self.shortcut_registry.register_owned(shortcut, id);
        }
    }

    /// Internal: insert a widget, call build(), wire children, register clips.
    fn insert_widget(&mut self, widget: Box<dyn Widget>) -> WidgetId {
        let id = self.arena.insert(widget);

        {
            if let Some(mut widget_box) = self.arena.take_widget(id) {
                if let Some(mut handler_set) = widget_box.take_handler_set() {
                    self.arena.restore_widget(id, widget_box);
                    // Needs the binding registry, which the node block
                    // below cannot reach while it borrows the arena.
                    if let Some(language) = handler_set.content_language.take() {
                        self.install_content_language(id, language);
                    }
                    if let Some(objects) = handler_set.access_objects.take() {
                        self.install_access_objects(id, objects);
                    }
                    if handler_set.focus_region.is_some() {
                        self.arena.focus_regions_seen = true;
                    }
                    if let Some(node) = self.arena.get_mut(id) {
                        // Handlers attached at the widget's creation site
                        // are external from its own perspective — keep
                        // them out of the rebuild-cleared `handlers`
                        // slot so they survive data-driven rebuilds.
                        node.external_handlers = handler_set.handlers;
                        node.node_focusable = handler_set.focusable;
                        node.node_tab_index = handler_set.tab_index;
                        node.node_cursor = handler_set.cursor;
                        // `clips_children` and `event_pass_through` are
                        // node-level flags on `WidgetNode` — they must
                        // be mirrored here too. Without this an
                        // `Inner::new().event_pass_through(true)` chain
                        // silently no-ops (the flag stays at default
                        // `false`), and any widget wrapped with it
                        // catches every pointer event in its bounds.
                        if let Some(clips) = handler_set.clips_children {
                            node.clips_children = clips;
                        }
                        if let Some(pass_through) = handler_set.event_pass_through {
                            node.event_pass_through = pass_through;
                        }
                        if let Some(dead_zone) = handler_set.gesture_dead_zone {
                            node.gesture_dead_zone = dead_zone;
                        }
                        if let Some(chrome) = handler_set.window_chrome {
                            node.window_chrome = chrome;
                        }
                        if let Some(chrome) = handler_set.scroll_chrome {
                            node.scroll_chrome = chrome;
                        }
                        if let Some(focus_on_click) = handler_set.focus_on_click {
                            node.focus_on_click = focus_on_click;
                        }
                        if let Some(role) = handler_set.long_press_role {
                            node.long_press_role = role;
                        }
                        if let Some(action) = handler_set.touch_action {
                            node.touch_action = action;
                        }
                        if let Some(claim) = handler_set.pan_claim {
                            node.pan_claim = Some(claim);
                        }
                        if let Some(behavior) = handler_set.overscroll_behavior {
                            node.overscroll_behavior = behavior;
                        }
                        if let Some(activation) = handler_set.drag_activation {
                            node.drag_activation = activation;
                        }
                        if let Some(endless) = handler_set.endless_drag {
                            node.endless_drag = endless;
                        }
                        if let Some(policy) = handler_set.multi_contact {
                            node.multi_contact = policy;
                        }
                        if let Some(keyboard_capture) = handler_set.keyboard_capture {
                            node.keyboard_capture = keyboard_capture;
                        }
                        if let Some(name) = handler_set.focus_region {
                            node.focus_region = Some(name);
                        }
                        if let Some(hit_transparent) = handler_set.hit_transparent {
                            node.hit_transparent = hit_transparent;
                        }
                        if let Some(slop) = handler_set.hit_slop {
                            node.hit_slop = Some(slop);
                        }
                        if let Some(no_slop) = handler_set.no_hit_slop {
                            node.no_hit_slop = no_slop;
                        }
                        if handler_set.context_menu_factory.is_some() {
                            node.context_menu_factory = handler_set.context_menu_factory;
                        }
                        if handler_set.context_menu_contribution.is_some() {
                            node.context_menu_contribution = handler_set.context_menu_contribution;
                        }
                        if let Some(on_release) = handler_set.context_menu_on_release {
                            node.context_menu_on_release = on_release;
                        }
                        if let Some(sig) = handler_set.focus_within {
                            node.focus_within_signal = Some(sig);
                        }
                        if let Some(sig) = handler_set.hover_within {
                            node.hover_within_signal = Some(sig);
                        }
                        // Builder-chained `visible_when: prop`. Mirror of
                        // `WidgetTree::visible_when`: register a bound prop at
                        // Relayout, then store it on the node. (Disjoint field
                        // borrow, like `access_hidden` below.)
                        if let Some(prop) = handler_set.visible_when {
                            prop.register_if_bound(
                                id,
                                &self.binding_registry,
                                crate::binding::BindingLevel::Relayout,
                            );
                            node.visible_state = Some(prop);
                        }
                        // Builder-level accessibility overrides + subtree
                        // mode. Mirrored here because this insertion path
                        // bypasses `apply_handler_set`.
                        if handler_set.access.is_some() {
                            // Register any bound access_hidden/label/description/
                            // value Props at AccessibilityOnly so the AT tree
                            // re-walks when they flip. (Disjoint field borrow:
                            // `node` borrows `self.arena`, this reads
                            // `self.binding_registry`.)
                            if let Some(access) = handler_set.access.as_ref() {
                                Self::register_access_prop_bindings(
                                    access,
                                    id,
                                    &self.binding_registry,
                                );
                            }
                            // Merged, not assigned: a node can already carry a
                            // block from its builder chain, and replacing it
                            // drops everything in it (see
                            // `AccessibilityOverrides::merge_from`).
                            match (&mut node.access_overrides, handler_set.access) {
                                (Some(existing), Some(incoming)) => existing.merge_from(*incoming),
                                (slot, incoming) => *slot = incoming,
                            }
                        }
                        if let Some(mode) = handler_set.access_subtree {
                            node.access_subtree = mode;
                        }
                    }
                } else {
                    self.arena.restore_widget(id, widget_box);
                }
            }
        }

        // Walk Widget::declare_shortcuts before build() so the
        // declared metadata lands in the registry first; if build()
        // also registers the same id with a real on_activate, the
        // registry upserts (preserving any user override).
        self.apply_declared_shortcuts(id);

        {
            let mut widget_box = match self.arena.take_widget(id) {
                Some(widget) => widget,
                None => return id,
            };
            let mut build_ctx = crate::build_context::BuildContext {
                tree: self,
                composite_id: Some(id),
                effect_handles: Vec::new(),
                subscription_handles: Vec::new(),
                // A first mount has no previous build to inherit ids from.
                reusable_sub_ids: Vec::new(),
            };
            let built_children = widget_box.build(&mut build_ctx);
            let effect_handles = std::mem::take(&mut build_ctx.effect_handles);
            let subscription_handles = std::mem::take(&mut build_ctx.subscription_handles);

            self.arena.restore_widget(id, widget_box);

            // Transfer per-widget handles to the node. Both lists are
            // stored unconditionally — a leaf widget that registers an
            // effect in its build() still needs its ObserverHandle to
            // persist (otherwise the effect unregisters the moment
            // BuildContext drops).
            if let Some(node) = self.arena.get_mut(id) {
                node.subscription_handles = subscription_handles;
                node.effect_handles = effect_handles;
            }

            if !built_children.is_empty() {
                for &child_id in &built_children {
                    if let Some(child_node) = self.arena.get_mut(child_id) {
                        child_node.parent = Some(id);
                    }
                }
                if let Some(node) = self.arena.get_mut(id) {
                    node.children = built_children;
                }
            }
        }

        let clips = self
            .arena
            .get(id)
            .is_some_and(|node| node.widget.clips_children());
        if clips {
            self.arena.set_clips_children(id, true);
        }

        id
    }

    /// Add a widget to the tree.
    pub fn add(&mut self, widget: impl Widget + 'static) -> WidgetId {
        self.insert_widget(Box::new(widget))
    }

    /// Add a pre-boxed widget to the tree.
    pub fn add_boxed(&mut self, widget: Box<dyn Widget>) -> WidgetId {
        self.insert_widget(widget)
    }

    /// The widget that paints `id`'s title, when it has one.
    ///
    /// See [`Widget::accessible_title_node`].
    pub fn widget_accessible_title_node(&self, id: WidgetId) -> Option<WidgetId> {
        self.arena.get(id)?.widget.accessible_title_node()
    }

    /// Add a widget as a child of another widget.
    pub fn add_child(&mut self, parent: WidgetId, widget: impl Widget + 'static) -> WidgetId {
        let boxed: Box<dyn Widget> = Box::new(widget);

        let id = self.arena.insert_child(parent, boxed);

        {
            if let Some(mut widget_box) = self.arena.take_widget(id) {
                if let Some(mut handler_set) = widget_box.take_handler_set() {
                    self.arena.restore_widget(id, widget_box);
                    // Needs the binding registry, which the node block
                    // below cannot reach while it borrows the arena.
                    if let Some(language) = handler_set.content_language.take() {
                        self.install_content_language(id, language);
                    }
                    if let Some(objects) = handler_set.access_objects.take() {
                        self.install_access_objects(id, objects);
                    }
                    if handler_set.focus_region.is_some() {
                        self.arena.focus_regions_seen = true;
                    }
                    if let Some(node) = self.arena.get_mut(id) {
                        // Creation-site handlers are external (persist
                        // across the widget's own rebuilds) — see the
                        // matching block in `insert_widget`.
                        node.external_handlers = handler_set.handlers;
                        node.node_focusable = handler_set.focusable;
                        node.node_tab_index = handler_set.tab_index;
                        node.node_cursor = handler_set.cursor;
                        if let Some(clips) = handler_set.clips_children {
                            node.clips_children = clips;
                        }
                        if let Some(pass_through) = handler_set.event_pass_through {
                            node.event_pass_through = pass_through;
                        }
                        if let Some(dead_zone) = handler_set.gesture_dead_zone {
                            node.gesture_dead_zone = dead_zone;
                        }
                        if let Some(chrome) = handler_set.window_chrome {
                            node.window_chrome = chrome;
                        }
                        if let Some(chrome) = handler_set.scroll_chrome {
                            node.scroll_chrome = chrome;
                        }
                        if let Some(focus_on_click) = handler_set.focus_on_click {
                            node.focus_on_click = focus_on_click;
                        }
                        if let Some(role) = handler_set.long_press_role {
                            node.long_press_role = role;
                        }
                        if let Some(action) = handler_set.touch_action {
                            node.touch_action = action;
                        }
                        if let Some(claim) = handler_set.pan_claim {
                            node.pan_claim = Some(claim);
                        }
                        if let Some(behavior) = handler_set.overscroll_behavior {
                            node.overscroll_behavior = behavior;
                        }
                        if let Some(activation) = handler_set.drag_activation {
                            node.drag_activation = activation;
                        }
                        if let Some(endless) = handler_set.endless_drag {
                            node.endless_drag = endless;
                        }
                        if let Some(policy) = handler_set.multi_contact {
                            node.multi_contact = policy;
                        }
                        if let Some(keyboard_capture) = handler_set.keyboard_capture {
                            node.keyboard_capture = keyboard_capture;
                        }
                        if let Some(name) = handler_set.focus_region {
                            node.focus_region = Some(name);
                        }
                        if let Some(hit_transparent) = handler_set.hit_transparent {
                            node.hit_transparent = hit_transparent;
                        }
                        if let Some(slop) = handler_set.hit_slop {
                            node.hit_slop = Some(slop);
                        }
                        if let Some(no_slop) = handler_set.no_hit_slop {
                            node.no_hit_slop = no_slop;
                        }
                        if handler_set.context_menu_factory.is_some() {
                            node.context_menu_factory = handler_set.context_menu_factory;
                        }
                        if handler_set.context_menu_contribution.is_some() {
                            node.context_menu_contribution = handler_set.context_menu_contribution;
                        }
                        if let Some(on_release) = handler_set.context_menu_on_release {
                            node.context_menu_on_release = on_release;
                        }
                        if let Some(sig) = handler_set.focus_within {
                            node.focus_within_signal = Some(sig);
                        }
                        if let Some(sig) = handler_set.hover_within {
                            node.hover_within_signal = Some(sig);
                        }
                        // Builder-chained `visible_when: prop`. Same as in
                        // `insert_widget`.
                        if let Some(prop) = handler_set.visible_when {
                            prop.register_if_bound(
                                id,
                                &self.binding_registry,
                                crate::binding::BindingLevel::Relayout,
                            );
                            node.visible_state = Some(prop);
                        }
                        // Builder-level accessibility overrides + subtree
                        // mode. Same rationale as in `insert_widget`.
                        if handler_set.access.is_some() {
                            // Register any bound access_hidden/label/description/
                            // value Props at AccessibilityOnly so the AT tree
                            // re-walks when they flip. (Disjoint field borrow:
                            // `node` borrows `self.arena`, this reads
                            // `self.binding_registry`.)
                            if let Some(access) = handler_set.access.as_ref() {
                                Self::register_access_prop_bindings(
                                    access,
                                    id,
                                    &self.binding_registry,
                                );
                            }
                            // Merged, not assigned: a node can already carry a
                            // block from its builder chain, and replacing it
                            // drops everything in it (see
                            // `AccessibilityOverrides::merge_from`).
                            match (&mut node.access_overrides, handler_set.access) {
                                (Some(existing), Some(incoming)) => existing.merge_from(*incoming),
                                (slot, incoming) => *slot = incoming,
                            }
                        }
                        if let Some(mode) = handler_set.access_subtree {
                            node.access_subtree = mode;
                        }
                    }
                } else {
                    self.arena.restore_widget(id, widget_box);
                }
            }
        }

        // Same shortcut-declaration walk as `insert_widget` — keeps
        // metadata visible from the moment the child mounts, before
        // build() runs.
        self.apply_declared_shortcuts(id);

        {
            if let Some(mut widget_box) = self.arena.take_widget(id) {
                let mut build_ctx = crate::build_context::BuildContext {
                    tree: self,
                    composite_id: Some(id),
                    effect_handles: Vec::new(),
                    subscription_handles: Vec::new(),
                    // A first mount has no previous build to inherit ids from.
                    reusable_sub_ids: Vec::new(),
                };
                let built_children = widget_box.build(&mut build_ctx);
                let effect_handles = std::mem::take(&mut build_ctx.effect_handles);
                let subscription_handles = std::mem::take(&mut build_ctx.subscription_handles);

                self.arena.restore_widget(id, widget_box);

                // Transfer per-widget handles to the node. See the
                // matching block in `insert_widget` — effect and
                // subscription handles must persist for leaf widgets
                // too, not only composite ones.
                if let Some(node) = self.arena.get_mut(id) {
                    node.subscription_handles = subscription_handles;
                    node.effect_handles = effect_handles;
                }

                if !built_children.is_empty() {
                    for &child_id in &built_children {
                        if let Some(child_node) = self.arena.get_mut(child_id) {
                            child_node.parent = Some(id);
                        }
                    }
                    if let Some(node) = self.arena.get_mut(id) {
                        node.children = built_children;
                    }
                }
            }
        }

        let clips = self
            .arena
            .get(id)
            .is_some_and(|node| node.widget.clips_children());
        if clips {
            self.arena.set_clips_children(id, true);
        }

        id
    }

    // --- Property bindings ---

    /// Bind a widget's visibility to a boolean prop.
    /// When false, the widget is set dormant; when true, it is activated.
    /// Accepts `Signal<bool>`, `Prop<bool>`, or plain `bool`.
    pub fn visible_when(&mut self, id: WidgetId, state: impl Into<crate::signal::Prop<bool>>) {
        let prop = state.into();
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::Relayout,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.visible_state = Some(prop);
        }
    }

    /// Set a widget subtree as dormant.
    ///
    /// Goes through the tree's cancel-aware parking door, so a pointer working
    /// inside the subtree is cancelled rather than stranded on a widget the
    /// dispatcher will no longer reach.
    pub fn set_dormant(&mut self, id: WidgetId) {
        self.park_subtree(id);
        self.arena.mark_ancestors_need_layout(id);
        self.cached_frame = None;
        self.a11y_dirty = true;
    }

    /// Activate a dormant widget subtree.
    pub fn activate(&mut self, id: WidgetId) {
        self.arena.activate(id);
        self.arena.mark_ancestors_need_layout(id);
        self.cached_frame = None;
        self.a11y_dirty = true;
    }

    /// Install (or reuse) the activation signal on a node and return a
    /// handle to it. The framework sets it to `false` when the node is
    /// parked dormant (`Switcher` / `visible_when`) and `true` when it is
    /// re-activated — see [`crate::arena::WidgetArena::set_dormant`] /
    /// [`activate`](crate::arena::WidgetArena::activate). The returned
    /// signal is initialised to the node's current active state. Used by
    /// widgets owning a resource outside the paint pass (a native subview)
    /// that must hide/show it in lockstep with framework activation.
    pub fn activation_signal(&mut self, id: WidgetId) -> crate::signal::Signal<bool> {
        if let Some(node) = self.arena.get_mut(id) {
            if let Some(existing) = node.activation_signal.clone() {
                return existing;
            }
            let active = node.activation == crate::arena::ActivationState::Active;
            let sig = crate::signal::Signal::new(active);
            node.activation_signal = Some(sig.clone());
            sig
        } else {
            // Node missing (shouldn't happen in build) — hand back a
            // detached signal so the caller still gets a valid handle.
            crate::signal::Signal::new(true)
        }
    }

    // -----------------------------------------------------------------
    // In-node target geometry
    // -----------------------------------------------------------------

    /// The interactive sub-regions the widget at `id` paints inside its own
    /// single node, in the space [`bounds`](Self::bounds) are stated in.
    ///
    /// The read side of [`Widget::target_regions`]:
    /// a scroll bar's thumb, a slider's knob, a header cell's filter
    /// affordance. Empty for the overwhelming majority of widgets, whose node
    /// *is* their target and which therefore have nothing to add.
    ///
    /// Reporting only — reading this changes nothing. It exists so a
    /// conformance audit, and a test of one, can see geometry that no layout
    /// ever produced.
    pub fn widget_target_regions(&self, id: WidgetId) -> Vec<crate::partition::TargetRegion> {
        let Some(node) = self.arena.get(id) else {
            return Vec::new();
        };
        node.widget.target_regions(self.arena.bounds(id))
    }

    /// The hit outset the **mounted** widget at `id` declares for `kind`,
    /// against the tree's live input tokens.
    ///
    /// The read side of [`Widget::hit_outset`], and the companion of
    /// [`widget_target_regions`](Self::widget_target_regions): both let a
    /// conformance audit — and a test of one — see target geometry that no
    /// layout ever produced.
    ///
    /// It has to read the mounted node rather than a freshly-built widget,
    /// because an outset is usually derived from what the widget *painted*,
    /// and an unmounted one has painted nothing. That is also what makes the
    /// **gates** assertable: a decorative avatar, an inert twist arrow, a
    /// disabled swatch and a breadcrumb's current crumb all take no press, so
    /// each must declare `EdgeInsets::ZERO` — a widened node that then refuses
    /// the press is a hole punched in whatever is behind it.
    ///
    /// The tokens are the **effective** theme's, not `theme`'s, because that
    /// is what the hit path itself reads:
    /// `hit_test_for_excluding` builds its `HitContext` from
    /// `effective_theme.input`, as do the pointer profile and the touch-enabled
    /// gate in `pointer_state.rs`. The two themes agree only for as long as
    /// nothing between them touches `input` — `recompute_effective_theme`
    /// currently projects typography alone — and an accessor that describes a
    /// path has to read that path's source rather than one that happens to
    /// match it.
    ///
    /// Reporting only — reading this changes nothing.
    pub fn widget_hit_outset(
        &self,
        id: WidgetId,
        kind: teksilo_tokens::PointerKind,
    ) -> teksilo_canvas::EdgeInsets {
        let Some(node) = self.arena.get(id) else {
            return teksilo_canvas::EdgeInsets::ZERO;
        };
        node.widget.hit_outset(kind, &self.effective_theme.input)
    }

    // -----------------------------------------------------------------
    // Press state
    // -----------------------------------------------------------------

    /// Install (or reuse) the framework press signal on a node and return a
    /// handle to it.
    ///
    /// `true` while the node holds a pointer press whose visual is showing:
    /// between press and release, `false` once the pointer leaves the press's
    /// tap boundary and `true` again on re-entry, cleared on a cancel or when
    /// a peer wins the arbitration. See `docs/touch-and-pen.md` §7.
    pub fn pressed_signal(&mut self, id: WidgetId) -> crate::signal::Signal<bool> {
        let showing = self.is_pressed(id);
        let Some(node) = self.arena.get_mut(id) else {
            // Node missing (should not happen during build) — hand back a
            // detached signal so the caller still gets a valid handle.
            return crate::signal::Signal::new(false);
        };
        if let Some(existing) = node.pressed_signal.clone() {
            return existing;
        }
        let sig = crate::signal::Signal::new(showing);
        node.pressed_signal = Some(sig.clone());
        sig
    }

    /// The press held by the pointer being dispatched, as `(inside, pending)`,
    /// for [`EventContext`]'s per-dispatch
    /// snapshot. `None` when that pointer holds no press.
    pub(crate) fn current_press_snapshot(&self) -> Option<(bool, bool)> {
        self.presses
            .get(self.current_pointer_id())
            .map(|p| (p.inside, p.pending()))
    }

    /// The contact holding `id`'s press, whether or not its visual is showing.
    ///
    /// `None` for a node nothing is pressing. A node held by a finger whose
    /// press-feedback delay has not elapsed still answers with that finger:
    /// the press is real, only its visual is waiting.
    pub fn pressed_by(&self, id: WidgetId) -> Option<crate::pointer::PointerId> {
        self.presses.owner_of(id)
    }

    /// Whether `id`'s press visual is showing — held, inside its tap boundary,
    /// and past any press-feedback delay. What the node's
    /// [`pressed_signal`](Self::pressed_signal) mirrors.
    pub fn is_pressed(&self, id: WidgetId) -> bool {
        self.presses
            .for_node(id)
            .is_some_and(crate::press::Press::showing)
    }

    /// Whether `id` is held and the pointer has not left the press's tap
    /// boundary. True during a press-feedback delay, unlike
    /// [`is_pressed`](Self::is_pressed).
    pub fn press_is_inside(&self, id: WidgetId) -> bool {
        self.presses.for_node(id).is_some_and(|p| p.inside)
    }

    /// Whether `id` is held but its press-feedback delay has not elapsed, so
    /// the visual is deliberately withheld.
    pub fn press_pending(&self, id: WidgetId) -> bool {
        self.presses
            .for_node(id)
            .is_some_and(crate::press::Press::pending)
    }

    /// Publish `id`'s press signal from the table. The one place a press
    /// signal is written, so "the table changed" and "the recipe was told"
    /// cannot drift apart.
    pub(crate) fn publish_pressed(&mut self, id: WidgetId) {
        let showing = self.is_pressed(id);
        if let Some(node) = self.arena.get(id)
            && let Some(sig) = node.pressed_signal.clone()
            && sig.get() != showing
        {
            sig.set(showing);
        }
    }

    /// Fire the `activation_signal` of every node that transitioned
    /// Active↔Dormant since the last flush. Called at a well-defined tree-level
    /// point (the end of `process_state_changes`), never from inside the arena
    /// recursion — so an observer (e.g. a `WebView` calling the engine's
    /// `set_visible`) runs after the visibility pass has fully committed,
    /// matching the `focus_within` / `hover_within` update discipline.
    pub(crate) fn flush_activation_signals(&mut self) {
        let changes = self.arena.take_activation_changes();
        for (id, _recorded) in changes {
            // Re-read the node at flush time; it still exists (the transition
            // was recorded in the same synchronous operation).
            let Some(node) = self.arena.get(id) else {
                continue;
            };
            let Some(sig) = node.activation_signal.clone() else {
                continue;
            };
            // Fire the node's **current** state, not the value recorded at the
            // transition, and only when it differs from what observers last
            // saw. `pending_activation_changes` is an append-only queue: a
            // node parked and re-activated inside one batch records both
            // edges, and replaying them in order hands observers a `false`
            // that was never observable — the node is already Active by the
            // time anyone is told anything.
            //
            // The in-tree modal path does exactly that on every open: build
            // the content, `set_dormant` it, mount the scrim, `activate` it,
            // then move focus in. Both edges land in one batch and flush
            // *after* the focus dispatch, so the stale `false` arrives last
            // and observers act on a state that has already been superseded.
            // For a text editor that meant its dormancy handler wiped the
            // `has_focus` it had just been granted, and the dialog opened with
            // no caret; a `WebView` would have taken a real `set_visible(false)`
            // OS call for a subview that never left the screen.
            //
            // Collapsing to the final state also makes the flush idempotent
            // over duplicate ids: the first iteration syncs the signal, the
            // rest find it already equal and skip. `Signal::set` notifies
            // unconditionally, so the equality guard is what stops the
            // redundant fanout.
            let active = node.activation == crate::arena::ActivationState::Active;
            if sig.get() != active {
                sig.set(active);
            }
        }
    }

    /// Bind an opacity multiplier (0..1) to a widget. The render walker
    /// emits `SetOpacity(value)` before painting the widget's subtree
    /// and `RestoreOpacity` afterwards, so the multiplier composes
    /// correctly with ancestor opacity scopes via the canvas's stacked
    /// opacity model. Bound at `Repaint` level: opacity changes never
    /// trigger relayout. Pass any `Prop<f32>` or `Signal<f32>` source
    /// (typically an animated signal driven by a `Fade` wrapper).
    pub fn set_opacity(&mut self, id: WidgetId, opacity: impl Into<crate::signal::Prop<f32>>) {
        let prop = opacity.into();
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::RepaintOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.opacity_prop = Some(prop);
        }
    }

    /// Bind a 2D affine transform to a widget. The render walker emits
    /// `PushTransform(value)` before painting the widget's subtree and
    /// `PopTransform` afterwards; the renderer composes the transform
    /// onto its stack so nested wrappers and widget-internal canvas
    /// transforms compose correctly. Bound at `Repaint` level: visual-
    /// only transforms never trigger relayout. Wrappers that want the
    /// transform's *value change* to also drive layout (e.g.
    /// `Scale::reflow(true)`) must additionally bind the *driver*
    /// signal to themselves at `Relayout` level — the transform prop
    /// itself stays at Repaint. Pass a `Transform2D`, `Signal<Transform2D>`,
    /// or `Prop<Transform2D>`.
    pub fn set_transform(
        &mut self,
        id: WidgetId,
        transform: impl Into<crate::signal::Prop<teksilo_canvas::Transform2D>>,
    ) {
        let prop = transform.into();
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::RepaintOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.transform_prop = Some(prop);
            // A plain transform is a *self* transform — clear any prior
            // content-transform marker so the flag can never go stale if a
            // node switches from `set_content_transform` to `set_transform`.
            node.content_transform = false;
            self.arena.transforms_seen = true;
        }
    }

    /// Like [`set_transform`](Self::set_transform), but marks the transform as
    /// a **content** transform: it positions the node's content within a fixed
    /// parent-space viewport (the node's bounds) rather than transforming the
    /// node itself. Hit-testing then keeps the whole viewport interactive at
    /// any pan / zoom. Used by `SceneView`; see
    /// `WidgetNode::content_transform`.
    pub fn set_content_transform(
        &mut self,
        id: WidgetId,
        transform: impl Into<crate::signal::Prop<teksilo_canvas::Transform2D>>,
    ) {
        let prop = transform.into();
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::RepaintOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.transform_prop = Some(prop);
            node.content_transform = true;
            self.arena.transforms_seen = true;
        }
    }

    /// Bind a Gaussian-equivalent blur radius to a widget. The render
    /// walker emits `BeginBlurredSubtree { bounds, radius }` before
    /// painting the widget's subtree and `EndBlurredSubtree` afterwards;
    /// the renderer redirects drawing into an intermediate texture, runs
    /// a dual-Kawase blur chain at the requested radius, and composites
    /// the blurred result back into the parent pass. Bound at `Repaint`
    /// level: blur radius changes never trigger relayout. Sub-perceptual
    /// radii (< 0.5) skip the Begin/End pair entirely so animated
    /// enable/disable patterns have zero per-frame cost when fully off.
    /// Pass any `Prop<f32>` or `Signal<f32>` source.
    pub fn set_blur(&mut self, id: WidgetId, radius: impl Into<crate::signal::Prop<f32>>) {
        let prop = radius.into();
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::RepaintOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.blur_prop = Some(prop);
        }
    }

    /// Bind a widget's enabled state to a boolean prop or compatibility state binding.
    /// When false, the widget and its entire subtree ignore all events but remain
    /// visible. Focus traversal skips disabled subtrees and AccessKit marks their
    /// nodes as disabled. Accepts `Signal<bool>`, `Prop<bool>`, compatibility state
    /// bindings, or plain `bool`.
    ///
    /// The bound signal registers at `BindingLevel::SubtreeRepaint`: when
    /// it flips, the entire subtree rooted at `id` is marked for repaint
    /// (not relayout — geometry doesn't change). Leaves like
    /// `IconWidget` then re-resolve their role color
    /// using the new `PaintContext::effective_enabled` value, so a
    /// disabled subtree's icons and text dim automatically.
    pub fn enabled_when(&mut self, id: WidgetId, state: impl Into<crate::signal::Prop<bool>>) {
        let prop = state.into();
        // SubtreeRepaint propagates the visual dirty mark through the
        // disabled subtree so leaves re-resolve their role colors.
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::SubtreeRepaint,
        );
        // AccessibilityOnly is orthogonal — it flips `a11y_dirty` so
        // AccessKit's `disabled` flag refreshes on the next a11y sync
        // (the accessibility walker reads `arena.is_enabled(id)`,
        // which is already correct via the prop, but the tree needs
        // to be told to rebuild).
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::AccessibilityOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.enabled_state = Some(prop);
        }
    }

    /// Reactive view of "is this widget effectively enabled?" — the AND
    /// of the widget's own `enabled_state` and every ancestor's.
    /// [`Self::is_enabled`] is the non-reactive equivalent; this method
    /// gives composite widgets a `Signal<bool>` for derived state.
    ///
    /// Leaves (`IconWidget`, `TextWidget`, `RectWidget`) do NOT need this
    /// — they receive the resolved bool via
    /// [`crate::widget::PaintContext::effective_enabled`] at paint time.
    /// This method is for composites that want to derive cursor / custom
    /// paint roles / etc. reactively.
    ///
    /// Install-or-reuse, exactly like [`Self::activation_signal`]: the signal
    /// lives on the node and the framework refreshes it from the live arena
    /// once per state-change pass (`flush_effective_enabled_signals`).
    ///
    /// It is deliberately NOT a signal derived by walking the ancestor chain
    /// here. A widget's `parent` is still `None` while its own `build()` runs
    /// — `insert_widget` inserts the node parentless and wires the parent link
    /// only after `build()` returns — so an ancestor walk performed from
    /// inside `build()` (which is how every caller uses this) sees an empty
    /// chain and would capture the widget's OWN `enabled` prop as the whole
    /// answer, permanently. That was a real bug: a Button inside a disabled
    /// form stayed painted as if enabled.
    ///
    /// The value is seeded from the live arena and corrected on the next
    /// flush, so a first-`build()` caller (parent not yet wired) and a
    /// rebuild caller (parent wired) both converge before anything paints.
    pub fn effective_enabled_signal(&mut self, id: WidgetId) -> crate::signal::Signal<bool> {
        if let Some(existing) = self
            .arena
            .get(id)
            .and_then(|n| n.effective_enabled_signal.clone())
        {
            return existing;
        }
        // Seed from the live tree. Mid-`build()` the parent is not wired yet,
        // so this is the widget's own state only; `flush_effective_enabled_signals`
        // corrects it against the fully-wired tree before the first paint.
        let seed = self.arena.is_enabled(id);
        let sig = crate::signal::Signal::new(seed);
        let Some(node) = self.arena.get_mut(id) else {
            // Node missing (shouldn't happen in build) — hand back a detached
            // handle so the caller still gets a valid signal.
            return crate::signal::Signal::new(true);
        };
        node.effective_enabled_signal = Some(sig.clone());
        self.arena.watch_effective_enabled(id);
        sig
    }

    /// Refresh every node-resident `effective_enabled_signal` against the live
    /// arena, firing observers only where the value actually changed.
    ///
    /// Unlike [`Self::flush_activation_signals`] this cannot be driven off a
    /// change queue: a node's `enabled_state` is a `Prop<bool>` that may be
    /// bound to an app `Signal` which flips without the arena being notified,
    /// so there is no mutation site at which to record a transition. Instead
    /// this recomputes the (cheap, `O(depth)`) ancestor AND for each opted-in
    /// node and diffs. Only nodes that called
    /// [`Self::effective_enabled_signal`] are visited, so a tree with no
    /// interactive widgets pays nothing.
    ///
    /// Values are collected first and set afterwards: a `Signal::set` observer
    /// may mutate the tree, and must not run while the arena is being walked —
    /// the same discipline as `flush_activation_signals` and the
    /// `focus_within` / `hover_within` updates.
    pub(crate) fn flush_effective_enabled_signals(&mut self) {
        self.arena.prune_effective_enabled_watchers();
        let mut updates: Vec<(crate::signal::Signal<bool>, bool)> = Vec::new();
        for id in self.arena.effective_enabled_watchers() {
            let Some(sig) = self
                .arena
                .get(id)
                .and_then(|n| n.effective_enabled_signal.clone())
            else {
                continue;
            };
            let now = self.arena.is_enabled(id);
            if sig.get() != now {
                updates.push((sig, now));
            }
        }
        for (sig, value) in updates {
            sig.set(value);
        }
    }

    /// Whether a widget is effectively enabled. Returns `false` if the widget
    /// itself or any ancestor has `enabled_state` bound to `false`.
    pub fn is_enabled(&self, id: WidgetId) -> bool {
        self.arena.is_enabled(id)
    }

    /// Bind a widget's Tab-key participation to a boolean prop or
    /// compatibility state binding. When false, the widget is removed
    /// from Tab / Shift+Tab traversal (`cycle_focus`) but remains
    /// reachable via `request_focus` and arrow-key navigation that
    /// calls `request_focus`. Implements the ARIA roving-tabindex
    /// pattern (HTML `tabindex="-1"` semantics). Accepts
    /// `Signal<bool>`, `Prop<bool>`, or plain `bool`.
    /// Publish what a data view's `Space` should do when the row containing
    /// `id` holds the keyboard cursor. See
    /// [`WidgetNode::keyboard_toggle`](crate::arena::WidgetNode).
    pub fn set_keyboard_toggle(
        &mut self,
        id: WidgetId,
        f: std::rc::Rc<dyn Fn(&mut crate::widget::EventContext)>,
    ) {
        if let Some(node) = self.arena.get_mut(id) {
            node.keyboard_toggle = Some(f);
        }
    }

    /// The first keyboard-toggle action published in `root`'s subtree, in
    /// traversal order.
    ///
    /// Searched per keypress rather than cached: a data view rebuilds its rows
    /// as they realize, so an id recorded at build time would outlive the
    /// widget it named.
    pub fn keyboard_toggle_in(
        &self,
        root: WidgetId,
    ) -> Option<std::rc::Rc<dyn Fn(&mut crate::widget::EventContext)>> {
        if let Some(f) = self.arena.get(root).and_then(|n| n.keyboard_toggle.clone()) {
            return Some(f);
        }
        for &child in self.arena.children(root) {
            if let Some(found) = self.keyboard_toggle_in(child) {
                return Some(found);
            }
        }
        None
    }

    pub fn set_tab_stop(&mut self, id: WidgetId, state: impl Into<crate::signal::Prop<bool>>) {
        let prop = state.into();
        // Bind at the lightest level — tab-stop changes never affect
        // layout or paint; cycle_focus reads the current value on
        // each Tab keypress.
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::RepaintOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.tab_stop = Some(prop);
        }
    }

    /// Gate Tab traversal over the whole subtree of `id`: while `gate` reads
    /// `false`, Tab and `first_focusable_descendant` find nothing in it,
    /// whatever Tab-stop props its nodes carry, so a roving group inside it
    /// (a toolbar's current item) is held out too. The subtree stays active,
    /// focusable by a direct request, and present to assistive technology.
    ///
    /// For a container that keeps a part of itself out of the Tab order until
    /// the user steps into it (a `ListView` row in action mode).
    #[doc(hidden)]
    pub fn set_tab_gate(&mut self, id: WidgetId, gate: impl Into<crate::signal::Prop<bool>>) {
        let prop = gate.into();
        // Read on each Tab press, like `tab_stop`.
        prop.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::RepaintOnly,
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.tab_gate = Some(prop);
        }
    }

    /// Current Tab-key participation for a widget. Returns the value
    /// of the `tab_stop` prop if bound, or `true` (the default) when
    /// no binding is present. Mirrors the filter used by
    /// `cycle_focus` — primarily for tests asserting the
    /// roving-tabindex contract.
    pub fn tab_stop(&self, id: WidgetId) -> bool {
        self.arena
            .get(id)
            .and_then(|node| node.tab_stop.as_ref())
            .map(|prop| prop.get())
            .unwrap_or(true)
    }

    /// Declare `id` as a **traversal-scope boundary** with the given policy.
    /// `cycle_focus` then treats the node's subtree as an independent Tab
    /// group: `tab_index` values inside it are scoped (they never collide
    /// with sibling scopes) and `policy` governs Tab at the scope's ends.
    ///
    /// The scope node is forced non-focusable — it is a transparent boundary,
    /// never itself a Tab stop. Called from `BuildContext::set_traversal_scope`
    /// (which the `FocusScope` wrapper widget invokes during `build`), and
    /// directly usable from tests with no dependency on the widgets crate.
    pub fn set_traversal_scope(
        &mut self,
        id: WidgetId,
        policy: crate::focus::TraversalScopePolicy,
    ) {
        if let Some(node) = self.arena.get_mut(id) {
            node.node_traversal_scope = Some(policy);
            node.node_focusable = Some(false);
        }
    }

    /// Remove a previously set traversal-scope marker from `id` (rebuild
    /// paths where a `FocusScope` is replaced by a non-scope widget). Leaves
    /// `node_focusable` untouched — a later handler-set application resets it.
    pub fn clear_traversal_scope(&mut self, id: WidgetId) {
        if let Some(node) = self.arena.get_mut(id) {
            node.node_traversal_scope = None;
        }
    }

    /// Current traversal-scope policy on `id`, if any. For tests asserting
    /// the scope marker contract.
    pub fn traversal_scope(&self, id: WidgetId) -> Option<crate::focus::TraversalScopePolicy> {
        self.arena
            .get(id)
            .and_then(|node| node.node_traversal_scope)
    }

    // --- Theme override ---

    /// Set a theme override on a widget. All descendants of this widget
    /// will see the modified theme during layout and paint.
    /// The override function receives a mutable `Theme` to modify.
    ///
    /// ```
    /// # use teksilo_core::{Widget, LayoutResponse, LayoutContext, widget_tree::WidgetTree};
    /// # use teksilo_canvas::{Size, SizeProposal};
    /// # use teksilo_tokens::ColorTokens;
    /// # #[derive(Debug)] struct MinWidget;
    /// # impl Widget for MinWidget {
    /// #     fn layout_response(&self, _: SizeProposal, _: &LayoutContext) -> LayoutResponse {
    /// #         Size::new(0.0, 0.0).into()
    /// #     }
    /// # }
    /// # let mut tree = WidgetTree::new();
    /// # let panel_id = tree.add(MinWidget);
    /// tree.set_theme_override(panel_id, |theme| {
    ///     theme.colors = ColorTokens::dark_default();
    /// });
    /// ```
    pub fn set_theme_override(
        &mut self,
        id: WidgetId,
        f: impl Fn(&mut crate::styles::Theme) + 'static,
    ) {
        let had_override = self
            .arena
            .get(id)
            .is_some_and(|n| n.theme_override.is_some());
        if let Some(node) = self.arena.get_mut(id) {
            node.theme_override = Some(crate::environment::ThemeOverride { func: Box::new(f) });
            node.dirty.needs_layout = true;
            node.dirty.needs_paint = true;
        }
        if !had_override {
            self.arena.theme_override_count += 1;
        }
    }

    /// Get the resolved theme for a specific widget (applying ancestor overrides).
    pub fn resolved_theme(&self, id: WidgetId) -> crate::styles::Theme {
        self.arena.resolve_theme(id, &self.theme).into_owned()
    }

    // --- Content language ---

    /// Declare the language of `id`'s content and its subtree's, as
    /// [`WidgetBuilder::content_language`](crate::widget_builder::WidgetBuilder::content_language)
    /// does at the widget's creation site. `None` withdraws a declaration.
    pub fn set_content_language(
        &mut self,
        id: WidgetId,
        language: Option<crate::signal::Prop<Option<crate::language::LanguageTag>>>,
    ) {
        match language {
            Some(language) => self.install_content_language(id, language),
            None => {
                if self.arena.declares_content_language(id) {
                    self.arena.set_content_language(id, None);
                    self.content_language_changed(id);
                }
            }
        }
    }

    /// The language of `id`'s content: its own declaration, else the nearest
    /// ancestor's, else, for an overlay's content, that of the widget the
    /// overlay is attached to. `None` when nothing declares one: the content
    /// is in the application's locale.
    pub fn content_language(&self, id: WidgetId) -> Option<crate::language::LanguageTag> {
        self.arena
            .content_language_of(id, Some(&self.overlay_manager))
    }

    /// Store a declaration on `id` and keep it live: a bound prop is
    /// registered so that a change re-lays out and repaints the subtree and
    /// re-walks the accessibility tree (see
    /// [`content_language_changed`](Self::content_language_changed)).
    pub(crate) fn install_content_language(
        &mut self,
        id: WidgetId,
        language: crate::signal::Prop<Option<crate::language::LanguageTag>>,
    ) {
        // `Relayout` is the visual half: the binding flush widens it to the
        // declaring node's subtree (see `flush_bindings_into_arena`), because
        // every text widget below it shapes with the language. The
        // accessibility half re-walks the tree.
        language.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::Relayout,
        );
        language.register_if_bound(
            id,
            &self.binding_registry,
            crate::binding::BindingLevel::AccessibilityOnly,
        );
        if self.arena.set_content_language(id, Some(language)) {
            self.content_language_changed(id);
        }
    }

    /// Attach the objects of the picture `id` paints. See
    /// [`AccessObjects`](crate::AccessObjects).
    pub(crate) fn install_access_objects(
        &mut self,
        id: WidgetId,
        objects: crate::access_objects::AccessObjects,
    ) {
        let shown = self.activation_signal(id);
        objects.attach(
            id,
            shown,
            self.pending_wake_at.clone(),
            self.a11y_update_requested.clone(),
            self.frame_tick_requested.clone(),
        );
        if let Some(node) = self.arena.get_mut(id) {
            node.access_objects = Some(objects.clone());
            self.access_object_owners.retain(|(owner, _)| *owner != id);
            self.access_object_owners.push((id, objects));
            self.a11y_dirty = true;
        }
    }

    /// What follows a change to the language declared on `id`: everything in
    /// its subtree is laid out and painted again, since a text widget may
    /// shape differently, and the accessibility tree is walked again.
    pub(crate) fn content_language_changed(&mut self, id: WidgetId) {
        self.arena.mark_needs_layout(id);
        self.arena.mark_ancestors_need_layout(id);
        self.arena.mark_subtree_needs_paint(id);
        self.a11y_dirty = true;
    }
}

impl Default for WidgetTree {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod activation_signal_tests {
    use super::*;
    use crate::build_context::BuildContext;
    use crate::signal::Signal;
    use crate::widget::{LayoutContext, LayoutResponse, Widget};
    use teksilo_canvas::SizeProposal;

    /// A leaf that, on build, opts into its activation signal and mirrors it
    /// into an out-of-band signal the test can read.
    #[derive(Debug)]
    struct ActivationProbe {
        log: Signal<Vec<bool>>,
    }

    impl Widget for ActivationProbe {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let id = ctx.self_id();
            let vis = ctx.activation_signal(id);
            let log = self.log.clone();
            ctx.effect(&vis, move |active| {
                let mut v = log.get();
                v.push(*active);
                log.set(v);
            });
            Vec::new()
        }

        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(10.0, 10.0).into()
        }
    }

    /// A widget that enqueues a post-mount action via `run_after_mount` has it
    /// run exactly once, with a real `EventContext`, when the tree drains
    /// (`run_mount_actions`) — and `has_pending_mount_actions` reflects the
    /// queue state.
    #[derive(Debug)]
    struct MountActionProbe {
        ran: Signal<u32>,
    }

    impl Widget for MountActionProbe {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let ran = self.ran.clone();
            ctx.run_after_mount(move |_ectx| ran.set(ran.get() + 1));
            Vec::new()
        }

        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(10.0, 10.0).into()
        }
    }

    #[test]
    fn run_after_mount_runs_once_on_drain() {
        let mut tree = WidgetTree::new();
        let ran = Signal::new(0_u32);
        tree.add(MountActionProbe { ran: ran.clone() });
        tree.layout(SizeProposal::exact(100.0, 100.0));

        // Queued during build, not yet run.
        assert!(tree.has_pending_mount_actions());
        assert_eq!(ran.get(), 0);

        // Drain with a Noop sink (as headless callers do).
        tree.run_mount_actions(&mut crate::window::NoopWindowOps);
        assert_eq!(ran.get(), 1);
        assert!(!tree.has_pending_mount_actions());

        // Draining again is a no-op (the queue is empty).
        tree.run_mount_actions(&mut crate::window::NoopWindowOps);
        assert_eq!(ran.get(), 1);
    }

    #[test]
    fn activation_signal_fires_on_dormant_and_reactivate() {
        let mut tree = WidgetTree::new();
        let log = Signal::new(Vec::<bool>::new());
        let probe = tree.add(ActivationProbe { log: log.clone() });

        // Gate the probe's visibility on a signal.
        let visible = Signal::new(true);
        tree.visible_when(probe, visible.clone());
        tree.layout(SizeProposal::exact(100.0, 100.0));

        // Initially active: effect registration alone fires nothing.
        assert_eq!(log.get(), Vec::<bool>::new());

        // Hide → dormant → activation signal false.
        visible.set(false);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(log.get(), vec![false]);

        // Show → active → activation signal true.
        visible.set(true);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(log.get(), vec![false, true]);

        // Redundant relayout while active fires nothing new.
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(log.get(), vec![false, true]);
    }

    /// **A node parked and re-woken before the flush never looks dormant.**
    ///
    /// `pending_activation_changes` is an append-only queue, so this records
    /// two edges; replaying them in order would hand observers a `false` that
    /// was already superseded — for a state signal that is a lie, not a
    /// history. `present_in_tree_modal_request` takes exactly this route on
    /// every dialog (build the content, park it, mount the scrim, wake it,
    /// *then* move focus in), and the stale `false` landed after the focus
    /// dispatch: a text editor's dormancy handler wiped the focus it had just
    /// been granted and the dialog opened with no caret.
    #[test]
    fn a_park_and_wake_inside_one_batch_fires_nothing() {
        let mut tree = WidgetTree::new();
        let log = Signal::new(Vec::<bool>::new());
        let probe = tree.add(ActivationProbe { log: log.clone() });
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(log.get(), Vec::<bool>::new());

        tree.set_dormant(probe);
        tree.activate(probe);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(
            log.get(),
            Vec::<bool>::new(),
            "a node that ends the batch where it started never observably \
             changed — firing the intermediate `false` makes observers act on \
             a state that was never visible",
        );

        // The converse still reports: a batch with a *net* transition fires
        // once, with the state the node actually ended in.
        tree.activate(probe);
        tree.set_dormant(probe);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(
            log.get(),
            vec![false],
            "a net Active→Dormant batch must still report, exactly once",
        );

        tree.activate(probe);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert_eq!(log.get(), vec![false, true]);
    }
}

#[cfg(test)]
mod visible_when_builder_tests {
    use super::*;
    use crate::signal::{Prop, Signal};
    use crate::widget_builder::WidgetBuilder;

    /// `.visible_when(signal)` on any widget builder threads a *bound*
    /// visibility prop onto the inserted node — so `teksu!`'s property form
    /// (`Widget { visible_when: sig }`) reaches the same `node.visible_state`
    /// slot as the imperative `ctx.visible_when(id, sig)`.
    #[test]
    fn visible_when_builder_binds_node_visibility() {
        let mut tree = WidgetTree::new();
        let shown = Signal::new(false);
        let id = tree.add(crate::test_widgets::FillWidget::new().visible_when(shown.clone()));

        let node = tree.arena.get(id).expect("node exists");
        assert!(
            matches!(node.visible_state, Some(Prop::Bound(_))),
            "`.visible_when(Signal)` must store a bound visibility prop"
        );
    }

    /// A static `bool` is accepted too (`Prop::Static`), matching
    /// `ctx.visible_when` / `access_hidden` semantics.
    #[test]
    fn visible_when_builder_accepts_static_bool() {
        let mut tree = WidgetTree::new();
        let id = tree.add(crate::test_widgets::FillWidget::new().visible_when(false));

        let node = tree.arena.get(id).expect("node exists");
        assert!(matches!(node.visible_state, Some(Prop::Static(false))));
    }
}

#[cfg(test)]
mod text_scale_tests {
    use super::*;

    #[test]
    fn effective_theme_starts_equal_to_theme() {
        let tree = WidgetTree::new();
        assert_eq!(
            tree.effective_theme.typography.body.size,
            tree.theme.typography.body.size
        );
        assert_eq!(tree.user_text_scale(), 1.0);
    }

    #[test]
    fn effective_text_scale_and_signal_track_the_combined_factor() {
        let mut tree = WidgetTree::new();
        assert_eq!(tree.effective_text_scale(), 1.0);
        assert_eq!(tree.text_scale_signal().get(), 1.0);

        tree.set_user_text_scale(1.5);
        assert!((tree.effective_text_scale() - 1.5).abs() < 0.001);
        assert!((tree.text_scale_signal().get() - 1.5).abs() < 0.001);

        // OS preference multiplies in.
        tree.set_accessibility_preferences(false, false, 2.0);
        assert!((tree.effective_text_scale() - 3.0).abs() < 0.01);
        assert!((tree.text_scale_signal().get() - 3.0).abs() < 0.01);
    }

    #[test]
    fn text_metrics_changed_lays_out_and_paints_everything_again() {
        let mut tree = WidgetTree::new();
        let id = tree.add(crate::test_widgets::FillWidget::new());
        tree.layout(SizeProposal::exact(100.0, 50.0));
        let _ = tree.render();
        assert!(!tree.arena.any_needs_layout(), "laid out");
        tree.text_metrics_changed();
        assert!(tree.arena.any_needs_layout());
        let node = tree.arena.get(id).expect("the node");
        assert!(node.dirty.needs_paint);
        assert!(node.cached_paint.is_none());
    }

    #[test]
    fn set_user_text_scale_scales_effective_typography() {
        let mut tree = WidgetTree::new();
        let base = tree.theme.typography.body.size;
        tree.set_user_text_scale(1.5);
        assert!((tree.effective_theme.typography.body.size - base * 1.5).abs() < 0.001);
        // The unscaled base theme is untouched.
        assert_eq!(tree.theme.typography.body.size, base);
    }

    #[test]
    fn set_theme_preserves_existing_user_scale() {
        let mut tree = WidgetTree::new();
        tree.set_user_text_scale(2.0);
        let dark = crate::presets::intui::dark();
        let dark_base = dark.typography.body.size;
        tree.set_theme(dark);
        assert!((tree.effective_theme.typography.body.size - dark_base * 2.0).abs() < 0.001);
    }

    #[test]
    fn os_text_scale_multiplies_with_user_scale() {
        let mut tree = WidgetTree::new();
        let base = tree.theme.typography.body.size;
        tree.set_user_text_scale(1.5);
        // OS preference reports 1.2 → combined 1.8.
        tree.set_accessibility_preferences(false, false, 1.2);
        assert!((tree.effective_theme.typography.body.size - base * 1.8).abs() < 0.01);
    }

    #[test]
    fn same_scale_is_a_noop_and_factor_is_clamped() {
        let mut tree = WidgetTree::new();
        tree.set_user_text_scale(1.5);
        // Re-setting the same value should not panic / change anything.
        tree.set_user_text_scale(1.5);
        assert_eq!(tree.user_text_scale(), 1.5);
        // Out-of-range clamps into [0.25, 8.0].
        tree.set_user_text_scale(100.0);
        assert_eq!(tree.user_text_scale(), 8.0);
    }
}

/// Covers the `WidgetTree`-level facts
/// `teksilo_app::WindowManager::request_redraw_needing_render` (the
/// targeted cross-window redraw added for shared-`Signal` dispatch
/// fan-out) relies on: `needs_reconcile()`, `reconcile()` and
/// `needs_render()`, in isolation. The sweep's per-window step is tested in
/// `teksilo_app`'s `cross_window` module, over these same trees.
#[cfg(test)]
mod cross_window_redraw_signal_tests {
    use super::*;
    use crate::signal::Signal;
    use crate::test_widgets::{FillWidget, StackWidget};
    use teksilo_canvas::SizeProposal;

    /// The premise the fix acts on, AND the trap a naive fix would fall
    /// into. A `Signal` shared by two independent trees (standing in for
    /// two windows) is supposed to dirty both when mutated, even though
    /// only one of them is the tree whose dispatch made the mutation —
    /// but `Signal::set` only flips a dirty flag on the signal itself and
    /// in the `BindingRegistry`; nothing walks that into a tree's
    /// `needs_layout` / `needs_paint` bits (what `needs_render()` reads)
    /// except that tree's OWN reconcile, run by its `reconcile()` or at
    /// the top of its OWN `layout()`. So immediately after the mutation,
    /// with neither tree having reconciled, BOTH read clean: a naive
    /// "just check `needs_render()`" cross-window redraw would see
    /// nothing to do and stay a permanent no-op. Once tree B reconciles,
    /// the same mutation is finally visible there. This test reconciles
    /// through `layout()`, the frame's path;
    /// `reconcile_makes_a_shared_write_visible_without_laying_out` does it
    /// through `reconcile()`, the sweep's.
    ///
    /// Each tree wraps its gated leaf in a `StackWidget` parent (rather
    /// than gating a bare root leaf) so the fact under test — an ACTIVE
    /// widget ending up dirty — is unambiguous: `any_needs_layout()` /
    /// `any_needs_paint()` only ever look at `Active` nodes, and a leaf
    /// that itself goes dormant is deliberately excluded from both (a
    /// hidden widget has nothing to paint). What must go dirty here is
    /// the STILL-ACTIVE stack, via `mark_ancestors_need_layout` — the
    /// same mechanism that makes a real window's content re-flow around
    /// a child that just appeared or disappeared.
    #[test]
    fn a_shared_signal_mutation_only_shows_up_after_that_trees_own_layout_reconciles_it() {
        let shared = Signal::new(true);

        let mut tree_a = WidgetTree::new();
        let stack_a = tree_a.add(StackWidget::new());
        let id_a = tree_a.add_child(stack_a, FillWidget::new());
        tree_a.visible_when(id_a, shared.clone());

        let mut tree_b = WidgetTree::new();
        let stack_b = tree_b.add(StackWidget::new());
        let id_b = tree_b.add_child(stack_b, FillWidget::new());
        tree_b.visible_when(id_b, shared.clone());

        let proposal = SizeProposal::exact(100.0, 100.0);

        // Bring both to the same clean baseline a real event loop reaches
        // after its initial layout + paint.
        tree_a.layout(proposal);
        tree_a.render();
        tree_b.layout(proposal);
        tree_b.render();
        assert!(!tree_a.needs_render(), "precondition: tree A starts clean");
        assert!(!tree_b.needs_render(), "precondition: tree B starts clean");

        // Simulate a handler mutating the shared Signal during tree A's
        // dispatch. Neither tree re-runs layout() here yet.
        shared.set(false);

        assert!(
            !tree_a.needs_render(),
            "the mutation alone does not retroactively dirty tree A either — \
             a Signal write cannot poke an arena directly, only the next \
             process_state_changes (inside layout()) can"
        );
        assert!(
            !tree_b.needs_render(),
            "and tree B reads exactly as clean as tree A does at this point — \
             checking needs_render() without reconciling first cannot tell them apart"
        );

        // ...but they are NOT indistinguishable to `needs_reconcile()`,
        // which is what `request_redraw_needing_render` actually gates
        // its reconcile on. Both trees observe the shared Signal, so
        // both report pending reactive work here — and asking is
        // read-only, so asking tree A first does not answer for tree B.
        assert!(
            tree_a.needs_reconcile() && tree_b.needs_reconcile(),
            "both trees must report pending reactive work from the shared write"
        );

        // Tree B's own frame: its layout reconciles first, which is what
        // walks a pending Signal-driven change into the arena.
        tree_b.layout(proposal);

        assert!(
            tree_b.needs_render(),
            "tree B, which merely OBSERVES the shared Signal, is now dirty — \
             this is the cross-tree fan-out request_redraw_needing_render \
             exists to notice (via its own reconcile-then-check) and repaint"
        );
        assert!(
            !tree_b.needs_reconcile(),
            "and having reconciled, tree B's gate closes again"
        );
        assert!(
            tree_a.needs_reconcile(),
            "while tree A — which has NOT reconciled — is still waiting; one \
             window's reconcile must never close another's gate"
        );
    }

    /// The gate `request_redraw_needing_render` asks must stay SHUT for
    /// a window with nothing reactive pending: that method runs after
    /// every dispatched event, for every open window, and an open gate
    /// costs a reconcile, or a tick for a window that draws nothing.
    #[test]
    fn needs_reconcile_is_false_for_an_idle_tree() {
        let shared = Signal::new(true);
        let mut idle = WidgetTree::new();
        let stack = idle.add(StackWidget::new());
        let leaf = idle.add_child(stack, FillWidget::new());
        idle.visible_when(leaf, shared.clone());
        idle.layout(SizeProposal::exact(100.0, 100.0));
        idle.render();

        assert!(!idle.needs_reconcile(), "nothing written — gate shut");
        assert!(!idle.needs_reconcile(), "and asking does not open it");

        shared.set(false);
        assert!(idle.needs_reconcile(), "a write opens it");
        idle.layout(SizeProposal::exact(100.0, 100.0));
        assert!(!idle.needs_reconcile(), "reconciling closes it again");
    }

    /// A *pending* `animate_to` contributes no scheduler deadline until
    /// `process_pending_animations` promotes it, so `next_timer_deadline`
    /// (and therefore `request_redraw_due`) cannot see it. The gate must,
    /// or arming an animation from another window's handler would leave
    /// it parked until something unrelated woke the window.
    #[test]
    fn needs_reconcile_sees_an_animation_armed_but_not_yet_started() {
        let mut tree = WidgetTree::new();
        let id = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(50.0, 50.0));
        tree.render();

        // Registered but deliberately NOT bound to any widget, so the
        // binding-registry term cannot be what notices it.
        let anim = Signal::new_animated(0.0_f32);
        tree.register_animated_signal(&anim, id);
        assert!(!tree.needs_reconcile(), "precondition: nothing armed yet");

        anim.animate_to(
            1.0,
            std::time::Duration::from_millis(200),
            teksilo_tokens::Easing::Linear,
        );
        assert!(
            tree.needs_reconcile(),
            "an armed-but-unstarted animation is reactive work only layout() can pick up"
        );
        assert!(
            anim.has_pending_animation(),
            "and asking must not have consumed the request"
        );

        tree.layout(SizeProposal::exact(50.0, 50.0));
        assert!(
            !anim.has_pending_animation(),
            "the reconcile promoted it into the scheduler"
        );
    }

    /// An animation armed *after* the wall clock has overtaken the simulated one
    /// must still run.
    ///
    /// `layout` promotes a pending `animate_to` into the scheduler; once
    /// `tick_animations` is driving the tree, the scheduler is only ever ticked at
    /// `sim_clock`. Stamping the promotion with `Instant::now()` therefore put the
    /// start in the scheduler's *future* the moment a test's real time outran the
    /// simulated time it had asked for — and a start in the future does not run
    /// slow, it does not run at all. That made animated headless tests a function
    /// of machine load: green run alone, frozen once a full suite filled the cores
    /// and stretched each test's wall-clock time past its simulated budget.
    ///
    /// The two clocks below are the shape of that: 90 ms simulated against at
    /// least 100 ms real, so simulated time never catches up. Under the old
    /// behaviour the animation stays pinned at its start value forever.
    #[test]
    fn an_animation_armed_after_real_time_outran_the_sim_clock_still_runs() {
        let mut tree = WidgetTree::new();
        let id = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(50.0, 50.0));

        // Put the tree in simulated time, then let the wall clock get ahead of it.
        tree.tick_animations(std::time::Duration::from_millis(10));
        std::thread::sleep(std::time::Duration::from_millis(100));

        let anim = Signal::new_animated(0.0_f32);
        tree.register_animated_signal(&anim, id);
        anim.animate_to(
            1.0,
            std::time::Duration::from_millis(50),
            teksilo_tokens::Easing::Linear,
        );
        tree.layout(SizeProposal::exact(50.0, 50.0));

        // 80 ms of simulated time against a 50 ms animation: comfortably finished
        // on the only clock the scheduler is ever ticked with, and still short of
        // the ~100 ms of real time that has passed.
        tree.tick_animations(std::time::Duration::from_millis(80));

        assert_eq!(
            anim.get(),
            1.0,
            "the animation must be measured against the clock it is ticked with, \
             not the wall clock that has already run past it"
        );
        assert!(
            !tree.has_active_animations(),
            "and having reached its target it must be off the scheduler"
        );
    }

    /// A layout pass on a simulated tree advances no animation.
    ///
    /// The mirror image of the test above, and the other half of the same
    /// contract: `layout` both **promotes** a pending `animate_to` and
    /// **ticks** the scheduler, and it has to do both against the same clock.
    /// Promoting at `sim_clock` while ticking at `Instant::now()` hands the
    /// freshly promoted animation an elapsed time equal to the tree's entire
    /// wall-clock age — so it finishes inside the very layout pass that started
    /// it, and how much of it a test ever observes depends on how long that
    /// test took to get there.
    ///
    /// The 120 ms slept below is what the wall clock would contribute; the
    /// tween is 100 ms, so under the old behaviour it is already over before
    /// the caller advances anything.
    #[test]
    fn a_layout_pass_on_a_simulated_tree_advances_no_animation() {
        let mut tree = WidgetTree::new();
        let id = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(50.0, 50.0));

        // Put the tree on the simulated clock, then let real time run past the
        // whole duration of the animation that is about to be armed.
        tree.advance_time(std::time::Duration::from_millis(1));
        std::thread::sleep(std::time::Duration::from_millis(120));

        let anim = Signal::new_animated(0.0_f32);
        tree.register_animated_signal(&anim, id);
        anim.animate_to(
            100.0,
            std::time::Duration::from_millis(100),
            teksilo_tokens::Easing::Linear,
        );
        tree.layout(SizeProposal::exact(50.0, 50.0));

        assert_eq!(
            anim.get(),
            0.0,
            "a layout pass promotes the animation; it does not also age it by \
             however long the tree has been alive"
        );

        // It moves when, and only when, the clock is advanced.
        tree.advance_time(std::time::Duration::from_millis(50));
        assert!(
            (anim.get() - 50.0).abs() < 2.0,
            "half of a 100 ms linear tween: {}",
            anim.get()
        );
    }

    /// `needs_render()` (paint/layout dirt only) must stay `false` while a
    /// per-frame `Signal<f32>` animation is merely *running*, with nothing
    /// new to paint. `request_redraw_needing_render` filters on
    /// `needs_render()`, not the broader `needs_redraw()`, precisely so a
    /// window with a live animation isn't forced into an extra immediate
    /// redraw on every sibling-window event — that would defeat the 60 Hz
    /// `WaitUntil` pacing those animations already get elsewhere and
    /// reintroduce the uncapped free-running redraw bug that pacing was
    /// written to remove.
    #[test]
    fn needs_render_excludes_a_running_animation_with_no_dirty_paint() {
        let mut tree = WidgetTree::new();
        let id = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(50.0, 50.0));
        tree.render();
        assert!(!tree.needs_render(), "precondition: tree starts clean");
        assert!(!tree.needs_redraw(), "precondition: nothing running yet");

        let anim = Signal::new_animated(0.0_f32);
        tree.register_animated_signal(&anim, id);
        anim.animate_to(
            1.0,
            std::time::Duration::from_millis(200),
            teksilo_tokens::Easing::Linear,
        );
        // `process_pending_animations` (which picks up the pending
        // `animate_to` and starts it on the scheduler) runs inside `layout`.
        tree.layout(SizeProposal::exact(50.0, 50.0));

        assert!(
            tree.needs_redraw(),
            "an animation just started, so needs_redraw() (has_running()) must be true"
        );
        assert!(
            !tree.needs_render(),
            "but nothing is actually dirty for paint/layout — needs_render() must stay false, \
             which is the whole point of using it (not needs_redraw()) as the cross-window filter"
        );
    }

    /// `reconcile()` answers the sweep's question without a layout: the tree
    /// that only observes a shared write comes out of it needing a render,
    /// and no layout pass has run. The write flips a `visible_when` gate, so
    /// it also reports a structural layout, and the layout that follows finds
    /// the marks and parks the leaf.
    #[test]
    fn reconcile_makes_a_shared_write_visible_without_laying_out() {
        let shared = Signal::new(true);

        let mut tree_a = WidgetTree::new();
        let stack_a = tree_a.add(StackWidget::new());
        let id_a = tree_a.add_child(stack_a, FillWidget::new());
        tree_a.visible_when(id_a, shared.clone());

        let mut tree_b = WidgetTree::new();
        let stack_b = tree_b.add(StackWidget::new());
        let id_b = tree_b.add_child(stack_b, FillWidget::new());
        tree_b.visible_when(id_b, shared.clone());

        let proposal = SizeProposal::exact(100.0, 100.0);
        for tree in [&mut tree_a, &mut tree_b] {
            tree.layout(proposal);
            tree.render();
        }
        let passes_a = tree_a.layout_passes();
        let passes_b = tree_b.layout_passes();

        shared.set(false);
        tree_b.reconcile();

        assert!(tree_b.needs_render(), "the observer must be redrawn");
        assert!(!tree_b.needs_reconcile(), "and its reconcile is done");
        assert_eq!(tree_b.layout_passes(), passes_b, "without a layout pass");
        assert!(
            tree_b.is_active(id_b),
            "nothing parked by the reconcile itself"
        );
        assert!(
            tree_b.needs_structural_layout(),
            "but the gate to apply is reported, so the sweep lays B out"
        );
        assert!(
            tree_a.needs_reconcile(),
            "one tree's reconcile leaves the other tree's pending"
        );
        assert_eq!(tree_a.layout_passes(), passes_a);

        // The frame: what the marks asked for is laid out and drawn.
        tree_b.layout(proposal);
        assert!(!tree_b.is_active(id_b), "the layout parks the hidden leaf");
        assert!(!tree_b.needs_structural_layout());
        tree_b.render();
        assert!(!tree_b.needs_render());
    }

    /// A data-driven rebuild is marked by the reconcile, reported as
    /// structural, and carried out by a layout. Rebuilding in the reconcile
    /// would put fresh children with no bounds under the pointer until a
    /// layout gave them some.
    #[test]
    fn reconcile_marks_a_rebuild_and_leaves_it_to_the_layout() {
        #[derive(Debug)]
        struct Rebuilt {
            data: Signal<u32>,
            builds: std::rc::Rc<std::cell::Cell<u32>>,
        }
        impl crate::widget::Widget for Rebuilt {
            fn build(&mut self, ctx: &mut crate::build_context::BuildContext) -> Vec<WidgetId> {
                self.data.bind_to(
                    ctx.self_id(),
                    ctx.binding_registry(),
                    crate::binding::BindingLevel::Rebuild,
                );
                self.builds.set(self.builds.get() + 1);
                vec![ctx.add(FillWidget::new())]
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &crate::widget::LayoutContext,
            ) -> crate::widget::LayoutResponse {
                proposal.resolve(10.0, 10.0).into()
            }
        }

        let data = Signal::new(0_u32);
        let builds = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut tree = WidgetTree::new();
        let stack = tree.add(StackWidget::new());
        let rebuilt = tree.add_child(
            stack,
            Rebuilt {
                data: data.clone(),
                builds: builds.clone(),
            },
        );
        let proposal = SizeProposal::exact(100.0, 100.0);
        tree.layout(proposal);
        tree.render();
        let children_before = tree.children(rebuilt);
        let built = builds.get();
        let passes = tree.layout_passes();

        data.set(1);
        tree.reconcile();

        assert!(
            tree.needs_render(),
            "the rebuild shows, so the window is poked"
        );
        assert_eq!(builds.get(), built, "but nothing is rebuilt yet");
        assert_eq!(tree.children(rebuilt), children_before);
        assert_eq!(tree.layout_passes(), passes);
        assert!(
            tree.needs_structural_layout(),
            "the rebuild is reported, so the sweep lays the window out"
        );

        tree.layout(proposal);
        assert_eq!(builds.get(), built + 1, "the layout rebuilds it");
        assert_ne!(tree.children(rebuilt), children_before);
        assert!(!tree.needs_structural_layout());
    }

    /// What a drag or a selection writes on every move, a repaint or a
    /// relayout of a widget that stays where it is, is not structural: the
    /// sweep leaves it to the frame.
    #[test]
    fn paint_and_relayout_marks_need_no_structural_layout() {
        let paint = Signal::new(0_u32);
        let relayout = Signal::new(0_u32);
        let mut tree = WidgetTree::new();
        let stack = tree.add(StackWidget::new());
        let painted = tree.add_child(stack, FillWidget::new());
        let relaid = tree.add_child(stack, FillWidget::new());
        paint.bind_to(
            painted,
            tree.binding_registry(),
            crate::binding::BindingLevel::RepaintOnly,
        );
        relayout.bind_to(
            relaid,
            tree.binding_registry(),
            crate::binding::BindingLevel::Relayout,
        );
        tree.layout(SizeProposal::exact(100.0, 100.0));
        tree.render();

        paint.set(1);
        relayout.set(1);
        tree.reconcile();

        assert!(tree.needs_render());
        assert!(!tree.needs_structural_layout());
    }

    /// A focus request for a dormant node waits for a layout to wake it, and
    /// the next key must find it there: structural.
    #[test]
    fn a_focus_request_for_a_dormant_node_needs_a_structural_layout() {
        let shown = Signal::new(false);
        let mut tree = WidgetTree::new();
        let stack = tree.add(StackWidget::new());
        let field = tree.add_child(stack, FillWidget::new());
        tree.visible_when(field, shown.clone());
        let proposal = SizeProposal::exact(100.0, 100.0);
        tree.layout(proposal);
        assert!(!tree.needs_structural_layout(), "precondition: settled");

        tree.focus(field);
        assert!(tree.needs_structural_layout(), "the request waits");
        shown.set(true);
        tree.layout(proposal);
        assert_eq!(tree.focused(), Some(field), "the layout lands it");
        assert!(!tree.needs_structural_layout());
    }

    /// A rebuild marked on a dormant node waits for the pass that wakes it,
    /// and no event reaches its structure meanwhile: not structural.
    #[test]
    fn a_rebuild_mark_on_a_dormant_node_needs_no_structural_layout() {
        let mut tree = WidgetTree::new();
        let stack = tree.add(StackWidget::new());
        let parked = tree.add_child(stack, FillWidget::new());
        tree.visible_when(parked, false);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert!(!tree.is_active(parked), "precondition: parked");

        tree.arena_mark_needs_rebuild_for_testing(parked);
        assert!(!tree.needs_structural_layout());
        tree.arena_mark_needs_rebuild_for_testing(stack);
        assert!(tree.needs_structural_layout(), "an active one is");
    }

    /// A rebuild written while a press holds its capture is left undone by
    /// the pass, which still counts its mark as laid out. Held, it asks for
    /// no layout per event; once the release ends the capture, it is
    /// structural again, so the sweep lays the window out before the next
    /// event reaches the old children.
    #[test]
    fn a_rebuild_held_back_for_a_capture_is_structural_once_released() {
        #[derive(Debug)]
        struct Rebuilt {
            data: Signal<u32>,
            builds: std::rc::Rc<std::cell::Cell<u32>>,
        }
        impl crate::widget::Widget for Rebuilt {
            fn build(&mut self, ctx: &mut crate::build_context::BuildContext) -> Vec<WidgetId> {
                self.data.bind_to(
                    ctx.self_id(),
                    ctx.binding_registry(),
                    crate::binding::BindingLevel::Rebuild,
                );
                self.builds.set(self.builds.get() + 1);
                use crate::widget_builder::WidgetBuilder;
                vec![ctx.add(FillWidget::new().on_tap(|_event, _ctx| {}))]
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &crate::widget::LayoutContext,
            ) -> crate::widget::LayoutResponse {
                proposal.resolve(100.0, 100.0).into()
            }
        }

        let data = Signal::new(0_u32);
        let builds = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut tree = WidgetTree::new();
        tree.add(Rebuilt {
            data: data.clone(),
            builds: builds.clone(),
        });
        let proposal = SizeProposal::exact(100.0, 100.0);
        tree.layout(proposal);
        tree.render();
        let built = builds.get();
        let at = teksilo_canvas::Point::new(10.0, 10.0);
        tree.enter_simulated_mode();

        tree.pointer_down_button(at, crate::event::PointerButton::Primary);
        assert!(
            tree.captures_defer_rebuilds(),
            "precondition: the press captures"
        );
        data.set(1);
        tree.reconcile();
        assert!(tree.needs_structural_layout(), "a new mark");
        tree.layout(proposal);
        assert_eq!(builds.get(), built, "held back for the capture");
        assert!(
            !tree.needs_structural_layout(),
            "and no layout per event while it is held"
        );

        tree.pointer_up_button(at, crate::event::PointerButton::Primary);
        assert!(!tree.captures_defer_rebuilds());
        assert!(
            tree.needs_structural_layout(),
            "the release lets it go ahead"
        );
        tree.layout(proposal);
        assert_eq!(builds.get(), built + 1, "the layout rebuilds it");
        assert!(!tree.needs_structural_layout());
    }

    /// An `animate_to` armed from another window's handler is started by the
    /// reconcile, so its deadline wakes this window, with no layout run.
    #[test]
    fn reconcile_starts_a_pending_animation() {
        let mut tree = WidgetTree::new();
        let id = tree.add(FillWidget::new());
        tree.layout(SizeProposal::exact(50.0, 50.0));
        tree.render();
        let passes = tree.layout_passes();

        let anim = Signal::new_animated(0.0_f32);
        tree.register_animated_signal(&anim, id);
        anim.animate_to(
            1.0,
            std::time::Duration::from_millis(200),
            teksilo_tokens::Easing::Linear,
        );
        assert!(tree.next_timer_deadline().is_none(), "not started yet");

        tree.reconcile();

        assert!(!anim.has_pending_animation(), "promoted to the scheduler");
        assert!(
            tree.next_timer_deadline().is_some(),
            "its deadline now wakes the window"
        );
        assert!(!tree.needs_reconcile());
        assert_eq!(tree.layout_passes(), passes);
    }
}

#[cfg(test)]
mod effective_enabled_signal_tests {
    use super::*;
    use crate::build_context::BuildContext;
    use crate::signal::Signal;
    use crate::widget::{LayoutContext, LayoutResponse, Widget};
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_canvas::SizeProposal;

    type SignalSlot = Rc<RefCell<Option<Signal<bool>>>>;

    /// A leaf that opts into `effective_enabled_signal` from inside its own
    /// `build()` — the only way real widgets use it, and the case that was
    /// broken. It publishes the handle so the test can read the live value.
    #[derive(Debug)]
    struct EnabledProbe {
        out: SignalSlot,
    }

    impl Widget for EnabledProbe {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let id = ctx.self_id();
            let sig = ctx.effective_enabled_signal(id);
            // Also pins that the signal is *mutable*: the previous derived
            // implementation panicked here with "observe() is only supported
            // on mutable signals", which is why widgets could not use
            // `ctx.effect` to react to being disabled.
            ctx.effect(&sig, |_| {});
            *self.out.borrow_mut() = Some(sig);
            Vec::new()
        }

        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(10.0, 10.0).into()
        }
    }

    /// A composite that adds the probe through the ordinary `ctx.add` idiom, so
    /// the child is inserted PARENTLESS and builds before its parent link is
    /// wired — the exact situation that defeated the old
    /// walk-the-ancestors-at-call-time implementation.
    #[derive(Debug)]
    struct Form {
        enabled: Signal<bool>,
        out: SignalSlot,
    }

    impl Widget for Form {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let id = ctx.self_id();
            ctx.enabled_when(id, self.enabled.clone());
            vec![ctx.add(EnabledProbe {
                out: self.out.clone(),
            })]
        }

        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(10.0, 10.0).into()
        }
    }

    fn mount_form(enabled: Signal<bool>) -> (WidgetTree, WidgetId, Signal<bool>) {
        let out: SignalSlot = Rc::new(RefCell::new(None));
        let mut tree = WidgetTree::new();
        let form = tree.add(Form {
            enabled,
            out: out.clone(),
        });
        tree.layout(SizeProposal::exact(100.0, 100.0));
        let sig = out.borrow().clone().expect("probe published its signal");
        (tree, form, sig)
    }

    /// THE REGRESSION. A widget whose own `enabled` is untouched must still
    /// report disabled when an ANCESTOR is disabled. This failed before the
    /// signal became node-resident: `insert_widget` inserts the node with
    /// `parent: None` and wires the parent only after `build()` returns, so an
    /// ancestor walk done during `build()` saw an empty chain and captured
    /// "enabled" for the widget's whole life.
    #[test]
    fn tracks_an_ancestor_disabled_before_mount() {
        let (_tree, _form, sig) = mount_form(Signal::new(false));
        assert!(
            !sig.get(),
            "a child of a disabled ancestor must report effectively-disabled"
        );
    }

    /// The live case: the ancestor's bound signal flips after mount. The child
    /// must follow, in both directions, with no rebuild.
    #[test]
    fn follows_an_ancestor_flipping_after_mount() {
        let enabled = Signal::new(true);
        let (mut tree, _form, sig) = mount_form(enabled.clone());
        assert!(sig.get(), "starts enabled");

        enabled.set(false);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert!(!sig.get(), "child follows the ancestor going disabled");

        enabled.set(true);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        assert!(sig.get(), "and follows it coming back");
    }

    /// A widget's own `enabled_state` still works on its own.
    #[test]
    fn honours_the_widgets_own_state() {
        let out: SignalSlot = Rc::new(RefCell::new(None));
        let mut tree = WidgetTree::new();
        let probe = tree.add(EnabledProbe { out: out.clone() });
        tree.enabled_when(probe, false);
        tree.layout(SizeProposal::exact(100.0, 100.0));
        let sig = out.borrow().clone().unwrap();
        assert!(!sig.get(), "own enabled_state alone disables");
    }

    /// The signal must agree with the paint-time bool the render walker
    /// computes. If they disagreed, role-driven chrome (which dims from
    /// `PaintContext::effective_enabled`) and signal-driven chrome (which dims
    /// from this signal) would grey out at different moments.
    #[test]
    fn agrees_with_the_paint_time_effective_enabled() {
        let enabled = Signal::new(true);
        let (mut tree, form, sig) = mount_form(enabled.clone());
        let probe = tree.children(form)[0];

        for value in [false, true, false] {
            enabled.set(value);
            tree.layout(SizeProposal::exact(100.0, 100.0));
            assert_eq!(
                sig.get(),
                tree.is_enabled(probe),
                "signal and the arena's live is_enabled must agree (enabled={value})"
            );
        }
    }

    /// Install-or-reuse: asking twice hands back the same signal.
    #[test]
    fn is_install_or_reuse() {
        let out: SignalSlot = Rc::new(RefCell::new(None));
        let mut tree = WidgetTree::new();
        let id = tree.add(EnabledProbe { out });
        let a = tree.effective_enabled_signal(id);
        let b = tree.effective_enabled_signal(id);
        assert!(
            Signal::same(&a, &b),
            "must hand back the same signal handle"
        );
    }
}

#[cfg(test)]
mod density_tests {
    use super::*;
    use teksilo_tokens::{DensityPolicy, TargetDensity};

    /// A fresh tree is Compact — today's behaviour — and reports it.
    #[test]
    fn a_fresh_tree_is_compact() {
        let tree = WidgetTree::new();
        assert_eq!(tree.input_density(), TargetDensity::Compact);
        assert_eq!(tree.theme().input, teksilo_tokens::InputTokens::default());
        assert!(tree.touch_enabled());
        assert_eq!(
            tree.density_policy(),
            DensityPolicy::Fixed(TargetDensity::Compact)
        );
    }

    /// A density switch changes what the tree reports **and** dirties it at the
    /// rebuild level — a target size is baked in `build()`, so layout+paint
    /// alone cannot re-bake it.
    #[test]
    fn switching_density_reports_and_dirties_at_rebuild_level() {
        let mut tree = WidgetTree::new();
        let root = tree.add(crate::test_widgets::FillWidget::new());
        tree.layout(SizeProposal::exact(400.0, 300.0));
        assert!(
            tree.arena.collect_needs_rebuild().is_empty(),
            "a laid-out tree starts clean"
        );

        tree.set_input_density(TargetDensity::Touch);

        assert_eq!(tree.input_density(), TargetDensity::Touch);
        assert_eq!(tree.theme().input.target_size, 44.0);
        assert_eq!(tree.theme().input.grab_size, 16.0);
        assert!(
            tree.arena.collect_needs_rebuild().contains(&root),
            "the root must be marked for rebuild, not merely relayout"
        );
    }

    /// Re-setting the same density must not throw away every widget id in the
    /// tree for nothing.
    #[test]
    fn re_setting_the_same_density_is_a_no_op() {
        let mut tree = WidgetTree::new();
        let _root = tree.add(crate::test_widgets::FillWidget::new());
        tree.layout(SizeProposal::exact(400.0, 300.0));

        tree.set_input_density(TargetDensity::Compact);

        assert!(tree.arena.collect_needs_rebuild().is_empty());
    }

    /// The theme signal follows a density switch, so a `theme_signal`-bound
    /// widget re-resolves without its own wiring.
    #[test]
    fn the_theme_signal_follows_a_density_switch() {
        let mut tree = WidgetTree::new();
        tree.set_input_density(TargetDensity::Comfortable);
        assert_eq!(
            tree.theme_signal().get().input.density,
            TargetDensity::Comfortable
        );
        assert_eq!(tree.theme_signal().get().input.target_size, 32.0);
    }

    /// The kill switch is state on the theme, reachable both ways, and does
    /// not rebuild — it changes which events are accepted, not a dimension.
    #[test]
    fn the_touch_kill_switch_round_trips_without_a_rebuild() {
        let mut tree = WidgetTree::new();
        let _root = tree.add(crate::test_widgets::FillWidget::new());
        tree.layout(SizeProposal::exact(400.0, 300.0));

        tree.set_touch_enabled(false);

        assert!(!tree.touch_enabled());
        assert!(!tree.theme().input.touch_enabled);
        assert!(!tree.theme_signal().get().input.touch_enabled);
        assert!(tree.arena.collect_needs_rebuild().is_empty());

        tree.set_touch_enabled(true);
        assert!(tree.touch_enabled());
    }

    /// The policy is stored verbatim and does not itself move the density.
    #[test]
    fn setting_a_policy_does_not_switch_the_density() {
        let mut tree = WidgetTree::new();
        let policy = DensityPolicy::FollowLastPointer {
            coarse: TargetDensity::Touch,
            fine: TargetDensity::Compact,
            hysteresis: std::time::Duration::from_secs(1),
        };
        tree.set_density_policy(policy);

        assert_eq!(tree.density_policy(), policy);
        assert_eq!(tree.input_density(), TargetDensity::Compact);
    }
}

#[cfg(test)]
mod app_callback_intent_tests {
    use super::*;
    use crate::{Action, BuildContext, Intent, LayoutContext, LayoutResponse, Widget};
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use teksilo_canvas::{Size, SizeProposal};

    #[derive(Debug)]
    struct QuitActions {
        callback_returned: Rc<Cell<bool>>,
        calls: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Widget for QuitActions {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let returned = self.callback_returned.clone();
            let calls = self.calls.clone();
            ctx.register_action_global(Action::new("test.quit").on_invoke(move |_, ctx| {
                assert!(
                    returned.get(),
                    "dispatch must wait until the callback returns"
                );
                calls.borrow_mut().push("quit");
                ctx.send_intent(Intent::new("test.confirm"));
            }));
            let calls = self.calls.clone();
            ctx.register_action_global(Action::new("test.confirm").on_invoke(move |_, _| {
                calls.borrow_mut().push("confirm");
            }));
            vec![]
        }

        fn layout_response(&self, _: SizeProposal, _: &LayoutContext) -> LayoutResponse {
            Size::new(0.0, 0.0).into()
        }
    }

    #[test]
    fn app_callback_dispatches_quit_and_followup_without_an_input_event() {
        let mut tree = WidgetTree::new();
        let returned = Rc::new(Cell::new(false));
        let calls = Rc::new(RefCell::new(Vec::new()));
        tree.add(QuitActions {
            callback_returned: returned.clone(),
            calls: calls.clone(),
        });
        let mut ops = crate::window::NoopWindowOps;
        // This is the entry point WindowManager uses to evaluate a close guard.
        tree.run_with_event_context(&mut ops, |ctx| {
            ctx.send_intent(Intent::new("test.quit"));
            assert!(calls.borrow().is_empty());
            returned.set(true);
        });
        assert_eq!(&*calls.borrow(), &["quit", "confirm"]);
        assert!(tree.pending_intents.is_empty());
        tree.run_with_event_context(&mut ops, |_| {});
        assert_eq!(
            &*calls.borrow(),
            &["quit", "confirm"],
            "dispatch exactly once"
        );
    }

    /// Answers `test.copy` by recording `name`; with `field`, also builds a
    /// focusable child answering it as "field", and reports the child's id.
    #[derive(Debug)]
    struct Copier {
        name: &'static str,
        calls: Rc<RefCell<Vec<&'static str>>>,
        field: Option<Rc<Cell<Option<WidgetId>>>>,
    }

    impl Widget for Copier {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            let (name, calls) = (self.name, self.calls.clone());
            ctx.register_action(Action::new("test.copy").on_invoke(move |_, _| {
                calls.borrow_mut().push(name);
            }));
            ctx.apply_self_handlers(
                crate::widget_builder::HandlerSet::new().focusable(self.field.is_none()),
            );
            let Some(field) = &self.field else {
                return vec![];
            };
            let id = ctx.add(Copier {
                name: "field",
                calls: self.calls.clone(),
                field: None,
            });
            field.set(Some(id));
            vec![id]
        }

        fn layout_response(&self, _: SizeProposal, _: &LayoutContext) -> LayoutResponse {
            Size::new(0.0, 0.0).into()
        }
    }

    /// A window's tree as `teksilo-app` builds it with a post-root hook: the
    /// app's root (answering `test.copy`, holding a focusable field that
    /// answers it too) inside a wrapper. Returns the tree, the app's root
    /// and the field.
    fn wrapped(calls: &Rc<RefCell<Vec<&'static str>>>) -> (WidgetTree, WidgetId, WidgetId) {
        let mut tree = WidgetTree::new();
        let field = Rc::new(Cell::new(None));
        let content = tree.add(Copier {
            name: "root",
            calls: calls.clone(),
            field: Some(field.clone()),
        });
        tree.add(crate::test_widgets::StackWidget::new().child(content));
        tree.layout(SizeProposal::exact(400.0, 300.0));
        assert_ne!(
            tree.roots().first(),
            Some(&content),
            "the wrapper is the first root"
        );
        (tree, content, field.get().expect("the field was built"))
    }

    fn send_copy(ctx: &mut crate::widget::EventContext) {
        ctx.send_intent(Intent::new("test.copy"));
    }

    #[test]
    fn an_app_callback_reaches_an_action_on_the_app_root_under_a_wrapper() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let (mut tree, content, _) = wrapped(&calls);
        let mut ops = crate::window::NoopWindowOps;

        // Without the content root, the walk starts at the wrapper and
        // misses the action below it: the bug this pins.
        tree.run_with_event_context(&mut ops, send_copy);
        assert!(calls.borrow().is_empty());

        tree.set_content_root(content);
        assert_eq!(tree.intent_anchor(), Some(content));
        tree.run_with_event_context(&mut ops, send_copy);
        assert_eq!(&*calls.borrow(), &["root"]);
    }

    fn send_copy_from_focus(ctx: &mut crate::widget::EventContext) {
        ctx.send_intent_from_focus(Intent::new("test.copy"));
    }

    #[test]
    fn a_command_from_focus_reaches_the_focused_widget_first() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let (mut tree, content, field) = wrapped(&calls);
        tree.set_content_root(content);
        let mut ops = crate::window::NoopWindowOps;

        // Nothing focused: it starts at the app's root.
        tree.run_with_event_context(&mut ops, send_copy_from_focus);
        assert_eq!(&*calls.borrow(), &["root"]);

        // The focused field answers before the root does.
        tree.focus(field);
        tree.run_with_event_context(&mut ops, send_copy_from_focus);
        assert_eq!(&*calls.borrow(), &["root", "field"]);

        // An app callback still starts at the root, whatever has focus.
        tree.run_with_event_context(&mut ops, send_copy);
        assert_eq!(&*calls.borrow(), &["root", "field", "root"]);
    }

    #[test]
    fn callback_on_empty_tree_does_not_leave_an_unanchored_intent() {
        let mut tree = WidgetTree::new();
        tree.run_with_event_context(&mut crate::window::NoopWindowOps, |ctx| {
            ctx.send_intent(Intent::new("test.quit"));
        });
        assert!(tree.pending_intents.is_empty());
    }
}
