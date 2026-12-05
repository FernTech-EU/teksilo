// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Tests for [`ListView`].
use super::*;
use teksilo_core::widget_tree::WidgetTree;

/// The realized row wrappers. `ListView`'s own children are the body pane
/// and the scrollbar (see `body_pane`'s module docs for why the rows sit
/// one level down), so every test that used to walk `tree.children(lv_id)`
/// for rows goes through here.
fn row_ids(tree: &WidgetTree, lv: WidgetId) -> Vec<WidgetId> {
    let kids = tree.children(lv);
    match kids.first() {
        Some(&pane) => tree.children(pane),
        None => Vec::new(),
    }
}

/// The internal scrollbar — always the ListView's last child.
fn scrollbar_of(tree: &WidgetTree, lv: WidgetId) -> WidgetId {
    *tree.children(lv).last().expect("ListView has children")
}

#[test]
fn smooth_scroll_survives_a_body_pane_rebuild() {
    let (mut tree, lv_id, model) = make_list_view(500, 20.0);
    let scroll = {
        tree.layout(SizeProposal::exact(400.0, 200.0));
        let any = tree.widget_as_any(lv_id).unwrap();
        any.downcast_ref::<ListView<usize>>()
            .unwrap()
            .scroll_y_signal()
            .clone()
    };
    teksilo_widgets_testkit::thumb_drag_test::assert_fling_survives_pane_rebuild(
        &mut tree,
        400.0,
        200.0,
        &scroll,
        "ListView",
        || model.push(9999),
    );
}

#[test]
fn rows_materialize_during_scrollbar_thumb_drag() {
    // The reason `ListBodyPane` exists — see
    // `teksilo_widgets_testkit::thumb_drag_test`'s module docs for the invariant.
    let (mut tree, lv_id, _model) = make_list_view(500, 20.0);
    teksilo_widgets_testkit::thumb_drag_test::assert_body_survives_thumb_drag(
        &mut tree,
        lv_id,
        400.0,
        200.0,
        0.0,
        "ListView",
        |t| {
            row_ids(t, lv_id)
                .into_iter()
                .filter(|id| {
                    let b = t.bounds(*id);
                    b.height > 1.0 && b.y > -b.height && b.y < 200.0
                })
                .count()
        },
    );
}

#[derive(Debug)]
pub(super) struct FixedLeaf(pub f32, pub f32);
impl Widget for FixedLeaf {
    fn layout_response(
        &self,
        _proposal: SizeProposal,
        _ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        Size::new(self.0, self.1).into()
    }
}

/// A `ListView` announced neither its position nor its total until now: no
/// row set `position_in_set`, and no container anywhere in the framework
/// set `size_of_set`. A screen-reader user arrowing through a 200-row list
/// heard each row's label and nothing about where they were in it.
///
/// Asked the way a platform adapter asks it — the position off the row, the
/// total by walking up to the `Role::ListBox` — because that walk is
/// exactly what a node-level assertion would have missed.
#[test]
fn a_row_announces_its_position_out_of_the_whole_model() {
    let (mut tree, lv_id, _model) = make_list_view(200, 20.0);
    tree.layout(SizeProposal::exact(400.0, 200.0));
    let rows = row_ids(&tree, lv_id);
    assert!(!rows.is_empty(), "some rows must be realized");

    let update = tree.sync_accessibility();
    for (i, &row) in rows.iter().enumerate().take(3) {
        teksilo_widgets_testkit::a11y_set_semantics::assert_announces(
            &update,
            teksilo_core::accessibility::widget_id_to_node_id(row),
            i + 1,
            200,
            &format!("row {i}"),
        );
    }
}

/// The number a row announces is its place in the **model**, not in the
/// realized window: scroll to row 150 and it must say 151, not 1.
#[test]
fn a_scrolled_row_announces_its_model_position_not_its_window_position() {
    let (mut tree, lv_id, _model) = make_list_view(200, 20.0);
    tree.layout(SizeProposal::exact(400.0, 200.0));
    {
        let any = tree.widget_as_any(lv_id).unwrap();
        any.downcast_ref::<ListView<usize>>()
            .unwrap()
            .scroll_y_signal()
            .set(150.0 * 20.0);
    }
    tree.layout(SizeProposal::exact(400.0, 200.0));

    let rows = row_ids(&tree, lv_id);
    assert!(
        !rows.is_empty(),
        "some rows must be realized after scrolling"
    );
    let update = tree.sync_accessibility();
    let (position, size) = teksilo_widgets_testkit::a11y_set_semantics::announced_set_position(
        &update,
        teksilo_core::accessibility::widget_id_to_node_id(rows[0]),
    );
    assert_eq!(
        size,
        Some(200),
        "the total is the model's, not the window's"
    );
    assert!(
        position.is_some_and(|p| p > 100),
        "the first realized row after scrolling to the 150th must announce a \
         model position, not a window position; got {position:?}"
    );
}

fn make_list_view(count: usize, item_height: f32) -> (WidgetTree, WidgetId, ListModel<usize>) {
    let model = ListModel::from_vec((0..count).collect());
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), move |_i, _item, _selected| {
            Box::new(FixedLeaf(100.0, item_height))
        })
        .item_height(item_height),
    );
    (tree, lv_id, model)
}

/// Taking focus reveals the row the keyboard is on, however far down it is.
///
/// Only the rows near the viewport are realized, so a selection made
/// before the list is looked at — restoring a session, landing on
/// "whatever is happening now" — usually sits outside that window. Nothing
/// then speaks for it: no node carries `selected`, no active descendant is
/// nominated, and a screen reader taking focus here is told nothing. The
/// first arrow press steps past the row as well, because the cursor was
/// somewhere nobody was shown.
///
/// Asserted on the accessibility tree, since that is what the failure was
/// about: the row has to be a node a platform can name.
#[test]
fn taking_focus_reveals_the_current_row() {
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..200).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    selection.select(150);

    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), move |_i, _item, _selected| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .selection(selection.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));

    let realized_selected = |tree: &mut WidgetTree| -> Vec<usize> {
        tree.accessibility_tree_snapshot()
            .nodes
            .iter()
            .filter(|(_, node)| node.is_selected() == Some(true))
            .filter_map(|(_, node)| node.position_in_set())
            .collect()
    };

    assert!(
        realized_selected(&mut tree).is_empty(),
        "row 150 starts far outside the realized window, which is the case \
         this is about"
    );

    tree.focus(lv_id);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert_eq!(
        realized_selected(&mut tree),
        vec![150],
        "taking focus has to bring the current row into the realized window, \
         or nothing in the tree can be told about it"
    );
}

/// And a row already on screen does not jump.
///
/// `ensure_index_visible`, not `scroll_to_index`: somebody who can see the
/// list must not have it lurch when they click into it.
#[test]
fn taking_focus_does_not_move_a_row_already_in_view() {
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..200).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    selection.select(2);

    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), move |_i, _item, _selected| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .selection(selection.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));

    let scroll = {
        let any = tree.widget_as_any(lv_id).unwrap();
        any.downcast_ref::<ListView<usize>>()
            .unwrap()
            .scroll_y_signal()
            .clone()
    };
    let before = scroll.get();

    tree.focus(lv_id);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert_eq!(
        scroll.get(),
        before,
        "row 2 is already visible, so the list must not scroll at all"
    );
}

/// The focused node, as a platform adapter resolves it, is the current row.
///
/// This is the property that decides whether a screen reader says anything
/// when the user presses an arrow. Keyboard focus stays on the list, so
/// there is no focus change for the platform to report unless the list
/// nominates a row as its active descendant; `accesskit_consumer` then
/// resolves the focused node through it (`tree.rs:541`) and
/// `accesskit_windows::focus_moved` raises
/// `UIA_AutomationFocusChangedEventId` on the row (`adapter.rs:341-345`).
///
/// Asserted through `is_focused`, which is the consumer's own answer and
/// what both adapters go on, rather than through the raw property: the
/// property is the mechanism and this is the meaning.
#[test]
fn the_current_row_is_what_the_platform_calls_focused() {
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    selection.select(3);

    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), move |_i, _item, _selected| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .selection(selection.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv_id);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    // The row a screen reader would be told about, by model index.
    let focused_row = |tree: &mut WidgetTree| -> Option<usize> {
        let snapshot = tree.accessibility_tree_snapshot();
        let consumer = accesskit_consumer::Tree::new(snapshot, true);
        let state = consumer.state();
        let focus = state.focus_id()?;
        let focused = state.node_by_id(focus)?;
        // Exactly what `accesskit_consumer` does before telling an adapter
        // the focus moved (`tree.rs:541`), and what `is_focused` concludes
        // (`node.rs:89-105`). `focus_id` alone is the raw value and still
        // names the container.
        let resolved = focused.active_descendant().unwrap_or(focused);
        // Zero-based in the tree, one-based in the ear.
        resolved.position_in_set()
    };

    assert_eq!(
        focused_row(&mut tree),
        Some(3),
        "with the list focused, the platform's focused node must be the \
         current row and not the list itself"
    );

    selection.select(6);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert_eq!(
        focused_row(&mut tree),
        Some(6),
        "and moving the selection must move it, which is the focus change \
         NVDA announces; without it an arrow press is silent"
    );
}

/// A list with nothing selected nominates nothing.
///
/// The container stays the focused node, which is correct: there is no row
/// to be on, and pointing at one would make a screen reader announce a row
/// the user has not reached.
#[test]
fn an_unselected_list_nominates_no_row() {
    let (mut tree, lv_id, _model) = make_list_view(10, 20.0);
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv_id);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    let snapshot = tree.accessibility_tree_snapshot();
    let consumer = accesskit_consumer::Tree::new(snapshot, true);
    let state = consumer.state();
    let focus = state.focus_id().expect("something has focus");
    let focused = state.node_by_id(focus).expect("the focused node exists");
    let resolved = focused.active_descendant().unwrap_or(focused);
    assert_eq!(
        resolved.role(),
        teksilo_core::accesskit::Role::ListBox,
        "with no selection the list itself is the focused node"
    );
}

/// And the row that is now selected says so.
///
/// The pair matters: keeping the widgets would be easy if the selected flag
/// stopped following the selection, and that would trade a silent screen
/// reader for a lying one.
#[test]
fn the_selected_row_reports_itself_after_a_move() {
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    selection.select(3);

    let mut tree = WidgetTree::new();
    // The id is not needed: this asserts the `selected` flag, which does
    // not depend on the view holding focus.
    let _ = tree.add(
        ListView::new(model.clone(), move |_i, _item, _selected| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .selection(selection.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));

    let selected_rows = |tree: &mut WidgetTree| -> Vec<usize> {
        let nodes = tree.accessibility_tree_snapshot().nodes;
        nodes
            .iter()
            .filter(|(_, node)| node.is_selected() == Some(true))
            .filter_map(|(_, node)| node.position_in_set())
            .collect()
    };

    // Raw `position_in_set` is zero-based (AccessKit's convention, one
    // below the ARIA number the adapters speak), so row 4 reads as 3.
    assert_eq!(selected_rows(&mut tree), vec![3]);

    selection.select(4);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    assert_eq!(
        selected_rows(&mut tree),
        vec![4],
        "the flag has to follow the selection, whether or not the widget was \
         rebuilt to carry it"
    );
}

#[test]
fn arrow_nav_resumes_from_the_clicked_row() {
    // Regression: a row click must move the keyboard-navigation cursor
    // (`focused_index`) to the clicked row, so the next Arrow step continues
    // from there — not from the stale keyboard cursor / index 0.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0)); // 10 rows × 20px all visible
    tree.focus(lv_id);

    // Click row 3 (rows are 20px tall, so y≈70; x past any leading control).
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 70.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(50.0, 70.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(
        selection.selected_indices(),
        vec![3],
        "precondition: body click selects row 3"
    );

    // ArrowDown must step to 4 (from the clicked row), not to 1 (from index 0).
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![4],
        "ArrowDown after a click resumes from the clicked row (3 → 4)"
    );
}

#[test]
fn focused_index_follows_insert_before_it() {
    // Bug repro: `focused_index` (the keyboard-nav anchor) was never
    // adjusted on any DataChange, so after a peer/insert shifts the
    // rows it silently pointed at the wrong one — the next ArrowDown
    // would resume from a stale position instead of the row the user
    // was actually on.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.focus(lv_id);

    // Click row 3 — sets both selection and the keyboard-nav anchor to 3.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 70.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(50.0, 70.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(selection.selected_indices(), vec![3], "precondition");

    // A peer-driven reload prepends two rows — row 3 is now row 5.
    model.insert(0, 100);
    model.insert(0, 200);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    // The selection model itself already index-shifts (existing
    // behaviour) — this is just re-confirming the setup, not the fix.
    assert_eq!(
        selection.selected_indices(),
        vec![5],
        "precondition: selection shifts with the inserted rows"
    );

    // If `focused_index` had NOT shifted (the bug), it would still read
    // 3, and ArrowDown would resume from there (→ select 4). With the
    // fix it follows the insert to 5, so ArrowDown resumes from 5 (→ 6).
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![6],
        "ArrowDown after a leading insert resumes from the shifted row (5 → 6), \
         not the stale pre-insert one (3 → 4)"
    );
}

#[test]
fn focused_index_dropped_when_its_row_is_removed() {
    // The focused row itself was removed: the anchor must be cleared,
    // not left pointing at whatever now occupies its old slot.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.focus(lv_id);

    // Click row 3.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 70.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(50.0, 70.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(selection.selected_indices(), vec![3], "precondition");

    // Row 3 itself is removed from under the focused anchor.
    model.remove(3);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert!(
        selection.selected_indices().is_empty(),
        "precondition: selection drops the removed row"
    );

    // With `focused_index` cleared (`None`) — and the selection dropped with
    // it, so there is no cursor to fall back on either — the next ArrowDown
    // lands ON row 0. Left un-cleared (the bug), the stale anchor would
    // still read 3 (now clamped to the shrunk list, still in range) and
    // ArrowDown would step to 4 instead.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![0],
        "focused_index was cleared, so nav restarts at the top (row 0), \
         not from the stale removed row's index (3 → 4)"
    );
}

#[test]
fn first_arrow_lands_on_an_end_row_instead_of_skipping_it() {
    // "No cursor yet" is not "cursor on row 0": the very first ArrowDown
    // must select the FIRST row, not step past it to row 1 (which would
    // make the top row unreachable by keyboard until you arrow back up),
    // and the very first ArrowUp must select the LAST row.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    for (key, want, what) in [
        (
            Key::ArrowDown,
            0usize,
            "first ArrowDown selects the first row",
        ),
        (Key::ArrowUp, 9usize, "first ArrowUp selects the last row"),
    ] {
        let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tree = WidgetTree::new();
        let lv_id = tree.add(
            ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
                .item_height(20.0)
                .selection(selection.clone()),
        );
        tree.layout(SizeProposal::exact(400.0, 300.0));
        tree.focus(lv_id);
        assert!(
            selection.selected_indices().is_empty(),
            "precondition: nothing selected, no cursor"
        );

        tree.press_key(key, Modifiers::NONE);
        assert_eq!(selection.selected_indices(), vec![want], "{what}");
    }
}

#[test]
fn keyboard_cursor_starts_from_a_preset_selection() {
    // A view can be handed a selection before it is ever focused (a
    // launcher preselecting the top entry). The first arrow key must
    // continue from that visible row rather than from an invisible zero —
    // otherwise Down on a preselected row 2 would jump backwards to row 0.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let selection = SelectionModel::new(SelectionMode::Single);
    selection.select(2);
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(selection.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.focus(lv_id);

    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![3],
        "Down from a preselected row 2 continues to 3"
    );
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![1], "and Up walks back");
}

#[test]
fn checkbox_press_does_not_select_row() {
    // Regression: pressing an embedded checkbox toggles it but must NOT
    // select the row. The row's select-on-press handler yields to the
    // checkbox's own tap via `ctx.press_claimed_by_interactive_child()`.
    use crate::styles::recipe_standard_item_style as si;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};
    use teksilo_i18n::lit;

    let model = ListModel::from_vec(vec!["alpha", "beta", "gamma"]);
    let checks: Vec<Signal<bool>> = (0..3).map(|_| Signal::new(false)).collect();
    let checks_for_rows = checks.clone();
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, move |i, _item, _selected| {
            Box::new(
                crate::standard_item::StandardListItem::new(lit!(format!("row {i}")))
                    .checkbox(checks_for_rows[i].clone()),
            ) as Box<dyn Widget>
        })
        .item_height(40.0)
        .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let rows = row_ids(&tree, lv_id);
    let row0 = tree.bounds(rows[0]);
    let press = |t: &mut WidgetTree, x: f32, y: f32| {
        t.dispatch_event(WidgetEvent::pointer_down(
            Point::new(x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        t.dispatch_event(WidgetEvent::pointer_up(
            Point::new(x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
    };

    // Press the embedded checkbox (leading edge): toggles it, must NOT select.
    let cb_x =
        row0.x + si::STANDARD_ITEM_BG_HORIZONTAL_INSET + si::STANDARD_ITEM_PADDING_HORIZONTAL + 4.0;
    let cb_y = row0.y + row0.height * 0.5;
    press(&mut tree, cb_x, cb_y);
    assert!(checks[0].get(), "checkbox press should toggle the checkbox");
    assert!(
        selection.selected_indices().is_empty(),
        "checkbox press must not select the row (got {:?})",
        selection.selected_indices()
    );

    // Press the row body (far right of the checkbox): selects, no toggle.
    let body_x = row0.x + row0.width * 0.7;
    press(&mut tree, body_x, cb_y);
    assert_eq!(
        selection.selected_indices(),
        vec![0],
        "body press should select row 0"
    );
    assert!(
        checks[0].get(),
        "body press must not toggle the checkbox back"
    );
}

#[test]
fn virtualization_creates_only_visible_items() {
    let (mut tree, lv_id, _model) = make_list_view(10_000, 30.0);
    // Viewport: 300px tall, items 30px each = ~10 visible + 2*5 buffer = ~20
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let children = row_ids(&tree, lv_id);
    // row_ids is the pane's rows only — the scrollbar is a sibling of the pane
    let item_count = children.len() - 1;
    assert!(
        item_count < 30,
        "Expected fewer than 30 items, got {}",
        item_count
    );
    assert!(
        item_count >= 10,
        "Expected at least 10 items, got {}",
        item_count
    );
}

#[test]
fn empty_model_shows_scrollbar_only() {
    let (mut tree, lv_id, _model) = make_list_view(0, 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // The pane is mounted even with no data (it is the stable sibling the
    // scrollbar needs), and realizes no rows.
    assert_eq!(tree.children(lv_id).len(), 2, "body pane + scrollbar");
    assert!(
        row_ids(&tree, lv_id).is_empty(),
        "no rows for an empty model"
    );
}

#[test]
fn data_change_triggers_rebuild() {
    let (mut tree, lv_id, model) = make_list_view(5, 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let initial_items = row_ids(&tree, lv_id).len(); // minus scrollbar
    assert_eq!(initial_items, 5);

    model.push(99);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let new_items = row_ids(&tree, lv_id).len();
    assert_eq!(new_items, 6);
}

#[test]
fn remove_triggers_rebuild() {
    let (mut tree, lv_id, model) = make_list_view(5, 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_eq!(row_ids(&tree, lv_id).len(), 5);

    model.remove(0);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_eq!(row_ids(&tree, lv_id).len(), 4);
}

#[test]
fn items_positioned_correctly() {
    let (mut tree, lv_id, _model) = make_list_view(3, 40.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let children = row_ids(&tree, lv_id);
    // Items should be at y=0, y=40, y=80
    let y0 = tree.bounds(children[0]).y;
    let y1 = tree.bounds(children[1]).y;
    let y2 = tree.bounds(children[2]).y;
    assert!((y0 - 0.0).abs() < 0.01);
    assert!((y1 - 40.0).abs() < 0.01);
    assert!((y2 - 80.0).abs() < 0.01);
}

#[test]
fn items_have_correct_height() {
    let (mut tree, lv_id, _model) = make_list_view(3, 40.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let children = row_ids(&tree, lv_id);
    for i in 0..3 {
        let h = tree.bounds(children[i]).height;
        assert!((h - 40.0).abs() < 0.01, "Item {} height {} != 40.0", i, h);
    }
}

#[test]
fn scrollbar_positioned_on_right_edge() {
    let (mut tree, lv_id, _model) = make_list_view(100, 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let sb_bounds = tree.bounds(scrollbar_of(&tree, lv_id));
    // Scrollbar should be at right edge
    assert!(
        (sb_bounds.x - (400.0 - SCROLLBAR_THICKNESS)).abs() < 0.01,
        "Scrollbar x {} != {}",
        sb_bounds.x,
        400.0 - SCROLLBAR_THICKNESS
    );
    assert!((sb_bounds.height - 300.0).abs() < 0.01);
}

#[test]
fn small_list_collapses_scrollbar() {
    let (mut tree, lv_id, _model) = make_list_view(3, 30.0);
    // 3 items * 30px = 90px < 300px viewport
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let sb_bounds = tree.bounds(scrollbar_of(&tree, lv_id));
    assert!(
        sb_bounds.width < 0.01 && sb_bounds.height < 0.01,
        "Scrollbar should be collapsed for small lists"
    );
}

#[test]
fn item_width_leaves_room_for_scrollbar() {
    let (mut tree, lv_id, _model) = make_list_view(100, 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let children = row_ids(&tree, lv_id);
    let item_width = tree.bounds(children[0]).width;
    assert!(
        (item_width - (400.0 - SCROLLBAR_THICKNESS)).abs() < 0.01,
        "Item width {} should be {}",
        item_width,
        400.0 - SCROLLBAR_THICKNESS
    );
}

#[test]
fn small_list_items_use_full_width() {
    let (mut tree, lv_id, _model) = make_list_view(3, 30.0);
    // 3 items * 30px = 90px < 300px viewport — no scrollbar needed
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let children = row_ids(&tree, lv_id);
    let item_width = tree.bounds(children[0]).width;
    assert!(
        (item_width - 400.0).abs() < 0.01,
        "Small list item width {} should be full 400.0 (no scrollbar)",
        item_width,
    );
}

// --- Selection tests ---

fn make_selectable_list(
    count: usize,
) -> (
    WidgetTree,
    WidgetId,
    ListModel<usize>,
    teksilo_data::SelectionModel,
) {
    use teksilo_data::{SelectionMode, SelectionModel};
    let model = ListModel::from_vec((0..count).collect());
    let selection = SelectionModel::new(SelectionMode::Multi);
    let sel_clone = selection.clone();
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), move |_i, _item, _selected| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .selection(sel_clone),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    (tree, lv_id, model, selection)
}

#[test]
fn click_selects_item() {
    let (mut tree, lv_id, _, selection) = make_selectable_list(5);
    // Click the second item (y = 30..60, center at 45)
    let children = row_ids(&tree, lv_id);
    tree.click(children[1]);
    assert!(selection.is_selected(1), "item 1 should be selected");
    assert!(!selection.is_selected(0), "item 0 should not be selected");
}

#[test]
fn a_multi_select_list_says_so_and_a_single_select_one_does_not() {
    // Left unset the property reads false, so a multi-select list was
    // telling every screen reader that one row was the most it would hold.
    //
    // The negative half is not symmetry for its own sake.
    // `accesskit_windows` chooses the event it raises on a selection change
    // from this property (`adapter.rs:189-199`): `ElementAddedToSelection`
    // when it is true, `ElementSelected` when it is false. A single-select
    // list publishing `true` would trade the right event for the wrong one.
    use teksilo_data::{SelectionMode, SelectionModel};

    let published = |mode: SelectionMode| {
        let model = ListModel::from_vec(vec![1, 2, 3]);
        let mut tree = WidgetTree::new();
        // The view's own id is not needed: the node is found by role,
        // which is how an adapter finds it too.
        tree.add(
            ListView::new(model, move |_i, _item, _selected| {
                Box::new(FixedLeaf(100.0, 30.0))
            })
            .item_height(30.0)
            .selection(SelectionModel::new(mode)),
        );
        tree.layout(SizeProposal::exact(400.0, 300.0));
        // Read off the real node rather than the `AccessibilityInfo`
        // summary, which carries no such field: the property only exists
        // where an adapter would look for it.
        let snapshot = tree.accessibility_tree_snapshot();
        let consumer = accesskit_consumer::Tree::new(snapshot, true);
        let root = consumer.state().root();
        fn listbox<'a>(
            node: accesskit_consumer::NodeRef<'a>,
        ) -> Option<accesskit_consumer::NodeRef<'a>> {
            if node.role() == teksilo_core::accesskit::Role::ListBox {
                return Some(node);
            }
            node.children().find_map(listbox)
        }
        listbox(root)
            .expect("the view publishes a ListBox")
            .is_multiselectable()
    };

    assert!(
        published(SelectionMode::Multi),
        "a list that takes more than one row has to say so"
    );
    assert!(
        !published(SelectionMode::Single),
        "and one that does not must not, or Windows raises the wrong event"
    );
}

#[test]
fn moving_the_selection_keeps_every_row_node() {
    // Arrowing down replaced every realized row widget, and with them
    // every AccessKit node id in the list. The `active_descendant` the
    // container publishes then names a node the screen reader has never
    // seen, and the scroll anchor is reset under the user.
    //
    // Only two rows change when the selection moves: the one that lost it
    // and the one that gained it. Every other row is identical, and the
    // wrapper nodes must survive even for those two.
    let (mut tree, lv_id, _model, selection) = make_selectable_list(5);
    selection.select(0);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let before = row_ids(&tree, lv_id);
    assert_eq!(
        before.len(),
        5,
        "all five rows realize in a 300 px viewport"
    );

    selection.select(1);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let after = row_ids(&tree, lv_id);

    assert_eq!(
        before, after,
        "a selection move must not replace the row nodes"
    );
}

#[test]
fn click_replaces_selection() {
    let (mut tree, lv_id, _, selection) = make_selectable_list(5);
    let children = row_ids(&tree, lv_id);
    tree.click(children[0]);
    assert!(selection.is_selected(0));

    tree.click(children[2]);
    assert!(selection.is_selected(2));
    assert!(
        !selection.is_selected(0),
        "previous selection should be cleared"
    );
}

#[test]
fn keyed_selection_tracks_identity_not_index() {
    // from_source_keyed wires a KeyedSelectionModel<S::Key>: a click stores
    // the row's KEY (not its index), proving the index↔key translation.
    use std::rc::Rc;
    use teksilo_core::ObserverHandle;
    use teksilo_data::{KeyedSelectionModel, ListDataSource, SelectionMode};

    struct KeyedSource {
        items: Vec<(u64, usize)>, // (stable key, value)
    }
    impl ListDataSource for KeyedSource {
        type Item = usize;
        type Key = u64;
        fn len(&self) -> usize {
            self.items.len()
        }
        fn with_item<R>(&self, i: usize, f: impl FnOnce(&usize) -> R) -> Option<R> {
            self.items.get(i).map(|(_, v)| f(v))
        }
        fn key_at(&self, i: usize) -> Option<u64> {
            self.items.get(i).map(|(k, _)| *k)
        }
        fn index_of(&self, key: &u64) -> Option<usize> {
            self.items.iter().position(|(k, _)| k == key)
        }
        fn observe_changes(
            &self,
            _f: impl Fn(&teksilo_data::DataChange) + 'static,
        ) -> ObserverHandle {
            ObserverHandle::new(Rc::new(()) as Rc<dyn std::any::Any>, 0, Rc::new(|_| {}))
        }
    }

    let keyed = KeyedSelectionModel::<u64>::new(SelectionMode::Single);
    let source = KeyedSource {
        items: vec![(10, 100), (20, 200), (30, 300)],
    };
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::from_source_keyed(source, keyed.clone(), |_i, _v, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Click row 1 → the keyed model stores key 20, not index 1.
    let children = row_ids(&tree, lv_id);
    tree.click(children[1]);
    assert!(keyed.is_selected(&20), "selection is stored by key");
    assert_eq!(keyed.selected_keys(), vec![20]);
    assert!(!keyed.is_selected(&10));
}

#[test]
fn ctrl_click_toggles() {
    use teksilo_core::event::Modifiers;
    let (mut tree, lv_id, _, selection) = make_selectable_list(5);
    let children = row_ids(&tree, lv_id);

    // Select item 0
    tree.click(children[0]);
    assert!(selection.is_selected(0));

    // Ctrl+click item 2 to add it
    let center = tree.bounds(children[2]).center();
    tree.dispatch_event(teksilo_core::event::WidgetEvent::pointer_down(
        center,
        teksilo_core::event::PointerButton::Primary,
        Modifiers::COMMAND,
    ));
    tree.dispatch_event(teksilo_core::event::WidgetEvent::pointer_up(
        center,
        teksilo_core::event::PointerButton::Primary,
        Modifiers::COMMAND,
    ));

    assert!(selection.is_selected(0), "item 0 should still be selected");
    assert!(selection.is_selected(2), "item 2 should be toggled on");
}

#[test]
fn shift_click_extends_range() {
    use teksilo_core::event::Modifiers;
    let (mut tree, lv_id, _, selection) = make_selectable_list(5);
    let children = row_ids(&tree, lv_id);

    // Select item 1 as anchor
    tree.click(children[1]);
    assert!(
        selection.is_selected(1),
        "item 1 should be selected after plain click"
    );

    // Shift+click item 3 — should extend from anchor (1) to 3
    let center = tree.bounds(children[3]).center();
    tree.dispatch_event(teksilo_core::event::WidgetEvent::pointer_down(
        center,
        teksilo_core::event::PointerButton::Primary,
        Modifiers::SHIFT,
    ));

    let selected = selection.selected_indices();
    assert_eq!(
        selected,
        vec![1, 2, 3],
        "Shift+click should select range 1..=3, got {:?}",
        selected
    );
}

// --- Scroll boundary tests ---

#[test]
fn scroll_changes_visible_items() {
    // 100 items at 30px each. Viewport 300px → ~10 visible at a time.
    let model = ListModel::from_vec((0..100).collect());
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), move |i, _item, _selected| {
            // Encode model index in the leaf width so we can verify which items are visible
            Box::new(FixedLeaf(i as f32, 30.0))
        })
        .item_height(30.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Initially: items near index 0 should be visible
    let children = row_ids(&tree, lv_id);
    let first_y = tree.bounds(children[0]).y;
    assert!(
        first_y.abs() < 30.0,
        "First visible item should be near the top, got y={}",
        first_y
    );

    // Scroll down by 1500px (50 items * 30px)
    tree.dispatch_event(teksilo_core::event::WidgetEvent::scroll(
        teksilo_core::event::ScrollDelta::Pixels { x: 0.0, y: 1500.0 },
        Default::default(),
    ));
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // After scroll: the first item's Y should be near 0 (scroll offset applied),
    // and crucially it should NOT be the same items as before scroll.
    let children_after = row_ids(&tree, lv_id);
    let item_count_after = children_after.len() - 1;
    assert!(
        item_count_after > 0,
        "Should have visible items after scroll"
    );

    // The first visible item after scrolling 1500px should be positioned
    // near the top of the viewport. Its model position is ~index 50 (1500/30),
    // so its pre-scroll Y would have been 1500. After scroll offset, it's near 0.
    let first_y_after = tree.bounds(children_after[0]).y;
    assert!(
        first_y_after < 300.0,
        "First item should be in viewport after scroll, got y={}",
        first_y_after
    );

    // The pre-scroll first item was at y≈0. After scrolling, the first rendered
    // item should be at a different content position (not the same item).
    // We can verify by checking that the first item's Y is NOT at the same
    // content position as before. Before: item index 0 at y=0.
    // After: the first rendered item's content Y = first_y_after + 1500 ≈ 1500,
    // which corresponds to index ~50. So it's different items.
    // More directly: if we had the same items, their Y would be far outside
    // the viewport (y = 0 - 1500 = -1500), but we see y < 300.
    // This proves the ListView rebuilt with a different visible range.

    // Also verify we still have roughly the right count (not all 100)
    assert!(
        item_count_after < 30,
        "Should still be virtualized after scroll, got {} items",
        item_count_after
    );
}

// --- AccessKit tests ---

#[test]
fn list_item_has_a11y_role() {
    let (mut tree, lv_id, _model) = make_list_view(3, 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // The body pane's children are the ListItemWrappers (the scrollbar is the
    // ListView's own last child, one level up)
    let children = row_ids(&tree, lv_id);
    let info = tree.accessibility_node(children[0]);
    assert_eq!(
        info.role(),
        teksilo_core::accesskit::Role::ListBoxOption,
        "Item wrapper should have ListBoxOption role"
    );
}

// --- Alt+Arrow reorder test ---

#[test]
fn alt_arrow_moves_one_step_per_press_across_rebuilds() {
    // Regression for the "moves several lines per press" bug: rebuilds
    // were accumulating on_key handlers via HandlerSet merge semantics,
    // so the Nth Alt+Arrow press fired the reorder N times. Force a few
    // rebuilds (by mutating the selection signal) before pressing the
    // key, then confirm the item moves exactly one position.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(vec![10, 20, 30, 40, 50]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel_clone = selection.clone();
    let model_clone = model.clone();

    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model_clone, move |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .selection(sel_clone)
        .reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Force several rebuilds by toggling the selection a few times.
    // Each rebuild would previously merge a fresh on_key handler onto the
    // existing chain.
    for i in 0..3 {
        selection.select(i);
        tree.layout(SizeProposal::exact(400.0, 300.0));
    }

    selection.select(0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    tree.focus(lv_id);
    tree.dispatch_event(teksilo_core::event::WidgetEvent::KeyDown {
        key: Key::ArrowDown,
        modifiers: Modifiers::ALT,
        text: None,
    });

    // Expect a single swap: [10,20,30,40,50] → [20,10,30,40,50].
    assert_eq!(model.with_item(0, |v| *v), Some(20));
    assert_eq!(model.with_item(1, |v| *v), Some(10));
    assert_eq!(model.with_item(2, |v| *v), Some(30));
}

/// A 100-row list, ~10 rows to a viewport, focused and ready for keys.
/// Returns the scroll signal too, so a test can assert that a key moved
/// the viewport and not just the selection.
fn keyboard_fixture(
    mode: teksilo_data::SelectionMode,
) -> (
    WidgetTree,
    teksilo_data::SelectionModel,
    Signal<f32>,
    SizeProposal,
) {
    use teksilo_data::SelectionModel;
    let model = ListModel::from_vec((0..100usize).collect());
    let selection = SelectionModel::new(mode);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let view = ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
        .item_height(20.0)
        .selection(sel);
    let scroll = view.scroll_y_signal().clone();
    let lv = tree.add(view);
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    tree.focus(lv);
    (tree, selection, scroll, p)
}

#[test]
fn home_and_end_reach_the_ends_of_the_collection() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, selection, _scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Single);
    selection.select(40);

    tree.press_key(Key::End, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(selection.selected_indices(), vec![99]);

    tree.press_key(Key::Home, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(selection.selected_indices(), vec![0]);
}

#[test]
fn home_and_end_scroll_the_row_they_land_on_into_view() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, selection, scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Single);
    selection.select(0);
    tree.layout(p);

    tree.press_key(Key::End, Modifiers::NONE);
    tree.layout(p);
    // 100 rows of 20 dp in a 200 dp viewport: the last row is only visible
    // once the offset reaches the bottom of the content.
    let at_end = scroll.get();
    assert!(
        at_end > 1500.0,
        "End should scroll to the bottom of the content, got {at_end}"
    );

    tree.press_key(Key::Home, Modifiers::NONE);
    tree.layout(p);
    assert!(scroll.get() < 1.0, "Home should scroll back to the top");
}

#[test]
fn the_accelerator_moves_the_cursor_without_disturbing_the_selection() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, selection, _scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Multi);
    selection.select(40);

    // Ctrl/⌘+End walks the cursor to the last row and leaves row 40 picked
    // — the rule GTK4 applies to every navigation key and Qt in its
    // multi-selection modes, and the one Ctrl+Arrow already followed here.
    tree.press_key(Key::End, Modifiers::COMMAND);
    tree.layout(p);
    assert_eq!(selection.selected_indices(), vec![40]);

    tree.press_key(Key::Home, Modifiers::COMMAND);
    tree.layout(p);
    assert_eq!(selection.selected_indices(), vec![40]);

    // And Ctrl/⌘+PageDown, the third navigation key, follows the same rule.
    tree.press_key(Key::PageDown, Modifiers::COMMAND);
    tree.layout(p);
    assert_eq!(selection.selected_indices(), vec![40]);
}

#[test]
fn shift_end_then_shift_home_selects_one_range_not_the_whole_list() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, selection, _scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Multi);
    selection.select(10);

    tree.press_key(Key::End, Modifiers::SHIFT);
    tree.layout(p);
    assert_eq!(selection.count(), 90, "10..=99");

    tree.press_key(Key::Home, Modifiers::SHIFT);
    tree.layout(p);
    assert_eq!(
        selection.selected_indices(),
        (0..=10).collect::<Vec<_>>(),
        "reversing the gesture must shrink the range, not union with it"
    );
}

#[test]
fn ctrl_shift_end_extends_without_losing_an_earlier_pick() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, selection, _scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Multi);
    selection.select(0);
    selection.toggle(95); // a disjoint pick; anchor moves to 95

    tree.press_key(Key::End, Modifiers::COMMAND | Modifiers::SHIFT);
    tree.layout(p);
    let got = selection.selected_indices();
    assert_eq!(got.first().copied(), Some(0), "the earlier pick survives");
    assert_eq!(got.last().copied(), Some(99));
    assert_eq!(got.len(), 6, "0 plus 95..=99");
}

#[test]
fn ctrl_shift_a_deselects_everything() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, selection, _scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Multi);
    tree.press_key(Key::A, Modifiers::COMMAND);
    tree.layout(p);
    assert_eq!(selection.count(), 100);

    tree.press_key(Key::A, Modifiers::COMMAND | Modifiers::SHIFT);
    tree.layout(p);
    assert_eq!(selection.count(), 0);
}

#[test]
fn select_all_follows_a_rebind_and_deselect_all_stays_on_its_chord() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::shortcut::{KeyStroke, StandardEdit};
    let (mut tree, selection, _scroll, p) = keyboard_fixture(teksilo_data::SelectionMode::Multi);
    tree.shortcut_registry_mut().rebind_primary(
        StandardEdit::SelectAll.id(),
        Some(KeyStroke::new(Key::Q, Modifiers::COMMAND)),
    );

    tree.press_key(Key::A, Modifiers::COMMAND);
    tree.layout(p);
    assert_eq!(selection.count(), 0, "the replaced chord selects nothing");

    tree.press_key(Key::Q, Modifiers::COMMAND);
    tree.layout(p);
    assert_eq!(selection.count(), 100, "the new chord selects every row");

    // Deselect-all is not a standard edit command; it keeps its chord.
    tree.press_key(Key::A, Modifiers::COMMAND | Modifiers::SHIFT);
    tree.layout(p);
    assert_eq!(selection.count(), 0);
}

#[test]
fn page_down_up_moves_selection_by_viewport() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..100usize).collect());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    let p = SizeProposal::exact(400.0, 200.0); // ~10 rows visible
    tree.layout(p);
    tree.focus(lv);
    selection.select(0);

    tree.press_key(Key::PageDown, Modifiers::NONE);
    tree.layout(p);
    let after_pgdn = selection.selected_indices()[0];
    assert!(
        after_pgdn >= 8,
        "PageDown should advance ~one viewport of rows, got {after_pgdn}"
    );
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().get());
    assert!(scroll > 0.0, "PageDown scrolls to follow, got {scroll}");

    tree.press_key(Key::PageUp, Modifiers::NONE);
    tree.layout(p);
    assert!(
        selection.selected_indices()[0] < after_pgdn,
        "PageUp should move selection back up"
    );
}

#[test]
fn space_toggles_selection_enter_activates() {
    use std::cell::Cell;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..5usize).collect());
    let selection = SelectionModel::new(SelectionMode::Multi);
    let sel = selection.clone();
    let activated = Rc::new(Cell::new(None));
    let act = activated.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel)
            .on_activate(move |i, _ctx| act.set(Some(i))),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);

    // Move the cursor to row 2: the first Down lands ON row 0 (it does not
    // skip it), so it takes three.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![2]);
    assert_eq!(activated.get(), None, "arrows never activate");

    // Space toggles the focused row's selection OFF (Multi), no activate.
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(
        selection.selected_indices().is_empty(),
        "Space toggles row 2 off in Multi mode"
    );
    assert_eq!(activated.get(), None, "Space must NOT activate");

    // Enter activates the focused row (and selects it).
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert_eq!(activated.get(), Some(2), "Enter activates the focused row");
}

#[test]
fn ctrl_a_selects_all_in_multi_mode() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..6usize).collect());
    let selection = SelectionModel::new(SelectionMode::Multi);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);
    tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(selection.selected_indices().len(), 6, "Ctrl+A selects all");
}

#[test]
fn ctrl_arrow_moves_cursor_without_selecting_in_multi_mode() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..6usize).collect());
    let selection = SelectionModel::new(SelectionMode::Multi);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);

    // Plain Arrow still selects (the first Down lands ON row 0).
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![0]);

    // Ctrl+ArrowDown moves the cursor without touching the selection.
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(
        selection.selected_indices(),
        vec![0],
        "Ctrl+ArrowDown must leave the selection unchanged"
    );
    let focused = with_list_view::<usize, _>(&tree, lv, |v| v.focused_index.get());
    assert_eq!(focused, Some(1), "Ctrl+ArrowDown moves the cursor to row 1");

    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(selection.selected_indices(), vec![0], "still unchanged");
    let focused = with_list_view::<usize, _>(&tree, lv, |v| v.focused_index.get());
    assert_eq!(focused, Some(2));

    // Ctrl+Space toggles the now-focused row (row 2) on, adding to —
    // not replacing — the existing selection.
    tree.press_key(Key::Space, Modifiers::CTRL);
    assert_eq!(selection.selected_indices(), vec![0, 2]);

    // Ctrl+Space again toggles it back off.
    tree.press_key(Key::Space, Modifiers::CTRL);
    assert_eq!(selection.selected_indices(), vec![0]);

    // Plain Arrow after a Ctrl-cursor move still replaces the
    // selection with the new cursor position (select-follow).
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![3]);
}

/// In a single selection the accelerator has nothing to assemble, so it moves
/// the selection with the cursor rather than leaving a second current row
/// behind it: the row the view announces stays the row every action reads.
/// A multiple selection keeps its cursor-only walk (the test above).
#[test]
fn ctrl_arrow_moves_the_selection_with_the_cursor_in_single_mode() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..6usize).collect());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);

    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![0]);

    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(
        selection.selected_indices(),
        vec![1],
        "Ctrl+ArrowDown selects in Single mode"
    );
    let focused = with_list_view::<usize, _>(&tree, lv, |v| v.focused_index.get());
    assert_eq!(focused, Some(1), "and the cursor is on the selected row");

    tree.press_key(Key::ArrowUp, Modifiers::CTRL);
    assert_eq!(selection.selected_indices(), vec![0]);
}

/// The edge-and-page keys follow the same rule: in a single selection the
/// accelerator moves the selection with the cursor. Pressed with
/// `Modifiers::COMMAND`, which is what `list_nav` reads for this family (⌘ on
/// macOS), so the test states the rule on every platform.
#[test]
fn the_accelerator_moves_the_selection_with_the_cursor_in_single_mode() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..100usize).collect());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    tree.focus(lv);
    selection.select(40);

    // Each key moves from where the previous one left the two, so every
    // press has somewhere to go.
    for key in [Key::End, Key::Home, Key::PageDown, Key::PageUp] {
        let before = selection.selected_indices();
        tree.press_key(key, Modifiers::COMMAND);
        tree.layout(p);
        let selected = selection.selected_indices();
        assert_ne!(
            selected, before,
            "the accelerator with {key:?} moves the selection"
        );
        let focused = with_list_view::<usize, _>(&tree, lv, |v| v.focused_index.get());
        assert_eq!(
            selected,
            focused.into_iter().collect::<Vec<_>>(),
            "onto the cursor's row, after {key:?}"
        );
    }
}

/// The row a screen reader is told is current, by model index — what
/// `accesskit_consumer` resolves before an adapter announces a focus change.
fn announced_row(tree: &mut WidgetTree) -> Option<usize> {
    let snapshot = tree.accessibility_tree_snapshot();
    let consumer = accesskit_consumer::Tree::new(snapshot, true);
    let state = consumer.state();
    let focused = state.node_by_id(state.focus_id()?)?;
    focused.active_descendant()?.position_in_set()
}

/// A selection the application writes moves the row a screen reader announces,
/// in a single selection, even after the user has navigated.
///
/// The keyboard's own cursor used to stay on the row the user last reached:
/// arrow to a row, then have the application land somewhere else (the
/// "back to today" a list does on every arrival), and the platform went on
/// announcing the old row while every action read the new one. The keyboard
/// continued from the old row too.
#[test]
fn a_selection_set_from_outside_moves_the_announced_row_in_single_mode() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10usize).collect());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    tree.focus(lv);
    for _ in 0..3 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
    }
    tree.layout(p);
    assert_eq!(announced_row(&mut tree), Some(2), "the user reached row 2");

    selection.select(7);
    tree.layout(p);
    assert_eq!(
        announced_row(&mut tree),
        Some(7),
        "the application's selection is the row announced"
    );
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![8],
        "and the keyboard continues from it"
    );

    // An emptied selection has no row to hand the cursor to, so the cursor
    // stays where it was.
    selection.clear();
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![9]);
}

/// A multiple selection keeps its cursor where the user left it: walking the
/// cursor away from the selection is how one is assembled.
#[test]
fn a_selection_set_from_outside_leaves_a_multi_selection_cursor_alone() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec((0..10usize).collect());
    let selection = SelectionModel::new(SelectionMode::Multi);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);
    for _ in 0..3 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
    }

    selection.select(7);
    let focused = with_list_view::<usize, _>(&tree, lv, |v| v.focused_index.get());
    assert_eq!(focused, Some(2), "the cursor stays on row 2");
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![3]);
}

/// A keyed selection on a row this list does not show — a key another view
/// sharing the model shows, or one this list filters out — gives the cursor no
/// row to go to, so the cursor stays where the user left it.
#[test]
fn a_keyed_selection_on_a_row_this_list_hides_leaves_the_cursor_alone() {
    use std::rc::Rc;
    use teksilo_core::ObserverHandle;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{KeyedSelectionModel, ListDataSource, SelectionMode};

    struct KeyedSource {
        items: Vec<(u64, usize)>,
    }
    impl ListDataSource for KeyedSource {
        type Item = usize;
        type Key = u64;
        fn len(&self) -> usize {
            self.items.len()
        }
        fn with_item<R>(&self, i: usize, f: impl FnOnce(&usize) -> R) -> Option<R> {
            self.items.get(i).map(|(_, v)| f(v))
        }
        fn key_at(&self, i: usize) -> Option<u64> {
            self.items.get(i).map(|(k, _)| *k)
        }
        fn index_of(&self, key: &u64) -> Option<usize> {
            self.items.iter().position(|(k, _)| k == key)
        }
        fn observe_changes(
            &self,
            _f: impl Fn(&teksilo_data::DataChange) + 'static,
        ) -> ObserverHandle {
            ObserverHandle::new(Rc::new(()) as Rc<dyn std::any::Any>, 0, Rc::new(|_| {}))
        }
    }

    let keyed = KeyedSelectionModel::<u64>::new(SelectionMode::Single);
    let source = KeyedSource {
        items: vec![(10, 100), (20, 200), (30, 300)],
    };
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::from_source_keyed(source, keyed.clone(), |_i, _v, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.focus(lv);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(keyed.selected_keys(), vec![20]);

    keyed.select(99);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        keyed.selected_keys(),
        vec![30],
        "the next row after the cursor, not the first row"
    );
}

/// Type-ahead searches from the cursor, and a selection the application set
/// is the cursor — like every other reader of it.
#[test]
fn type_ahead_searches_from_a_selection_set_from_outside() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(
        ["Banana", "Apple", "Blueberry", "Cherry", "Bilberry"]
            .map(String::from)
            .to_vec(),
    );
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel)
            .type_ahead_label(|s: &String| s.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![1], "Apple");

    selection.select(4);
    tree.press_key(Key::B, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![0],
        "after Bilberry the search wraps to Banana"
    );
}

#[test]
fn type_ahead_jumps_to_matching_row() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(vec![
        "Apple".to_string(),
        "Banana".to_string(),
        "Cherry".to_string(),
        "Cranberry".to_string(),
        "Date".to_string(),
    ]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel)
            .type_ahead_label(|s: &String| s.clone()),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);
    selection.select(0);

    // Type 'c' → jumps to "Cherry" (first item after 0 starting with c).
    tree.press_key(Key::C, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![2], "'c' → Cherry");

    // Type 'r' within timeout → buffer "cr" → "Cranberry".
    tree.press_key(Key::R, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![3], "'cr' → Cranberry");
}

#[test]
fn type_ahead_buffer_survives_rebuild() {
    // The persistent-field design under test: each keystroke changes the
    // selection, which schedules a rebuild. Force that rebuild between the
    // two keystrokes; the accumulated buffer ("c" then "cr") must survive,
    // or multi-char search is impossible.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(vec![
        "Apple".to_string(),
        "Cherry".to_string(),
        "Cranberry".to_string(),
    ]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let p = SizeProposal::exact(400.0, 200.0);
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel)
            .type_ahead_label(|s: &String| s.clone()),
    );
    tree.layout(p);
    tree.focus(lv);
    selection.select(0);

    tree.press_key(Key::C, Modifiers::NONE); // → Cherry (idx 1)
    assert_eq!(selection.selected_indices(), vec![1]);
    tree.layout(p); // <-- the rebuild that would reset a build()-local buffer
    tree.press_key(Key::R, Modifiers::NONE); // "cr" → Cranberry (idx 2)
    assert_eq!(
        selection.selected_indices(),
        vec![2],
        "buffer 'c' must survive the rebuild so 'cr' matches Cranberry"
    );
}

#[test]
fn page_down_on_short_list_jumps_to_last_without_panic() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    // 3 rows in a 200px (~10-row) viewport — content shorter than a page.
    let model = ListModel::from_vec((0..3usize).collect());
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel = selection.clone();
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, move |_i, _it, _s| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .selection(sel),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.focus(lv);
    selection.select(0);
    tree.press_key(Key::PageDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![2], "PageDown → last row");
    tree.press_key(Key::PageDown, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![2], "stays at last");
    tree.press_key(Key::PageUp, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![0], "PageUp → first row");
}

#[test]
fn alt_arrow_reorders_item() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(vec![10, 20, 30, 40, 50]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel_clone = selection.clone();
    let model_clone = model.clone();

    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model_clone.clone(), move |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .selection(sel_clone)
        .reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Select item at index 2 (value 30)
    selection.select(2);

    // Focus the ListView and press Alt+ArrowDown
    tree.focus(lv_id);
    tree.dispatch_event(teksilo_core::event::WidgetEvent::KeyDown {
        key: Key::ArrowDown,
        modifiers: Modifiers::ALT,
        text: None,
    });

    // Item 30 should now be at index 3
    assert_eq!(model.with_item(3, |v| *v), Some(30));
    assert_eq!(model.with_item(2, |v| *v), Some(40));
}

/// A keyboard move says where the row went once focus is on it. The move
/// makes the moved row the list's current row, a focus change to every
/// adapter, and the adapters raise an update's announcements ahead of its
/// focus event. `tools/reader/` heard Orca cut every move announcement
/// raised that way for the reading of the row.
#[test]
fn a_keyboard_move_is_heard_after_focus_lands_on_the_moved_row() {
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};
    use teksilo_widgets_testkit::heard_test::{Heard, Listener};

    let model = ListModel::from_vec(vec![10, 20, 30, 40, 50]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .selection(selection.clone())
        .reorderable(true),
    );
    let lay_out = |tree: &mut WidgetTree| tree.layout(SizeProposal::exact(400.0, 300.0));
    lay_out(&mut tree);
    selection.select(2);
    tree.focus(lv_id);
    lay_out(&mut tree);
    let mut listener = Listener::attach(&mut tree);

    tree.press_key(Key::ArrowDown, Modifiers::ALT);
    lay_out(&mut tree);
    assert_eq!(model.with_item(3, |v| *v), Some(30));
    let heard = listener.heard(&mut tree);
    let focus = heard.iter().position(|h| matches!(h, Heard::Focus(_)));
    let moved = heard
        .iter()
        .position(|h| *h == Heard::Live("Moved to 4 of 5".to_string()));
    assert!(
        focus.is_some() && moved.is_some(),
        "the reader is told of the new current row and of the move: {heard:?}"
    );
    assert!(
        moved > focus,
        "the move was announced ahead of the focus change to the moved row, \
         and Orca stops speaking to read the row: {heard:?}"
    );
}

// --- Drag-and-drop integration tests ---

/// Build a reorderable ListView at the tree root with the given values.
/// Returns (tree, ListView id, model).
fn make_reorderable_list(
    values: Vec<usize>,
    item_height: f32,
) -> (WidgetTree, WidgetId, ListModel<usize>) {
    let model = ListModel::from_vec(values);
    let model_clone = model.clone();
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model_clone, move |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, item_height))
        })
        .item_height(item_height)
        .reorderable(true),
    );
    (tree, lv_id, model)
}

/// Run a full drag gesture: PointerDown on source, Move to cross threshold,
/// Move to target, Up.
fn drag_item(tree: &mut WidgetTree, from: Point, to: Point) {
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    tree.dispatch_event(WidgetEvent::pointer_down(
        from,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    // Cross drag threshold (default 5px)
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x + 10.0, from.y)));
    tree.dispatch_event(WidgetEvent::pointer_move(to));
    tree.dispatch_event(WidgetEvent::pointer_up(
        to,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
}

#[test]
fn drag_reorders_item_downward() {
    let (mut tree, lv_id, model) = make_reorderable_list(vec![10, 20, 30, 40, 50], 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Source: item 0 (y=0..30, center y=15). Target: between item 3 and 4
    // (y=120; insertion index = round((120 + 15) / 30) = 4 → after index-shift = 3).
    let children = row_ids(&tree, lv_id);
    let from = tree.bounds(children[0]).center();
    let to = Point::new(from.x, 120.0);
    drag_item(&mut tree, from, to);

    // After move: [20, 30, 40, 10, 50]
    assert_eq!(model.with_item(0, |v| *v), Some(20));
    assert_eq!(model.with_item(3, |v| *v), Some(10));
    assert_eq!(model.with_item(4, |v| *v), Some(50));
}

#[test]
fn drag_reorders_item_upward() {
    let (mut tree, lv_id, model) = make_reorderable_list(vec![10, 20, 30, 40, 50], 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Source: item 3 (value 40, y=90..120, center y=105). Target: y=15 (just
    // below top → insertion index 1).
    let children = row_ids(&tree, lv_id);
    let from = tree.bounds(children[3]).center();
    let to = Point::new(from.x, 15.0);
    drag_item(&mut tree, from, to);

    // After move: [10, 40, 20, 30, 50]
    assert_eq!(model.with_item(1, |v| *v), Some(40));
    assert_eq!(model.with_item(2, |v| *v), Some(20));
    assert_eq!(model.with_item(3, |v| *v), Some(30));
}

#[test]
fn reorderable_drag_routes_to_source_accept_drop() {
    // The redesign's core: a reorderable ListView routes the drop to the
    // SOURCE's accept_drop. A source can apply the move to its own store
    // (`ListModel` does) or, for an externally-owned store, capture it and
    // reconcile later. This source captures (from, to) WITHOUT mutating,
    // proving the controlled path with no on_reorder hook.
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_core::ObserverHandle;
    use teksilo_data::{
        DragEligibility, DragSource, DropCommit, DropPosition, DropQuery, DropResponse,
        ListDataSource,
    };

    struct CapturingSource {
        items: Vec<usize>,
        captured: Rc<RefCell<Vec<(usize, usize)>>>,
    }
    impl ListDataSource for CapturingSource {
        type Item = usize;
        type Key = usize;
        fn len(&self) -> usize {
            self.items.len()
        }
        fn with_item<R>(&self, i: usize, f: impl FnOnce(&usize) -> R) -> Option<R> {
            self.items.get(i).map(f)
        }
        fn key_at(&self, i: usize) -> Option<usize> {
            (i < self.items.len()).then_some(i)
        }
        fn observe_changes(
            &self,
            _f: impl Fn(&teksilo_data::DataChange) + 'static,
        ) -> ObserverHandle {
            let inner: Rc<dyn std::any::Any> = Rc::new(());
            ObserverHandle::new(inner, 0, Rc::new(|_| {}))
        }
        fn drag(&self, _k: &usize) -> DragEligibility {
            DragEligibility::CanDrag
        }
        fn can_accept(&self, q: &DropQuery<'_, usize>) -> DropResponse {
            match &q.source {
                DragSource::SameView { .. } if q.position != DropPosition::Into => {
                    DropResponse::Accept
                }
                _ => DropResponse::Reject,
            }
        }
        fn accept_drop(&self, c: DropCommit<'_, usize>) -> bool {
            let DragSource::SameView { key: from } = c.source else {
                return false;
            };
            let target = c.target;
            let shift = if from < target { 1 } else { 0 };
            let to = match c.position {
                DropPosition::Before => target.saturating_sub(shift),
                DropPosition::After => (target + 1).saturating_sub(shift),
                DropPosition::Into => return false,
            };
            // Controlled: capture the resolved move, do NOT mutate `items`.
            self.captured.borrow_mut().push((from, to));
            true
        }
    }

    let captured: Rc<RefCell<Vec<(usize, usize)>>> = Rc::new(RefCell::new(Vec::new()));
    let source = CapturingSource {
        items: vec![10, 20, 30, 40, 50],
        captured: captured.clone(),
    };
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::from_source(source, move |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Drag item 0 down to y=120 → insertion index 4 → (target 4, Before),
    // which the source resolves to the move (from 0, to 3).
    let children = row_ids(&tree, lv_id);
    let from = tree.bounds(children[0]).center();
    let to = Point::new(from.x, 120.0);
    drag_item(&mut tree, from, to);

    assert_eq!(
        *captured.borrow(),
        vec![(0, 3)],
        "the drop is routed to the source's accept_drop with the resolved move"
    );
}

#[test]
fn drag_emits_items_moved_change() {
    use std::cell::Cell;
    use std::rc::Rc;
    use teksilo_data::DataChange;

    let (mut tree, lv_id, model) = make_reorderable_list(vec![10, 20, 30, 40, 50], 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let moved = Rc::new(Cell::new(None::<(usize, usize)>));
    let moved_clone = moved.clone();
    let handle = model.observe_changes(move |change| {
        if let DataChange::ItemsMoved { from, to, .. } = change {
            moved_clone.set(Some((*from, *to)));
        }
    });

    // Drag item 0 down to index 3
    let children = row_ids(&tree, lv_id);
    let from = tree.bounds(children[0]).center();
    let to = Point::new(from.x, 120.0);
    drag_item(&mut tree, from, to);

    assert_eq!(moved.get(), Some((0, 3)));
    drop(handle);
}

#[test]
fn drag_drop_accounts_for_scroll_offset() {
    // 20 items, 30px each (total 600px). Scroll by 60px (2 items) so that
    // item 2 sits at tree y=0.
    let (mut tree, _lv_id, model) = make_reorderable_list((0..20).collect(), 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // The Scroll event only dispatches to the hovered or focused widget.
    // Move the pointer over the ListView so it becomes hovered.
    tree.pointer_move(Point::new(50.0, 50.0));
    tree.dispatch_event(teksilo_core::event::WidgetEvent::scroll(
        teksilo_core::event::ScrollDelta::Pixels { x: 0.0, y: 60.0 },
        Default::default(),
    ));
    // Wheel scrolling animates; complete it so the offset is the full
    // 60px before the drag math runs.
    tree.tick_animations(std::time::Duration::from_millis(200));
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Drag from tree y=15 (center of item 2) down to tree y=120 (middle
    // of viewport). In the on_drop handler: content_y = 120 + 60 = 180,
    // target_index = (180 + 15) / 30 = 6. Source index = 2, from < to, so
    // adjusted_to = 5. move_item(2, 5) gives [0, 1, 3, 4, 5, 2, 6, ...].
    let from = Point::new(50.0, 15.0);
    let to = Point::new(50.0, 120.0);
    drag_item(&mut tree, from, to);

    assert_eq!(
        model.with_item(5, |v| *v),
        Some(2),
        "Item 2 should land at index 5 after drag with scroll offset"
    );
    assert_eq!(
        model.with_item(2, |v| *v),
        Some(3),
        "Item 3 should shift up to index 2"
    );
}

#[test]
fn click_selects_item_on_reorderable_list_with_selection() {
    // Regression — the user reports that after the recent framework
    // round they can drag but not select. Reproduce the exact combo:
    // a ListView that is BOTH reorderable and selectable, a simple
    // click (PointerDown + PointerUp at the same point, no move),
    // and assert:
    //   1. the SelectionModel signal updates, AND
    //   2. a subsequent rebuild re-invokes the delegate with the new
    //      `selected` flag so the view actually reflects the change.
    use std::cell::Cell;
    use std::rc::Rc;
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(vec![10, 20, 30, 40, 50]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel_clone = selection.clone();
    let model_clone = model.clone();

    // Record which indices were delegated as `selected=true` on each
    // build pass so we can assert post-click rebuild.
    let selected_rebuilds: Rc<std::cell::RefCell<Vec<Vec<usize>>>> =
        Rc::new(std::cell::RefCell::new(Vec::new()));
    let current_pass: Rc<Cell<Vec<usize>>> = Rc::new(Cell::new(Vec::new()));
    let _sr = selected_rebuilds.clone();
    let cp = current_pass.clone();

    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model_clone, move |index, _item, selected| {
            if selected {
                let mut acc = cp.take();
                acc.push(index);
                cp.set(acc);
            }
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .selection(sel_clone)
        .reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    selected_rebuilds.borrow_mut().push(current_pass.take());

    // Click item 2.
    let children = row_ids(&tree, lv_id);
    tree.click(children[2]);

    // 1. Selection model updated.
    assert_eq!(selection.selected_indices(), vec![2]);

    // 2. A layout tick after the click must rebuild and deliver the
    //    new selection state to the delegate.
    tree.layout(SizeProposal::exact(400.0, 300.0));
    selected_rebuilds.borrow_mut().push(current_pass.take());

    let passes = selected_rebuilds.borrow().clone();
    assert_eq!(
        passes[0],
        Vec::<usize>::new(),
        "initial build: nothing selected"
    );
    assert_eq!(
        passes[1],
        vec![2],
        "post-click rebuild should deliver selected=true for item 2"
    );
}

#[test]
fn drag_survives_rebuild_triggered_by_selection() {
    // Regression: user clicks a list row (with .selection() set), which
    // fires the selection handler → marks the ListView for rebuild. The
    // same PointerDown also arms the DragRecognizer on the item wrapper
    // and installs pointer capture at that wrapper. When rebuild runs,
    // the OLD wrapper is destroyed and NEW wrappers are created. Without
    // revalidating `pointer_captured_by`, the next PointerMove is routed
    // to the destroyed wrapper id and silently dropped, so the drag
    // gesture never progresses past DragRecognizer::Pending and the user
    // can select but not drag.
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};

    let model = ListModel::from_vec(vec![10, 20, 30, 40, 50]);
    let selection = SelectionModel::new(SelectionMode::Single);
    let sel_clone = selection.clone();
    let model_clone = model.clone();

    let mut tree = WidgetTree::new();
    let _lv_id = tree.add(
        ListView::new(model_clone, move |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height(30.0)
        .selection(sel_clone)
        .reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Click-and-drag item 0 down to row 3.
    //
    // PointerDown: fires the selection handler on the wrapper — this
    // trips the selection signal, which dirty-marks the ListView for
    // rebuild. Bubble reaches the wrapper, arms the gesture arena, and
    // captures the pointer at the old wrapper id.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 15.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    // Force the rebuild to run *before* the drag progresses — this is
    // the ordering the real app hits because layout runs between the
    // PointerDown and the first PointerMove. Old wrappers are destroyed
    // here; new ones take their place with different widget ids.
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Cross drag threshold.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(60.0, 15.0)));
    // Move to target.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(60.0, 120.0)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(60.0, 120.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    // Item 0 (value 10) should have moved to index 3.
    assert_eq!(
        model.with_item(3, |v| *v),
        Some(10),
        "Drag must complete even after the selection-triggered rebuild \
         destroyed the originally-captured wrapper"
    );
}

#[test]
fn lazy_loading_rows_render_placeholders_and_request_the_window() {
    // A windowed source with nothing resident: every visible row is
    // `Loading`, so the ListView must render placeholder skeletons (not
    // skip the rows) and nudge the source to load the realized window.
    use std::cell::RefCell;
    use std::ops::Range;
    use std::rc::Rc;
    use teksilo_core::ObserverHandle;
    use teksilo_data::{ListDataSource, RowState};

    struct Windowed {
        total: usize,
        requested: Rc<RefCell<Vec<Range<usize>>>>,
    }
    impl ListDataSource for Windowed {
        type Item = usize;
        type Key = usize;
        fn len(&self) -> usize {
            self.total
        }
        fn with_item<R>(&self, _i: usize, _f: impl FnOnce(&usize) -> R) -> Option<R> {
            None // nothing resident yet
        }
        fn key_at(&self, i: usize) -> Option<usize> {
            (i < self.total).then_some(i)
        }
        fn row_state(&self, _i: usize) -> RowState {
            RowState::Loading
        }
        fn request_window(&self, range: Range<usize>) {
            self.requested.borrow_mut().push(range);
        }
        fn observe_changes(
            &self,
            _f: impl Fn(&teksilo_data::DataChange) + 'static,
        ) -> ObserverHandle {
            let inner: Rc<dyn std::any::Any> = Rc::new(());
            ObserverHandle::new(inner, 0, Rc::new(|_| {}))
        }
    }

    let requested = Rc::new(RefCell::new(Vec::new()));
    let source = Windowed {
        total: 1000,
        requested: requested.clone(),
    };
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::from_source(source, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
            .item_height(30.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // 300px / 30px = 10 visible + buffer → the loading rows are realized as
    // placeholder child widgets (children minus the scrollbar), NOT skipped.
    let placeholder_rows = row_ids(&tree, lv_id).len();
    assert!(
        placeholder_rows >= 10,
        "loading rows must render as placeholders, got {placeholder_rows}"
    );
    // And the source was asked to load the realized window.
    assert!(
        !requested.borrow().is_empty(),
        "request_window must be called for the visible range"
    );
}

/// Helper: borrow the ListView widget at `id` via the downcast hook
/// and run a closure against it.
fn with_list_view<T: 'static, R>(
    tree: &WidgetTree,
    id: WidgetId,
    f: impl FnOnce(&ListView<T>) -> R,
) -> R {
    let any = tree.widget_as_any(id).expect("widget exposes as_any");
    let lv = any
        .downcast_ref::<ListView<T>>()
        .expect("widget is a ListView<T>");
    f(lv)
}

#[test]
fn drop_indicator_clears_after_drop() {
    // Regression for the "insertion line lingers after drop" bug —
    // the ListView's drop_feedback Signal must be None once the
    // drag has ended, whether the drop was accepted or not.
    let (mut tree, lv_id, _model) = make_reorderable_list(vec![1, 2, 3, 4, 5], 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 105.0));

    let feedback = with_list_view::<usize, _>(&tree, lv_id, |lv| lv.drop_feedback_signal().get());
    assert!(
        feedback.is_none(),
        "drop_feedback must be cleared by on_drag_leave after drop, got {:?}",
        feedback
    );
}

#[test]
fn drag_spawns_preview_overlay_and_cleans_up() {
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    let (mut tree, _lv_id, _model) = make_reorderable_list(vec![1, 2, 3, 4, 5], 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let baseline = tree.overlay_manager().len();

    // PointerDown + threshold-crossing PointerMove starts the drag.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 15.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(60.0, 15.0)));

    assert_eq!(
        tree.overlay_manager().len(),
        baseline + 1,
        "Preview overlay should be live during drag"
    );

    // Drop — preview should be dismissed.
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(60.0, 15.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(
        tree.overlay_manager().len(),
        baseline,
        "Preview overlay should be dismissed after drop"
    );
}

#[test]
fn edge_auto_scroll_advances_scroll_y_during_drag() {
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    // 50 items, 30 px each (1500 px of content) in a 300 px viewport.
    let (mut tree, _lv_id, _model) = make_reorderable_list((0..50).collect::<Vec<usize>>(), 30.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Kick off a drag and move the pointer near the BOTTOM edge so
    // the on_drag_tick scroll delta is positive.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 15.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(60.0, 15.0)));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(60.0, 290.0)));

    // Drive layout a few times to accumulate on_drag_tick fires.
    for _ in 0..8 {
        tree.layout(SizeProposal::exact(400.0, 300.0));
    }
    let scroll_y = with_list_view::<usize, _>(&tree, _lv_id, |lv| lv.scroll_y_signal().get());
    assert!(
        scroll_y > 5.0,
        "Edge auto-scroll should have advanced scroll_y; got {scroll_y}"
    );

    // Clean up the drag.
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(60.0, 290.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
}

// -- Boundary scroll chaining -------------------------------------------

/// A ListView (40 × 30px items in a 100px viewport → 1100px of scroll)
/// stacked above a filler inside an outer ScrollArea, so chaining from the
/// inner list to the outer area is observable.
fn nested_list_fixture(inner: OverscrollBehavior) -> (WidgetTree, Signal<f32>, Signal<f32>) {
    use crate::primitives::{FixedSize, VStack};
    use crate::scroll_area::ScrollArea;
    let mut tree = WidgetTree::new();
    let model = ListModel::from_vec((0..40_usize).collect());
    let lv = ListView::new(model, move |_i, _item, _sel| {
        Box::new(FixedLeaf(180.0, 30.0))
    })
    .item_height(30.0)
    .overscroll_behavior(inner);
    let inner_y = lv.scroll_y_signal().clone();
    let lv_id = tree.add(lv);
    let viewport = tree.add(FixedSize::new().width(200.0).height(100.0).child(lv_id));
    let filler = tree.add(FixedLeaf(200.0, 200.0));
    let outer_content = tree.add(VStack::new().child(viewport).child(filler));
    let outer = ScrollArea::from_id(outer_content).smooth_scrolling(false);
    let outer_y = outer.scroll_y_signal().clone();
    let _outer = tree.add(outer);
    tree.layout(SizeProposal::exact(200.0, 150.0));
    (tree, inner_y, outer_y)
}

#[test]
fn nested_list_chains_to_outer_at_boundary() {
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, inner_y, outer_y) = nested_list_fixture(OverscrollBehavior::Chain);
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 9999.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal::exact(200.0, 150.0));
    let inner_bottom = inner_y.get();
    assert!(
        inner_bottom > 0.0,
        "inner list should scroll down; got {inner_bottom}"
    );
    assert!(
        outer_y.get() < 0.01,
        "outer must not move while the inner absorbs"
    );

    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 100.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal::exact(200.0, 150.0));
    assert!(
        (inner_y.get() - inner_bottom).abs() < 0.01,
        "inner stays clamped at bottom"
    );
    assert!(
        outer_y.get() > 0.01,
        "outer scrolled because the inner chained the boundary"
    );
}

#[test]
fn nested_list_contain_blocks_chaining() {
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, _inner_y, outer_y) = nested_list_fixture(OverscrollBehavior::Contain);
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 9999.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal::exact(200.0, 150.0));
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 100.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal::exact(200.0, 150.0));
    assert!(
        outer_y.get() < 0.01,
        "Contain must prevent chaining: outer stays put"
    );
}

#[test]
fn keyboard_selection_chases_outer_scroll_area() {
    // A 200px ListView (20 × 20px rows → scrolls internally) whose lower
    // half sits below a 100px outer ScrollArea's fold. Arrow-key selection
    // is not a focus change (the list keeps focus, `active_descendant`
    // style), so the framework's focus-driven follow never reveals the
    // selected row — `ctx.ensure_visible` must.
    use crate::primitives::{FixedSize, VStack};
    use crate::scroll_area::ScrollArea;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let mut tree = WidgetTree::new();
    let model = ListModel::from_vec((0..20_usize).collect());
    let selection = SelectionModel::new(SelectionMode::Single);
    let lv = ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(180.0, 20.0)))
        .item_height(20.0)
        .selection(selection);
    let lv_id = tree.add(lv);
    let lv_box = tree.add(FixedSize::new().width(200.0).height(200.0).child(lv_id));
    let filler = tree.add(FixedLeaf(200.0, 200.0));
    let outer_content = tree.add(VStack::new().child(lv_box).child(filler));
    let outer = ScrollArea::from_id(outer_content).smooth_scrolling(false);
    let outer_y = outer.scroll_y_signal().clone();
    let _outer = tree.add(outer);
    tree.layout(SizeProposal::exact(200.0, 100.0));

    // Focus scrolls the outer to reveal the tall list; reset so any further
    // scroll is attributable to the row-selection chase.
    tree.focus(lv_id);
    tree.layout(SizeProposal::exact(200.0, 100.0));
    outer_y.set(0.0);
    tree.layout(SizeProposal::exact(200.0, 100.0));
    assert!(outer_y.get().abs() < 0.01, "reset outer to top");

    // Select down toward the bottom rows (below the outer fold).
    for _ in 0..20 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
    }
    tree.layout(SizeProposal::exact(200.0, 100.0));

    assert!(
        outer_y.get() > 0.01,
        "selecting a row below the outer fold must scroll the enclosing \
         ScrollArea (got {})",
        outer_y.get()
    );
}

// --- Variable row heights ---

/// Collect the (y, height) bounds of the realized item children (the
/// scrollbar is always the last child), sorted by y.
fn item_spans(tree: &WidgetTree, lv_id: WidgetId) -> Vec<(f32, f32)> {
    let children = row_ids(tree, lv_id);
    let mut spans: Vec<(f32, f32)> = children[..]
        .iter()
        .map(|c| {
            let b = tree.bounds(*c);
            (b.y, b.height)
        })
        .collect();
    spans.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    spans
}

#[test]
fn exact_item_height_fn_positions_rows_at_callback_heights() {
    let heights = [100.0_f32, 20.0, 50.0];
    let model = ListModel::from_vec(vec![0_usize, 1, 2]);
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
            .item_height_fn(move |i| heights[i]),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let spans = item_spans(&tree, lv_id);
    assert_eq!(spans.len(), 3);
    assert!((spans[0].0 - 0.0).abs() < 0.01 && (spans[0].1 - 100.0).abs() < 0.01);
    assert!((spans[1].0 - 100.0).abs() < 0.01 && (spans[1].1 - 20.0).abs() < 0.01);
    assert!((spans[2].0 - 120.0).abs() < 0.01 && (spans[2].1 - 50.0).abs() < 0.01);
}

#[test]
fn exact_heights_with_spacing() {
    let heights = [100.0_f32, 20.0, 50.0];
    let model = ListModel::from_vec(vec![0_usize, 1, 2]);
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
            .item_height_fn(move |i| heights[i])
            .spacing(8.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let spans = item_spans(&tree, lv_id);
    assert!((spans[1].0 - 108.0).abs() < 0.01);
    assert!((spans[2].0 - 136.0).abs() < 0.01);
}

#[test]
fn variable_heights_virtualize() {
    let model = ListModel::from_vec((0..10_000).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
            .item_height_fn(|i| 20.0 + (i % 5) as f32 * 10.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let item_count = row_ids(&tree, lv_id).len();
    assert!(
        item_count < 40,
        "Expected fewer than 40 realized rows, got {item_count}"
    );
    assert!(
        item_count >= 8,
        "Expected at least 8 rows, got {item_count}"
    );
}

#[test]
fn auto_measure_corrects_rows_from_estimate() {
    // Delegate rows are 30 px tall; the estimate says 50. After the
    // measure pass, row 1 must sit at y = 30, not 50.
    let model = ListModel::from_vec(vec![0_usize, 1, 2, 3]);
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
            .auto_item_height(50.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let spans = item_spans(&tree, lv_id);
    assert!(
        (spans[1].0 - 30.0).abs() < 0.01,
        "row 1 should sit at measured 30, got {}",
        spans[1].0
    );
    assert!((spans[1].1 - 30.0).abs() < 0.01);
}

#[test]
fn auto_measure_under_realization_converges() {
    // Estimate 100, actual 20: the first build realizes far too few
    // rows for the viewport. The post-measure realization re-check
    // must request rebuilds until realized rows tile the viewport.
    let model = ListModel::from_vec((0..200).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
            .auto_item_height(100.0),
    );
    // Let the re-check / rebuild cycle settle.
    for _ in 0..6 {
        tree.layout(SizeProposal::exact(400.0, 300.0));
    }

    let spans = item_spans(&tree, lv_id);
    // Contiguous tiling from the top…
    let mut expected_y = spans[0].0;
    for (y, h) in &spans {
        assert!(
            (y - expected_y).abs() < 0.01,
            "rows must tile contiguously: expected y {expected_y}, got {y}"
        );
        expected_y = y + h;
    }
    // …and full viewport coverage (no gap at the bottom).
    let last_bottom = spans.last().map(|(y, h)| y + h).unwrap();
    assert!(
        last_bottom >= 300.0,
        "realized rows must cover the viewport bottom, got {last_bottom}"
    );
}

#[test]
fn auto_measure_append_preserves_measured_prefix() {
    let model = ListModel::from_vec((0..4).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .auto_item_height(50.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Rows measured to 30. Appending must keep that prefix (the
    // divergence is the old length) — row 1 stays at 30, it doesn't
    // snap back to the 50 px estimate.
    model.push(99);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let spans = item_spans(&tree, lv_id);
    assert_eq!(spans.len(), 5);
    assert!(
        (spans[1].0 - 30.0).abs() < 0.01,
        "measured prefix must survive an append, got y {}",
        spans[1].0
    );
}

#[test]
fn scrollbar_reservation_self_corrects_after_auto_measure_flips_the_decision() {
    // The scrollbar decision (and the content width it drives) is made
    // from the PRE-measure estimate, since rows can't be measured at a
    // width that itself depends on the decision. When the actual
    // measured total flips "fits without a scrollbar" into "needs
    // one", the pass that measures it places rows at the stale
    // (unreserved) width and leaves the scrollbar collapsed; the NEXT
    // pass recomputes `provisional_total` from the now-measured total
    // and corrects both. Pins that the mismatch resolves by the very
    // next layout pass — see the comment on `provisional_total` in
    // `ListView::place_children` — so a refactor can't make the
    // one-frame lag persist.
    //
    // 10 rows at the 20px estimate fit a 300px viewport (no
    // scrollbar); the same 10 rows measured at their real 40px
    // height (400px total) do not. With every row already realized
    // and no scroll-anchor shift, nothing else in this scenario
    // dirties the list for another pass — `tree.layout()` short-
    // circuits a clean tree (see `WidgetTree::layout_with_ops`'s
    // `!proposal_changed && !any_needs_layout()` guard) — so the
    // second pass is driven by a `scroll_y` touch, the same
    // `Relayout`-bound signal a real scroll/resize event would flip
    // in a live app.
    let model = ListModel::from_vec((0..10).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv = ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 40.0)))
        .auto_item_height(20.0);
    let scroll_y = lv.scroll_y_signal().clone();
    let lv_id = tree.add(lv);

    tree.layout(SizeProposal::exact(400.0, 300.0));
    let children = row_ids(&tree, lv_id);
    let item0_frame1 = tree.bounds(children[0]).width;
    let sb_frame1 = tree.bounds(scrollbar_of(&tree, lv_id)).width;
    assert!(
        (item0_frame1 - 400.0).abs() < 0.01,
        "frame 1 uses the pre-measure (no-scrollbar) decision, got width {item0_frame1}"
    );
    assert!(
        sb_frame1 < 0.01,
        "frame 1's scrollbar is still collapsed from the same stale decision, got {sb_frame1}"
    );

    // `Signal::set` always notifies (no equality skip), so setting the
    // same value still marks this list dirty for `Relayout` and forces
    // the next `layout()` to re-run `place_children`.
    scroll_y.set(0.0);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let children = row_ids(&tree, lv_id);
    let item0_frame2 = tree.bounds(children[0]).width;
    let sb_frame2 = tree.bounds(scrollbar_of(&tree, lv_id)).width;
    assert!(
        (item0_frame2 - (400.0 - SCROLLBAR_THICKNESS)).abs() < 0.01,
        "frame 2 must self-correct to the measured (needs-scrollbar) width, got {item0_frame2}"
    );
    assert!(
        (sb_frame2 - SCROLLBAR_THICKNESS).abs() < 0.01,
        "frame 2's scrollbar must appear once the measured total is known, got {sb_frame2}"
    );
}

#[test]
fn ensure_index_visible_with_variable_heights() {
    let model = ListModel::from_vec((0..100).collect::<Vec<usize>>());
    let heights = |i: usize| 20.0 + (i % 3) as f32 * 20.0; // 20/40/60
    let mut tree = WidgetTree::new();
    let lv = ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
        .item_height_fn(heights);
    let scroll = lv.scroll_y_signal().clone();
    let lv_id = tree.add(lv);
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // row_top(20) = sum of heights 0..20 = 6 full cycles (20+40+60) ×
    // 6 + 20 + 40 = 720 + 60 = … compute the prefix directly:
    let top_20: f32 = (0..20).map(heights).sum();
    let bottom_20 = top_20 + heights(20);

    tree.widget_as_any(lv_id)
        .and_then(|any| any.downcast_ref::<ListView<usize>>())
        .expect("ListView exposes itself via as_any")
        .ensure_index_visible(20);
    // Row 20 was below the viewport → scrolled so its bottom is at
    // the viewport bottom.
    assert!(
        (scroll.get() - (bottom_20 - 300.0)).abs() < 0.5,
        "scroll {} != bottom {} - viewport",
        scroll.get(),
        bottom_20
    );
}

#[test]
fn drag_insertion_with_variable_heights() {
    // Heights [40, 10, 40, 40, 40]: dropping at y = 35 (lower half of
    // the tall row 0) must insert at index 1 — the naive midpoint
    // formula would skip past the short row 1.
    let model = ListModel::from_vec(vec![10_usize, 20, 30, 40, 50]);
    let heights = [40.0_f32, 10.0, 40.0, 40.0, 40.0];
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .item_height_fn(move |i| heights.get(i).copied().unwrap_or(40.0))
        .reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Drag item 4 (value 50) up to y = 35.
    let children = row_ids(&tree, lv_id);
    let from = tree.bounds(children[4]).center();
    drag_item(&mut tree, from, Point::new(from.x, 35.0));

    // Insertion before row 1: [10, 50, 20, 30, 40].
    assert_eq!(model.with_item(1, |v| *v), Some(50));
    assert_eq!(model.with_item(2, |v| *v), Some(20));
}

// --- Cross-widget export drop (RowDragData) integration tests ---

#[allow(clippy::type_complexity)]
type Captured = Rc<RefCell<Option<(Vec<usize>, Option<Vec<usize>>)>>>;

/// Scene: `VStack { FixedSize(120)[ ListView(exportable) ], sink }` where
/// the sink records any `RowDragData<usize>` it receives. Row 0 sits at
/// window y≈15; the sink spans y=120..200 (drop at y≈160).
fn export_scene(
    values: Vec<usize>,
    mode: DragTransferMode,
) -> (WidgetTree, ListModel<usize>, SelectionModel, Captured) {
    use crate::primitives::{FixedSize, VStack};
    use teksilo_core::widget_builder::WidgetBuilder as _;
    let model = ListModel::from_vec(values);
    let sel = SelectionModel::new(teksilo_data::SelectionMode::Multi);
    let cap: Captured = Rc::new(RefCell::new(None));
    let cap2 = cap.clone();
    let lv = ListView::new(model.clone(), |_i, _item, _s| {
        Box::new(FixedLeaf(180.0, 30.0))
    })
    .item_height(30.0)
    .selection(sel.clone())
    .exportable(mode);
    let sink = FixedLeaf(180.0, 80.0).on_drop(move |mut payload, _pos, _ctx| {
        if let Some(rd) = payload.take_typed::<RowDragData<usize>>() {
            *cap2.borrow_mut() = Some((rd.rows, rd.items));
            true
        } else {
            false
        }
    });
    let mut tree = WidgetTree::new();
    tree.add(
        VStack::new()
            .spacing(0.0)
            .child(FixedSize::new().height(120.0).child(lv))
            .child(sink),
    );
    tree.layout(SizeProposal::exact(200.0, 300.0));
    (tree, model, sel, cap)
}

#[test]
fn exportable_row_drops_on_foreign_sink_with_items() {
    let (mut tree, _model, _sel, cap) = export_scene(vec![10, 20, 30], DragTransferMode::Copy);
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 160.0));
    let (rows, items) = cap.borrow().clone().expect("sink received a RowDragData");
    assert_eq!(rows, vec![0]);
    assert_eq!(items, Some(vec![10]));
}

#[test]
fn exportable_move_removes_source_row_after_foreign_accept() {
    let (mut tree, model, _sel, cap) = export_scene(vec![10, 20, 30], DragTransferMode::Move);
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 160.0));
    assert!(cap.borrow().is_some(), "sink accepted the drop");
    // Move: source row 0 (value 10) is removed once accepted elsewhere.
    assert_eq!(model.len(), 2);
    assert_eq!(model.with_item(0, |v| *v), Some(20));
}

#[test]
fn exportable_copy_leaves_source_intact() {
    let (mut tree, model, _sel, cap) = export_scene(vec![10, 20, 30], DragTransferMode::Copy);
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 160.0));
    assert!(cap.borrow().is_some());
    assert_eq!(model.len(), 3);
    assert_eq!(model.with_item(0, |v| *v), Some(10));
}

#[test]
fn exportable_multi_selection_drags_the_whole_set() {
    let (mut tree, _model, sel, cap) = export_scene(vec![10, 20, 30, 40], DragTransferMode::Copy);
    // Select rows 0 and 2, then grab row 0.
    sel.select_indices([0_usize, 2_usize], false);
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 160.0));
    let (rows, items) = cap.borrow().clone().expect("received");
    assert_eq!(rows, vec![0, 2]);
    assert_eq!(items, Some(vec![10, 30]));
}

#[test]
fn reorder_only_view_is_not_exportable() {
    // A plain reorderable (non-exportable) view carries `items: None`, so a
    // foreign sink gating on `is_export()` gets nothing usable.
    use crate::primitives::{FixedSize, VStack};
    use teksilo_core::widget_builder::WidgetBuilder as _;
    let model: ListModel<usize> = ListModel::from_vec(vec![1, 2, 3]);
    let is_export: Rc<Cell<Option<bool>>> = Rc::new(Cell::new(None));
    let probe = is_export.clone();
    let lv = ListView::new(model.clone(), |_i, _it, _s| {
        Box::new(FixedLeaf(180.0, 30.0))
    })
    .item_height(30.0)
    .selection(SelectionModel::new(teksilo_data::SelectionMode::Single))
    .reorderable(true);
    let sink = FixedLeaf(180.0, 80.0).on_drop(move |payload, _pos, _ctx| {
        probe.set(
            payload
                .get_typed::<RowDragData<usize>>()
                .map(|rd| rd.is_export()),
        );
        true
    });
    let mut tree = WidgetTree::new();
    tree.add(
        VStack::new()
            .spacing(0.0)
            .child(FixedSize::new().height(120.0).child(lv))
            .child(sink),
    );
    tree.layout(SizeProposal::exact(200.0, 300.0));
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 160.0));
    // The reorder-only drag reaches the foreign sink, but carries no items,
    // so a receiver gating on `is_export()` correctly rejects it.
    assert_eq!(
        is_export.get(),
        Some(false),
        "reorder-only payload is not an export"
    );
}

/// The same per-row tooltip API as `TreeView`, on the sibling view.
///
/// Both views build their rows from a delegate the app cannot reach, so
/// both resolve and attach the tip themselves through the shared
/// `RowTooltips`. Porting the API is only half of it — the behaviour has
/// to match, which is what this pins.
#[test]
fn row_composite_tooltip_opens_for_the_hovered_row() {
    use crate::primitives::TextWidget;
    use std::time::Duration;
    use teksilo_i18n::lit;

    let model = ListModel::from_vec(vec![
        "Alpha".to_string(),
        "Beta".to_string(),
        "Gamma".to_string(),
    ]);
    let mut tree = WidgetTree::new().with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(
        teksilo_canvas::MockTextBackend::new(),
    )));
    let lv = tree.add(
        ListView::new(model, |_i, _it, _s| Box::new(FixedLeaf(180.0, 20.0)))
            .item_height(20.0)
            .row_composite_tooltip(|_i, item: &String| {
                Some(Box::new(TextWidget::new(lit!(format!("about {item}")))) as Box<dyn Widget>)
            }),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    assert!(tree.active_overlays().is_empty());

    // Hover row 1 (20 dp rows → centre at y = 30).
    let bounds = tree.bounds(lv);
    tree.pointer_move(teksilo_canvas::Point::new(bounds.x + 40.0, bounds.y + 30.0));
    tree.advance_time(Duration::from_millis(750));

    assert_eq!(tree.active_overlays().len(), 1);
    assert!(
        tree.find_by_label("about Beta").is_some(),
        "the tip must carry the hovered row's own content"
    );
}

#[test]
fn accept_foreign_rows_receives_from_another_view() {
    use crate::primitives::{FixedSize, VStack};
    // Source A (exportable Move) above; receiver B (accept_foreign_rows) below.
    let a = ListModel::from_vec(vec![10, 20, 30]);
    let b = ListModel::from_vec(vec![100, 200]);
    let b_recv = b.clone();
    let lv_a = ListView::new(a.clone(), |_i, _it, _s| Box::new(FixedLeaf(180.0, 30.0)))
        .item_height(30.0)
        .exportable(DragTransferMode::Move);
    let lv_b = ListView::new(b.clone(), |_i, _it, _s| Box::new(FixedLeaf(180.0, 30.0)))
        .item_height(30.0)
        .accept_foreign_rows(true)
        .on_rows_received(move |items, at, _ctx| {
            for (k, v) in items.into_iter().enumerate() {
                b_recv.insert(at + k, v);
            }
        });
    let mut tree = WidgetTree::new();
    tree.add(
        VStack::new()
            .spacing(0.0)
            .child(FixedSize::new().height(90.0).child(lv_a))
            .child(FixedSize::new().height(150.0).child(lv_b))
            .child(FixedLeaf(180.0, 10.0)),
    );
    tree.layout(SizeProposal::exact(200.0, 300.0));
    // Drag A's row 0 (y≈15) onto B's first row (B spans y=90..240; drop y≈105).
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 105.0));
    // B received value 10; A lost it (Move).
    assert_eq!(b.len(), 3, "receiver B gained the dragged row");
    assert!(
        (0..b.len()).any(|i| b.with_item(i, |v| *v) == Some(10)),
        "B contains the moved value 10"
    );
    assert_eq!(a.len(), 2, "source A removed the moved row");
    assert!(
        (0..a.len()).all(|i| a.with_item(i, |v| *v) != Some(10)),
        "A no longer contains 10"
    );
}

#[test]
fn two_views_over_same_model_do_not_spuriously_reorder() {
    use crate::primitives::{FixedSize, VStack};
    // Two reorderable ListViews sharing ONE model have distinct ViewIds, so
    // a drag from A onto B is Foreign (rejected by ListModel), not a
    // same-view reorder — proving ids don't collide across instances.
    let model = ListModel::from_vec(vec![10, 20, 30]);
    let lv_a = ListView::new(model.clone(), |_i, _it, _s| {
        Box::new(FixedLeaf(180.0, 30.0))
    })
    .item_height(30.0)
    .reorderable(true);
    let lv_b = ListView::new(model.clone(), |_i, _it, _s| {
        Box::new(FixedLeaf(180.0, 30.0))
    })
    .item_height(30.0)
    .reorderable(true);
    let mut tree = WidgetTree::new();
    tree.add(
        VStack::new()
            .spacing(0.0)
            .child(FixedSize::new().height(90.0).child(lv_a))
            .child(FixedSize::new().height(150.0).child(lv_b))
            .child(FixedLeaf(180.0, 10.0)),
    );
    tree.layout(SizeProposal::exact(200.0, 300.0));
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 105.0));
    // The shared model is unchanged: B rejected A's foreign row.
    assert_eq!(model.with_item(0, |v| *v), Some(10));
    assert_eq!(model.with_item(1, |v| *v), Some(20));
    assert_eq!(model.with_item(2, |v| *v), Some(30));
}

#[test]
fn exportable_not_reorderable_does_not_reorder_on_same_view_drop() {
    use crate::primitives::{FixedSize, VStack};
    // A view that is exportable + accepts foreign rows (so it IS a drop
    // target) but is NOT reorderable must not reorder itself when its own
    // row is dropped back inside it.
    let model: ListModel<usize> = ListModel::from_vec(vec![10, 20, 30, 40]);
    let lv = ListView::new(model.clone(), |_i, _it, _s| {
        Box::new(FixedLeaf(180.0, 30.0))
    })
    .item_height(30.0)
    .exportable(DragTransferMode::Move)
    .accept_foreign_rows(true)
    .on_rows_received(|_items, _at, _ctx| {});
    let mut tree = WidgetTree::new();
    tree.add(
        VStack::new()
            .spacing(0.0)
            .child(FixedSize::new().height(200.0).child(lv))
            .child(FixedLeaf(180.0, 10.0)),
    );
    tree.layout(SizeProposal::exact(200.0, 300.0));
    // Drag row 0 (y=15) and drop within the view at row 2 (y=75).
    drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 75.0));
    // No reorder happened (reorderable was never enabled).
    assert_eq!(model.with_item(0, |v| *v), Some(10));
    assert_eq!(model.with_item(3, |v| *v), Some(40));
}

/// A focusable container that never advertises `Action::Focus` cannot be
/// focused by assistive technology: the tree services the action itself,
/// but the AT only ever asks for what a node advertises.
#[test]
fn advertises_focus_so_assistive_tech_can_focus_the_list() {
    let (mut tree, lv_id, _model) = make_list_view(20, 20.0);
    tree.layout(SizeProposal::exact(400.0, 200.0));

    let info = tree.accessibility_node(lv_id);
    assert_eq!(info.role(), teksilo_core::accesskit::Role::ListBox);
    assert!(
        info.actions()
            .contains(&teksilo_core::accesskit::Action::Focus),
        "ListView must advertise Action::Focus; without it no screen reader \
         can move focus into the list"
    );

    // And the advertised action really lands.
    let mut ops = teksilo_core::window::NoopWindowOps;
    let handled = tree.dispatch_access_action(
        teksilo_core::accessibility::widget_id_to_node_id(lv_id),
        teksilo_core::accesskit::Action::Focus,
        None,
        &mut ops,
    );
    assert!(handled, "the Focus action must be serviced");
    assert_eq!(tree.focused(), Some(lv_id));
}

// --- Sections ---
//
// Unless a test says otherwise: 20 dp rows, 10 dp headers, no spacing, so
// sections `[2, 3, 1]` lay out as
//
//   0..10  header S0     60..80  item 2       120..130 header S2
//  10..30  item 0        80..100 item 3       130..150 item 5
//  30..50  item 1       100..120 item 4
//  50..60  header S1

/// Fixed section sizes, titled `S0`, `S1`, …
struct FixedSections(Vec<usize>);

impl crate::grid_view::GridSectionProvider for FixedSections {
    fn section_count(&self) -> usize {
        self.0.len()
    }
    fn items_in_section(&self, section: usize) -> usize {
        self.0[section]
    }
    fn section_title(&self, section: usize) -> String {
        format!("S{section}")
    }
}

/// Sections read from the live model on demand: runs of values with the same
/// tens digit, titled `0s`, `10s`, `20s`, …
struct Tens(ListModel<usize>);

impl Tens {
    fn runs(&self) -> Vec<(usize, usize)> {
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for i in 0..self.0.len() {
            let tens = self.0.with_item(i, |v| *v / 10).unwrap_or_default();
            match runs.last_mut() {
                Some((last, count)) if *last == tens => *count += 1,
                _ => runs.push((tens, 1)),
            }
        }
        runs
    }
}

impl crate::grid_view::GridSectionProvider for Tens {
    fn section_count(&self) -> usize {
        self.runs().len()
    }
    fn items_in_section(&self, section: usize) -> usize {
        self.runs()[section].1
    }
    fn section_title(&self, section: usize) -> String {
        format!("{}s", self.runs()[section].0 * 10)
    }
    fn section_counts(&self) -> Vec<usize> {
        self.runs().into_iter().map(|(_, count)| count).collect()
    }
}

/// A sectioned list of `values`, 20 dp rows, 10 dp headers whose delegate
/// draws nothing (a header's accessible name is its title either way).
fn sectioned_list(
    values: Vec<usize>,
    sections: impl crate::grid_view::GridSectionProvider,
    configure: impl FnOnce(ListView<usize>) -> ListView<usize>,
) -> (WidgetTree, WidgetId, ListModel<usize>) {
    let model = ListModel::from_vec(values);
    let view = ListView::new(model.clone(), |_i, _item, _sel| {
        Box::new(FixedLeaf(100.0, 20.0))
    })
    .item_height(20.0)
    .section_header_height(10.0)
    .section_header_delegate(|_section, _title| Box::new(FixedLeaf(100.0, 10.0)))
    .sections(sections);
    let mut tree = WidgetTree::new();
    let lv_id = tree.add(configure(view));
    (tree, lv_id, model)
}

/// The realized section headers, as `(title, id)` in child order.
fn header_rows(tree: &WidgetTree, lv: WidgetId) -> Vec<(String, WidgetId)> {
    row_ids(tree, lv)
        .into_iter()
        .filter_map(|id| {
            let info = tree.accessibility_node(id);
            (info.role() == teksilo_core::accesskit::Role::Heading)
                .then(|| (info.name().unwrap_or_default().to_string(), id))
        })
        .collect()
}

/// The realized item rows, without the headers, in child order.
fn item_rows(tree: &WidgetTree, lv: WidgetId) -> Vec<WidgetId> {
    row_ids(tree, lv)
        .into_iter()
        .filter(|&id| tree.accessibility_node(id).role() != teksilo_core::accesskit::Role::Heading)
        .collect()
}

fn header_top(tree: &WidgetTree, lv: WidgetId, title: &str) -> Option<f32> {
    header_rows(tree, lv)
        .into_iter()
        .find(|(t, _)| t == title)
        .map(|(_, id)| tree.bounds(id).y)
}

/// The pinned header slot: the root's child between the pane and the
/// scrollbar.
fn pinned_slot(tree: &WidgetTree, lv: WidgetId) -> WidgetId {
    let kids = tree.children(lv);
    assert_eq!(kids.len(), 3, "pane, pinned header, scrollbar");
    kids[1]
}

fn pinned_built(tree: &WidgetTree, lv: WidgetId) -> Option<usize> {
    tree.widget_as_any(pinned_slot(tree, lv))
        .and_then(|any| any.downcast_ref::<sections::PinnedSectionHeader>())
        .expect("the pinned slot is a PinnedSectionHeader")
        .built
        .get()
}

fn settle(tree: &mut WidgetTree, p: SizeProposal) {
    for _ in 0..4 {
        tree.layout(p);
    }
}

#[test]
fn sections_put_a_header_above_each_group_in_every_height_mode() {
    let modes: [(&str, fn(ListView<usize>) -> ListView<usize>); 3] = [
        ("uniform", |v| v.item_height(20.0)),
        ("exact", |v| v.item_height_fn(|_| 20.0)),
        // Estimated far off, so the measured heights have to land.
        ("auto", |v| v.auto_item_height(50.0)),
    ];
    for (mode, configure) in modes {
        let (mut tree, lv, _model) =
            sectioned_list((0..6).collect(), FixedSections(vec![2, 3, 1]), configure);
        let p = SizeProposal::exact(400.0, 100.0);
        settle(&mut tree, p);

        let tops: Vec<f32> = item_rows(&tree, lv)
            .into_iter()
            .map(|id| tree.bounds(id).y)
            .collect();
        assert_eq!(
            tops,
            vec![10.0, 30.0, 60.0, 80.0, 100.0, 130.0],
            "{mode}: item tops"
        );
        let headers: Vec<(String, f32)> = header_rows(&tree, lv)
            .into_iter()
            .map(|(title, id)| (title, tree.bounds(id).y))
            .collect();
        assert_eq!(
            headers,
            vec![
                ("S0".into(), 0.0),
                ("S1".into(), 50.0),
                ("S2".into(), 120.0)
            ],
            "{mode}: header tops"
        );
        // The headers are in the extent: 150 of content in a 100 viewport.
        let max = with_list_view::<usize, _>(&tree, lv, |v| v.max_scroll_y_signal().get());
        assert!((max - 50.0).abs() < 0.01, "{mode}: max scroll {max}");
    }
}

#[test]
fn a_section_header_defaults_to_grid_views_height() {
    let model = ListModel::from_vec((0..4).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .sections(FixedSections(vec![2, 2])),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let headers = header_rows(&tree, lv);
    assert_eq!(headers.len(), 2);
    assert_eq!(tree.bounds(headers[0].1).height, 28.0);
    let tops: Vec<f32> = item_rows(&tree, lv)
        .into_iter()
        .map(|id| tree.bounds(id).y)
        .collect();
    assert_eq!(tops, vec![28.0, 48.0, 96.0, 116.0]);
}

#[test]
fn only_the_headers_near_the_viewport_are_realized() {
    // 100 sections of 10: each section is 10 + 10 × 20 = 210 tall.
    let (mut tree, lv, _model) =
        sectioned_list((0..1000).collect(), FixedSections(vec![10; 100]), |v| v);
    let p = SizeProposal::exact(400.0, 300.0);
    tree.layout(p);
    // The first build runs before any layout, against the default viewport,
    // so it realizes a little more than 300 needs — as it does rows.
    let titles: Vec<String> = header_rows(&tree, lv).into_iter().map(|(t, _)| t).collect();
    assert_eq!(titles.first().map(String::as_str), Some("S0"));
    assert!(titles.len() < 6, "a few headers, not a hundred: {titles:?}");

    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(50.0 * 210.0));
    settle(&mut tree, p);
    let titles: Vec<String> = header_rows(&tree, lv).into_iter().map(|(t, _)| t).collect();
    assert!(
        titles.contains(&"S50".to_string()) && !titles.contains(&"S0".to_string()),
        "the headers follow the scroll: {titles:?}"
    );
    assert!(
        titles.len() <= 3,
        "only the headers near the viewport: {titles:?}"
    );
    // S50 is at the very top of the viewport.
    assert_eq!(header_top(&tree, lv, "S50"), Some(0.0));
}

#[test]
fn a_click_on_a_row_selects_its_item_and_a_click_on_a_header_selects_nothing() {
    let selection = SelectionModel::new(teksilo_data::SelectionMode::Single);
    let sel = selection.clone();
    let (mut tree, lv, _model) =
        sectioned_list((0..6).collect(), FixedSections(vec![2, 3, 1]), move |v| {
            v.selection(sel)
        });
    tree.layout(SizeProposal::exact(400.0, 300.0));

    let (_, s1) = header_rows(&tree, lv)[1].clone();
    tree.click(s1);
    assert!(
        selection.selected_indices().is_empty(),
        "a header is not an item"
    );

    // The first row of section 1 is item 2.
    let rows = item_rows(&tree, lv);
    tree.click(rows[2]);
    assert_eq!(selection.selected_indices(), vec![2]);
}

#[test]
fn the_keys_reveal_items_below_their_headers_and_page_by_visual_distance() {
    use teksilo_core::event::{Key, Modifiers};
    let selection = SelectionModel::new(teksilo_data::SelectionMode::Single);
    let sel = selection.clone();
    // Ten sections of ten: section s's header is at 210·s, its item k at
    // 210·s + 10 + 20·k. Content 2100 in a 200 viewport.
    let (mut tree, lv, _model) =
        sectioned_list((0..100).collect(), FixedSections(vec![10; 10]), move |v| {
            v.selection(sel)
        });
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    tree.focus(lv);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().clone());
    let press = |tree: &mut WidgetTree, key: Key| {
        tree.press_key(key, Modifiers::NONE);
        tree.layout(p);
        (selection.selected_indices(), scroll.get())
    };

    // The step itself is index arithmetic; what the headers change is the
    // scroll that follows it. Item 9 (190..210) is revealed at 10.
    selection.select(9);
    tree.layout(p);
    assert_eq!(scroll.get(), 10.0);
    // Item 10 is at 220..240, a header lower than the metrics alone put it
    // (200..220, revealed at 20).
    assert_eq!(press(&mut tree, Key::ArrowDown), (vec![10], 40.0));
    assert_eq!(press(&mut tree, Key::ArrowUp), (vec![9], 40.0));
    // Item 99 ends at 2100 with every header counted, not at 2000.
    assert_eq!(press(&mut tree, Key::End), (vec![99], 1900.0));
    assert_eq!(press(&mut tree, Key::Home), (vec![0], 0.0));

    // From item 0 (top 10) a page of 200 reaches y = 210: header S1, which
    // answers with the first item under it.
    assert_eq!(press(&mut tree, Key::PageDown), (vec![10], 40.0));
}

#[test]
fn arriving_at_a_section_from_below_reveals_its_header() {
    use teksilo_core::event::{Key, Modifiers};
    let selection = SelectionModel::new(teksilo_data::SelectionMode::Single);
    let sel = selection.clone();
    let (mut tree, lv, _model) =
        sectioned_list((0..100).collect(), FixedSections(vec![10; 10]), move |v| {
            v.selection(sel)
        });
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    tree.focus(lv);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().clone());

    // Item 11 at the top of the viewport.
    selection.select(11);
    scroll.set(210.0 + 10.0 + 20.0);
    tree.layout(p);
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    tree.layout(p);
    assert_eq!(selection.selected_indices(), vec![10]);
    assert_eq!(scroll.get(), 210.0, "item 10 comes back with S1 above it");
    assert_eq!(header_top(&tree, lv, "S1"), Some(0.0));
}

#[test]
fn type_ahead_and_activation_speak_item_indices() {
    use std::cell::Cell;
    use teksilo_core::event::{Key, Modifiers};
    let labels = ["apple", "avocado", "banana", "blueberry", "cherry", "date"];
    let selection = SelectionModel::new(teksilo_data::SelectionMode::Single);
    let sel = selection.clone();
    let activated = Rc::new(Cell::new(None));
    let act = activated.clone();
    let (mut tree, lv, _model) =
        sectioned_list((0..6).collect(), FixedSections(vec![2, 3, 1]), move |v| {
            v.selection(sel)
                .type_ahead_label(move |i: &usize| labels[*i].to_string())
                .activate_on(crate::data_views::ActivateOn::SingleClick)
                .on_activate(move |i, _ctx| act.set(Some(i)))
        });
    tree.layout(SizeProposal::exact(400.0, 300.0));
    tree.focus(lv);

    tree.press_key(Key::C, Modifiers::NONE);
    assert_eq!(selection.selected_indices(), vec![4], "'c' → cherry");
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert_eq!(activated.get(), Some(4));

    let rows = item_rows(&tree, lv);
    tree.click(rows[5]);
    assert_eq!(activated.get(), Some(5), "the click activates item 5");
}

#[test]
fn scroll_to_index_and_ensure_index_visible_account_for_headers() {
    // Ten sections of ten in a 200 viewport; content 2100, max scroll 1900.
    let (mut tree, lv, _model) =
        sectioned_list((0..100).collect(), FixedSections(vec![10; 10]), |v| v);
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().clone());

    // The first item of a section brings its header with it.
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_to_index(10));
    assert_eq!(scroll.get(), 210.0);
    // Any other item goes to the very top.
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_to_index(15));
    assert_eq!(scroll.get(), 210.0 + 10.0 + 5.0 * 20.0);

    // Item 25 (top 420 + 10 + 100 = 530) is below a viewport at 0: its
    // bottom goes to the viewport bottom.
    scroll.set(0.0);
    tree.layout(p);
    with_list_view::<usize, _>(&tree, lv, |v| v.ensure_index_visible(25));
    assert_eq!(scroll.get(), 530.0 + 20.0 - 200.0);
}

#[test]
fn rows_revealed_under_a_pinned_header_stop_below_it() {
    let (mut tree, lv, _model) =
        sectioned_list((0..100).collect(), FixedSections(vec![10; 10]), |v| {
            v.pinned_section_headers(true)
        });
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().clone());

    // Item 15 stops just under the pinned header, not under it.
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_to_index(15));
    assert_eq!(scroll.get(), 210.0 + 10.0 + 5.0 * 20.0 - 10.0);

    // Item 15 (320..340) five below the top, half under the pinned header:
    // in view for a list without one, but here it is revealed by scrolling
    // up 5.
    scroll.set(315.0);
    tree.layout(p);
    with_list_view::<usize, _>(&tree, lv, |v| v.ensure_index_visible(15));
    assert_eq!(scroll.get(), 310.0);
}

/// Drag the row at `from` to `to`, and return the insertion line's `y` as it
/// was just before the release.
fn drag_and_read_the_line(
    tree: &mut WidgetTree,
    lv: WidgetId,
    from: Point,
    to: Point,
) -> Option<f32> {
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    tree.dispatch_event(WidgetEvent::pointer_down(
        from,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    // Past the 5 dp drag threshold.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x + 10.0, from.y)));
    tree.dispatch_event(WidgetEvent::pointer_move(to));
    let line = with_list_view::<usize, _>(tree, lv, |v| v.drop_feedback_signal().get());
    tree.dispatch_event(WidgetEvent::pointer_up(
        to,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    line.map(|(y, _)| y)
}

/// The six values of a `[2, 3, 1]` list, in model order.
fn six_values(model: &ListModel<usize>) -> Vec<usize> {
    (0..6).filter_map(|i| model.with_item(i, |v| *v)).collect()
}

#[test]
fn a_row_dragged_up_onto_a_header_lands_under_it_at_the_top_of_its_section() {
    let (mut tree, lv, model) = sectioned_list(
        vec![10, 20, 30, 40, 50, 60],
        FixedSections(vec![2, 3, 1]),
        |v| v.reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Item 5 (y 130..150) dragged up onto header S1 (y 50..60). Without the
    // headers in the geometry, y = 55 would read as the lower half of item 2
    // and insert after it.
    let line = drag_and_read_the_line(
        &mut tree,
        lv,
        Point::new(50.0, 140.0),
        Point::new(50.0, 55.0),
    );
    assert_eq!(line, Some(60.0), "under the header, above item 2");
    // S0 keeps its two items, so 60 is the first of S1.
    assert_eq!(six_values(&model), vec![10, 20, 60, 30, 40, 50]);
}

#[test]
fn a_row_dragged_down_onto_a_header_lands_above_it_at_the_end_of_the_section_before() {
    let (mut tree, lv, model) = sectioned_list(
        vec![10, 20, 30, 40, 50, 60],
        FixedSections(vec![2, 3, 1]),
        |v| v.reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Item 0 dragged down onto header S1: the same boundary, 2. The source
    // takes item 0 out before putting it back, and S0 keeps two items, so 10
    // ends the section, above the header, and the line has to say so.
    let line = drag_and_read_the_line(
        &mut tree,
        lv,
        Point::new(50.0, 20.0),
        Point::new(50.0, 55.0),
    );
    assert_eq!(line, Some(50.0), "above the header, under item 1");
    assert_eq!(six_values(&model), vec![20, 10, 30, 40, 50, 60]);
}

#[test]
fn a_row_dragged_up_below_a_sections_last_row_lands_under_the_next_header() {
    let (mut tree, lv, model) = sectioned_list(
        vec![10, 20, 30, 40, 50, 60],
        FixedSections(vec![2, 3, 1]),
        |v| v.reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Item 5 dropped on the lower half of item 1 (30..50), the last of S0:
    // boundary 2 again, and from below, so 60 opens S1.
    let line = drag_and_read_the_line(
        &mut tree,
        lv,
        Point::new(50.0, 140.0),
        Point::new(50.0, 45.0),
    );
    assert_eq!(line, Some(60.0), "under header S1, not under item 1");
    assert_eq!(six_values(&model), vec![10, 20, 60, 30, 40, 50]);
}

#[test]
fn a_row_dragged_down_below_a_sections_last_row_lands_after_it() {
    let (mut tree, lv, model) = sectioned_list(
        vec![10, 20, 30, 40, 50, 60],
        FixedSections(vec![2, 3, 1]),
        |v| v.reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));

    // Item 0 dropped on the lower half of item 4 (100..120), the last of S1.
    let line = drag_and_read_the_line(
        &mut tree,
        lv,
        Point::new(50.0, 20.0),
        Point::new(50.0, 115.0),
    );
    assert_eq!(line, Some(120.0), "under item 4, above header S2");
    assert_eq!(six_values(&model), vec![20, 30, 40, 50, 10, 60]);
}

/// The colour of the decoration drawn last over `point`: the one on top.
fn topmost_colour_at(frame: &teksilo_canvas::RenderFrame, point: Point) -> Option<[f32; 4]> {
    frame
        .draw_order
        .iter()
        .rev()
        .filter_map(|command| match command {
            teksilo_canvas::DrawCommand::Decoration(i) => frame.decorations.get(*i),
            _ => None,
        })
        .find(|d| {
            let [x, y, w, h] = d.rect;
            (x..x + w).contains(&point.x) && (y..y + h).contains(&point.y)
        })
        .map(|d| d.color)
}

#[test]
fn a_drop_over_the_pinned_header_lands_at_the_top_of_its_section_under_a_visible_line() {
    // Sections of ten, 20 dp rows and 40 dp headers, tall enough for the
    // pointer to rest on the copy outside the 32 dp band where a drag
    // scrolls the list: section s's header at 240·s, its item k at
    // 240·s + 40 + 20·k. Scrolled to 340, S1's own header (240..280) is
    // off the top and its copy covers 0..40, over items 13 and 14.
    let model = ListModel::from_vec((0..100).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .section_header_height(40.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 40.0)))
        .sections(FixedSections(vec![10; 10]))
        .pinned_section_headers(true)
        .reorderable(true),
    );
    let p = SizeProposal::exact(400.0, 200.0);
    settle(&mut tree, p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(340.0));
    settle(&mut tree, p);
    let slot = tree.bounds(pinned_slot(&tree, lv));
    assert_eq!((slot.y, slot.height), (0.0, 40.0), "S1 pinned");

    // Item 15 (380..400, so 40..60 on screen) dragged up onto the copy.
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let over_copy = Point::new(50.0, 35.0);
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(50.0, 50.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(60.0, 50.0)));
    tree.dispatch_event(WidgetEvent::pointer_move(over_copy));
    let line = with_list_view::<usize, _>(&tree, lv, |v| v.drop_feedback_signal().get());
    assert_eq!(
        line.map(|(y, _)| y),
        Some(40.0),
        "the top of S1 is under its header, which the copy stands for"
    );

    // The line straddles the copy's bottom edge, and is drawn over it.
    tree.layout(p);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().get());
    assert_eq!(scroll, 340.0, "the drag did not scroll the list");
    let frame = tree.render();
    let accent = BorderRole::Accent.resolve(&tree.theme().colors).to_array();
    assert_eq!(
        topmost_colour_at(&frame, Point::new(50.0, 39.5)),
        Some(accent),
        "the pinned copy must not hide the line"
    );

    tree.dispatch_event(WidgetEvent::pointer_up(
        over_copy,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    let values: Vec<usize> = (8..12).filter_map(|i| model.with_item(i, |v| *v)).collect();
    assert_eq!(
        values,
        vec![8, 9, 15, 10],
        "15 opens S1, not the middle of it"
    );
}

#[test]
fn the_pinned_header_does_not_cover_the_container_focus_ring() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, lv, _model) =
        sectioned_list((0..100).collect(), FixedSections(vec![10; 10]), |v| {
            v.pinned_section_headers(true)
        });
    let p = SizeProposal::exact(400.0, 200.0);
    settle(&mut tree, p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(300.0));
    settle(&mut tree, p);
    assert!(
        tree.bounds(pinned_slot(&tree, lv)).height > 0.0,
        "S1 pinned"
    );

    // Keyboard focus and nothing selected: the container ring.
    tree.focus(lv);
    tree.press_key(Key::Tab, Modifiers::NONE);
    assert_eq!(tree.focused(), Some(lv));
    tree.layout(p);
    let frame = tree.render();
    let ring = BorderRole::Focused.resolve(&tree.theme().colors).to_array();
    // Its top edge, 1 dp in, runs through the copy.
    assert_eq!(topmost_colour_at(&frame, Point::new(50.0, 1.0)), Some(ring));
}

/// Every option and heading the platform sees, in reading order, through
/// the same consumer and filter the adapters use.
fn read_list(update: &teksilo_core::accesskit::TreeUpdate) -> Vec<String> {
    use teksilo_core::accesskit::Role;
    let consumer = accesskit_consumer::Tree::new(update.clone(), false);
    let state = consumer.state();
    let mut out = Vec::new();
    fn walk(node: accesskit_consumer::NodeRef<'_>, out: &mut Vec<String>) {
        match node.role() {
            Role::Heading => out.push(format!("heading {}", node.label().unwrap_or_default())),
            Role::ListBoxOption => out.push(format!(
                "option {}",
                node.position_in_set().map_or(0, |p| p + 1)
            )),
            _ => {}
        }
        for child in node.filtered_children(accesskit_consumer::common_filter) {
            walk(child, out);
        }
    }
    walk(state.root(), &mut out);
    out
}

#[test]
fn a_header_is_a_heading_read_before_its_rows_and_items_keep_their_model_position() {
    let (mut tree, lv, _model) =
        sectioned_list((0..6).collect(), FixedSections(vec![2, 3, 1]), |v| v);
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let update = tree.sync_accessibility();

    assert_eq!(
        read_list(&update),
        vec![
            "heading S0",
            "option 1",
            "option 2",
            "heading S1",
            "option 3",
            "option 4",
            "option 5",
            "heading S2",
            "option 6",
        ]
    );
    for (i, row) in item_rows(&tree, lv).into_iter().enumerate() {
        teksilo_widgets_testkit::a11y_set_semantics::assert_announces(
            &update,
            teksilo_core::accessibility::widget_id_to_node_id(row),
            i + 1,
            6,
            &format!("item {i}"),
        );
    }
}

/// The ids of every node a platform adapter exposes, through the consumer's
/// filter.
fn exposed_nodes(
    update: &teksilo_core::accesskit::TreeUpdate,
) -> std::collections::HashSet<teksilo_core::accesskit::NodeId> {
    let consumer = accesskit_consumer::Tree::new(update.clone(), false);
    let state = consumer.state();
    let mut out = std::collections::HashSet::new();
    let mut stack = vec![state.root()];
    while let Some(node) = stack.pop() {
        out.insert(node.locate().0);
        stack.extend(node.filtered_children(accesskit_consumer::common_filter));
    }
    out
}

#[test]
fn the_pinned_copy_is_not_a_second_heading() {
    use teksilo_core::accessibility::widget_id_to_node_id;
    // The default header, a text label, so the copy has content a reader
    // could reach. Sections of ten; scrolled to 300, inside S1 (header at
    // 210), so S1 is pinned while its own header is still realized just
    // above the top.
    let model = ListModel::from_vec((0..100).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .section_header_height(10.0)
            .sections(FixedSections(vec![10; 10]))
            .pinned_section_headers(true),
    );
    let p = SizeProposal::exact(400.0, 200.0);
    tree.layout(p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(300.0));
    settle(&mut tree, p);
    let slot = pinned_slot(&tree, lv);
    assert_eq!(pinned_built(&tree, lv), Some(1));
    assert!(tree.bounds(slot).height > 0.0, "S1 is pinned");

    let update = tree.sync_accessibility();
    let s1_headings = read_list(&update)
        .into_iter()
        .filter(|line| line == "heading S1")
        .count();
    assert_eq!(s1_headings, 1, "one heading for S1, the in-flow one");

    // Neither label is exposed: the copy is hidden whole, and the in-flow
    // heading is named by the title its label paints.
    let exposed = exposed_nodes(&update);
    let (_, s1) = header_rows(&tree, lv)
        .into_iter()
        .find(|(title, _)| title == "S1")
        .expect("S1's own header is realized");
    assert!(exposed.contains(&widget_id_to_node_id(s1)));
    let in_flow_label = tree.children(s1)[0];
    assert!(
        !exposed.contains(&widget_id_to_node_id(in_flow_label)),
        "a label under a heading of the same name is read twice"
    );
    let copy_label = tree.children(slot)[0];
    assert!(!exposed.contains(&widget_id_to_node_id(slot)));
    assert!(
        !exposed.contains(&widget_id_to_node_id(copy_label)),
        "the pinned copy's label would be read a second time"
    );
}

#[test]
fn the_section_of_the_rows_deep_in_a_long_section_is_still_a_heading_before_them() {
    // Sections of fifty, scrolled to item 40 (10 + 40·20 = 810): S0's header
    // is 800 dp above the viewport, and the realized rows start at item 35,
    // five rows above it. Their heading must still be in the tree, read
    // before them, with or without a pinned copy over the top.
    for pinned in [false, true] {
        let (mut tree, lv, _model) =
            sectioned_list((0..100).collect(), FixedSections(vec![50, 50]), |v| {
                v.pinned_section_headers(pinned)
            });
        let p = SizeProposal::exact(400.0, 100.0);
        settle(&mut tree, p);
        with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(810.0));
        settle(&mut tree, p);

        let read = read_list(&tree.sync_accessibility());
        assert_eq!(
            read.first().map(String::as_str),
            Some("heading S0"),
            "pinned {pinned}: {read:?}"
        );
        assert_eq!(
            read.get(1).map(String::as_str),
            Some("option 36"),
            "{read:?}"
        );
        assert_eq!(
            read.iter()
                .filter(|line| line.starts_with("heading"))
                .count(),
            1,
            "pinned {pinned}: S0 once, S1 too far below to be realized"
        );
    }
}

#[test]
fn tab_reaches_the_controls_of_the_headers_on_screen() {
    // Each header carries a focusable control; the rows carry none. Sections
    // `[2, 3, 1]` in an 80 dp viewport: S0 (0..10) and S1 (50..60) on
    // screen, S2 (120..130) realized below it.
    use teksilo_core::widget_builder::WidgetBuilder;
    let model = ListModel::from_vec((0..6).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)))
            .item_height(20.0)
            .section_header_height(10.0)
            .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 10.0).focusable(true)))
            .sections(FixedSections(vec![2, 3, 1]))
            .pinned_section_headers(true),
    );
    let p = SizeProposal::exact(400.0, 80.0);
    settle(&mut tree, p);
    let control = |tree: &WidgetTree, title: &str| {
        let (_, header) = header_rows(tree, lv)
            .into_iter()
            .find(|(t, _)| t == title)
            .unwrap_or_else(|| panic!("{title} is realized"));
        tree.children(header)[0]
    };
    let stops = |tree: &WidgetTree| tree.tab_stops_within(lv);
    assert_eq!(
        stops(&tree),
        vec![lv, control(&tree, "S0"), control(&tree, "S1")],
        "the list, then the headers in view, top to bottom"
    );

    // Scrolled to 55, S1's own header (50..60) is half off the top, under
    // its pinned copy. Tab reaches neither: the copy is a picture of the
    // header, and the header is hidden behind it. S2 (65..75) is on screen.
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(55.0));
    settle(&mut tree, p);
    assert!(
        tree.bounds(pinned_slot(&tree, lv)).height > 0.0,
        "S1 pinned"
    );
    assert_eq!(stops(&tree), vec![lv, control(&tree, "S2")]);
}

#[test]
fn the_pinned_header_follows_the_scroll_and_is_pushed_up_by_the_next() {
    // Sections of five: section s's header at 110·s.
    let (mut tree, lv, _model) =
        sectioned_list((0..15).collect(), FixedSections(vec![5, 5, 5]), |v| {
            v.pinned_section_headers(true)
        });
    let p = SizeProposal::exact(400.0, 100.0);
    settle(&mut tree, p);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().clone());
    let pinned = |tree: &WidgetTree| tree.bounds(pinned_slot(tree, lv));

    // At the top, S0's own header is in place: nothing pinned.
    assert_eq!(pinned(&tree).height, 0.0);

    scroll.set(30.0);
    settle(&mut tree, p);
    assert_eq!(pinned_built(&tree, lv), Some(0));
    assert_eq!((pinned(&tree).y, pinned(&tree).height), (0.0, 10.0));

    // S1's header is 5 below the top: S0's copy is pushed half out.
    scroll.set(105.0);
    settle(&mut tree, p);
    assert_eq!((pinned(&tree).y, pinned(&tree).height), (-5.0, 10.0));

    // Past S1's header, S1 is pinned in its place, in the very frame that
    // scrolled there: the slot is rebuilt for S1 before that frame is laid
    // out, rather than spending it hidden.
    scroll.set(150.0);
    tree.layout(p);
    assert_eq!(pinned_built(&tree, lv), Some(1));
    assert_eq!((pinned(&tree).y, pinned(&tree).height), (0.0, 10.0));

    // And back up into S0, from the middle of S1.
    scroll.set(60.0);
    tree.layout(p);
    assert_eq!(pinned_built(&tree, lv), Some(0));
    assert_eq!((pinned(&tree).y, pinned(&tree).height), (0.0, 10.0));
}

#[test]
fn an_offset_written_during_layout_hides_the_copy_rather_than_mistitle_it() {
    // The slot can only be rebuilt between frames. An offset that changes
    // inside a layout pass, here the clamp after the content shrank, picks
    // its section too late for that pass, and the copy stays hidden for it
    // rather than show the previous section's title.
    let model = ListModel::from_vec((0..15).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .section_header_height(10.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 10.0)))
        .sections(FixedSections(vec![5, 5, 5]))
        .pinned_section_headers(true),
    );
    let p = SizeProposal::exact(400.0, 100.0);
    settle(&mut tree, p);
    // Content 330, max scroll 230: deep in S2 (header at 220).
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(230.0));
    settle(&mut tree, p);
    assert_eq!(pinned_built(&tree, lv), Some(2));

    // S2's five items gone, its header left empty after the rows: content
    // 230, max 130, which is in S1.
    for _ in 0..5 {
        model.remove(10);
    }
    tree.layout(p);
    let scroll = with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().get());
    assert_eq!(scroll, 130.0);
    let pinned = tree.bounds(pinned_slot(&tree, lv));
    assert!(
        pinned_built(&tree, lv) == Some(1) || pinned.height == 0.0,
        "S2's copy shown over S1's rows"
    );
    settle(&mut tree, p);
    assert_eq!(pinned_built(&tree, lv), Some(1));
    assert_eq!(tree.bounds(pinned_slot(&tree, lv)).height, 10.0);
}

#[test]
fn a_run_of_empty_sections_is_realized_as_it_scrolls_into_view() {
    // Five items, then two hundred empty sections: past the rows there is
    // nothing but headers, at 100 + 10·s, and no row enters or leaves the
    // realized window however far the list scrolls.
    let mut counts = vec![5];
    counts.extend(std::iter::repeat_n(0, 200));
    let (mut tree, lv, _model) = sectioned_list((0..5).collect(), FixedSections(counts), |v| v);
    let p = SizeProposal::exact(400.0, 100.0);
    settle(&mut tree, p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(1500.0));
    settle(&mut tree, p);
    assert_eq!(header_top(&tree, lv, "S140"), Some(0.0));
    assert_eq!(header_top(&tree, lv, "S149"), Some(90.0));

    // And only those near it. The five items stay realized as the rows'
    // buffer, so S0 is built with them, but S1..S133 lie between them and
    // the viewport and are not. That leaves the ten on screen, those within
    // five headers' height of it (1450..1650, S134's bottom touching its
    // top), and S0.
    let titles: Vec<String> = header_rows(&tree, lv).into_iter().map(|(t, _)| t).collect();
    let mut expected = vec!["S0".to_string()];
    expected.extend((134..155).map(|s| format!("S{s}")));
    assert_eq!(titles, expected);
}

#[test]
fn a_click_on_the_pinned_header_does_not_reach_the_row_beneath() {
    let selection = SelectionModel::new(teksilo_data::SelectionMode::Single);
    let sel = selection.clone();
    let (mut tree, lv, _model) =
        sectioned_list((0..15).collect(), FixedSections(vec![5, 5, 5]), move |v| {
            v.pinned_section_headers(true).selection(sel)
        });
    let p = SizeProposal::exact(400.0, 100.0);
    settle(&mut tree, p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(30.0));
    settle(&mut tree, p);

    let slot = pinned_slot(&tree, lv);
    assert!(tree.bounds(slot).height > 0.0);
    tree.click(slot);
    assert!(
        selection.selected_indices().is_empty(),
        "item 1, under the pinned header, must not be selected"
    );
}

#[test]
fn sections_follow_inserts_removals_and_resets() {
    let model = ListModel::from_vec(vec![1_usize, 2, 3, 11, 12, 21]);
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .section_header_height(10.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 10.0)))
        .sections(Tens(model.clone()))
        .pinned_section_headers(true),
    );
    let p = SizeProposal::exact(400.0, 300.0);
    settle(&mut tree, p);
    let tops = |tree: &WidgetTree| -> Vec<(String, f32)> {
        header_rows(tree, lv)
            .into_iter()
            .map(|(title, id)| (title, tree.bounds(id).y))
            .collect()
    };
    assert_eq!(
        tops(&tree),
        vec![
            ("0s".into(), 0.0),
            ("10s".into(), 70.0),
            ("20s".into(), 120.0)
        ]
    );

    // A fourth item in 0s pushes the later sections down by a row.
    model.insert(3, 4);
    settle(&mut tree, p);
    assert_eq!(
        tops(&tree),
        vec![
            ("0s".into(), 0.0),
            ("10s".into(), 90.0),
            ("20s".into(), 140.0)
        ]
    );

    // Removing the only 20s item removes its header.
    model.remove(6);
    settle(&mut tree, p);
    assert_eq!(tops(&tree), vec![("0s".into(), 0.0), ("10s".into(), 90.0)]);

    // An update that moves an item to another section, the length unchanged.
    model.set(4, 5);
    settle(&mut tree, p);
    assert_eq!(tops(&tree), vec![("0s".into(), 0.0), ("10s".into(), 110.0)]);

    // A reset regroups from scratch.
    model.replace_all(vec![30, 31, 45]);
    settle(&mut tree, p);
    assert_eq!(tops(&tree), vec![("30s".into(), 0.0), ("40s".into(), 50.0)]);
    let max = with_list_view::<usize, _>(&tree, lv, |v| v.max_scroll_y_signal().get());
    assert_eq!(max, 0.0, "80 of content fits the viewport");
}

#[test]
fn the_pinned_header_is_rebuilt_when_the_model_changes() {
    // One section, whose title a reset changes while its index stays 0.
    let model = ListModel::from_vec(vec![1_usize; 20]);
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 20.0))
        })
        .item_height(20.0)
        .section_header_height(10.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 10.0)))
        .sections(Tens(model.clone()))
        .pinned_section_headers(true),
    );
    let p = SizeProposal::exact(400.0, 100.0);
    settle(&mut tree, p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(50.0));
    settle(&mut tree, p);
    assert_eq!(pinned_built(&tree, lv), Some(0));
    let before = tree.children(pinned_slot(&tree, lv));
    assert_eq!(before.len(), 1);

    model.replace_all(vec![11; 20]);
    settle(&mut tree, p);
    assert_eq!(pinned_built(&tree, lv), Some(0), "still section 0");
    assert_ne!(
        tree.children(pinned_slot(&tree, lv)),
        before,
        "now titled 10s, so built anew"
    );
}

#[test]
fn measured_heights_survive_a_regrouping() {
    let model = ListModel::from_vec(vec![1_usize, 2, 11]);
    let mut tree = WidgetTree::new();
    let lv = tree.add(
        ListView::new(model.clone(), |_i, _item, _sel| {
            Box::new(FixedLeaf(100.0, 30.0))
        })
        .auto_item_height(50.0)
        .section_header_height(10.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 10.0)))
        .sections(Tens(model.clone())),
    );
    let p = SizeProposal::exact(400.0, 300.0);
    settle(&mut tree, p);
    let tops = |tree: &WidgetTree| -> Vec<f32> {
        item_rows(tree, lv)
            .into_iter()
            .map(|id| tree.bounds(id).y)
            .collect()
    };
    assert_eq!(tops(&tree), vec![10.0, 40.0, 80.0]);

    // Appending a new section keeps the measured rows where they were. Read
    // from the geometry before the next layout pass, which would measure
    // every realized row again and so put them back even if the regrouping
    // had thrown their heights away.
    model.push(21);
    let spans: Vec<(f32, f32)> = with_list_view::<usize, _>(&tree, lv, |v| {
        (0..4).map(|i| v.geometry().item_span(i, 4)).collect()
    });
    assert_eq!(
        &spans[..3],
        &[(10.0, 30.0), (40.0, 30.0), (80.0, 30.0)],
        "measured prefix kept"
    );
    assert_eq!(
        spans[3],
        (120.0, 50.0),
        "the new row sits under its new header, at the estimate until measured"
    );
    tree.layout(p);
    assert_eq!(tops(&tree), vec![10.0, 40.0, 80.0, 120.0]);
}

#[test]
fn measuring_rows_above_the_viewport_does_not_move_what_is_on_screen() {
    // Rows estimated at 50, really 30. Scrolled so item 25 (third of S2) is
    // at the top: 25 rows of 50 above it and three headers. Measuring the
    // realized rows above it must not move it.
    let model = ListModel::from_vec((0..100).collect::<Vec<usize>>());
    let mut tree = WidgetTree::new();
    let view = ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)))
        .auto_item_height(50.0)
        .section_header_height(10.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(100.0, 10.0)))
        .sections(FixedSections(vec![10; 10]));
    // Set before the first layout, so no row is measured until the view
    // is already there.
    view.scroll_y_signal().set(25.0 * 50.0 + 3.0 * 10.0);
    let lv = tree.add(view);
    let p = SizeProposal::exact(400.0, 300.0);
    settle(&mut tree, p);

    let rows = item_rows(&tree, lv);
    let item_25 = with_list_view::<usize, _>(&tree, lv, |v| {
        v.realized_row_ids()
            .borrow()
            .iter()
            .find(|(i, _)| *i == 25)
            .map(|(_, id)| *id)
    })
    .expect("item 25 is realized");
    assert!(rows.contains(&item_25));
    assert!(
        tree.bounds(item_25).y.abs() < 0.5,
        "item 25 stays at the top, got y = {}",
        tree.bounds(item_25).y
    );
}

#[test]
fn a_provider_with_no_sections_leaves_the_list_plain() {
    // A provider that must never be asked for a section: there are none.
    struct NoSections;
    impl crate::grid_view::GridSectionProvider for NoSections {
        fn section_count(&self) -> usize {
            0
        }
        fn items_in_section(&self, _section: usize) -> usize {
            panic!("there is no section")
        }
        fn section_title(&self, _section: usize) -> String {
            panic!("there is no section")
        }
    }
    let (mut tree, lv, _model) = sectioned_list((0..5).collect(), NoSections, |v| {
        v.pinned_section_headers(true)
    });
    let p = SizeProposal::exact(400.0, 60.0);
    settle(&mut tree, p);
    with_list_view::<usize, _>(&tree, lv, |v| v.scroll_y_signal().set(30.0));
    settle(&mut tree, p);

    assert!(header_rows(&tree, lv).is_empty());
    assert_eq!(pinned_built(&tree, lv), None);
    let max = with_list_view::<usize, _>(&tree, lv, |v| v.max_scroll_y_signal().get());
    assert_eq!(max, 100.0 - 60.0);
}

#[test]
fn the_outer_scroll_area_follows_a_row_below_the_headers() {
    // Sections [2, 2] fill a 100 dp list exactly (S0 0..10, items 10..50, S1
    // 50..60, items 60..100), and the list sits in a 50 dp outer ScrollArea.
    // Item 3 is drawn at 80..100, two headers below where the metrics alone
    // would put it (60..80): the outer scroll must reach 100, not 80.
    use crate::primitives::{FixedSize, VStack};
    use crate::scroll_area::ScrollArea;
    use teksilo_core::event::{Key, Modifiers};

    let mut tree = WidgetTree::new();
    let model = ListModel::from_vec((0..4_usize).collect());
    let selection = SelectionModel::new(teksilo_data::SelectionMode::Single);
    let lv = ListView::new(model, |_i, _item, _sel| Box::new(FixedLeaf(180.0, 20.0)))
        .item_height(20.0)
        .section_header_height(10.0)
        .section_header_delegate(|_s, _t| Box::new(FixedLeaf(180.0, 10.0)))
        .sections(FixedSections(vec![2, 2]))
        .selection(selection.clone());
    let lv_id = tree.add(lv);
    let lv_box = tree.add(FixedSize::new().width(200.0).height(100.0).child(lv_id));
    let filler = tree.add(FixedLeaf(200.0, 200.0));
    let outer_content = tree.add(VStack::new().child(lv_box).child(filler));
    let outer = ScrollArea::from_id(outer_content).smooth_scrolling(false);
    let outer_y = outer.scroll_y_signal().clone();
    let _outer = tree.add(outer);
    let p = SizeProposal::exact(200.0, 50.0);
    tree.layout(p);
    tree.focus(lv_id);
    tree.layout(p);
    outer_y.set(0.0);
    tree.layout(p);

    for _ in 0..4 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        tree.layout(p);
    }
    assert_eq!(selection.selected_indices(), vec![3]);
    assert!(
        (outer_y.get() - 50.0).abs() < 0.01,
        "item 3's bottom (100) at the outer viewport's bottom, got {}",
        outer_y.get()
    );
}

/// `.export_os_handoff(Eager)` reaches the payload a drop target receives, and
/// a view without it keeps the default. With no platform backend (the test
/// tree declines every native start), an `Eager` Move drag onto a sibling
/// target is still an in-app drop, and the moved row goes.
#[test]
fn export_os_handoff_reaches_the_payload() {
    use crate::primitives::{FixedSize, VStack};
    use teksilo_core::widget_builder::WidgetBuilder as _;
    for handoff in [None, Some(teksilo_core::OsHandoff::Eager)] {
        let model = ListModel::from_vec(vec![10_usize, 20, 30]);
        let seen: Rc<Cell<Option<teksilo_core::OsHandoff>>> = Rc::new(Cell::new(None));
        let s = seen.clone();
        let mut lv = ListView::new(model.clone(), |_i, _item, _s| {
            Box::new(FixedLeaf(180.0, 30.0))
        })
        .item_height(30.0)
        .selection(SelectionModel::new(teksilo_data::SelectionMode::Single))
        .exportable(DragTransferMode::Move)
        .export_external(|items: &[usize]| {
            vec![(
                "text/plain".to_string(),
                format!("{}", items.len()).into_bytes(),
            )]
        });
        if let Some(h) = handoff {
            lv = lv.export_os_handoff(h);
        }
        let sink = FixedLeaf(180.0, 80.0).on_drop(move |payload, _pos, _ctx| {
            s.set(Some(payload.os_handoff()));
            payload.has_typed::<RowDragData<usize>>()
        });
        let mut tree = WidgetTree::new();
        tree.add(
            VStack::new()
                .spacing(0.0)
                .child(FixedSize::new().height(120.0).child(lv))
                .child(sink),
        );
        tree.layout(SizeProposal::exact(200.0, 300.0));
        drag_item(&mut tree, Point::new(50.0, 15.0), Point::new(50.0, 160.0));
        assert_eq!(
            seen.get(),
            Some(handoff.unwrap_or(teksilo_core::OsHandoff::AtWindowEdge))
        );
        assert_eq!(model.len(), 2, "the Move removed the dropped row");
    }
}

/// A sink whose native starts all start at once, as macOS's do.
struct StartingOps;
impl teksilo_core::WindowOps for StartingOps {
    fn open_window(&mut self, _c: teksilo_core::WindowConfig) -> teksilo_core::TeksiloWindowId {
        panic!("not used")
    }
    fn find_window(&self, _s: &str) -> Option<teksilo_core::TeksiloWindowId> {
        None
    }
    fn window_state(
        &self,
        _id: teksilo_core::TeksiloWindowId,
    ) -> Option<teksilo_core::WindowState> {
        None
    }
    fn windows(&self) -> Vec<teksilo_core::WindowState> {
        Vec::new()
    }
    fn focus_window(&mut self, _id: teksilo_core::TeksiloWindowId) {}
    fn close_window_by_id(&mut self, _id: teksilo_core::TeksiloWindowId) {}
    fn begin_os_drag(
        &mut self,
        _data: teksilo_core::OutboundDragData,
        _image: Option<teksilo_core::DragImageData>,
        _pointer: teksilo_tokens::PointerKind,
    ) -> teksilo_core::OsDragStart {
        teksilo_core::OsDragStart::Started
    }
}

/// Under `OsHandoff::Eager` a Move between two views of one window goes
/// through the platform and back: the source still removes the rows the
/// sibling accepted (the drop on its own window reports `InApp`), and keeps
/// them when the drag left without an in-app drop (the platform says copy).
#[test]
fn an_eager_move_onto_a_sibling_view_removes_the_rows() {
    use crate::primitives::{FixedSize, VStack};
    use teksilo_core::drag_payload::{DropOutcome, ExternalDropData};
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    for dropped_in_app in [true, false] {
        let a = ListModel::from_vec(vec![10, 20, 30]);
        let b = ListModel::from_vec(vec![100, 200]);
        let b_recv = b.clone();
        let lv_a = ListView::new(a.clone(), |_i, _it, _s| Box::new(FixedLeaf(180.0, 30.0)))
            .item_height(30.0)
            .exportable(DragTransferMode::Move)
            .export_external(|items: &[i32]| {
                vec![(
                    "text/plain".to_string(),
                    format!("{}", items.len()).into_bytes(),
                )]
            })
            .export_os_handoff(teksilo_core::OsHandoff::Eager);
        let lv_b = ListView::new(b.clone(), |_i, _it, _s| Box::new(FixedLeaf(180.0, 30.0)))
            .item_height(30.0)
            .accept_foreign_rows(true)
            .on_rows_received(move |items, at, _ctx| {
                for (k, v) in items.into_iter().enumerate() {
                    b_recv.insert(at + k, v);
                }
            });
        let mut tree = WidgetTree::new();
        tree.add(
            VStack::new()
                .spacing(0.0)
                .child(FixedSize::new().height(90.0).child(lv_a))
                .child(FixedSize::new().height(150.0).child(lv_b))
                .child(FixedLeaf(180.0, 10.0)),
        );
        tree.layout(SizeProposal::exact(200.0, 300.0));

        let mut ops = StartingOps;
        let from = Point::new(50.0, 15.0);
        let to = Point::new(50.0, 105.0);
        tree.dispatch_event_with_ops(
            WidgetEvent::pointer_down(from, PointerButton::Primary, Modifiers::NONE),
            &mut ops,
        );
        tree.dispatch_event_with_ops(
            WidgetEvent::pointer_move(Point::new(from.x + 10.0, from.y)),
            &mut ops,
        );
        tree.dispatch_event_with_ops(WidgetEvent::pointer_move(to), &mut ops);
        // The platform has the drag and brings it back over this window.
        tree.begin_external_drag(to, ExternalDropData::default(), &mut ops);
        if dropped_in_app {
            tree.end_external_drag(to, ExternalDropData::default(), &mut ops);
        } else {
            tree.cancel_external_drag(&mut ops);
        }
        tree.handle_os_drag_ended(DropOutcome::OsCopy, &mut ops);
        tree.dispatch_event_with_ops(
            WidgetEvent::pointer_up(to, PointerButton::Primary, Modifiers::NONE),
            &mut ops,
        );

        if dropped_in_app {
            assert_eq!(b.len(), 3, "the sibling received the row");
            assert_eq!(a.len(), 2, "and the source removed it");
        } else {
            assert_eq!(b.len(), 2);
            assert_eq!(a.len(), 3, "a copy out of the app keeps the row");
        }
    }
}

// ---------------------------------------------------------------------------
// A double click on a row the first click selects
// ---------------------------------------------------------------------------

mod double_click_activation {
    use super::*;
    use crate::data_views::ActivateOn;
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_data::{SelectionMode, SelectionModel};
    use teksilo_widgets_testkit::double_click_test::{
        CLICK_GAP, click, double_click_across_a_frame,
    };

    fn size() -> SizeProposal {
        SizeProposal::exact(400.0, 300.0)
    }

    fn row_center(i: usize) -> Point {
        Point::new(50.0, 15.0 + 30.0 * i as f32)
    }

    struct Setup {
        rows: usize,
        mode: SelectionMode,
        activate_on: ActivateOn,
        exportable: bool,
        preselect: Option<usize>,
    }

    impl Default for Setup {
        fn default() -> Self {
            Self {
                rows: 10,
                mode: SelectionMode::Single,
                activate_on: ActivateOn::DoubleClick,
                exportable: false,
                preselect: None,
            }
        }
    }

    fn build(setup: Setup) -> (WidgetTree, Rc<RefCell<Vec<usize>>>) {
        let activated = Rc::new(RefCell::new(Vec::new()));
        let log = activated.clone();
        let selection = SelectionModel::new(setup.mode);
        if let Some(i) = setup.preselect {
            selection.select(i);
        }
        let mut lv = ListView::new(
            ListModel::from_vec((0..setup.rows as i32).collect::<Vec<i32>>()),
            |_i, _item, _sel| Box::new(FixedLeaf(100.0, 30.0)),
        )
        .item_height(30.0)
        .selection(selection)
        .activate_on(setup.activate_on)
        .on_activate(move |i, _ctx| log.borrow_mut().push(i));
        if setup.exportable {
            lv = lv
                .exportable(crate::data_views::DragTransferMode::Copy)
                .export_external(|items: &[i32]| {
                    vec![("text/plain".into(), format!("{items:?}").into_bytes())]
                });
        }
        let mut tree = WidgetTree::new();
        tree.add(lv);
        tree.layout(size());
        (tree, activated)
    }

    #[test]
    fn a_double_click_activates_a_row_the_first_click_selects() {
        for setup in [
            Setup::default(),
            Setup {
                preselect: Some(2),
                ..Setup::default()
            },
            Setup {
                mode: SelectionMode::Multi,
                ..Setup::default()
            },
            Setup {
                exportable: true,
                ..Setup::default()
            },
        ] {
            let label = format!(
                "{:?}/{:?}/{}",
                setup.mode, setup.preselect, setup.exportable
            );
            let (mut tree, activated) = build(setup);
            double_click_across_a_frame(&mut tree, row_center(2), size());
            assert_eq!(*activated.borrow(), vec![2], "{label}");
            tree.assert_no_leaked_pointer_state();
        }
    }

    #[test]
    fn a_single_click_view_activates_on_each_click_across_a_rebuild() {
        let (mut tree, activated) = build(Setup {
            activate_on: ActivateOn::SingleClick,
            ..Setup::default()
        });
        double_click_across_a_frame(&mut tree, row_center(2), size());
        assert_eq!(*activated.borrow(), vec![2, 2]);
        tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn two_clicks_that_are_no_double_click_activate_nothing() {
        // Too slow.
        let (mut tree, activated) = build(Setup::default());
        click(&mut tree, row_center(2));
        tree.layout(size());
        tree.advance_input_time(
            teksilo_tokens::GestureProfile::MOUSE.multi_tap_interval + CLICK_GAP,
        );
        click(&mut tree, row_center(2));
        tree.layout(size());
        assert!(activated.borrow().is_empty(), "late second click");

        // On another row.
        let (mut tree, activated) = build(Setup::default());
        click(&mut tree, row_center(2));
        tree.layout(size());
        tree.advance_input_time(CLICK_GAP);
        click(&mut tree, row_center(4));
        tree.layout(size());
        assert!(activated.borrow().is_empty(), "second click on another row");

        // A cancelled press between the clicks.
        let (mut tree, activated) = build(Setup::default());
        click(&mut tree, row_center(2));
        tree.layout(size());
        tree.advance_input_time(CLICK_GAP);
        tree.pointer_down_button(row_center(2), teksilo_core::event::PointerButton::Primary);
        tree.cancel_pointer(
            teksilo_core::pointer::PointerId::MOUSE,
            teksilo_core::pointer::CancelReason::WindowDeactivated,
            &mut teksilo_core::window::NoopWindowOps,
        );
        tree.layout(size());
        assert!(activated.borrow().is_empty(), "cancelled second press");
        tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn a_touch_or_pen_double_tap_activates_a_row_the_first_tap_selects() {
        for kind in [
            teksilo_tokens::PointerKind::Touch,
            teksilo_tokens::PointerKind::Pen(teksilo_tokens::PenKind::Pen),
        ] {
            let (mut tree, activated) = build(Setup::default());
            tree.tap_with(kind, row_center(2));
            tree.layout(size());
            tree.advance_input_time(CLICK_GAP);
            tree.tap_with(kind, row_center(2));
            tree.layout(size());
            assert_eq!(*activated.borrow(), vec![2], "{kind:?}");
            tree.assert_no_leaked_pointer_state();
        }
    }

    #[test]
    fn enter_activates_the_row_a_click_selected() {
        let (mut tree, activated) = build(Setup::default());
        click(&mut tree, row_center(2));
        tree.layout(size());
        tree.press_key(
            teksilo_core::event::Key::Enter,
            teksilo_core::event::Modifiers::NONE,
        );
        tree.layout(size());
        assert_eq!(*activated.borrow(), vec![2]);
    }

    /// The row is scrolled out of the realized window and back between the
    /// clicks: its node was destroyed, so the second click is a first one.
    #[test]
    fn a_click_after_the_row_left_the_window_is_a_first_click() {
        let (mut tree, activated) = build(Setup {
            rows: 500,
            ..Setup::default()
        });
        let scroll = {
            let any = tree.widget_as_any(row_owner(&tree)).unwrap();
            any.downcast_ref::<ListView<i32>>()
                .unwrap()
                .scroll_y_signal()
                .clone()
        };
        click(&mut tree, row_center(2));
        tree.layout(size());
        scroll.set(5000.0);
        tree.layout(size());
        scroll.set(0.0);
        tree.layout(size());
        tree.advance_input_time(CLICK_GAP);
        click(&mut tree, row_center(2));
        tree.layout(size());
        assert!(activated.borrow().is_empty());
        tree.assert_no_leaked_pointer_state();
    }

    /// A drag that starts on the row between the clicks ends the streak.
    #[test]
    fn a_click_after_a_drag_is_a_first_click() {
        let (mut tree, activated) = build(Setup {
            exportable: true,
            ..Setup::default()
        });
        click(&mut tree, row_center(2));
        tree.layout(size());
        tree.drag(row_center(2), Point::new(60.0, 160.0));
        tree.layout(size());
        tree.advance_input_time(CLICK_GAP);
        click(&mut tree, row_center(2));
        tree.layout(size());
        assert!(activated.borrow().is_empty(), "{:?}", activated.borrow());
    }

    /// The ListView root (the tree's only root widget).
    fn row_owner(tree: &WidgetTree) -> WidgetId {
        tree.roots()[0]
    }
}

#[test]
fn a_drag_move_that_leaves_the_insertion_line_where_it_was_notifies_nothing() {
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let (mut tree, lv, _model) = sectioned_list(
        vec![10, 20, 30, 40, 50, 60],
        FixedSections(vec![2, 3, 1]),
        |v| v.reorderable(true),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    let from = Point::new(20.0, 135.0);
    tree.dispatch_event(WidgetEvent::pointer_down(
        from,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(30.0, 135.0)));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(30.0, 85.0)));
    let line = with_list_view::<usize, _>(&tree, lv, |v| v.drop_feedback_signal().get());
    assert!(line.is_some(), "the drag shows an insertion line");

    // Reconcile what the moves so far changed, then move a pixel: the line
    // stays where it is, so nothing is left for the next frame to redo.
    tree.reconcile();
    assert!(!tree.needs_reconcile(), "the tree is settled");
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(31.0, 85.0)));
    assert_eq!(
        with_list_view::<usize, _>(&tree, lv, |v| v.drop_feedback_signal().get()),
        line
    );
    assert!(
        !tree.needs_reconcile(),
        "an unchanged line must not dirty the view"
    );

    // A move that changes the line does.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(31.0, 145.0)));
    let moved = with_list_view::<usize, _>(&tree, lv, |v| v.drop_feedback_signal().get());
    assert_ne!(moved, line);
    assert!(tree.needs_reconcile(), "a moved line is repainted");
}

/// Under single-click activation a double click activates the row twice, and
/// `on_activate_with` says which click each one is: the first click selects
/// the row, which rebuilds it, and the count is kept across that.
#[test]
fn a_single_click_list_says_which_click_of_a_double_click_activated() {
    use teksilo_widgets_testkit::double_click_test::double_click_across_a_frame;
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = seen.clone();
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new();
    tree.add(
        ListView::new(
            ListModel::from_vec((0..10usize).collect()),
            |_i, _item, _sel| Box::new(FixedLeaf(100.0, 20.0)),
        )
        .item_height(20.0)
        .selection(selection.clone())
        .activate_on(crate::data_views::ActivateOn::SingleClick)
        .on_activate_with(move |i, how, _ctx| log.borrow_mut().push((i, how.click_count()))),
    );
    let size = SizeProposal::exact(400.0, 300.0);
    tree.layout(size);
    tree.layout(size);
    double_click_across_a_frame(&mut tree, teksilo_canvas::Point::new(50.0, 50.0), size);
    assert!(selection.is_selected(2));
    assert_eq!(*seen.borrow(), vec![(2, Some(1)), (2, Some(2))]);
    tree.assert_no_leaked_pointer_state();
}
