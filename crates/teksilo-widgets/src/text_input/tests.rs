// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Headless integration tests for TextInput.

use teksilo_canvas::SizeProposal;
use teksilo_core::event::{Key, Modifiers};
use teksilo_core::signal::Signal;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;

use teksilo_core::widget::Widget;

use super::TextInput;

fn setup(
    initial: &str,
) -> (
    WidgetTree,
    Signal<String>,
    teksilo_core::widget_id::WidgetId,
) {
    let text = Signal::new(initial.to_string());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text.clone()).placeholder(lit!("Type here...")));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    (tree, text, id)
}

fn tick(tree: &mut WidgetTree) {
    tree.request_frame();
    tree.tick_animations(std::time::Duration::from_millis(16));
    tree.layout(SizeProposal::exact(300.0, 40.0));
}

#[test]
fn constructs_and_lays_out() {
    let (tree, text, id) = setup("");
    assert_eq!(text.get(), "");
    let bounds = tree.bounds(id);
    assert!(bounds.width > 0.0, "widget should have non-zero width");
    assert!(bounds.height > 0.0, "widget should have non-zero height");
}

#[test]
fn initial_text_propagates() {
    let (_tree, text, _id) = setup("Hello");
    assert_eq!(text.get(), "Hello");
}

// ── char_filter ────────────────────────────────────────────────────

/// Focus the inner focusable descendant of the outer TextInput.
/// `TextInput` is a composite — its own root is `GenericContainer`
/// and not focusable. The inner `TextInputField` is what the
/// framework actually focuses, so tests must descend to it.
fn focus_field(tree: &mut WidgetTree, outer: teksilo_core::widget_id::WidgetId) {
    let field = tree
        .first_focusable_descendant(outer)
        .expect("TextInput should expose a focusable inner field");
    tree.focus(field);
}

#[test]
fn char_filter_rejects_disallowed_keystrokes() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text.clone()).char_filter(|c| c.is_ascii_digit()));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    focus_field(&mut tree, id);

    // Type "4a2" — the 'a' must be dropped, "42" must remain.
    tree.type_text(id, "4a2");
    tick(&mut tree);
    tick(&mut tree); // second tick: flush pending_chars → text_signal
    assert_eq!(text.get(), "42", "char_filter must reject non-digits");
}

#[test]
fn char_filter_admits_allowed_keystrokes() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TextInput::new(text.clone()).char_filter(|c| c.is_ascii_digit() || c == '.' || c == '-'),
    );
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    focus_field(&mut tree, id);
    tree.type_text(id, "-3.14");
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "-3.14");
}

#[test]
fn char_filter_composes_with_max_length() {
    // max_length is enforced per keystroke against the committed
    // document length (see `keyboard.rs`), so this test ticks after
    // each character to match real-world typing cadence.
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TextInput::new(text.clone())
            .char_filter(|c| c.is_ascii_digit())
            .max_length(3),
    );
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    focus_field(&mut tree, id);
    for ch in "1a2b3c4d5".chars() {
        tree.type_text(id, &ch.to_string());
        tick(&mut tree);
        tick(&mut tree);
    }
    // Filter strips letters → "12345". max_length caps at 3 → "123".
    assert_eq!(text.get(), "123");
}

// ── on_blur ────────────────────────────────────────────────────────

#[test]
fn on_blur_fires_when_focus_is_lost() {
    use std::cell::Cell;
    use std::rc::Rc;
    let text = Signal::new("hello".to_string());
    let fired = Rc::new(Cell::new(0u32));
    let fired_c = fired.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text).on_blur_fn(move |_| fired_c.set(fired_c.get() + 1)));
    // A focusable sibling button we can park focus on to force blur.
    let sink = tree.add(crate::button::Button::new(lit!("sink")).on_activate_fn(|_| {}));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);

    focus_field(&mut tree, id);
    tick(&mut tree);
    assert_eq!(fired.get(), 0, "on_blur must not fire on focus gain");

    // Blur by moving focus to a sibling widget.
    tree.focus(tree.first_focusable_descendant(sink).unwrap());
    tick(&mut tree);
    assert_eq!(
        fired.get(),
        1,
        "on_blur must fire exactly once on focus loss"
    );
}

#[test]
fn on_blur_and_on_submit_coexist() {
    use std::cell::Cell;
    use std::rc::Rc;
    let text = Signal::new(String::new());
    let blurred = Rc::new(Cell::new(false));
    let submitted = Rc::new(Cell::new(false));
    let b = blurred.clone();
    let s = submitted.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TextInput::new(text)
            .on_submit_fn(move |_| s.set(true))
            .on_blur_fn(move |_| b.set(true)),
    );
    let sink = tree.add(crate::button::Button::new(lit!("sink")).on_activate_fn(|_| {}));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);

    focus_field(&mut tree, id);
    tree.press_key(Key::Enter, Modifiers::NONE);
    tick(&mut tree);
    assert!(submitted.get(), "Enter must fire on_submit");
    assert!(!blurred.get(), "Enter alone must not fire on_blur");

    tree.focus(tree.first_focusable_descendant(sink).unwrap());
    tick(&mut tree);
    assert!(blurred.get(), "Focus loss must fire on_blur");
}

/// A row: the field, a button that takes focus from a click (`sink`) and
/// one that does not (`tool`, a toolbar button), placed first so that the
/// 300-wide layout of [`tick`] keeps it in view. Returns the tree, the
/// field's focusable node, `sink` and `tool`'s centre.
fn row_with_a_tool(
    input: TextInput,
) -> (
    WidgetTree,
    teksilo_core::widget_id::WidgetId,
    teksilo_core::widget_id::WidgetId,
    teksilo_canvas::Point,
) {
    use teksilo_core::widget_builder::WidgetBuilder;
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let input = tree.add(input);
    let sink = tree.add(crate::button::Button::new(lit!("sink")).on_activate_fn(|_| {}));
    let tool = tree.add(
        crate::button::Button::new(lit!("tool"))
            .on_activate_fn(|_| {})
            .focus_on_click(false),
    );
    tree.add(
        crate::primitives::HStack::new()
            .child(tool)
            .child(sink)
            .child(input),
    );
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    let field = tree.first_focusable_descendant(input).unwrap();
    let sink = tree.first_focusable_descendant(sink).unwrap();
    let b = tree.bounds(tool);
    let at = teksilo_canvas::Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0);
    (tree, field, sink, at)
}

/// A click on a control that takes no focus commits the field (here its
/// validator runs) without calling the app's `on_blur_fn`, which runs only
/// when focus really leaves, once; and that blur does not commit again what
/// the click committed. Typing again makes the next blur commit.
#[test]
fn a_commit_before_a_command_is_not_a_blur() {
    use std::cell::Cell;
    use std::rc::Rc;
    use teksilo_tokens::PointerKind;
    let (blurs, commits) = (Rc::new(Cell::new(0u32)), Rc::new(Cell::new(0u32)));
    let input = TextInput::new(Signal::new(String::new()))
        .on_blur_fn({
            let blurs = blurs.clone();
            move |_| blurs.set(blurs.get() + 1)
        })
        .validator({
            let commits = commits.clone();
            move |_| {
                commits.set(commits.get() + 1);
                crate::primitives::text_input_field::ValidationOutcome::Valid
            }
        });
    let (mut tree, field, sink, tool) = row_with_a_tool(input);
    tree.focus(field);
    tree.type_text(field, "a");
    tick(&mut tree);

    tree.tap_with(PointerKind::Mouse, tool);
    tick(&mut tree);
    assert_eq!(tree.focused(), Some(field), "the click takes no focus");
    assert_eq!(commits.get(), 1, "the click commits the field");
    assert_eq!(blurs.get(), 0, "and is no blur to the app");

    tree.focus(sink);
    tick(&mut tree);
    assert_eq!(blurs.get(), 1, "the real blur reaches the app once");
    assert_eq!(commits.get(), 1, "and commits nothing twice");

    tree.focus(field);
    tree.type_text(field, "b");
    tree.focus(sink);
    tick(&mut tree);
    assert_eq!(
        (commits.get(), blurs.get()),
        (2, 2),
        "an edit commits again"
    );
}

// ── suffix ─────────────────────────────────────────────────────────

#[test]
fn suffix_layout_stays_single_line() {
    let text = Signal::new("123".to_string());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text).suffix(" kg"));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    // Height must still match the theme's field height (no wrap
    // added by the suffix).
    let bounds = tree.bounds(id);
    assert!(
        bounds.height > 0.0 && bounds.height < 80.0,
        "single-line field with suffix should stay under 80 px tall (got {})",
        bounds.height
    );
}

// ── IME (input-method) composition ──────────────────────────────────

use teksilo_core::event::WidgetEvent;
use teksilo_core::ime::ImeContext;

#[test]
fn ime_composition_then_commit_inserts_finalised_text() {
    let (mut tree, text, id) = setup("");
    focus_field(&mut tree, id);

    // Two intermediate compositions, then a commit.
    tree.dispatch_event(WidgetEvent::ime_composition("ni".to_string(), Some(2..2)));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "ni", "preedit shows tentatively in the value");

    tree.dispatch_event(WidgetEvent::ime_composition(
        "nihao".to_string(),
        Some(5..5),
    ));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "nihao");

    // winit clears the preedit just before the commit.
    tree.dispatch_event(WidgetEvent::ime_composition(String::new(), None));
    tree.dispatch_event(WidgetEvent::ime_commit("你好"));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(
        text.get(),
        "你好",
        "commit replaces the preedit with the final text"
    );
}

#[test]
fn ime_composition_cancelled_leaves_field_clean() {
    let (mut tree, text, id) = setup("");
    focus_field(&mut tree, id);
    tree.dispatch_event(WidgetEvent::ime_composition("ni".to_string(), Some(2..2)));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "ni");

    // Cancel: empty composition, no commit.
    tree.dispatch_event(WidgetEvent::ime_composition(String::new(), None));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "", "cancelled preedit is removed entirely");
}

#[test]
fn empty_ime_composition_flood_is_inert() {
    // Some Linux IME backends (ibus / fcitx via winit) flood empty
    // `Ime::Preedit("")` events while a field is focused. With no active preedit
    // each is a genuine no-op: it must not alter the document, and (per the
    // widget-level short-circuit) must not churn an undo block or re-report the
    // IME area every event. The field must remain fully usable afterwards.
    let (mut tree, text, id) = setup("ab");
    focus_field(&mut tree, id);

    for _ in 0..20 {
        tree.dispatch_event(WidgetEvent::ime_composition(String::new(), None));
        tick(&mut tree);
    }
    assert_eq!(
        text.get(),
        "ab",
        "empty IME flood must not alter the document"
    );

    // Still functional: a real composition + commit lands text.
    tree.dispatch_event(WidgetEvent::ime_composition("c".to_string(), Some(1..1)));
    tick(&mut tree);
    tree.dispatch_event(WidgetEvent::ime_commit("c"));
    tick(&mut tree);
    assert!(
        text.get().contains('c'),
        "field must still accept IME input after the flood; got {:?}",
        text.get()
    );
}

#[test]
fn ime_preedit_kept_on_focus_loss() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text.clone()));
    let sink = tree.add(crate::button::Button::new(lit!("sink")).on_activate_fn(|_| {}));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    focus_field(&mut tree, id);

    tree.dispatch_event(WidgetEvent::ime_composition("ni".to_string(), Some(2..2)));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "ni");

    // Move focus away: the composition's text stays, as a native field keeps
    // it, and a late empty update reaching the newly focused button is inert.
    tree.focus(tree.first_focusable_descendant(sink).unwrap());
    tree.dispatch_event(WidgetEvent::ime_composition(String::new(), None));
    tree.dispatch_event(WidgetEvent::ime_commit(""));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(text.get(), "ni", "blur keeps the in-progress composition");
}

#[test]
fn ime_commit_respects_char_filter() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text.clone()).char_filter(|c| c.is_ascii_digit()));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    focus_field(&mut tree, id);

    tree.dispatch_event(WidgetEvent::ime_commit("4a2"));
    tick(&mut tree);
    tick(&mut tree);
    assert_eq!(
        text.get(),
        "42",
        "commit goes through the char_filter like typed input"
    );
}

#[test]
fn focused_text_field_is_an_ime_text_surface() {
    let (mut tree, _text, id) = setup("");
    focus_field(&mut tree, id);
    assert_eq!(
        tree.ime_context_for_focused(),
        Some(ImeContext::text()),
        "a focused plain text field declares a Normal IME surface"
    );
}

#[test]
fn focused_button_is_not_an_ime_surface() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let btn = tree.add(crate::button::Button::new(lit!("ok")).on_activate_fn(|_| {}));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    tick(&mut tree);
    tree.focus(tree.first_focusable_descendant(btn).unwrap());
    assert_eq!(
        tree.ime_context_for_focused(),
        None,
        "a non-text widget must not enable the OS IME"
    );
}

#[test]
fn replace_selected_text_inserts_at_caret() {
    // The AT-SPI (Linux) / UIA (Windows) braille-keyboard & dictation
    // insertion path. We advertise `Action::ReplaceSelectedText`, so it
    // must insert at the caret, replacing any active selection — NOT
    // wipe the whole field like `SetValue`.
    use teksilo_core::accesskit::{Action, ActionData};
    use teksilo_core::event::WidgetEvent;

    let (mut tree, text, id) = setup("hi");
    let field = tree
        .first_focusable_descendant(id)
        .expect("inner field is focusable");
    tree.focus(field);

    // Collapse the caret to the end (focus selects-all on keyboard focus).
    tree.dispatch_event(WidgetEvent::AccessAction {
        action: Action::SetTextSelection,
        target: Some(field),
        target_node: teksilo_core::accessibility::widget_id_to_node_id(field),
        data: Some(ActionData::SetTextSelection(
            teksilo_core::accesskit::TextSelection {
                anchor: teksilo_core::accesskit::TextPosition {
                    node: teksilo_core::accessibility::widget_id_to_node_id(field),
                    character_index: 2,
                },
                focus: teksilo_core::accesskit::TextPosition {
                    node: teksilo_core::accessibility::widget_id_to_node_id(field),
                    character_index: 2,
                },
            },
        )),
    });
    tick(&mut tree);

    tree.dispatch_event(WidgetEvent::AccessAction {
        action: Action::ReplaceSelectedText,
        target: Some(field),
        target_node: teksilo_core::accessibility::widget_id_to_node_id(field),
        data: Some(ActionData::Value("!".into())),
    });
    tick(&mut tree);

    assert_eq!(
        text.get(),
        "hi!",
        "ReplaceSelectedText inserts at the caret, it does not replace the document"
    );
}

#[test]
fn focused_field_emits_a_text_run_child_for_voiceover_echo() {
    // Regression: VoiceOver echoes typed characters only when the macOS
    // adapter fires `AXSelectedTextChanged`, which accesskit_consumer
    // gates on `supports_text_ranges()` — and that requires a child
    // `Role::TextRun`, NOT `character_lengths` hosted on the input node
    // itself. A childless input reads its value once on focus but stays
    // silent while typing. Lock in the TextRun child + its value /
    // character_lengths, and that the selection targets that child.
    use teksilo_core::accesskit::Role;

    let (mut tree, text, id) = setup("");
    focus_field(&mut tree, id);
    // café — the final char is 2 UTF-8 bytes, so character_lengths must
    // be per-char byte counts [1,1,1,2] and the caret a *character*
    // index (4), not a byte offset.
    text.set("café".to_string());
    tick(&mut tree);
    tick(&mut tree);

    let update = tree.sync_accessibility();

    let (input_id, input) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextInput)
        .expect("a Role::TextInput node is present");

    // The input node must have a TextRun child (the thing that makes
    // `supports_text_ranges()` true).
    let (run_id, run) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextRun)
        .expect("focused field must emit a Role::TextRun child");
    assert!(
        input.children().contains(run_id),
        "the TextRun must be a direct child of the input node"
    );
    assert_eq!(run.value(), Some("café"), "TextRun carries the value");
    assert_eq!(
        run.character_lengths(),
        &[1u8, 1, 1, 2],
        "character_lengths are per-char UTF-8 byte counts"
    );

    // The caret/selection must reference the TextRun child, with a
    // character index (4), so AT range queries resolve.
    let sel = input
        .text_selection()
        .expect("focused field exposes a text selection");
    assert_eq!(
        sel.focus.node, *run_id,
        "selection targets the TextRun child, not the input node"
    );
    assert_eq!(
        sel.focus.character_index, 4,
        "caret is a character index past 'café' (not byte offset 5)"
    );
    let _ = input_id;
}

#[test]
fn empty_focused_field_still_emits_a_text_run() {
    // The run must exist even when empty: the change-diff's *old* node
    // (empty field) has to `supports_text_ranges()` too, or the very
    // first keystroke won't fire `AXSelectedTextChanged`.
    use teksilo_core::accesskit::Role;

    let (mut tree, _text, id) = setup("");
    focus_field(&mut tree, id);
    tick(&mut tree);

    let update = tree.sync_accessibility();
    assert!(
        update.nodes.iter().any(|(_, n)| n.role() == Role::TextRun),
        "an empty focused field must still emit a TextRun child"
    );
}

#[test]
fn composing_field_exposes_the_composition_as_an_at_selection() {
    let (mut tree, _text, id) = setup("");
    focus_field(&mut tree, id);
    tree.dispatch_event(WidgetEvent::ime_composition(
        "nihao".to_string(),
        Some(5..5),
    ));
    tick(&mut tree);
    tick(&mut tree);

    let update = tree.sync_accessibility();
    let (_, node) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == teksilo_core::accesskit::Role::TextInput)
        .expect("a text-input node is present");
    assert_eq!(
        node.value(),
        Some("nihao"),
        "composing text is in the value"
    );
    let sel = node
        .text_selection()
        .expect("composing field exposes a text selection");
    assert_ne!(
        sel.anchor.character_index, sel.focus.character_index,
        "the composition is exposed as a non-empty selection so AT tracks it"
    );
}

#[test]
fn input_purpose_sets_specialised_at_role() {
    // WCAG 1.3.5 (audit G10): a field declared with an email purpose exposes
    // Role::EmailInput to assistive tech instead of a generic TextInput.
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(TextInput::new(text).input_purpose(crate::primitives::InputPurpose::Email));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let update = tree.sync_accessibility();
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, n)| n.role() == teksilo_core::accesskit::Role::EmailInput),
        "input_purpose(Email) must emit a Role::EmailInput node"
    );
}

// ── placeholder layout ─────────────────────────────────────────────

/// Find the placeholder `TextWidget`. Structurally it is the only
/// `TextWidget` whose parent is the align-mode `Expand` overlay in the
/// field's `ZStack` (the validation strip's `TextWidget` is parented by
/// `ValidationStrip`).
fn placeholder_text_widget(
    tree: &WidgetTree,
    root: teksilo_core::widget_id::WidgetId,
) -> teksilo_core::widget_id::WidgetId {
    fn walk(
        tree: &WidgetTree,
        id: teksilo_core::widget_id::WidgetId,
        found: &mut Vec<teksilo_core::widget_id::WidgetId>,
    ) {
        let is_text = tree
            .widget_type_name(id)
            .is_some_and(|n| n.ends_with("::TextWidget"));
        let parent_is_expand = tree
            .parent(id)
            .and_then(|p| tree.widget_type_name(p))
            .is_some_and(|n| n.ends_with("::Expand"));
        if is_text && parent_is_expand {
            found.push(id);
        }
        for c in tree.children(id) {
            walk(tree, c, found);
        }
    }
    let mut found = Vec::new();
    walk(tree, root, &mut found);
    assert_eq!(
        found.len(),
        1,
        "expected exactly one Expand-parented TextWidget (the placeholder)"
    );
    found[0]
}

/// Regression: a placeholder wider than the field must be capped at the
/// text column's bounds so paint-time trailing-ellipsis truncation kicks
/// in (`draw_text` truncates at `bounds.width`), instead of the
/// placeholder painting its full untruncated line past the field frame.
#[test]
fn placeholder_is_capped_at_field_width_for_ellipsis() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text).placeholder(lit!("A rather long placeholder sentence")));
    // 34 chars × 8 px (mock backend) = 272 px natural — far wider than
    // the 120 px field.
    tree.layout(SizeProposal::exact(120.0, 40.0));

    let ph = placeholder_text_widget(&tree, id);
    let pb = tree.bounds(ph);
    let ob = tree.bounds(id);
    assert!(
        pb.x >= ob.x - 0.01 && pb.x + pb.width <= ob.x + ob.width + 0.01,
        "placeholder must stay inside the field ({pb:?} vs {ob:?})"
    );
    assert!(
        pb.width < 272.0 - 0.01,
        "placeholder width must be capped below its natural line width, got {}",
        pb.width
    );
}

/// Regression: a short placeholder is pinned to the leading edge (where
/// the typed text starts), vertically centered — not centered
/// horizontally in the column.
#[test]
fn placeholder_is_leading_aligned() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(text).placeholder(lit!("Short hint")));
    tree.layout(SizeProposal::exact(400.0, 40.0));

    let ph = placeholder_text_widget(&tree, id);
    let pb = tree.bounds(ph);
    let column = tree.bounds(tree.parent(ph).expect("placeholder has a parent"));
    assert!(
        (pb.x - column.x).abs() < 0.01,
        "placeholder must sit at the column's leading edge (x={}, column.x={})",
        pb.x,
        column.x
    );
    assert!(
        pb.width < column.width / 2.0,
        "precondition: placeholder is much narrower than the column"
    );
    let ph_mid = pb.y + pb.height / 2.0;
    let col_mid = column.y + column.height / 2.0;
    assert!(
        (ph_mid - col_mid).abs() < 0.5,
        "placeholder stays on the column's vertical midline"
    );
}

/// The set of actions the field **advertises** to assistive technology.
///
/// An AT client acts on what a node advertises, not on what the widget can in
/// fact do: `accesskit_consumer` filters by `supports_action`, VoiceOver's
/// rotor and Narrator's scan build their verb lists from it, and an action
/// that is serviced but never advertised is an action no screen reader will
/// ever invoke. So the advertisement is a contract in its own right, and it
/// was not covered — deleting any of the `builder.add_action(...)` lines in
/// `primitives/text_input_field/widget_impl.rs` left the whole suite green,
/// because every existing test drives the *handler* directly.
///
/// Asserted once here on the primitive's node rather than four times over the
/// widgets built on it: `TextInput`, `PasswordField`, `SpinBox` and
/// `SearchField` all embed the same `TextInputField` and emit this node from
/// the same `accessibility()`. The two conditional pairs get their own case
/// below, since it is those conditions the set turns on.
#[test]
fn the_field_advertises_the_actions_an_assistive_client_may_invoke() {
    use teksilo_core::accesskit::Action;

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(TextInput::new(Signal::new("hello".to_string())));
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let field = tree
        .find_by_role(teksilo_core::accesskit::Role::TextInput)
        .expect("the composite builds a Role::TextInput field");
    let actions = tree.accessibility_node(field).actions().to_vec();

    for action in [
        Action::Focus,
        Action::SetValue,
        Action::ReplaceSelectedText,
        Action::SetTextSelection,
    ] {
        assert!(
            actions.contains(&action),
            "an editable field must advertise {action:?}; it advertises {actions:?}",
        );
    }

    // `ScrollIntoView` is deliberately absent, and this is the assertion that
    // keeps the omission a decision rather than a drift. `RichTextEditor` and
    // `CodeEditor` do advertise it, being scrollable surfaces — though only
    // `RichTextEditor` services it; `CodeEditor` and `LogView` advertise it and
    // answer `Ignored`, an open defect recorded in `docs/a11y/a11y_issues.md`
    // — whereas `handle_access_action` in `primitives/text_input_field.rs`
    // answers `Ignored` to it, and advertising an action nothing performs is
    // worse for a client than not advertising it: the verb appears in the
    // rotor and does nothing when chosen.
    assert!(
        !actions.contains(&Action::ScrollIntoView),
        "a field that does not service ScrollIntoView must not advertise it",
    );
}

/// The two conditional pairs, each at the condition that removes it.
///
/// A read-only field cannot be written, so `SetValue` and
/// `ReplaceSelectedText` come off — advertising them would offer a client a
/// dictation target that silently drops what it inserts. A `NoEcho` password
/// field hides even its length, so `SetTextSelection` comes off with it: its
/// runs are always empty, and there are no character positions for a client
/// to select between. A masked field publishes one mask character per
/// character, so its caret can be placed and the action stays.
#[test]
fn a_read_only_or_protected_field_withdraws_the_actions_it_cannot_service() {
    use teksilo_core::accesskit::Action;

    let read_only = {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        tree.add(TextInput::new(Signal::new("hello".to_string())).read_only(true));
        tree.layout(SizeProposal::exact(300.0, 40.0));
        let field = tree
            .find_by_role(teksilo_core::accesskit::Role::TextInput)
            .expect("a read-only TextInput is still a Role::TextInput");
        tree.accessibility_node(field).actions().to_vec()
    };
    assert!(
        read_only.contains(&Action::Focus),
        "a read-only field is still focusable; it advertises {read_only:?}",
    );
    assert!(
        !read_only.contains(&Action::SetValue) && !read_only.contains(&Action::ReplaceSelectedText),
        "a read-only field must not advertise a write; it advertises {read_only:?}",
    );
    assert!(
        read_only.contains(&Action::SetTextSelection),
        "but its caret model is still published, so selecting stays on offer",
    );

    let password_actions = |echo: crate::primitives::EchoMode| {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        tree.add(
            crate::password_field::PasswordField::new(Signal::new("hunter2".to_string()))
                .echo_mode(echo),
        );
        tree.layout(SizeProposal::exact(300.0, 40.0));
        let field = tree
            .find_by_role(teksilo_core::accesskit::Role::PasswordInput)
            .expect("a PasswordField builds a Role::PasswordInput field");
        tree.accessibility_node(field).actions().to_vec()
    };
    let no_echo = password_actions(crate::primitives::EchoMode::NoEcho);
    assert!(
        !no_echo.contains(&Action::SetTextSelection),
        "a NoEcho field publishes no character positions, so it must not offer \
         a selection action; it advertises {no_echo:?}",
    );
    let masked = password_actions(crate::primitives::EchoMode::Masked);
    assert!(
        masked.contains(&Action::SetTextSelection),
        "a masked field publishes its mask's positions, so selecting stays on \
         offer; it advertises {masked:?}",
    );
}

/// `TextInput::label` must name the node a screen reader can actually see.
///
/// The composite's outer node is a `Role::GenericContainer`, and
/// `accesskit_consumer::common_filter` drops that role from the filtered tree
/// unconditionally — so a name written there is announced by nothing on any
/// platform. The name belongs on the inner `TextInputField`, which carries
/// `Role::TextInput` and holds focus.
#[test]
fn label_names_the_text_input_node_not_the_filtered_container() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(TextInput::new(Signal::new(String::new())).label(lit!("Search")));
    tree.layout(SizeProposal::exact(300.0, 40.0));

    let field = tree
        .find_by_role(teksilo_core::accesskit::Role::TextInput)
        .expect("the composite builds a Role::TextInput field");
    assert_eq!(
        tree.accessibility_node(field).name().map(str::to_owned),
        Some("Search".to_string()),
        "the labelled name must sit on the field, which survives the AT filter"
    );

    // And the outer container stays anonymous — naming a filtered role is
    // what made the label invisible in the first place.
    let outer = tree.accessibility_node(id);
    assert_eq!(
        outer.role(),
        teksilo_core::accesskit::Role::GenericContainer
    );
    assert_eq!(outer.name(), None);
}

/// The handle names the node that actually takes focus.
///
/// A host with several fields has to say *which* one focus starts on, and the
/// id `ctx.add` hands back is the composite's — a `Role::GenericContainer`
/// that is not focusable and is dropped from the filtered accessibility tree.
/// Focusing it would put focus nowhere.
#[test]
fn the_field_handle_names_the_node_that_takes_focus() {
    let input = TextInput::new(Signal::new(String::new())).label(lit!("Title"));
    let handle = input.field_id();
    assert_eq!(handle.get(), None, "empty until build runs");

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let outer = tree.add(input);
    tree.layout(SizeProposal::exact(300.0, 40.0));

    let field = handle.get().expect("build fills the handle");
    assert_ne!(field, outer, "the field is not the composite");
    assert_eq!(
        tree.accessibility_node(field).role(),
        teksilo_core::accesskit::Role::TextInput,
        "the handle names the field, which is the node that survives the filter"
    );

    // And focus can actually arrive there. Read off the traversal graph, not by
    // focusing the field and reading focus back: `WidgetTree::focus` carries no
    // focusable guard, so that assertion holds for the composite's own id too —
    // the very thing this test exists to distinguish.
    let stops = tree.tab_stops_within(outer);
    assert_eq!(
        stops,
        vec![field],
        "the field is the composite's only Tab stop, which is why it is the id \
         a host must be handed; got {stops:?}"
    );
}

/// A `TextInput` names no initial focus of its own.
///
/// A plain window focuses only what a widget in its tree names through
/// `initial_focus_hint`, and the lookup walks every descendant. A stock field
/// that answered it would put the caret in every window that holds one,
/// which the window never asked for. A host that wants to start in the field
/// names it: `field_id()` in its own hint, or a modal's focus target.
#[test]
fn a_text_input_does_not_claim_a_windows_initial_focus() {
    let input = TextInput::new(Signal::new(String::new())).label(lit!("Title"));
    let handle = input.field_id();

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let root = tree.add(
        crate::primitives::VStack::new()
            .child(crate::button::Button::new(lit!("First")))
            .child(input),
    );
    tree.layout(SizeProposal::exact(300.0, 200.0));

    assert!(handle.get().is_some(), "precondition: the field is built");
    assert_eq!(
        tree.widget_initial_focus_hint(root),
        None,
        "a text field in the tree must leave a plain window with nothing focused"
    );
}

// ---------------------------------------------------------------------------
// Touch: the clear affordance
// ---------------------------------------------------------------------------

/// The clear affordance is 16 dp of paint inside a field that takes presses of
/// its own for the caret, so neither the miss-only slop pass (defeated by a
/// bubble owner at distance zero) nor a bigger `MinSize` (pinned by the slot
/// that reserves the row's space) can reach it. It earns its 24 dp from the
/// pointer side: a finger 3 dp beside it still clears the field.
#[test]
fn a_finger_just_outside_the_clear_button_still_clears() {
    use teksilo_canvas::Point;
    use teksilo_core::pointer::PointerPhase;
    use teksilo_widgets_testkit::press_test_support::{finger, touch};

    let text = Signal::new("hello".to_string());
    let row_taps = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let (mut tree, field) = field_in_a_tappable_row(text.clone(), row_taps.clone());

    let clear = clear_slot(&tree, field).expect("the clear slot is in the row");
    assert!(
        clear.width < 24.0,
        "the slot is meant to stay at 16 dp, got {clear:?}"
    );
    // 3 dp above the affordance: inside the field's frame, outside the 16 dp
    // slot, inside the 24 dp target the outset earns it.
    let at = Point::new(clear.center().x, clear.y - 3.0);
    let id = finger();
    tree.dispatch_pointer(touch(id, PointerPhase::Down, at, 0));
    tree.dispatch_pointer(touch(id, PointerPhase::Up, at, 30));
    assert_eq!(
        text.get(),
        "",
        "the clear affordance's outset did not take the press"
    );
    assert_eq!(row_taps.get(), 0, "and the row must not have taken it too");
}

/// …and a mouse there does not: an exact hot-spot 3 dp outside the affordance
/// is a click in the text field, exactly as it was before the touch programme.
#[test]
fn a_mouse_just_outside_the_clear_button_does_not_clear() {
    use teksilo_canvas::Point;
    use teksilo_core::event::PointerButton;

    let text = Signal::new("hello".to_string());
    let row_taps = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let (mut tree, field) = field_in_a_tappable_row(text.clone(), row_taps.clone());

    let clear = clear_slot(&tree, field).expect("the clear slot is in the row");
    let at = Point::new(clear.center().x, clear.y - 3.0);
    tree.pointer_down_button(at, PointerButton::Primary);
    tree.pointer_up_button(at, PointerButton::Primary);
    assert_eq!(text.get(), "hello");
    assert_eq!(row_taps.get(), 1, "the press belongs to the row");
}

/// An empty field's slot still reserves its room, so the row does not jump when
/// the affordance appears — and it withdraws its outset, so an invisible
/// affordance never swallows a press meant for the field.
#[test]
fn an_empty_fields_clear_slot_reserves_room_but_claims_nothing() {
    use teksilo_canvas::Point;
    use teksilo_core::pointer::PointerPhase;
    use teksilo_widgets_testkit::press_test_support::{finger, touch};

    let text = Signal::new(String::new());
    let row_taps = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let (mut tree, field) = field_in_a_tappable_row(text.clone(), row_taps.clone());
    let clear = clear_slot(&tree, field).expect("the slot is still laid out");
    assert!(clear.width > 0.0, "an empty field still reserves the slot");

    let at = Point::new(clear.center().x, clear.y - 3.0);
    let id = finger();
    tree.dispatch_pointer(touch(id, PointerPhase::Down, at, 0));
    tree.dispatch_pointer(touch(id, PointerPhase::Up, at, 30));
    assert_eq!(text.get(), "", "nothing to clear, and nothing crashed");
    // …and the withdrawn outset is what lets the press through: a widened slot
    // that then refuses it would be a hole punched in the row behind it.
    assert_eq!(
        row_taps.get(),
        1,
        "the inactive slot kept the outset and swallowed the row's press",
    );
}

/// The clear handler's own emptiness guard, pressed where it can be reached.
///
/// The slot keeps its 16 dp of room while the field is empty — that is what
/// stops the row jumping when the affordance appears — and the node that
/// reserves that room is the same node that carries `on_tap`. Only the glyph
/// inside it goes dormant. So the handler *is* reachable on an empty field, by
/// the obvious gesture of pressing where the clear button will be, and without
/// the guard it answers by writing `String::new()` into the bound text signal.
///
/// The value does not change, so nothing on screen moves; what moves is the
/// signal's observers. Every consumer of a `TextInput`'s text — a validation
/// pass, a live search, a dirty flag on a settings page, the field's own
/// external→internal effect — is told the text changed because a finger landed
/// on a control that was showing nothing.
///
/// The neighbouring test presses 3 dp *above* the slot, which is the outset
/// question, not this one: it never reaches the handler at all.
#[test]
fn pressing_an_empty_fields_clear_slot_notifies_nobody() {
    use teksilo_core::pointer::PointerPhase;
    use teksilo_widgets_testkit::press_test_support::{finger, touch};

    let text = Signal::new(String::new());
    let notifications = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let counter = notifications.clone();
    let _observer = text.observe(move |_| counter.set(counter.get() + 1));

    let row_taps = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let (mut tree, field) = field_in_a_tappable_row(text.clone(), row_taps.clone());
    let clear = clear_slot(&tree, field).expect("the slot is still laid out");

    // Dead centre of the slot — not beside it. Nothing here is a near miss.
    let at = clear.center();
    let id = finger();
    tree.dispatch_pointer(touch(id, PointerPhase::Down, at, 0));
    tree.dispatch_pointer(touch(id, PointerPhase::Up, at, 30));

    assert_eq!(text.get(), "", "there was nothing to clear");
    assert_eq!(
        notifications.get(),
        0,
        "pressing the empty field's clear slot wrote to the text signal",
    );
}

/// A field with a clear affordance, inside a settings row that takes taps of
/// its own — the shape the census names as the reason the miss-only slop pass
/// cannot serve the affordance.
///
/// The row is what makes these two tests discriminate. The slop pass only wins
/// when the exact hit's bubble path carries no eligible handler, or when its
/// candidate is strictly closer than that path's owner; the row owns the press
/// at distance zero, and a near-miss does not beat zero. So the only mechanism
/// left that can carry a press beside the affordance onto it is the slot's own
/// `HitTarget::hit_outset` — with a bare field, the slop pass served the press
/// either way and the test could not tell the two apart.
fn field_in_a_tappable_row(
    text: Signal<String>,
    row_taps: std::rc::Rc<std::cell::Cell<u32>>,
) -> (WidgetTree, teksilo_core::widget_id::WidgetId) {
    use teksilo_core::widget_builder::WidgetBuilder;

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let field = tree.add(TextInput::new(text).show_clear_button(true));
    let row = tree.add(
        crate::primitives::HStack::new()
            .child(field)
            .on_tap(move |_e, _c| row_taps.set(row_taps.get() + 1)),
    );
    let _ = row;
    tree.layout(SizeProposal::exact(240.0, 40.0));
    (tree, field)
}

/// The `HitTarget` slot that carries the clear affordance, by type.
fn clear_slot(
    tree: &WidgetTree,
    field: teksilo_core::widget_id::WidgetId,
) -> Option<teksilo_canvas::Rect> {
    let mut stack = vec![field];
    while let Some(id) = stack.pop() {
        if tree
            .widget_type_name(id)
            .is_some_and(|n| n.contains("HitTarget"))
        {
            return Some(tree.bounds(id));
        }
        stack.extend(tree.children(id).iter().copied());
    }
    None
}

// ── Height, text style and alignment ──────────────────────────────

/// The height of the framed field, without the validation strip below it:
/// the first child of the composite's root `VStack`.
fn frame_height(input: TextInput, density: Option<teksilo_tokens::TargetDensity>) -> f32 {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    if let Some(density) = density {
        tree.set_density(density);
    }
    // In a `VStack`, so the composite is laid out at the height it asks for.
    let id = tree.add(crate::primitives::VStack::new().child(input));
    tree.layout(SizeProposal::exact(300.0, 200.0));
    let input_id = tree.children(id)[0];
    let root = tree.children(input_id)[0];
    let frame = tree.children(root)[0];
    tree.bounds(frame).height
}

fn style(size: f32, line_height: f32) -> teksilo_tokens::TextStyle {
    teksilo_tokens::TextStyle {
        family: "Inter".to_string(),
        size,
        weight: teksilo_tokens::FontWeight::REGULAR,
        line_height,
        letter_spacing: 0.0,
    }
}

fn input() -> TextInput {
    TextInput::new(Signal::new(String::new()))
}

/// The default field is the IntUI control height, as it has always been.
#[test]
fn the_default_field_keeps_the_control_height() {
    assert_eq!(frame_height(input(), None), 28.0);
}

/// A text style sizes the field from its line: a small style gives a short
/// field — down to the density's target size, never under it — and a large
/// style a tall one.
#[test]
fn a_text_style_makes_a_short_or_a_tall_field() {
    // 11 × 1.3 + 2 × 4 padding = 22.3, floored at Compact's 24 dp target.
    assert_eq!(
        frame_height(input().text_style(style(11.0, 1.3)), None),
        24.0
    );
    // 20 × 1.4 + 2 × 4 = 36.
    let tall = frame_height(input().text_style(style(20.0, 1.4)), None);
    assert!((tall - 36.0).abs() < 0.01, "{tall}");
}

/// An explicit minimum is honoured as given: above the content it grows the
/// field, below the target size it lowers the floor.
#[test]
fn min_height_replaces_the_floor() {
    assert_eq!(frame_height(input().min_height(40.0), None), 40.0);
    let short = frame_height(input().text_style(style(11.0, 1.3)).min_height(20.0), None);
    assert!((short - 22.3).abs() < 0.01, "the line still fits: {short}");
}

/// Under the Touch density both the widget's floor and the style's are 44 dp;
/// an explicit minimum replaces both, or the style's would still hold.
#[test]
fn min_height_reaches_the_style_as_well_as_the_widget() {
    let touch = Some(teksilo_tokens::TargetDensity::Touch);
    assert_eq!(frame_height(input(), touch), 44.0);
    assert_eq!(frame_height(input().min_height(30.0), touch), 30.0);
}

/// The placeholder follows the alignment of the text it stands in for.
#[test]
fn a_centred_inputs_placeholder_is_centred() {
    let text = Signal::new(String::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TextInput::new(text)
            .placeholder(lit!("Short hint"))
            .text_alignment(teksilo_tokens::HAlignment::Center),
    );
    tree.layout(SizeProposal::exact(400.0, 40.0));

    let ph = placeholder_text_widget(&tree, id);
    let pb = tree.bounds(ph);
    let column = tree.bounds(tree.parent(ph).expect("placeholder has a parent"));
    let ph_mid = pb.x + pb.width / 2.0;
    let col_mid = column.x + column.width / 2.0;
    assert!((ph_mid - col_mid).abs() < 0.5, "{ph_mid} vs {col_mid}");
}

/// The placeholder is set in the text style, so the hint is the size of the
/// text that replaces it. Measured with the real typesetter: the mock backend
/// ignores the style.
#[test]
fn the_placeholder_takes_the_text_style() {
    let measure = |input: TextInput| {
        let typesetter = teksilo_text::SharedTypesetter::new_with_default_font();
        let mut tree = WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light())
            .with_text_backend(typesetter.as_text_backend());
        let id = tree.add(input.placeholder(lit!("Short hint")));
        tree.layout(SizeProposal::exact(400.0, 80.0));
        tree.bounds(placeholder_text_widget(&tree, id)).height
    };
    let body = measure(input());
    let large = measure(input().text_style(style(26.0, 1.4)));
    assert!(large > body * 1.5, "{large} vs {body}");
}

// ── A press in the frame, off the text line ───────────────────────

/// A `TextInput` with text, laid out and rendered (the engine lays out in
/// paint, so a tree that never renders hit-tests an empty document), with the
/// caret signal and the field's bounds.
fn pressable(
    text: &str,
    configure: impl FnOnce(TextInput) -> TextInput,
) -> (
    WidgetTree,
    Signal<usize>,
    teksilo_core::widget_id::WidgetId,
    teksilo_canvas::Rect,
) {
    let input = configure(TextInput::new(Signal::new(text.to_string())));
    let caret = input.caret_position();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(input);
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let _ = tree.render();
    let field = tree
        .first_focusable_descendant(id)
        .expect("the field is focusable");
    let bounds = tree.bounds(field);
    (tree, caret, field, bounds)
}

fn click(tree: &mut WidgetTree, at: teksilo_canvas::Point) {
    use teksilo_core::event::PointerButton;
    tree.pointer_down_button(at, PointerButton::Primary);
    tree.pointer_up_button(at, PointerButton::Primary);
}

/// The text line is 20 dp tall inside a 28 dp frame, and the 4 dp above and
/// below it belong to the frame as much as the line does. A native line edit
/// puts the caret where the pointer's x lands on its line, whatever the y.
#[test]
fn a_press_above_or_below_the_line_places_the_caret_at_the_x_position() {
    use teksilo_canvas::Point;

    let (mut tree, caret, field, bounds) = pressable("hello world", |i| i);
    // Where a click on the line puts the caret, for the x the others use.
    let x = bounds.x + 30.0;
    click(&mut tree, Point::new(x, bounds.y + bounds.height / 2.0));
    let on_the_line = caret.get();
    assert!(
        (1..11).contains(&on_the_line),
        "the reference click should land inside the text, got {on_the_line}"
    );

    for (label, y) in [
        ("above", bounds.y - 2.0),
        ("below", bounds.y + bounds.height + 2.0),
    ] {
        // Move the caret away first, so a press that does nothing shows.
        click(&mut tree, Point::new(bounds.x + 1.0, bounds.y + 5.0));
        assert_eq!(caret.get(), 0, "setup: the caret is at the start");
        click(&mut tree, Point::new(x, y));
        assert_eq!(
            caret.get(),
            on_the_line,
            "a press {label} the line did not place the caret at its x position"
        );
    }
    let _ = field;
}

/// The press takes focus too, when the field had none.
#[test]
fn a_press_in_the_padding_focuses_the_field() {
    use teksilo_canvas::Point;

    let (mut tree, caret, field, bounds) = pressable("hello world", |i| i);
    assert_ne!(tree.focused(), Some(field));
    click(&mut tree, Point::new(bounds.x + 30.0, bounds.y - 2.0));
    assert_eq!(tree.focused(), Some(field));
    assert!(caret.get() > 0);
}

/// A drag that starts in the padding selects as a drag from the line would.
#[test]
fn a_drag_from_the_padding_selects_text() {
    use teksilo_canvas::Point;
    use teksilo_core::event::PointerButton;

    let input = TextInput::new(Signal::new("hello world".to_string()));
    let handle = input.handle();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(input);
    tree.layout(SizeProposal::exact(300.0, 40.0));
    let _ = tree.render();
    let field = tree.first_focusable_descendant(id).expect("focusable");
    let bounds = tree.bounds(field);

    let from = Point::new(bounds.x + 1.0, bounds.y - 2.0);
    let to = Point::new(bounds.x + 60.0, bounds.y + bounds.height + 2.0);
    tree.pointer_down_button(from, PointerButton::Primary);
    tree.pointer_move(to);
    tree.pointer_up_button(to, PointerButton::Primary);
    assert!(handle.has_selection(), "the drag selected nothing");
}

/// The trailing clear button sits inside the frame and keeps its presses.
#[test]
fn a_press_on_the_clear_button_still_clears() {
    let text = Signal::new("hello".to_string());
    let row_taps = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let (mut tree, field) = field_in_a_tappable_row(text.clone(), row_taps.clone());
    let _ = tree.render();
    let clear = clear_slot(&tree, field).expect("the clear slot is in the row");
    click(&mut tree, clear.center());
    assert_eq!(text.get(), "");
    assert_eq!(row_taps.get(), 0);
}

/// Every `TextInputField` under `root`, by type name.
fn text_fields(
    tree: &WidgetTree,
    root: teksilo_core::widget_id::WidgetId,
) -> Vec<teksilo_core::widget_id::WidgetId> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if tree
            .widget_type_name(id)
            .is_some_and(|n| n.ends_with("TextInputField"))
        {
            found.push(id);
        }
        stack.extend(tree.children(id).iter().copied());
    }
    found
}

/// Each composite that frames a `TextInputField` in the 4 dp vertical padding
/// hands that padding to the field: a mouse press above or below the line
/// resolves to the field, which then takes it as a press on the line.
#[test]
fn every_framed_field_claims_the_padding_around_its_line() {
    use crate::{
        date_edit::DateEdit, date_range_edit::DateRangeEdit, date_time_edit::DateTimeEdit,
        file_picker_field::FilePickerField, hex_color_input::HexColorInput,
        password_field::PasswordField, search_field::SearchField, spin_box::SpinBox,
        time_edit::TimeEdit,
    };
    use teksilo_canvas::Point;

    fn check(name: &str, widget: impl Widget + 'static) {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let root = tree.add(widget);
        tree.layout(SizeProposal::exact(400.0, 60.0));
        let _ = tree.render();
        let fields = text_fields(&tree, root);
        assert!(!fields.is_empty(), "{name}: no text field was built");
        for field in fields {
            let b = tree.bounds(field);
            for (label, y) in [("above", b.y - 2.0), ("below", b.y + b.height + 2.0)] {
                let at = Point::new(b.x + b.width / 2.0, y);
                assert_eq!(
                    tree.hit_test(at),
                    Some(field),
                    "{name}: a press {label} the line does not reach the field"
                );
            }
        }
    }

    check("TextInput", TextInput::new(Signal::new("abc".to_string())));
    check(
        "SearchField",
        SearchField::new(Signal::new("abc".to_string())),
    );
    check(
        "FilePickerField",
        FilePickerField::new(Signal::new("abc".to_string())),
    );
    check(
        "PasswordField",
        PasswordField::new(Signal::new("abc".to_string())),
    );
    check("SpinBox", SpinBox::new(Signal::new(5_i32), 0, 10));
    check("DateEdit", DateEdit::new(Signal::new(None)));
    check("TimeEdit", TimeEdit::new(Signal::new(None)));
    check("DateRangeEdit", DateRangeEdit::new(Signal::new(None)));
    check("DateTimeEdit", DateTimeEdit::new(Signal::new(None)));
    check(
        "HexColorInput",
        HexColorInput::new(Signal::new(teksilo_tokens::Color::from_rgb(0.1, 0.2, 0.3))),
    );
}

/// A placeholder that says what the field's name says is not published:
/// a screen reader read "Filter the outline, Filter the outline…". One that
/// adds something stays.
#[test]
fn a_placeholder_repeating_the_name_is_not_read_again() {
    fn placeholder_of(label: &str, placeholder: &str) -> Option<String> {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let _ = tree.add(
            TextInput::new(Signal::new(String::new()))
                .label(teksilo_i18n::lit!(label.to_owned()))
                .placeholder(teksilo_i18n::lit!(placeholder.to_owned())),
        );
        tree.layout(SizeProposal::exact(300.0, 40.0));
        let update = tree.sync_accessibility();
        update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == teksilo_core::accesskit::Role::TextInput)
            .and_then(|(_, n)| n.placeholder().map(str::to_owned))
    }
    assert_eq!(
        placeholder_of("Filter the outline", "Filter the outline\u{2026}"),
        None
    );
    assert_eq!(
        placeholder_of("Deadline", "e.g. 2027-02-03").as_deref(),
        Some("e.g. 2027-02-03")
    );
}
