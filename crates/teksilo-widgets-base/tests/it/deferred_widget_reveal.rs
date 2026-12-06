// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `EventContext::ensure_widget_visible` on a `Switcher` page the same
//! handler selects.
//!
//! The target sits far down a `ScrollArea` on a parked page. The handler
//! selects the page and asks for the target in one go; the page wakes only in
//! the next layout pass, so the request waits for that pass and is answered
//! with the bounds it gives the target. Before, it was answered at once, from
//! a dormant page's stale bounds, and the page came up scrolled to the top.
//! The bookkeeping itself is pinned in teksilo-core
//! (`widget_tree/widget_reveal_request_tests.rs`).

use teksilo_canvas::SizeProposal;
use teksilo_core::signal::Signal;
use teksilo_core::widget_builder::WidgetBuilder;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_widgets_base::primitives::{FixedSize, Switcher, VStack};
use teksilo_widgets_base::scroll_area::ScrollArea;

fn size() -> SizeProposal {
    SizeProposal::exact(200.0, 250.0)
}

struct Pages {
    tree: WidgetTree,
    go: WidgetId,
    scroll: WidgetId,
    target: WidgetId,
    page: Signal<usize>,
}

/// `VStack { go, Switcher(page) { a blank page, ScrollArea { 500 px, target,
/// 200 px } } }` in a 200 × 250 window. A tap on `go` selects the scrolling
/// page when `select_on_tap`, then asks to reveal `target`.
fn pages(select_on_tap: bool, start_page: usize) -> Pages {
    let page = Signal::new(start_page);
    let mut tree = WidgetTree::new();
    let target = tree.add(FixedSize::new().height(20.0));
    let above = tree.add(FixedSize::new().height(500.0));
    let below = tree.add(FixedSize::new().height(200.0));
    let content = tree.add(VStack::new().child(above).child(target).child(below));
    let scroll = tree.add(ScrollArea::from_id(content).smooth_scrolling(false));
    let blank = tree.add(FixedSize::new().height(10.0));
    let switcher = tree.add(Switcher::new(page.clone()).child(blank).child(scroll));
    let go = {
        let page = page.clone();
        tree.add(FixedSize::new().height(20.0).on_tap(move |_, ctx| {
            if select_on_tap {
                page.set(1);
            }
            ctx.ensure_widget_visible(target);
        }))
    };
    tree.add(VStack::new().child(go).child(switcher));
    tree.layout(size());
    Pages {
        tree,
        go,
        scroll,
        target,
        page,
    }
}

fn scroll_y(tree: &WidgetTree, id: WidgetId) -> f32 {
    tree.widget_as_any(id)
        .and_then(|any| any.downcast_ref::<ScrollArea>())
        .map(|area| area.scroll_y_signal().get())
        .unwrap_or(f32::NAN)
}

/// Lay out until the tree has nothing left to do, as the event loop would,
/// with a bound so a loop that never settles fails instead of hanging.
fn settle(tree: &mut WidgetTree) {
    for _ in 0..4 {
        tree.layout(size());
        if !tree.needs_redraw() && !tree.needs_reconcile() {
            return;
        }
    }
}

fn assert_shown(p: &Pages) {
    let viewport = p.tree.bounds(p.scroll);
    let target = p.tree.bounds(p.target);
    assert!(
        target.y >= viewport.y - 0.5 && target.bottom() <= viewport.bottom() + 0.5,
        "target {}..{} must be inside the viewport {}..{} (scroll_y {})",
        target.y,
        target.bottom(),
        viewport.y,
        viewport.bottom(),
        scroll_y(&p.tree, p.scroll),
    );
}

/// The regression: one handler selects the page and reveals the target on it.
#[test]
fn a_reveal_on_a_page_the_handler_selects_scrolls_once_the_page_wakes() {
    let mut p = pages(true, 0);
    assert!(
        !p.tree.is_active(p.target),
        "fixture: the scrolling page starts parked"
    );
    p.tree.click(p.go);
    // The pass that wakes the page reveals the target at its tail; the
    // scroll it sets is what the next frame lays out, and the tree says so.
    p.tree.layout(size());
    assert!(p.tree.is_active(p.target));
    assert!(
        scroll_y(&p.tree, p.scroll) > 0.0,
        "the waking pass scrolled the page"
    );
    assert!(
        p.tree.needs_redraw() || p.tree.needs_reconcile(),
        "the scroll asks for the frame that shows it"
    );
    settle(&mut p.tree);
    assert_shown(&p);
}

/// The page stays parked: the request is dropped by the pass, and selecting
/// the page later does not scroll it.
#[test]
fn a_reveal_on_a_page_that_stays_parked_is_dropped() {
    let mut p = pages(false, 0);
    p.tree.click(p.go);
    settle(&mut p.tree);
    assert!(!p.tree.is_active(p.target));
    p.page.set(1);
    settle(&mut p.tree);
    assert!(p.tree.is_active(p.target));
    assert_eq!(
        scroll_y(&p.tree, p.scroll),
        0.0,
        "a request dropped by an earlier pass does not come back"
    );
}

/// The page is already showing: the reveal is answered as the handler
/// returns, as it always was.
#[test]
fn a_reveal_on_the_page_already_showing_is_immediate() {
    let mut p = pages(false, 1);
    assert!(p.tree.is_active(p.target));
    assert_eq!(scroll_y(&p.tree, p.scroll), 0.0);
    p.tree.click(p.go);
    assert!(
        scroll_y(&p.tree, p.scroll) > 0.0,
        "scrolled by the drain, before any layout"
    );
    settle(&mut p.tree);
    assert_shown(&p);
}
