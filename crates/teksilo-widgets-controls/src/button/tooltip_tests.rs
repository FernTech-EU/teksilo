// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Tooltip tests whose anchor is a `Button`: the plain tooltip's wrap, its
//! click-through and its empty case, which need a control to hang a tip on.

use std::rc::Rc;
use teksilo_canvas::SizeProposal;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;

/// A long single-word-free string that would run far past the cap if the
/// body did not wrap.
const LONG_BODY: &str = "This tooltip body is deliberately long enough that \
         it must wrap onto several lines instead of stretching the surface into \
         one endless ribbon that runs straight off the edge of the window.";

/// Show a plain tooltip through the real overlay path (attach + hover +
/// delay) and return the surface's laid-out bounds. The overlay content
/// pass measures with an *unbounded* proposal, which is exactly the
/// condition the wrapping fix has to survive — measuring the widget as a
/// tree root instead would just hand it the root proposal.
fn shown_tooltip_bounds(text: &str) -> teksilo_canvas::Rect {
    let mut tree = WidgetTree::new()
        .with_theme(teksilo_core::presets::intui::light())
        .with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(
            teksilo_canvas::MockTextBackend::new(),
        )));
    let anchor = tree.add(crate::button::Button::new(lit!("Anchor")).tooltip(lit!(text)));
    tree.layout(SizeProposal::exact(2000.0, 600.0));
    tree.pointer_move(tree.bounds(anchor).center());
    tree.advance_time(std::time::Duration::from_secs(1));
    tree.layout(SizeProposal::exact(2000.0, 600.0));
    let overlay = *tree
        .active_overlays()
        .first()
        .expect("the tooltip is shown");
    tree.overlay_content_bounds(overlay)
        .expect("the shown overlay has content bounds")
}

#[test]
fn a_long_plain_tooltip_wraps_at_the_max_width() {
    // Regression: the body was `single_line()` (ellipsis), which only
    // truncates against a *bounded* width — and the overlay measures its
    // content with `width: None`. So a long body rendered as one
    // unwrapped line running off the window, and TOOLTIP_MAX_WIDTH was
    // dead code for this tier (RichTooltipWidget clamps; plain did not).
    let long = shown_tooltip_bounds(LONG_BODY);
    assert!(
        long.width <= crate::styles::recipe_tooltip_style::TOOLTIP_MAX_WIDTH + 0.5,
        "a long tooltip must wrap at TOOLTIP_MAX_WIDTH, got {}",
        long.width
    );

    // ...and it wrapped rather than being truncated to one row.
    let short = shown_tooltip_bounds("short");
    assert!(
        long.height > short.height,
        "the wrapped body must occupy more than one line ({} vs {})",
        long.height,
        short.height
    );
}

#[test]
fn a_plain_tooltip_over_a_button_does_not_take_its_click() {
    // A tip opens under its anchor, so it lies over whatever sits right
    // below. It is a caption, not a surface: a click on it is a click on
    // the control beneath, and an anchor the tip happens to cover must
    // not go dead while the tip is up.
    use crate::primitives::VStack;
    use std::cell::Cell;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let clicked = Rc::new(Cell::new(0_u32));
    let counter = clicked.clone();
    let mut tree = WidgetTree::new()
        .with_theme(teksilo_core::presets::intui::light())
        .with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(
            teksilo_canvas::MockTextBackend::new(),
        )));
    tree.add(
        VStack::new()
            .child(crate::button::Button::new(lit!("Anchor")).tooltip(lit!("Anchor")))
            .child(
                crate::button::Button::new(lit!("Below"))
                    .on_activate_fn(move |_| counter.set(counter.get() + 1)),
            ),
    );
    tree.layout(SizeProposal::exact(800.0, 600.0));
    let anchor = tree.find_by_label("Anchor").expect("the anchor");
    let below_id = tree
        .find_by_label("Below")
        .expect("the button under the anchor");
    tree.pointer_move(tree.bounds(anchor).center());
    tree.advance_time(std::time::Duration::from_secs(1));
    tree.layout(SizeProposal::exact(800.0, 600.0));
    let overlay = *tree
        .active_overlays()
        .first()
        .expect("the tooltip is shown");
    let tip = tree.overlay_content_bounds(overlay).expect("tip bounds");
    let target = tree.bounds(below_id);
    let (left, right) = (
        tip.x.max(target.x),
        (tip.x + tip.width).min(target.x + target.width),
    );
    let (top, bottom) = (
        tip.y.max(target.y),
        (tip.y + tip.height).min(target.y + target.height),
    );
    assert!(
        left < right && top < bottom,
        "the tip covers the button below"
    );
    let at = teksilo_canvas::Point::new((left + right) / 2.0, (top + bottom) / 2.0);

    // Move onto the covered part first, as the user would.
    tree.pointer_move(at);
    tree.dispatch_event(WidgetEvent::pointer_down(
        at,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        at,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(clicked.get(), 1, "the click went through the tooltip");
    assert!(
        tree.active_overlays().is_empty(),
        "the press that went through also retires the tip it went through"
    );
}

#[test]
fn an_empty_tooltip_never_opens_an_overlay() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let anchor = tree.add(crate::button::Button::new(lit!("Go")).tooltip(lit!("  ")));
    tree.layout(SizeProposal::exact(400.0, 200.0));

    tree.pointer_move(tree.bounds(anchor).center());
    tree.advance_time(std::time::Duration::from_secs(1));
    assert!(
        tree.active_overlays().is_empty(),
        "a whitespace-only tooltip must not open an empty bubble"
    );
}
