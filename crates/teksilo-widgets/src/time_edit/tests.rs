// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use super::*;
use crate::common::datetime::Time;
use teksilo_core::signal::Signal;
use teksilo_core::widget_tree::WidgetTree;

fn light_tree() -> WidgetTree {
    WidgetTree::new().with_theme(teksilo_core::presets::intui::light())
}

#[test]
fn time_edit_builds_with_value() {
    let mut tree = light_tree();
    let value = Signal::new(Some(Time::new(14, 35, 0, 0).unwrap()));
    let id = tree.add(TimeEdit::new(value));
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: None,
    });
    let bounds = tree.bounds(id);
    assert!(bounds.width > 0.0);
}

#[test]
fn time_edit_role_is_time_input() {
    let mut tree = light_tree();
    let value = Signal::new(Some(Time::new(14, 35, 0, 0).unwrap()));
    let id = tree.add(TimeEdit::new(value));
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: None,
    });
    let info = tree.accessibility_node(id);
    assert_eq!(info.role(), teksilo_core::accesskit::Role::TimeInput);
}

#[test]
fn time_edit_value_emits_iso_in_at_tree() {
    let mut tree = light_tree();
    let value = Signal::new(Some(Time::new(14, 35, 7, 0).unwrap()));
    let id = tree.add(TimeEdit::new(value));
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: None,
    });
    let update = tree.sync_accessibility();
    let target = teksilo_core::accessibility::widget_id_to_node_id(id);
    let (_, node) = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == target)
        .expect("time edit node");
    assert_eq!(node.value().unwrap_or_default(), "14:35:07");
}

#[test]
fn time_edit_resolved_pattern_24h_no_seconds() {
    let value = Signal::new(Some(Time::midnight()));
    let editor = TimeEdit::new(value)
        .format(TimeFormat::Hour24)
        .seconds(SecondsMode::Hidden);
    assert_eq!(editor.resolved_pattern(TimeFormat::Hour24), "%H:%M");
}

#[test]
fn time_edit_resolved_pattern_12h_with_seconds() {
    let value = Signal::new(Some(Time::midnight()));
    let editor = TimeEdit::new(value)
        .format(TimeFormat::Hour12)
        .seconds(SecondsMode::Editable);
    assert_eq!(editor.resolved_pattern(TimeFormat::Hour12), "%I:%M:%S %p");
}

#[test]
fn time_edit_clamp_below_min() {
    let t = Time::new(8, 0, 0, 0).unwrap();
    let min = Time::new(9, 0, 0, 0).unwrap();
    let clamped = clamp_time(t, Some(min), None);
    assert_eq!(clamped, min);
}

#[test]
fn time_edit_clamp_above_max() {
    let t = Time::new(20, 0, 0, 0).unwrap();
    let max = Time::new(18, 0, 0, 0).unwrap();
    let clamped = clamp_time(t, None, Some(max));
    assert_eq!(clamped, max);
}

// ── Validation pipeline ─────────────────────────────────────

use crate::common::datetime::pattern::ParsedPattern;

#[test]
fn time_clamp_recovery_clamps_hour_24() {
    // 25:00 → 23:00 in 24h format
    let pattern = ParsedPattern::parse("%H:%M").unwrap();
    let (corrected, _msg) =
        try_clamp_time_recovery(&pattern, "25:00", None, None).expect("recovery");
    assert_eq!(corrected, "23:00");
}

#[test]
fn time_clamp_recovery_clamps_minute() {
    // 12:75 → 12:59
    let pattern = ParsedPattern::parse("%H:%M").unwrap();
    let (corrected, _msg) =
        try_clamp_time_recovery(&pattern, "12:75", None, None).expect("recovery");
    assert_eq!(corrected, "12:59");
}

#[test]
fn time_clamp_recovery_returns_none_for_garbage() {
    let pattern = ParsedPattern::parse("%H:%M").unwrap();
    assert!(try_clamp_time_recovery(&pattern, "abc", None, None).is_none());
    assert!(try_clamp_time_recovery(&pattern, "", None, None).is_none());
}

#[test]
fn time_edit_validation_feedback_signal_starts_pristine() {
    use crate::primitives::text_input_field::ValidationFeedback;
    let v = Signal::new(Some(Time::midnight()));
    let editor = TimeEdit::new(v);
    let feedback = editor.validation_feedback_signal();
    assert!(matches!(feedback.get(), ValidationFeedback::Pristine));
}

#[test]
fn time_edit_re_derives_its_clock_when_the_locale_switches() {
    // Regression, same class as `DateEdit`: the 12-vs-24-hour choice is
    // read from the locale in `build()`, which a `set_locale` relayout
    // never re-runs.
    use teksilo_widgets_testkit::locale_switch_test::displayed_text;

    let mut tree = light_tree();
    tree.set_locale("en-US".to_string());
    let value = Signal::new(Some(Time::constant(14, 30, 0, 0)));
    let id = tree.add(TimeEdit::new(value));
    tree.layout(SizeProposal {
        width: Some(300.0),
        height: None,
    });
    let en = displayed_text(&mut tree, id).expect("time text");
    assert!(
        en.contains("02") && (en.contains("PM") || en.contains("pm")),
        "en-US should render a 12-hour clock; got `{en}`"
    );

    // fr-FR is a 24-hour locale.
    tree.set_locale("fr-FR".to_string());
    tree.layout(SizeProposal {
        width: Some(300.0),
        height: None,
    });
    let fr = displayed_text(&mut tree, id).expect("time text");
    assert!(
        fr.starts_with("14") && !fr.contains("PM"),
        "fr-FR should render a 24-hour clock after the switch; got `{fr}`"
    );
}

#[test]
fn the_field_focus_lands_on_is_named() {
    // Focus lands on the field inside the time input, which was named only
    // when the application called `.label()`: two time fields side by side
    // were both "entry", their "Time" left on a wrapper Orca does not speak.
    // The field carries the time input's name, default or given, and what
    // an application names the time input with.
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_i18n::lit;
    use teksilo_widgets_testkit::heard_test::{Heard, Listener};
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let cases: [(Box<dyn Fn(TimeEdit) -> Box<dyn Widget>>, &str); 3] = [
        (Box::new(|e| Box::new(e)), "Time"),
        (Box::new(|e| Box::new(e.label(lit!("Start")))), "Start"),
        (
            Box::new(|e| Box::new(e.access_label(lit!("Alarm")))),
            "Alarm",
        ),
    ];
    for (edit, name) in cases {
        let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
        let value = Signal::new(Some(Time::new(14, 35, 0, 0).unwrap()));
        let id = tree.add_boxed(edit(TimeEdit::new(value)));
        let lay_out = |tree: &mut WidgetTree| {
            tree.layout(SizeProposal {
                width: Some(200.0),
                height: None,
            })
        };
        lay_out(&mut tree);
        let mut listener = Listener::attach(&mut tree);
        let field = tree
            .first_focusable_descendant(id)
            .expect("a focusable field");
        tree.focus(field);
        lay_out(&mut tree);
        assert_eq!(listener.heard(&mut tree), vec![Heard::Focus(name.into())]);
        teksilo_i18n::thread_local::clear();
    }
}
