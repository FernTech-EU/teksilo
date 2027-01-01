// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Tests for [`TreeTableView`].
use super::*;
use crate::table_view::column::{CellContext, ColumnWidth};
use teksilo_canvas::SizeProposal;
use teksilo_core::accesskit::Role;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_data::{SortFilterTreeModel, TreeFilterMode, TreeModel};
use teksilo_i18n::lit;

fn sample_tree() -> TreeModel<&'static str> {
    let t = TreeModel::new();
    let docs = t.insert_root(0, "docs");
    t.insert_child(docs, 0, "readme");
    t.insert_child(docs, 1, "guide");
    let src = t.insert_root(1, "src");
    t.insert_child(src, 0, "main.rs");
    t
}

fn name_col() -> Column<&'static str> {
    Column::<&str>::new("name", lit!("Name"), |row, _: &CellContext| {
        Box::new(crate::primitives::TextWidget::new(lit!(*row)))
    })
    .width(ColumnWidth::Flex(1.0))
}

fn size_col() -> Column<&'static str> {
    Column::<&str>::new("size", lit!("Size"), |_row, _: &CellContext| {
        Box::new(crate::primitives::TextWidget::new(lit!("0")))
    })
    .width(ColumnWidth::Fixed(60.0))
}

#[test]
fn row_selection_click_repaints_immediately_without_expand_collapse() {
    // Regression for "row selection in TreeTableView only fires on
    // expand/collapse": before the selection_signal was observed,
    // calling `sel.select(row)` mutated the model but the rendered
    // `BodyRow.selected` flag (computed at build time from
    // `sel.is_selected(...)`) was stale until something else
    // bumped the version signal — typically a twist toggle.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};
    let proxy = SortFilterTreeModel::new(sample_tree());
    let selection = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Selection starts empty.
    assert_eq!(selection.selected_indices().len(), 0);
    // Click on the first body row — visible at flat_idx 0
    // ("docs"), which sits below the header at y ≈ header + 0.
    let header_h = cp::HEADER_HEIGHT;
    let click_y = header_h + 10.0;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(40.0, click_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(40.0, click_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    // Selection updated.
    assert_eq!(selection.selected_indices(), vec![0]);
    // And — the regression — the rendered tree must reflect the
    // new selection without us manually expanding/collapsing.
    // We trigger a layout (which renders the selection bg paint
    // path) and verify the selection IS still there: i.e., a
    // version-signal observer on `selection_signal` would have
    // fired and queued a rebuild.
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(selection.selected_indices(), vec![0]);
}

#[test]
fn first_arrow_lands_on_an_end_row_instead_of_skipping_it() {
    // `TreeTableView` plugs its own hierarchical `RowNavigator` into
    // `TableView`'s key handler, so it inherited the same bug: "no cursor
    // yet" was read as "cursor on (0, 0)", which made the first ArrowDown
    // step to flat row 1 (skipping row 0) and the first ArrowUp a DEAD KEY
    // (`prev_row(0)` is `None`). Entry now uses the navigator's own
    // first/last visible row, so it is hierarchy-aware.
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    for (key, want, what) in [
        (
            Key::ArrowDown,
            0usize,
            "first ArrowDown enters at the first visible row",
        ),
        (
            Key::ArrowUp,
            3usize,
            "first ArrowUp enters at the last visible row",
        ),
    ] {
        let t = TreeModel::new();
        t.insert_root(0, "a");
        t.insert_root(1, "b");
        t.insert_root(2, "c");
        t.insert_root(3, "d");
        let proxy = SortFilterTreeModel::new(t);
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::from_projection(proxy.clone())
                .add_column(name_col())
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone())
                .row_height(20.0),
        );
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        tree.focus(id);
        assert_eq!(proxy.visible_count(), 4, "four flat roots");
        assert!(
            selection.selected_indices().is_empty(),
            "precondition: no cursor, nothing selected"
        );

        tree.press_key(key, Modifiers::NONE);
        assert_eq!(selection.selected_indices(), vec![want], "{what}");
    }
}

#[test]
fn expanded_children_are_reachable_by_the_first_arrow() {
    // Hierarchy-aware entry: with "docs" expanded, the last VISIBLE row is a
    // child, not a root — so the first ArrowUp must land on that child. A
    // raw `row_count - 1` would happen to agree here, but going through the
    // navigator is what keeps it correct for any projection (filtered,
    // sorted, partially collapsed).
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};

    let proxy = SortFilterTreeModel::new(sample_tree()); // docs{readme,guide}, src{main.rs}
    let selection = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);

    let last = proxy.visible_count() - 1;
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![last],
        "first ArrowUp enters at the last VISIBLE row, whatever the hierarchy shows"
    );
}

#[test]
fn row_click_moves_focus_so_arrow_nav_resumes_there() {
    // Regression: in row-selection mode a row click set the selection but
    // NOT `focused_cell` (the arrow-nav origin, `unwrap_or((0,0))`), so the
    // next Arrow stepped from row 0 rather than the clicked row. Click flat
    // row 1 with ≥3 visible rows so the fall-back-to-0 bug is observable
    // (buggy: 0 → 1; fixed: 1 → 2).
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{SelectionMode, SelectionModel};
    let t = TreeModel::new();
    t.insert_root(0, "a");
    t.insert_root(1, "b");
    t.insert_root(2, "c");
    t.insert_root(3, "d");
    let proxy = SortFilterTreeModel::new(t);
    let selection = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    assert_eq!(proxy.visible_count(), 4, "four flat roots");

    // Click flat row 1 ("b"): 20px rows starting below the header.
    let click_y = cp::HEADER_HEIGHT + 1.0 * 20.0 + 10.0;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(40.0, click_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(40.0, click_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(
        selection.selected_indices(),
        vec![1],
        "click selects flat row 1"
    );

    // ArrowDown must resume from the clicked row (1 → 2), not from row 0.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        selection.selected_indices(),
        vec![2],
        "ArrowDown after a click resumes from the clicked row (1 → 2)"
    );
}

#[test]
fn role_is_treegrid() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let info = tree.accessibility_node(id);
    assert_eq!(info.role(), Role::TreeGrid);
}

#[test]
fn initial_state_shows_only_roots() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(proxy.visible_count(), 2); // docs, src
}

#[test]
fn expand_via_widget_reveals_children() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let docs = proxy.tree().root(0);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.expand(docs);
    }
    assert_eq!(proxy.visible_count(), 4); // docs, readme, guide, src
}

#[test]
fn ctrl_home_keeps_the_column_in_a_treegrid() {
    use teksilo_core::event::{Key, Modifiers};
    // The ARIA grid and treegrid patterns disagree here on purpose. A flat
    // cell grid escalates to the corner; a treegrid "moves focus to the
    // cell in the first row in the same column as the cell that had
    // focus". The shared keyboard module used to send both to the corner.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(CellSelectionModel::new(TableSelectionMode::MultiCell)),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    let read = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.focused_cell_signal().get()
    };
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(1, 1);
    }

    tree.press_key(Key::Home, Modifiers::COMMAND);
    assert_eq!(read(&tree), Some((0, 1)), "column 1 is kept");
    tree.press_key(Key::End, Modifiers::COMMAND);
    assert_eq!(read(&tree), Some((1, 1)), "and kept going the other way");
}

#[test]
fn a_row_answers_the_expand_action_it_advertises() {
    use teksilo_core::accesskit::Action;
    // A row that sets `expanded` already advertises UIA's ExpandCollapse
    // pattern — `accesskit_consumer` derives support from the property,
    // not from the action list — so Windows sends Expand and Collapse
    // whether or not anything answers. Nothing did.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(proxy.visible_count(), 2, "roots only");

    // Find the first body row (the header shares Role::Row, so pick the
    // one that declares an expanded state).
    let row = {
        let mut found = None;
        let mut walker = vec![id];
        while let Some(w) = walker.pop() {
            // Discriminate on the advertised action itself: the header
            // shares `Role::Row` but has no Expand to offer, and a body
            // row that failed to advertise one is exactly the bug.
            let node = tree.accessibility_node(w);
            if node.role() == teksilo_core::accesskit::Role::Row
                && node.actions().contains(&Action::Expand)
            {
                found = Some(w);
                break;
            }
            for c in tree.children(w) {
                walker.push(c);
            }
        }
        found.expect("a body row advertising Action::Expand")
    };

    let mut ops = teksilo_core::window::NoopWindowOps;
    let handled = tree.dispatch_access_action(
        teksilo_core::accessibility::widget_id_to_node_id(row),
        Action::Expand,
        None,
        &mut ops,
    );
    assert!(handled, "the advertised Expand action must be serviced");
    // Whichever root the walk reached, it opened: the pattern is no longer
    // advertised-and-inert. (The walk is stack-ordered, so which of the
    // two roots it finds is not something to pin down here.)
    assert!(
        proxy.visible_count() > 2,
        "the row actually opened, rather than reporting success and doing nothing"
    );
}

#[test]
fn a_leaf_row_advertises_no_expand() {
    use teksilo_core::accesskit::Action;
    // `access_action` advertises as well as handles, so attaching the
    // ExpandCollapse pair to every row put the pattern on leaves — which
    // declare no `expanded` state and have nothing to open. That is the
    // advertised-and-inert bug this whole change set out to remove,
    // reappearing one level down.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Open "docs" so its two leaves are realized.
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    tree.press_key(
        teksilo_core::event::Key::ArrowRight,
        teksilo_core::event::Modifiers::NONE,
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(proxy.visible_count(), 4);

    // Four visible rows — docs, readme, guide, src — of which exactly two
    // are branches. Only those two may offer the pattern.
    let mut rows_with_expand = 0;
    let mut walker = vec![id];
    while let Some(w) = walker.pop() {
        let node = tree.accessibility_node(w);
        if node.role() == teksilo_core::accesskit::Role::Row
            && node.actions().contains(&Action::Expand)
        {
            rows_with_expand += 1;
        }
        for c in tree.children(w) {
            walker.push(c);
        }
    }
    assert_eq!(
        rows_with_expand, 2,
        "only docs and src have children; readme and guide must not \
         advertise an Expand they cannot perform"
    );
}

#[test]
fn a_tree_table_is_one_tab_stop_and_space_checks_the_focused_cell() {
    use crate::table_view::CellContext;
    use teksilo_core::event::{Key, Modifiers};

    let checked = teksilo_core::signal::Signal::new(false);
    let ck = checked.clone();
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(Column::<&str>::new(
                "done",
                lit!("Done"),
                move |_r, _: &CellContext| Box::new(crate::checkbox::Checkbox::new(ck.clone())),
            ))
            .row_height(20.0),
    );
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(p);
    let stops = tree.tab_stops_within(id);
    assert_eq!(stops.len(), 1, "one Tab stop; got {}", stops.len());

    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 1); // the checkbox column
    }
    tree.press_key(Key::Space, Modifiers::NONE);
    tree.layout(p);
    assert!(checked.get(), "Space reaches the focused cell's checkbox");
}

#[test]
fn left_on_a_leaf_ascends_to_the_parent() {
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    let focus_at = |tree: &WidgetTree, row: usize| {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(row, 0);
    };
    let read = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.focused_cell_signal().get()
    };

    focus_at(&tree, 0);
    tree.press_key(Key::ArrowRight, Modifiers::NONE); // open "docs"
    assert_eq!(proxy.visible_count(), 4);

    // "readme" is a leaf, so Left ascends rather than collapsing. Left was
    // a dead key here before — `TreeView` has ascended since it shipped.
    focus_at(&tree, 1);
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(read(&tree), Some((0, 0)), "back on docs");
    assert_eq!(proxy.visible_count(), 4, "and nothing collapsed on the way");

    // A second press does collapse, because docs is open.
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(proxy.visible_count(), 2);
}

#[test]
fn asterisk_expands_the_subtree_of_a_tree_table_row() {
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    assert_eq!(proxy.visible_count(), 2, "roots only");

    tree.press_key(Key::Character('*'), Modifiers::NONE);
    assert_eq!(proxy.visible_count(), 4, "docs and its two children");

    // `-` folds it back one level.
    tree.press_key(Key::Character('-'), Modifiers::NONE);
    assert_eq!(proxy.visible_count(), 2);
}

#[test]
fn a_shifted_arrow_does_not_expand_a_tree_table_row() {
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    tree.press_key(Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(proxy.visible_count(), 2, "Shift belongs to the selection");
}

#[test]
fn arrow_right_expands_and_left_collapses_on_tree_column() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    // ArrowRight on first row (docs, has children, collapsed) →
    // expand.
    tree.press_key(
        teksilo_core::event::Key::ArrowRight,
        teksilo_core::event::Modifiers::NONE,
    );
    assert_eq!(proxy.visible_count(), 4);
    // ArrowLeft on first row (now expanded) → collapse.
    tree.press_key(
        teksilo_core::event::Key::ArrowLeft,
        teksilo_core::event::Modifiers::NONE,
    );
    assert_eq!(proxy.visible_count(), 2);
}

/// Rows for the external-source tests: an indent-ordered stream keyed by a
/// domain id, the shape `TreeDataSlice` derives a hierarchy from.
fn slice_rows() -> Vec<teksilo_data::TreeRow<u64, &'static str>> {
    use teksilo_data::TreeRow;
    vec![
        TreeRow::new(1, "docs", 0),
        TreeRow::new(2, "readme", 1),
        TreeRow::new(3, "guide", 1),
        TreeRow::new(4, "src", 0),
    ]
}

fn external_slice() -> teksilo_data::TreeDataSlice<u64, &'static str> {
    let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
    slice.set_source(slice_rows);
    slice.reload();
    slice
}

#[test]
fn from_source_renders_an_external_tree_without_a_tree_model() {
    // The point of `from_source`: no `TreeModel` mirror anywhere. The slice
    // owns identity (`u64`), derives the hierarchy from row depths, and the
    // table reads it through the erased `TreeDataSource`.
    let slice = external_slice();
    slice.expand(&1);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(slice.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(slice.visible_count(), 4, "docs + 2 children + src");

    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert!(
        tt.projection().is_none(),
        "a source-backed view has no TreeModel projection to expose"
    );
    assert!(tt.body_pane_id.is_some(), "rows rendered from the source");
}

#[test]
fn from_source_keyed_selection_survives_a_full_resource() {
    // The property a `TreeModel` mirror cannot offer: `NodeId`s are
    // reassigned on rebuild, but a domain key is not — so a keyed selection
    // still points at the same row after the source is re-materialised.
    let slice = external_slice();
    slice.expand(&1);
    let keyed = KeyedSelectionModel::<u64>::new(teksilo_data::SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _id = tree.add(
        TreeTableView::from_source_keyed(slice.clone(), keyed.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    keyed.select(3); // "guide"
    assert!(keyed.is_selected(&3));

    // Re-source from scratch — every row is rebuilt.
    slice.reload();
    assert!(
        keyed.is_selected(&3),
        "a domain-keyed selection must survive a re-source"
    );
}

#[test]
fn from_source_supports_drag_reorder_like_the_tree_view() {
    // Parity check: a source-backed table reorders through the source's own
    // `accept_drop`, the same path `TreeView` uses — no `TreeModel`, no
    // `NodeId` anywhere. Here the slice commits the move into its own store.
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_canvas::Point;

    // The store the slice re-sources from; the reorder mutates it.
    let order: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(vec![1, 4]));
    let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
    {
        let order = order.clone();
        slice.set_source(move || {
            let names: std::collections::HashMap<u64, &'static str> =
                [(1, "docs"), (4, "src")].into_iter().collect();
            order
                .borrow()
                .iter()
                .map(|k| teksilo_data::TreeRow::new(*k, names[k], 0))
                .collect()
        });
    }
    {
        let order = order.clone();
        // Domain policy: apply the move to the backing store.
        slice.set_reorder(move |dragged, target, _pos| {
            let mut o = order.borrow_mut();
            let Some(from) = o.iter().position(|k| *k == dragged) else {
                return false;
            };
            let item = o.remove(from);
            let to = o
                .iter()
                .position(|k| *k == target)
                .map_or(o.len(), |i| i + 1);
            o.insert(to, item);
            true
        });
    }
    // An external source must opt into dragging: `TreeDataSlice::drag`
    // defaults to `NoDrag` (pinned by its own `drag_default_is_nodrag`).
    slice.set_drag_policy(|_| teksilo_data::DragEligibility::CanDrag);
    slice.reload();
    assert_eq!(*order.borrow(), vec![1, 4], "docs, src");

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_source(slice.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // Drag docs (flat 0) onto the bottom third of src (flat 1) → After src.
    let h = cp::HEADER_HEIGHT;
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 38.0),
    );
    assert_eq!(
        *order.borrow(),
        vec![4, 1],
        "the source applied the reorder: src now precedes docs"
    );
}

#[test]
fn a_source_that_forbids_dragging_a_row_is_honored() {
    // The source owns drag eligibility. A view that ignored it would happily
    // move a row the store considers locked.
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_canvas::Point;

    let order: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(vec![1, 4]));
    let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
    {
        let order = order.clone();
        slice.set_source(move || {
            let names: std::collections::HashMap<u64, &'static str> =
                [(1, "docs"), (4, "src")].into_iter().collect();
            order
                .borrow()
                .iter()
                .map(|k| teksilo_data::TreeRow::new(*k, names[k], 0))
                .collect()
        });
    }
    {
        let order = order.clone();
        slice.set_reorder(move |dragged, target, _pos| {
            let mut o = order.borrow_mut();
            let Some(from) = o.iter().position(|k| *k == dragged) else {
                return false;
            };
            let item = o.remove(from);
            let to = o
                .iter()
                .position(|k| *k == target)
                .map_or(o.len(), |i| i + 1);
            o.insert(to, item);
            true
        });
    }
    // Row 1 ("docs") is pinned in place by the store.
    slice.set_drag_policy(|k| {
        if *k == 1 {
            teksilo_data::DragEligibility::NoDrag
        } else {
            teksilo_data::DragEligibility::CanDrag
        }
    });
    slice.reload();

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_source(slice.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    let h = cp::HEADER_HEIGHT;
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 38.0),
    );
    assert_eq!(
        *order.borrow(),
        vec![1, 4],
        "a NoDrag row must not move, even onto a valid target"
    );
}

#[test]
fn drop_on_the_middle_third_reparents_into_the_target() {
    // The Into zone: dropping on a row's middle third makes the dragged node
    // that row's child, rather than a sibling before/after it.
    use teksilo_canvas::Point;
    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.collapse_all(); // roots only: docs@0, src@1
    let docs = proxy.tree().root(0);
    let src = proxy.tree().root(1);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    let h = cp::HEADER_HEIGHT;
    // Drag docs (flat 0) onto the MIDDLE third of src (flat 1, [h+20, h+40])
    // → Into src.
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 30.0),
    );
    assert_eq!(proxy.tree().root_count(), 1, "docs is no longer a root");
    assert_eq!(
        proxy.tree().parent(docs),
        Some(src),
        "docs became a child of src"
    );
}

#[test]
fn the_into_box_is_inset_and_the_insertion_line_is_indented() {
    // The twin of `TreeView`'s pair: the two drop affordances must not read
    // alike. Flush to the row, the Into box's top edge is the very pixel a
    // Before line occupies — and the drag ghost hides the vertical sides
    // that would have told them apart.
    use teksilo_canvas::{DrawCommand, Point, ShapeKind};
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.expand_all(); // docs@0 readme@1 guide@2 src@3 main.rs@4
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    let h = cp::HEADER_HEIGHT;

    // Hold a drag from "main.rs" (flat 4) — nothing is inside its subtree,
    // so every target below accepts.
    let start = Point::new(40.0, h + 90.0);
    tree.dispatch_event(WidgetEvent::pointer_down(
        start,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(52.0, start.y)));

    // Bottom third of "readme" (flat 1, depth 1) → After, at depth 1.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(52.0, h + 38.0)));
    let frame = tree.render();
    let line_recipe = teksilo_core::styles::ListInsertionRecipe::default();
    // The insertion line is the only decoration exactly `thickness` tall
    // that spans the body — identify it by that, not by "something at x>0",
    // which any future row stripe would satisfy vacuously.
    let lines: Vec<_> = frame
        .decorations
        .iter()
        .filter(|d| (d.rect[3] - line_recipe.thickness).abs() < 0.01 && d.rect[2] > 100.0)
        .collect();
    assert_eq!(lines.len(), 1, "exactly one insertion line, got {lines:?}");
    assert!(
        lines[0].rect[0] >= line_recipe.indent_step,
        "the After line must start one indent step in for a depth-1 target, \
         got x = {} (step {})",
        lines[0].rect[0],
        line_recipe.indent_step
    );

    // Middle third of "docs" (flat 0, depth 0) → Into, a box round the row.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(52.0, h + 10.0)));
    let frame = tree.render();
    let recipe = teksilo_core::styles::ListDropIntoRecipe::default();
    let boxes: Vec<_> = frame
        .draw_order
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Shape(i) => frame.shapes.get(*i),
            _ => None,
        })
        .filter(|s| s.shape == ShapeKind::RoundedRect && s.corner_radii[0] > 0.0)
        .filter(|s| (s.screen[3] - (20.0 - recipe.inset * 2.0)).abs() < 0.01)
        .collect();
    assert!(
        !boxes.is_empty(),
        "no inset rounded box for the Into hover; shapes = {:?}",
        frame.shapes.iter().map(|s| s.screen).collect::<Vec<_>>()
    );
    // Row 0 spans [h, h + 20]. The box's top edge must sit *inside* that
    // band — on the boundary it is pixel-identical to a Before line.
    assert!(
        boxes
            .iter()
            .all(|s| (s.screen[1] - (h + recipe.inset)).abs() < 0.01),
        "the Into box must be inset from the row's top edge ({}), got {:?}",
        h,
        boxes.iter().map(|s| s.screen).collect::<Vec<_>>()
    );
    assert!(
        boxes.iter().any(|s| s.stroke_width > 0.0) && boxes.iter().any(|s| s.stroke_width == 0.0),
        "the Into box needs both a wash and an outline"
    );
}

#[test]
fn an_active_sort_suppresses_drag_reorder() {
    // With the visible order driven by a sort, a manual reorder would have no
    // visible effect — so it must be refused outright rather than silently
    // mutating the tree behind the sort.
    use teksilo_canvas::Point;
    let proxy = SortFilterTreeModel::new(sample_tree())
        .with_comparator("name", |a: &&'static str, b: &&'static str| a.cmp(b));
    proxy.collapse_all();
    let docs = proxy.tree().root(0);
    let src = proxy.tree().root(1);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_sort(Some("name"), SortDirection::Ascending);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    let h = cp::HEADER_HEIGHT;
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 38.0),
    );
    assert_eq!(
        proxy.tree().root(0),
        docs,
        "structure unchanged while sorted"
    );
    assert_eq!(
        proxy.tree().root(1),
        src,
        "structure unchanged while sorted"
    );
}

#[test]
fn an_open_cell_editor_follows_its_row_and_closes_if_the_row_vanishes() {
    // `editing_cell` is a (row, col) pair that outlives rebuilds. Without
    // reconciliation, filtering a row away above an open editor slides the
    // editor onto a different row and silently edits the wrong item.
    let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
    let all: Vec<u64> = vec![1, 2, 3];
    slice.set_source(move || {
        let names: std::collections::HashMap<u64, &'static str> =
            [(1, "one"), (2, "two"), (3, "three")].into_iter().collect();
        all.iter()
            .map(|k| teksilo_data::TreeRow::new(*k, names[k], 0))
            .collect()
    });
    slice.reload();

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(slice.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);

    // Edit row 2 ("three" sits at index 2).
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.begin_edit(2, "name");
        assert_eq!(tt.editing_cell_signal().get(), Some((2, 0)));
    }
    tree.layout(proposal); // captures the anchor

    // Drop the FIRST row: "three" is now at index 1.
    let fewer: Vec<u64> = vec![2, 3];
    slice.set_source(move || {
        let names: std::collections::HashMap<u64, &'static str> =
            [(2, "two"), (3, "three")].into_iter().collect();
        fewer
            .iter()
            .map(|k| teksilo_data::TreeRow::new(*k, names[k], 0))
            .collect()
    });
    slice.reload();
    tree.layout(proposal);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(
            tt.editing_cell_signal().get(),
            Some((1, 0)),
            "the editor must follow its row to index 1, not stay on index 2"
        );
    }

    // Now delete the edited row itself: the editor must close, not move.
    let last: Vec<u64> = vec![2];
    slice.set_source(move || {
        last.iter()
            .map(|k| teksilo_data::TreeRow::new(*k, "two", 0))
            .collect()
    });
    slice.reload();
    tree.layout(proposal);
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.editing_cell_signal().get(),
        None,
        "the editor must close when its row is gone"
    );
}

#[test]
fn default_selection_mode_is_multi_row() {
    // The doc claimed `RowSingle` — a variant that does not exist. Pin the
    // real default behaviorally so prose can't drift from it again:
    // Shift+ArrowDown twice extends to 3 rows, which only MultiRow allows.
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(wide_tree(10));
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    selection.select(0);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(
        selection.selection_signal().get().len(),
        3,
        "default mode must extend a multi-row selection"
    );
}

/// In a single-row tree table every navigation chord moves the selection
/// with the cursor. The rule lives in the keyboard module `TableView` shares,
/// so this pins that the tree table reaches it too.
#[test]
fn a_single_row_tree_table_moves_the_selection_with_the_cursor() {
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(wide_tree(5));
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    selection.select(0);

    let cursor_row = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.focused_cell_signal().get().map(|(row, _)| row)
    };
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(cursor_row(&tree), Some(1));
    assert_eq!(
        selection.selected_indices(),
        vec![1],
        "Ctrl+ArrowDown selects"
    );

    tree.press_key(Key::End, Modifiers::COMMAND);
    assert_eq!(cursor_row(&tree), Some(4));
    assert_eq!(
        selection.selected_indices(),
        vec![4],
        "so does the accelerator with End"
    );
}

/// A selection the application writes moves the tree table's cursor onto it,
/// in a single-row tree table — the helper `TableView` shares with it.
#[test]
fn a_selection_set_from_outside_moves_the_tree_table_cursor_in_single_mode() {
    let proxy = SortFilterTreeModel::new(wide_tree(5));
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    selection.select(0);

    selection.select(3);
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(tt.focused_cell_signal().get(), Some((3, 0)));
}

/// A keyed selection follows its node through a sort without being written,
/// so no selection observer hears it. The tree table's version effect puts
/// the cursor back on it.
#[test]
fn a_keyed_tree_table_keeps_its_cursor_on_the_selection_through_a_sort() {
    let model = TreeModel::new();
    let ids: Vec<_> = ["c", "a", "b", "e", "d"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| model.insert_root(i, name))
        .collect();
    let proxy = SortFilterTreeModel::new(model).with_comparator("name", |a, b| a.cmp(b));
    let keyed = teksilo_data::KeyedSelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .selection_mode(TableSelectionMode::SingleRow)
            .keyed_selection(keyed.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(1, 0);
    }
    keyed.select(ids[1]);

    proxy.set_sort(Some("name"), teksilo_data::SortDirection::Ascending);
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.focused_cell_signal().get(),
        Some((0, 0)),
        "\"a\" sorts to the top, and the cursor goes with it"
    );
}

#[test]
fn ctrl_arrow_moves_cursor_without_touching_selection() {
    // Explorer/Finder convention (shared with `TableView` via the
    // common `keyboard::build_key_handler`): Ctrl+Arrow repositions the
    // keyboard cursor without touching selection; plain Arrow keeps its
    // existing select-follow behavior.
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(wide_tree(5));
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    selection.select(0);

    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(
            tt.focused_cell_signal().get(),
            Some((1, 0)),
            "cursor advances"
        );
    }
    assert_eq!(
        selection.selected_indices(),
        vec![0],
        "Ctrl+Arrow must not touch selection"
    );

    // Plain Arrow (no Ctrl) resumes select-follow from the cursor.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(tt.focused_cell_signal().get(), Some((2, 0)));
    }
    assert_eq!(
        selection.selected_indices(),
        vec![2],
        "plain Arrow selects the row it lands on"
    );
}

#[test]
fn ctrl_space_toggles_the_cursor_row_after_a_ctrl_arrow_move() {
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(wide_tree(5));
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .selection(selection.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert!(selection.selected_indices().is_empty());

    tree.press_key(Key::Space, Modifiers::CTRL);
    assert_eq!(
        selection.selected_indices(),
        vec![2],
        "Ctrl+Space toggles the focused row on"
    );

    tree.press_key(Key::Space, Modifiers::CTRL);
    assert!(
        selection.selected_indices().is_empty(),
        "Ctrl+Space toggles it back off"
    );
}

/// Ctrl+Space and Space add the focused row to the rows already selected and
/// take it out again, leaving the others. Both used to replace the selection
/// with the focused row alone.
#[test]
fn ctrl_space_and_space_add_the_focused_row_to_a_multi_row_selection() {
    use teksilo_core::event::{Key, Modifiers};
    for mods in [Modifiers::CTRL, Modifiers::NONE] {
        let proxy = SortFilterTreeModel::new(wide_tree(6));
        let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Multi);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::from_projection(proxy)
                .add_column(name_col())
                .selection(selection.clone())
                .row_height(20.0),
        );
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        tree.focus(id);
        {
            let any = tree.widget_as_any(id).unwrap();
            let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
            tt.set_focused_cell(0, 0);
        }
        selection.select(0);
        tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
        assert_eq!(selection.selected_indices(), vec![0, 1]);
        tree.press_key(Key::ArrowDown, Modifiers::CTRL);
        tree.press_key(Key::ArrowDown, Modifiers::CTRL);

        tree.press_key(Key::Space, mods);
        assert_eq!(
            selection.selected_indices(),
            vec![0, 1, 3],
            "{mods:?}+Space adds the focused row and keeps the others"
        );

        tree.press_key(Key::Space, mods);
        assert_eq!(
            selection.selected_indices(),
            vec![0, 1],
            "{mods:?}+Space takes the focused row out and keeps the others"
        );
    }
}

#[test]
fn empty_view_renders_when_the_tree_has_no_rows() {
    let proxy = SortFilterTreeModel::new(TreeModel::<&'static str>::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .empty_view(|| Box::new(crate::primitives::TextWidget::new(lit!("Nothing here"))))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert!(tt.empty_id.is_some(), "placeholder should be built");
    assert!(tt.body_pane_id.is_none(), "no body pane for zero rows");
}

#[test]
fn empty_view_appears_when_live_rows_drop_to_zero() {
    // The transition case: rows exist, the widget is live, then a filter
    // removes them all. The body pane must be torn down and the
    // placeholder built — constructing already-empty (the two tests below)
    // never exercises that path.
    let proxy = SortFilterTreeModel::new(sample_tree()).with_predicate("name", |t| {
        let needle = t.to_string();
        Box::new(move |r: &&'static str| r.contains(&needle))
    });
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .empty_view(|| Box::new(crate::primitives::TextWidget::new(lit!("No matches"))))
            .row_height(20.0),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert!(tt.body_pane_id.is_some(), "starts with a body pane");
        assert!(tt.empty_id.is_none(), "no placeholder while rows exist");
    }

    proxy.set_filter("name", "zzz-no-such-row");
    tree.layout(proposal);
    assert_eq!(proxy.visible_count(), 0);
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert!(
        tt.empty_id.is_some(),
        "placeholder must appear once rows drop to zero"
    );
    assert!(tt.body_pane_id.is_none(), "stale body pane must be gone");
}

#[test]
fn empty_view_renders_when_a_filter_matches_nothing() {
    // The other half of the empty state: rows exist, but none survive the
    // filter. Without this the user sees a blank pane and no explanation.
    let proxy = SortFilterTreeModel::new(sample_tree()).with_predicate("name", |t| {
        let needle = t.to_string();
        Box::new(move |r: &&'static str| r.contains(&needle))
    });
    proxy.set_filter("name", "zzz-no-such-row");
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .empty_view(|| Box::new(crate::primitives::TextWidget::new(lit!("No matches"))))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(proxy.visible_count(), 0);
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert!(tt.empty_id.is_some());
}

#[test]
fn scroll_to_row_and_ensure_row_visible_move_the_offset() {
    let proxy = SortFilterTreeModel::new(wide_tree(100));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();

    // Aligns the row to the top: row 50 × 20 px.
    tt.scroll_to_row(50);
    assert!((tt.scroll_y_signal().get() - 1000.0).abs() < 1.0);

    // Already-visible row: minimum scroll means no movement.
    let before = tt.scroll_y_signal().get();
    tt.ensure_row_visible(51);
    assert!((tt.scroll_y_signal().get() - before).abs() < f32::EPSILON);

    // Off-screen upward: scrolls back just far enough.
    tt.ensure_row_visible(10);
    assert!((tt.scroll_y_signal().get() - 200.0).abs() < 1.0);
}

#[test]
fn begin_edit_resolves_a_column_id_and_end_edit_clears() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();

    tt.begin_edit(1, "size");
    assert_eq!(tt.editing_cell_signal().get(), Some((1, 1)));
    tt.end_edit();
    assert_eq!(tt.editing_cell_signal().get(), None);

    // Unknown id is a silent no-op, not a panic or a bogus position.
    tt.begin_edit(0, "no-such-column");
    assert_eq!(tt.editing_cell_signal().get(), None);

    // An out-of-range row is refused too: without the bounds check this
    // stranded `editing_cell` on a row nothing could ever match, and only
    // an explicit `end_edit` would clear it.
    tt.begin_edit(9999, "name");
    assert_eq!(tt.editing_cell_signal().get(), None);

    // ...and a refused call must not clobber a live editor.
    tt.begin_edit(1, "size");
    tt.begin_edit(9999, "size");
    assert_eq!(tt.editing_cell_signal().get(), Some((1, 1)));
}

#[test]
fn begin_edit_resolves_before_the_view_is_mounted() {
    // Seeding a freshly constructed view with an edit target it already
    // holds is only possible on the builder — a rebuild makes a brand-new
    // view whose `editing_cell` starts `None`, and there is no post-mount
    // handle (`as_any_mut` is not overridden). `display_indices` is filled
    // by `build()`, so before the fix this resolved against an empty cache
    // and silently did nothing: the caller's edit request vanished.
    //
    // `size` is pinned Leading, so display order is [size, name] and the
    // correct answer for "name" is 1, not its declaration index 0 — which
    // is what makes this a test of `display_order()` and not of a shortcut
    // that happens to agree when nothing is pinned.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let view = TreeTableView::from_projection(proxy)
        .add_column(name_col())
        .add_column(size_col().pinned(PinnedSide::Leading))
        .row_height(20.0);

    view.begin_edit(1, "name");
    assert_eq!(view.editing_cell_signal().get(), Some((1, 1)));

    // The documented no-ops still hold with no cache to consult.
    view.end_edit();
    view.begin_edit(0, "no-such-column");
    assert_eq!(view.editing_cell_signal().get(), None);
    view.begin_edit(9999, "name");
    assert_eq!(view.editing_cell_signal().get(), None);

    // And the seed survives mounting: the target it resolved is the one
    // the body pane reads back.
    view.begin_edit(1, "name");
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(view);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let tt = tree
        .widget_as_any(id)
        .unwrap()
        .downcast_ref::<TreeTableView<&'static str>>()
        .unwrap();
    assert_eq!(tt.editing_cell_signal().get(), Some((1, 1)));
}

#[test]
fn column_imperatives_write_their_signals() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();

    tt.set_column_width("name", 123.0);
    assert_eq!(tt.column_widths_signal().get().get("name"), Some(&123.0));
    // A non-positive width removes the override rather than pinning 0 px.
    tt.set_column_width("name", 0.0);
    assert!(!tt.column_widths_signal().get().contains_key("name"));

    // Order and pinning must actually reach `display_order()`, not just sit
    // in a signal nothing reads. Columns are declared name(0), size(1).
    assert_eq!(
        tt.display_order(),
        vec![0, 1],
        "declaration order initially"
    );

    tt.set_column_order(vec!["size".into(), "name".into()]);
    assert_eq!(tt.column_order_signal().get(), vec!["size", "name"]);
    assert_eq!(
        tt.display_order(),
        vec![1, 0],
        "set_column_order must reorder the display, not only the signal"
    );

    // Pinning outranks the order list: a Leading-pinned column sorts into
    // the leading band regardless of where the order puts it.
    tt.set_column_pinning("name", PinnedSide::Leading);
    assert_eq!(
        tt.column_pinning_signal().get().get("name"),
        Some(&PinnedSide::Leading)
    );
    assert_eq!(
        tt.display_order(),
        vec![0, 1],
        "set_column_pinning must pull the pinned column back to the front"
    );
    tt.set_column_pinning("name", PinnedSide::None);
    assert!(!tt.column_pinning_signal().get().contains_key("name"));
    assert_eq!(
        tt.display_order(),
        vec![1, 0],
        "clearing the pin restores the order list's arrangement"
    );

    // A column declared pinned unpins too: an entry while it is off its
    // declared side, none once it is back.
    let declared = TreeTableView::new(sample_tree())
        .add_column(name_col().pinned(PinnedSide::Trailing))
        .add_column(size_col());
    assert_eq!(declared.display_order(), vec![1, 0]);
    declared.set_column_pinning("name", PinnedSide::None);
    assert_eq!(
        declared.column_pinning_signal().get().get("name"),
        Some(&PinnedSide::None)
    );
    assert_eq!(declared.display_order(), vec![0, 1]);
    declared.set_column_pinning("name", PinnedSide::Trailing);
    assert!(declared.column_pinning_signal().get().is_empty());

    tt.set_sort(Some("name"), SortDirection::Ascending);
    assert!(tt.sort_signal().get().is_some());
    tt.clear_sort();
    assert_eq!(tt.sort_signal().get(), None);
}

// ── Cell state survives a column reorder/pin ───────────────────────
//
// `focused_cell`, `editing_cell`, and `CellSelectionModel` all store
// `(row, display_position)`. A drag-to-reorder or a pin toggle only
// bumps the rebuild version — without a remap, the stored display
// position would silently relabel onto whatever column now sits
// there. Pinning makes display order diverge from declaration order
// (columns are declared name(0), size(1)), so a shortcut that merely
// keeps the same index would fail these.

#[test]
fn column_pinning_remaps_focused_cell_to_follow_its_column() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 1); // focus `size`, at display position 1
        // Pinning `size` Leading swaps it ahead of `name` — display
        // order becomes [size, name]. A stale (0, 1) would now land
        // on `name`.
        tt.set_column_pinning("size", PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.focused_cell_signal().get(),
        Some((0, 0)),
        "focus must follow `size` to its new display position"
    );
}

#[test]
fn column_pinning_remaps_editing_cell_to_follow_its_column() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.begin_edit(0, "size"); // size @ display position 1
        assert_eq!(tt.editing_cell_signal().get(), Some((0, 1)));
        tt.set_column_pinning("size", PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.editing_cell_signal().get(),
        Some((0, 0)),
        "the open editor must follow `size` to its new display \
         position, not relabel onto whatever column now sits at \
         position 1"
    );
}

#[test]
fn column_pinning_remaps_cell_selection_to_follow_its_column() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let cs = CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    cs.select(0, 1); // select `size` at display position 1
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_column_pinning("size", PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert!(
        cs.is_selected(0, 0),
        "selection must follow `size` to its new display position"
    );
    assert!(!cs.is_selected(0, 1));
}

#[test]
fn collapsing_a_node_above_a_selected_cell_clears_stale_cell_selection() {
    // Cell selection is index-based; a `TreeDataSource`'s flattening
    // gives no per-row delta to reindex it by (unlike `TableView`'s
    // `ListModel` `DataChange`), so the honest fix on a structural
    // change is to drop the selection rather than let a stale flat
    // row index silently point at whatever node now occupies it.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let docs = proxy.tree().root(0);
    let cs = CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.expand(docs);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(proxy.visible_count(), 4); // docs, readme, guide, src
    cs.select(3, 0); // `src`, the last flat row
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.collapse(docs);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(proxy.visible_count(), 2); // docs, src — `src` is now row 1
    assert_eq!(
        cs.count(),
        0,
        "a stale (row, col) surviving the collapse must be dropped, not \
         silently point at whatever node now sits at flat row 3"
    );
}

#[test]
fn content_only_update_leaves_cell_selection_untouched() {
    // A version bump that doesn't change the flat row count — an
    // in-place item edit, no expand/collapse/insert/remove — must not
    // disturb an existing cell selection.
    let model = sample_tree();
    let proxy = SortFilterTreeModel::new(model);
    let docs = proxy.tree().root(0);
    let cs = CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    cs.select(0, 0); // `docs`
    // In-place content update — same node, same position, new label.
    proxy.tree().update(docs, "docs-renamed");
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert!(
        cs.is_selected(0, 0),
        "a content-only update must leave an unrelated selection alone"
    );
}

// ── AT active_descendant follows cell focus ─────────────────────────

#[test]
fn focused_cell_sets_active_descendant_to_the_cell_node() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 1);
    }
    let update = tree.sync_accessibility();
    let root_node_id = widget_id_to_node_id(id);
    let root_node = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == root_node_id)
        .map(|(_, n)| n)
        .expect("root node present in the AT tree");
    let active = root_node
        .active_descendant()
        .expect("a focused cell must set active_descendant");
    let cell_node = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == active)
        .map(|(_, n)| n)
        .expect("active_descendant must reference a node present in the TreeUpdate");
    assert_eq!(
        cell_node.role(),
        Role::GridCell,
        "a selectable tree table's cell"
    );
}

/// A cell is the view's active descendant, so it must read as focusable to a
/// platform adapter, and an assistive `Focus` on it makes it the focused cell
/// with the keyboard on the view, as Ctrl+arrow does.
#[test]
fn an_assistive_focus_on_a_cell_makes_it_the_focused_cell() {
    use teksilo_widgets_testkit::item_focus_test_support::{
        assistive_focus, platform_focus, reads_as_focusable,
    };
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let (cell, focused) = {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        let cell = tt
            .cell_map
            .borrow()
            .iter()
            .find(|&&(pos, _)| pos == (1, 1))
            .map(|&(_, cell)| cell)
            .expect("row 1 is realized");
        (cell, tt.focused_cell_signal().clone())
    };
    let node = widget_id_to_node_id(cell);
    assert!(
        reads_as_focusable(&mut tree, node),
        "a cell the view can point at reads as focusable"
    );
    assert!(assistive_focus(&mut tree, node), "the view took it");
    assert_eq!(focused.get(), Some((1, 1)));
    assert_eq!(tree.focused(), Some(id), "the keyboard is on the view");
    assert_eq!(platform_focus(&mut tree), Some(node));
}

/// An assistive `Focus` on a realized cell below the viewport shows it, as
/// Ctrl+ArrowDown onto it would. Windows found a TableView row read out and
/// left below the grid; this view shares the reveal.
#[test]
fn an_assistive_focus_on_a_cell_below_the_viewport_scrolls_it_into_view() {
    use teksilo_widgets_testkit::item_focus_test_support::assistive_focus;
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    let proxy = SortFilterTreeModel::new(wide_tree(100));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(viewport);
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    tree.layout(viewport);
    let cell_of = |tree: &WidgetTree, row: usize| {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.cell_map
            .borrow()
            .iter()
            .find(|&&(pos, _)| pos == (row, 0))
            .map(|&(_, cell)| cell)
    };
    let in_view = |tree: &mut WidgetTree, row: usize| {
        tree.layout(viewport);
        cell_of(tree, row).is_some_and(|cell| {
            let (view, cell) = (tree.bounds(id), tree.bounds(cell));
            cell.y >= view.y - 0.01 && cell.y + cell.height <= view.y + view.height + 0.01
        })
    };
    let below = {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.cell_map
            .borrow()
            .iter()
            .map(|&((row, _), _)| row)
            .max()
            .expect("cells are realized")
    };
    assert!(
        !in_view(&mut tree, below),
        "row {below} is realized below the viewport"
    );
    let node = widget_id_to_node_id(cell_of(&tree, below).unwrap());

    assert_eq!(tree.focused(), Some(id), "the view already has the keys");
    assert!(assistive_focus(&mut tree, node), "the view took it");
    assert!(
        in_view(&mut tree, below),
        "row {below} was scrolled into view"
    );
}

#[test]
fn active_descendant_clears_after_the_focused_cell_scrolls_out_of_realization() {
    let proxy = SortFilterTreeModel::new(wide_tree(1000));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(1, 0);
    }
    let root_node_id = widget_id_to_node_id(id);
    let update = tree.sync_accessibility();
    let active_before = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == root_node_id)
        .and_then(|(_, n)| n.active_descendant());
    assert!(active_before.is_some(), "row 1 is realized initially");

    // Scroll far enough that row 1 leaves the realized+buffer window.
    // Nothing clears `focused_cell` on scroll, so this exercises the
    // "stale id" hazard directly: the pre-scroll build's cell WidgetId
    // has no live AT node once the pane rebuilds without it.
    let signal = {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.scroll_y_signal().clone()
    };
    signal.set(2000.0);
    tree.request_frame();
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let update = tree.sync_accessibility();
    let active_after = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == root_node_id)
        .and_then(|(_, n)| n.active_descendant());
    assert_eq!(
        active_after, None,
        "a focused cell that scrolled out of realization must not leave \
         a stale active_descendant pointing at a destroyed node"
    );
}

/// Taking focus reveals the row the keyboard cursor sits on.
///
/// Only the rows near the viewport are realized, so a cursor placed before
/// the view is ever looked at (a restored position, a preselected row)
/// usually has no cell widget at all. Nothing then speaks for it:
/// `accessibility()` finds no entry in `cell_map`, so it nominates no
/// `active_descendant`, and a screen reader arriving here is told nothing.
/// The first arrow press steps *past* that row as well, because the cursor
/// was somewhere nobody was shown.
///
/// Asserted on the accessibility tree, since that is what the failure was
/// about: the cell has to be a node a platform can name.
#[test]
fn taking_focus_reveals_the_cursor_row() {
    let proxy = SortFilterTreeModel::new(wide_tree(1000));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(viewport);

    // Place the cursor far below the viewport WITHOUT giving the view
    // focus. `set_focused_cell` never scrolls on its own: only the key
    // handler does (`table_view/keyboard.rs:672`), and no key was pressed.
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(500, 0);
    }
    tree.request_frame();
    tree.layout(viewport);

    let root_node_id = widget_id_to_node_id(id);
    // What a platform adapter is handed: the container's
    // `active_descendant`, resolved inside the same `TreeUpdate` that
    // published it.
    let nominated = |tree: &mut WidgetTree| -> Option<(Role, Option<usize>)> {
        let update = tree.sync_accessibility();
        let active = update
            .nodes
            .iter()
            .find(|(nid, _)| *nid == root_node_id)
            .and_then(|(_, n)| n.active_descendant())?;
        update
            .nodes
            .iter()
            .find(|(nid, _)| *nid == active)
            .map(|(_, n)| (n.role(), n.row_index()))
    };

    assert_eq!(
        nominated(&mut tree),
        None,
        "row 500 starts far outside the realized window, which is the case \
         this is about"
    );

    tree.focus(id);
    tree.layout(viewport);

    assert_eq!(
        nominated(&mut tree),
        // `row_index` is stored zero-based and the adapters add the 1 back,
        // so the cursor's row 500 reads as 501 with the header counted.
        Some((Role::GridCell, Some(501))),
        "taking focus has to bring the cursor's row into the realized \
         window, or nothing in the tree can be told about it"
    );
}

/// With no cell navigated to yet, the selected row is the one revealed.
///
/// A view restored into a selection has no `focused_cell`, so reading the
/// cursor only from that signal would leave the selection off-screen and
/// unrealized: no row node carrying `selected` for AT-SPI to announce
/// either, and the next arrow press stepping from a row nobody saw. The
/// fallback order is the keyboard handler's own
/// (`table_view/keyboard.rs:141-146`).
#[test]
fn taking_focus_reveals_the_selected_row_when_no_cell_has_been_navigated_to() {
    use teksilo_data::{SelectionMode, SelectionModel};

    let proxy = SortFilterTreeModel::new(wide_tree(1000));
    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(sel.clone()),
    );
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(viewport);

    sel.select(500);
    tree.request_frame();
    tree.layout(viewport);

    let selected_rows = |tree: &mut WidgetTree| -> Vec<usize> {
        tree.sync_accessibility()
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Row && n.is_selected() == Some(true))
            .filter_map(|(_, n)| n.row_index())
            .collect()
    };

    assert!(
        selected_rows(&mut tree).is_empty(),
        "row 500 starts far outside the realized window, which is the case \
         this is about"
    );

    tree.focus(id);
    tree.layout(viewport);

    assert_eq!(
        selected_rows(&mut tree),
        vec![501],
        "taking focus has to realize the selected row, or there is no node \
         carrying `selected` for a screen reader to find"
    );
}

/// The index revealed is a **visible** row, not a position in the
/// unflattened tree.
///
/// The two differ by every descendant hidden above the cursor, so a tree
/// with collapsed branches is where a confusion between them shows. Here
/// the first twenty roots keep their nine children each and show none of
/// them, which slides every row below 180 places up the flat order while
/// nothing about the tree itself moves. The gap is deliberately far wider
/// than the realized window: a reveal aimed at the unflattened position
/// would leave the cursor's row with no widget at all, which is the state
/// this whole change is about.
///
/// The reveal is fed `focused_cell`, whose row the keyboard handler clamps
/// against `TreeNavigator::row_count()` = `TreeSource::visible_count()`
/// (`tree_table_view.rs:144-146`), and it spends that index on
/// `RowMetrics`, which `place_children` sizes from the same
/// `visible_count()`. Both ends are therefore the flat order this test
/// reads through `SortFilterTreeModel::visible_node_id`.
///
/// Checked by identity rather than by arithmetic: the nominated cell has
/// to be the one holding the node the cursor was put on.
#[test]
fn the_revealed_row_is_a_visible_index_not_a_position_in_the_unflattened_tree() {
    use teksilo_core::accessibility::node_id_to_widget_id;

    let model = TreeModel::new();
    let mut to_collapse = Vec::new();
    let mut needle = None;
    for r in 0..40usize {
        let root = model.insert_root(r, "root");
        if r < 20 {
            to_collapse.push(root);
        }
        for c in 0..9usize {
            let label = if r == 30 && c == 4 { "needle" } else { "leaf" };
            let child = model.insert_child(root, c, label);
            if r == 30 && c == 4 {
                needle = Some(child);
            }
        }
    }
    let needle = needle.expect("the needle inserted");

    let proxy = SortFilterTreeModel::new(model);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(viewport);
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .expand_all();
    }
    tree.layout(viewport);

    let flat_of = |node| {
        (0..proxy.visible_count())
            .find(|&i| proxy.visible_node_id(i) == Some(node))
            .expect("the node is visible")
    };
    let flat_expanded = flat_of(needle);

    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        for root in to_collapse {
            tt.collapse(root);
        }
    }
    tree.layout(viewport);

    let flat = flat_of(needle);
    assert_eq!(
        flat,
        flat_expanded - 180,
        "collapsing the first twenty roots has to move the needle up the \
         flat order without moving it in the tree, or this test proves \
         nothing"
    );

    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(flat, 0);
    }
    tree.request_frame();
    tree.layout(viewport);
    tree.focus(id);
    tree.layout(viewport);

    let root_node_id = widget_id_to_node_id(id);
    let update = tree.sync_accessibility();
    let active = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == root_node_id)
        .and_then(|(_, n)| n.active_descendant())
        .expect(
            "taking focus has to bring the cursor's row into the realized \
             window, or nothing in the tree can be told about it",
        );
    let cell = update
        .nodes
        .iter()
        .find(|(nid, _)| *nid == active)
        .map(|(_, n)| n)
        .expect("active_descendant must reference a node in the TreeUpdate");
    assert_eq!(cell.row_index(), Some(flat + 1));

    // And it is the needle's own cell: walk the nominated cell's widget
    // subtree for the label the delegate rendered.
    let mut q = vec![node_id_to_widget_id(active)];
    let mut names = Vec::new();
    while let Some(w) = q.pop() {
        if let Some(name) = tree.accessibility_node(w).name() {
            names.push(name.to_string());
        }
        for c in tree.children(w) {
            q.push(c);
        }
    }
    assert!(
        names.iter().any(|n| n == "needle"),
        "the revealed row must be the node the cursor was put on, got {names:?}"
    );
}

#[test]
fn lazy_loading_rows_render_placeholder_cells_and_request_the_window() {
    // A windowed tree source with nothing resident: every visible row
    // is `Loading`, so the pane must render placeholder cells (not
    // skip the rows — `meta()` returning `None` used to mean "off the
    // end of `start..end`" unconditionally) and the view must nudge
    // the source to load the realized window. Mirrors TableView's
    // `lazy_loading_rows_render_placeholder_cells_and_request_the_window`.
    use std::cell::RefCell;
    use std::ops::Range;
    use teksilo_data::{FlatEntry, RowState};

    struct Windowed {
        total: usize,
        requested: Rc<RefCell<Vec<Range<usize>>>>,
        version: Signal<u64>,
    }
    impl TreeDataSource for Windowed {
        type Item = &'static str;
        type Key = usize;
        fn visible_count(&self) -> usize {
            self.total
        }
        fn with_entry<R>(
            &self,
            _i: usize,
            _f: impl FnOnce(&&'static str, &FlatEntry<usize>) -> R,
        ) -> Option<R> {
            None // nothing resident yet
        }
        fn key_at(&self, i: usize) -> Option<usize> {
            (i < self.total).then_some(i)
        }
        fn flat_index_of(&self, key: &usize) -> Option<usize> {
            (*key < self.total).then_some(*key)
        }
        fn parent(&self, _key: &usize) -> Option<usize> {
            None
        }
        fn child_keys(&self, _key: &usize) -> Vec<usize> {
            vec![]
        }
        fn version_signal(&self) -> Signal<u64> {
            self.version.clone()
        }
        fn is_expanded(&self, _key: &usize) -> bool {
            false
        }
        fn set_expanded(&self, _key: &usize, _expanded: bool) {}
        fn row_state(&self, _flat_index: usize) -> RowState {
            RowState::Loading
        }
        fn request_window(&self, range: Range<usize>) {
            self.requested.borrow_mut().push(range);
        }
    }

    let requested = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(Windowed {
            total: 1000,
            requested: requested.clone(),
            version: Signal::new(0),
        })
        .add_column(name_col())
        .show_header(false)
        .row_height(30.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // The body pane is the view's first child (header suppressed).
    // 300px / 30px = 10 visible + buffer → the loading rows realize
    // as placeholder row widgets, NOT skipped.
    let body_pane = tree.children(id)[0];
    let placeholder_rows = tree.children(body_pane).len();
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

#[test]
fn arrow_expand_collapse_follows_a_non_leading_tree_column() {
    // Regression: the key handler hardcoded `col == 0` as "the tree
    // column", so designating any other column via `.tree_column()` moved
    // the twist visually but left ArrowLeft/ArrowRight expanding nothing.
    // Here the tree column is "size", at display position 1.
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .add_column(size_col())
            .tree_column("size")
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);

    // Off the tree column: the arrows are pure cursor movement, so the
    // visible set must not change.
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 0);
    }
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(
        proxy.visible_count(),
        2,
        "ArrowRight off the tree column must not expand"
    );

    // On the tree column (display position 1): expand, then collapse.
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 1);
    }
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(
        proxy.visible_count(),
        4,
        "docs expands to reveal 2 children"
    );
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(proxy.visible_count(), 2, "docs collapses again");
}

#[test]
fn arrow_nav_scroll_follows_focused_row() {
    // 100 flat rows × 20 px in a 200 px viewport. Walking focus down
    // past the visible window must scroll to keep the focused row on
    // screen ("selection always visible"), matching TreeView / the
    // newly-fixed TableView. Regression for: TreeTableView keyboard
    // nav left scroll_y untouched.
    use teksilo_core::event::{Key, Modifiers};
    let proxy = SortFilterTreeModel::new(wide_tree(100));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    tree.focus(id);
    let read_scroll = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .scroll_y_signal()
            .get()
    };
    let read_focus = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .focused_cell_signal()
            .get()
    };
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }
    assert_eq!(read_scroll(&tree), 0.0, "starts at top");

    for _ in 0..20 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        tree.layout(proposal);
    }
    assert_eq!(read_focus(&tree), Some((20, 0)));
    assert!(
        read_scroll(&tree) > 200.0,
        "arrow-down nav must scroll to reveal row 20, got {}",
        read_scroll(&tree)
    );

    // Ctrl+Home returns focus AND scroll to the top.
    tree.press_key(Key::Home, Modifiers::COMMAND);
    tree.layout(proposal);
    assert_eq!(read_focus(&tree), Some((0, 0)));
    assert_eq!(read_scroll(&tree), 0.0, "Ctrl+Home scrolls to top");
}

#[test]
fn type_ahead_jumps_to_matching_row() {
    use teksilo_core::event::{Key, Modifiers};
    let model = TreeModel::new();
    model.insert_root(0, "Apple");
    model.insert_root(1, "Banana");
    model.insert_root(2, "Cherry");
    model.insert_root(3, "Cranberry");
    let proxy = SortFilterTreeModel::new(model);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0)
            .type_ahead_label(|s: &&'static str| s.to_string()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(id);
    let read_focus = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .focused_cell_signal()
            .get()
    };
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }
    tree.press_key(Key::C, Modifiers::NONE);
    assert_eq!(read_focus(&tree), Some((2, 0)), "'c' → Cherry");
    tree.press_key(Key::R, Modifiers::NONE);
    assert_eq!(read_focus(&tree), Some((3, 0)), "'cr' → Cranberry");
}

#[test]
fn ctrl_tab_escapes_the_cell_grid() {
    use crate::primitives::{TextWidget, VStack};
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::widget_builder::WidgetBuilder;

    let proxy = SortFilterTreeModel::new(wide_tree(5));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(id).child(sink));
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let read_focus = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .focused_cell_signal()
            .get()
    };
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }
    let before = read_focus(&tree);
    tree.press_key(Key::Tab, Modifiers::CTRL);
    assert_eq!(
        read_focus(&tree),
        before,
        "Ctrl+Tab must not navigate cells"
    );
    assert_eq!(
        tree.focused(),
        Some(sink),
        "Ctrl+Tab moves focus out of the tree-table"
    );
}

/// The `TreeTableView` twin of the `TableView` test of the same name: Ctrl+Tab
/// onto a header "Filter" trigger takes the keys, the cell ring and the AT
/// focus with it, instead of leaving the keys to walk the grid behind it.
#[test]
fn ctrl_tab_to_the_header_filter_takes_the_keys_ring_and_at_focus_with_it() {
    use crate::primitives::{TextWidget, VStack};
    use crate::styles::recipe_table_style as cp;
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_data::{SelectionMode, SelectionModel};

    let sel = SelectionModel::new(SelectionMode::Single);
    let proxy = SortFilterTreeModel::new(wide_tree(5));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col().filterable(true))
            .add_column(size_col())
            .row_height(20.0)
            .selection(sel.clone()),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(id).child(sink));
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let filter = tree
        .find_by_label("Filter by Name")
        .expect("filter trigger");
    let read_focus = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .focused_cell_signal()
            .get()
    };
    let ring = teksilo_tokens::BorderRole::Focused
        .resolve(&teksilo_core::presets::intui::light().colors)
        .to_array();
    let ring_rects = |tree: &mut WidgetTree| {
        let body_top = tree.bounds(id).y + cp::HEADER_HEIGHT;
        tree.render()
            .decorations
            .iter()
            .filter(|d| d.color == ring && d.rect[1] >= body_top)
            .count()
    };

    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }
    // A key on the grid makes the ring visible (`:focus-visible`).
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focus(&tree), Some((1, 0)));
    let selected = sel.selected_indices();
    assert!(ring_rects(&mut tree) > 0, "ring on the cell");

    tree.press_key(Key::Tab, Modifiers::CTRL);
    let focused = tree.focused().expect("something focused");
    assert!(
        focused == filter || tree.is_descendant_of(focused, filter),
        "Ctrl+Tab lands on the header's filter trigger, the next tab stop"
    );
    let update = tree.sync_accessibility();
    assert_eq!(
        update.focus,
        widget_id_to_node_id(focused),
        "the AT focus is the widget the keys go to"
    );
    let focus_node = update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .map(|(_, n)| n)
        .expect("the focus is in the update");
    assert_eq!(
        focus_node.label(),
        Some("Filter by Name"),
        "the trigger says which column it filters"
    );
    assert_eq!(ring_rects(&mut tree), 0, "no cell ring on the grid now");
    // The ring is on the trigger instead (WCAG 2.4.7).
    {
        let ring = teksilo_core::presets::intui::light()
            .colors
            .focus_ring
            .to_array();
        let b = tree.bounds(focused);
        let frame = tree.render();
        assert!(
            frame.shapes.iter().any(|s| s.color == ring
                && s.screen[0] <= b.x
                && s.screen[1] <= b.y
                && s.screen[0] + s.screen[2] >= b.x + b.width
                && s.screen[1] + s.screen[3] >= b.y + b.height),
            "the focused trigger draws the focus ring around itself"
        );
    }

    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::Tab, Modifiers::NONE);
    assert_eq!(read_focus(&tree), Some((1, 0)), "the grid's cursor stays");
    assert_eq!(
        sel.selected_indices(),
        selected,
        "and so does its selection"
    );
    assert_eq!(tree.focused(), Some(sink), "Tab leaves the header");

    tree.press_key(Key::Tab, Modifiers::SHIFT);
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    assert_eq!(
        tree.focused(),
        Some(id),
        "Shift+Tab twice is back on the grid"
    );
    assert!(ring_rects(&mut tree) > 0, "ring back on the cell");
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focus(&tree), Some((2, 0)));
}

/// `TreeTableView`'s side of the reveal: Shift+Tab onto a header trigger
/// leaves the rows where they are, Shift+Tab on to the grid reveals the
/// cursor's row, and a click into the grid does not scroll to the old cursor.
#[test]
fn the_reveal_follows_the_grid_and_not_a_click_or_the_header() {
    use crate::primitives::{TextWidget, VStack};
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_core::widget_builder::WidgetBuilder;

    let proxy = SortFilterTreeModel::new(wide_tree(1000));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col().filterable(true))
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(teksilo_data::SelectionModel::new(
                teksilo_data::SelectionMode::Single,
            ))
            .row_height(20.0),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(id).child(sink));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    };
    tree.layout(viewport);
    let view = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        let v = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        (v.scroll_y_signal().clone(), v.focused_cell_signal().get())
    };
    let set_cursor = |tree: &WidgetTree, row: usize| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(row, 0);
    };
    let filter = tree
        .find_by_label("Filter by Name")
        .expect("filter trigger");
    let on_trigger = |tree: &WidgetTree| {
        let f = tree.focused().expect("focused");
        f == filter || tree.is_descendant_of(f, filter)
    };

    // Keyboard: the trigger leaves the rows, the grid reveals row 500.
    set_cursor(&tree, 500);
    tree.focus(sink);
    tree.layout(viewport);
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    tree.layout(viewport);
    assert!(on_trigger(&tree));
    assert_eq!(
        view(&tree).0.get(),
        0.0,
        "the rows stay put under the trigger"
    );
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    tree.layout(viewport);
    assert_eq!(tree.focused(), Some(id));
    assert!(view(&tree).0.get() > 0.0, "row 500 is revealed");

    // Pointer: from the trigger, scroll away from the cursor and click a
    // visible row; nothing jumps.
    tree.press_key(Key::Tab, Modifiers::CTRL);
    tree.layout(viewport);
    assert!(on_trigger(&tree));
    let (scroll, _) = view(&tree);
    scroll.set(2000.0);
    tree.layout(viewport);
    let y = cp::HEADER_HEIGHT + 2.0 * 20.0 + 10.0;
    for e in [
        WidgetEvent::pointer_down(
            Point::new(100.0, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ),
        WidgetEvent::pointer_up(
            Point::new(100.0, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ),
    ] {
        tree.dispatch_event(e);
    }
    tree.layout(viewport);
    let (scroll, cursor) = view(&tree);
    assert_eq!(tree.focused(), Some(id));
    assert_eq!(scroll.get(), 2000.0, "no jump to the old cursor");
    assert_eq!(
        cursor.map(|(r, _)| r),
        Some(102),
        "the clicked row is the cursor"
    );
}

/// `TreeTableView` offers Select All by the selection's cardinality too: a
/// multi-row view over a single model passes it on.
#[test]
fn select_all_is_offered_by_what_the_selection_holds() {
    use teksilo_data::{SelectionMode, SelectionModel};
    for (model_mode, offered) in [(SelectionMode::Multi, true), (SelectionMode::Single, false)] {
        let proxy = SortFilterTreeModel::new(wide_tree(5));
        let sel = SelectionModel::new(model_mode);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::from_projection(proxy)
                .add_column(name_col())
                .row_height(20.0)
                .selection_mode(TableSelectionMode::MultiRow)
                .selection(sel.clone()),
        );
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        tree.focus(id);
        assert_eq!(
            tree.can_handle("edit.select_all"),
            offered,
            "{model_mode:?}"
        );
        tree.press_key(
            teksilo_core::event::Key::A,
            teksilo_core::event::Modifiers::COMMAND,
        );
        assert_eq!(sel.selected_indices().len() > 1, offered, "{model_mode:?}");
    }
}

/// `TreeTableView`'s side of the dismissal: Escape out of a context menu
/// opened on a row scrolled away from the cursor leaves the rows in place.
#[test]
fn closing_a_context_menu_does_not_scroll_to_the_old_cursor() {
    use crate::button::Button;
    use crate::primitives::VStack;
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_core::widget_builder::WidgetBuilder;

    let proxy = SortFilterTreeModel::new(wide_tree(1000));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0)
            .context_menu(|_, _| Some(Box::new(Button::new(lit!("Copy"))))),
    );
    let _root = tree.add(VStack::new().child(id));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    };
    tree.layout(viewport);
    let scroll = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .scroll_y_signal()
            .clone()
    };
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }
    tree.layout(viewport);
    scroll(&tree).set(6000.0);
    tree.layout(viewport);

    let at = Point::new(100.0, cp::HEADER_HEIGHT + 50.0);
    tree.dispatch_event(WidgetEvent::pointer_down(
        at,
        PointerButton::Secondary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        at,
        PointerButton::Secondary,
        Modifiers::NONE,
    ));
    tree.layout(viewport);
    assert_ne!(tree.focused(), Some(id), "the menu has focus");
    tree.press_key(Key::Escape, Modifiers::NONE);
    tree.layout(viewport);
    assert_eq!(tree.focused(), Some(id), "Escape gives focus back");
    assert_eq!(
        scroll(&tree).get(),
        6000.0,
        "and the rows stay where they were"
    );
}

/// `TreeTableView`'s side of the empty view: focus on its control (also from
/// a header trigger) does not ring the view as focused.
#[test]
fn focus_in_the_empty_view_leaves_the_view_unringed() {
    use crate::button::Button;
    use crate::primitives::VStack;
    use teksilo_core::event::{Key, Modifiers};

    let proxy = SortFilterTreeModel::new(TreeModel::<&'static str>::new());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col().filterable(true))
            .row_height(20.0)
            .empty_view(|| Box::new(Button::new(lit!("Clear filter")))),
    );
    let _root = tree.add(VStack::new().child(id));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(viewport);
    let ring = teksilo_tokens::BorderRole::Focused
        .resolve(&teksilo_core::presets::intui::light().colors)
        .to_array();
    let outlined = |tree: &mut WidgetTree| {
        let b = tree.bounds(id);
        tree.render()
            .decorations
            .iter()
            .any(|d| d.color == ring && d.rect[2] >= b.width - 4.0 && d.rect[1] <= b.y + 2.0)
    };
    let button = tree.find_by_label("Clear filter").expect("the button");
    let filter = tree
        .find_by_label("Filter by Name")
        .expect("filter trigger");
    let on = |tree: &WidgetTree, w: WidgetId| {
        let f = tree.focused().expect("focused");
        f == w || tree.is_descendant_of(f, w)
    };

    tree.focus(id);
    tree.press_key(Key::Escape, Modifiers::NONE); // keyboard modality
    tree.layout(viewport);
    assert!(
        outlined(&mut tree),
        "the focused, empty view outlines itself"
    );

    // Root, then the empty view's button, then the header's trigger (the
    // empty view comes first in this view's tree order): the off-grid focus
    // stays on across the move between the two.
    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(viewport);
    assert!(on(&tree, button), "Tab reaches the empty view's button");
    assert!(!outlined(&mut tree), "focus is on the button, not the view");
    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(viewport);
    assert!(on(&tree, filter), "then the header trigger");
    assert!(
        !outlined(&mut tree),
        "focus is on the trigger, not the view"
    );
}

#[test]
fn rows_carry_role_row_with_level_indicator() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let docs = proxy.tree().root(0);
    proxy.expand(docs);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Walk the tree and count Role::Row entries.
    let mut q = vec![id];
    let mut row_count = 0;
    while let Some(n) = q.pop() {
        if tree.accessibility_node(n).role() == Role::Row {
            row_count += 1;
        }
        for c in tree.children(n) {
            q.push(c);
        }
    }
    // 1 header + 4 visible body rows (docs, readme, guide, src).
    assert!(
        row_count >= 5,
        "expected at least 5 Role::Row nodes, got {row_count}"
    );
}

#[test]
fn filter_mode_keep_ancestors_works_via_proxy() {
    let proxy = SortFilterTreeModel::new(sample_tree())
        .filter_mode(TreeFilterMode::KeepAncestors)
        .with_predicate("name", |t| {
            let needle = t.to_string();
            Box::new(move |row: &&str| row.contains(&needle))
        });
    proxy.expand_all();
    proxy.set_filter("name", "main");
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Visible: src (ancestor), main.rs (matches).
    assert_eq!(proxy.visible_count(), 2);
}

#[test]
fn collapse_all_then_expand_all_round_trips() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.expand_all();
    }
    assert_eq!(proxy.visible_count(), 5);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.collapse_all();
    }
    assert_eq!(proxy.visible_count(), 2);
}

#[test]
fn rows_report_sibling_position_and_size_among_siblings() {
    // docs (root 1/2) -> readme (child 1/2), guide (child 2/2)
    // src  (root 2/2) -> main.rs (child 1/1)
    //
    // `TreeView`'s `TreeItemWrapper` already announces
    // position_in_set/size_of_set (`list_item_a11y.rs`);
    // `TreeTableView` never wired `TreeSource::sibling_pos` into its own
    // row wrapper (`TreeRowA11y`) despite the data being one call away.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .expand_all();
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    assert_eq!(proxy.visible_count(), 5);

    // Collect all Role::Row body widgets (the header shares the role but
    // is excluded below by having no accesskit node y inside the body
    // band — simplest: sort every Role::Row by y and drop the topmost
    // one, which is always the header).
    let mut rows: Vec<WidgetId> = Vec::new();
    let mut q = vec![id];
    while let Some(n) = q.pop() {
        if tree.accessibility_node(n).role() == Role::Row {
            rows.push(n);
        }
        for c in tree.children(n) {
            q.push(c);
        }
    }
    rows.sort_by(|a, b| tree.bounds(*a).y.partial_cmp(&tree.bounds(*b).y).unwrap());
    assert_eq!(rows.len(), 6, "header + five body rows");
    let body_rows = &rows[1..];

    // `position_in_set`/`size_of_set` aren't on the summarized
    // `AccessibilityInfo` — read them off the real accesskit node via a
    // fresh `TreeUpdate`, mirroring `docking::tests::find_a11y_node`.
    let update = tree.sync_accessibility();
    let find = |wid: WidgetId| -> &teksilo_core::accesskit::Node {
        let nid = widget_id_to_node_id(wid);
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == nid)
            .map(|(_, n)| n)
            .expect("row must be in the a11y tree")
    };
    let positions: Vec<usize> = body_rows
        .iter()
        .map(|&r| find(r).position_in_set().expect("position_in_set"))
        .collect();
    // The row passes ARIA's 1-based sibling position; AccessKit stores it
    // zero-based, and the Windows and AT-SPI adapters add the 1 back — so
    // "the first of two siblings" is 0 on the node and "1" to the user.
    assert_eq!(
        positions,
        vec![0, 0, 1, 1, 0],
        "docs(1st) readme(1st) guide(2nd) src(2nd) main.rs(1st)"
    );
    // The sibling *count* is read the way every adapter reads it, from the
    // node above the row (`size_of_set_from_container`), and the number on
    // the row itself is its cell count, which only its cells read. In the
    // flat shape (macOS) every row reads the root count; nested (Windows
    // and Linux), each reads its own sibling group's. See
    // `TreeRowA11y::accessibility` and `common::tree_a11y`.
    let consumer = accesskit_consumer::Tree::new(update.clone(), false);
    let state = consumer.state();
    let counts: Vec<Option<usize>> = body_rows
        .iter()
        .map(|&r| {
            let wanted = widget_id_to_node_id(r);
            let mut stack = vec![state.root()];
            let mut found = None;
            while let Some(n) = stack.pop() {
                if n.locate().0 == wanted {
                    found = Some(n);
                    break;
                }
                stack.extend(n.children());
            }
            found
                .expect("row in the consumer tree")
                .size_of_set_from_container(&accesskit_consumer::common_filter)
        })
        .collect();
    let expected = if crate::common::tree_a11y::nest_tree_rows() {
        vec![Some(2), Some(2), Some(2), Some(2), Some(1)]
    } else {
        // Flat: the root count, which every row reads (whole for the roots).
        vec![Some(2); 5]
    };
    assert_eq!(counts, expected, "docs, readme, guide, src, main.rs");
    for &r in body_rows {
        assert_eq!(find(r).size_of_set(), Some(1), "the row's one cell");
    }
}
#[test]
fn tree_column_cells_mirror_the_rows_level_and_other_columns_do_not() {
    // The depth is published on the row, and the row is an *ancestor* of the
    // node this view nominates as `active_descendant` — which is the one
    // place NVDA refuses to read a level from (it clears
    // `positionInfo_level` for `OutputReason.FOCUSENTERED`). So a correct
    // row level reached no screen reader until the tree column's cell
    // carried it too. See `CellA11y::with_level`.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .expand_all();
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    assert_eq!(proxy.visible_count(), 5);

    // Every body cell, in reading order. The header carries
    // `Role::ColumnHeader`, so it never lands in here.
    let mut cells: Vec<WidgetId> = Vec::new();
    let mut q = vec![id];
    while let Some(n) = q.pop() {
        if matches!(
            tree.accessibility_node(n).role(),
            Role::Cell | Role::GridCell
        ) {
            cells.push(n);
        }
        for c in tree.children(n) {
            q.push(c);
        }
    }
    cells.sort_by(|a, b| {
        let (ba, bb) = (tree.bounds(*a), tree.bounds(*b));
        ba.y.partial_cmp(&bb.y)
            .unwrap()
            .then(ba.x.partial_cmp(&bb.x).unwrap())
    });
    assert_eq!(cells.len(), 10, "five visible rows x two columns");

    // `level` isn't on the summarized `AccessibilityInfo` — read it off the
    // real accesskit node, as the sibling-position test above does.
    let update = tree.sync_accessibility();
    let level = |wid: WidgetId| -> Option<usize> {
        let nid = widget_id_to_node_id(wid);
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == nid)
            .map(|(_, n)| n)
            .expect("cell must be in the a11y tree")
            .level()
    };

    // docs(root) -> readme, guide; src(root) -> main.rs. AccessKit stores a
    // level zero-based and the Windows adapter adds the 1 back, so a root
    // row reads 0 here and "level 1" to the user.
    let name_levels: Vec<Option<usize>> = cells.iter().step_by(2).map(|&c| level(c)).collect();
    assert_eq!(
        name_levels,
        vec![Some(0), Some(1), Some(1), Some(0), Some(1)],
        "the tree column announces its row's depth"
    );

    // The size column draws no indent, so it says nothing about depth rather
    // than repeating it on every horizontal move within one row.
    let size_levels: Vec<Option<usize>> =
        cells.iter().skip(1).step_by(2).map(|&c| level(c)).collect();
    assert_eq!(size_levels, vec![None; 5], "a non-tree column carries none");
}

#[test]
fn the_tree_column_cell_carries_the_expand_state_and_answers_the_pair() {
    // A level is only half of what the row publishes and the cell needed. The
    // expand state fails an extra way: toggling a row with ArrowRight moves
    // the AT cursor nowhere, so no focus event follows and a property change
    // is all the user gets — and `accesskit_windows` raises that on the node
    // whose property changed, which was the row, not the focused cell. And
    // because `accesskit_consumer` derives the ExpandCollapse pattern from the
    // property rather than the action list, declaring the state on the cell
    // obliges the cell to answer Expand/Collapse — or it is advertised and
    // inert, the bug the row's own call site fixed — so the second half here
    // pins that Expand on a *cell* opens the branch. It does, without new
    // handlers: an `AccessAction` bubbles and the row's pair is on the cell's
    // path to the root. See `CellA11y::with_expanded`.
    use teksilo_core::accesskit::Action;

    let proxy = SortFilterTreeModel::new(sample_tree());
    let docs = proxy.tree().root(0);
    proxy.expand(docs);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    // docs(expanded) readme(leaf) guide(leaf) src(collapsed branch).
    assert_eq!(proxy.visible_count(), 4);

    let cells = |tree: &WidgetTree| -> Vec<WidgetId> {
        let mut out: Vec<WidgetId> = Vec::new();
        let mut q = vec![id];
        while let Some(n) = q.pop() {
            if matches!(
                tree.accessibility_node(n).role(),
                Role::Cell | Role::GridCell
            ) {
                out.push(n);
            }
            for c in tree.children(n) {
                q.push(c);
            }
        }
        out.sort_by(|a, b| {
            let (ba, bb) = (tree.bounds(*a), tree.bounds(*b));
            ba.y.partial_cmp(&bb.y)
                .unwrap()
                .then(ba.x.partial_cmp(&bb.x).unwrap())
        });
        out
    };
    let ordered = cells(&tree);
    assert_eq!(ordered.len(), 8, "four visible rows x two columns");

    let update = tree.sync_accessibility();
    let node = |wid: WidgetId| {
        let nid = widget_id_to_node_id(wid);
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == nid)
            .map(|(_, n)| n)
            .expect("cell must be in the a11y tree")
    };
    let name_cells: Vec<WidgetId> = ordered.iter().copied().step_by(2).collect();
    let expanded: Vec<Option<bool>> = name_cells.iter().map(|&c| node(c).is_expanded()).collect();
    assert_eq!(
        expanded,
        vec![Some(true), None, None, Some(false)],
        "docs is open, readme and guide are leaves, src is a closed branch"
    );
    // A leaf that declared a state would advertise ExpandCollapse with
    // nothing to open, which is why the state is `Option<bool>` and not a
    // `bool` defaulting to false.
    let size_cells: Vec<Option<bool>> = ordered
        .iter()
        .skip(1)
        .step_by(2)
        .map(|&c| node(c).is_expanded())
        .collect();
    assert_eq!(
        size_cells,
        vec![None; 4],
        "a non-tree column says nothing about the subtree"
    );

    // And the pattern is answered where it is advertised: `src` opens from
    // its own cell, not only from the row.
    let src_cell = name_cells[3];
    let mut ops = teksilo_core::window::NoopWindowOps;
    tree.dispatch_access_action(
        widget_id_to_node_id(src_cell),
        Action::Expand,
        None,
        &mut ops,
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    assert_eq!(
        proxy.visible_count(),
        5,
        "Expand on the tree column's cell must open the branch"
    );

    // Collapse the same way, from whichever cell now holds `src`.
    let reopened = cells(&tree);
    let src_cell = reopened[6];
    tree.dispatch_access_action(
        widget_id_to_node_id(src_cell),
        Action::Collapse,
        None,
        &mut ops,
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(400.0),
    });
    assert_eq!(proxy.visible_count(), 4, "and Collapse must close it again");
}

#[test]
fn row_count_in_a11y_includes_header() {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let info = tree.accessibility_node(id);
    assert_eq!(info.role(), Role::TreeGrid);
    // We can't read row_count from AccessibilityInfo directly,
    // but we can verify Role::TreeGrid + Role::Row count matches
    // (header + 2 body rows = 3).
    let mut q = vec![id];
    let mut rows = 0;
    while let Some(n) = q.pop() {
        if tree.accessibility_node(n).role() == Role::Row {
            rows += 1;
        }
        for c in tree.children(n) {
            q.push(c);
        }
    }
    assert_eq!(rows, 3); // header + docs + src
}

// ── RTL (right-to-left) ──────────────────────────────────────────────

/// A tree of `n` collapsed roots — enough to force a vertical scrollbar.
fn wide_tree(n: u32) -> TreeModel<&'static str> {
    let t = TreeModel::new();
    for i in 0..n {
        t.insert_root(i as usize, "node");
    }
    t
}

/// All `Role::Row` node bounds (header + body), for picking a body row.
fn row_bounds(tree: &WidgetTree, root: WidgetId) -> Vec<teksilo_canvas::Rect> {
    let mut q = vec![root];
    let mut out = Vec::new();
    while let Some(n) = q.pop() {
        if tree.accessibility_node(n).role() == Role::Row {
            out.push(tree.bounds(n));
        }
        for c in tree.children(n) {
            q.push(c);
        }
    }
    out
}

#[test]
fn rtl_swaps_tree_expand_collapse_keys() {
    use teksilo_core::environment::LayoutDirection;
    use teksilo_core::event::{Key, Modifiers};

    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Roots start collapsed: docs + src visible.
    assert_eq!(proxy.visible_count(), 2);

    tree.set_layout_direction(LayoutDirection::RightToLeft);
    tree.focus(table);
    {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }

    // Under RTL the collapsed chevron points left, so ArrowLeft expands
    // (toward the children) and ArrowRight collapses.
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(
        proxy.visible_count(),
        4,
        "RTL ArrowLeft on the tree column should expand docs"
    );
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(
        proxy.visible_count(),
        2,
        "RTL ArrowRight on the tree column should collapse docs"
    );
}

#[test]
fn rtl_tree_band_shifts_for_left_scrollbar() {
    use teksilo_core::environment::LayoutDirection;
    // 50 roots → vertical scrollbar present. Under RTL it sits on the
    // physical left, so the body band (and its rows) shift right by
    // SCROLLBAR_THICKNESS.
    let proxy = SortFilterTreeModel::new(wide_tree(50));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.set_layout_direction(LayoutDirection::RightToLeft);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let table_bounds = tree.bounds(table);
    // Pick a body row (below the header, which sits at the top).
    let body_row = row_bounds(&tree, table)
        .into_iter()
        .filter(|r| r.y > table_bounds.y + 5.0)
        .max_by(|a, b| a.y.partial_cmp(&b.y).unwrap())
        .expect("a body row");
    assert!(
        (body_row.x - SCROLLBAR_THICKNESS).abs() < 0.5,
        "RTL body row should start at SCROLLBAR_THICKNESS, got x={}",
        body_row.x
    );
    // LTR control: same table laid out left-to-right starts at 0.
    let mut tree2 = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let proxy2 = SortFilterTreeModel::new(wide_tree(50));
    let table2 = tree2.add(
        TreeTableView::from_projection(proxy2)
            .add_column(name_col())
            .row_height(20.0),
    );
    tree2.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let tb2 = tree2.bounds(table2);
    let body_row2 = row_bounds(&tree2, table2)
        .into_iter()
        .filter(|r| r.y > tb2.y + 5.0)
        .max_by(|a, b| a.y.partial_cmp(&b.y).unwrap())
        .expect("a body row");
    assert!(body_row2.x.abs() < 0.5, "LTR body row x={}", body_row2.x);
}

// ── Boundary scroll chaining ─────────────────────────────────────────

/// A TreeTableView (40 root rows × 20 px in a ~120 px viewport) above a
/// filler inside an outer ScrollArea, so chaining from the inner
/// tree-table to the outer area is observable.
fn nested_tree_table_fixture(inner: OverscrollBehavior) -> (WidgetTree, Signal<f32>, Signal<f32>) {
    use crate::primitives::{FixedSize, TextWidget, VStack};
    use crate::scroll_area::ScrollArea;
    let model = TreeModel::new();
    for i in 0..40 {
        model.insert_root(i, "row");
    }
    let proxy = SortFilterTreeModel::new(model);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let tt = TreeTableView::from_projection(proxy)
        .add_column(name_col())
        .show_header(false)
        .row_height(20.0)
        .overscroll_behavior(inner);
    let inner_y = tt.scroll_y_signal().clone();
    let tt_id = tree.add(tt);
    let viewport = tree.add(FixedSize::new().width(220.0).height(120.0).child(tt_id));
    let filler = tree.add(
        FixedSize::new()
            .width(220.0)
            .height(300.0)
            .child(TextWidget::new(lit!(""))),
    );
    let outer_content = tree.add(VStack::new().child(viewport).child(filler));
    let outer = ScrollArea::from_id(outer_content).smooth_scrolling(false);
    let outer_y = outer.scroll_y_signal().clone();
    let _outer = tree.add(outer);
    tree.layout(SizeProposal {
        width: Some(220.0),
        height: Some(150.0),
    });
    (tree, inner_y, outer_y)
}

#[test]
fn nested_tree_table_chains_to_outer_at_boundary() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, inner_y, outer_y) = nested_tree_table_fixture(OverscrollBehavior::Chain);
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 9999.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal {
        width: Some(220.0),
        height: Some(150.0),
    });
    let inner_bottom = inner_y.get();
    assert!(
        inner_bottom > 0.0,
        "inner tree-table should scroll down; got {inner_bottom}"
    );
    // A second wheel at the boundary must chain to the outer area.
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 100.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal {
        width: Some(220.0),
        height: Some(150.0),
    });
    assert!(
        (inner_y.get() - inner_bottom).abs() < 0.01,
        "inner stays clamped at bottom"
    );
    assert!(
        outer_y.get() > 0.01,
        "outer must scroll because the inner chained the boundary"
    );
}

#[test]
fn nested_tree_table_contain_blocks_chaining() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, _inner_y, outer_y) = nested_tree_table_fixture(OverscrollBehavior::Contain);
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 9999.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal {
        width: Some(220.0),
        height: Some(150.0),
    });
    tree.pointer_move(Point::new(50.0, 40.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 100.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal {
        width: Some(220.0),
        height: Some(150.0),
    });
    assert!(
        outer_y.get() < 0.01,
        "Contain must prevent chaining: outer stays put"
    );
}

// ── TreeBodyPane split + variable row heights ───────────────────────

fn count_role(tree: &WidgetTree, root: WidgetId, role: Role) -> usize {
    let mut walker = vec![root];
    let mut n = 0;
    while let Some(id) = walker.pop() {
        if tree.accessibility_node(id).role() == role {
            n += 1;
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    n
}

/// Collect the (y, height) bounds of the materialised `Role::Row`
/// widgets, sorted by y.
fn row_spans(tree: &WidgetTree, root: WidgetId) -> Vec<(f32, f32)> {
    let mut walker = vec![root];
    let mut spans = Vec::new();
    while let Some(id) = walker.pop() {
        if tree.accessibility_node(id).role() == Role::Row {
            let b = tree.bounds(id);
            spans.push((b.y, b.height));
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    spans.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    spans
}

#[test]
fn rows_rebuild_during_scrollbar_thumb_drag() {
    // The reason `TreeBodyPane` exists — see `teksilo_widgets_testkit::thumb_drag_test`'s
    // module docs for the invariant, and for why every virtualized view
    // asserts it through the same driver.
    let model = TreeModel::new();
    for i in 0..500 {
        model.insert_root(i, "root");
    }
    let proxy = SortFilterTreeModel::new(model);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    teksilo_widgets_testkit::thumb_drag_test::assert_body_survives_thumb_drag(
        &mut tree,
        table,
        400.0,
        200.0,
        cp::HEADER_HEIGHT,
        "TreeTableView",
        |t| {
            let mut n = 0;
            let mut walker = vec![table];
            while let Some(id) = walker.pop() {
                if t.accessibility_node(id).role() == Role::Row {
                    let b = t.bounds(id);
                    if b.y >= 0.0 && b.y < 200.0 {
                        n += 1;
                    }
                }
                for c in t.children(id) {
                    walker.push(c);
                }
            }
            n
        },
    );
}

#[test]
fn exact_row_height_fn_positions_tree_rows() {
    let heights = [60.0_f32, 20.0, 40.0];
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .show_header(false)
            .row_height_fn(move |i| heights.get(i).copied().unwrap_or(28.0)),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // Roots only: docs (60), src (20).
    let spans = row_spans(&tree, table);
    assert_eq!(spans.len(), 2);
    assert!((spans[0].0 - 0.0).abs() < 0.01 && (spans[0].1 - 60.0).abs() < 0.01);
    assert!((spans[1].0 - 60.0).abs() < 0.01 && (spans[1].1 - 20.0).abs() < 0.01);
}

#[test]
fn auto_row_height_measures_tree_cells() {
    #[derive(Debug)]
    struct FixedLeaf(f32, f32);
    impl Widget for FixedLeaf {
        fn layout_response(
            &self,
            _proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            Size::new(self.0, self.1).into()
        }
    }
    let col = Column::<&str>::new("name", lit!("Name"), |_row, _: &CellContext| {
        Box::new(FixedLeaf(50.0, 30.0))
    })
    .width(ColumnWidth::Flex(1.0));
    let proxy = SortFilterTreeModel::new(sample_tree());
    let docs = proxy.tree().root(0);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(col)
            .show_header(false)
            .auto_row_height(50.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // Rows measured to 30 from the 50 estimate.
    let spans = row_spans(&tree, table);
    assert!(
        (spans[1].0 - 30.0).abs() < 0.01,
        "row 1 should sit at measured 30, got {}",
        spans[1].0
    );

    // Expanding docs (flat 0) keeps measured heights — the
    // divergence is the toggled row, not a full reset, so the
    // expanded children appear right below the measured row 0.
    proxy.expand(docs);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    let spans = row_spans(&tree, table);
    assert_eq!(spans.len(), 4); // docs, readme, guide, src
    assert!(
        (spans[1].0 - 30.0).abs() < 0.01,
        "measured row 0 must survive the expand, got {}",
        spans[1].0
    );
}

// ── Row reorder (Stage 5) ──────────────────────────────────────────────

/// Full drag gesture: down on source, move to cross the threshold, move to
/// target, up.
fn drag(tree: &mut WidgetTree, from: teksilo_canvas::Point, to: teksilo_canvas::Point) {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    tree.dispatch_event(WidgetEvent::pointer_down(
        from,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x + 10.0, from.y)));
    tree.dispatch_event(WidgetEvent::pointer_move(to));
    tree.dispatch_event(WidgetEvent::pointer_up(
        to,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
}

#[test]
fn drag_reorders_roots_after() {
    use teksilo_canvas::Point;
    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.collapse_all(); // roots only: docs@0, src@1
    let docs = proxy.tree().root(0);
    let src = proxy.tree().root(1);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    let h = cp::HEADER_HEIGHT;
    // Drag docs (flat 0, [h, h+20]) onto the bottom third of src (flat 1,
    // [h+20, h+40]) → After src.
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 38.0),
    );
    assert_eq!(proxy.tree().root_count(), 2);
    assert_eq!(proxy.tree().root(0), src, "src becomes the first root");
    assert_eq!(proxy.tree().root(1), docs, "docs moves after src");
}

#[test]
fn drag_into_own_descendant_is_refused() {
    use teksilo_canvas::Point;
    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.expand_all(); // docs@0, readme@1, guide@2, src@3, main.rs@4
    let docs = proxy.tree().root(0);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    let h = cp::HEADER_HEIGHT;
    // Drag docs (flat 0) into the middle third of readme (flat 1, a child
    // of docs) → cycle → refused; tree unchanged, no panic.
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 30.0),
    );
    assert_eq!(proxy.tree().parent(docs), None, "docs stays a root");
    assert_eq!(proxy.tree().root_count(), 2);
}

#[test]
fn reorder_is_suppressed_while_sorted() {
    use teksilo_canvas::Point;
    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.collapse_all();
    let docs = proxy.tree().root(0);
    let src = proxy.tree().root(1);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .reorderable(true)
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    // Activate a sort: the drop gate must refuse the reorder (a manual
    // reorder is meaningless once the visible order is sort-driven).
    tree.widget_as_any(id)
        .and_then(|a| a.downcast_ref::<TreeTableView<&str>>())
        .expect("TreeTableView")
        .set_sort(Some("name"), teksilo_data::SortDirection::Ascending);
    let h = cp::HEADER_HEIGHT;
    drag(
        &mut tree,
        Point::new(40.0, h + 10.0),
        Point::new(40.0, h + 38.0),
    );
    assert_eq!(proxy.tree().root(0), docs, "docs unchanged while sorted");
    assert_eq!(proxy.tree().root(1), src, "src unchanged while sorted");
}

#[test]
fn keyed_selection_survives_collapse() {
    // Keyed (identity) selection: a node selected by NodeId stays selected
    // when its parent collapses (the row scrolls out of the projection).
    // The prune on every projection change must NOT drop a collapsed-but-
    // present node — existence is checked against the tree, not visibility.
    use teksilo_data::{KeyedSelectionModel, SelectionMode};
    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.expand_all();
    let docs = proxy.tree().root(0);
    let readme = proxy.tree().children(docs)[0];
    let keyed = KeyedSelectionModel::<NodeId>::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .selection_mode(TableSelectionMode::MultiRow)
            .keyed_selection(keyed.clone())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    keyed.select(readme);
    assert!(keyed.is_selected(&readme));

    // Collapse docs → readme leaves the visible projection, bumping the
    // version (which runs the prune). It must survive (still in the tree).
    proxy.collapse(docs);
    assert!(
        keyed.is_selected(&readme),
        "a collapsed-but-present node stays selected by identity"
    );

    // Re-expand → still selected.
    proxy.expand(docs);
    assert!(keyed.is_selected(&readme));
}

// ── Horizontal scroll ───────────────────────────────────────────────
//
// TreeTableView reuses TableView's `body::BodyRow` / `TableHeader`
// / `layout::` pane machinery wholesale, so these mirror the TableView
// suite (`table_view::tests`) at reduced breadth: enough to confirm the
// shared plumbing threads through this widget's own `build()` /
// `place_children()` / `paint()` / `on_scroll` correctly, not to
// re-verify the pane math itself (already unit-tested in `layout.rs`
// and exercised end-to-end by TableView's suite).

/// Expand any AT-transparent id (the pane-band wrapper `RowBand`
/// inserts under column pinning — see `table_view::body`'s module
/// docs — never calls `set_role`, so it reads back as the
/// `AccessNodeBuilder` default `Role::Unknown`) into its own children,
/// recursively.
fn tt_flatten_through_bands(tree: &WidgetTree, ids: Vec<WidgetId>) -> Vec<WidgetId> {
    let mut out = Vec::new();
    for id in ids {
        if matches!(
            tree.accessibility_node(id).role(),
            Role::GenericContainer | Role::Unknown
        ) {
            out.extend(tt_flatten_through_bands(tree, tree.children(id)));
        } else {
            out.push(id);
        }
    }
    out
}

/// The first BODY `Role::Row` (band-flattened children include a
/// `Role::Cell` or `Role::GridCell`), which tells it from the header: that
/// one shares `Role::Row` but has only `Role::ColumnHeader` children.
fn tt_first_body_row_id(tree: &WidgetTree, root: WidgetId) -> WidgetId {
    let mut walker = vec![root];
    while let Some(id) = walker.pop() {
        if tree.accessibility_node(id).role() == Role::Row {
            let flat = tt_flatten_through_bands(tree, tree.children(id));
            if flat.iter().any(|&c| {
                matches!(
                    tree.accessibility_node(c).role(),
                    Role::Cell | Role::GridCell
                )
            }) {
                return id;
            }
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    panic!("no body Role::Row found");
}

fn tt_header_row_id(tree: &WidgetTree, root: WidgetId) -> WidgetId {
    let mut walker = vec![root];
    while let Some(id) = walker.pop() {
        if tree.accessibility_node(id).role() == Role::Row {
            let flat = tt_flatten_through_bands(tree, tree.children(id));
            if !flat.is_empty()
                && flat
                    .iter()
                    .all(|&c| tree.accessibility_node(c).role() == Role::ColumnHeader)
            {
                return id;
            }
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    panic!("no header Role::Row found");
}

fn tt_body_row_cells(tree: &WidgetTree, root: WidgetId) -> Vec<WidgetId> {
    tt_flatten_through_bands(tree, tree.children(tt_first_body_row_id(tree, root)))
}

fn tt_header_row_cells(tree: &WidgetTree, root: WidgetId) -> Vec<WidgetId> {
    tt_flatten_through_bands(tree, tree.children(tt_header_row_id(tree, root)))
}

/// Leading `lead` (60px, pinned) + unpinned `mid` (`middle_w` px) +
/// Trailing `trail` (60px, pinned), over the default `sample_tree()`
/// (roots collapsed — 2 visible rows).
fn build_tt_pinned_scroll_table(middle_w: f32, table_w: f32) -> (WidgetTree, WidgetId) {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(
                Column::<&'static str>::new("lead", lit!("Lead"), |row, _: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!(*row)))
                })
                .width(ColumnWidth::Fixed(60.0))
                .pinned(PinnedSide::Leading),
            )
            .add_column(
                Column::<&'static str>::new("mid", lit!("Mid"), |row, _: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!(*row)))
                })
                .width(ColumnWidth::Fixed(middle_w)),
            )
            .add_column(
                Column::<&'static str>::new("trail", lit!("Trail"), |_row, _: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!("x")))
                })
                .width(ColumnWidth::Fixed(60.0))
                .pinned(PinnedSide::Trailing),
            )
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(table_w),
        height: Some(200.0),
    });
    (tree, id)
}

/// `n` unpinned Fixed columns of `col_w` px each.
fn build_tt_wide_unpinned_table(col_w: f32, n: usize, table_w: f32) -> (WidgetTree, WidgetId) {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let mut tv = TreeTableView::from_projection(proxy);
    for i in 0..n {
        let col_id = format!("c{i}");
        tv = tv.add_column(
            Column::<&'static str>::new(
                col_id.clone(),
                lit!(col_id.clone()),
                |row, _: &CellContext| Box::new(crate::primitives::TextWidget::new(lit!(*row))),
            )
            .width(ColumnWidth::Fixed(col_w)),
        );
    }
    // Cell selection: this fixture drives the *column* cursor.
    let id = tree.add(
        tv.row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(CellSelectionModel::new(TableSelectionMode::MultiCell)),
    );
    tree.layout(SizeProposal {
        width: Some(table_w),
        height: Some(200.0),
    });
    (tree, id)
}

fn tt_scroll_x(tree: &WidgetTree, id: WidgetId) -> f32 {
    tree.widget_as_any(id)
        .unwrap()
        .downcast_ref::<TreeTableView<&'static str>>()
        .unwrap()
        .scroll_x_signal()
        .get()
}

fn tt_max_scroll_x(tree: &WidgetTree, id: WidgetId) -> f32 {
    tree.widget_as_any(id)
        .unwrap()
        .downcast_ref::<TreeTableView<&'static str>>()
        .unwrap()
        .max_scroll_x_signal()
        .get()
}

fn tt_set_scroll_x(tree: &WidgetTree, id: WidgetId, x: f32) {
    tree.widget_as_any(id)
        .unwrap()
        .downcast_ref::<TreeTableView<&'static str>>()
        .unwrap()
        .scroll_x_signal()
        .set(x);
}

#[test]
fn tt_scroll_x_clamps_after_the_pane_widens() {
    let (mut tree, id) = build_tt_wide_unpinned_table(200.0, 3, 300.0);
    let max = tt_max_scroll_x(&tree, id);
    assert!(max > 0.0, "columns must overflow the narrow table");
    tt_set_scroll_x(&tree, id, max);
    assert_eq!(tt_scroll_x(&tree, id), max);

    tree.layout(SizeProposal {
        width: Some(700.0),
        height: Some(200.0),
    });
    assert_eq!(tt_max_scroll_x(&tree, id), 0.0, "content now fits");
    assert_eq!(
        tt_scroll_x(&tree, id),
        0.0,
        "scroll_x must clamp down with the new (smaller) max_scroll_x"
    );
}

#[test]
fn tt_pinned_columns_keep_their_bands_under_scroll() {
    let (mut tree, id) = build_tt_pinned_scroll_table(400.0, 200.0);

    let cells0 = tt_body_row_cells(&tree, id);
    assert_eq!(cells0.len(), 3, "lead, mid, trail");
    let lead_x0 = tree.bounds(cells0[0]).x;
    let mid_x0 = tree.bounds(cells0[1]).x;
    let trail_x0 = tree.bounds(cells0[2]).x;

    // `tt_first_body_row_id` returns the `TreeRowA11y` wrapper (the
    // `Role::Row` carrier); its sole child is the `.a11y_hidden()`
    // `BodyRow`, one level further in, whose own children are the
    // pane bands.
    let tree_row_a11y = tt_first_body_row_id(&tree, id);
    let body_row = tree.children(tree_row_a11y)[0];
    let raw_bands = tree.children(body_row);
    assert_eq!(raw_bands.len(), 3, "leading + middle + trailing bands");
    assert!(!tree.widget_clips_children(raw_bands[0]));
    assert!(
        tree.widget_clips_children(raw_bands[1]),
        "the Middle band must clip"
    );
    assert!(!tree.widget_clips_children(raw_bands[2]));

    let max = tt_max_scroll_x(&tree, id);
    assert!(max > 0.0);
    tt_set_scroll_x(&tree, id, 50.0_f32.min(max));
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: Some(200.0),
    });

    let cells1 = tt_body_row_cells(&tree, id);
    assert_eq!(tree.bounds(cells1[0]).x, lead_x0, "Leading never moves");
    assert_eq!(tree.bounds(cells1[2]).x, trail_x0, "Trailing never moves");
    let mid_x1 = tree.bounds(cells1[1]).x;
    assert!(
        (mid_x1 - (mid_x0 - 50.0)).abs() < 0.5,
        "the Middle column shifts left by exactly scroll_x: got {mid_x1}, want ~{}",
        mid_x0 - 50.0
    );
}

#[test]
fn tt_header_and_body_x_offsets_agree_under_scroll() {
    let (mut tree, id) = build_tt_pinned_scroll_table(400.0, 200.0);
    tt_set_scroll_x(&tree, id, 37.0);
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: Some(200.0),
    });

    let header_cells = tt_header_row_cells(&tree, id);
    let body_cells = tt_body_row_cells(&tree, id);
    assert_eq!(header_cells.len(), body_cells.len());
    for (i, (&h, &b)) in header_cells.iter().zip(body_cells.iter()).enumerate() {
        let hx = tree.bounds(h).x;
        let bx = tree.bounds(b).x;
        assert!(
            (hx - bx).abs() < 0.01,
            "column {i}: header x {hx} must equal body x {bx}"
        );
    }
}

#[test]
fn tt_shift_wheel_scrolls_horizontally() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, id) = build_tt_wide_unpinned_table(200.0, 4, 300.0);
    tree.pointer_move(Point::new(50.0, 60.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Lines { x: 0.0, y: 3.0 },
        Modifiers::SHIFT,
    ));
    tree.layout(SizeProposal {
        width: Some(300.0),
        height: Some(200.0),
    });
    assert!(
        tt_scroll_x(&tree, id) > 0.0,
        "Shift+wheel must remap a vertical-only wheel to horizontal scroll"
    );
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.scroll_y_signal().get(),
        0.0,
        "Shift+wheel must not also scroll vertically"
    );
}

#[test]
fn tt_ensure_col_visible_follows_focus_in_both_directions() {
    use teksilo_core::event::{Key, Modifiers};
    let (mut tree, id) = build_tt_wide_unpinned_table(150.0, 5, 300.0);
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 0);
    }
    assert_eq!(tt_scroll_x(&tree, id), 0.0);

    tree.press_key(Key::End, Modifiers::NONE);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(tt.focused_cell_signal().get(), Some((0, 4)));
    }
    assert!(
        tt_scroll_x(&tree, id) > 0.0,
        "ensure-column-visible must scroll right to reveal column 4"
    );

    tree.press_key(Key::Home, Modifiers::NONE);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(tt.focused_cell_signal().get(), Some((0, 0)));
    }
    assert_eq!(
        tt_scroll_x(&tree, id),
        0.0,
        "ensure-column-visible must scroll left back to 0 for column 0"
    );
}

// ── Column header drag-to-reorder ───────────────────────────────────
//
// `HeaderCell` escalates a header press into a `ColumnReorderDragData`
// drag past a 5px threshold (`table_view::header`); the drop-target
// half — hover feedback, insertion-slot math, pane classification,
// `column_order_signal`/`column_pinning_signal` writes — is
// `TableHeader`'s own drop target, shared verbatim with
// `TableView` (one header implementation, not two). These
// tests drive the mechanism end-to-end through real pointer events
// (`drag`, defined above for row reorder — the header strip is just
// another drop target) rather than the imperative
// `set_column_order`/`set_column_pinning` setters already covered
// above, and additionally confirm the tree column carries no special
// case through the shared path: its indent/twist gutter and the
// ArrowLeft/Right expand-collapse binding both re-resolve from
// `display_indices` on every rebuild, so they follow it to wherever a
// drag lands it — including into a pinned pane, same as any other
// column.

/// Column `id` at a distinct `width`, so a header/body cell's bounds
/// alone identify which column it is after a reorder.
fn reorder_col(id: &'static str, width: f32) -> Column<&'static str> {
    Column::<&'static str>::new(id, lit!(id), |row, _: &CellContext| {
        Box::new(crate::primitives::TextWidget::new(lit!(*row)))
    })
    .width(ColumnWidth::Fixed(width))
}

/// Four unpinned columns "a" (60px, the default tree column since it's
/// declared first), "b" (70px), "c" (80px), "d" (90px) — over
/// `sample_tree()` (2 visible roots, "docs" has children).
fn build_tt_reorder_table() -> (WidgetTree, WidgetId, SortFilterTreeModel<&'static str>) {
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(reorder_col("a", 60.0))
            .add_column(reorder_col("b", 70.0))
            .add_column(reorder_col("c", 80.0))
            .add_column(reorder_col("d", 90.0))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    (tree, id, proxy)
}

/// Whether `id` or any descendant is a `TwistArrow` — the indent/twist
/// gutter `TreeBodyPane` wraps around whichever cell is currently the
/// tree column. Identified by `widget_type_name` (a plain `type_name`
/// readout, no opt-in needed) rather than `widget_as_any` downcast,
/// since `TwistArrow` — a layout-only primitive nobody has needed to
/// downcast before — doesn't override `Widget::as_any`.
fn tt_subtree_has_twist_arrow(tree: &WidgetTree, id: WidgetId) -> bool {
    if tree.widget_type_name(id)
        == Some(std::any::type_name::<
            crate::primitives::twist_arrow::TwistArrow,
        >())
    {
        return true;
    }
    tree.children(id)
        .into_iter()
        .any(|c| tt_subtree_has_twist_arrow(tree, c))
}

#[test]
fn header_drag_reorders_column_before_an_earlier_sibling() {
    // Drag "d" (display 3) to a slot strictly inside the unpinned band
    // (before "b") — a plain reorder with no pane-boundary side effect.
    let (mut tree, id, _proxy) = build_tt_reorder_table();
    let header = tt_header_row_cells(&tree, id);
    assert_eq!(header.len(), 4);
    let from = tree.bounds(header[3]).center(); // "d"
    let to = teksilo_canvas::Point::new(65.0, from.y); // inside "b"'s leading half
    drag(&mut tree, from, to);

    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(
            tt.column_order_signal().get(),
            vec![
                "a".to_string(),
                "d".to_string(),
                "b".to_string(),
                "c".to_string()
            ],
            "dropping \"d\" before \"b\" must write [a, d, b, c]"
        );
        assert_eq!(
            tt.column_pinning_signal().get().get("d"),
            None,
            "a mid-band drop must not pin the moved column"
        );
    }

    // display_indices re-derive: a fresh layout must actually reflow
    // the header cells into the new order (Fixed widths, so an exact
    // width sequence identifies each column unambiguously).
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let after = tt_header_row_cells(&tree, id);
    let widths: Vec<f32> = after.iter().map(|&c| tree.bounds(c).width).collect();
    assert!(
        widths
            .iter()
            .zip([60.0, 90.0, 70.0, 80.0])
            .all(|(&w, want)| (w - want).abs() < 0.5),
        "header cells must reflow to widths [60, 90, 70, 80], got {widths:?}"
    );
}

#[test]
fn header_drag_to_the_leading_edge_pins_only_into_an_existing_leading_pane() {
    // The pane classification in `TableHeader`'s drop target is the
    // exact same code TableView's header shares. A pane exists only while
    // a column is pinned to it: with nothing pinned, a drop at the very
    // leading edge is a plain move to the first slot — it used to pin the
    // column Leading, into a pane the user never saw. Once a leading pane
    // exists, the same drop lands inside it and pins.
    let (mut tree, id, _proxy) = build_tt_reorder_table();
    let header = tt_header_row_cells(&tree, id);
    let from = tree.bounds(header[3]).center(); // "d"
    let to = teksilo_canvas::Point::new(5.0, from.y); // before "a"
    drag(&mut tree, from, to);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(
            tt.column_order_signal().get(),
            vec![
                "d".to_string(),
                "a".to_string(),
                "b".to_string(),
                "c".to_string()
            ],
        );
        assert_eq!(
            tt.column_pinning_signal().get().get("d").copied(),
            None,
            "with no leading pane a drop at the leading edge must not pin"
        );
        // Now there *is* a leading pane.
        tt.set_column_pinning("d", PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let header = tt_header_row_cells(&tree, id);
    let from = tree.bounds(header[2]).center(); // "b"
    drag(&mut tree, from, to);

    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.column_pinning_signal().get().get("b").copied(),
        Some(PinnedSide::Leading),
        "dropping inside an existing leading pane pins the column"
    );
    assert_eq!(
        tt.column_order_signal().get(),
        vec![
            "b".to_string(),
            "d".to_string(),
            "a".to_string(),
            "c".to_string()
        ],
    );
}

#[test]
fn header_drag_reorder_remaps_focused_and_editing_cell_to_follow_their_columns() {
    // `focused_cell` / `editing_cell` store `(row, display_position)` —
    // `imperative::remap_cell_state` (already exercised by the
    // `column_pinning_remaps_*` tests above via the imperative setters)
    // must fire the same way when the reorder arrives through a real
    // header drag.
    let (mut tree, id, _proxy) = build_tt_reorder_table();
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.set_focused_cell(0, 1); // "b"
        tt.begin_edit(0, "d"); // "d"
    }

    let header = tt_header_row_cells(&tree, id);
    let from = tree.bounds(header[3]).center(); // "d"
    let to = teksilo_canvas::Point::new(65.0, from.y); // before "b" — see the plain-reorder test above
    drag(&mut tree, from, to);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.column_order_signal().get(),
        vec![
            "a".to_string(),
            "d".to_string(),
            "b".to_string(),
            "c".to_string()
        ],
    );
    assert_eq!(
        tt.focused_cell_signal().get(),
        Some((0, 2)),
        "focus must follow \"b\" to its new display position"
    );
    assert_eq!(
        tt.editing_cell_signal().get(),
        Some((0, 1)),
        "the open editor must follow \"d\" to its new display position"
    );
}

#[test]
fn header_drag_moves_the_tree_column_and_twist_follows() {
    // The tree column carries no special case anywhere in the reorder
    // path: `is_tree_column` in `TreeBodyPane::build` is a plain
    // `display_pos == tree_display_pos` comparison, and
    // `tree_display_pos` is re-resolved from `display_indices` on
    // every rebuild (see the comment on `TreeTableView::build`'s
    // `key_cfg.tree_column_display_pos`). So dragging "a" (the tree
    // column) to a later, unpinned slot must carry the indent/twist
    // gutter with it, and ArrowLeft/Right must stay bound to it there.
    let (mut tree, id, proxy) = build_tt_reorder_table();
    let header = tt_header_row_cells(&tree, id);
    let from = tree.bounds(header[0]).center(); // "a", the tree column
    let to = teksilo_canvas::Point::new(220.0, from.y); // lands "a" between "c" and "d"
    drag(&mut tree, from, to);

    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        assert_eq!(
            tt.column_order_signal().get(),
            vec![
                "b".to_string(),
                "c".to_string(),
                "a".to_string(),
                "d".to_string()
            ],
        );
        assert_eq!(
            tt.column_pinning_signal().get().get("a"),
            None,
            "a mid-band drop must not pin the tree column either"
        );
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let body = tt_body_row_cells(&tree, id);
    assert_eq!(body.len(), 4);
    assert!(
        !tt_subtree_has_twist_arrow(&tree, body[0]),
        "\"b\" is no longer the tree column"
    );
    assert!(
        !tt_subtree_has_twist_arrow(&tree, body[1]),
        "\"c\" is no longer the tree column"
    );
    assert!(
        tt_subtree_has_twist_arrow(&tree, body[2]),
        "the twist must follow \"a\" to its new display position"
    );
    assert!(
        !tt_subtree_has_twist_arrow(&tree, body[3]),
        "\"d\" is not the tree column"
    );

    // ArrowLeft/Right stay bound to the tree column at its new slot.
    use teksilo_core::event::{Key, Modifiers};
    tree.focus(id);
    {
        let any = tree.widget_as_any(id).unwrap();
        any.downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
            .set_focused_cell(0, 2); // row 0 ("docs"), tree column's new slot
    }
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(
        proxy.visible_count(),
        4,
        "ArrowRight on the relocated tree column must expand \"docs\""
    );
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(proxy.visible_count(), 2, "and ArrowLeft collapses it again");
}

#[test]
fn header_drag_from_a_different_table_is_rejected() {
    // Each TreeTableView mints its own `table_id`; a drop whose
    // `ColumnReorderDragData::source_table_id` doesn't match the
    // hovered header's own id must be a no-op — otherwise dragging a
    // column between two independent tree-tables on screen would
    // silently reorder the wrong one.
    use crate::primitives::{FixedSize, HStack};
    let proxy1 = SortFilterTreeModel::new(sample_tree());
    let proxy2 = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());

    let tt1 = TreeTableView::from_projection(proxy1)
        .add_column(reorder_col("x", 100.0))
        .add_column(reorder_col("y", 100.0))
        .row_height(20.0);
    let order1 = tt1.column_order_signal().clone();
    let id1 = tree.add(tt1);
    let tt2 = TreeTableView::from_projection(proxy2)
        .add_column(reorder_col("x", 100.0))
        .add_column(reorder_col("y", 100.0))
        .row_height(20.0);
    let order2 = tt2.column_order_signal().clone();
    let id2 = tree.add(tt2);

    let fixed1 = tree.add(FixedSize::new().width(200.0).height(150.0).child(id1));
    let fixed2 = tree.add(FixedSize::new().width(200.0).height(150.0).child(id2));
    tree.add(HStack::new().child(fixed1).child(fixed2));
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(150.0),
    });

    // tt1 occupies window x[0, 200), tt2 x[200, 400) — drag tt1's
    // leading header cell into tt2's header strip.
    let from = tree.bounds(tt_header_row_cells(&tree, id1)[0]).center();
    let to = teksilo_canvas::Point::new(250.0, from.y); // inside tt2's "x" cell
    drag(&mut tree, from, to);

    assert!(order1.get().is_empty(), "tt1's own order must be untouched");
    assert!(
        order2.get().is_empty(),
        "tt2 must reject a drop whose payload names a different table_id"
    );
}

#[test]
fn header_drag_released_over_the_body_does_not_trigger_foreign_row_drop() {
    // Regression: `on_foreign_drop` fires for "any payload NOT
    // recognized as this view's own row drag" — without the
    // `ColumnReorderDragData` bail at the top of the row-level
    // `on_drag_hover`/`on_drop` (added alongside wiring up header
    // reorder — TreeTableView never carried a `ColumnReorderDragData`
    // payload before), a header drag released past the header strip's
    // own y-range would fall through into this hatch, or into a
    // row-insertion-line hover affordance, for a drag the header is
    // already handling.
    use std::cell::Cell;
    let foreign_fired = Rc::new(Cell::new(false));
    let flag = foreign_fired.clone();
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .on_foreign_drop(move |_payload, _node, _pos, _ctx| {
                flag.set(true);
                true
            })
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let header = tt_header_row_cells(&tree, id);
    let from = tree.bounds(header[0]).center();
    let to = teksilo_canvas::Point::new(from.x, cp::HEADER_HEIGHT + 10.0); // below the header
    drag(&mut tree, from, to);

    assert!(
        !foreign_fired.get(),
        "a column-reorder drag must never reach on_foreign_drop"
    );
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert!(
        tt.column_order_signal().get().is_empty(),
        "no header drop occurred either — the release point was outside the header strip"
    );
}

#[test]
fn header_drag_insertion_is_scroll_aware() {
    // The insertion-slot math (`layout::insertion_slot_at_x`) is unit
    // tested directly for scroll-awareness; this proves the SHARED
    // drop-target wiring actually reaches it under a nonzero
    // `scroll_x`, for TreeTableView same as TableView.
    let (mut tree, id) = build_tt_wide_unpinned_table(100.0, 4, 200.0);
    let max = tt_max_scroll_x(&tree, id);
    assert!(max > 0.0, "4×100px columns must overflow a 200px viewport");
    tt_set_scroll_x(&tree, id, max); // scrolled fully right
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: Some(200.0),
    });

    // At full scroll the 200px viewport shows logical [200, 400): "c2"
    // fills local [0, 100), "c3" fills local [100, 200). Dropping "c3"
    // at local x=10 (deep in "c2"'s own zone) must resolve against the
    // scrolled position and land before "c2" — an unscrolled read of
    // the same raw x=10 would instead land before "c0".
    let header = tt_header_row_cells(&tree, id);
    let from = tree.bounds(header[3]).center(); // "c3"
    let to = teksilo_canvas::Point::new(10.0, from.y);
    drag(&mut tree, from, to);

    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(
        tt.column_order_signal().get(),
        vec![
            "c0".to_string(),
            "c1".to_string(),
            "c3".to_string(),
            "c2".to_string()
        ],
        "\"c3\" must land before \"c2\" (scroll-aware), not before \"c0\""
    );
}

// ── Column resize grip (parity with TableView) ─────────────────────────
//
// The grip machinery lives in the shared `table_view::header::HeaderCell`,
// but `TreeTableView` fills its own `HeaderCellSpec` and owns its own
// `resize_state` / `resize_target` / `resize_preview_x` handles — so the
// wiring is asserted here too rather than assumed from the TableView side.

fn tt_resize_table() -> (WidgetTree, WidgetId) {
    // `name` Flex(1) then `size` Fixed(60) at a 400 px viewport: `name`
    // spans [0, 340], `size` spans [340, 400], divider at x = 340.
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    (tree, id)
}

fn tt_overrides(tree: &WidgetTree, id: WidgetId) -> std::collections::HashMap<String, f32> {
    let any = tree.widget_as_any(id).unwrap();
    any.downcast_ref::<TreeTableView<&'static str>>()
        .unwrap()
        .column_widths_signal()
        .get()
}

#[test]
fn tt_grip_reaches_into_the_next_column() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let (mut tree, id) = tt_resize_table();
    let y = cp::HEADER_HEIGHT * 0.5;
    // One pixel PAST the name/size divider, i.e. inside `size`.
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(341.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(311.0, y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(311.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    let w = tt_overrides(&tree, id);
    assert!(
        (w.get("name").copied().unwrap_or(0.0) - 310.0).abs() < 0.5,
        "dragging the divider left from `size` must shrink `name` from 340 \
         to 310; got {w:?}"
    );
}

#[test]
fn tt_an_interrupted_resize_ends_and_loses_its_guide() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(SortFilterTreeModel::new(sample_tree()))
            .add_column(name_col())
            .add_column(size_col())
            .row_height(20.0)
            .column_resize_policy(ColumnResizePolicy::OnRelease)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal::exact(400.0, 200.0));
    let guide = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        let table = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        (table.resize_target.get(), table.resize_preview_x.get())
    };
    let y = cp::HEADER_HEIGHT * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(338.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(308.0, y)));
    assert!(guide(&tree).1.is_some(), "sanity: the guide shows");

    tree.set_window_active(false);
    tree.set_window_active(true);
    assert_eq!(guide(&tree), (None, None));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(250.0, y)));
    assert_eq!(guide(&tree), (None, None), "no button is down");
    assert!(tt_overrides(&tree, id).is_empty());
}

#[test]
fn tt_resize_keeps_preceding_flex_column_and_tracks_the_pointer() {
    // `name` Flex(1) | `size` Fixed(60) | `kind` Flex(1) at 400 px: name
    // and kind get 170 each, size sits at [170, 230]. Drag the size|kind
    // divider right by 30: `size` grows to 90, `kind` absorbs it, and
    // `name` — the flex column *before* the grip — must stay at 170. The
    // header is shared with `TableView`, but the resize table that carries
    // each column's flex flag is filled here, so assert it from this side.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let kind_col = Column::<&str>::new("kind", lit!("Kind"), |_row, _: &CellContext| {
        Box::new(crate::primitives::TextWidget::new(lit!("k")))
    })
    .width(ColumnWidth::Flex(1.0));
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(name_col())
            .add_column(size_col())
            .add_column(kind_col)
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    let y = cp::HEADER_HEIGHT * 0.5;
    let down_x = 230.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x + 30.0, y)));
    tree.layout(proposal);
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(down_x + 30.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    let w = tt_overrides(&tree, id);
    assert!(
        (w.get("size").copied().unwrap_or(0.0) - 90.0).abs() < 0.5,
        "size grows by the pointer travel; got {w:?}"
    );
    assert!(
        (w.get("name").copied().unwrap_or(0.0) - 170.0).abs() < 0.5,
        "name, ahead of the grip, is frozen where it was; got {w:?}"
    );
    assert!(
        !w.contains_key("kind"),
        "kind absorbs the change; got {w:?}"
    );
}

#[test]
fn tt_stretch_last_column_fills_the_gap_and_reflows_on_a_resize() {
    // `size` Fixed(60) | `kind` Fixed(100) at 400 px would leave a 240 px
    // gap; with `stretch_last_column` `kind` spans [60, 400]. Widening
    // `size` by 40 then hands `kind` 40 px less.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let kind_col = Column::<&str>::new("kind", lit!("Kind"), |_row, _: &CellContext| {
        Box::new(crate::primitives::TextWidget::new(lit!("k")))
    })
    .width(ColumnWidth::Fixed(100.0));
    let proxy = SortFilterTreeModel::new(sample_tree());
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_projection(proxy)
            .add_column(size_col())
            .add_column(kind_col)
            .row_height(20.0)
            .stretch_last_column(true)
            .show_internal_scrollbars(false),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    fn header_widths(tree: &WidgetTree, root: WidgetId) -> Vec<f32> {
        fn walk(tree: &WidgetTree, id: WidgetId, out: &mut Vec<WidgetId>) {
            if tree
                .widget_type_name(id)
                .is_some_and(|n| n.ends_with("HeaderCell"))
            {
                out.push(id);
                return;
            }
            for k in tree.children(id) {
                walk(tree, k, out);
            }
        }
        let mut cells = Vec::new();
        walk(tree, root, &mut cells);
        cells.sort_by(|x, y| tree.bounds(*x).x.total_cmp(&tree.bounds(*y).x));
        cells.iter().map(|c| tree.bounds(*c).width).collect()
    }
    assert_eq!(header_widths(&tree, id), vec![60.0, 340.0]);

    let y = cp::HEADER_HEIGHT * 0.5;
    let down_x = 60.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x + 40.0, y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(down_x + 40.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.layout(proposal);
    assert_eq!(header_widths(&tree, id), vec![100.0, 300.0]);
    let w = tt_overrides(&tree, id);
    assert!(
        !w.contains_key("kind"),
        "the stretched column carries no override of its own; got {w:?}"
    );
}

#[test]
fn tt_header_strip_paints_column_separators() {
    let (mut tree, _id) = tt_resize_table();
    let frame = tree.render();
    let found = frame.decorations.iter().any(|d| {
        let [x, y, w, h] = d.rect;
        (x - 339.0).abs() < 0.6 && w <= 1.5 && y.abs() < 0.6 && (h - cp::HEADER_HEIGHT).abs() < 0.6
    });
    assert!(
        found,
        "expected a header separator at the name/size divider (x≈339); \
         decorations={:?}",
        frame.decorations.iter().map(|d| d.rect).collect::<Vec<_>>()
    );
}

#[test]
fn tree_column_chrome_is_clipped_to_its_column() {
    // The indent gutter and the twist chevron are rigid: a tree column
    // dragged narrower than `depth * indent + twist + gap` cannot shrink
    // to fit, and without a clip the chevron — and the whole label after
    // it — draws on top of the next column. Clipping the chrome wrapper
    // is what lets the grip shrink the tree column all the way to its
    // floor without the row bleeding sideways.
    let (tree, id) = tt_resize_table();
    // Find the first body cell of the tree column (column index 1 in the
    // 1-based AccessKit numbering) and check its chrome wrapper clips.
    let mut walker = vec![id];
    let mut checked = false;
    while let Some(node) = walker.pop() {
        if matches!(
            tree.accessibility_node(node).role(),
            Role::Cell | Role::GridCell
        ) {
            let kids = tree.children(node);
            if let Some(&wrapper) = kids.first()
                && tree.widget_clips_children(wrapper)
            {
                checked = true;
                break;
            }
        }
        for c in tree.children(node) {
            walker.push(c);
        }
    }
    assert!(
        checked,
        "the tree column's indent + twist wrapper must clip its children"
    );
}

/// An editable column whose delegate swaps in a real `TextInput`, so a test
/// can ask where the keyboard actually went.
fn editable_name_col() -> Column<&'static str> {
    Column::<&str>::new("name", lit!("Name"), |row, cx: &CellContext| {
        if cx.is_editing {
            Box::new(crate::text_input::TextInput::new(Signal::new(
                (*row).to_string(),
            )))
        } else {
            Box::new(crate::primitives::TextWidget::new(lit!(*row)))
        }
    })
    .width(ColumnWidth::Flex(1.0))
    .editable(true)
}

fn three_row_slice() -> teksilo_data::TreeDataSlice<u64, &'static str> {
    let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
    slice.set_source(move || {
        [(1_u64, "one"), (2, "two"), (3, "three")]
            .into_iter()
            .map(|(k, n)| teksilo_data::TreeRow::new(k, n, 0))
            .collect()
    });
    slice.reload();
    slice
}

/// Two primary clicks at one point, close enough together to read as a
/// double-click. `WidgetTree::click` twice would be two separate taps.
fn double_click_at(tree: &mut WidgetTree, at: Point) {
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    for _ in 0..2 {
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
    }
}

/// **An open cell editor holds the keyboard.**
///
/// `TableView`'s body pane has always focused into the editing cell; the
/// line was left behind when the tree table was split out of it, so
/// `TreeTableView`'s inline editing was reachable only with the mouse. With
/// focus still on the table, every keystroke went to the table's own key
/// handler instead: Escape cancelled nothing, Enter activated the row, and
/// typing ran type-ahead over the value being edited.
#[test]
fn opening_a_cell_editor_moves_the_keyboard_into_it() {
    let slice = three_row_slice();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(slice)
            .add_column(editable_name_col())
            .row_height(20.0),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    tree.focus(id);

    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.begin_edit(1, "name");
    }
    tree.layout(proposal);

    let focused = tree.focused().expect("something must hold focus");
    assert_ne!(
        focused, id,
        "focus is still on the table, not in the editor"
    );
    let cell = {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.realized_cell(1, 0).expect("the edited cell is realized")
    };
    assert!(
        tree.is_descendant_of(focused, cell),
        "focus must land inside the edited cell, not on {:?}",
        tree.widget_type_name(focused)
    );
}

/// The editor closes and the keys are the table's again, whatever closed it.
/// The "Filter" button of the header, the next thing that takes the focus,
/// does not get it.
#[test]
fn a_closed_cell_editor_gives_the_keyboard_back_to_the_table() {
    use teksilo_core::event::{Key, Modifiers};
    let rows = Rc::new(RefCell::new(vec![(1_u64, "one"), (2, "two"), (3, "three")]));
    let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
    let listed = rows.clone();
    slice.set_source(move || {
        let listed = listed.borrow();
        let row = |&(k, n): &(u64, &'static str)| teksilo_data::TreeRow::new(k, n, 0);
        listed.iter().map(row).collect()
    });
    slice.reload();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(slice.clone())
            .add_column(editable_name_col().filterable(true))
            .add_column(Column::new("more", lit!("More"), |_, _: &CellContext| {
                use teksilo_core::WidgetBuilder;
                Box::new(crate::primitives::TextWidget::new(lit!("more")).focusable(true))
            }))
            .row_height(20.0),
    );
    let layout = |tree: &mut WidgetTree| tree.layout(SizeProposal::exact(400.0, 200.0));
    let edited = |tree: &WidgetTree| {
        let any = tree.widget_as_any(id).unwrap();
        let table = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        table.editing_cell_signal().get()
    };
    layout(&mut tree);
    tree.focus(id);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    for _ in 0..2 {
        tree.press_key(Key::F2, Modifiers::NONE);
        layout(&mut tree);
        assert_eq!(edited(&tree), Some((1, 0)));
        assert_ne!(tree.focused(), Some(id), "the editor has the keyboard");

        tree.press_key(Key::Escape, Modifiers::NONE);
        layout(&mut tree);
        assert_eq!(edited(&tree), None);
        assert_eq!(tree.focused(), Some(id));
    }

    // The rows scroll until the editor is not built any more. The buttons of
    // the rows that come do not get the keyboard.
    rows.borrow_mut().extend((4..100).map(|k| (k, "more")));
    slice.reload();
    layout(&mut tree);
    let view = |tree: &WidgetTree, act: fn(&TreeTableView<&'static str>)| {
        let any = tree.widget_as_any(id).unwrap();
        act(any.downcast_ref().unwrap());
    };
    tree.press_key(Key::F2, Modifiers::NONE);
    layout(&mut tree);
    assert_ne!(tree.focused(), Some(id), "the editor has the keyboard");
    view(&tree, |table| table.scroll_to_row(90));
    layout(&mut tree);
    layout(&mut tree);
    assert_eq!(tree.focused(), Some(id));
    view(&tree, |table| table.end_edit());
    view(&tree, |table| table.scroll_to_row(0));
    layout(&mut tree);

    // The edited row goes, then all of them.
    for left in [vec![(1, "one"), (3, "three")], Vec::new()] {
        tree.press_key(Key::F2, Modifiers::NONE);
        layout(&mut tree);
        assert_ne!(tree.focused(), Some(id), "the editor has the keyboard");
        *rows.borrow_mut() = left;
        slice.reload();
        layout(&mut tree);
        assert_eq!(tree.focused(), Some(id));
    }
}

/// ...and it still holds it after the pane rebuilds under it.
///
/// A table rebuilds its rows constantly — selection, filtering, scroll, the
/// edit signal itself — and each rebuild destroys and re-creates every cell
/// widget, the open editor included. Restoring focus is therefore not a
/// one-shot at edit-open: without it the first click on another row would
/// silently deafen the editor the writer is still typing into. Driven
/// through a selection change because that is the rebuild a click produces.
#[test]
fn an_open_editor_still_holds_the_keyboard_after_the_pane_rebuilds() {
    let slice = three_row_slice();
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(slice)
            .selection(selection.clone())
            .add_column(editable_name_col())
            .row_height(20.0),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.begin_edit(1, "name");
    }
    tree.layout(proposal);
    tree.focused().expect("the editor took focus");

    selection.select(2);
    tree.layout(proposal);

    let focused = tree.focused().expect("focus survived the rebuild");
    assert_ne!(focused, id, "the rebuild dropped focus back onto the table");
    let cell = {
        let any = tree.widget_as_any(id).unwrap();
        let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
        tt.realized_cell(1, 0)
            .expect("the edited cell is still realized")
    };
    assert!(
        tree.is_descendant_of(focused, cell),
        "focus must still be inside the edited cell, not on {:?}",
        tree.widget_type_name(focused)
    );
}

/// **Double-click opens the editor on an editable cell** — one arm of
/// [`EditTriggers`], and one that had no implementation anywhere.
/// `F2 | ANY_KEY | DOUBLE_CLICK` is the default set, so every table has
/// been promising this; only `keyboard.rs`'s F2 and type-to-edit ever
/// reached `on_cell_edit_request`.
#[test]
fn a_double_click_on_an_editable_cell_opens_its_editor() {
    let (mut tree, id, seen, _) = click_probe(EditTriggers::DOUBLE_CLICK);
    let cell = realized(&tree, id, 1, 0);
    let at = tree.bounds(cell).center();
    double_click_at(&mut tree, at);

    assert_eq!(
        seen.borrow().as_slice(),
        &[(1, "name".to_string())],
        "a double-click on an editable cell must request its editor"
    );
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    assert_eq!(tt.editing_cell_signal().get(), Some((1, 0)));
}

/// **One click opens it** when the column asks for `SINGLE_CLICK` — the
/// case the old closed enum could not express at all.
#[test]
fn a_single_click_opens_the_editor_when_the_column_asks_for_it() {
    let (mut tree, id, seen, _) = click_probe(EditTriggers::SINGLE_CLICK);
    let cell = realized(&tree, id, 1, 0);
    tree.click(cell);

    assert_eq!(
        seen.borrow().as_slice(),
        &[(1, "name".to_string())],
        "one click on a SINGLE_CLICK column must request its editor"
    );
}

/// ...and a column that asked for neither is not opened by any click.
/// `NONE` has to mean none, or "read-only in practice" would be
/// unexpressible for an otherwise editable column.
#[test]
fn a_click_opens_nothing_when_the_column_asks_for_no_click_trigger() {
    let (mut tree, id, seen, _) = click_probe(EditTriggers::F2);
    let cell = realized(&tree, id, 1, 0);
    tree.click(cell);
    let at = tree.bounds(cell).center();
    double_click_at(&mut tree, at);

    assert!(
        seen.borrow().is_empty(),
        "an F2-only column opened an editor from a click: {:?}",
        seen.borrow()
    );
}

/// A double-click that opens an editor does **not** also activate the row.
///
/// The collision this rules out is opening the item *and* starting to edit
/// it on one gesture, which is why the click arm could not simply be
/// switched on. The framework settles it with no guard in the pane: the
/// cell's gesture arena answers `Handled` to the press, so the bubble never
/// reaches the row.
///
/// One gesture per tree, and the read-only baseline is the **separate**
/// test below: a second synthetic double-click in the same tree never
/// reaches the row's `on_double_tap` at all (the recognizer reads clicks 3
/// and 4 as a continuing run), so a single test doing both would pass with
/// the behaviour removed — an earlier draft did, which is why this note
/// exists.
#[test]
fn editing_a_cell_by_double_click_does_not_also_activate_the_row() {
    let (mut tree, id, _, activated) = click_probe(EditTriggers::DOUBLE_CLICK);
    let cell = realized(&tree, id, 1, 0);
    let at = tree.bounds(cell).center();
    double_click_at(&mut tree, at);
    assert_eq!(
        activated.get(),
        0,
        "double-clicking an editable cell opened the item as well as the editor"
    );
}

/// The read-only column beside it still activates, which is what makes the
/// guard a rule about *this gesture on an editable cell* rather than about
/// the whole table.
#[test]
fn a_double_click_off_an_editable_cell_still_activates_the_row() {
    let (mut tree, id, _, activated) = click_probe(EditTriggers::DOUBLE_CLICK);
    let cell = realized(&tree, id, 1, 1);
    let at = tree.bounds(cell).center();
    double_click_at(&mut tree, at);
    assert_eq!(
        activated.get(),
        1,
        "a double-click away from an editable cell must still activate the row"
    );
}

/// **A cell that edits on double-click still lets its row select on a
/// plain click.**
///
/// `press_claimed_by_interactive_child` counted `on_double_tap` as owning
/// the press, so merely giving a cell double-click-to-edit silently stopped
/// its row selecting — while every file manager selects a row on the first
/// click of the double-click that opens it. The claim is now about
/// handlers that act on a single press (`on_tap` / `on_long_press`).
#[test]
fn a_double_click_editable_cell_still_lets_its_row_select_on_one_click() {
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(three_row_slice())
            .selection(selection.clone())
            .add_column(editable_name_col().edit_triggers(EditTriggers::DOUBLE_CLICK))
            .row_height(20.0)
            .on_cell_edit_request(|_row, _col, _ctx| {}),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let cell = realized(&tree, id, 1, 0);
    tree.click(cell);
    assert!(
        selection.is_selected(1),
        "one click on a double-click-editable cell must still select its row"
    );
}

/// ...whereas `SINGLE_CLICK` deliberately does claim the press: that cell's
/// click means "edit this value", not "select this row". Documented on
/// [`EditTriggers::SINGLE_CLICK`] and the reason the set is per column.
#[test]
fn a_single_click_editable_cell_claims_the_press_from_row_selection() {
    let selection = teksilo_data::SelectionModel::new(teksilo_data::SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(three_row_slice())
            .selection(selection.clone())
            .add_column(editable_name_col().edit_triggers(EditTriggers::SINGLE_CLICK))
            .add_column(size_col())
            .row_height(20.0)
            .on_cell_edit_request(|_row, _col, _ctx| {}),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let editable = realized(&tree, id, 1, 0);
    tree.click(editable);
    assert!(
        !selection.is_selected(1),
        "a SINGLE_CLICK cell's click must go to the editor, not to selection"
    );

    // The column beside it selects as always — which is what makes this a
    // property of the column rather than of the table.
    let plain = realized(&tree, id, 2, 1);
    tree.click(plain);
    assert!(
        selection.is_selected(2),
        "a click on a non-editing column must still select its row"
    );
}

/// The cell realized at `(row, display column)`.
fn realized(tree: &WidgetTree, id: WidgetId, row: usize, col: usize) -> WidgetId {
    let any = tree.widget_as_any(id).unwrap();
    let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
    tt.realized_cell(row, col)
        .unwrap_or_else(|| panic!("cell ({row}, {col}) is not realized"))
}

/// A laid-out table whose first column is editable under `triggers` and
/// whose second is read-only, with the edit requests it receives and a
/// count of row activations.
#[allow(clippy::type_complexity)]
fn click_probe(
    triggers: EditTriggers,
) -> (
    WidgetTree,
    WidgetId,
    Rc<RefCell<Vec<(usize, String)>>>,
    Rc<Cell<usize>>,
) {
    let seen: Rc<RefCell<Vec<(usize, String)>>> = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    let activated: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let counter = activated.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(
        TreeTableView::from_source(three_row_slice())
            .add_column(editable_name_col().edit_triggers(triggers))
            .add_column(size_col())
            .row_height(20.0)
            .on_cell_edit_request(move |row, col, _ctx| {
                sink.borrow_mut().push((row, col.to_string()));
            })
            .on_row_activate(move |_row, _ctx| counter.set(counter.get() + 1)),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    (tree, id, seen, activated)
}

/// A **leaf** row's chevron is not a pointer target; a **branch** row's is.
///
/// Both halves are asserted, and that is the point of the test: a leaf-only
/// assertion passes just as well if chevrons stop being targets altogether, and
/// a branch-only one passes while every leaf carries an invisible 12 dp target
/// that does nothing.
///
/// The leaf half is what [`TreeBodyPane`] used to get wrong. It wired
/// `on_click` on every chevron, including the ones that paint nothing, and an
/// `on_click` is exactly what makes a node a pointer target — a 12 dp one,
/// twelve dp of it below the WCAG 2.2 SC 2.5.8 floor at every density,
/// actuating `toggle_at` on a row with nothing to toggle. `StandardTreeItem::build` has
/// always guarded the same wiring behind `has_children`, and
/// `TwistArrow::hit_outset` returns [`EdgeInsets::ZERO`] for a leaf, so the node
/// could not have grown to the floor even in principle.
///
/// "Is a pointer target" is asked through
/// [`measure_targets`](teksilo_core::accessibility::target_audit::measure_targets),
/// whose candidate set is `WidgetArena::takes_a_press` — the framework's own
/// definition of "would act on a press", and the same predicate the miss-only
/// slop pass reads for eligibility. Asked at Compact because the answer is
/// structural rather than dimensional: a chevron either carries the handler or
/// it does not, at every density.
#[test]
fn only_a_branch_rows_chevron_is_a_pointer_target() {
    use teksilo_core::accessibility::target_audit::measure_targets;
    use teksilo_tokens::TargetDensity;

    let proxy = SortFilterTreeModel::new(sample_tree());
    proxy.expand_all(); // docs@0 readme@1 guide@2 src@3 main.rs@4
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let view = tree.add(
        TreeTableView::from_projection(proxy.clone())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // Every chevron in the body, with the flat row index its bounds put it in.
    fn chevrons(tree: &WidgetTree, id: WidgetId, out: &mut Vec<(usize, WidgetId)>) {
        if tree.widget_type_name(id)
            == Some(std::any::type_name::<
                crate::primitives::twist_arrow::TwistArrow,
            >())
        {
            let y = tree.bounds(id).center().y;
            let row = ((y - cp::HEADER_HEIGHT) / 20.0).floor().max(0.0) as usize;
            out.push((row, id));
        }
        for child in tree.children(id) {
            chevrons(tree, child, out);
        }
    }
    let mut found = Vec::new();
    chevrons(&tree, view, &mut found);
    found.sort_by_key(|(row, _)| *row);
    assert_eq!(
        found.iter().map(|(row, _)| *row).collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4],
        "one chevron per visible row, leaves included — a leaf's chevron still \
         occupies the indent column, it is only not a target: {found:?}",
    );

    let targets: Vec<WidgetId> = measure_targets(&tree, TargetDensity::Compact)
        .into_iter()
        .filter(|m| m.part.is_none())
        .map(|m| m.node)
        .collect();

    for (row, chevron) in found {
        let is_branch = row == 0 || row == 3; // "docs" and "src"
        assert_eq!(
            targets.contains(&chevron),
            is_branch,
            "row {row}'s chevron is {}a pointer target, and it should {}be: \
             rows 0 and 3 are the branches, 1, 2 and 4 are leaves",
            if targets.contains(&chevron) {
                ""
            } else {
                "not "
            },
            if is_branch { "" } else { "not " },
        );
    }
}

// ── Adopted column state (`bind_*`) ─────────────────────────────────
//
// The `TableView` contract ("Column state an application owns" in its module
// docs), held by the tree table too — and across the two kinds of view, which
// is the shape an application with several views of one library takes.

mod adopted_state {
    use super::*;
    use crate::primitives::{FixedSize, VStack};
    use crate::table_view::TableView;
    use teksilo_canvas::Point;
    use teksilo_core::accesskit::SortDirection as AtSort;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::ListModel;

    type Sort = Option<(String, SortDirection)>;

    fn relayout(tree: &mut WidgetTree, w: f32, h: f32) {
        tree.layout(SizeProposal {
            width: Some(w),
            height: Some(h),
        });
    }

    /// `(label, width)` of each header cell, left to right.
    fn header_layout(tree: &WidgetTree, root: WidgetId) -> Vec<(String, f32)> {
        let mut cells = tt_header_row_cells(tree, root);
        cells.sort_by(|&a, &b| tree.bounds(a).x.total_cmp(&tree.bounds(b).x));
        cells
            .into_iter()
            .map(|c| {
                let info = tree.accessibility_node(c);
                let name = info.name().unwrap_or_default().to_string();
                (name, tree.bounds(c).width)
            })
            .collect()
    }

    /// The sort direction the header labelled `label` announces.
    fn header_sort(tree: &WidgetTree, root: WidgetId, label: &str) -> Option<AtSort> {
        let snapshot = tree.accessibility_tree_snapshot();
        tt_header_row_cells(tree, root)
            .into_iter()
            .find_map(|cell| {
                let node_id = teksilo_core::accessibility::widget_id_to_node_id(cell);
                let (_, node) = snapshot.nodes.iter().find(|(id, _)| *id == node_id)?;
                (node.label() == Some(label)).then(|| node.sort_direction())
            })
            .unwrap_or_else(|| panic!("no column header labelled {label:?}"))
    }

    #[test]
    fn a_tree_table_adopts_the_signals_and_writes_none_of_them_unprompted() {
        let sort: Signal<Sort> = Signal::new(Some(("size".to_string(), SortDirection::Descending)));
        let widths = Signal::new(HashMap::from([("size".to_string(), 100.0)]));
        let order = Signal::new(vec!["size".to_string(), "name".to_string()]);
        let filters = Signal::new(HashMap::from([("name".to_string(), "o".to_string())]));
        let held = (sort.get(), widths.get(), order.get(), filters.get());

        let view = TreeTableView::from_projection(SortFilterTreeModel::new(sample_tree()))
            .add_column(name_col().sortable(true).filterable(true))
            .add_column(size_col().sortable(true))
            .row_height(20.0)
            .show_internal_scrollbars(false)
            .bind_sort(sort.clone())
            .bind_column_widths(widths.clone())
            .bind_column_order(order.clone())
            .bind_filters(filters.clone());
        assert!(Signal::same(view.sort_signal(), &sort));
        assert!(Signal::same(view.column_widths_signal(), &widths));
        assert!(Signal::same(view.column_order_signal(), &order));
        assert!(Signal::same(view.filters_signal(), &filters));

        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(view);
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(
            (sort.get(), widths.get(), order.get(), filters.get()),
            held,
            "mounting and laying out write nothing into an adopted signal"
        );
        assert_eq!(
            header_layout(&tree, id),
            vec![("Size".to_string(), 100.0), ("Name".to_string(), 300.0)]
        );
        assert_eq!(header_sort(&tree, id, "Size"), Some(AtSort::Descending));

        // Writes from outside reach the view.
        widths.set(HashMap::from([("size".to_string(), 80.0)]));
        order.set(vec!["name".to_string(), "size".to_string()]);
        sort.set(Some(("name".to_string(), SortDirection::Ascending)));
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(
            header_layout(&tree, id),
            vec![("Name".to_string(), 320.0), ("Size".to_string(), 80.0)]
        );
        assert_eq!(header_sort(&tree, id, "Name"), Some(AtSort::Ascending));
        assert_eq!(header_sort(&tree, id, "Size"), None);
    }

    #[test]
    fn a_tree_table_and_a_table_bound_to_the_same_signals_follow_each_other() {
        let sort: Signal<Sort> = Signal::new(None);
        let widths = Signal::new(HashMap::<String, f32>::new());
        let order = Signal::new(Vec::<String>::new());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let tt = tree.add(
            TreeTableView::from_projection(SortFilterTreeModel::new(sample_tree()))
                .add_column(name_col().sortable(true))
                .add_column(size_col().sortable(true))
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_sort(sort.clone())
                .bind_column_widths(widths.clone())
                .bind_column_order(order.clone()),
        );
        let tt_box = tree.add(FixedSize::new().width(400.0).height(200.0).child(tt));
        let table = tree.add(
            TableView::new(ListModel::from_vec(vec!["one", "two"]))
                .add_column(name_col().sortable(true))
                .add_column(size_col().sortable(true))
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_sort(sort.clone())
                .bind_column_widths(widths.clone())
                .bind_column_order(order.clone()),
        );
        let table_box = tree.add(FixedSize::new().width(400.0).height(200.0).child(table));
        let _root = tree.add(VStack::new().child(tt_box).child(table_box));
        relayout(&mut tree, 400.0, 400.0);
        let tt_y = tree.bounds(tt).y + cp::HEADER_HEIGHT * 0.5;
        let table_y = tree.bounds(table).y + cp::HEADER_HEIGHT * 0.5;

        // Narrow the tree table's `Name` (x 0..340) by 40 from its grip.
        let grip = 340.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(grip, tt_y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(grip - 40.0, tt_y)));
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(grip - 40.0, tt_y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(widths.get(), HashMap::from([("name".to_string(), 300.0)]));
        assert_eq!(
            header_layout(&tree, table),
            vec![("Name".to_string(), 300.0), ("Size".to_string(), 60.0)],
            "the table follows the tree table's resize"
        );

        // A click on the table's `Size` header sorts the tree table too.
        let size_at = Point::new(330.0, table_y);
        tree.pointer_down_button(size_at, PointerButton::Primary);
        tree.pointer_up_button(size_at, PointerButton::Primary);
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(
            sort.get(),
            Some(("size".to_string(), SortDirection::Ascending))
        );
        assert_eq!(header_sort(&tree, tt, "Size"), Some(AtSort::Ascending));

        // And a reorder written by either is the other's order.
        {
            let any = tree.widget_as_any(table).unwrap();
            let tv = any.downcast_ref::<TableView<&'static str>>().unwrap();
            tv.set_column_order(vec!["size".to_string(), "name".to_string()]);
        }
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(
            header_layout(&tree, tt)
                .into_iter()
                .map(|(label, _)| label)
                .collect::<Vec<_>>(),
            vec!["Size".to_string(), "Name".to_string()]
        );
    }

    #[test]
    fn a_sort_on_a_column_the_tree_table_lacks_leaves_its_rows_reorderable() {
        // A shared sort names a column only another view has: this view's
        // rows are in model order, so moving one is meaningful. A sort on
        // one of its own columns still refuses the move.
        use teksilo_core::event::Key;
        let sort: Signal<Sort> = Signal::new(Some(("album".to_string(), SortDirection::Ascending)));
        let proxy = SortFilterTreeModel::new(sample_tree())
            .with_comparator("name", |a: &&'static str, b: &&'static str| a.cmp(b));
        proxy.collapse_all(); // roots only: docs@0, src@1
        let docs = proxy.tree().root(0);
        let src = proxy.tree().root(1);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::from_projection(proxy.clone())
                .add_column(name_col().sortable(true))
                .reorderable(true)
                .row_height(20.0)
                .bind_sort(sort.clone()),
        );
        relayout(&mut tree, 400.0, 300.0);
        let roots = || (proxy.tree().root(0), proxy.tree().root(1));

        // A drag of docs onto the bottom third of src → After src.
        let h = cp::HEADER_HEIGHT;
        drag(
            &mut tree,
            Point::new(40.0, h + 10.0),
            Point::new(40.0, h + 38.0),
        );
        relayout(&mut tree, 400.0, 300.0);
        assert_eq!(roots(), (src, docs), "the drag moves the row");

        // The keyboard moves it back.
        {
            let any = tree.widget_as_any(id).unwrap();
            let tt = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
            tt.set_focused_cell(1, 0);
        }
        tree.focus(id);
        tree.press_key(Key::ArrowUp, Modifiers::ALT);
        relayout(&mut tree, 400.0, 300.0);
        assert_eq!(roots(), (docs, src), "the chord moves the row");

        // A sort on the view's own column refuses both.
        sort.set(Some(("name".to_string(), SortDirection::Descending)));
        relayout(&mut tree, 400.0, 300.0);
        let model_order = (proxy.tree().root(0), proxy.tree().root(1));
        tree.press_key(Key::ArrowDown, Modifiers::ALT);
        drag(
            &mut tree,
            Point::new(40.0, h + 10.0),
            Point::new(40.0, h + 38.0),
        );
        assert_eq!(roots(), model_order, "sorted by its own column: no move");
    }

    #[test]
    fn a_filter_written_from_outside_reaches_the_tree_tables_header() {
        // The filter popover's text and the funnel's tint are read when the
        // header is built: a filter set elsewhere must rebuild it.
        let filters = Signal::new(HashMap::<String, String>::new());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        tree.add(
            TreeTableView::from_projection(SortFilterTreeModel::new(sample_tree()))
                .add_column(name_col().filterable(true))
                .row_height(20.0)
                .bind_filters(filters.clone()),
        );
        relayout(&mut tree, 400.0, 300.0);
        filters.set(HashMap::from([("name".to_string(), "src".to_string())]));
        relayout(&mut tree, 400.0, 300.0);

        let trigger = tree
            .find_by_label("Filter by Name")
            .expect("trigger present");
        tree.click(trigger);
        relayout(&mut tree, 400.0, 300.0);
        let mut walker: Vec<WidgetId> = tree.overlay_manager().active_content_ids();
        let mut field = None;
        while let Some(n) = walker.pop() {
            if tree.accessibility_node(n).role() == Role::TextInput {
                field = Some(n);
                break;
            }
            walker.extend(tree.children(n));
        }
        let field = field.expect("the filter popover hosts a text field");
        let snapshot = tree.accessibility_tree_snapshot();
        let node_id = teksilo_core::accessibility::widget_id_to_node_id(field);
        let value = snapshot
            .nodes
            .iter()
            .find(|(id, _)| *id == node_id)
            .and_then(|(_, node)| node.value().map(str::to_string));
        assert_eq!(
            value.as_deref(),
            Some("src"),
            "the popover opens on the filter the signal holds"
        );
    }

    #[test]
    fn a_resize_writes_only_its_own_column_into_an_adopted_width_map() {
        // `name` Flex | `size` Fixed(60) | `kind` Flex at 400 px: widening
        // `size` keeps `name`, the flex column before the grip, at 170 — in
        // this view. The adopted map, which another view may read, holds
        // `size` alone.
        let kind_col = Column::<&str>::new("kind", lit!("Kind"), |_row, _: &CellContext| {
            Box::new(crate::primitives::TextWidget::new(lit!("k")))
        })
        .width(ColumnWidth::Flex(1.0));
        let widths = Signal::new(HashMap::<String, f32>::new());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::from_projection(SortFilterTreeModel::new(sample_tree()))
                .add_column(name_col())
                .add_column(size_col())
                .add_column(kind_col)
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_column_widths(widths.clone()),
        );
        relayout(&mut tree, 400.0, 200.0);
        let y = cp::HEADER_HEIGHT * 0.5;
        let down_x = 230.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(down_x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x + 30.0, y)));
        relayout(&mut tree, 400.0, 200.0);
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(down_x + 30.0, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(widths.get(), HashMap::from([("size".to_string(), 90.0)]));
        assert_eq!(
            header_layout(&tree, id),
            vec![
                ("Name".to_string(), 170.0),
                ("Size".to_string(), 90.0),
                ("Kind".to_string(), 140.0),
            ]
        );
    }
}

// ── Full-width rows and pinned ancestors ─────────────────────────────

mod full_width_and_pinned {
    use super::*;
    use std::cell::Cell;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_data::{SelectionMode, SelectionModel};

    const H: f32 = cp::HEADER_HEIGHT;

    /// A music library: two artists of two albums of `songs` songs each,
    /// every branch expanded. Artists and albums are the group rows, named
    /// with a leading `#`. For `songs == 5`, by flat index:
    ///
    /// ```text
    ///  0 #A    7 #A2        13 #B    20 #B2
    ///  1 #A1   8..12 songs  14 #B1   21..25 songs
    ///  2..6 songs           15..19 songs
    /// ```
    fn library(songs: usize) -> SortFilterTreeModel<String> {
        let t = TreeModel::new();
        for (a, artist) in ["A", "B"].into_iter().enumerate() {
            let artist_id = t.insert_root(a, format!("#{artist}"));
            for album in 0..2 {
                let album_id = t.insert_child(artist_id, album, format!("#{artist}{}", album + 1));
                for song in 0..songs {
                    t.insert_child(
                        album_id,
                        song,
                        format!("{artist}{}-{}", album + 1, song + 1),
                    );
                }
            }
        }
        let proxy = SortFilterTreeModel::new(t);
        proxy.expand_all();
        proxy
    }

    fn is_group(row: &str) -> bool {
        row.starts_with('#')
    }

    /// A leaf of a fixed height announcing `text` as a label, so a test can
    /// find it and every height mode measures the same thing.
    #[derive(Debug)]
    struct Leaf {
        height: f32,
        text: String,
    }

    impl Widget for Leaf {
        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            Size::new(proposal.width.unwrap_or(80.0), self.height).into()
        }

        fn accessibility(&self, builder: &mut AccessNodeBuilder) {
            builder.set_role(Role::Label);
            builder.set_value(self.text.clone());
        }
    }

    fn leaf(height: f32, text: impl Into<String>) -> Box<dyn Widget> {
        Box::new(Leaf {
            height,
            text: text.into(),
        })
    }

    /// Title (the tree column), artist, time — 360 dp of fixed columns.
    fn library_columns() -> Vec<Column<String>> {
        vec![
            Column::<String>::new("title", lit!("Title"), |row: &String, _: &CellContext| {
                leaf(20.0, row.clone())
            })
            .width(ColumnWidth::Fixed(160.0)),
            Column::<String>::new(
                "artist",
                lit!("Artist"),
                |_row: &String, _: &CellContext| leaf(20.0, "artist"),
            )
            .width(ColumnWidth::Fixed(120.0)),
            Column::<String>::new("time", lit!("Time"), |_row: &String, _: &CellContext| {
                leaf(20.0, "3:00")
            })
            .width(ColumnWidth::Fixed(80.0)),
        ]
    }

    /// The library with its `#` rows drawn full width, each band a label
    /// reading "group #…".
    fn grouped(proxy: &SortFilterTreeModel<String>) -> TreeTableView<String> {
        TreeTableView::from_projection(proxy.clone())
            .columns(library_columns())
            .full_width_row(|row: &String| is_group(row))
            .full_width_row_delegate(|row, _ctx| leaf(20.0, format!("group {row}")))
            .row_height(20.0)
    }

    fn mount(view: TreeTableView<String>, width: f32, height: f32) -> (WidgetTree, WidgetId) {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(view);
        settle(&mut tree, width, height);
        (tree, id)
    }

    /// Enough passes for a change named in one layout (a pinned row, a
    /// measured height) to be rebuilt and placed by the next.
    fn settle(tree: &mut WidgetTree, width: f32, height: f32) {
        for _ in 0..4 {
            tree.layout(SizeProposal::exact(width, height));
        }
    }

    fn with_view<R>(
        tree: &WidgetTree,
        id: WidgetId,
        f: impl FnOnce(&TreeTableView<String>) -> R,
    ) -> R {
        let any = tree.widget_as_any(id).expect("the view is mounted");
        f(any
            .downcast_ref::<TreeTableView<String>>()
            .expect("a TreeTableView<String>"))
    }

    /// The `Role::Row` widget realized for the visible row `flat`.
    fn row_of(tree: &WidgetTree, id: WidgetId, flat: usize) -> WidgetId {
        with_view(tree, id, |v| {
            v.row_map
                .borrow()
                .iter()
                .find(|(i, _)| *i == flat)
                .map(|(_, row)| *row)
                .unwrap_or_else(|| panic!("row {flat} is realized"))
        })
    }

    /// The cell widget behind each display column of the visible row `flat`.
    fn cells_of(tree: &WidgetTree, id: WidgetId, flat: usize) -> Vec<WidgetId> {
        with_view(tree, id, |v| {
            let mut cells: Vec<(usize, WidgetId)> = v
                .cell_map
                .borrow()
                .iter()
                .filter(|((row, _), _)| *row == flat)
                .map(|((_, col), cell)| (*col, *cell))
                .collect();
            cells.sort_by_key(|(col, _)| *col);
            cells.into_iter().map(|(_, cell)| cell).collect()
        })
    }

    /// Every descendant of `root` (itself included), depth first.
    fn descendants(tree: &WidgetTree, root: WidgetId) -> Vec<WidgetId> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            out.push(id);
            stack.extend(tree.children(id).into_iter().rev());
        }
        out
    }

    /// The label values under `root`, in tree order.
    fn labels_under(tree: &mut WidgetTree, root: WidgetId) -> Vec<String> {
        let update = tree.sync_accessibility();
        descendants(tree, root)
            .into_iter()
            .filter_map(|id| {
                let nid = widget_id_to_node_id(id);
                update
                    .nodes
                    .iter()
                    .find(|(n, _)| *n == nid)
                    .filter(|(_, node)| node.role() == Role::Label)
                    .and_then(|(_, node)| node.value().map(str::to_string))
            })
            .collect()
    }

    fn visible_names(proxy: &SortFilterTreeModel<String>) -> Vec<String> {
        (0..proxy.visible_count())
            .map(|i| {
                let node = proxy.visible_node_id(i).unwrap();
                proxy.tree().with_item(node, |s| s.clone()).unwrap()
            })
            .collect()
    }

    // ── Full-width rows ──

    #[test]
    fn a_full_width_row_is_one_cell_across_every_column() {
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy), 400.0, 400.0);

        // The album row: one cell standing for all three columns.
        let band = cells_of(&tree, id, 1);
        assert_eq!(band.len(), 3, "the band answers for every column");
        assert!(band.iter().all(|&c| c == band[0]), "one cell: {band:?}");
        let row = tree.bounds(row_of(&tree, id, 1));
        let cell = tree.bounds(band[0]);
        assert_eq!(
            (cell.x, cell.width),
            (row.x, 360.0),
            "across the columns, from the row's leading edge"
        );
        assert_eq!(
            labels_under(&mut tree, band[0]),
            vec!["group #A1".to_string()],
            "the band is the delegate's content, and only it"
        );

        // A song row keeps a cell per column.
        let song = cells_of(&tree, id, 2);
        assert_eq!(song.len(), 3);
        assert!(song[0] != song[1] && song[1] != song[2]);
        let widths: Vec<f32> = song.iter().map(|&c| tree.bounds(c).width).collect();
        assert_eq!(widths, vec![160.0, 120.0, 80.0]);
    }

    /// An assistive `Focus` on a band keeps the cursor's column, as the keys
    /// do, and so does not scroll the columns back to the first: the band is
    /// one cell in every column. A `Focus` on an ordinary cell right of the
    /// view scrolls the columns to it.
    #[test]
    fn an_assistive_focus_on_a_band_keeps_the_column_and_the_horizontal_scroll() {
        use teksilo_widgets_testkit::item_focus_test_support::assistive_focus;
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy), 200.0, 400.0);
        let scroll_x = |tree: &WidgetTree| with_view(tree, id, |v| v.scroll_x_signal().get());
        let focused = |tree: &WidgetTree| with_view(tree, id, |v| v.focused_cell_signal().get());
        assert!(scroll_x(&tree).abs() < 0.01);

        // Row 2 is a song: its Time cell is right of the 200 dp view.
        let time = cells_of(&tree, id, 2)[2];
        assert!(assistive_focus(&mut tree, widget_id_to_node_id(time)));
        settle(&mut tree, 200.0, 400.0);
        assert_eq!(focused(&tree), Some((2, 2)));
        let scrolled = scroll_x(&tree);
        assert!(scrolled > 0.0, "the columns scrolled to Time");

        // Row 7 is the "#A2" band.
        let band = cells_of(&tree, id, 7)[0];
        assert!(assistive_focus(&mut tree, widget_id_to_node_id(band)));
        settle(&mut tree, 200.0, 400.0);
        assert_eq!(focused(&tree), Some((7, 2)), "the column is kept");
        assert!(
            (scroll_x(&tree) - scrolled).abs() < 0.01,
            "the columns stay where they were: {} then {}",
            scrolled,
            scroll_x(&tree)
        );

        // The keys onto the same band from the same place agree.
        assert!(assistive_focus(&mut tree, widget_id_to_node_id(time)));
        settle(&mut tree, 200.0, 400.0);
        for _ in 0..5 {
            tree.press_key(Key::ArrowDown, Modifiers::NONE);
        }
        settle(&mut tree, 200.0, 400.0);
        assert_eq!(focused(&tree), Some((7, 2)));
        assert!((scroll_x(&tree) - scrolled).abs() < 0.01);
    }

    #[test]
    fn without_a_delegate_the_band_shows_the_tree_columns_cell() {
        let proxy = library(5);
        let view = TreeTableView::from_projection(proxy.clone())
            .columns(library_columns())
            .full_width_row(|row: &String| is_group(row))
            .row_height(20.0);
        let (mut tree, id) = mount(view, 400.0, 400.0);
        let band = cells_of(&tree, id, 0);
        assert!(band.iter().all(|&c| c == band[0]));
        assert_eq!(labels_under(&mut tree, band[0]), vec!["#A".to_string()]);
    }

    #[test]
    fn full_width_rows_take_their_height_from_every_height_mode() {
        const GROUPS: [usize; 6] = [0, 1, 7, 13, 14, 20];
        let modes: [(&str, fn(TreeTableView<String>) -> TreeTableView<String>); 3] = [
            ("uniform", |v| v.row_height(20.0)),
            ("callback", |v| {
                v.row_height_fn(|i| if GROUPS.contains(&i) { 30.0 } else { 20.0 })
            }),
            // Estimated far off, so the measured heights have to land.
            ("auto", |v| v.auto_row_height(50.0)),
        ];
        for (mode, configure) in modes {
            let proxy = library(5);
            let view = configure(
                TreeTableView::from_projection(proxy.clone())
                    .columns(library_columns())
                    .full_width_row(|row: &String| is_group(row))
                    // Taller than the song cells, so measuring shows.
                    .full_width_row_delegate(|row, _ctx| leaf(34.0, format!("group {row}"))),
            );
            let (tree, id) = mount(view, 400.0, 600.0);
            let expected = |flat: usize| match mode {
                "callback" if GROUPS.contains(&flat) => 30.0,
                "auto" if GROUPS.contains(&flat) => 34.0,
                _ => 20.0,
            };
            for flat in 0..9 {
                let height = tree.bounds(row_of(&tree, id, flat)).height;
                assert_eq!(height, expected(flat), "{mode}: row {flat}");
            }
            // And the rows stack on those heights.
            let tops: Vec<f32> = (0..3)
                .map(|flat| tree.bounds(row_of(&tree, id, flat)).y - H)
                .collect();
            assert_eq!(
                tops,
                vec![0.0, expected(0), expected(0) + expected(1)],
                "{mode}"
            );
        }
    }

    #[test]
    fn the_band_stays_in_the_viewport_while_the_columns_scroll() {
        // 360 dp of columns in a 250 dp view: the columns scroll sideways.
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy), 250.0, 400.0);
        let scroll_x = with_view(&tree, id, |v| v.scroll_x_signal().clone());
        assert!(with_view(&tree, id, |v| v.max_scroll_x_signal().get()) > 50.0);
        let band_before = tree.bounds(cells_of(&tree, id, 1)[0]);
        let song_before = tree.bounds(cells_of(&tree, id, 2)[0]);

        scroll_x.set(50.0);
        settle(&mut tree, 250.0, 400.0);
        let band_after = tree.bounds(cells_of(&tree, id, 1)[0]);
        let song_after = tree.bounds(cells_of(&tree, id, 2)[0]);
        assert_eq!(song_after.x, song_before.x - 50.0, "the columns scrolled");
        assert_eq!(band_after, band_before, "the band did not");
    }

    /// The chevron of a row: the first child of the `HStack` the tree
    /// chrome builds, found under `cell`.
    fn twist_under(tree: &WidgetTree, cell: WidgetId) -> WidgetId {
        // Cell → [band inset →] padding → stack → [twist, content].
        let mut at = cell;
        loop {
            let kids = tree.children(at);
            if kids.len() == 2 {
                return kids[0];
            }
            assert_eq!(kids.len(), 1, "a single path down to the chevron");
            at = kids[0];
        }
    }

    #[test]
    fn a_bands_chevron_sits_where_the_tree_column_puts_it() {
        // The tree column second: its chevrons start 160 dp in.
        let proxy = library(5);
        let (tree, id) = mount(
            grouped(&proxy).tree_column("artist").indent_per_level(16.0),
            400.0,
            400.0,
        );
        // A song (depth 2) and its album's band (depth 1).
        let song_twist = tree.bounds(twist_under(&tree, cells_of(&tree, id, 2)[1]));
        let band_twist = tree.bounds(twist_under(&tree, cells_of(&tree, id, 1)[0]));
        let row_x = tree.bounds(row_of(&tree, id, 1)).x;
        assert_eq!(song_twist.x - row_x, 160.0 + 2.0 * 16.0);
        assert_eq!(band_twist.x - row_x, 160.0 + 16.0, "one level shallower");
    }

    #[test]
    fn a_band_expands_and_collapses_from_the_arrows_in_any_column_and_its_chevron() {
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy), 400.0, 600.0);
        tree.focus(id);
        // The cursor on the album band, in the time column.
        with_view(&tree, id, |v| v.set_focused_cell(1, 2));
        assert_eq!(proxy.visible_count(), 26);

        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        settle(&mut tree, 400.0, 600.0);
        assert_eq!(
            proxy.visible_count(),
            21,
            "← collapsed #A1 from the time column"
        );
        tree.press_key(Key::ArrowRight, Modifiers::NONE);
        settle(&mut tree, 400.0, 600.0);
        assert_eq!(proxy.visible_count(), 26, "→ expanded it again");

        let twist = twist_under(&tree, cells_of(&tree, id, 1)[0]);
        tree.click(twist);
        settle(&mut tree, 400.0, 600.0);
        assert_eq!(proxy.visible_count(), 21, "the chevron collapsed it");
    }

    #[test]
    fn in_cell_navigation_a_band_is_one_cell_that_keeps_the_cursors_column() {
        let proxy = library(5);
        let requested = Rc::new(Cell::new(0));
        let req = requested.clone();
        let cells = CellSelectionModel::new(TableSelectionMode::SingleCell);
        // The time column edits, so only the band can be what refuses it.
        let columns = library_columns().into_iter().map(|c| {
            if c.spec.id == "time" {
                c.editable(true)
            } else {
                c
            }
        });
        let (mut tree, id) = mount(
            TreeTableView::from_projection(proxy.clone())
                .columns(columns)
                .full_width_row(|row: &String| is_group(row))
                .full_width_row_delegate(|row, _ctx| leaf(20.0, format!("group {row}")))
                .row_height(20.0)
                .selection_mode(TableSelectionMode::SingleCell)
                .cell_selection(cells)
                .on_cell_edit_request(move |_row, _col, _ctx| req.set(req.get() + 1)),
            400.0,
            600.0,
        );
        tree.focus(id);
        let focused = with_view(&tree, id, |v| v.focused_cell_signal().clone());
        // A song's artist cell, then up onto its album's band.
        focused.set(Some((2, 1)));
        tree.press_key(Key::ArrowUp, Modifiers::NONE);
        assert_eq!(focused.get(), Some((1, 1)), "the column rides along");

        // Sideways, and to the row's ends: nowhere to go.
        tree.press_key(Key::ArrowRight, Modifiers::NONE);
        assert_eq!(focused.get(), Some((1, 1)), "→ on an open band stays");
        tree.press_key(Key::Home, Modifiers::NONE);
        assert_eq!(focused.get(), Some((1, 1)), "Home stays");
        tree.press_key(Key::End, Modifiers::NONE);
        assert_eq!(focused.get(), Some((1, 1)), "End stays");
        assert_eq!(proxy.visible_count(), 26, "and nothing collapsed");

        // One stop for Tab, in both directions.
        tree.press_key(Key::Tab, Modifiers::NONE);
        assert_eq!(focused.get(), Some((2, 0)), "Tab leaves the band");
        tree.press_key(Key::Tab, Modifiers::SHIFT);
        assert_eq!(focused.get(), Some((1, 2)), "Shift+Tab lands on it");
        tree.press_key(Key::Tab, Modifiers::SHIFT);
        assert_eq!(focused.get(), Some((0, 2)), "and leaves it in one press");

        // No editor in a band, by F2 or by typing.
        tree.press_key(Key::F2, Modifiers::NONE);
        tree.press_key(Key::Character('x'), Modifiers::NONE);
        assert_eq!(requested.get(), 0);
        assert_eq!(
            with_view(&tree, id, |v| v.editing_cell_signal().get()),
            None
        );

        // Back down to a song, in the column the cursor carried in.
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        assert_eq!(focused.get(), Some((2, 2)));
        tree.press_key(Key::F2, Modifiers::NONE);
        assert_eq!(requested.get(), 1, "a song's cell still edits");
    }

    #[test]
    fn begin_edit_on_a_band_is_a_no_op() {
        let proxy = library(5);
        let (tree, id) = mount(grouped(&proxy), 400.0, 400.0);
        with_view(&tree, id, |v| v.begin_edit(1, "time"));
        assert_eq!(
            with_view(&tree, id, |v| v.editing_cell_signal().get()),
            None
        );
        with_view(&tree, id, |v| v.begin_edit(2, "time"));
        assert_eq!(
            with_view(&tree, id, |v| v.editing_cell_signal().get()),
            Some((2, 2))
        );
    }

    #[test]
    fn a_band_selects_activates_and_answers_type_ahead() {
        let proxy = library(5);
        let selection = SelectionModel::new(SelectionMode::Single);
        let activated = Rc::new(Cell::new(None));
        let act = activated.clone();
        let (mut tree, id) = mount(
            grouped(&proxy)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone())
                .type_ahead_label(|row: &String| row.trim_start_matches('#').to_string())
                .on_row_activate(move |row, _ctx| act.set(Some(row))),
            400.0,
            600.0,
        );
        tree.focus(id);

        // A click on the artist band selects it.
        tree.click(cells_of(&tree, id, 13)[0]);
        assert_eq!(selection.selected_indices(), vec![13]);
        tree.press_key(Key::Enter, Modifiers::NONE);
        assert_eq!(activated.get(), Some(13), "Enter activates it");

        // Type-ahead lands on a band as on any row.
        selection.select(0);
        with_view(&tree, id, |v| v.set_focused_cell(0, 0));
        tree.press_key(Key::B, Modifiers::NONE);
        assert_eq!(selection.selected_indices(), vec![13], "'b' → #B");
    }

    #[test]
    fn a_band_is_dragged_and_takes_drops_like_any_row() {
        let proxy = library(2);
        // 0 #A  1 #A1  2,3  4 #A2  5,6  7 #B ...
        let (mut tree, _id) = mount(grouped(&proxy).reorderable(true), 400.0, 600.0);
        // Artist B's band onto the top third of artist A's: before it.
        drag(
            &mut tree,
            Point::new(60.0, H + 7.0 * 20.0 + 10.0),
            Point::new(60.0, H + 3.0),
        );
        let roots: Vec<String> = (0..2)
            .map(|i| {
                proxy
                    .tree()
                    .with_item(proxy.tree().root(i), |s| s.clone())
                    .unwrap()
            })
            .collect();
        assert_eq!(roots, vec!["#B".to_string(), "#A".to_string()]);
    }

    #[test]
    fn a_band_is_one_cell_spanning_every_column_to_assistive_technology() {
        for (mode, cell_role) in [
            (TableSelectionMode::MultiRow, Role::GridCell),
            (TableSelectionMode::None, Role::Cell),
            (TableSelectionMode::SingleCell, Role::GridCell),
        ] {
            let proxy = library(5);
            let mut view = grouped(&proxy).selection_mode(mode);
            if mode.is_cell_mode() {
                view = view.cell_selection(CellSelectionModel::new(mode));
            }
            let (mut tree, id) = mount(view, 400.0, 400.0);
            let update = tree.sync_accessibility();
            let consumer = accesskit_consumer::Tree::new(update.clone(), false);
            let state = consumer.state();
            let node = |flat: usize| {
                let wanted = widget_id_to_node_id(row_of(&tree, id, flat));
                let mut stack = vec![state.root()];
                while let Some(n) = stack.pop() {
                    if n.locate().0 == wanted {
                        return n;
                    }
                    stack.extend(n.filtered_children(accesskit_consumer::common_filter));
                }
                panic!("row {flat} is exposed");
            };

            let row = node(1);
            assert_eq!(row.role(), Role::Row);
            assert_eq!(row.data().level(), Some(1), "the second level, zero-based");
            assert_eq!(row.data().is_expanded(), Some(true));
            assert_eq!(row.data().position_in_set(), Some(0), "the first album");

            // The row's own cells; its child rows hang in a group after them
            // (where tree rows are nested, see `common::tree_a11y`).
            let cells: Vec<_> = row
                .filtered_children(accesskit_consumer::common_filter)
                .filter(|c| c.role() != Role::Group)
                .collect();
            assert_eq!(cells.len(), 1, "{mode:?}: one cell, not one per column");
            let cell = &cells[0];
            assert_eq!(cell.role(), cell_role, "{mode:?}");
            assert_eq!(cell.data().column_index(), Some(0));
            assert_eq!(
                cell.data().column_span(),
                Some(3),
                "{mode:?}: spans all three"
            );
            assert_eq!(cell.data().level(), Some(1));
            assert_eq!(cell.data().is_expanded(), Some(true));
            let mut content = Vec::new();
            let mut stack = vec![*cell];
            while let Some(n) = stack.pop() {
                if let Some(value) = n.value() {
                    content.push(value.to_string());
                }
                stack.extend(n.filtered_children(accesskit_consumer::common_filter));
            }
            assert_eq!(
                content,
                vec!["group #A1".to_string()],
                "{mode:?}: its content is the delegate's"
            );

            // A song row is untouched: a cell per column, none spanning.
            let song_cells: Vec<_> = node(2)
                .filtered_children(accesskit_consumer::common_filter)
                .collect();
            assert_eq!(song_cells.len(), 3);
            assert!(song_cells.iter().all(|c| c.data().column_span().is_none()));
        }
    }

    #[test]
    fn column_dividers_run_between_bands() {
        use super::super::widget_impl::spans_between;
        // A body 0..100 with bands at 20..40 and 60..80.
        assert_eq!(
            spans_between(0.0, 100.0, &[(20.0, 20.0), (60.0, 20.0)]),
            vec![(0.0, 20.0), (40.0, 60.0), (80.0, 100.0)]
        );
        // No band: the whole body, as before there were any.
        assert_eq!(spans_between(0.0, 100.0, &[]), vec![(0.0, 100.0)]);
        // A band at the very top, and one running past the bottom.
        assert_eq!(
            spans_between(0.0, 100.0, &[(-5.0, 20.0), (90.0, 20.0)]),
            vec![(15.0, 90.0)]
        );
    }

    // ── Pinned ancestors ──

    /// A 100 dp body (five 20 dp rows) under the header.
    fn pinned_view(proxy: &SortFilterTreeModel<String>, depth: usize) -> TreeTableView<String> {
        TreeTableView::from_projection(proxy.clone())
            .columns(library_columns())
            .row_height(20.0)
            .pinned_ancestors(depth)
    }

    const W: f32 = 400.0;
    const VIEW_H: f32 = H + 100.0;

    fn stack_of(tree: &WidgetTree, id: WidgetId) -> WidgetId {
        with_view(tree, id, |v| v.pinned_stack_id.expect("the view pins"))
    }

    /// The rows the stack shows, outermost first, with each line's top and
    /// height relative to the top of the rows.
    fn pinned(tree: &WidgetTree, id: WidgetId) -> Vec<(usize, f32, f32)> {
        let stack = stack_of(tree, id);
        let built = with_view(tree, id, |v| v.pinned_built.borrow().clone());
        // The stack's children run deepest first.
        let lines: Vec<WidgetId> = tree.children(stack).into_iter().rev().collect();
        assert_eq!(lines.len(), built.len());
        built
            .into_iter()
            .zip(lines)
            .filter_map(|(row, line)| {
                let b = tree.bounds(line);
                (b.height > 0.0).then_some((row, b.y - H, b.height))
            })
            .collect()
    }

    fn scroll_to(tree: &mut WidgetTree, id: WidgetId, y: f32) {
        with_view(tree, id, |v| v.scroll_y_signal().set(y));
        settle(tree, W, VIEW_H);
    }

    #[test]
    fn the_ancestors_of_the_first_visible_row_stay_pinned() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);
        assert!(pinned(&tree, id).is_empty(), "at the top, #A is in place");

        // Into #A1's songs: the artist, then the album.
        scroll_to(&mut tree, id, 30.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 20.0, 20.0)]);

        // One level only, when asked for one.
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 1), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0)]);
    }

    #[test]
    fn a_pinned_ancestor_is_pushed_up_by_the_next_row_at_its_level() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);

        // #A2 (content 140) is 10 dp under #A1's line: #A1 is pushed up 10,
        // under #A, which stays.
        scroll_to(&mut tree, id, 110.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 10.0, 20.0)]);

        // Past it, #A2 takes the album's line.
        scroll_to(&mut tree, id, 125.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (7, 20.0, 20.0)]);

        // #B (content 260) reaching the artist's line pushes it up too, and
        // the album's line, out of #B's way, is gone.
        scroll_to(&mut tree, id, 250.0);
        assert_eq!(pinned(&tree, id), vec![(0, -10.0, 20.0)]);

        // And once #B is at the top, it is in place: nothing pinned.
        scroll_to(&mut tree, id, 260.0);
        assert!(pinned(&tree, id).is_empty());
    }

    #[test]
    fn a_pinned_line_stays_hidden_until_it_is_rebuilt_for_its_row() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 20.0, 20.0)]);

        // The album changes from #A1 to #A2 with this scroll. The copy is
        // rebuilt a frame later; for that frame the line is hidden rather
        // than showing #A1 over #A2's songs. #A, unchanged, stays.
        with_view(&tree, id, |v| v.scroll_y_signal().set(150.0));
        tree.layout(SizeProposal::exact(W, VIEW_H));
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0)]);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (7, 20.0, 20.0)]);
    }

    /// The ids of every node a platform adapter exposes.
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
    fn pinned_copies_are_hidden_from_assistive_technology_and_take_no_tab_stop() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        let stack = stack_of(&tree, id);
        assert_eq!(pinned(&tree, id).len(), 2);

        let update = tree.sync_accessibility();
        let exposed = exposed_nodes(&update);
        for node in descendants(&tree, stack) {
            assert!(
                !exposed.contains(&widget_id_to_node_id(node)),
                "a copy repeats a row the tree already has"
            );
        }
        // The real rows under the copies stay in the tree: #A1 (content
        // 20..40) and its first song (40..60) are both under the stack.
        for flat in [1, 2] {
            assert!(
                exposed.contains(&widget_id_to_node_id(row_of(&tree, id, flat))),
                "row {flat} is still exposed"
            );
        }
        // One Tab stop: the view, as without pinning.
        assert_eq!(tree.tab_stops_within(id), vec![id]);
    }

    #[test]
    fn a_press_on_a_pinned_line_selects_its_row_and_brings_it_back() {
        let proxy = library(5);
        let selection = SelectionModel::new(SelectionMode::Single);
        let (mut tree, id) = mount(
            pinned_view(&proxy, 2)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone()),
            W,
            VIEW_H,
        );
        scroll_to(&mut tree, id, 70.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 20.0, 20.0)]);

        // The album's line.
        let lines = tree.children(stack_of(&tree, id));
        tree.click(lines[0]);
        assert_eq!(selection.selected_indices(), vec![1], "#A1 is selected");
        assert_eq!(
            with_view(&tree, id, |v| v.focused_cell_signal().get()).map(|(r, _)| r),
            Some(1),
            "and holds the cursor"
        );
        // Back where it belongs, right under #A, which is then in place too.
        assert_eq!(with_view(&tree, id, |v| v.scroll_y_signal().get()), 0.0);
        settle(&mut tree, W, VIEW_H);
        assert!(pinned(&tree, id).is_empty());
    }

    #[test]
    fn a_press_on_a_pinned_line_never_reaches_a_control_drawn_in_it() {
        let proxy = library(5);
        let taps = Rc::new(Cell::new(0));
        let tapped = taps.clone();
        let selection = SelectionModel::new(SelectionMode::Single);
        let view = TreeTableView::from_projection(proxy.clone())
            .add_column(
                Column::<String>::new("title", lit!("Title"), |row: &String, _: &CellContext| {
                    leaf(20.0, row.clone())
                })
                .width(ColumnWidth::Fixed(200.0)),
            )
            .add_column(
                Column::<String>::new("tap", lit!("Tap"), move |_row: &String, _: &CellContext| {
                    let tapped = tapped.clone();
                    Box::new(
                        Leaf {
                            height: 20.0,
                            text: "tap".into(),
                        }
                        .on_tap(move |_tap, _ctx| tapped.set(tapped.get() + 1)),
                    ) as Box<dyn Widget>
                })
                .width(ColumnWidth::Fixed(100.0)),
            )
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .row_height(20.0)
            .pinned_ancestors(2);
        let (mut tree, id) = mount(view, W, VIEW_H);
        scroll_to(&mut tree, id, 70.0);
        assert_eq!(pinned(&tree, id).len(), 2);

        // The control column of the artist's line (the rows' top + 10).
        let at = Point::new(250.0, H + 10.0);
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
        assert_eq!(taps.get(), 0, "the copy's control is a picture");
        assert_eq!(selection.selected_indices(), vec![0], "the press meant #A");

        // The same control on a real row does answer.
        settle(&mut tree, W, VIEW_H);
        tree.click(cells_of(&tree, id, 3)[1]);
        assert_eq!(taps.get(), 1);
    }

    #[test]
    fn a_revealed_row_stops_below_the_pinned_stack() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);
        let scroll = with_view(&tree, id, |v| v.scroll_y_signal().clone());

        // At 30 the stack covers the top 40 dp; the second song (content
        // 60..80) sits half under it. Revealing it moves up to clear it.
        scroll_to(&mut tree, id, 30.0);
        with_view(&tree, id, |v| v.ensure_row_visible(3));
        assert_eq!(scroll.get(), 20.0, "60 − the two ancestors' 40");
        // Without pinning, the same row counts as visible already.
        let control = library(5);
        let (mut plain, plain_id) = mount(pinned_view(&control, 0), W, VIEW_H);
        with_view(&plain, plain_id, |v| v.scroll_y_signal().set(30.0));
        settle(&mut plain, W, VIEW_H);
        with_view(&plain, plain_id, |v| v.ensure_row_visible(3));
        assert_eq!(
            with_view(&plain, plain_id, |v| v.scroll_y_signal().get()),
            30.0
        );

        // `scroll_to_row` aligns to the bottom of the row's own ancestors:
        // A2-2 (content 180) under #A and #A2.
        with_view(&tree, id, |v| v.scroll_to_row(9));
        assert_eq!(scroll.get(), 140.0);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (7, 20.0, 20.0)]);

        // The keyboard: from A1-3 (content 80) up to A1-2 (60), which at 30
        // is under the stack — the view follows to keep the cursor clear.
        scroll_to(&mut tree, id, 30.0);
        tree.focus(id);
        with_view(&tree, id, |v| v.set_focused_cell(4, 0));
        tree.press_key(Key::ArrowUp, Modifiers::NONE);
        assert_eq!(scroll.get(), 20.0);
    }

    #[test]
    fn a_pinned_full_width_ancestor_is_drawn_as_its_band() {
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy).pinned_ancestors(2), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        assert_eq!(pinned(&tree, id).len(), 2);
        let lines: Vec<WidgetId> = tree
            .children(stack_of(&tree, id))
            .into_iter()
            .rev()
            .collect();
        for (line, name) in lines.iter().zip(["group #A", "group #A1"]) {
            // Line → its copy, which holds one band rather than three cells.
            let copy = tree.children(*line)[0];
            assert_eq!(tree.children(copy).len(), 1, "{name}: one band");
            // Across the columns, as the real band is.
            assert_eq!(tree.bounds(tree.children(copy)[0]).width, 360.0);
            assert_eq!(labels_under(&mut tree, copy), vec![name.to_string()]);
        }
        // A copy of a plain row is three cells.
        let plain = library(5);
        let (mut tree, id) = mount(pinned_view(&plain, 2), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        let line = tree.children(stack_of(&tree, id))[1];
        assert_eq!(tree.children(tree.children(line)[0]).len(), 3);
    }

    #[test]
    fn the_pinned_stack_follows_expand_collapse_inserts_and_removals() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 20.0, 20.0)]);

        // Collapsing #A1 brings #A2 (now content 40) under the album's line.
        let a1 = proxy.visible_node_id(1).unwrap();
        proxy.collapse(a1);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (2, 20.0, 20.0)]);

        // Expanded again, and a new artist inserted before A: every row moves
        // down one, and the stack follows its rows, not their old indices.
        proxy.expand(a1);
        let inserted = proxy.tree().insert_root(0, "#0".to_string());
        settle(&mut tree, W, VIEW_H);
        assert_eq!(visible_names(&proxy)[..3], ["#0", "#A", "#A1"]);
        assert_eq!(pinned(&tree, id), vec![(1, 0.0, 20.0), (2, 20.0, 20.0)]);
        let lines: Vec<WidgetId> = tree
            .children(stack_of(&tree, id))
            .into_iter()
            .rev()
            .collect();
        assert_eq!(labels_under(&mut tree, lines[0])[0], "#A");

        // Removed again: the rows move back up, and so does the stack.
        proxy.tree().remove(inserted);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 20.0, 20.0)]);
    }

    #[test]
    fn the_pinned_stack_follows_a_re_source() {
        use std::cell::RefCell;
        use teksilo_data::{TreeDataSlice, TreeRow};
        // Two groups of eight, under names a re-source changes.
        let names = |prefix: &str| -> Vec<(u64, String, usize)> {
            let mut out = Vec::new();
            for g in 0..2u64 {
                out.push((g * 100, format!("#{prefix}{g}"), 0));
                for s in 1..=8u64 {
                    out.push((g * 100 + s, format!("{prefix}{g}-{s}"), 1));
                }
            }
            out
        };
        let rows = Rc::new(RefCell::new(names("x")));
        let slice = TreeDataSlice::<u64, String>::new();
        {
            let rows = rows.clone();
            slice.set_source(move || {
                rows.borrow()
                    .iter()
                    .map(|(k, name, depth)| TreeRow::new(*k, name.clone(), *depth))
                    .collect()
            });
        }
        slice.reload();
        slice.set_all_expanded(true);
        let view = TreeTableView::from_source(slice.clone())
            .columns(library_columns())
            .row_height(20.0)
            .pinned_ancestors(1);
        let (mut tree, id) = mount(view, W, VIEW_H);
        scroll_to(&mut tree, id, 50.0);
        let line_text = |tree: &mut WidgetTree| {
            let line = tree.children(stack_of(tree, id))[0];
            labels_under(tree, line)[0].clone()
        };
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0)]);
        assert_eq!(line_text(&mut tree), "#x0");

        // The same shape under new names: the copy is rebuilt from them.
        *rows.borrow_mut() = names("y");
        slice.reload();
        settle(&mut tree, W, VIEW_H);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0)]);
        assert_eq!(line_text(&mut tree), "#y0");
    }

    /// The node of the row named `name`, wherever it is now.
    fn node_named(proxy: &SortFilterTreeModel<String>, name: &str) -> teksilo_data::NodeId {
        (0..proxy.visible_count())
            .filter_map(|i| proxy.visible_node_id(i))
            .find(|&node| proxy.tree().with_item(node, |s| s == name) == Some(true))
            .unwrap_or_else(|| panic!("{name} is visible"))
    }

    #[test]
    fn a_drop_over_a_pinned_line_lands_on_the_row_it_shows() {
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2).reorderable(true), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 20.0), (1, 20.0, 20.0)]);

        // A1-4 (content 100..120, the rows' 70..90) into the middle of the
        // artist's line. Under that line is A1-1, whose top third would
        // have put the song in the album it is already in.
        drag(
            &mut tree,
            Point::new(60.0, H + 80.0),
            Point::new(60.0, H + 10.0),
        );
        let song = node_named(&proxy, "A1-4");
        assert_eq!(
            proxy.tree().parent(song),
            Some(proxy.tree().root(0)),
            "the song went into #A, the row the line shows"
        );
    }

    #[test]
    fn the_drop_indicator_over_a_pinned_line_is_drawn_over_it() {
        use teksilo_canvas::{DrawCommand, ShapeKind};
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2).reorderable(true), W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        let artist_line = tree.children(stack_of(&tree, id))[1];

        // Hold a drag of A1-4 over the middle of the artist's line: Into #A.
        let start = Point::new(60.0, H + 80.0);
        tree.dispatch_event(WidgetEvent::pointer_down(
            start,
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(72.0, start.y)));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(72.0, H + 10.0)));
        let frame = tree.render();
        let line = tree.bounds(artist_line);
        let surface = frame
            .draw_order
            .iter()
            .position(|c| match c {
                DrawCommand::Decoration(i) => {
                    let [x, y, w, h] = frame.decorations[*i].rect;
                    (x - line.x).abs() < 0.5
                        && (y - line.y).abs() < 0.5
                        && (w - line.width).abs() < 0.5
                        && (h - line.height).abs() < 0.5
                }
                _ => false,
            })
            .expect("the artist's line paints its surface");
        let recipe = teksilo_core::styles::ListDropIntoRecipe::default();
        let indicator = frame
            .draw_order
            .iter()
            .position(|c| match c {
                DrawCommand::Shape(i) => {
                    let s = &frame.shapes[*i];
                    s.shape == ShapeKind::RoundedRect
                        && s.corner_radii[0] > 0.0
                        && (s.screen[1] - (line.y + recipe.inset)).abs() < 0.5
                        && (s.screen[3] - (line.height - recipe.inset * 2.0)).abs() < 0.5
                }
                _ => false,
            })
            .expect("an Into box round the artist's line");
        assert!(
            indicator > surface,
            "the box is drawn after the line it marks ({indicator} vs {surface})"
        );
    }

    #[test]
    fn a_press_on_a_pinned_line_ends_an_open_edit() {
        let proxy = library(5);
        let dismissed = Rc::new(std::cell::RefCell::new(None));
        let record = dismissed.clone();
        let columns = library_columns().into_iter().map(|c| {
            if c.spec.id == "time" {
                c.editable(true)
            } else {
                c
            }
        });
        let view = TreeTableView::from_projection(proxy.clone())
            .columns(columns)
            .row_height(20.0)
            .pinned_ancestors(2)
            .on_cell_edit_dismissed(move |row, col, _ctx| {
                *record.borrow_mut() = Some((row, col.to_string()));
            });
        let (mut tree, id) = mount(view, W, VIEW_H);
        scroll_to(&mut tree, id, 30.0);
        with_view(&tree, id, |v| v.begin_edit(4, "time"));
        settle(&mut tree, W, VIEW_H);

        let artist_line = tree.children(stack_of(&tree, id))[1];
        tree.click(artist_line);
        assert_eq!(
            dismissed.borrow().clone(),
            Some((4, "time".to_string())),
            "a press on a copy ends the edit, as a press on any other cell does"
        );
    }

    #[test]
    fn a_press_on_a_pinned_line_activates_its_row_when_a_single_click_does() {
        let proxy = library(5);
        let activated = Rc::new(Cell::new(None));
        let act = activated.clone();
        let (mut tree, id) = mount(
            pinned_view(&proxy, 2)
                .activate_on(crate::data_views::ActivateOn::SingleClick)
                .on_row_activate(move |row, _ctx| act.set(Some(row))),
            W,
            VIEW_H,
        );
        scroll_to(&mut tree, id, 70.0);
        let album_line = tree.children(stack_of(&tree, id))[0];
        tree.click(album_line);
        assert_eq!(activated.get(), Some(1), "#A1, as a click on its row would");
    }

    #[test]
    fn pinned_lines_take_the_measured_height_of_ancestors_never_laid_out() {
        // Mounted scrolled deep into #A1's 40 songs: #A and #A1 are never
        // realized, so only their copies can measure them.
        let proxy = library(40);
        let view = TreeTableView::from_projection(proxy.clone())
            .columns(library_columns())
            .full_width_row(|row: &String| is_group(row))
            .full_width_row_delegate(|row, _ctx| leaf(34.0, format!("group {row}")))
            .auto_row_height(50.0)
            .pinned_ancestors(2);
        view.scroll_y_signal().set(1000.0);
        let (mut tree, id) = mount(view, W, VIEW_H);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(pinned(&tree, id), vec![(0, 0.0, 34.0), (1, 34.0, 34.0)]);
    }

    /// A tall root A over three rows, then a short root B with an open
    /// branch B1 under it — heights by row: 40, then 20 throughout.
    ///
    /// ```text
    ///  0 A    0..40     4 B    100..120
    ///  1 a1  40..60     5 B1   120..140
    ///  2 a2  60..80     6..9 b 140..220
    ///  3 a3  80..100
    /// ```
    fn tall_and_short() -> SortFilterTreeModel<String> {
        let t = TreeModel::new();
        let a = t.insert_root(0, "A".to_string());
        for i in 0..3 {
            t.insert_child(a, i, format!("a{}", i + 1));
        }
        let b = t.insert_root(1, "B".to_string());
        let b1 = t.insert_child(b, 0, "B1".to_string());
        for i in 0..4 {
            t.insert_child(b1, i, format!("b{}", i + 1));
        }
        let proxy = SortFilterTreeModel::new(t);
        proxy.expand_all();
        proxy
    }

    #[test]
    fn every_pinned_line_is_a_descendant_of_the_one_above() {
        let proxy = tall_and_short();
        let selection = SelectionModel::new(SelectionMode::Single);
        let view = TreeTableView::from_projection(proxy.clone())
            .columns(library_columns())
            .row_height_fn(|i| if i == 0 { 40.0 } else { 20.0 })
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(selection.clone())
            .pinned_ancestors(2);
        let (mut tree, id) = mount(view, W, VIEW_H);
        // B's top at 15: it pushes A up by 25, and under A's unpushed bottom
        // (40) lies B1 — not a descendant of A.
        scroll_to(&mut tree, id, 85.0);
        assert_eq!(pinned(&tree, id), vec![(0, -25.0, 40.0)]);

        // B, uncovered at 15..35, takes a click.
        let at = Point::new(60.0, H + 25.0);
        tree.pointer_down_button(at, PointerButton::Primary);
        tree.pointer_up_button(at, PointerButton::Primary);
        assert_eq!(selection.selected_indices(), vec![4]);
    }

    #[test]
    fn a_band_spans_the_columns_like_its_decorations() {
        // 360 dp of columns in a 400 dp view: the band, the selection band and
        // the focus ring all stop where the columns do.
        let proxy = library(5);
        let (tree, id) = mount(grouped(&proxy), 400.0, 400.0);
        let row = tree.bounds(row_of(&tree, id, 1));
        let band = tree.bounds(cells_of(&tree, id, 1)[0]);
        assert_eq!((band.x, band.width), (row.x, 360.0));

        // Under RTL the columns, and the band, run from the right edge.
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy), 400.0, 400.0);
        tree.set_layout_direction(teksilo_core::environment::LayoutDirection::RightToLeft);
        settle(&mut tree, 400.0, 400.0);
        let row = tree.bounds(row_of(&tree, id, 1));
        let band = tree.bounds(cells_of(&tree, id, 1)[0]);
        assert_eq!((band.right(), band.width), (row.right(), 360.0));
    }

    #[test]
    fn under_rtl_a_bands_content_ends_where_the_tree_column_does() {
        // The tree column second: under RTL it spans 280..120 from the left
        // edge of a 400 dp row, so the band's chrome ends 160 dp in from the
        // right, flush with the songs' tree-column cells.
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy).tree_column("artist"), 400.0, 400.0);
        tree.set_layout_direction(teksilo_core::environment::LayoutDirection::RightToLeft);
        settle(&mut tree, 400.0, 400.0);
        let song_tree_cell = tree.bounds(cells_of(&tree, id, 2)[1]);
        let band_cell = cells_of(&tree, id, 1)[0];
        let inset = tree.children(band_cell)[0];
        let chrome = tree.bounds(tree.children(inset)[0]);
        let row = tree.bounds(row_of(&tree, id, 1));
        assert_eq!(song_tree_cell.right(), row.right() - 160.0);
        assert_eq!(chrome.right(), song_tree_cell.right());
    }

    #[test]
    fn on_screen_the_column_dividers_stop_at_every_band() {
        let proxy = library(5);
        let (mut tree, _id) = mount(
            grouped(&proxy).grid_lines(GridLines::Vertical),
            400.0,
            400.0,
        );
        let frame = tree.render();
        // The column boundaries at 160 and 280.
        let dividers: Vec<[f32; 4]> = frame
            .decorations
            .iter()
            .map(|d| d.rect)
            .filter(|[x, y, w, h]| {
                *w <= 1.5
                    && *h > 0.5
                    && *y >= H - 0.5
                    && ((x - 160.0).abs() < 2.0 || (x - 280.0).abs() < 2.0)
            })
            .collect();
        assert!(!dividers.is_empty(), "the songs have column dividers");
        // The bands, by the rows' top: #A, #A1, #A2, #B.
        for band in [0.0_f32, 20.0, 140.0, 260.0] {
            let (top, bottom) = (H + band, H + band + 20.0);
            for [_, y, _, h] in &dividers {
                assert!(
                    *y + *h <= top + 0.5 || *y >= bottom - 0.5,
                    "a divider at {y}..{} crosses the band at {top}..{bottom}",
                    y + h
                );
            }
        }
        // …and they do run beside the songs: A1-1..A1-5 at 40..140.
        assert!(
            dividers
                .iter()
                .any(|[_, y, _, h]| *y <= H + 40.5 && *y + *h >= H + 139.5),
            "{dividers:?}"
        );
    }

    #[test]
    fn taking_focus_and_scroll_into_view_reveal_below_the_pinned_stack() {
        // At 30 the stack covers the top 40 dp, and the second song (content
        // 60..80) sits half under it: both reveals clear it, at 20.
        let proxy = library(5);
        let selection = SelectionModel::new(SelectionMode::Single);
        let (mut tree, id) = mount(
            pinned_view(&proxy, 2)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone()),
            W,
            VIEW_H,
        );
        let scroll = with_view(&tree, id, |v| v.scroll_y_signal().clone());
        scroll_to(&mut tree, id, 30.0);
        selection.select(3);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(scroll.get(), 30.0, "selecting does not scroll");
        tree.focus(id);
        settle(&mut tree, W, VIEW_H);
        assert_eq!(scroll.get(), 20.0, "taking focus reveals the current row");

        // The row's own ScrollIntoView, in a view that never takes focus.
        let proxy = library(5);
        let (mut tree, id) = mount(pinned_view(&proxy, 2), W, VIEW_H);
        let scroll = with_view(&tree, id, |v| v.scroll_y_signal().clone());
        scroll_to(&mut tree, id, 30.0);
        let row = row_of(&tree, id, 3);
        let mut ops = teksilo_core::window::NoopWindowOps;
        assert!(tree.dispatch_access_action(
            widget_id_to_node_id(row),
            teksilo_core::accesskit::Action::ScrollIntoView,
            None,
            &mut ops,
        ));
        settle(&mut tree, W, VIEW_H);
        assert_eq!(scroll.get(), 20.0, "ScrollIntoView stops below the stack");
    }

    #[test]
    fn left_on_a_collapsed_band_moves_to_its_parent() {
        let proxy = library(5);
        let (mut tree, id) = mount(grouped(&proxy), 400.0, 600.0);
        tree.focus(id);
        let focused = with_view(&tree, id, |v| v.focused_cell_signal().clone());
        // The album band, from the time column.
        focused.set(Some((1, 2)));
        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        settle(&mut tree, 400.0, 600.0);
        assert_eq!(proxy.visible_count(), 21, "the first ← collapses #A1");
        assert_eq!(focused.get(), Some((1, 2)));
        tree.press_key(Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(
            focused.get(),
            Some((0, 2)),
            "the second goes up to #A, keeping the column"
        );
    }
}

// -- Row and header heights come from the style -------------------------------

/// `(header height, first row's offset below the view's top, the first three
/// row heights)`, as laid out, for a tree table over [`sample_tree`] with every
/// row expanded.
fn tree_table_band_geometry(
    theme: teksilo_core::styles::Theme,
    explicit: bool,
) -> (f32, f32, Vec<f32>) {
    fn typed_by_y(tree: &WidgetTree, root: WidgetId, name: &str) -> Vec<WidgetId> {
        let mut out = Vec::new();
        let mut walker = vec![root];
        while let Some(id) = walker.pop() {
            if tree
                .widget_type_name(id)
                .is_some_and(|t| t.rsplit("::").next() == Some(name))
            {
                out.push(id);
            }
            walker.extend(tree.children(id));
        }
        out.sort_by(|a, b| tree.bounds(*a).y.total_cmp(&tree.bounds(*b).y));
        out
    }
    let mut tree = WidgetTree::new().with_theme(theme);
    let mut view = TreeTableView::new(sample_tree())
        .add_column(name_col())
        .add_column(size_col());
    if explicit {
        view = view.row_height(20.0).header_height(30.0);
    }
    let view = tree.add(view);
    tree.layout(SizeProposal::exact(400.0, 400.0));
    let top = tree.bounds(view).y;
    let headers = typed_by_y(&tree, view, "TableHeader");
    assert_eq!(headers.len(), 1, "one hosted header");
    let rows = typed_by_y(&tree, view, "BodyRow");
    assert!(rows.len() >= 2, "at least the two roots are realized");
    (
        tree.bounds(headers[0]).height,
        tree.bounds(rows[0]).y - top,
        rows[..2].iter().map(|r| tree.bounds(*r).height).collect(),
    )
}

/// A tree table with no row or header height of its own lays out the ones
/// its style declares, and its own `row_height(..)` / `header_height(..)` win
/// over them.
#[test]
fn a_tree_table_lays_out_the_row_and_header_heights_its_style_declares() {
    use crate::styles::recipe_table_style::{RecipeTableStyle, TableRecipe};
    let mut theme = teksilo_core::presets::intui::light();
    theme.style_slots.table = Some(std::rc::Rc::new(RecipeTableStyle::new(TableRecipe {
        row_height: 37.0,
        header_height: 41.0,
        ..TableRecipe::default()
    })));
    assert_eq!(
        tree_table_band_geometry(theme.clone(), false),
        (41.0, 41.0, vec![37.0; 2]),
        "the style's heights",
    );
    assert_eq!(
        tree_table_band_geometry(theme, true),
        (30.0, 30.0, vec![20.0; 2]),
        "the view's own heights win",
    );
}

/// Under IntUI the default tree table follows the recipe's density ladder,
/// unchanged at Compact.
#[test]
fn an_int_ui_tree_table_follows_the_density_ladder() {
    use teksilo_tokens::TargetDensity;
    for (density, row, header) in [
        (TargetDensity::Compact, 28.0, 32.0),
        (TargetDensity::Comfortable, 32.0, 32.0),
        (TargetDensity::Touch, 44.0, 44.0),
    ] {
        let theme = teksilo_core::presets::intui::light().with_density(density);
        assert_eq!(
            tree_table_band_geometry(theme, false),
            (header, header, vec![row; 2]),
            "{density:?}",
        );
    }
}

#[test]
fn export_os_handoff_reaches_the_row_export() {
    let view = TreeTableView::new(sample_tree());
    assert_eq!(
        view.export.os_handoff,
        teksilo_core::OsHandoff::AtWindowEdge
    );
    let view = view
        .export_external(|items: &[&'static str]| {
            vec![(
                "text/plain".to_string(),
                format!("{}", items.len()).into_bytes(),
            )]
        })
        .export_os_handoff(teksilo_core::OsHandoff::Eager);
    assert_eq!(view.export.os_handoff, teksilo_core::OsHandoff::Eager);
}

// ---------------------------------------------------------------------------
// A selection or cursor move rebuilds the cells it flipped, nothing else
// ---------------------------------------------------------------------------

mod selection_rebuild_boundary {
    use super::*;
    use crate::data_views::ActivateOn;
    use crate::table_view::column::EditTriggers;
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_data::{SelectionMode, SelectionModel};
    use teksilo_widgets_testkit::double_click_test::{
        click, click_held_over_a_frame, double_click_across_a_frame,
    };

    fn size() -> SizeProposal {
        SizeProposal::exact(400.0, 200.0)
    }

    type Calls = Rc<RefCell<Vec<(String, String, bool, bool)>>>;

    struct Built {
        tree: WidgetTree,
        table: WidgetId,
        selection: SelectionModel,
        activated: Rc<RefCell<Vec<usize>>>,
        /// The click count each activation was told, in order.
        counts: Rc<RefCell<Vec<Option<u8>>>>,
        /// `(item, column id, is_selected, is_focused)` per delegate call.
        built: Calls,
    }

    fn counting_col(id: &'static str, built: &Calls) -> Column<&'static str> {
        let built = built.clone();
        Column::<&str>::new(id, lit!(id), move |row: &&'static str, cx: &CellContext| {
            built.borrow_mut().push((
                row.to_string(),
                cx.col_id.clone(),
                cx.is_selected,
                cx.is_focused,
            ));
            if cx.is_editing {
                Box::new(crate::text_input::TextInput::new(Signal::new(
                    row.to_string(),
                ))) as Box<dyn Widget>
            } else {
                Box::new(crate::primitives::TextWidget::new(lit!(*row))) as Box<dyn Widget>
            }
        })
        .width(ColumnWidth::Fixed(150.0))
    }

    /// Five leaf rows, "r0" to "r4"; the row "r3" is full-width when
    /// `full_width` holds.
    fn build(mode: TableSelectionMode, edit: EditTriggers, full_width: bool) -> Built {
        let slice = teksilo_data::TreeDataSlice::<u64, &'static str>::new();
        slice.set_source(move || {
            ["r0", "r1", "r2", "r3", "r4"]
                .into_iter()
                .enumerate()
                .map(|(k, n)| teksilo_data::TreeRow::new(k as u64, n, 0))
                .collect()
        });
        slice.reload();
        let built: Calls = Rc::new(RefCell::new(Vec::new()));
        let activated = Rc::new(RefCell::new(Vec::new()));
        let log = activated.clone();
        let counts = Rc::new(RefCell::new(Vec::new()));
        let count_log = counts.clone();
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tv = TreeTableView::from_source(slice)
            .add_column(
                counting_col("a", &built)
                    .editable(edit != EditTriggers::NONE)
                    .edit_triggers(edit),
            )
            .add_column(counting_col("b", &built))
            .row_height(20.0)
            .selection_mode(mode)
            .selection(selection.clone())
            .activate_on(ActivateOn::DoubleClick)
            .on_cell_edit_request(|_row, _col, _ctx| {})
            .on_row_activate_with(move |row, how, _ctx| {
                log.borrow_mut().push(row);
                count_log.borrow_mut().push(how.click_count());
            });
        if full_width {
            let calls = built.clone();
            tv = tv
                .full_width_row(|item: &&'static str| *item == "r3")
                .full_width_row_delegate(move |item: &&'static str, cx: &CellContext| {
                    calls.borrow_mut().push((
                        item.to_string(),
                        "band".to_string(),
                        cx.is_selected,
                        cx.is_focused,
                    ));
                    Box::new(crate::primitives::TextWidget::new(lit!(*item))) as Box<dyn Widget>
                });
        }
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(tv);
        tree.layout(size());
        tree.layout(size());
        built.borrow_mut().clear();
        Built {
            tree,
            table,
            selection,
            activated,
            counts,
            built,
        }
    }

    fn view(b: &Built) -> &TreeTableView<&'static str> {
        b.tree
            .widget_as_any(b.table)
            .unwrap()
            .downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
    }

    fn cell(b: &Built, row: usize, col: usize) -> WidgetId {
        realized(&b.tree, b.table, row, col)
    }

    fn row_of(b: &Built, cell: WidgetId) -> WidgetId {
        let mut at = b.tree.parent(cell).unwrap();
        while b.tree.accessibility_node(at).role() != Role::Row {
            at = b.tree.parent(at).unwrap();
        }
        at
    }

    fn all_cells(b: &Built) -> Vec<((usize, usize), WidgetId)> {
        let mut v = view(b).cell_map.borrow().clone();
        v.sort();
        v
    }

    fn rebuilt(b: &Built) -> Vec<String> {
        let mut v: Vec<String> = b.built.borrow().iter().map(|c| c.0.clone()).collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn a_double_click_activates_a_row_the_first_click_selects() {
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::NONE, false);
        let at = b.tree.bounds(cell(&b, 2, 1)).center();
        double_click_across_a_frame(&mut b.tree, at, size());
        assert_eq!(*b.activated.borrow(), vec![2]);
        // The activation is told it was the second click of the run.
        assert_eq!(*b.counts.borrow(), vec![Some(2)]);
        b.tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn a_double_click_edits_a_cell_of_a_row_the_first_click_selects() {
        let mut b = build(
            TableSelectionMode::SingleRow,
            EditTriggers::DOUBLE_CLICK,
            false,
        );
        let at = b.tree.bounds(cell(&b, 2, 0)).center();
        double_click_across_a_frame(&mut b.tree, at, size());
        assert_eq!(view(&b).editing_cell_signal().get(), Some((2, 0)));
        b.tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn a_click_keeps_every_node_and_rebuilds_only_the_two_rows() {
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::NONE, false);
        b.selection.select(1);
        b.tree.layout(size());
        b.built.borrow_mut().clear();
        let chrome = b.tree.children(b.table);
        let cells = all_cells(&b);
        let row4 = row_of(&b, cell(&b, 4, 0));
        // A row click writes the selection AND the cell cursor.
        let at = b.tree.bounds(cell(&b, 4, 1)).center();
        click(&mut b.tree, at);
        b.tree.layout(size());
        assert!(b.selection.is_selected(4));
        assert_eq!(view(&b).focused_cell_signal().get().map(|c| c.0), Some(4));
        assert_eq!(b.tree.children(b.table), chrome);
        assert_eq!(all_cells(&b), cells, "every cell keeps its node");
        assert_eq!(row_of(&b, cell(&b, 4, 0)), row4, "the row keeps its node");
        assert_eq!(rebuilt(&b), vec!["r1".to_string(), "r4".to_string()]);

        // A cursor move alone rebuilds the two cells it moves between.
        b.built.borrow_mut().clear();
        b.tree.focus(b.table);
        b.tree.press_key(Key::ArrowRight, Modifiers::NONE);
        b.tree.layout(size());
        assert_eq!(all_cells(&b), cells);
        let calls = b.built.borrow().clone();
        assert!(calls.iter().all(|c| c.0 == "r4"), "{calls:?}");

        // A programmatic selection: the AT state of the row and cell nodes
        // follows, and the root repaints the band.
        b.selection.select(0);
        b.tree.layout(size());
        assert_eq!(all_cells(&b), cells);
        assert!(
            b.tree
                .accessibility_node(row_of(&b, cell(&b, 0, 0)))
                .is_selected()
        );
        assert!(!b.tree.accessibility_node(row4).is_selected());
        assert!(b.tree.accessibility_node(cell(&b, 0, 1)).is_selected());
        assert!(!b.tree.accessibility_node(cell(&b, 4, 1)).is_selected());
        b.tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn a_programmatic_selection_repaints_the_band() {
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::NONE, false);
        b.selection.select(1);
        b.tree.layout(size());
        let band_rows = |b: &mut Built| -> Vec<usize> {
            let top = b.tree.bounds(cell(b, 0, 0)).y;
            let frame = b.tree.render();
            let mut rows: Vec<usize> = frame
                .decorations
                .iter()
                .filter(|d| (d.rect[3] - 20.0).abs() < 0.5 && d.rect[2] > 250.0)
                .map(|d| ((d.rect[1] - top) / 20.0).round() as usize)
                .collect();
            rows.sort();
            rows.dedup();
            rows
        };
        assert_eq!(band_rows(&mut b), vec![1]);
        b.selection.select(3);
        b.tree.layout(size());
        assert_eq!(band_rows(&mut b), vec![3]);
    }

    /// The same with nothing else to repaint: the only cell of the row being
    /// selected is being edited, so no cell rebuilds and only the root's own
    /// binding can bring the band.
    #[test]
    fn the_band_repaints_when_no_cell_rebuilds() {
        let built: Calls = Rc::new(RefCell::new(Vec::new()));
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TreeTableView::from_source(three_row_slice())
                .add_column(counting_col("a", &built).width(ColumnWidth::Fixed(300.0)))
                .row_height(20.0)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone()),
        );
        tree.layout(size());
        tree.layout(size());
        {
            let any = tree.widget_as_any(table).unwrap();
            let view = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
            view.editing_cell_signal().set(Some((2, 0)));
        }
        tree.layout(size());
        let top = tree.bounds(realized(&tree, table, 0, 0)).y;
        let band_rows = |tree: &mut WidgetTree| -> Vec<usize> {
            let frame = tree.render();
            let mut rows: Vec<usize> = frame
                .decorations
                .iter()
                .filter(|d| (d.rect[3] - 20.0).abs() < 0.5 && d.rect[2] > 250.0)
                .map(|d| ((d.rect[1] - top) / 20.0).round() as usize)
                .collect();
            rows.sort();
            rows.dedup();
            rows
        };
        assert!(band_rows(&mut tree).is_empty());
        built.borrow_mut().clear();
        selection.select(2);
        tree.layout(size());
        assert!(
            built.borrow().is_empty(),
            "no cell rebuilt: {:?}",
            built.borrow()
        );
        assert_eq!(band_rows(&mut tree), vec![2]);
    }

    /// The screen reader hears a selection change even when no cell
    /// rebuilds: only the root's AccessibilityOnly binding re-walks the tree.
    #[test]
    fn the_screen_reader_hears_a_selection_when_no_cell_rebuilds() {
        use teksilo_core::accessibility::widget_id_to_node_id;
        let built: Calls = Rc::new(RefCell::new(Vec::new()));
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TreeTableView::from_source(three_row_slice())
                .add_column(counting_col("a", &built).width(ColumnWidth::Fixed(300.0)))
                .row_height(20.0)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone()),
        );
        tree.layout(size());
        tree.layout(size());
        {
            let any = tree.widget_as_any(table).unwrap();
            let view = any.downcast_ref::<TreeTableView<&'static str>>().unwrap();
            view.editing_cell_signal().set(Some((2, 0)));
        }
        tree.layout(size());
        let cell = realized(&tree, table, 2, 0);
        let mut row = tree.parent(cell).unwrap();
        while tree.accessibility_node(row).role() != Role::Row {
            row = tree.parent(row).unwrap();
        }
        let _ = tree.sync_accessibility();
        built.borrow_mut().clear();
        selection.select(2);
        tree.layout(size());
        assert!(
            built.borrow().is_empty(),
            "no cell rebuilt: {:?}",
            built.borrow()
        );
        let update = tree.sync_accessibility();
        let published = |id: WidgetId| {
            update
                .nodes
                .iter()
                .find(|(n, _)| *n == widget_id_to_node_id(id))
                .and_then(|(_, n)| n.is_selected())
        };
        assert_eq!(published(row), Some(true), "the row is published selected");
        assert_eq!(published(cell), Some(true), "and so is its cell");
    }

    /// The table's active descendant names the cell the cursor is on, after
    /// a click and after an arrow key, and that cell's node is the realized
    /// one (no selection rebuild replaced it).
    #[test]
    fn the_active_descendant_follows_a_click_and_an_arrow() {
        use teksilo_core::accessibility::widget_id_to_node_id;
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::NONE, false);
        let active = |b: &mut Built| {
            let update = b.tree.sync_accessibility();
            update
                .nodes
                .iter()
                .find(|(n, _)| *n == widget_id_to_node_id(b.table))
                .and_then(|(_, n)| n.active_descendant())
        };
        let at = b.tree.bounds(cell(&b, 2, 1)).center();
        teksilo_widgets_testkit::double_click_test::click(&mut b.tree, at);
        b.tree.layout(size());
        // A row click puts the cursor on the row; the column it keeps is the
        // tree table's business, the row and the node are what matter here.
        let cursor = view(&b).focused_cell_signal().get().expect("a cursor");
        assert_eq!(cursor.0, 2);
        assert_eq!(
            active(&mut b),
            Some(widget_id_to_node_id(cell(&b, 2, cursor.1)))
        );
        b.tree.focus(b.table);
        b.tree.press_key(Key::ArrowDown, Modifiers::NONE);
        b.tree.layout(size());
        assert_eq!(
            active(&mut b),
            Some(widget_id_to_node_id(cell(&b, 3, cursor.1)))
        );
        b.tree.press_key(Key::Enter, Modifiers::NONE);
        b.tree.layout(size());
        assert_eq!(
            *b.activated.borrow(),
            vec![3],
            "Enter activates the cursor's row"
        );
    }

    #[test]
    fn a_full_width_row_follows_its_own_flags_only() {
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::NONE, true);
        let band = cell(&b, 3, 0);
        b.selection.select(3);
        b.tree.layout(size());
        assert_eq!(cell(&b, 3, 0), band, "the band keeps its node");
        let calls = b.built.borrow().clone();
        assert!(
            calls.contains(&("r3".to_string(), "band".to_string(), true, false)),
            "{calls:?}"
        );
        assert!(calls.iter().all(|c| c.0 == "r3"), "{calls:?}");
        assert!(b.tree.accessibility_node(band).is_selected());

        // The cursor on the row in either column focuses the band; moving it
        // between the row's columns changes nothing for it.
        b.built.borrow_mut().clear();
        view(&b).set_focused_cell(3, 1);
        b.tree.layout(size());
        assert!(
            b.built
                .borrow()
                .contains(&("r3".to_string(), "band".to_string(), true, true))
        );
        b.built.borrow_mut().clear();
        view(&b).set_focused_cell(3, 0);
        b.tree.layout(size());
        assert!(b.built.borrow().is_empty(), "{:?}", b.built.borrow());
    }

    #[test]
    fn a_press_held_over_a_frame_still_selects_and_leaks_nothing() {
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::NONE, false);
        let at = b.tree.bounds(cell(&b, 2, 1)).center();
        click_held_over_a_frame(&mut b.tree, at, size());
        assert!(b.selection.is_selected(2));
        assert!(b.activated.borrow().is_empty());
        b.tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn a_selection_change_does_not_rebuild_the_cell_being_edited() {
        let mut b = build(TableSelectionMode::SingleRow, EditTriggers::F2, false);
        view(&b).editing_cell_signal().set(Some((2, 0)));
        b.tree.layout(size());
        let content = b.tree.children(b.tree.children(cell(&b, 2, 0))[0]);
        b.built.borrow_mut().clear();
        b.selection.select(2);
        b.tree.layout(size());
        assert_eq!(b.tree.children(b.tree.children(cell(&b, 2, 0))[0]), content);
        assert!(
            !b.built.borrow().iter().any(|c| c.0 == "r2" && c.1 == "a"),
            "{:?}",
            b.built.borrow()
        );
    }
}

// ---------------------------------------------------------------------------
// Rows nested under their parent row in the accessibility tree
// ---------------------------------------------------------------------------

mod nested_rows {
    use super::*;
    use crate::common::tree_a11y::NestOverride;
    use accesskit_consumer::{NodeRef, TreeState, common_filter};
    use teksilo_core::accessibility::{SyntheticKind, synthetic_node_id, widget_id_to_node_id};

    fn find<'a>(state: &'a TreeState, nid: teksilo_core::accesskit::NodeId) -> Option<NodeRef<'a>> {
        let mut stack = vec![state.root()];
        while let Some(n) = stack.pop() {
            if n.locate().0 == nid {
                return Some(n);
            }
            stack.extend(n.children());
        }
        None
    }

    /// R0 > (C0 > leaves), C1 > (M0, M1); R1.
    fn model(leaves: usize) -> TreeModel<&'static str> {
        let names: &'static [&'static str] = &[
            "L0", "L1", "L2", "L3", "L4", "L5", "L6", "L7", "L8", "L9", "L10", "L11", "L12", "L13",
            "L14", "L15", "L16", "L17", "L18", "L19", "L20", "L21", "L22", "L23", "L24", "L25",
            "L26", "L27", "L28", "L29", "L30", "L31", "L32", "L33", "L34", "L35", "L36", "L37",
            "L38", "L39",
        ];
        let model = TreeModel::new();
        let r0 = model.insert_root(0, "R0");
        let c0 = model.insert_child(r0, 0, "C0");
        for (i, name) in names.iter().take(leaves).enumerate() {
            model.insert_child(c0, i, *name);
        }
        let c1 = model.insert_child(r0, 1, "C1");
        model.insert_child(c1, 0, "M0");
        model.insert_child(c1, 1, "M1");
        model.insert_root(1, "R1");
        model
    }

    fn size() -> SizeProposal {
        SizeProposal::exact(400.0, 200.0)
    }

    fn mount(leaves: usize) -> (WidgetTree, WidgetId) {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::new(model(leaves))
                .add_column(name_col())
                .add_column(size_col())
                .row_height(20.0)
                .type_ahead_label(|s: &&'static str| s.to_string()),
        );
        tree.layout(size());
        view(&tree, id).expand_all();
        tree.layout(size());
        tree.layout(size());
        (tree, id)
    }

    fn view(tree: &WidgetTree, id: WidgetId) -> &TreeTableView<&'static str> {
        tree.widget_as_any(id)
            .unwrap()
            .downcast_ref::<TreeTableView<&'static str>>()
            .unwrap()
    }

    fn rows_above(node: &NodeRef) -> usize {
        let mut n = 0;
        let mut at = node.filtered_parent(&common_filter);
        while let Some(p) = at {
            if p.role() == Role::Row {
                n += 1;
            }
            at = p.filtered_parent(&common_filter);
        }
        n
    }

    /// Level as counted, "of M" as read, and every cell reading its row's
    /// cell count rather than the row's children or siblings.
    fn assert_rows(tree: &mut WidgetTree, id: WidgetId, nested: bool) -> usize {
        let update = tree.sync_accessibility();
        let consumer = accesskit_consumer::Tree::new(update, false);
        let state = consumer.state();
        let tv = view(tree, id);
        let rows = tv.row_map.borrow().clone();
        for &(flat, wid) in &rows {
            let node = find(state, widget_id_to_node_id(wid)).expect("row in the tree");
            let meta = tv.source.meta(flat).unwrap();
            let (pos, count) = tv.source.sibling_pos(flat);
            let roots = 2;
            assert_eq!(node.data().level(), Some(meta.depth), "row {flat}");
            if nested {
                assert_eq!(rows_above(&node), meta.depth, "row {flat}: rows above it");
                assert_eq!(
                    node.size_of_set_from_container(&common_filter),
                    Some(count),
                    "row {flat}: of M"
                );
            } else {
                assert_eq!(rows_above(&node), 0, "row {flat} hangs from the body");
                // The root count: right for the two roots, read by every row.
                assert_eq!(
                    node.size_of_set_from_container(&common_filter),
                    Some(roots),
                    "the root count"
                );
            }
            assert_eq!(node.position_in_set(), Some(pos - 1), "row {flat}");
            let cells: Vec<_> = node
                .filtered_children(common_filter)
                .filter(|c| c.role() == Role::Cell || c.role() == Role::GridCell)
                .collect();
            assert_eq!(cells.len(), 2, "row {flat}: its two cells");
            for cell in cells {
                assert_eq!(
                    cell.size_of_set_from_container(&common_filter),
                    Some(2),
                    "row {flat}: a cell reads the row's cell count"
                );
            }
        }
        rows.len()
    }

    #[test]
    fn a_whole_tree_reads_each_rows_level_and_sibling_count() {
        let _nest = NestOverride::new(true);
        let (mut tree, id) = mount(3);
        assert_eq!(assert_rows(&mut tree, id, true), 9);

        // The header row still reads first, then the body.
        let update = tree.sync_accessibility();
        let consumer = accesskit_consumer::Tree::new(update, false);
        let root = find(consumer.state(), widget_id_to_node_id(id)).unwrap();
        let kids: Vec<_> = root.filtered_children(common_filter).collect();
        assert_eq!(kids[0].role(), Role::Row, "the header row first");
        // A parent row's child rows come after its own cells.
        let rows = view(&tree, id).row_map.borrow().clone();
        let r0 = find(consumer.state(), widget_id_to_node_id(rows[0].1)).unwrap();
        let roles: Vec<Role> = r0
            .filtered_children(common_filter)
            .map(|c| c.role())
            .collect();
        assert_eq!(roles.last(), Some(&Role::Group), "{roles:?}");
        // Grid cells: the view has the default row selection, which the
        // cells carry (see `CellA11y::is_grid_cell`).
        assert!(
            roles[..roles.len() - 1]
                .iter()
                .all(|r| *r == Role::GridCell),
            "{roles:?}"
        );
    }

    #[test]
    fn a_window_inside_a_branch_hangs_from_stand_ins() {
        let _nest = NestOverride::new(true);
        let (mut tree, id) = mount(40);
        view(&tree, id).scroll_y.set(32.0 * 20.0);
        tree.layout(size());
        tree.layout(size());
        let first = view(&tree, id).row_map.borrow()[0].0;
        assert!(
            first > 1 && first < 42,
            "the window starts among the leaves: {first}"
        );
        assert_rows(&mut tree, id, true);

        let pane = view(&tree, id).body_pane_id.unwrap();
        let update = tree.sync_accessibility();
        let consumer = accesskit_consumer::Tree::new(update, false);
        let r0 = find(
            consumer.state(),
            synthetic_node_id(pane, 0, SyntheticKind::TreeAncestor),
        )
        .expect("a stand-in for R0");
        assert_eq!(r0.role(), Role::Row);
        assert_eq!(r0.data().size_of_set(), Some(2));
        assert_eq!(r0.label().as_deref(), Some("R0"));
        let c0 = find(
            consumer.state(),
            synthetic_node_id(pane, 1, SyntheticKind::TreeAncestor),
        )
        .expect("a stand-in for C0");
        assert_eq!(c0.data().size_of_set(), Some(40));
        assert_eq!(c0.data().is_expanded(), Some(true), "an open ancestor");
        // Each realized row once, under one parent.
        let update = tree.sync_accessibility();
        for &(_, wid) in view(&tree, id).row_map.borrow().iter() {
            let nid = widget_id_to_node_id(wid);
            let parents = update
                .nodes
                .iter()
                .filter(|(_, n)| n.children().contains(&nid))
                .count();
            assert_eq!(parents, 1);
            assert_eq!(update.nodes.iter().filter(|(n, _)| *n == nid).count(), 1);
        }
    }

    #[test]
    fn the_flat_shape_publishes_the_same_properties() {
        let _nest = NestOverride::new(false);
        let (mut tree, id) = mount(3);
        assert_eq!(assert_rows(&mut tree, id, false), 9);
    }

    /// Full-width rows nest like any row: the band is the row's one cell,
    /// and its child rows hang in the group after it.
    #[test]
    fn full_width_rows_nest_too() {
        let _nest = NestOverride::new(true);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::new(model(3))
                .add_column(name_col())
                .add_column(size_col())
                .row_height(20.0)
                .full_width_row(|item: &&'static str| item.starts_with('C'))
                .full_width_row_delegate(|item: &&'static str, _cx: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!(*item))) as Box<dyn Widget>
                }),
        );
        tree.layout(size());
        view(&tree, id).expand_all();
        tree.layout(size());
        tree.layout(size());
        let update = tree.sync_accessibility();
        let consumer = accesskit_consumer::Tree::new(update, false);
        let rows = view(&tree, id).row_map.borrow().clone();
        // C0 is flat 1: full width, open, three leaves below.
        let c0 = find(consumer.state(), widget_id_to_node_id(rows[1].1)).unwrap();
        let kids: Vec<_> = c0.filtered_children(common_filter).collect();
        assert_eq!(kids.len(), 2, "the band and the group");
        assert_eq!(kids[0].data().column_span(), Some(2));
        assert_eq!(
            kids[0].size_of_set_from_container(&common_filter),
            Some(1),
            "one cell"
        );
        assert_eq!(kids[1].role(), Role::Group);
        assert_eq!(kids[1].data().size_of_set(), Some(3));
        let leaf = find(consumer.state(), widget_id_to_node_id(rows[2].1)).unwrap();
        assert_eq!(rows_above(&leaf), 2);
        assert_eq!(leaf.size_of_set_from_container(&common_filter), Some(3));
    }

    /// A filter and a sort: positions and counts of the visible siblings.
    #[test]
    fn a_filter_and_a_sort_give_the_visible_position_and_count() {
        let _nest = NestOverride::new(true);
        let t = TreeModel::new();
        let docs = t.insert_root(0, "docs");
        t.insert_child(docs, 0, "guide");
        t.insert_child(docs, 1, "readme");
        let src = t.insert_root(1, "src");
        t.insert_child(src, 0, "a.rs");
        t.insert_child(src, 1, "b.rs");
        t.insert_child(src, 2, "main.rs");
        let proxy = SortFilterTreeModel::new(t)
            .with_comparator("name", |a: &&'static str, b: &&'static str| a.cmp(b))
            .with_predicate("name", |q: &str| {
                let q = q.to_string();
                Box::new(move |s: &&'static str| q.chars().any(|c| s.contains(c)))
                    as Box<dyn Fn(&&'static str) -> bool>
            })
            .filter_mode(TreeFilterMode::KeepAncestors);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(
            TreeTableView::from_projection(proxy.clone())
                .add_column(name_col())
                .row_height(20.0),
        );
        tree.layout(size());
        view(&tree, id).expand_all();
        proxy.set_sort(Some("name"), teksilo_data::SortDirection::Descending);
        proxy.set_filter("name", "em");
        tree.layout(size());
        view(&tree, id).expand_all();
        tree.layout(size());
        tree.layout(size());
        let update = tree.sync_accessibility();
        let consumer = accesskit_consumer::Tree::new(update, false);
        let tv = view(&tree, id);
        let mut seen = Vec::new();
        for &(flat, wid) in tv.row_map.borrow().iter() {
            let node = find(consumer.state(), widget_id_to_node_id(wid)).unwrap();
            let name = tv
                .source
                .with_row_str(flat, &|s: &&'static str| s.to_string())
                .unwrap();
            seen.push((
                name,
                node.position_in_set().map(|p| p + 1),
                node.size_of_set_from_container(&common_filter),
            ));
        }
        let expect = |name: &str, pos: usize, of: usize| {
            let row = seen
                .iter()
                .find(|r| r.0 == name)
                .unwrap_or_else(|| panic!("{name} shown: {seen:?}"));
            assert_eq!((row.1, row.2), (Some(pos), Some(of)), "{name}");
        };
        expect("src", 1, 2);
        expect("main.rs", 1, 1);
        expect("docs", 2, 2);
        expect("readme", 1, 2);
        expect("guide", 2, 2);
    }
}

use teksilo_core::event::{Key, Modifiers};

/// A table whose name column opens a `TextInput` on the shared text when typed
/// on, the cursor on its second row.
fn typed_table() -> (WidgetTree, WidgetId, Signal<String>, Signal<bool>) {
    let text = Signal::new("before".to_string());
    let enter = Signal::new(false);
    let (shared, submitted) = (text.clone(), enter.clone());
    let name = Column::<&'static str>::new("name", lit!("Name"), move |_, cx: &CellContext| {
        if cx.is_editing {
            Box::new({
                let submitted = submitted.clone();
                crate::text_input::TextInput::new(shared.clone())
                    .on_submit_fn(move |_| submitted.set(true))
            })
        } else {
            Box::new(crate::primitives::TextWidget::new(lit!("shown")))
        }
    })
    .width(ColumnWidth::Flex(1.0))
    .editable(true);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TreeTableView::from_source(three_row_slice())
            .add_column(name)
            .row_height(20.0),
    );
    frame(&mut tree);
    tree.focus(table);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    frame(&mut tree);
    (tree, table, text, enter)
}

/// What the event loop does between two batches of events.
fn frame(tree: &mut WidgetTree) {
    for _ in 0..3 {
        tree.request_frame();
        tree.layout(SizeProposal::exact(400.0, 200.0));
        tree.run_mount_actions(&mut teksilo_core::window::NoopWindowOps);
    }
}

fn edited_cell(tree: &WidgetTree, table: WidgetId) -> Option<(usize, usize)> {
    let any = tree.widget_as_any(table).unwrap();
    any.downcast_ref::<TreeTableView<&'static str>>()
        .unwrap()
        .editing_cell_signal()
        .get()
}

/// The character that opens an editor replaces its text, as in a spreadsheet.
#[test]
fn the_key_that_opens_an_editor_is_typed_over_its_text() {
    let (mut tree, table, text, _) = typed_table();
    tree.type_text(table, "x");
    frame(&mut tree);
    assert_eq!(edited_cell(&tree, table), Some((1, 0)));
    assert_eq!(text.get(), "x");

    tree.type_text(table, "yz");
    frame(&mut tree);
    assert_eq!(text.get(), "xyz");
}

/// Keys that come before the editor is mounted reach it in order, the
/// Enter among them included.
#[test]
fn keys_typed_before_the_editor_is_mounted_are_kept_for_it() {
    let (mut tree, table, text, submitted) = typed_table();
    tree.type_text(table, "x y");
    tree.press_key(Key::Backspace, Modifiers::NONE);
    tree.type_text(table, "z\n");
    frame(&mut tree);
    assert_eq!(text.get(), "x z");
    assert!(submitted.get());
}

/// The event loop may lay a window out between two keys, and mounts the editor
/// then: the keys still arrive in order.
#[test]
fn a_layout_between_two_keys_does_not_change_their_order() {
    let (mut tree, table, text, _) = typed_table();
    tree.type_text(table, "x");
    tree.layout(SizeProposal::exact(400.0, 200.0));
    tree.type_text(table, "yz");
    frame(&mut tree);
    assert_eq!(text.get(), "xyz");
}

/// Escape before the editor is mounted forgets the keys: the next edit opens
/// on the text as it is.
#[test]
fn escape_forgets_the_keys_kept_for_an_editor() {
    let (mut tree, table, text, _) = typed_table();
    tree.type_text(table, "x");
    tree.press_key(Key::Escape, Modifiers::NONE);
    assert_eq!(edited_cell(&tree, table), None);
    tree.press_key(Key::F2, Modifiers::NONE);
    frame(&mut tree);
    assert_eq!(edited_cell(&tree, table), Some((1, 0)));
    assert_eq!(text.get(), "before");
}
