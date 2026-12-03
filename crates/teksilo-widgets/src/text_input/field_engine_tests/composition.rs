// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A composite built on the text field, through a click that ends a composition.

use std::cell::RefCell;
use std::rc::Rc;

use crate::primitives::text_input_field::TextInputField;
use teksilo_canvas::{Point, SizeProposal};
use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_text::CursorAffinity;
use teksilo_text::text_document::MoveMode;
use teksilo_widgets_testkit::ime_ops_test::ImeOps;

/// What KWin sends when a click ends a Hangul syllable in a `TextInput`: it
/// commits the syllable itself before the button (an empty update, then the
/// commit), and sends another empty update between the press and the
/// release. The syllable stays where it was composed and the next key goes
/// to the click.
#[test]
fn a_click_that_kwin_ends_a_syllable_with_puts_the_next_key_at_the_click() {
    let text = Signal::new("aaaaaaaaaa".to_string());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let root = tree.add(crate::text_input::TextInput::new(text.clone()));
    let size = SizeProposal::exact(300.0, 40.0);
    let frame = |tree: &mut WidgetTree| {
        tree.request_frame();
        tree.tick_animations(std::time::Duration::from_millis(16));
        tree.layout(size);
        let _ = tree.render();
    };
    frame(&mut tree);
    let field = tree.first_focusable_descendant(root).unwrap();
    tree.focus(field);
    frame(&mut tree);
    let state = tree
        .widget_as_any(field)
        .and_then(|w| w.downcast_ref::<TextInputField>())
        .map(|f| f.state().clone())
        .expect("a built TextInputField");
    {
        let st = state.borrow();
        st.cursor.set_position(10, MoveMode::MoveAnchor);
    }
    let mut ops = ImeOps::default();
    for preedit in ["\u{314E}", "\u{D558}", "\u{D55C}"] {
        tree.dispatch_event_with_ops(WidgetEvent::ime_composition(preedit, Some(3..3)), &mut ops);
        frame(&mut tree);
    }
    let at = {
        let st = state.borrow();
        let caret = st.engine.caret_rect(3, CursorAffinity::Downstream);
        Point::new(
            st.viewport_origin.x + caret[0] - st.scroll_x + 0.5,
            st.viewport_origin.y + st.text_offset_y + caret[1] + caret[3] / 2.0,
        )
    };
    tree.dispatch_event_with_ops(WidgetEvent::ime_composition("", None), &mut ops);
    tree.dispatch_event_with_ops(WidgetEvent::ime_commit("\u{D55C}"), &mut ops);
    tree.dispatch_event_with_ops(
        WidgetEvent::pointer_down(at, PointerButton::Primary, Modifiers::NONE),
        &mut ops,
    );
    tree.dispatch_event_with_ops(WidgetEvent::ime_composition("", Some(0..0)), &mut ops);
    tree.dispatch_event_with_ops(
        WidgetEvent::pointer_up(at, PointerButton::Primary, Modifiers::NONE),
        &mut ops,
    );
    frame(&mut tree);
    tree.type_text(field, "Y");
    frame(&mut tree);
    frame(&mut tree);
    assert_eq!(text.get(), "aaaYaaaaaaa\u{D55C}");
    assert_eq!(ops.finished, 0, "the composition was already over");
}

/// A click on a control that takes no focus (a toolbar button) ends the
/// composition first, its text kept, as a blur would, so the command it runs
/// sees the text the field shows and the input method lets the composition go.
#[test]
fn a_command_from_a_control_that_takes_no_focus_ends_the_composition_first() {
    use teksilo_core::widget_builder::WidgetBuilder;
    let text = Signal::new(String::new());
    let field = TextInputField::new(text.clone());
    let handle = field.handle();
    let seen = Rc::new(RefCell::new(None::<String>));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let tool = tree.add(
        crate::button::Button::new(teksilo_i18n::lit!("Search"))
            .on_activate_fn({
                let (handle, seen) = (handle.clone(), seen.clone());
                move |_| *seen.borrow_mut() = Some(handle.text())
            })
            .focus_on_click(false),
    );
    let field = tree.add(
        crate::primitives::FixedSize::new()
            .width(300.0)
            .child(field),
    );
    tree.add(crate::primitives::VStack::new().child(tool).child(field));
    tree.layout(SizeProposal::exact(400.0, 200.0));
    let _ = tree.render();
    let field = tree.first_focusable_descendant(field).unwrap();
    tree.focus(field);
    let mut ops = ImeOps::default();
    tree.dispatch_event_with_ops(WidgetEvent::ime_composition("ni", None), &mut ops);

    let b = tree.bounds(tool);
    let at = Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0);
    tree.dispatch_event_with_ops(
        WidgetEvent::pointer_down(at, PointerButton::Primary, Modifiers::NONE),
        &mut ops,
    );
    tree.dispatch_event_with_ops(
        WidgetEvent::pointer_up(at, PointerButton::Primary, Modifiers::NONE),
        &mut ops,
    );
    assert_eq!(
        ops.finished, 1,
        "the platform is told the composition is over"
    );
    assert_eq!(
        seen.borrow().as_deref(),
        Some("ni"),
        "the command sees the kept text"
    );
    tree.request_frame();
    tree.tick_animations(std::time::Duration::from_millis(16));
    tree.layout(SizeProposal::exact(400.0, 200.0));
    assert_eq!(
        text.get(),
        "ni",
        "the bound text holds it at the next frame"
    );
}
