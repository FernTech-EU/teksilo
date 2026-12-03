// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The framework press, as a control consumes it.
//!
//! A control's press visual used to be its own bookkeeping: `PointerDown` sets
//! a flag, `PointerUp` and `PointerLeave` clear it. That is correct for a
//! mouse and wrong for a finger in four ways the widget cannot see from inside
//! a handler — a press that slides off its target, a press that slides back
//! on, a press a pan claimant takes away without a release, and a press that
//! must not light up at all until the pan has been ruled out. The router keeps
//! the state instead; `docs/touch-and-pen.md` §7 has the reasoning and the
//! census of what still actuates on press.
//!
//! Three shapes of consumer, and the module serves all three:
//!
//! * a control whose visual **is** the framework press binds
//!   [`bind_pressed`] (or reads `ctx.pressed_signal()` directly) and deletes
//!   its own handler;
//! * a control whose visual is one value of a small enum — because the same
//!   signal also carries hover and focus — binds [`bind_press_state`], which
//!   moves only the pressed cell and asks the caller where the control rests
//!   when the press ends;
//! * a control that keeps its own state machine — because a keyboard
//!   activation drives the same visual, or because a theme captured the signal
//!   — consults `press_shows_now` and `press_survives` from inside the
//!   handlers it already has.

use teksilo_canvas::{Rect, SizeProposal};
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::widget::{EventContext, LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_id::WidgetId;

/// Internal interaction state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractionState {
    Idle,
    Hovered,
    Pressed,
    Focused,
    Disabled,
}

impl InteractionState {
    /// The framework-wide [`WidgetState`](teksilo_core::styles::WidgetState)
    /// this state corresponds to (same five states).
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn widget_state(self) -> teksilo_core::styles::WidgetState {
        use teksilo_core::styles::WidgetState;
        match self {
            Self::Idle => WidgetState::Idle,
            Self::Hovered => WidgetState::Hovered,
            Self::Pressed => WidgetState::Pressed,
            Self::Focused => WidgetState::Focused,
            Self::Disabled => WidgetState::Disabled,
        }
    }
}

/// A layout-transparent wrapper that lifts its child's **hit** area to the
/// density's target size at every density, for direct pointers only.
///
/// The residue the other three mechanisms cannot serve: a control that is
/// under 24 dp, is composed out of primitives rather than being its own
/// `Widget` (so it has no `hit_outset` of its own to implement), and sits
/// inside something that takes presses (so the miss-only slop pass, which only
/// re-attributes to a candidate strictly closer than the bubble owner, can
/// never reach it). The text field's 16 dp clear affordance is the case this
/// was written for.
///
/// Distinct from [`TouchTarget`](crate::primitives::TouchTarget), which is the
/// wrapper that *moves* things: it reserves layout space and is deliberately
/// the identity below `TargetDensity::Touch`. This one never moves anything
/// and is live at every density, because `min_target_conformance` is 24 dp at
/// every density and is never scaled. The two are candidates for merging into
/// one wrapper with two modes; they are separate here because `TouchTarget` is
/// not this package's file.
// Used by teksilo-widgets.
#[doc(hidden)]
pub struct HitTarget {
    child: Option<WidgetId>,
    size: Option<teksilo_canvas::Size>,
    active: teksilo_core::signal::Prop<bool>,
    bounds: std::cell::Cell<teksilo_canvas::Size>,
}

impl HitTarget {
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn new() -> Self {
        Self {
            child: None,
            size: None,
            active: teksilo_core::signal::Prop::Static(true),
            bounds: std::cell::Cell::new(teksilo_canvas::Size::ZERO),
        }
    }

    /// Pin the slot's own size instead of forwarding the child's.
    ///
    /// For the shape this exists to serve: the slot has to keep reserving its
    /// room while the affordance inside it is hidden, so the row does not jump
    /// when the affordance appears. Without it a dormant child would collapse
    /// the wrapper to nothing — and, being the wrapper the ring resolves to,
    /// it would take the outset with it.
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn fixed(mut self, width: f32, height: f32) -> Self {
        self.size = Some(teksilo_canvas::Size::new(width, height));
        self
    }

    /// Whether the wrapper currently claims its widened target.
    ///
    /// `false` withdraws the outset entirely, because a widened node that then
    /// refuses the press is a hole punched in whatever is behind it — the same
    /// rule the splitter handle and the twist arrow apply. Reactive, so a
    /// clear affordance that comes and goes with the field's contents does not
    /// need a rebuild.
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn active(mut self, active: impl Into<teksilo_core::signal::Prop<bool>>) -> Self {
        self.active = active.into();
        self
    }

    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn child_id(mut self, id: WidgetId) -> Self {
        self.child = Some(id);
        self
    }
}

impl std::fmt::Debug for HitTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HitTarget").finish()
    }
}

impl Widget for HitTarget {
    fn build(&mut self, _ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.child.into_iter().collect()
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        if let Some(size) = self.size {
            return size.into();
        }
        // Fully transparent: the child's whole response, not just its size, so
        // a shrinkable or flexible child stays so through the wrapper.
        self.child
            .and_then(|id| ctx.child_layout_response(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0).into())
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        self.bounds.set(bounds.size());
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        self.child.into_iter().collect()
    }

    fn hit_outset(
        &self,
        kind: teksilo_tokens::PointerKind,
        tokens: &teksilo_tokens::InputTokens,
    ) -> teksilo_canvas::EdgeInsets {
        if !self.active.get() {
            return teksilo_canvas::EdgeInsets::ZERO;
        }
        target_outset(self.bounds.get(), kind, tokens)
    }
}

/// The per-edge hit outset that lifts a control painted at `visual` up to the
/// density's target size, for the pointer that is asking.
///
/// The controls sweep's answer to a control that is genuinely smaller than 24
/// dp and cannot grow: a 12 dp twist arrow inside a tree row, a 16 dp clear
/// button inside a text field. The **density rule** forbids routing such a
/// dimension through [`dp`](teksilo_core::styles::density::dp) at layout time
/// — that would raise its paint at Compact and break the programme's
/// Compact-is-unchanged invariant — so the shortfall is made up between the
/// pointer and the arena instead, which is what [`Widget::hit_outset`] is for
/// (`docs/density-and-targets.md`).
///
/// Zero for a precise pointer, always: a mouse hot-spot is exact and a widened
/// node would steal clicks from whatever it overlaps. Zero on an axis that is
/// already at or above the target, so a control that only falls short on one
/// axis grows only on that one.
///
/// Two outset controls close enough for their rings to overlap both claim the
/// space between them; the arena resolves that by distance to the uninflated
/// rect, so the boundary lands halfway, which is the answer a user aiming
/// between them expects.
///
/// [`Widget::hit_outset`]: teksilo_core::widget::Widget::hit_outset
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn target_outset(
    visual: teksilo_canvas::Size,
    kind: teksilo_tokens::PointerKind,
    tokens: &teksilo_tokens::InputTokens,
) -> teksilo_canvas::EdgeInsets {
    use teksilo_core::styles::density::dp;
    use teksilo_tokens::TargetRole;

    if !kind.is_direct() {
        return teksilo_canvas::EdgeInsets::ZERO;
    }
    outset_to(visual, |extent| dp(extent, TargetRole::Target, tokens))
}

/// Half the shortfall between each of `visual`'s extents and the floor `to`
/// puts under it, per edge, never negative.
///
/// Split out from [`target_outset`] so the shortfall arithmetic is stated once
/// and a widget that needs a different floor reuses it rather than re-deriving
/// it. A
/// non-positive or non-finite extent grows by nothing: there is no meaningful
/// centre to grow around.
fn outset_to(
    visual: teksilo_canvas::Size,
    floor: impl Fn(f32) -> f32,
) -> teksilo_canvas::EdgeInsets {
    let grow = |extent: f32| {
        if extent > 0.0 && extent.is_finite() {
            ((floor(extent) - extent) * 0.5).max(0.0)
        } else {
            0.0
        }
    };
    teksilo_canvas::EdgeInsets::symmetric(grow(visual.width), grow(visual.height))
}

/// Whether the primary release being dispatched still completes the press it
/// began — the question every **release-time commitment** in a data view's row
/// body has to ask before committing.
///
/// A row body commits two things on release: the deferred collapse of a
/// multi-selection (`data_views::deferred_select::on_up`), and — in `TreeView` — the
/// expansion toggle of a branch row. Both are correct for a click and wrong for
/// a finger that was scrolling, so both are gated on this.
///
/// It answers `false` in the two ways a row loses the press without a cancel it
/// can see:
///
/// * **a peer claimed the contact.** The scrollable above the row won the
///   arbitration with its `PanClaim` and the press is now a scroll. The row
///   cannot rely on being told: it is enrolled as a sequence member only when
///   it carries a drag (`reorderable` / `exportable`), and even then the
///   loser's `CancelReason::PeerClaimed` is *member*-level — deliberately
///   leaving the pointer alive so its winner can finish — so the `PointerUp`
///   still arrives here either way. `WidgetTree::update_press` ends the press
///   record on that claim, which is the fact this reads.
/// * **the pointer left the press's tap boundary.** The same predicate that
///   fails the tap and fires `cancel_taps`, so a release-time commit is
///   abandoned exactly when the activation is.
///
/// It stays `true` through a press-feedback delay — a finger that lands and
/// lifts before the delay elapses has still clicked — because the delay
/// withholds the *visual*, not the press.
///
/// The older reasoning at these sites, that "an active drag consumes
/// `PointerUp`", covers only a **drag**: a won pan claim is not an
/// `active_drag`, so the release is not routed to `handle_drag_drop` and does
/// reach the row.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn release_completes_the_press(ctx: &EventContext) -> bool {
    ctx.press_is_inside()
}

/// Mirror the framework press onto a control's own pressed signal.
///
/// Keeps the control's existing `Signal<bool>` identity — a Tier-3 style that
/// captured it, or a test observing it, goes on working — while the value
/// behind it becomes the router's. Call once from `build()`; the observer is
/// owned by the build scope and goes away with it.
///
/// The mirror is seeded from the current state rather than from `false`, so a
/// rebuild that happens *during* a press (a signal the press itself wrote)
/// does not blink the visual off.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn bind_pressed(ctx: &mut BuildContext, mirror: Signal<bool>) {
    let pressed = ctx.pressed_signal();
    mirror.set(pressed.get());
    ctx.effect(&pressed, move |p| mirror.set(*p));
}

/// Drive an enum-valued interaction signal's *pressed* cell from the framework
/// press.
///
/// The general form of [`bind_pressed`], for a control whose visual state is
/// one value of a small enum rather than a bare bool: the ToolBox header's
/// `HeaderInteraction`, a calendar zoom cell's two bools, a `RadioTile`'s
/// `InteractionState`. Each of those already had a `Pressed` value its *theme*
/// painted and no pointer ever reached — the value was written by the keyboard
/// path alone, or by nothing at all — so the recipe's pressed chrome was
/// unreachable for a mouse as well as for a finger.
///
/// `resting` is consulted only when the press ends: it answers "where does
/// this control sit now", which the signal itself cannot, because while it
/// holds `pressed` the hover truth has nowhere to live. The `pressed` guard on
/// that branch is what keeps a release from overwriting a state the control's
/// own `on_tap` has already chosen.
///
/// Seeded from the live press rather than from the resting value, so a rebuild
/// that lands *during* a press does not blink the visual off.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn bind_press_state<T>(
    ctx: &mut BuildContext,
    state: Signal<T>,
    pressed_value: T,
    resting: impl Fn() -> T + 'static,
) where
    T: Clone + PartialEq + 'static,
{
    let pressed = ctx.pressed_signal();
    if pressed.get() {
        state.set(pressed_value.clone());
    }
    ctx.effect(&pressed, move |showing| {
        if *showing {
            state.set(pressed_value.clone());
        } else if state.get() == pressed_value {
            state.set(resting());
        }
    });
}

/// Whether a press visual may light up on the sample being handled.
///
/// `false` only while the framework is withholding the visual — a direct
/// pointer pressed inside a pan claimant, whose press-feedback delay has not
/// elapsed. A control that lights its own visual from `PointerDown` guards it
/// with this so a finger resting on a list row does not flash the row before
/// the pan is ruled out; the framework's own
/// [`pressed_signal`](teksilo_core::BuildContext::pressed_signal) turns it on when the delay
/// expires.
///
/// Always `true` for a mouse: an indirect pointer opens no pan session, so
/// there is no ambiguity to wait out and the visual appears at once, exactly as
/// it did before the touch programme.
pub(crate) fn press_shows_now(ctx: &EventContext) -> bool {
    !ctx.press_pending()
}

/// Whether the press being handled has stayed on its target.
///
/// The question a control asks on a move or a release when it has to decide
/// whether the press it is holding is still live: `false` once the pointer has
/// left the press's tap boundary — a radius for a precise pointer, the node's
/// own bounds for a finger, the same predicate that fails the tap. WCAG 2.2
/// SC 2.5.2's abort gesture, and reversible: sliding back on makes it `true`
/// again.
pub(crate) fn press_survives(ctx: &EventContext) -> bool {
    ctx.press_is_inside()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use teksilo_canvas::{Point, SizeProposal};
    use teksilo_core::event::{EventResponse, PointerButton, WidgetEvent};
    use teksilo_core::pointer::touch_action::PanClaim;
    use teksilo_core::pointer::{
        BackendDeviceKey, EventTime, PointerId, PointerIdAllocator, PointerInfo, PointerPhase,
        PointerSample,
    };
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_core::widget_tree::WidgetTree;

    use super::*;
    use crate::primitives::{FixedSize, RectWidget, VStack};

    fn finger() -> PointerId {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        PointerIdAllocator::global().begin(
            BackendDeviceKey::new(0x010E),
            NEXT.fetch_add(1, Ordering::Relaxed),
        )
    }

    fn touch(id: PointerId, phase: PointerPhase, at: Point, ms: u64) -> PointerSample {
        PointerSample {
            pointer: PointerInfo::touch(id, EventTime::from_millis(ms)),
            phase,
            position: at,
            button: None,
            modifiers: teksilo_core::event::Modifiers::NONE,
            coalesced: Vec::new(),
        }
    }

    /// A row inside a scrollable, reporting the two predicates from its own
    /// pointer handler. Returns `(what the row saw, the tree)`.
    fn row_in_a_list() -> (Rc<RefCell<Vec<(bool, bool)>>>, WidgetTree, Point) {
        let seen: Rc<RefCell<Vec<(bool, bool)>>> = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let row = tree.add(
            FixedSize::new()
                .width(200.0)
                .height(48.0)
                .child(RectWidget::new())
                .on_tap(|_e, _c| {})
                .on_pointer_event(move |event, ctx| {
                    if !matches!(event, WidgetEvent::PointerMove { .. }) {
                        log.borrow_mut()
                            .push((press_shows_now(ctx), press_survives(ctx)));
                    }
                    EventResponse::Ignored
                }),
        );
        let list = tree.add(
            VStack::new()
                .child(row)
                .pan_claim(PanClaim::vertical())
                .on_scroll(|_e, _c| EventResponse::Handled),
        );
        tree.layout(SizeProposal::exact(200.0, 400.0));
        let _ = list;
        let at = tree.bounds(row).center();
        (seen, tree, at)
    }

    /// Inside a claimant, a finger's press is real but its visual is withheld:
    /// `press_survives` is already true while `press_shows_now` is not.
    #[test]
    fn a_finger_inside_a_claimant_is_pressed_before_it_may_show() {
        let (seen, mut tree, at) = row_in_a_list();
        let id = finger();
        tree.dispatch_pointer(touch(id, PointerPhase::Down, at, 0));
        assert_eq!(
            seen.borrow().as_slice(),
            &[(false, true)],
            "held, but not yet allowed to light up",
        );
    }

    /// A mouse pressing the very same row waits for nothing — an indirect
    /// pointer opens no pan session, so the delay never reaches it.
    #[test]
    fn a_mouse_inside_the_same_claimant_may_show_at_once() {
        let (seen, mut tree, at) = row_in_a_list();
        tree.dispatch_event(WidgetEvent::pointer_down(
            at,
            PointerButton::Primary,
            teksilo_core::event::Modifiers::NONE,
        ));
        assert_eq!(seen.borrow().as_slice(), &[(true, true)]);
    }

    /// A release that landed off the row reports `press_survives` false, so a
    /// control keeping its own machine knows not to complete the activation.
    #[test]
    fn a_release_off_the_row_does_not_survive() {
        let (seen, mut tree, at) = row_in_a_list();
        let id = finger();
        let away = Point::new(at.x, at.y + 900.0);
        tree.dispatch_pointer(touch(id, PointerPhase::Down, at, 0));
        tree.dispatch_pointer(touch(id, PointerPhase::Move, away, 20));
        tree.dispatch_pointer(touch(id, PointerPhase::Up, away, 40));
        assert_eq!(
            seen.borrow().last().copied(),
            Some((true, false)),
            "the delay has long elapsed, but the press is no longer on its target",
        );
    }
}
