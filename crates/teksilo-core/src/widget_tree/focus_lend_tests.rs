// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Focus lent to a widget's own context menu.
//!
//! The menu takes focus when it opens. The widget it is about loses focus, and
//! its handler is told that the loss is a loan
//! (`EventContext::focus_lost_to_own_menu`). The loan always ends with the
//! widget: focus coming back gives it a gain, and focus going anywhere else
//! from the menu is handed back to it first, so that its last word is an
//! ordinary loss. A menu about an ancestor is not the widget's own.

use std::cell::RefCell;
use std::rc::Rc;

use teksilo_canvas::SizeProposal;

use crate::event::{Key, Modifiers};
use crate::test_widgets::{FillWidget, StackWidget};
use crate::widget_builder::WidgetBuilder;
use crate::{Widget, WidgetId};

use super::WidgetTree;

type Log = Rc<RefCell<Vec<&'static str>>>;

/// A menu: one focusable panel.
fn menu_factory()
-> impl Fn(teksilo_canvas::Point, &mut crate::widget::EventContext) -> Option<Box<dyn Widget>> + 'static
{
    |_, _| Some(Box::new(FillWidget::new().focusable()))
}

/// A focusable widget logging its focus changes, a loan told apart.
fn logged(log: &Log) -> impl Widget + 'static {
    let log = log.clone();
    FillWidget::new().focusable().on_focus(move |gained, ctx| {
        log.borrow_mut()
            .push(match (gained, ctx.focus_lost_to_own_menu()) {
                (true, _) => "gained",
                (false, true) => "lent",
                (false, false) => "lost",
            });
    })
}

struct Page {
    tree: WidgetTree,
    owner: WidgetId,
    after: WidgetId,
    log: Log,
}

/// A focused widget with a menu of its own, and another control after it.
fn page() -> Page {
    let log: Log = Rc::default();
    let mut tree = WidgetTree::new();
    let owner = tree.add(logged(&log).context_menu(menu_factory()));
    let after = tree.add(FillWidget::new().focusable());
    tree.add(StackWidget::new().child(owner).child(after));
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.focus(owner);
    log.borrow_mut().clear();
    tree.press_key(Key::ContextMenu, Modifiers::NONE);
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "the menu key opens the menu"
    );
    Page {
        tree,
        owner,
        after,
        log,
    }
}

impl Page {
    fn log(&self) -> Vec<&'static str> {
        self.log.borrow().clone()
    }
}

#[test]
fn the_menu_takes_focus_on_loan() {
    let p = page();
    assert_ne!(p.tree.focused(), Some(p.owner), "the menu has focus");
    assert_eq!(p.log(), ["lent"]);
}

#[test]
fn escape_gives_the_loan_back() {
    let mut p = page();
    p.tree.press_key(Key::Escape, Modifiers::NONE);
    assert!(p.tree.active_overlays().is_empty());
    assert_eq!(p.tree.focused(), Some(p.owner));
    assert_eq!(p.log(), ["lent", "gained"]);

    p.tree.focus(p.after);
    assert_eq!(
        p.log(),
        ["lent", "gained", "lost"],
        "the loan is over: the next loss is ordinary"
    );
}

#[test]
fn focus_leaving_the_menu_goes_through_its_widget() {
    let mut p = page();
    p.tree.focus(p.after);
    assert_eq!(p.tree.focused(), Some(p.after));
    assert!(
        p.tree.active_overlays().is_empty(),
        "the menu follows focus out"
    );
    assert_eq!(p.log(), ["lent", "gained", "lost"]);
}

#[test]
fn focus_cleared_from_the_menu_goes_through_its_widget() {
    let mut p = page();
    p.tree.clear_focus();
    assert_eq!(p.tree.focused(), None);
    assert!(p.tree.active_overlays().is_empty());
    assert_eq!(p.log(), ["lent", "gained", "lost"]);
}

/// A widget disabled while its menu is open cannot be given focus back: it
/// ends its loan with an ordinary loss alone, so a field still commits.
#[test]
fn a_disabled_widget_ends_its_loan_with_a_loss_alone() {
    let mut p = page();
    p.tree.enabled_when(p.owner, false);
    p.tree.layout(SizeProposal::exact(200.0, 100.0));
    p.log.borrow_mut().clear();
    p.tree.focus(p.after);
    assert_eq!(p.tree.focused(), Some(p.after));
    assert_eq!(p.log(), ["lost"], "no gain for a disabled widget, one loss");
}

#[test]
fn a_menu_about_an_ancestor_takes_focus_for_good() {
    let log: Log = Rc::default();
    let mut tree = WidgetTree::new();
    let field = tree.add(logged(&log));
    let row = tree.add(StackWidget::new().child(field).context_menu(menu_factory()));
    tree.add(StackWidget::new().child(row));
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.focus(field);
    log.borrow_mut().clear();
    tree.press_key(Key::ContextMenu, Modifiers::NONE);
    assert_eq!(tree.active_overlays().len(), 1, "the row's menu opens");
    assert_eq!(*log.borrow(), ["lost"], "the row's menu is not the field's");
}

/// A context menu opened from a row of the lent one (by the menu key) is part
/// of the same loan: focus moving into it hands nothing back, and each
/// Escape closes one menu, the last one giving focus back to the widget.
#[test]
fn a_menu_opened_from_the_lent_menu_is_part_of_the_loan() {
    let log: Log = Rc::default();
    let mut tree = WidgetTree::new();
    let owner = tree.add(logged(&log).context_menu(|_, _| {
        Some(Box::new(
            FillWidget::new().focusable().context_menu(menu_factory()),
        ))
    }));
    let after = tree.add(FillWidget::new().focusable());
    tree.add(StackWidget::new().child(owner).child(after));
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.focus(owner);
    log.borrow_mut().clear();

    tree.press_key(Key::ContextMenu, Modifiers::NONE);
    tree.press_key(Key::ContextMenu, Modifiers::NONE);
    assert_eq!(tree.active_overlays().len(), 2, "the inner menu opens");
    assert_eq!(
        *log.borrow(),
        ["lent"],
        "the loan goes on into the inner menu"
    );

    tree.press_key(Key::Escape, Modifiers::NONE);
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "Escape closes the inner menu"
    );
    assert_eq!(*log.borrow(), ["lent"]);
    tree.press_key(Key::Escape, Modifiers::NONE);
    assert!(tree.active_overlays().is_empty());
    assert_eq!(tree.focused(), Some(owner));
    assert_eq!(*log.borrow(), ["lent", "gained"]);
}

/// A menu that closes giving focus to nobody (its widget disabled meanwhile,
/// and no other stop in the window) ends the loan there, with an ordinary
/// loss alone. A later focus move, after the widget is enabled again, hands
/// it nothing: no gain and loss out of nowhere.
#[test]
fn a_menu_closed_onto_nobody_ends_the_loan_at_once() {
    let log: Log = Rc::default();
    let enabled = crate::signal::Signal::new(true);
    let mut tree = WidgetTree::new();
    let owner = tree.add(logged(&log).context_menu(menu_factory()));
    let after = tree.add(FillWidget::new().focusable());
    tree.add(StackWidget::new().child(owner).child(after));
    tree.enabled_when(owner, enabled.clone());
    tree.enabled_when(after, enabled.clone());
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.focus(owner);
    log.borrow_mut().clear();
    tree.press_key(Key::ContextMenu, Modifiers::NONE);

    enabled.set(false);
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.press_key(Key::Escape, Modifiers::NONE);
    tree.layout(SizeProposal::exact(200.0, 100.0));
    assert!(tree.active_overlays().is_empty());
    assert_eq!(tree.focused(), None, "nothing can take focus");
    assert_eq!(*log.borrow(), ["lent", "lost"], "the loan ends with a loss");

    enabled.set(true);
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.focus(after);
    assert_eq!(tree.focused(), Some(after));
    assert_eq!(
        *log.borrow(),
        ["lent", "lost"],
        "a later focus move hands the widget nothing"
    );
}

/// A handler that panics during the loss that lends focus leaves no later
/// loss reading as a loan, even one delivered to the same widget.
#[test]
fn a_panic_in_the_lending_loss_leaves_no_loan_behind() {
    let log: Log = Rc::default();
    let panicked = Rc::new(std::cell::Cell::new(false));
    let mut tree = WidgetTree::new();
    let owner = tree.add(
        FillWidget::new()
            .focusable()
            .on_focus({
                let log = log.clone();
                let panicked = panicked.clone();
                move |gained, ctx| {
                    if !gained && ctx.focus_lost_to_own_menu() && !panicked.replace(true) {
                        panic!("a handler failing during the lending loss");
                    }
                    log.borrow_mut()
                        .push(match (gained, ctx.focus_lost_to_own_menu()) {
                            (true, _) => "gained",
                            (false, true) => "lent",
                            (false, false) => "lost",
                        });
                }
            })
            .context_menu(menu_factory()),
    );
    tree.add(StackWidget::new().child(owner));
    tree.layout(SizeProposal::exact(200.0, 100.0));
    tree.focus(owner);
    log.borrow_mut().clear();
    let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        tree.press_key(Key::ContextMenu, Modifiers::NONE);
    }));
    assert!(opened.is_err(), "precondition: the handler panicked");

    tree.clear_focus();
    assert_eq!(*log.borrow(), ["lost"], "a later loss read as a loan");
}
