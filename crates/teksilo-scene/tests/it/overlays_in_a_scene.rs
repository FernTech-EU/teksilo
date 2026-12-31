// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Widgets in a panned and zoomed scene open their menus, and say where their
//! caret is, where they are drawn. A widget of a scene is laid out in scene
//! coordinates, and the window's are something else as soon as the view moves.

use teksilo_canvas::{Point, Rect, SizeProposal};
use teksilo_core::WidgetId;
use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
use teksilo_core::signal::Signal;
use teksilo_core::text_input_document::TextInputDocument;
use teksilo_core::widget::Widget;
use teksilo_core::widget_builder::WidgetBuilder;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_core::window::{NoopWindowOps, TeksiloWindowId, WindowConfig, WindowOps, WindowState};
use teksilo_i18n::lit;
use teksilo_scene::{Scene, SceneView};
use teksilo_text::text_document::TextDocument;
use teksilo_tokens::PointerKind;
use teksilo_widgets::code_editor::CodeEditor;
use teksilo_widgets::rich_text::RichTextEditor;
use teksilo_widgets::{
    Button, ComboBox, MenuItem, MenuList, Slider, SliderValueTooltipPlacement, TextInput,
};

const WINDOW: SizeProposal = SizeProposal {
    width: Some(1600.0),
    height: Some(1000.0),
};

/// The view a widget is looked at through.
#[derive(Debug, Clone, Copy)]
struct View {
    pan: (f32, f32),
    zoom: f32,
    /// Put the scene inside an item of another one, zoomed and panned too.
    nested: bool,
}

const PLAIN: View = View {
    pan: (0.0, 0.0),
    zoom: 1.0,
    nested: false,
};

const VIEWS: [View; 4] = [
    PLAIN,
    View {
        pan: (400.0, 0.0),
        ..PLAIN
    },
    View {
        pan: (120.0, 60.0),
        zoom: 1.5,
        nested: false,
    },
    View {
        pan: (120.0, 60.0),
        zoom: 1.5,
        nested: true,
    },
];

struct Stage {
    tree: WidgetTree,
    /// The widget's own tab stop.
    widget: WidgetId,
    pan_x: Signal<f32>,
}

/// `content` at (100, 100) in a scene, `size` big, seen through `view`.
fn stage(content: impl Widget + 'static, size: (f32, f32), view: View) -> Stage {
    let mut scene = Scene::new();
    scene.add_widget(content, Rect::new(100.0, 100.0, size.0, size.1));
    let inner = SceneView::new(scene)
        .initial_pan(view.pan.0, view.pan.1)
        .initial_zoom(view.zoom);
    let pan_x = inner.pan_x_signal();
    let mut tree = WidgetTree::new().with_text_backend(
        teksilo_text::SharedTypesetter::new_with_default_font().as_text_backend(),
    );
    let root = if view.nested {
        let mut outer = Scene::new();
        outer.add_widget(inner, Rect::new(20.0, 30.0, 1400.0, 900.0));
        tree.add(
            SceneView::new(outer)
                .initial_pan(-35.0, 15.0)
                .initial_zoom(0.8),
        )
    } else {
        tree.add(inner)
    };
    tree.layout(WINDOW);
    let _ = tree.render();
    let widget = *tree
        .tab_stops_within(root)
        .last()
        .expect("the widget is a tab stop");
    Stage {
        tree,
        widget,
        pan_x,
    }
}

impl Stage {
    fn settle(&mut self) {
        for _ in 0..3 {
            self.tree.request_frame();
            self.tree
                .tick_animations(std::time::Duration::from_millis(16));
            self.tree.layout(WINDOW);
        }
        let _ = self.tree.render();
    }

    /// The widget's box as the user sees it.
    fn drawn(&self) -> Rect {
        let size = self.tree.bounds(self.widget).size();
        let a = self.tree.local_to_window(self.widget, Point::ZERO);
        let b = self
            .tree
            .local_to_window(self.widget, Point::new(size.width, size.height));
        Rect::new(a.x, a.y, b.x - a.x, b.y - a.y)
    }

    fn click(&mut self, at: Point) {
        self.tree.tap_with(PointerKind::Mouse, at);
        self.settle();
    }

    /// The box of the one open overlay.
    fn popup(&self) -> Rect {
        let open = self.tree.active_overlays();
        assert_eq!(open.len(), 1, "one overlay is open");
        self.tree.overlay_content_bounds(open[0]).expect("placed")
    }

    fn ask<R>(&self, f: impl FnOnce(&dyn TextInputDocument) -> R) -> R {
        self.tree
            .text_surfaces()
            .with_focused_input_document(f)
            .expect("the focused widget describes its document")
    }
}

fn near(a: Point, b: Point, slack: f32) -> bool {
    (a.x - b.x).abs() <= slack && (a.y - b.y).abs() <= slack
}

fn combo(view: View) -> (Stage, Signal<Option<String>>) {
    let choice = Signal::new(Some("One".to_string()));
    let combo = ComboBox::new(["One", "Two", "Three"], choice.clone());
    (stage(combo, (200.0, 32.0), view), choice)
}

/// The report this was found by: the list of a combo box opened where the box
/// would have been with the view at the origin.
#[test]
fn a_combo_box_opens_its_list_under_itself() {
    let (mut plain, _) = combo(PLAIN);
    plain.click(plain.drawn().center());
    let gap = plain.popup().y - plain.drawn().bottom();

    for view in VIEWS {
        let (mut s, _) = combo(view);
        s.click(s.drawn().center());
        let (drawn, list) = (s.drawn(), s.popup());
        let expected = Point::new(drawn.x, drawn.bottom() + gap);
        assert!(
            near(list.origin(), expected, 0.5),
            "{view:?}: box drawn at {drawn:?}, list at {list:?}"
        );
    }
}

/// The list takes the pointer where it is painted, and a second click on the
/// box closes it rather than opening it again.
#[test]
fn the_list_of_a_combo_box_answers_where_it_is_painted() {
    for view in VIEWS {
        let (mut s, choice) = combo(view);
        s.click(s.drawn().center());
        let list = s.popup();
        s.click(Point::new(
            list.center().x,
            list.y + list.height * 5.0 / 6.0,
        ));
        assert_eq!(choice.get().as_deref(), Some("Three"), "{view:?}");
        assert!(s.tree.active_overlays().is_empty(), "{view:?}");

        s.click(s.drawn().center());
        assert_eq!(s.tree.active_overlays().len(), 1, "{view:?}: opened again");
        s.click(s.drawn().center());
        assert!(
            s.tree.active_overlays().is_empty(),
            "{view:?}: a click on the box closes its list"
        );
    }
}

/// Panning under an open list takes the list along.
#[test]
fn an_open_list_follows_its_box_through_a_pan() {
    let (mut s, _) = combo(PLAIN);
    s.click(s.drawn().center());
    let before = s.popup();
    s.pan_x.set(260.0);
    s.tree.layout(WINDOW);
    let after = s.popup();
    assert!(
        near(after.origin(), Point::new(before.x + 260.0, before.y), 0.01),
        "from {before:?} to {after:?}"
    );
}

/// A widget is not taken away under the menu opened on it, though the menu has
/// the focus and the view has left the widget behind.
#[test]
fn a_widget_whose_menu_is_open_outlives_a_pan() {
    let button = Button::new(lit!("Card")).context_menu(|_, _| {
        Some(
            Box::new(MenuList::new().item(MenuItem::new(lit!("Remove")).on_activate_fn(|_| {})))
                as Box<dyn Widget>,
        )
    });
    let mut s = stage(button, (120.0, 40.0), PLAIN);
    let middle = s.drawn().center();
    s.tree.pointer_down_button(middle, PointerButton::Secondary);
    s.tree.pointer_up_button(middle, PointerButton::Secondary);
    s.settle();
    assert_ne!(s.tree.focused(), Some(s.widget), "the menu has the focus");
    s.pan_x.set(-50_000.0);
    s.settle();
    assert!(s.tree.is_active(s.widget));

    s.tree.press_key(Key::Escape, Modifiers::NONE);
    s.tree.clear_focus();
    s.settle();
    assert!(!s.tree.is_active(s.widget), "fixture: the view parks it");
}

/// The readout of a slider rides the thumb as it is drawn, or the pointer that
/// drags it, at any zoom.
#[test]
fn a_slider_shows_its_value_over_the_thumb_as_drawn() {
    for placement in [
        SliderValueTooltipPlacement::Auto,
        SliderValueTooltipPlacement::FollowPointer,
    ] {
        for view in VIEWS {
            let slider = Slider::new(Signal::new(2.0_f32), 0.0, 10.0)
                .step(5.0)
                .value_tooltip(|v| lit!(format!("{v:.0}")))
                .value_tooltip_placement(placement);
            let mut s = stage(slider, (300.0, 40.0), view);
            let box_ = s.drawn();
            let press = Point::new(box_.x + box_.width * 0.3, box_.center().y);
            let pointer = Point::new(box_.x + box_.width * 0.9, press.y);
            s.tree.pointer_move(press);
            s.tree.pointer_down_button(press, PointerButton::Primary);
            s.tree.pointer_move(Point::new(press.x + 20.0, press.y));
            s.tree.pointer_move(pointer);
            s.settle();

            let origin = s.tree.bounds(s.widget).origin();
            let thumb = s
                .tree
                .widget_target_regions(s.widget)
                .into_iter()
                .find(|r| r.rect.width < 100.0)
                .expect("the slider reports its thumb")
                .rect
                .center();
            let thumb = s
                .tree
                .local_to_window(s.widget, Point::new(thumb.x - origin.x, thumb.y - origin.y));
            assert!((thumb.x - pointer.x).abs() > 5.0, "the thumb snapped away");
            let expected = match placement {
                SliderValueTooltipPlacement::FollowPointer => pointer.x,
                _ => thumb.x,
            };
            let popup = s.popup();
            assert!(
                (popup.center().x - expected).abs() < 1.0 && popup.bottom() <= box_.y + 1.0,
                "{placement:?}, {view:?}: {popup:?}, for x {expected} over {box_:?}"
            );
            s.tree.pointer_up_button(pointer, PointerButton::Primary);
        }
    }
}

/// The context menu asked for from the keyboard opens on the field.
#[test]
fn the_keyboard_menu_of_a_field_opens_on_the_field() {
    for view in VIEWS {
        let field = TextInput::new(Signal::new("hello".to_string()));
        let mut s = stage(field, (200.0, 32.0), view);
        s.tree.focus(s.widget);
        s.tree.press_key(Key::ContextMenu, Modifiers::NONE);
        s.settle();
        let (middle, menu) = (s.drawn().center(), s.popup());
        assert!(
            near(menu.origin(), middle, 12.0),
            "{view:?}: field centred on {middle:?}, menu at {menu:?}"
        );
    }
}

/// Keeps the caret areas a widget reports for the input method.
struct ImeOps {
    inner: NoopWindowOps,
    area: Option<Rect>,
}

impl WindowOps for ImeOps {
    fn open_window(&mut self, config: WindowConfig) -> TeksiloWindowId {
        self.inner.open_window(config)
    }
    fn find_window(&self, string_id: &str) -> Option<TeksiloWindowId> {
        self.inner.find_window(string_id)
    }
    fn window_state(&self, id: TeksiloWindowId) -> Option<WindowState> {
        self.inner.window_state(id)
    }
    fn windows(&self) -> Vec<WindowState> {
        self.inner.windows()
    }
    fn focus_window(&mut self, id: TeksiloWindowId) {
        self.inner.focus_window(id);
    }
    fn close_window_by_id(&mut self, id: TeksiloWindowId) {
        self.inner.close_window_by_id(id);
    }
    fn set_ime_cursor_area(&mut self, area: Rect) {
        self.area = Some(area);
    }
}

type Make = fn() -> Box<dyn Widget>;

/// The three text engines, each holding "hello world".
fn text_widgets() -> [(&'static str, Make); 3] {
    fn document() -> TextDocument {
        let document = TextDocument::new();
        document.set_plain_text("hello world").expect("set");
        document
    }
    [
        ("field", || {
            Box::new(TextInput::new(Signal::new("hello world".to_string())))
        }),
        ("rich text", || Box::new(RichTextEditor::editor(document()))),
        ("code", || Box::new(CodeEditor::new(document()))),
    ]
}

/// The input method's window, and what the platform's input system is told of
/// the text, are where the caret is drawn; a point the platform asks about
/// comes back to the character under it.
#[test]
fn a_text_widget_says_where_its_caret_is_drawn() {
    for (name, make) in text_widgets() {
        let measure = |view: View| {
            let mut s = stage(make(), (300.0, 80.0), view);
            s.tree.focus(s.widget);
            s.settle();
            let mut ops = ImeOps {
                inner: NoopWindowOps,
                area: None,
            };
            for key in [Key::Home, Key::ArrowRight, Key::ArrowRight, Key::ArrowRight] {
                s.tree.dispatch_event_with_ops(
                    WidgetEvent::KeyDown {
                        key,
                        modifiers: Modifiers::NONE,
                        text: None,
                    },
                    &mut ops,
                );
                s.settle();
            }
            let ime = ops.area.expect("a caret area was reported");
            let line = s.ask(|d| d.first_line_rect(3..3)).expect("laid out").rect;
            let visible = s.ask(|d| d.visible_text_rect()).expect("laid out");
            // Just inside the third character, on its line.
            let probe = Point::new(line.x + 0.5, line.center().y);
            let under = s.ask(|d| d.offset_at_point(probe));
            assert_eq!(under, Some(3), "{name}, {view:?}");
            (s.drawn(), ime, line, visible)
        };
        let (at, ime, line, visible) = measure(PLAIN);
        for view in VIEWS {
            let (drawn, got_ime, got_line, got_visible) = measure(view);
            let scale = drawn.width / at.width;
            let through = |r: Rect| {
                Rect::new(
                    drawn.x + (r.x - at.x) * scale,
                    drawn.y + (r.y - at.y) * scale,
                    r.width * scale,
                    r.height * scale,
                )
            };
            for (what, got, plain) in [
                ("input method area", got_ime, ime),
                ("caret rectangle", got_line, line),
                ("visible text", got_visible, visible),
            ] {
                let expected = through(plain);
                assert!(
                    near(got.origin(), expected.origin(), 0.5)
                        && (got.height - expected.height).abs() < 0.5,
                    "{name}, {view:?}, {what}: {got:?}, expected {expected:?}"
                );
            }
        }
    }
}

/// A right-click puts the caret under the pointer before its menu opens.
#[test]
fn a_right_click_moves_the_caret_where_it_points() {
    for (name, make) in text_widgets() {
        for view in VIEWS {
            let mut s = stage(make(), (300.0, 80.0), view);
            s.tree.focus(s.widget);
            s.settle();
            s.tree.press_key(Key::Home, Modifiers::NONE);
            s.settle();
            let line = s.ask(|d| d.first_line_rect(4..4)).expect("laid out").rect;
            let at = Point::new(line.x + 0.5, line.center().y);
            s.tree.dispatch_event(WidgetEvent::pointer_down(
                at,
                PointerButton::Secondary,
                Modifiers::NONE,
            ));
            s.settle();
            // The menu has the focus; closing it gives it back.
            s.tree.press_key(Key::Escape, Modifiers::NONE);
            s.settle();
            assert_eq!(s.ask(|d| d.caret()), Some(4), "{name}, {view:?}");
        }
    }
}

/// A finger held on a word selects the word it is on.
#[test]
fn a_finger_held_on_a_word_selects_that_word() {
    for (name, make) in text_widgets() {
        for view in VIEWS {
            let mut s = stage(make(), (300.0, 80.0), view);
            s.tree.focus(s.widget);
            s.settle();
            // Inside "world".
            let line = s.ask(|d| d.first_line_rect(8..8)).expect("laid out").rect;
            let at = Point::new(line.x + 0.5, line.center().y);
            s.tree.long_press_at(PointerKind::Touch, at);
            s.settle();
            assert_eq!(s.ask(|d| d.selection()), Some(6..11), "{name}, {view:?}");
        }
    }
}

/// Panning takes the selection toolbar and the input method's window along
/// with the text, in the pass that moves it. Out of view, the toolbar is gone;
/// it is back with the text.
#[test]
fn a_pan_takes_along_what_stands_beside_the_text() {
    for (name, make) in text_widgets() {
        // Clear of the window's edges, where a toolbar would be pushed back in.
        let at = View {
            pan: (300.0, 200.0),
            ..PLAIN
        };
        let mut s = stage(make(), (300.0, 80.0), at);
        s.tree.focus(s.widget);
        s.settle();
        let line = s.ask(|d| d.first_line_rect(8..8)).expect("laid out").rect;
        s.tree.long_press_at(
            PointerKind::Touch,
            Point::new(line.x + 0.5, line.center().y),
        );
        s.settle();
        // The one overlay that is not the full-window layer of the handles.
        let toolbar = |s: &Stage| {
            s.tree
                .active_overlays()
                .into_iter()
                .filter_map(|id| s.tree.overlay_content_bounds(id))
                .find(|bounds| bounds.width < 1000.0)
        };
        let mut ops = ImeOps {
            inner: NoopWindowOps,
            area: None,
        };
        let mut pan = |s: &mut Stage, x: f32| {
            s.pan_x.set(x);
            s.tree.layout_with_ops(WINDOW, &mut ops);
            (toolbar(s), ops.area.expect("a caret area was reported"))
        };
        let (before, ime) = pan(&mut s, 301.0);
        let (after, ime_after) = pan(&mut s, 421.0);
        let before = before.expect("a hold opens the toolbar").origin();
        let after = after.expect("still open").origin();
        assert!(
            near(after, Point::new(before.x + 120.0, before.y), 0.01),
            "{name}: from {before:?} to {after:?}"
        );
        assert!(
            near(ime_after.origin(), Point::new(ime.x + 120.0, ime.y), 0.01),
            "{name}: from {ime:?} to {ime_after:?}"
        );
        pan(&mut s, 5000.0);
        s.settle();
        assert_eq!(toolbar(&s), None, "{name}: the text is out of view");
        pan(&mut s, 301.0);
        s.settle();
        let back = toolbar(&s)
            .unwrap_or_else(|| panic!("{name}: it is back"))
            .origin();
        assert!(near(back, before, 0.01), "{name}: {back:?}");
    }
}
