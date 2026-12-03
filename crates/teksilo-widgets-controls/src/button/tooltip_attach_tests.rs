// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Tooltips attached to specific controls (`Button`, `Toggle`,
//! `SegmentedControl`): where the tip's text lands, how focus and the pointer
//! show it, and where it opens.

#![cfg(test)]

use crate::button::Button;
use crate::primitives::VStack;
use crate::tooltip::TooltipWidget;
use crate::tooltip::attach::*;
use crate::tooltip::registry::{_reset_tooltip_registry, TooltipContent, install_tooltip_registry};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use teksilo_canvas::{MockTextBackend, SizeProposal};
use teksilo_core::overlay::TooltipPlacement;
use teksilo_core::signal::Signal;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;

fn tree_with_backend() -> WidgetTree {
    WidgetTree::new().with_text_backend(Rc::new(RefCell::new(MockTextBackend::new())))
}

/// **A plain tooltip's text must reach the control it describes.**
///
/// Plain tooltips are deliberately not shown on focus (see `docs/tooltips.md`,
/// "Keyboard / a11y promotion"), and the whole of what makes that acceptable is
/// the other half of the bargain: the text is copied onto the anchoring control
/// as its accessible description, which is the W3C pattern for a supplementary
/// hint. Landing anywhere else leaves the tier reaching a pointer and nothing
/// else.
///
/// Asserted on the node an assistive technology actually lands on -- the one
/// carrying the control's own role -- not merely "somewhere in the subtree",
/// because a description on an unnamed box beside the control is a description
/// nobody hears. Composing controls keep their role and focus on an outer node
/// while anchoring the tooltip on an inner body root, which is exactly the
/// arrangement this has to survive.
#[test]
fn a_plain_tooltips_text_lands_on_the_control_it_describes() {
    fn described(
        update: &teksilo_core::accesskit::TreeUpdate,
        id: teksilo_core::WidgetId,
    ) -> Option<String> {
        let nid = teksilo_core::accessibility::widget_id_to_node_id(id);
        update
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == nid)
            .and_then(|(_, n)| n.description().map(str::to_owned))
    }

    // Button: role and focus on the outer node, tooltip on the style body root.
    let mut tree = tree_with_backend();
    let button = tree.add(Button::new(lit!("Export")).tooltip(lit!("Save a copy")));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let update = tree.sync_accessibility();
    assert_eq!(
        described(&update, button).as_deref(),
        Some("Save a copy"),
        "a Button's hint must be on the Button, not on the box inside it"
    );

    // Toggle: same shape, with the tooltip on the switch+label HStack.
    let mut tree = tree_with_backend();
    let toggle = tree.add(
        crate::toggle::Toggle::new(teksilo_core::signal::Signal::new(true))
            .label(lit!("Comments"))
            .tooltip(lit!("Where a note is attached")),
    );
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let update = tree.sync_accessibility();
    assert_eq!(
        described(&update, toggle).as_deref(),
        Some("Where a note is attached"),
        "a Toggle's hint must be on the Toggle"
    );

    // And on exactly one node. A description repeated down a nest is announced
    // twice, which is worse than announcing it once in the wrong place.
    let carriers = update
        .nodes
        .iter()
        .filter(|(_, n)| n.description() == Some("Where a note is attached"))
        .count();
    assert_eq!(carriers, 1, "exactly one node may carry the hint");
}

/// A composite tooltip with no label of its own gives its anchor no
/// description while hidden: the generic "Tooltip" was read on every row
/// of Skribisto's binder, in French as "Infobulle".
#[test]
fn a_hidden_composite_tooltip_gives_its_anchor_no_generic_description() {
    fn described(
        update: &teksilo_core::accesskit::TreeUpdate,
        id: teksilo_core::WidgetId,
    ) -> Option<String> {
        let nid = teksilo_core::accessibility::widget_id_to_node_id(id);
        update
            .nodes
            .iter()
            .find(|(node_id, _)| *node_id == nid)
            .and_then(|(_, n)| n.description().map(str::to_owned))
    }

    let mut tree = tree_with_backend();
    let button = tree.add(
        Button::new(lit!("Chapter 3"))
            .composite_tooltip(crate::primitives::TextWidget::new(lit!("Synopsis"))),
    );
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let update = tree.sync_accessibility();
    assert_eq!(described(&update, button), None, "no generic description");
    assert!(
        !update
            .nodes
            .iter()
            .any(|(_, n)| n.description() == Some("Tooltip")),
        "no node is described as a tooltip"
    );
}

/// **A tooltip nobody has hovered is never built.**
///
/// Not built-and-parked — not built. This is the whole reason the three
/// attach tiers go through `add_*deferred_on_demand`: a tooltip is the most
/// widely attached thing in the framework, so on a data view's row delegate
/// the eager form charged every row for a body no one had asked to see, on
/// every rebuild — and charged again to tear them all down. Measured on
/// Skribisto's Overview before this: 29 rows carried 1,305 tooltip widgets
/// inside a 22,737-node subtree, and one arrow-key press spent 5.3 s
/// destroying it against 0.06 s rebuilding it.
#[test]
fn an_unhovered_tooltip_body_is_never_built() {
    /// Counts its own builds, so the test can tell "not shown" from
    /// "not built".
    #[derive(Debug)]
    struct Counted {
        builds: Signal<u32>,
    }

    impl teksilo_core::widget::Widget for Counted {
        fn build(&mut self, _ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
            self.builds.set(self.builds.get() + 1);
            Vec::new()
        }

        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &teksilo_core::widget::LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(40.0, 20.0).into()
        }
    }

    /// An anchor that attaches a composite tooltip carrying `Counted`.
    #[derive(Debug)]
    struct Anchor {
        builds: Signal<u32>,
        anchor_builds: Signal<u32>,
        root: Option<WidgetId>,
    }

    impl teksilo_core::widget::Widget for Anchor {
        fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
            self.anchor_builds.set(self.anchor_builds.get() + 1);
            let root = ctx.add(Button::new(lit!("row")));
            self.root = Some(root);
            attach_composite_tooltip(
                ctx,
                root,
                Counted {
                    builds: self.builds.clone(),
                },
                Duration::from_millis(10),
            );
            vec![root]
        }

        fn layout_response(
            &self,
            proposal: SizeProposal,
            ctx: &teksilo_core::widget::LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            self.root
                .and_then(|id| ctx.child_size(id, proposal))
                .unwrap_or(teksilo_canvas::Size::new(0.0, 0.0))
                .into()
        }
    }

    let builds = Signal::new(0);
    let anchor_builds = Signal::new(0);
    let mut tree = WidgetTree::new();
    let id = tree.add(Anchor {
        builds: builds.clone(),
        anchor_builds: anchor_builds.clone(),
        root: None,
    });
    tree.layout(SizeProposal::exact(300.0, 40.0));
    assert_eq!(builds.get(), 0, "a tooltip body was built without a dwell");

    // And rebuilding the anchor — what a row delegate does constantly —
    // still does not build it. This is the case the cost was in.
    for _ in 0..5 {
        tree.arena_mark_needs_rebuild_for_testing(id);
        tree.layout(SizeProposal::exact(300.0, 40.0));
    }
    assert!(
        anchor_builds.get() >= 5,
        "the anchor must really have rebuilt; got {}",
        anchor_builds.get()
    );
    assert_eq!(
        builds.get(),
        0,
        "the anchor rebuilt {} times and dragged its unhovered tooltip along",
        anchor_builds.get()
    );
}

/// **A build that attaches many tooltips claims none of them.**
///
/// The owner a tooltip records is the widget that was building, and one
/// build can attach a great many: a list body pane attaches one per visible
/// row, every one of them naming the pane. Granting that would put one
/// row's text on the pane and lose every other row's outright -- a fix that
/// destroys more than it repairs, on the widget where most tooltips in a
/// real application actually live.
///
/// So a contested claim is no claim, and each tooltip stays on its own
/// anchor, which is where it already was.
#[test]
fn tooltips_attached_to_many_children_in_one_build_stay_on_their_own_rows() {
    /// A pane shaped like a virtualized row host: several row widgets, a
    /// tooltip on each, all attached from this one build.
    #[derive(Debug)]
    struct RowPane {
        rows: Vec<WidgetId>,
    }

    impl teksilo_core::widget::Widget for RowPane {
        fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
            self.rows.clear();
            for label in ["Alpha", "Beta"] {
                let row = ctx.add(Button::new(lit!(String::from(label))));
                let tip = ctx.add(TooltipWidget::new(lit!(String::from("about ") + label)));
                ctx.attach_tooltip(row, tip, Duration::from_millis(10));
                self.rows.push(row);
            }
            self.rows.clone()
        }

        fn layout_response(
            &self,
            proposal: teksilo_canvas::SizeProposal,
            _ctx: &teksilo_core::widget::LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(200.0, 40.0).into()
        }

        fn accessibility(&self, builder: &mut teksilo_core::accessibility::AccessNodeBuilder) {
            // Role::Group, like ListBodyPane: emphatically not a
            // presentational container, so nothing else disqualifies it
            // from claiming. Only the contest does.
            builder.set_role(teksilo_core::accesskit::Role::Group);
        }
    }

    let mut tree = tree_with_backend();
    let pane = tree.add(RowPane { rows: Vec::new() });
    tree.layout(SizeProposal::exact(200.0, 40.0));
    let update = tree.sync_accessibility();

    let described: Vec<String> = update
        .nodes
        .iter()
        .filter_map(|(_, n)| n.description().map(str::to_owned))
        .collect();
    assert_eq!(
        described.len(),
        2,
        "both rows keep their own hint: {described:?}"
    );
    assert!(described.iter().any(|d| d == "about Alpha"));
    assert!(described.iter().any(|d| d == "about Beta"));

    // And emphatically not on the pane, which claimed both and got neither.
    let pane_node = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == teksilo_core::accessibility::widget_id_to_node_id(pane))
        .map(|(_, n)| n);
    assert_eq!(
        pane_node.and_then(|n| n.description()),
        None,
        "a pane that claimed one hint per row must be given none of them"
    );
}

/// **A control's own words about itself are not overwritten by a tooltip's.**
///
/// Both land in the one scalar AccessKit description field, and until the
/// owner rule existed they could not collide -- the explicit one went on
/// the control, the tooltip's went on the inner box. Now they aim at the
/// same node, so which wins has to be decided rather than discovered.
/// `MenuItem::trailing_hint` is the case that made this reachable.
///
/// The specific beats the supplementary, and the tooltip falls back to its
/// anchor -- exactly where it sat before any of this, so a control that
/// describes itself is no worse off than it was.
#[test]
fn a_widgets_own_description_is_not_overwritten_by_its_tooltips() {
    #[derive(Debug)]
    struct SelfDescribing {
        inner: Option<WidgetId>,
    }

    impl teksilo_core::widget::Widget for SelfDescribing {
        fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
            let body = ctx.add(Button::new(lit!("Save")));
            let tip = ctx.add(TooltipWidget::new(lit!("supplementary")));
            ctx.attach_tooltip(body, tip, Duration::from_millis(10));
            self.inner = Some(body);
            vec![body]
        }

        fn layout_response(
            &self,
            proposal: teksilo_canvas::SizeProposal,
            _ctx: &teksilo_core::widget::LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(120.0, 30.0).into()
        }

        fn accessibility(&self, builder: &mut teksilo_core::accessibility::AccessNodeBuilder) {
            builder.set_role(teksilo_core::accesskit::Role::Button);
            builder.set_name("Save");
            builder.set_description("Ctrl+S");
        }
    }

    let mut tree = tree_with_backend();
    let id = tree.add(SelfDescribing { inner: None });
    tree.layout(SizeProposal::exact(120.0, 30.0));
    let update = tree.sync_accessibility();

    let own = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == teksilo_core::accessibility::widget_id_to_node_id(id))
        .map(|(_, n)| n)
        .expect("the control emits a node");
    assert_eq!(
        own.description(),
        Some("Ctrl+S"),
        "the widget's own description must survive its tooltip"
    );
    assert_eq!(
        update
            .nodes
            .iter()
            .filter(|(_, n)| n.description() == Some("supplementary"))
            .count(),
        1,
        "and the tooltip's text is still emitted, on its anchor as before"
    );
}

/// **A shown tooltip does not eat Escape.**
///
/// It is dismissed by the press — WCAG 1.4.13 asks for exactly that — but
/// the keystroke carries on to the focused widget, which is the half that
/// was missing. A tooltip is up far more often than anyone realises: the
/// pointer rests wherever it last clicked, the tip dwells in behind it, and
/// the next Escape goes to the tip instead of to the rename / dialog /
/// menu the user meant to cancel. It works on the *second* press, so it
/// reads as "Escape does nothing" rather than as a tooltip bug.
#[test]
fn escape_dismisses_a_tooltip_and_still_reaches_the_focused_widget() {
    use std::cell::Cell;
    use std::rc::Rc;
    use teksilo_core::event::{EventResponse, Key, Modifiers, WidgetEvent};
    use teksilo_core::widget_builder::WidgetBuilder;

    let seen: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let counter = seen.clone();

    let mut tree = tree_with_backend();
    let btn = tree.add(
        Button::new(lit!("Save As"))
            .tooltip(lit!("Save the current file under a new name"))
            .on_key(move |ev, _ctx| {
                if let WidgetEvent::KeyDown {
                    key: Key::Escape, ..
                } = ev
                {
                    counter.set(counter.get() + 1);
                    return EventResponse::Handled;
                }
                EventResponse::Ignored
            }),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(btn);

    // Dwell until the tip is up — the ordinary state of a pointer that has
    // stopped moving.
    tree.pointer_move(tree.bounds(btn).center());
    tree.advance_time(Duration::from_millis(500) + Duration::from_millis(50));
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "the tooltip should be showing"
    );

    tree.press_key(Key::Escape, Modifiers::NONE);

    assert!(
        tree.active_overlays().is_empty(),
        "Escape must still dismiss the tooltip (WCAG 1.4.13)"
    );
    assert_eq!(
        seen.get(),
        1,
        "the focused widget never saw Escape — the tooltip swallowed it"
    );
}

#[test]
fn button_rich_tooltip_appears_after_hover_delay() {
    _reset_tooltip_registry();
    install_tooltip_registry(vec![TooltipContent::new(
        "save-as",
        lit!("Save the current file under a new name"),
    )]);

    let mut tree = tree_with_backend();
    let btn = tree.add(Button::new(lit!("Save As")).rich_tooltip("save-as"));
    tree.layout(SizeProposal::exact(400.0, 200.0));

    // No tooltip visible before hover.
    assert!(tree.active_overlays().is_empty());

    tree.pointer_move(tree.bounds(btn).center());
    assert!(
        tree.active_overlays().is_empty(),
        "tooltip should not appear instantly — waits for delay"
    );

    tree.advance_time(Duration::from_millis(500) + Duration::from_millis(50));

    assert_eq!(
        tree.active_overlays().len(),
        1,
        "rich tooltip should have appeared after the hover delay"
    );

    _reset_tooltip_registry();
}

#[test]
fn button_rich_tooltip_overrides_plain_tooltip() {
    _reset_tooltip_registry();
    install_tooltip_registry(vec![TooltipContent::new("help", lit!("Help body"))]);

    let mut tree = tree_with_backend();
    // Plain set first, then rich: rich should win (latest setter
    // clears the other field).
    let btn = tree.add(
        Button::new(lit!("Help"))
            .tooltip(lit!("stale plain text"))
            .rich_tooltip("help"),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.pointer_move(tree.bounds(btn).center());
    tree.advance_time(Duration::from_millis(500) + Duration::from_millis(50));

    assert_eq!(tree.active_overlays().len(), 1);
    // The stale plain text must NOT be reachable — the rich tooltip
    // supplanted it entirely.
    assert!(
        tree.find_by_label("stale plain text").is_none(),
        "plain tooltip text should have been cleared by .rich_tooltip(...)"
    );

    _reset_tooltip_registry();
}

#[test]
fn rich_tooltip_shows_on_keyboard_focus_once_focus_rests() {
    _reset_tooltip_registry();
    install_tooltip_registry(vec![TooltipContent::new(
        "focus-key",
        lit!("Focus-shown body"),
    )]);

    let mut tree = tree_with_backend();
    let btn = tree.add(Button::new(lit!("Focus me")).rich_tooltip("focus-key"));
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert!(tree.active_overlays().is_empty());

    // Keyboard focus, no hover. Focus arms the same delay the pointer
    // arms — a tip that appeared on arrival strobed across a Tab sweep.
    tree.focus(btn);
    assert!(
        tree.active_overlays().is_empty(),
        "focus arriving arms the delay; it does not show on arrival"
    );
    tree.advance_time(tree.theme().motion.tooltip_delay + Duration::from_millis(50));

    assert_eq!(
        tree.active_overlays().len(),
        1,
        "rich tooltip appears once keyboard focus has rested for the delay"
    );

    _reset_tooltip_registry();
}

#[test]
fn focus_promoted_tooltip_dismisses_when_focus_leaves_scope() {
    _reset_tooltip_registry();
    install_tooltip_registry(vec![TooltipContent::new("leave-key", lit!("Goes away"))]);

    let mut tree = tree_with_backend();
    let btn = tree.add(Button::new(lit!("Anchor")).rich_tooltip("leave-key"));
    let other = tree.add(Button::new(lit!("Elsewhere")));
    tree.layout(SizeProposal::exact(400.0, 200.0));

    tree.focus(btn);
    tree.advance_time(tree.theme().motion.tooltip_delay + Duration::from_millis(50));
    assert_eq!(tree.active_overlays().len(), 1);

    // Moving focus to an unrelated widget dismisses the
    // focus-promoted tooltip (prevents sticky accumulation as the
    // user Tabs through a form).
    tree.focus(other);
    assert!(
        tree.active_overlays().is_empty(),
        "focus-promoted sticky tooltip should dismiss when focus moves outside its scope"
    );

    _reset_tooltip_registry();
}

#[test]
fn button_plain_tooltip_appears_after_hover_delay() {
    let mut tree = tree_with_backend();
    let btn = tree.add(Button::new(lit!("Save")).tooltip(lit!("Save the document")));
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert!(tree.active_overlays().is_empty());
    tree.pointer_move(tree.bounds(btn).center());
    assert!(
        tree.active_overlays().is_empty(),
        "plain tooltip should not appear instantly — waits for delay"
    );
    // Plain tooltip uses theme `tooltip_delay` (500 ms default).
    tree.advance_time(Duration::from_millis(550));
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "plain tooltip should have appeared after the hover delay"
    );
}

#[test]
fn inline_content_tooltip_attaches_without_registry_key() {
    _reset_tooltip_registry();
    // No install_tooltip_registry — we rely on inline content.
    let mut tree = tree_with_backend();
    let content = TooltipContent::new("inline-only", lit!("Inline content"));
    let btn = tree.add(Button::new(lit!("Go")).rich_tooltip_content(content));
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.pointer_move(tree.bounds(btn).center());
    tree.advance_time(Duration::from_millis(500) + Duration::from_millis(50));

    assert_eq!(tree.active_overlays().len(), 1);

    _reset_tooltip_registry();
}

#[test]
fn self_anchored_focusable_tooltip_shows_exactly_one_overlay() {
    // A widget that anchors its own sticky tooltip to its *own* id
    // (the `TabHeader` / `ColorSwatch` shape) matches BOTH the direct and
    // reverse predicates, because `is_descendant_of` is reflexive. The
    // mutually-exclusive `if / else if` routing must promote it exactly
    // once — two independent filters would double-`show_overlay` and leak
    // an orphaned overlay.
    let mut tree = tree_with_backend();
    let anchor = tree.add(Button::new(lit!("Self")));
    let content = tree.add(TooltipWidget::new(lit!("Tip")));
    tree.attach_tooltip_with_sticky(
        anchor,
        content,
        Duration::from_millis(200),
        Some(Duration::from_secs(2)),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));

    tree.focus(anchor);
    tree.advance_time(Duration::from_millis(250));
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "self-anchored focus shows exactly one overlay (no reflexive dup)"
    );
}

#[test]
fn single_button_rich_tooltip_still_shows_on_focus() {
    // Regression guard for the composing-widget case: `Button` keeps focus
    // on its outer node but anchors the tooltip on an inner root (the sole
    // reverse match). It must still promote on focus after the fix.
    _reset_tooltip_registry();
    install_tooltip_registry(vec![TooltipContent::new("k", lit!("Body"))]);
    let mut tree = tree_with_backend();
    let btn = tree.add(Button::new(lit!("Focus me")).rich_tooltip("k"));
    tree.layout(SizeProposal::exact(400.0, 200.0));

    tree.focus(btn);
    tree.advance_time(tree.theme().motion.tooltip_delay + Duration::from_millis(50));
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "a single composing control still auto-shows its rich tooltip on focus"
    );
    _reset_tooltip_registry();
}

#[test]
fn segmented_control_focus_does_not_fan_out_segment_tooltips() {
    // A `SegmentedControl` is a single focus stop owning many segment
    // tooltips (the segments anchor to their own ids, and the control is
    // their focusable ancestor) — the same fan-out shape as a menu. The
    // `reverse.len() == 1` guard protects it for free.
    _reset_tooltip_registry();
    install_tooltip_registry(vec![
        TooltipContent::new("s0", lit!("Seg 0")),
        TooltipContent::new("s1", lit!("Seg 1")),
    ]);
    let mut tree = tree_with_backend();
    let selected = teksilo_core::signal::Signal::new(None);
    let sc = tree.add(
        crate::segmented_control::SegmentedControl::new(selected)
            .segment(crate::segmented_control::Segment::new(lit!("A")).rich_tooltip("s0"))
            .segment(crate::segmented_control::Segment::new(lit!("B")).rich_tooltip("s1")),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));

    tree.focus(sc);
    assert!(
        tree.active_overlays().is_empty(),
        "focusing a SegmentedControl must not fan out its segment tooltips"
    );
    // Ripen the delay too, so this proves the fan-out guard rather than
    // merely that focus no longer shows a tip on arrival.
    tree.advance_time(tree.theme().motion.tooltip_delay + Duration::from_millis(50));
    assert!(
        tree.active_overlays().is_empty(),
        "…and still none once the delay has elapsed"
    );
    _reset_tooltip_registry();
}

#[test]
fn side_placement_opens_to_the_trailing_side() {
    let mut tree = tree_with_backend();
    // Anchor nested at top-leading of a VStack so it stays small (sized to
    // content, not stretched) with room to its trailing side and below.
    let anchor = tree.add(Button::new(lit!("Anchor")));
    let content = tree.add(TooltipWidget::new(lit!("Tip")));
    tree.attach_tooltip_with_placement(
        anchor,
        content,
        Duration::from_millis(200),
        TooltipPlacement::Side,
    );
    let _root = tree.add(VStack::new().child(anchor));
    tree.layout(SizeProposal::exact(600.0, 400.0));
    tree.pointer_move(tree.bounds(anchor).center());
    tree.advance_time(Duration::from_millis(250));
    // Re-layout so the overlay positioner runs on the freshly-shown tooltip.
    tree.layout(SizeProposal::exact(600.0, 400.0));

    let a = tree.bounds(anchor);
    let t = tree
        .overlay_manager()
        .bounds_for_content(content)
        .expect("Side tooltip overlay shown");
    assert!(
        t.x >= a.x + a.width,
        "Side tooltip opens to the trailing side: t.x {} >= anchor right {}",
        t.x,
        a.x + a.width
    );
    assert!(
        t.y < a.y + a.height,
        "Side tooltip is aligned to the anchor top, not below it"
    );
}

#[test]
fn below_placement_opens_under_the_anchor() {
    let mut tree = tree_with_backend();
    let anchor = tree.add(Button::new(lit!("Anchor")));
    let content = tree.add(TooltipWidget::new(lit!("Tip")));
    // Default placement is Below.
    tree.attach_tooltip(anchor, content, Duration::from_millis(200));
    let _root = tree.add(VStack::new().child(anchor));
    tree.layout(SizeProposal::exact(600.0, 400.0));
    tree.pointer_move(tree.bounds(anchor).center());
    tree.advance_time(Duration::from_millis(250));
    tree.layout(SizeProposal::exact(600.0, 400.0));

    let a = tree.bounds(anchor);
    let t = tree
        .overlay_manager()
        .bounds_for_content(content)
        .expect("Below tooltip overlay shown");
    assert!(
        t.y >= a.y + a.height,
        "Below tooltip opens under the anchor: t.y {} >= anchor bottom {}",
        t.y,
        a.y + a.height
    );
}

#[test]
fn dwelling_tooltip_wake_deadline_is_due_at_its_wake() {
    // Regression for "the dwell indicator only updates when the mouse
    // moves": the 500 ms dwell wake deadline must be rounded off the LAST
    // RENDERED FRAME (`last_frame_time`), not off `Instant::now()`.
    //
    // The app's `request_redraw_due` only redraws a window whose
    // `next_timer_deadline() <= now`. A `now`-rounded deadline rolls to the
    // NEXT (future) step the instant its own wake fires, so `<= now` never
    // holds, the window is never redrawn, and the dwell freezes until an
    // unrelated input event nudges the loop. Rounding off `last_frame_time`
    // keeps the deadline `<= now` at its wake — one redraw per boundary.
    //
    // Here: show the tooltip, freeze `last_frame_time` at the show render,
    // then let real time cross the first 500 ms boundary WITHOUT another
    // render (the stationary-pointer case) and assert the deadline is due.
    _reset_tooltip_registry();
    install_tooltip_registry(vec![TooltipContent::new("k", lit!("Body"))]);
    let mut tree = tree_with_backend();
    // Reduced motion removes the fade animation, so `next_timer_deadline`
    // below reflects ONLY the dwell wake — not a fade deadline that would
    // pass the assert regardless of the dwell fix.
    tree.set_accessibility_preferences(false, true, 1.0);
    let btn = tree.add(Button::new(lit!("Hover")).rich_tooltip("k"));
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.pointer_move(tree.bounds(btn).center());
    tree.advance_time(Duration::from_millis(550)); // past the hover delay → shown
    // A render pins `last_frame_time` at ~= the show instant.
    tree.layout(SizeProposal::exact(400.0, 200.0));
    assert_eq!(tree.active_overlays().len(), 1, "rich tooltip shown");

    // Real time crosses the first 500 ms step boundary with NO further
    // render (last_frame_time stays frozen) — exactly what a still pointer
    // gives the event loop.
    std::thread::sleep(Duration::from_millis(600));

    let deadline = tree
        .next_timer_deadline()
        .expect("a dwelling tooltip must schedule a wake deadline");
    assert!(
        deadline <= std::time::Instant::now(),
        "the dwell wake deadline must be DUE at its own wake (pinned to \
             last_frame_time); a still-future deadline is the freeze bug"
    );

    _reset_tooltip_registry();
}

#[test]
fn plain_tooltip_schedules_no_dwell_wake() {
    // A plain (non-sticky) tooltip has no dwell timer, so once shown it must
    // NOT keep scheduling wake deadlines — the dwell wake is scoped to
    // rich/composite tooltips only. (`next_timer_deadline` may still be
    // Some for other reasons, but not from a dwell; here nothing else is
    // active, so it must be None once the tooltip is shown and settled.)
    let mut tree = tree_with_backend();
    tree.set_accessibility_preferences(false, true, 1.0); // reduced motion → no fade deadline
    let btn = tree.add(Button::new(lit!("Hover")).tooltip(lit!("Plain")));
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.pointer_move(tree.bounds(btn).center());
    tree.advance_time(Duration::from_millis(550));
    assert_eq!(tree.active_overlays().len(), 1, "plain tooltip shown");
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert!(
        tree.next_timer_deadline().is_none(),
        "a plain tooltip must not schedule a dwell wake deadline"
    );
}
