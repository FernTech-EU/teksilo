// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A composite built on the text field, through a click that ends a composition.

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
