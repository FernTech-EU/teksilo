// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use super::*;
use crate::calendar::DateRange;
use crate::common::datetime::Date;
use teksilo_canvas::SizeProposal;
use teksilo_core::signal::Signal;
use teksilo_core::widget_tree::WidgetTree;

fn light_tree() -> WidgetTree {
    WidgetTree::new().with_theme(teksilo_core::presets::intui::light())
}

#[test]
fn date_range_edit_builds_with_value() {
    let mut tree = light_tree();
    let range = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 1),
        Date::constant(2026, 5, 10),
    )));
    let id = tree.add(DateRangeEdit::new(range));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let bounds = tree.bounds(id);
    assert!(bounds.width > 0.0);
    assert!(bounds.height > 0.0);
}

#[test]
fn date_range_edit_builds_with_none_value() {
    let mut tree = light_tree();
    let range: Signal<Option<DateRange>> = Signal::new(None);
    let id = tree.add(DateRangeEdit::new(range));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let bounds = tree.bounds(id);
    assert!(bounds.width > 0.0);
}

#[test]
fn date_range_edit_role_is_date_input() {
    let mut tree = light_tree();
    let range = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 1),
        Date::constant(2026, 5, 10),
    )));
    let id = tree.add(DateRangeEdit::new(range));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let info = tree.accessibility_node(id);
    assert_eq!(info.role(), teksilo_core::accesskit::Role::DateInput);
}

#[test]
fn external_value_change_pushes_to_halves() {
    let range = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 1),
        Date::constant(2026, 5, 10),
    )));
    let widget = DateRangeEdit::new(range.clone());
    let start_part = widget.start_part.clone();
    let end_part = widget.end_part.clone();

    let mut tree = light_tree();
    let _id = tree.add(widget);
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });

    // External write to outer range — start/end halves track it.
    range.set(Some(DateRange::new(
        Date::constant(2026, 6, 1),
        Date::constant(2026, 6, 30),
    )));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    assert_eq!(start_part.get(), Some(Date::constant(2026, 6, 1)));
    assert_eq!(end_part.get(), Some(Date::constant(2026, 6, 30)));

    // Clear external value — halves clear too.
    range.set(None);
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    assert_eq!(start_part.get(), None);
    assert_eq!(end_part.get(), None);
}

#[test]
fn date_range_swaps_when_end_before_start() {
    // DateRange::new always produces start <= end. The composite
    // relies on this — when the user types an end date that's earlier
    // than the start, the bound range swaps automatically rather than
    // producing an invalid pair.
    let r = DateRange::new(Date::constant(2026, 5, 10), Date::constant(2026, 5, 1));
    assert!(r.start <= r.end);
    assert_eq!(r.start, Date::constant(2026, 5, 1));
    assert_eq!(r.end, Date::constant(2026, 5, 10));
}

#[test]
fn the_value_is_the_two_days_in_full_joined_by_words() {
    // The value on the field's own node is written for someone listening:
    // the two days the way the locale writes them, joined by the locale's
    // words, not the ISO "2026-05-01/2026-05-10" it used to be. The locale
    // is read in `build()`, so the field is built in English and must speak
    // French after a switch.
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let range = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 1),
        Date::constant(2026, 5, 10),
    )));
    let id = tree.add(DateRangeEdit::new(range));
    let spoken_value = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        });
        let update = tree.sync_accessibility();
        let target = teksilo_core::accessibility::widget_id_to_node_id(id);
        update
            .nodes
            .iter()
            .find(|(nid, _)| *nid == target)
            .and_then(|(_, node)| node.value().map(str::to_string))
            .expect("date range edit node with a value")
    };
    assert_eq!(
        spoken_value(&mut tree),
        "Friday, May 1, 2026 to Sunday, May 10, 2026"
    );

    mgr.set_locale("fr-FR".parse().unwrap());
    tree.set_locale("fr-FR".to_string());
    assert_eq!(
        spoken_value(&mut tree),
        "du vendredi premier mai 2026 au dimanche 10 mai 2026"
    );
    teksilo_i18n::thread_local::clear();
}

#[test]
fn date_range_edit_re_derives_its_pattern_when_the_locale_switches() {
    // Both ends of the range render through the same locale-derived
    // pattern, so both must follow a `set_locale`.
    use teksilo_widgets_testkit::locale_switch_test::displayed_texts;

    let mut tree = light_tree();
    tree.set_locale("en-US".to_string());
    let value = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 2),
        Date::constant(2026, 6, 3),
    )));
    let id = tree.add(DateRangeEdit::new(value));
    tree.layout(SizeProposal {
        width: Some(480.0),
        height: None,
    });
    let en = displayed_texts(&mut tree, id);
    assert!(
        en.iter().any(|t| t.starts_with("05/02/2026")),
        "en-US should render month-first; got {en:?}"
    );

    tree.set_locale("fr-FR".to_string());
    tree.layout(SizeProposal {
        width: Some(480.0),
        height: None,
    });
    let fr = displayed_texts(&mut tree, id);
    assert!(
        fr.iter().any(|t| t.starts_with("02/05/2026")),
        "fr-FR should render day-first after the switch; got {fr:?}"
    );
    assert!(
        fr.iter().any(|t| t.starts_with("03/06/2026")),
        "the range end must follow too; got {fr:?}"
    );
}

#[test]
fn the_popover_calendar_speaks_the_users_language() {
    // The popover is the shared `Calendar` in range mode. Opened on a French
    // tree it used to be "Calendar, mai 2026", valued
    // "2026-05-01 (selected: 2026-05-01 to 2026-05-05)".
    use teksilo_widgets_testkit::locale_switch_test::{speaking, spoken_grid};
    let (_mgr, mut tree) = speaking("fr-FR", crate::framework_locales());
    let range = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 1),
        Date::constant(2026, 5, 5),
    )));
    tree.add(DateRangeEdit::new(range));
    let lay_out = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        })
    };
    lay_out(&mut tree);
    let trigger = tree
        .find_by_label("Ouvrir le calendrier de plage")
        .expect("the calendar trigger, named in French");
    tree.dispatch_event(teksilo_core::event::WidgetEvent::AccessAction {
        action: teksilo_core::accesskit::Action::Click,
        target: Some(trigger),
        target_node: teksilo_core::accessibility::root_node_id(),
        data: None,
    });
    lay_out(&mut tree);
    assert_eq!(
        spoken_grid(&mut tree),
        (
            "Calendrier, mai 2026".to_string(),
            "vendredi premier mai 2026 (sélection : du vendredi premier mai 2026 au mardi 5 mai 2026)"
                .to_string(),
        )
    );
    teksilo_i18n::thread_local::clear();
}

#[test]
fn the_calendar_opens_on_the_start_the_field_holds() {
    // Up on the start's year, then the calendar: it opened on the start the
    // field held when it was built, not the one it holds.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_widgets_testkit::heard_test::{Heard, Listener};
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let range = Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 2),
        Date::constant(2026, 5, 16),
    )));
    let id = tree.add(DateRangeEdit::new(range.clone()));
    let lay_out = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        })
    };
    lay_out(&mut tree);
    let start = tree.first_focusable_descendant(id).expect("the start");
    tree.focus(start);
    lay_out(&mut tree);
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    lay_out(&mut tree);
    let held = range.get().expect("a range");
    assert_ne!(
        (held.start, held.end),
        (Date::constant(2026, 5, 2), Date::constant(2026, 5, 16)),
        "the step moved the range"
    );

    let trigger = tree
        .find_by_label("Open range calendar")
        .expect("the trigger");
    tree.focus(trigger);
    lay_out(&mut tree);
    let mut listener = Listener::attach(&mut tree);
    tree.press_key(Key::Space, Modifiers::NONE);
    lay_out(&mut tree);
    assert_eq!(
        listener.heard(&mut tree),
        vec![Heard::Focus(crate::common::datetime::written::full_date(
            held.start,
            &"en-US".parse().unwrap()
        ))]
    );
    teksilo_i18n::thread_local::clear();
}

#[test]
fn each_half_is_an_entry_named_for_what_it_holds() {
    // See `DateTimeEdit`'s test of the same name: a half re-roled
    // `DateInput` reached Orca as a date editor, read without its text
    // ("End date date editor.").
    use teksilo_widgets_testkit::heard_test::Listener;
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let id = tree.add(DateRangeEdit::new(Signal::new(Some(DateRange::new(
        Date::constant(2026, 5, 2),
        Date::constant(2026, 5, 5),
    )))));
    let lay_out = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        })
    };
    lay_out(&mut tree);
    let _listener = Listener::attach(&mut tree);
    let stops = tree.tab_stops_within(id);
    let mut halves = Vec::new();
    for stop in stops.iter().take(2) {
        tree.focus(*stop);
        lay_out(&mut tree);
        let platform = accesskit_consumer::Tree::new(tree.sync_accessibility(), true);
        let focus = platform.state().focus().expect("a focus");
        halves.push((focus.role(), focus.label().unwrap_or_default()));
    }
    assert_eq!(
        halves,
        vec![
            (
                teksilo_core::accesskit::Role::TextInput,
                "Start date".to_string()
            ),
            (
                teksilo_core::accesskit::Role::TextInput,
                "End date".to_string()
            ),
        ]
    );
    teksilo_i18n::thread_local::clear();
}

#[test]
fn a_range_begun_and_abandoned_is_not_finished_by_the_next_opening() {
    // Enter on a day parks the range's first end, and Escape closes the
    // popup before the calendar sees it, so nothing drops that end. The next
    // opening kept it, and one Enter there wrote a range from the abandoned
    // day to the cursor over the field's, and closed the popup.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let held = DateRange::new(Date::constant(2026, 5, 2), Date::constant(2026, 5, 16));
    let range = Signal::new(Some(held));
    tree.add(DateRangeEdit::new(range.clone()));
    let lay_out = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        })
    };
    let press = |tree: &mut WidgetTree, key: Key| {
        tree.press_key(key, Modifiers::NONE);
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        });
    };
    lay_out(&mut tree);
    let trigger = tree
        .find_by_label("Open range calendar")
        .expect("the trigger");
    tree.focus(trigger);
    lay_out(&mut tree);
    press(&mut tree, Key::Space);
    press(&mut tree, Key::ArrowRight);
    press(&mut tree, Key::Enter);
    assert_eq!(range.get(), Some(held), "one end picked: no range yet");
    let in_the_grid = |tree: &WidgetTree| {
        tree.focused().is_some_and(|f| {
            tree.accessibility_node(f).role() == teksilo_core::accesskit::Role::Grid
        })
    };
    assert!(
        in_the_grid(&tree),
        "the calendar is open, the keyboard in it"
    );
    let mark = tree.announcements_since(0).last().map_or(0, |a| a.seq);
    press(&mut tree, Key::Escape);
    assert!(!in_the_grid(&tree), "Escape closed the calendar");
    assert!(tree.active_overlays().is_empty(), "its overlay is gone");
    assert_eq!(
        tree.focused(),
        Some(trigger),
        "Escape returns to the trigger that opened it"
    );
    let _ = tree.sync_accessibility();
    let _ = tree.sync_accessibility();
    assert!(
        tree.announcements_since(mark).is_empty(),
        "Escape says nothing"
    );

    tree.focus(trigger);
    lay_out(&mut tree);
    press(&mut tree, Key::Space);
    press(&mut tree, Key::Enter);
    assert_eq!(
        range.get(),
        Some(held),
        "a new opening begins a new range: one Enter picks one end"
    );
    assert!(
        in_the_grid(&tree),
        "the calendar stays open for the other end"
    );
    teksilo_i18n::thread_local::clear();
}

#[test]
fn ok_waits_for_the_first_end_and_the_second_end_commits_and_is_said() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let held = DateRange::new(Date::constant(2026, 5, 2), Date::constant(2026, 5, 16));
    let range = Signal::new(Some(held));
    let id = tree.add(DateRangeEdit::new(range.clone()));
    let lay_out = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        })
    };
    let press = |tree: &mut WidgetTree, key: Key| {
        tree.press_key(key, Modifiers::NONE);
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        });
    };
    lay_out(&mut tree);
    let trigger = tree
        .find_by_label("Open range calendar")
        .expect("the trigger");
    tree.focus(trigger);
    lay_out(&mut tree);
    press(&mut tree, Key::Space);
    let ok = tree.find_by_label("OK").expect("an OK button");
    assert!(
        !tree.is_enabled(ok),
        "with no end picked, OK has nothing to finish"
    );
    press(&mut tree, Key::Enter);
    assert!(
        tree.is_enabled(ok),
        "with the first end picked, OK finishes the range"
    );
    press(&mut tree, Key::ArrowRight);
    press(&mut tree, Key::ArrowRight);
    let mark = tree.announcements_since(0).last().map_or(0, |a| a.seq);
    press(&mut tree, Key::Enter);
    assert_eq!(
        range.get(),
        Some(DateRange::new(
            Date::constant(2026, 5, 2),
            Date::constant(2026, 5, 4)
        ))
    );
    let start = tree.first_focusable_descendant(id).expect("the start");
    assert_eq!(
        tree.focused(),
        Some(start),
        "the commit returns to the start"
    );
    for _ in 0..2 {
        lay_out(&mut tree);
        let _ = tree.sync_accessibility();
    }
    let heard: Vec<String> = tree
        .announcements_since(mark)
        .into_iter()
        .map(|a| a.text)
        .collect();
    assert_eq!(
        heard,
        vec!["Range set from Saturday, May 2, 2026 to Monday, May 4, 2026".to_string()]
    );
    teksilo_i18n::thread_local::clear();
}

#[test]
fn the_range_field_says_it_opens_a_dialog_and_names_it_while_open() {
    use teksilo_core::accesskit::{HasPopup, Role};
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let range = Signal::new(None);
    let id = tree.add(DateRangeEdit::new(range));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let trigger = tree
        .find_by_label("Open range calendar")
        .expect("the trigger");
    tree.focus(trigger);
    tree.press_key(Key::Space, Modifiers::NONE);
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let update = tree.sync_accessibility();
    let node = |nid| {
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == nid)
            .map(|(_, n)| n.clone())
    };
    let field =
        node(teksilo_core::accessibility::widget_id_to_node_id(id)).expect("the range node");
    assert_eq!(field.has_popup(), Some(HasPopup::Dialog));
    assert!(field.is_expanded() == Some(true));
    let dialog = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(nid, n)| (*nid, n.clone()))
        .expect("a dialog node");
    assert_eq!(dialog.1.label(), Some("Choose a date range"));
    assert!(field.controls().contains(&dialog.0));
    teksilo_i18n::thread_local::clear();
}

#[test]
fn in_a_modal_dialog_tab_stays_in_the_range_popup() {
    use crate::primitives::VStack;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::overlay::{DismissBehavior, OverlayPlacement, OverlayRequest};
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    let opener = tree.add(crate::button::Button::new(teksilo_i18n::lit!("Edit")));
    let id = tree.add(DateRangeEdit::new(Signal::new(None)));
    let modal = tree.add(VStack::new().child(id));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    tree.show_overlay(OverlayRequest::new(
        modal,
        opener,
        OverlayPlacement::Centered,
        DismissBehavior::Manual,
    ));
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let trigger = tree
        .find_by_label("Open range calendar")
        .expect("the trigger");
    tree.focus(trigger);
    tree.press_key(Key::Space, Modifiers::NONE);
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    let grid = tree.focused().expect("the grid");
    for _ in 0..12 {
        tree.press_key(Key::Tab, Modifiers::NONE);
        tree.layout(SizeProposal {
            width: Some(600.0),
            height: None,
        });
        assert_eq!(
            tree.active_overlays().len(),
            2,
            "Tab never closes the popup"
        );
        if tree.focused() == Some(grid) {
            break;
        }
    }
    assert_eq!(tree.focused(), Some(grid), "Tab wraps inside the popup");
    tree.press_key(Key::Escape, Modifiers::NONE);
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: None,
    });
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "Escape closes only the popup"
    );
    teksilo_i18n::thread_local::clear();
}
