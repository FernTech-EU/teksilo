// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Phase-2 tests for `TableView`.
//!
//! Covered here:
//! - Layout: column-width resolution, viewport sizing, scrollbar reservation.
//! - Virtualization: visible-range math, rebuild-on-buffer-exit.
//! - Selection: row-level click, Ctrl-toggle, Shift-extend, auto-adjust on
//!   data mutation.
//! - Accessibility: `Role::Grid` (`Role::Table` only when nothing is
//!   selectable), row/column counts, `Role::Row` per row, `Role::Cell` per
//!   cell with row/column indices.
//! - Empty state: `empty_view` materialises when source is empty.
//!
//! Header / sort / filter / resize / reorder / pinning / cell-selection /
//! editing are covered here too, in the sections below.

use teksilo_canvas::SizeProposal;
use teksilo_core::accesskit::Role;
use teksilo_core::signal::Signal;
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_data::{ListModel, SelectionMode, SelectionModel};
use teksilo_i18n::lit;

use super::{CellContext, Column, ColumnWidth, SortDirection, TableSelectionMode, TableView};
use crate::common::scroll::OverscrollBehavior;
use crate::primitives::TextWidget;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: u32,
    name: String,
}

fn rows(n: u32) -> ListModel<Row> {
    let mut v = Vec::with_capacity(n as usize);
    for i in 0..n {
        v.push(Row {
            id: i,
            name: format!("row {i}"),
        });
    }
    ListModel::from_vec(v)
}

fn id_col() -> Column<Row> {
    Column::<Row>::new("id", lit!("ID"), |row, _: &CellContext| {
        Box::new(TextWidget::new(lit!(row.id.to_string())))
    })
    .width(ColumnWidth::Fixed(60.0))
}

fn name_col() -> Column<Row> {
    Column::<Row>::new("name", lit!("Name"), |row, _: &CellContext| {
        Box::new(TextWidget::new(lit!(row.name.clone())))
    })
    .width(ColumnWidth::Flex(1.0))
}

/// Simple two-column table over `n` rows. Returns the tree + the table id.
fn build_table(n: u32) -> (WidgetTree, WidgetId, ListModel<Row>) {
    let model = rows(n);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    (tree, table, model)
}

#[test]
fn rows_materialize_during_scrollbar_thumb_drag() {
    // The reason `BodyPane` exists — see `teksilo_widgets_testkit::thumb_drag_test`'s module
    // docs for the invariant, and for why every virtualized view asserts it.
    use crate::styles::recipe_table_style as cp;
    let (mut tree, table, _) = build_table(500);
    teksilo_widgets_testkit::thumb_drag_test::assert_body_survives_thumb_drag(
        &mut tree,
        table,
        400.0,
        200.0,
        cp::HEADER_HEIGHT,
        "TableView",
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

// ── Module structure ───────────────────────────────────────────────────────

#[test]
fn builds_with_two_columns() {
    let (tree, table, _) = build_table(10);
    let b = tree.bounds(table);
    assert!((b.width - 400.0).abs() < 0.01, "got width {}", b.width);
    assert!((b.height - 200.0).abs() < 0.01, "got height {}", b.height);
}

// ── Layout ─────────────────────────────────────────────────────────────────

#[test]
fn fixed_plus_flex_split_pane_minus_scrollbar() {
    // Available 400 px, scrollbar reserves 12. Body = 388. id Fixed=60,
    // name Flex(1) gets 388 - 60 = 328.
    let (tree, table, _) = build_table(50);
    let info = tree.accessibility_node(table);
    assert_eq!(info.role(), Role::Grid);

    // Walk to the first row, then to its first cell, and check x/widths.
    let row_ids = first_visible_row_cells(&tree, table);
    assert_eq!(row_ids.len(), 2, "expected 2 cells in row");
    let id_cell = tree.bounds(row_ids[0]);
    let name_cell = tree.bounds(row_ids[1]);
    assert!((id_cell.width - 60.0).abs() < 0.5);
    assert!(
        (name_cell.width - 328.0).abs() < 0.5,
        "got {}",
        name_cell.width
    );
    assert!((id_cell.x).abs() < 0.5);
    assert!((name_cell.x - 60.0).abs() < 0.5);
}

#[test]
fn no_scrollbar_when_content_fits() {
    // 5 rows * 20 = 100 px content, viewport 200 — no scrollbar reserved.
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let model = rows(5);
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row_ids = first_visible_row_cells(&tree, table);
    let name_cell = tree.bounds(row_ids[1]);
    // name column gets full leftover (400 - 60 = 340) without scrollbar.
    assert!(
        (name_cell.width - 340.0).abs() < 0.5,
        "got {}",
        name_cell.width
    );
}

// ── Virtualization ─────────────────────────────────────────────────────────

#[test]
fn virtualizes_visible_window() {
    // 1000 rows, viewport 200, row_height 20 — only the visible window
    // (plus a small buffer) should materialise. Don't pin the upper
    // bound too tightly: the *first* build runs with the table's
    // default-viewport guess (600 px) before `layout_response` reports
    // the real layout viewport, exactly like `ListView` does today.
    // The first scroll event reduces the window to the strict bound;
    // until then the count can be ~35.
    let (tree, table, _) = build_table(1000);
    let row_count = count_role(&tree, table, Role::Row);
    assert!(row_count >= 10, "got {row_count} rows");
    assert!(
        row_count <= 50,
        "got {row_count} rows (expected virtualized)"
    );
    assert!(
        row_count < 1000,
        "TableView must virtualize, not materialise all rows"
    );
}

#[test]
fn rebuild_on_scroll_past_buffer() {
    let (mut tree, table, _model) = build_table(1000);
    let initial_rows = count_role(&tree, table, Role::Row);

    // Scroll the table by enough that we leave the buffered window.
    let signal = {
        let any = tree
            .widget_as_any(table)
            .expect("TableView exposes itself via as_any");
        let tv = any
            .downcast_ref::<TableView<Row>>()
            .expect("downcast to TableView<Row>");
        tv.scroll_y_signal().clone()
    };
    signal.set(2000.0);
    tree.request_frame();
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let after_rows = count_role(&tree, table, Role::Row);
    assert!(after_rows >= 10);

    // After scrolling, the rendered rows should *cover* y=2000. Each
    // row has bounds (y = row_idx * row_h - scroll). Verify at least
    // one of the materialised rows has its top within the viewport,
    // i.e., not all rows are still pinned at the original window.
    let direct_rows: Vec<_> = tree
        .children(table)
        .into_iter()
        .filter(|c| tree.accessibility_node(*c).role() == Role::Row)
        .collect();
    let any_in_viewport = direct_rows.iter().any(|id| {
        let b = tree.bounds(*id);
        b.y >= 0.0 && b.y < 200.0
    });
    assert!(
        any_in_viewport,
        "expected at least one materialised row to land inside the viewport after scroll"
    );

    let _ = initial_rows;
}

// ── Selection ──────────────────────────────────────────────────────────────

#[test]
fn selection_signal_reflects_select() {
    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    sel.select(2);
    sel.toggle(4);
    let s = sel.selected_indices();
    assert_eq!(s, vec![2, 4]);
}

#[test]
fn selection_auto_adjusts_on_insert() {
    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    sel.select(3);
    sel.toggle(7);
    model.insert(
        4,
        Row {
            id: 99,
            name: "inserted".into(),
        },
    );
    // Index 3 stays, 7 shifts to 8.
    assert_eq!(sel.selected_indices(), vec![3, 8]);
}

#[test]
fn selection_auto_adjusts_on_remove() {
    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    sel.select(3);
    sel.toggle(7);
    model.remove(3);
    // Index 3 was removed; 7 shifts to 6.
    assert_eq!(sel.selected_indices(), vec![6]);
}

// ── Accessibility ──────────────────────────────────────────────────────────

#[test]
fn root_role_is_grid_with_row_and_col_count() {
    // `Role::Grid`, not `Role::Table`: a table the keyboard can drive is the
    // interactive ARIA pattern, and `Role::Table` is the one role
    // `accesskit_consumer` will not treat as a selection container — so a
    // multi-select table announced that way exposed no selection to UIA.
    let (tree, table, _) = build_table(50);
    let info = tree.accessibility_node(table);
    assert_eq!(info.role(), Role::Grid);
    let row_count = count_role(&tree, table, Role::Row);
    let header_count = count_role(&tree, table, Role::ColumnHeader);
    let cell_count = count_role(&tree, table, Role::GridCell);
    // Header is on by default. Each body row carries 2
    // `Role::GridCell` children (the table has a row selection); the header
    // row carries 2 `Role::ColumnHeader` children. row_count includes the
    // header row.
    assert!(row_count >= 2);
    assert_eq!(header_count, 2, "two column headers");
    assert_eq!(
        cell_count,
        (row_count - 1) * 2,
        "{cell_count} body cells across {} body rows",
        row_count - 1
    );
}

/// The grid says whether its selection takes more than one row or cell, as
/// `TreeTableView`'s does: UIA's `CanSelectMultiple` reads it, and
/// `accesskit_windows` chooses `ElementAddedToSelection` over
/// `ElementSelected` from it. A multi-row table published false.
#[test]
fn a_multi_select_table_says_so_and_a_single_select_one_does_not() {
    fn published(mode: TableSelectionMode, model_multi: bool) -> bool {
        let mut table = TableView::new(rows(3))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(mode);
        if mode.is_cell_mode() {
            table = table.cell_selection(super::CellSelectionModel::new(if model_multi {
                TableSelectionMode::MultiCell
            } else {
                TableSelectionMode::SingleCell
            }));
        } else {
            table = table.selection(SelectionModel::new(if model_multi {
                SelectionMode::Multi
            } else {
                SelectionMode::Single
            }));
        }
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        tree.add(table);
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        let consumer = accesskit_consumer::Tree::new(tree.accessibility_tree_snapshot(), true);
        fn grid<'a>(
            node: accesskit_consumer::NodeRef<'a>,
        ) -> Option<accesskit_consumer::NodeRef<'a>> {
            if node.role() == Role::Grid {
                return Some(node);
            }
            node.children().find_map(grid)
        }
        grid(consumer.state().root())
            .expect("the table publishes a Grid")
            .is_multiselectable()
    }

    assert!(published(TableSelectionMode::MultiRow, true));
    assert!(published(TableSelectionMode::MultiCell, true));
    assert!(!published(TableSelectionMode::SingleRow, true));
    assert!(!published(TableSelectionMode::SingleCell, false));
    assert!(
        !published(TableSelectionMode::MultiRow, false),
        "a multi-row table handed a single model holds one row"
    );
}

/// A body row says which row it is and of how many, as `TreeTableView`'s
/// rows do, read the way an adapter reads it: the position from the row and
/// the set size from the nearest node above it that carries one. Its cells
/// read the row's cell count, not the table's row count.
#[test]
fn a_body_row_says_its_position_among_the_rows() {
    let (tree, _table, _) = build_table(50);
    let consumer = accesskit_consumer::Tree::new(tree.accessibility_tree_snapshot(), true);
    let filter = accesskit_consumer::common_filter;
    fn body_rows<'a>(
        node: accesskit_consumer::NodeRef<'a>,
        out: &mut Vec<accesskit_consumer::NodeRef<'a>>,
    ) {
        if node.role() == Role::Row && node.children().any(|c| c.role() == Role::GridCell) {
            out.push(node);
        }
        for child in node.children() {
            body_rows(child, out);
        }
    }
    let mut rows = Vec::new();
    body_rows(consumer.state().root(), &mut rows);
    assert!(rows.len() >= 3, "{} body rows realized", rows.len());
    for (i, row) in rows.iter().take(3).enumerate() {
        // AccessKit's position is zero-based; the adapters add the 1.
        assert_eq!(row.position_in_set(), Some(i), "row {i}");
        assert_eq!(row.size_of_set_from_container(&filter), Some(50), "row {i}");
        let cell = row
            .children()
            .find(|c| c.role() == Role::GridCell)
            .expect("a cell");
        assert_eq!(
            cell.size_of_set_from_container(&filter),
            Some(2),
            "a cell reads its row's cell count"
        );
    }
}

/// After a scroll, the rows realized deep in the table say their own
/// positions, not the first rows', and the set size stays the model's.
#[test]
fn a_body_row_keeps_its_position_after_a_scroll() {
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(500))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(p);
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::End, Modifiers::COMMAND);
    tree.layout(p);
    tree.layout(p);
    assert_eq!(read_focused_cell(&tree, table).map(|c| c.0), Some(499));

    let consumer = accesskit_consumer::Tree::new(tree.accessibility_tree_snapshot(), true);
    let filter = accesskit_consumer::common_filter;
    fn body_rows<'a>(
        node: accesskit_consumer::NodeRef<'a>,
        out: &mut Vec<accesskit_consumer::NodeRef<'a>>,
    ) {
        if node.role() == Role::Row && node.children().any(|c| c.role() == Role::GridCell) {
            out.push(node);
        }
        for child in node.children() {
            body_rows(child, out);
        }
    }
    let mut rows = Vec::new();
    body_rows(consumer.state().root(), &mut rows);
    assert!(!rows.is_empty());
    let mut positions: Vec<usize> = Vec::new();
    for row in &rows {
        // Both are AccessKit's zero-based numbers, and `row_index` counts the
        // header row first: body row `i` has row index `i + 1`, position `i`.
        let row_index = row.data().row_index().expect("a row index");
        let position = row.position_in_set().expect("a position");
        assert_eq!(position, row_index - 1, "row {row_index}");
        assert_eq!(row.size_of_set_from_container(&filter), Some(500));
        positions.push(position);
    }
    assert!(
        positions.contains(&499),
        "the last row is realized and says it is the last: {positions:?}"
    );
    assert!(
        positions.iter().all(|&p| p > 400),
        "only rows near the end are realized: {positions:?}"
    );
}

#[test]
fn rows_under_table_form_a_rowgroup_with_header_alongside() {
    // ARIA hierarchy: `Table > [Row(header), RowGroup > Row(body)*]`.
    // The header is a direct child of the table; body rows live one
    // level down, inside the `RowGroup` produced by the body pane —
    // this split is what lets the body re-virtualize without
    // destroying the scrollbar mid-thumb-drag (the body pane is a
    // sibling of the scrollbar, not its ancestor).
    let (tree, table, _) = build_table(5);
    // Direct children — exactly one header row, exactly one rowgroup.
    let direct_rows: Vec<_> = tree
        .children(table)
        .into_iter()
        .filter(|c| tree.accessibility_node(*c).role() == Role::Row)
        .collect();
    assert_eq!(direct_rows.len(), 1, "exactly one header Role::Row");
    let rowgroups: Vec<_> = tree
        .children(table)
        .into_iter()
        .filter(|c| tree.accessibility_node(*c).role() == Role::RowGroup)
        .collect();
    assert_eq!(rowgroups.len(), 1, "exactly one Role::RowGroup body pane");
    // Body rows live inside the rowgroup.
    let body_rows: Vec<_> = tree
        .children(rowgroups[0])
        .into_iter()
        .filter(|c| tree.accessibility_node(*c).role() == Role::Row)
        .collect();
    assert_eq!(body_rows.len(), 5, "five body rows inside the rowgroup");
}

#[test]
fn cells_carry_role_grid_cell_under_row() {
    // Each *body* Role::Row's children should all be Role::GridCell (the
    // table has a row selection, which its cells carry). The
    // header is also a `Role::Row` but its children are
    // `Role::ColumnHeader`, so we look at every row in the tree and
    // require *one of them* to be a body row whose children are all
    // cells.
    let (tree, table, _) = build_table(3);
    let mut walker = vec![table];
    let mut saw_body_row = false;
    while let Some(id) = walker.pop() {
        let info = tree.accessibility_node(id);
        if info.role() == Role::Row {
            let kids: Vec<_> = tree
                .children(id)
                .into_iter()
                .map(|c| tree.accessibility_node(c).role())
                .collect();
            if kids.iter().all(|&r| r == Role::ColumnHeader) {
                // Header row — skip.
            } else {
                for r in &kids {
                    assert_eq!(
                        *r,
                        Role::GridCell,
                        "body row child should be Role::GridCell"
                    );
                }
                saw_body_row = true;
            }
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    assert!(
        saw_body_row,
        "expected at least one body Role::Row in the tree"
    );
}

// ── Header / Sort / Resize ─────────────────────────────────────────────────

#[test]
fn header_strip_renders_one_column_header_per_column() {
    let (tree, table, _) = build_table(10);
    let header_count = count_role(&tree, table, Role::ColumnHeader);
    assert_eq!(header_count, 2, "one ColumnHeader per declared column");
}

#[test]
fn header_can_be_hidden() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .show_header(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(count_role(&tree, _table, Role::ColumnHeader), 0);
}

#[test]
fn header_label_appears_in_a11y_tree() {
    let (tree, table, _) = build_table(5);
    // Walk the tree, find the ColumnHeader for "id".
    let mut q = vec![table];
    let mut found_id = false;
    let mut found_name = false;
    while let Some(id) = q.pop() {
        let info = tree.accessibility_node(id);
        if info.role() == Role::ColumnHeader {
            match info.name() {
                Some("ID") => found_id = true,
                Some("Name") => found_name = true,
                _ => {}
            }
        }
        for c in tree.children(id) {
            q.push(c);
        }
    }
    assert!(found_id && found_name, "headers should expose their labels");
}

#[test]
fn sort_cycle_none_asc_desc_none() {
    let model = rows(5);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col().sortable(true))
            .add_column(name_col().sortable(true))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    // Drive the cycle imperatively (clicks are wired up but covered by
    // the integration-driven SortIndicator presence test below).
    let signal = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.sort_signal().clone()
    };
    assert_eq!(signal.get(), None);

    // Simulate "click on id header": cycle through Asc, Desc, None.
    let cycle = |s: &Signal<Option<(String, SortDirection)>>, col_id: &str| {
        let next = match s.get() {
            None => Some((col_id.to_string(), SortDirection::Ascending)),
            Some((id, SortDirection::Ascending)) if id == col_id => {
                Some((col_id.to_string(), SortDirection::Descending))
            }
            Some((id, SortDirection::Descending)) if id == col_id => None,
            Some(_) => Some((col_id.to_string(), SortDirection::Ascending)),
        };
        s.set(next);
    };
    cycle(&signal, "id");
    assert_eq!(
        signal.get(),
        Some(("id".to_string(), SortDirection::Ascending))
    );
    cycle(&signal, "id");
    assert_eq!(
        signal.get(),
        Some(("id".to_string(), SortDirection::Descending))
    );
    cycle(&signal, "id");
    assert_eq!(signal.get(), None);
}

#[test]
fn switching_sort_columns_resets_to_ascending() {
    let (tree, table, _) = build_table(5);
    let signal = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.sort_signal().clone()
    };
    signal.set(Some(("id".to_string(), SortDirection::Descending)));
    // Now "click" on name — match the cycle's "different column" branch.
    let next = match signal.get() {
        Some((id, _)) if id != "name" => Some(("name".to_string(), SortDirection::Ascending)),
        _ => unreachable!(),
    };
    signal.set(next);
    assert_eq!(
        signal.get(),
        Some(("name".to_string(), SortDirection::Ascending))
    );
}

#[test]
fn set_column_width_pins_column() {
    let (tree, table, _) = build_table(10);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_width("id", 120.0);
    }
    // Force another layout so the override propagates.
    let mut tree = tree;
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row_cells = first_visible_row_cells(&tree, table);
    let id_cell = tree.bounds(row_cells[0]);
    assert!(
        (id_cell.width - 120.0).abs() < 0.5,
        "got width {}",
        id_cell.width
    );
}

#[test]
fn clear_sort_returns_to_unsorted() {
    let (tree, table, _) = build_table(5);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    tv.set_sort(Some("id"), SortDirection::Ascending);
    assert!(tv.sort_signal().get().is_some());
    tv.clear_sort();
    assert!(tv.sort_signal().get().is_none());
}

#[test]
fn header_row_carries_role_row_with_index_one() {
    let (tree, table, _) = build_table(3);
    // Find the header row (the BodyRow / TableHeader whose first cell
    // carries Role::ColumnHeader).
    let mut q = vec![table];
    let mut found = false;
    while let Some(id) = q.pop() {
        let info = tree.accessibility_node(id);
        if info.role() == Role::Row {
            let kids: Vec<Role> = tree
                .children(id)
                .into_iter()
                .map(|c| tree.accessibility_node(c).role())
                .collect();
            if kids.contains(&Role::ColumnHeader) {
                found = true;
                break;
            }
        }
        for c in tree.children(id) {
            q.push(c);
        }
    }
    assert!(
        found,
        "expected one Role::Row whose children are ColumnHeaders"
    );
}

// ── Reorder + pinned-side ──────────────────────────────────────────────────

#[test]
fn declared_order_is_default_display_order() {
    let (tree, table, _) = build_table(3);
    let row_cells = first_visible_row_cells(&tree, table);
    // first_visible_row_cells finds the FIRST `Role::Row` walked (the
    // `best.is_none()` guard). Its cells are in display order =
    // declaration order: id (60 px) then name (rest).
    let id_cell = tree.bounds(row_cells[0]);
    let name_cell = tree.bounds(row_cells[1]);
    assert!(id_cell.x < name_cell.x);
}

#[test]
fn pinned_leading_moves_to_front() {
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            // Declaration: id, name. Trailing-pinned `id` should still
            // visually trail name once we mark it Trailing.
            .add_column(
                Column::<Row>::new("id", lit!("ID"), |row, _: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!(row.id.to_string())))
                })
                .width(ColumnWidth::Fixed(60.0))
                .pinned(super::PinnedSide::Trailing),
            )
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row_cells = first_visible_row_cells(&tree, table);
    // After pinning id Trailing: name comes first, id comes last.
    let first = tree.bounds(row_cells[0]); // name
    let second = tree.bounds(row_cells[1]); // id (pinned trailing)
    assert!(first.x < second.x);
    assert!(
        (second.width - 60.0).abs() < 0.5,
        "id width pinned at 60 — got {}",
        second.width
    );
}

#[test]
fn dropping_a_column_at_either_end_of_an_unpinned_strip_moves_it_without_pinning() {
    // The drop handler classifies the landing slot into a pane. With nothing
    // pinned there is no leading pane and the middle pane runs to the end of
    // the strip, so a drop at either end must be a plain move; it used to pin
    // the column Leading (slot 0) or Trailing (past the last midpoint).
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    fn fixed_col(id: &'static str) -> Column<Row> {
        Column::<Row>::new(id, lit!(id), |row, _: &CellContext| {
            Box::new(TextWidget::new(lit!(row.name.clone())))
        })
        .width(ColumnWidth::Fixed(100.0))
    }
    fn drag_header(tree: &mut WidgetTree, from_x: f32, to_x: f32) {
        let y = cp::HEADER_HEIGHT * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(from_x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        // Stepped, like a real pointer: the reorder drag is armed by the
        // pressed cell on the first move past the threshold, so that move
        // has to land while the pointer is still over it.
        for i in 1..=10 {
            let x = from_x + (to_x - from_x) * i as f32 / 10.0;
            tree.dispatch_event(WidgetEvent::pointer_move(Point::new(x, y)));
        }
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(to_x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
    }
    fn state(tree: &WidgetTree, table: WidgetId) -> (Vec<String>, Vec<String>) {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        let mut pinned: Vec<String> = tv.column_pinning_signal().get().into_keys().collect();
        pinned.sort();
        (tv.column_order_signal().get(), pinned)
    }

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(3))
            .add_column(fixed_col("a"))
            .add_column(fixed_col("b"))
            .add_column(fixed_col("c"))
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);

    // `c` (x 200..300) to the very front.
    drag_header(&mut tree, 250.0, 10.0);
    tree.layout(proposal);
    let (order, pinned) = state(&tree, table);
    assert_eq!(order, vec!["c", "a", "b"]);
    assert!(
        pinned.is_empty(),
        "a drop at the front must not pin; got {pinned:?}"
    );

    // `c` (now x 0..100) past the last column's midpoint, into the dead space.
    drag_header(&mut tree, 50.0, 380.0);
    tree.layout(proposal);
    let (order, pinned) = state(&tree, table);
    assert_eq!(order, vec!["a", "b", "c"]);
    assert!(
        pinned.is_empty(),
        "a drop at the end must not pin; got {pinned:?}"
    );

    // A pane that *does* exist keeps accepting drops: pin `a` Leading, then
    // drop `b` at the front — inside the leading pane — and it pins too.
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_pinning("a", super::PinnedSide::Leading);
    }
    tree.layout(proposal);
    drag_header(&mut tree, 150.0, 10.0);
    tree.layout(proposal);
    let (order, pinned) = state(&tree, table);
    assert_eq!(
        pinned,
        vec!["a", "b"],
        "a drop inside a real leading pane pins"
    );
    assert_eq!(order, vec!["b", "a", "c"]);
}

#[test]
fn set_column_order_reorders_display() {
    // Three columns: id (decl 0), name (decl 1), extra (decl 2).
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col()) // 60
            .add_column(name_col())
            .add_column(
                Column::<Row>::new("extra", lit!("Extra"), |_row, _: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!("…")))
                })
                .width(ColumnWidth::Fixed(40.0)),
            )
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    // Reorder display → ["extra", "id", "name"].
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_order(vec![
            "extra".to_string(),
            "id".to_string(),
            "name".to_string(),
        ]);
    }
    let mut tree = tree;
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row_cells = first_visible_row_cells(&tree, table);
    let first = tree.bounds(row_cells[0]); // extra
    let second = tree.bounds(row_cells[1]); // id
    let third = tree.bounds(row_cells[2]); // name
    assert!(
        (first.width - 40.0).abs() < 0.5,
        "extra width 40 — got {}",
        first.width
    );
    assert!(
        (second.width - 60.0).abs() < 0.5,
        "id width 60 — got {}",
        second.width
    );
    assert!(third.width > 100.0, "name fills the rest");
    // x-axis ordering preserved.
    assert!(first.x < second.x);
    assert!(second.x < third.x);
}

#[test]
fn set_column_pinning_relocates_column() {
    let (tree, table, _) = build_table(3);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        // Move `name` to Trailing — it should swap to the right.
        tv.set_column_pinning("name", super::PinnedSide::Trailing);
    }
    let mut tree = tree;
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row_cells = first_visible_row_cells(&tree, table);
    // Now: id (None) first, name (Trailing) last. With only two
    // columns, name is the trailing-pinned tail.
    let id_cell = tree.bounds(row_cells[0]);
    let name_cell = tree.bounds(row_cells[1]);
    assert!(id_cell.x < name_cell.x);
}

#[test]
fn cycle_pinning_back_to_none_via_signal_clear() {
    let (tree, table, _) = build_table(3);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_pinning("id", super::PinnedSide::Leading);
        assert_eq!(
            tv.column_pinning_signal().get().get("id").copied(),
            Some(super::PinnedSide::Leading)
        );
        // Clear it.
        tv.set_column_pinning("id", super::PinnedSide::None);
        assert_eq!(tv.column_pinning_signal().get().get("id").copied(), None);
    }
}

#[test]
fn set_column_pinning_unpins_a_column_declared_pinned() {
    // `id` declares Leading; the order list puts `name` first, so the
    // unpinned pane shows where `id` lands once it leaves the leading one.
    let tv = TableView::new(rows(3))
        .add_column(id_col().pinned(super::PinnedSide::Leading))
        .add_column(name_col());
    tv.set_column_order(vec!["name".into(), "id".into()]);
    assert_eq!(tv.display_order(), vec![0, 1]);

    // Off its declared side: an entry, `None` included, as a drag writes.
    tv.set_column_pinning("id", super::PinnedSide::None);
    assert_eq!(
        tv.column_pinning_signal().get().get("id").copied(),
        Some(super::PinnedSide::None)
    );
    assert_eq!(
        tv.display_order(),
        vec![1, 0],
        "unpinned, it follows the order"
    );

    // Back on its declared side: no entry.
    tv.set_column_pinning("id", super::PinnedSide::Leading);
    assert!(tv.column_pinning_signal().get().is_empty());
    assert_eq!(tv.display_order(), vec![0, 1]);
}

#[test]
fn column_order_signal_persists_after_data_change() {
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_order(vec!["name".to_string(), "id".to_string()]);
    }
    // Mutate the underlying source — the order should NOT reset.
    model.push(Row {
        id: 999,
        name: "z".into(),
    });
    let mut tree = tree;
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(
        tv.column_order_signal().get(),
        vec!["name".to_string(), "id".to_string()]
    );
}

#[test]
fn unknown_column_id_in_order_signal_is_ignored() {
    let (tree, table, _) = build_table(3);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        // Include a phantom id; the ColumnSolver should still produce
        // widths for the two real columns.
        tv.set_column_order(vec![
            "nope".to_string(),
            "name".to_string(),
            "id".to_string(),
        ]);
    }
    let mut tree = tree;
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row_cells = first_visible_row_cells(&tree, table);
    assert_eq!(row_cells.len(), 2, "phantom id was skipped");
}

// ── Keyboard / focused cell / cell selection ───────────────────────────────

use teksilo_core::event::{Key, Modifiers};

fn focus_at(tree: &mut WidgetTree, table: WidgetId, row: usize, col: usize) {
    tree.focus(table);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    tv.set_focused_cell(row, col);
}

fn read_focused_cell(tree: &WidgetTree, table: WidgetId) -> Option<(usize, usize)> {
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    tv.focused_cell_signal().get()
}

#[test]
fn first_arrow_lands_on_an_end_cell_instead_of_skipping_it() {
    // "No cursor yet" is not "cursor on (0, 0)". Collapsing the two (the old
    // `focused_cell.get().unwrap_or((0, 0))`) meant the first ArrowDown stepped
    // to row 1 — skipping row 0 — the first ArrowUp was a DEAD KEY
    // (`prev_row(0)` is `None`, so nothing happened at all), and the first
    // ArrowRight skipped the leading column. Each arrow must now land ON the
    // end cell it enters from. Table is 10 rows × 2 columns.
    use teksilo_core::event::{Key, Modifiers};

    for (key, want, what) in [
        (
            Key::ArrowDown,
            (0, 0),
            "first ArrowDown enters at the first row",
        ),
        (Key::ArrowUp, (9, 0), "first ArrowUp enters at the last row"),
        (
            Key::ArrowRight,
            (0, 0),
            "first ArrowRight enters at the leading column",
        ),
        (
            Key::ArrowLeft,
            (0, 1),
            "first ArrowLeft enters at the trailing column",
        ),
    ] {
        let (mut tree, table, _) = build_table(10);
        // Focus the VIEW, but set no cell cursor.
        tree.focus(table);
        assert_eq!(
            read_focused_cell(&tree, table),
            None,
            "precondition: no cell cursor yet"
        );

        tree.press_key(key, Modifiers::NONE);
        assert_eq!(read_focused_cell(&tree, table), Some(want), "{what}");
    }
}

#[test]
fn arrow_keys_move_focused_cell() {
    let (mut tree, table, _) = build_table(10);
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 1)));
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 1)));
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
}

#[test]
fn arrow_keys_clamp_at_edges() {
    let (mut tree, table, _) = build_table(3);
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
    focus_at(&mut tree, table, 2, 1);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((2, 1)));
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((2, 1)));
}

#[test]
fn ctrl_arrow_moves_cursor_without_touching_selection() {
    // Explorer/Finder convention: Ctrl+Arrow repositions the keyboard
    // cursor without touching selection; plain Arrow keeps its existing
    // select-follow behavior.
    let model = rows(5);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    sel.select(0);
    assert_eq!(sel.selected_indices(), vec![0]);

    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((1, 0)),
        "cursor advances"
    );
    assert_eq!(
        sel.selected_indices(),
        vec![0],
        "Ctrl+Arrow must not touch selection"
    );

    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(read_focused_cell(&tree, table), Some((2, 0)));
    assert_eq!(
        sel.selected_indices(),
        vec![0],
        "still untouched after a second Ctrl+Arrow"
    );

    // Plain Arrow (no Ctrl) resumes select-follow from wherever the
    // Ctrl+Arrow walk left the cursor.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((3, 0)));
    assert_eq!(
        sel.selected_indices(),
        vec![3],
        "plain Arrow selects the row it lands on"
    );
}

#[test]
fn ctrl_space_toggles_the_cursor_row_after_a_ctrl_arrow_move() {
    let model = rows(5);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((2, 0)),
        "cursor at row 2, nothing selected yet"
    );
    assert!(sel.selected_indices().is_empty());

    tree.press_key(Key::Space, Modifiers::CTRL);
    assert_eq!(
        sel.selected_indices(),
        vec![2],
        "Ctrl+Space toggles the focused row on"
    );

    tree.press_key(Key::Space, Modifiers::CTRL);
    assert!(
        sel.selected_indices().is_empty(),
        "Ctrl+Space toggles it back off"
    );
}

/// Ctrl+Space and Space in a `MultiRow` table add the focused row to the rows
/// already selected, and take it out again, leaving the others: the "one
/// Ctrl+Space at a time" assembly the keyboard contract promises. Both used to
/// replace the selection with the focused row alone.
#[test]
fn ctrl_space_and_space_add_the_focused_row_to_a_multi_row_selection() {
    for mods in [Modifiers::CTRL, Modifiers::NONE] {
        let model = rows(6);
        let sel = SelectionModel::new(SelectionMode::Multi);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(model)
                .add_column(id_col())
                .add_column(name_col())
                .row_height(20.0)
                .selection_mode(TableSelectionMode::MultiRow)
                .selection(sel.clone()),
        );
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        focus_at(&mut tree, table, 0, 0);
        sel.select(0);
        tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
        assert_eq!(sel.selected_indices(), vec![0, 1]);
        tree.press_key(Key::ArrowDown, Modifiers::CTRL);
        tree.press_key(Key::ArrowDown, Modifiers::CTRL);
        assert_eq!(read_focused_cell(&tree, table), Some((3, 0)));

        tree.press_key(Key::Space, mods);
        assert_eq!(
            sel.selected_indices(),
            vec![0, 1, 3],
            "{mods:?}+Space adds the focused row and keeps the others"
        );

        tree.press_key(Key::Space, mods);
        assert_eq!(
            sel.selected_indices(),
            vec![0, 1],
            "{mods:?}+Space takes the focused row out and keeps the others"
        );
    }
}

/// Enter with no `on_row_activate` selects the focused row alone, the way
/// `ListView`'s Enter selects before it activates, and never toggles: a
/// second Enter keeps it selected.
#[test]
fn enter_with_nothing_to_activate_selects_the_focused_row_alone() {
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(6))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    sel.select(0);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    assert_eq!(sel.selected_indices(), vec![0, 1]);

    tree.press_key(Key::Enter, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![3], "the focused row alone");
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![3], "Enter never toggles");
}

/// In a `MultiCell` table Enter with nothing to activate selects the focused
/// cell alone, and never toggles it.
#[test]
fn enter_with_nothing_to_activate_selects_the_focused_cell_alone() {
    let cs = super::CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(6))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 1, 1);
    cs.select(0, 0);
    cs.toggle(1, 1);
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert!(cs.is_selected(1, 1));
    assert!(!cs.is_selected(0, 0), "the focused cell alone");
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert!(cs.is_selected(1, 1), "Enter never toggles");
}

/// Space in a `SingleRow` table selects the focused row and keeps it
/// selected on a second press, as Space does in a single-selection
/// `ListView`.
#[test]
fn space_in_a_single_row_table_selects_and_keeps_the_row() {
    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 2, 0);
    sel.clear();
    tree.press_key(Key::Space, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![2]);
    tree.press_key(Key::Space, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![2], "a second Space keeps it");
}

/// Space in a `MultiCell` table adds the focused cell to the cells already
/// selected and takes it out again, leaving the others.
#[test]
fn space_toggles_the_focused_cell_in_a_multi_cell_selection() {
    let cs = super::CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(6))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 2, 1);
    cs.select(0, 0);
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(cs.is_selected(2, 1), "Space adds the focused cell");
    assert!(cs.is_selected(0, 0), "and keeps the others");
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(!cs.is_selected(2, 1), "Space takes it back out");
    assert!(cs.is_selected(0, 0), "and still keeps the others");
}

/// The row Space adds becomes the anchor, so Shift+arrow extends from it and
/// keeps the rows picked before: "Ctrl+arrow away, Space, Shift+arrow".
#[test]
fn shift_arrow_after_space_extends_from_the_row_space_added() {
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(8))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    sel.select(0);
    for _ in 0..3 {
        tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    }
    tree.press_key(Key::Space, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![0, 3]);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(
        sel.selected_indices(),
        vec![0, 3, 4, 5],
        "extends from row 3 and keeps row 0"
    );
    tree.press_key(Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(
        sel.selected_indices(),
        vec![0, 3, 4],
        "and shrinks back to it"
    );
}

#[test]
fn row_click_moves_focus_so_arrow_nav_resumes_there() {
    // Guards that a click moves the keyboard-navigation cursor (`focused_cell`,
    // the arrow-nav origin) to the clicked row, so the next Arrow resumes from
    // there and not from the stale cursor / row 0. In TableView this is provided
    // by the per-cell pointer handler (fires on every cell click, all modes) —
    // unlike TreeTableView, whose row handler must sync it explicitly.
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{PointerButton, WidgetEvent};

    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(table);

    // Click row 3's body: rows are 20px tall and start below the header.
    let click_y = cp::HEADER_HEIGHT + 3.0 * 20.0 + 10.0;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(100.0, click_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(100.0, click_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    assert_eq!(sel.selected_indices(), vec![3], "click selects row 3");
    assert_eq!(
        read_focused_cell(&tree, table).map(|(r, _)| r),
        Some(3),
        "click must move the nav cursor to the clicked row"
    );

    // ArrowDown resumes from the clicked row (3 → 4), not from row 0 → 1.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        sel.selected_indices(),
        vec![4],
        "ArrowDown after a click resumes from the clicked row (3 → 4)"
    );
}

#[test]
fn home_end_reach_the_first_and_last_row_when_rows_are_the_unit() {
    // A row-selection table has no cell cursor for "start of the row" to mean
    // anything against, so Home is the first *row* — which is what Explorer's
    // details view and every list control do. The column is carried along
    // rather than reset, since nothing here selects a column.
    let (mut tree, table, _) = build_table(5);
    focus_at(&mut tree, table, 1, 1);
    tree.press_key(Key::End, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((4, 1)));
    tree.press_key(Key::Home, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 1)));
}

#[test]
fn home_end_jump_within_row_when_cells_are_the_unit() {
    // With a cell cursor the row *is* a navigable unit, so Home is its start —
    // the ARIA grid rule, and Qt's `QTableView`.
    let (mut tree, table, _) = build_cell_table(5);
    focus_at(&mut tree, table, 1, 0);
    tree.press_key(Key::End, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 1)));
    tree.press_key(Key::Home, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
}

#[test]
fn ctrl_home_end_jump_to_corners_in_a_cell_grid() {
    let (mut tree, table, _) = build_cell_table(5);
    focus_at(&mut tree, table, 2, 1);
    tree.press_key(Key::End, Modifiers::COMMAND);
    assert_eq!(read_focused_cell(&tree, table), Some((4, 1)));
    tree.press_key(Key::Home, Modifiers::COMMAND);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
}

/// A row table over `n` rows in `mode`, holding a `model_mode` selection
/// model, focused on `row` with that row selected.
fn row_table(
    n: u32,
    mode: TableSelectionMode,
    model_mode: teksilo_data::SelectionMode,
    row: usize,
) -> (WidgetTree, WidgetId, teksilo_data::SelectionModel) {
    let sel = teksilo_data::SelectionModel::new(model_mode);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(n))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(mode)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, row, 0);
    sel.select(row);
    (tree, table, sel)
}

/// In a table that holds one row the accelerator has nothing to assemble, so
/// every navigation chord moves the selection with the cursor — the arrows,
/// which read literal Control, and the edge-and-page keys, which read the
/// platform accelerator. The row announced stays the row selected.
#[test]
fn a_single_row_table_moves_the_selection_with_every_navigation_chord() {
    let (mut tree, table, sel) =
        row_table(30, TableSelectionMode::SingleRow, SelectionMode::Single, 3);

    // Each chord moves from where the previous one left the two, so every
    // press has somewhere to go.
    for (key, mods) in [
        (Key::ArrowDown, Modifiers::CTRL),
        (Key::End, Modifiers::COMMAND),
        (Key::ArrowUp, Modifiers::CTRL),
        (Key::Home, Modifiers::COMMAND),
        (Key::PageDown, Modifiers::COMMAND),
        (Key::PageUp, Modifiers::COMMAND),
    ] {
        let before = sel.selected_indices();
        tree.press_key(key, mods);
        let selected = sel.selected_indices();
        assert_ne!(
            selected, before,
            "{key:?} with {mods:?} moves the selection"
        );
        let cursor_row = read_focused_cell(&tree, table).map(|(row, _)| row);
        assert_eq!(
            selected,
            cursor_row.into_iter().collect::<Vec<_>>(),
            "onto the cursor's row, after {key:?}"
        );
    }
}

/// The mode and the model are set separately, so either can hold a table to
/// one row. A table left in its default `MultiRow` can be handed a `Single`
/// model, which holds one row whatever the mode says; a `SingleRow` table
/// holds one whatever its model allows. The accelerator reads both that way.
#[test]
fn a_table_whose_mode_or_model_holds_one_row_moves_the_selection_with_the_cursor() {
    for (mode, model_mode) in [
        (TableSelectionMode::MultiRow, SelectionMode::Single),
        (TableSelectionMode::SingleRow, SelectionMode::Multi),
    ] {
        let (mut tree, table, sel) = row_table(10, mode, model_mode, 3);
        tree.press_key(Key::End, Modifiers::COMMAND);
        assert_eq!(read_focused_cell(&tree, table), Some((9, 0)));
        assert_eq!(
            sel.selected_indices(),
            vec![9],
            "a {mode:?} table over a {model_mode:?} model"
        );
    }
}

/// A cell table in `mode` over five rows and two columns, holding a
/// `model_mode` cell model, focused on (2, 1) with that cell selected.
fn cell_table(
    mode: TableSelectionMode,
    model_mode: TableSelectionMode,
) -> (WidgetTree, WidgetId, super::CellSelectionModel) {
    let cs = super::CellSelectionModel::new(model_mode);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(mode)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 2, 1);
    cs.select(2, 1);
    (tree, table, cs)
}

fn selected_cells(cs: &super::CellSelectionModel) -> Vec<(usize, usize)> {
    cs.selection_signal().get().into_iter().collect()
}

/// A single-cell table the same way, where the accelerator still escalates
/// `Home` to the corner and all four arrows move the cell cursor.
#[test]
fn a_single_cell_table_moves_the_selected_cell_with_the_cursor() {
    let (mut tree, table, cs) = cell_table(
        TableSelectionMode::SingleCell,
        TableSelectionMode::SingleCell,
    );

    // Each chord moves from where the previous one left the two.
    for (key, mods, cell) in [
        (Key::Home, Modifiers::COMMAND, (0, 0)),
        (Key::ArrowRight, Modifiers::CTRL, (0, 1)),
        (Key::ArrowDown, Modifiers::CTRL, (1, 1)),
        (Key::ArrowLeft, Modifiers::CTRL, (1, 0)),
        (Key::ArrowUp, Modifiers::CTRL, (0, 0)),
    ] {
        tree.press_key(key, mods);
        assert_eq!(read_focused_cell(&tree, table), Some(cell), "{key:?}");
        assert_eq!(selected_cells(&cs), vec![cell], "{key:?} selects the cell");
    }
}

/// And the cell twin of the row case: a table whose mode or whose cell model
/// holds one cell moves that cell with the cursor.
#[test]
fn a_table_whose_mode_or_model_holds_one_cell_moves_the_selection_with_the_cursor() {
    for (mode, model_mode) in [
        (
            TableSelectionMode::MultiCell,
            TableSelectionMode::SingleCell,
        ),
        (
            TableSelectionMode::SingleCell,
            TableSelectionMode::MultiCell,
        ),
    ] {
        let (mut tree, table, cs) = cell_table(mode, model_mode);
        tree.press_key(Key::ArrowDown, Modifiers::CTRL);
        assert_eq!(read_focused_cell(&tree, table), Some((3, 1)));
        assert_eq!(
            selected_cells(&cs),
            vec![(3, 1)],
            "a {mode:?} table over a {model_mode:?} cell model"
        );
    }
}

/// A selection the application writes moves the table's cell cursor onto it,
/// in a single-row table, keeping the cursor's column. The cursor is the
/// table's active descendant, so a screen reader follows it there. A table
/// that holds several rows keeps its cursor where the user left it.
#[test]
fn a_selection_set_from_outside_moves_the_table_cursor_in_single_mode() {
    let (mut tree, table, sel) =
        row_table(10, TableSelectionMode::SingleRow, SelectionMode::Single, 3);
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((3, 1)));

    sel.select(7);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((7, 1)),
        "the cursor is on the selected row, in the same column"
    );
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![8]);

    let (mut tree, table, sel) =
        row_table(10, TableSelectionMode::MultiRow, SelectionMode::Multi, 3);
    sel.select(7);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((3, 0)),
        "a multi-row cursor stays"
    );
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(sel.selected_indices(), vec![4]);
}

/// A table in `TableSelectionMode::None` selects nothing of its own, so a
/// model it is handed — one another view drives, say — does not move its
/// cursor.
#[test]
fn a_table_that_selects_nothing_leaves_its_cursor_alone() {
    let (tree, table, sel) = row_table(10, TableSelectionMode::None, SelectionMode::Single, 3);
    sel.select(7);
    assert_eq!(read_focused_cell(&tree, table), Some((3, 0)));
}

/// A single-cell table moves its cursor onto a cell the application selects.
#[test]
fn a_cell_set_from_outside_moves_the_table_cursor_in_single_mode() {
    let (tree, table, cs) = cell_table(
        TableSelectionMode::SingleCell,
        TableSelectionMode::SingleCell,
    );
    cs.select(4, 0);
    assert_eq!(read_focused_cell(&tree, table), Some((4, 0)));
}

/// The cell twin of the grid's redirect case: the table reads the live cell
/// selection, not the value a notification carries, because an observer
/// registered before it may have rewritten the selection in between.
#[test]
fn a_redirected_cell_selection_takes_the_table_cursor_where_it_ended() {
    let cs = super::CellSelectionModel::new(TableSelectionMode::SingleCell);
    let redirect_to = cs.clone();
    let _redirect = cs.selection_signal().observe(move |selected| {
        if selected.contains(&(4, 0)) {
            redirect_to.select(3, 1);
        }
    });
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 2, 1);
    cs.select(2, 1);

    cs.select(4, 0);
    assert_eq!(selected_cells(&cs), vec![(3, 1)]);
    assert_eq!(read_focused_cell(&tree, table), Some((3, 1)));
}

/// A keyed selection follows its row through a sort without being written, so
/// no selection observer hears it. The table's data observer puts the cursor
/// back on it, or the table would announce whatever row the sort moved under
/// the cursor.
#[test]
fn a_keyed_single_row_table_keeps_its_cursor_on_the_selection_through_a_sort() {
    use teksilo_data::{KeyedSelectionModel, SortFilterListModel};
    let proxy = SortFilterListModel::new(rows(10))
        .with_comparator("id", |a: &Row, b: &Row| a.id.cmp(&b.id));
    let keyed = KeyedSelectionModel::<usize>::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::from_source_keyed(proxy.clone(), keyed.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 3, 1);
    keyed.select(3);

    proxy.set_sort(Some("id"), SortDirection::Descending);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((6, 1)),
        "row id 3 sorts to position 6, and the cursor goes with it"
    );
}

/// A table never shifted its cursor on a data change. In a single-row table
/// it now follows the selection, which the model shifts past an insert above
/// it, so the cursor stays on its row.
#[test]
fn an_insert_above_the_cursor_brings_it_along_in_a_single_row_table() {
    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 3, 0);
    sel.select(3);

    model.insert(
        0,
        Row {
            id: 99,
            name: "new".into(),
        },
    );
    assert_eq!(sel.selected_indices(), vec![4]);
    assert_eq!(read_focused_cell(&tree, table), Some((4, 0)));
}

#[test]
fn the_accelerator_moves_the_row_cursor_without_selecting() {
    use teksilo_data::{SelectionMode, SelectionModel};
    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 3, 0);
    sel.select(3);

    tree.press_key(Key::End, Modifiers::COMMAND);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((9, 0)),
        "cursor moved"
    );
    assert_eq!(sel.selected_indices(), vec![3], "selection did not");

    // And Shift+End extends from the anchor instead.
    tree.press_key(Key::End, Modifiers::SHIFT);
    assert_eq!(sel.selected_indices(), (3..=9).collect::<Vec<_>>());
    tree.press_key(Key::Home, Modifiers::SHIFT);
    assert_eq!(
        sel.selected_indices(),
        (0..=3).collect::<Vec<_>>(),
        "reversing shrinks the range"
    );
}

/// The same fixture as `build_table`, in Excel-style cell selection.
fn build_cell_table(n: u32) -> (WidgetTree, WidgetId, ListModel<Row>) {
    let model = rows(n);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(super::CellSelectionModel::new(
                TableSelectionMode::MultiCell,
            )),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    (tree, table, model)
}

fn read_scroll(tree: &WidgetTree, table: WidgetId) -> f32 {
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    tv.scroll_y_signal().get()
}

#[test]
fn arrow_nav_scroll_follows_focused_row() {
    // 100 rows × 20 px in a 200 px viewport. Walking the focus down past
    // the visible window must scroll to keep the focused row visible
    // ("selection always visible") — the behavior ListView / TreeView
    // already have. Regression for: TableView keyboard nav left scroll_y
    // untouched, so the focused row marched off-screen.
    let model = rows(100);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    focus_at(&mut tree, table, 0, 0);
    assert_eq!(read_scroll(&tree, table), 0.0, "starts at top");

    // Arrow down to row 20 — far below the ~10-row viewport.
    for _ in 0..20 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        tree.layout(proposal);
    }
    assert_eq!(read_focused_cell(&tree, table), Some((20, 0)));
    let scroll = read_scroll(&tree, table);
    assert!(
        scroll > 200.0,
        "arrow-down nav must scroll to reveal row 20, got {scroll}"
    );

    // Ctrl+Home returns focus AND scroll to the very top.
    tree.press_key(Key::Home, Modifiers::COMMAND);
    tree.layout(proposal);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
    assert_eq!(
        read_scroll(&tree, table),
        0.0,
        "Ctrl+Home must scroll back to the top"
    );

    // Ctrl+End jumps focus AND scroll to reveal the last row. The column is
    // carried rather than reset: this table selects rows, so there is no cell
    // cursor for "the last column" to be the corner of.
    tree.press_key(Key::End, Modifiers::COMMAND);
    tree.layout(proposal);
    assert_eq!(read_focused_cell(&tree, table), Some((99, 0)));
    assert!(
        read_scroll(&tree, table) > 0.0,
        "Ctrl+End must scroll to reveal the last row"
    );
}

#[test]
fn type_ahead_jumps_focus_to_matching_row() {
    let model = ListModel::from_vec(vec![
        Row {
            id: 0,
            name: "Apple".into(),
        },
        Row {
            id: 1,
            name: "Banana".into(),
        },
        Row {
            id: 2,
            name: "Cherry".into(),
        },
        Row {
            id: 3,
            name: "Cranberry".into(),
        },
    ]);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(name_col())
            .row_height(20.0)
            .type_ahead_label(|r: &Row| r.name.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);

    // 'c' → Cherry (first row after 0 starting with c).
    tree.press_key(Key::C, Modifiers::NONE);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((2, 0)),
        "'c' → Cherry"
    );
    // 'r' within the timeout → buffer "cr" → Cranberry.
    tree.press_key(Key::R, Modifiers::NONE);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((3, 0)),
        "'cr' → Cranberry"
    );
}

#[test]
fn page_down_advances_focus_and_scroll() {
    // 100 rows × 20 px in a 200 px viewport: 10 rows per page.
    let model = rows(100);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);

    let scroll_before = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_y_signal().get()
    };
    tree.press_key(Key::PageDown, Modifiers::NONE);
    let after_pos = read_focused_cell(&tree, table).unwrap();
    let scroll_after = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_y_signal().get()
    };
    assert!(
        after_pos.0 > 0,
        "PageDown must advance focused row (got {after_pos:?})"
    );
    assert!(
        scroll_after > scroll_before,
        "PageDown must scroll forward (was {scroll_before}, now {scroll_after})"
    );
}

#[test]
fn space_toggles_row_selection_at_focus() {
    let model = rows(5);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 2, 0);
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(sel.is_selected(2));
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(!sel.is_selected(2));
}

#[test]
fn keyed_selection_stores_row_key_not_index() {
    // from_source_keyed wires a KeyedSelectionModel<S::Key>: Space on the
    // focused row toggles the row's KEY, not its index (here keys differ from
    // indices, so a key mix-up would be caught).
    use std::rc::Rc;
    use teksilo_core::ObserverHandle;
    use teksilo_data::{KeyedSelectionModel, ListDataSource, SelectionMode};

    struct KeyedRowSource {
        rows: Vec<(u64, Row)>, // (stable key, row)
    }
    impl ListDataSource for KeyedRowSource {
        type Item = Row;
        type Key = u64;
        fn len(&self) -> usize {
            self.rows.len()
        }
        fn with_item<R>(&self, i: usize, f: impl FnOnce(&Row) -> R) -> Option<R> {
            self.rows.get(i).map(|(_, r)| f(r))
        }
        fn key_at(&self, i: usize) -> Option<u64> {
            self.rows.get(i).map(|(k, _)| *k)
        }
        fn index_of(&self, key: &u64) -> Option<usize> {
            self.rows.iter().position(|(k, _)| k == key)
        }
        fn observe_changes(
            &self,
            _f: impl Fn(&teksilo_data::DataChange) + 'static,
        ) -> ObserverHandle {
            ObserverHandle::new(Rc::new(()) as Rc<dyn std::any::Any>, 0, Rc::new(|_| {}))
        }
    }

    let keyed = KeyedSelectionModel::<u64>::new(SelectionMode::Multi);
    let source = KeyedRowSource {
        rows: (0..5)
            .map(|i| {
                (
                    500 + i as u64 * 100,
                    Row {
                        id: i,
                        name: format!("row {i}"),
                    },
                )
            })
            .collect(),
    };
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::from_source_keyed(source, keyed.clone())
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Focus row 2 (key 700) and toggle it.
    focus_at(&mut tree, table, 2, 0);
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(
        keyed.is_selected(&700),
        "the row KEY is selected, not the index"
    );
    assert!(!keyed.is_selected(&2), "the index is not used as a key");
}

#[test]
fn shift_arrow_extends_multi_row_selection() {
    let model = rows(10);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 2, 0);
    sel.select(2);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    let s = sel.selected_indices();
    assert!(s.contains(&2));
    assert!(s.contains(&4));
    assert!(s.len() >= 3, "expected 2..4 selected, got {s:?}");
}

#[test]
fn ctrl_a_selects_all_rows_in_multi_mode() {
    let model = rows(5);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(sel.count(), 5);
}

#[test]
fn escape_clears_focus() {
    let (mut tree, table, _) = build_table(3);
    focus_at(&mut tree, table, 1, 1);
    tree.press_key(Key::Escape, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), None);
}

#[test]
fn tab_moves_to_next_cell_with_row_wrap() {
    let (mut tree, table, _) = build_table(3);
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::Tab, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 1)));
    // Past the last column → wraps to next row, col 0.
    tree.press_key(Key::Tab, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
}

#[test]
fn ctrl_tab_escapes_the_cell_grid() {
    use crate::primitives::VStack;
    use teksilo_core::widget_builder::WidgetBuilder;

    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    // A focusable sibling after the table so focus cycling has somewhere to go.
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(table).child(sink));
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    focus_at(&mut tree, table, 0, 0);
    // Plain Tab still navigates within the grid.
    tree.press_key(Key::Tab, Modifiers::NONE);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((0, 1)),
        "plain Tab navigates cells"
    );

    // Ctrl+Tab escapes: the focused cell does NOT advance, and keyboard focus
    // leaves the table (framework focus cycling moves to the sibling).
    let before = read_focused_cell(&tree, table);
    tree.press_key(Key::Tab, Modifiers::CTRL);
    assert_eq!(
        read_focused_cell(&tree, table),
        before,
        "Ctrl+Tab must not navigate cells"
    );
    assert_eq!(
        tree.focused(),
        Some(sink),
        "Ctrl+Tab moves focus out of the table to the next focusable"
    );
}

/// The cell focus ring's paint, if any: a `BorderRole::Focused` fill below the
/// header strip. The header's own controls (the filter trigger) sit above it.
fn cell_ring_rects(tree: &mut WidgetTree, table: WidgetId) -> usize {
    use crate::styles::recipe_table_style as cp;
    let ring = teksilo_tokens::BorderRole::Focused
        .resolve(&teksilo_core::presets::intui::light().colors)
        .to_array();
    let body_top = tree.bounds(table).y + cp::HEADER_HEIGHT;
    tree.render()
        .decorations
        .iter()
        .filter(|d| d.color == ring && d.rect[1] >= body_top)
        .count()
}

/// Ctrl+Tab out of a table whose header holds a tab stop (a filterable
/// column's "Filter" trigger) lands on that trigger, and the keys, the focus
/// ring and the assistive focus all go with it: before, the trigger took the
/// AT focus while every key bubbled back up to the table, which walked its
/// cursor and selection behind a screen reader that heard nothing, with the
/// ring still on the cell.
#[test]
fn ctrl_tab_to_the_header_filter_takes_the_keys_ring_and_at_focus_with_it() {
    use crate::primitives::VStack;
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::widget_builder::WidgetBuilder;

    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(sel.clone()),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(table).child(sink));
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let filter = tree
        .find_by_label("Filter by Name")
        .expect("filter trigger");

    // A key on the grid makes the ring visible (`:focus-visible`).
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
    assert_eq!(sel.selected_indices(), vec![1]);
    assert!(cell_ring_rects(&mut tree, table) > 0, "ring on the cell");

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
    assert_eq!(
        cell_ring_rects(&mut tree, table),
        0,
        "no cell ring while the header has the keys"
    );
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

    // Keys now belong to the trigger: Down and Shift+Tab do not walk the
    // grid's cursor or selection.
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
    assert_eq!(sel.selected_indices(), vec![1]);

    // Tab goes on to the next tab stop after the trigger, not to a cell.
    tree.press_key(Key::Tab, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
    assert_eq!(sel.selected_indices(), vec![1]);
    assert_eq!(tree.focused(), Some(sink), "Tab leaves the header");

    // Back in: Shift+Tab from the sink reaches the trigger, a second Shift+Tab
    // the grid itself, which takes the keys and shows its ring again.
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    let focused = tree.focused().expect("something focused");
    assert!(focused == filter || tree.is_descendant_of(focused, filter));
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    assert_eq!(tree.focused(), Some(table));
    assert!(
        cell_ring_rects(&mut tree, table) > 0,
        "ring back on the cell"
    );
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((2, 0)));
}

#[test]
fn shift_tab_moves_to_prev_cell_with_row_wrap() {
    let (mut tree, table, _) = build_table(3);
    focus_at(&mut tree, table, 1, 0);
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    // Wrap to previous row, last column.
    assert_eq!(read_focused_cell(&tree, table), Some((0, 1)));
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
}

#[test]
fn cell_selection_mode_tracks_pairs() {
    let model = rows(5);
    let cs = super::CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 1, 1);
    tree.press_key(Key::Space, Modifiers::NONE);
    assert!(cs.is_selected(1, 1));

    // Shift+Arrow extends rectangularly.
    tree.press_key(Key::ArrowRight, Modifiers::SHIFT); // col already at 1, no-op
    tree.press_key(Key::ArrowDown, Modifiers::SHIFT);
    assert!(cs.is_selected(2, 1));
}

// ── AT active_descendant follows cell focus ─────────────────────────────────

#[test]
fn focused_cell_sets_active_descendant_to_the_cell_node() {
    use teksilo_core::accessibility::widget_id_to_node_id;

    let (mut tree, table, _) = build_table(5);
    focus_at(&mut tree, table, 1, 1);
    let update = tree.sync_accessibility();
    let table_node_id = widget_id_to_node_id(table);
    let table_node = update
        .nodes
        .iter()
        .find(|(id, _)| *id == table_node_id)
        .map(|(_, n)| n)
        .expect("table node present in the AT tree");
    let active = table_node
        .active_descendant()
        .expect("a focused cell must set active_descendant");

    // It must resolve to a real node in this same update, and that node
    // must be the cell itself (Role::GridCell in a selectable table), not
    // the row or the table.
    let cell_node = update
        .nodes
        .iter()
        .find(|(id, _)| *id == active)
        .map(|(_, n)| n)
        .expect("active_descendant must reference a node present in the TreeUpdate");
    assert_eq!(cell_node.role(), Role::GridCell);
}

#[test]
fn active_descendant_clears_after_the_focused_cell_scrolls_out_of_realization() {
    use teksilo_core::accessibility::widget_id_to_node_id;

    let (mut tree, table, _model) = build_table(1000);
    focus_at(&mut tree, table, 1, 1);
    let table_node_id = widget_id_to_node_id(table);
    let update = tree.sync_accessibility();
    let active_before = update
        .nodes
        .iter()
        .find(|(id, _)| *id == table_node_id)
        .and_then(|(_, n)| n.active_descendant());
    assert!(active_before.is_some(), "row 1 is realized initially");

    // Scroll far enough that row 1 leaves the realized+buffer window.
    // Nothing clears `focused_cell` on scroll — the keyboard-nav cursor
    // is meant to persist off-screen — so this exercises exactly the
    // "stale id" hazard: the cell's WidgetId from the pre-scroll build no
    // longer has a live AT node once the pane rebuilds without it.
    let signal = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_y_signal().clone()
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
        .find(|(id, _)| *id == table_node_id)
        .and_then(|(_, n)| n.active_descendant());
    assert_eq!(
        active_after, None,
        "a focused cell that scrolled out of realization must not leave a \
         stale active_descendant pointing at a destroyed node"
    );
}

// ── An assistive Focus on a cell ────────────────────────────────────────────

/// A cell is the table's active descendant, so it must read as focusable to a
/// platform adapter (UIA `IsKeyboardFocusable`), and an assistive `Focus` on
/// it must do what Ctrl+arrow does: make it the focused cell, with the
/// keyboard on the table.
#[test]
fn an_assistive_focus_on_a_cell_makes_it_the_focused_cell() {
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_widgets_testkit::item_focus_test_support::{
        assistive_focus, platform_focus, reads_as_focusable,
    };

    let (mut tree, table, _model) = build_table(10);
    focus_at(&mut tree, table, 1, 1);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let cell = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.cell_map
            .borrow()
            .iter()
            .find(|&&(pos, _)| pos == (3, 0))
            .map(|&(_, id)| id)
            .expect("row 3 is realized")
    };
    let node = widget_id_to_node_id(cell);
    assert!(
        reads_as_focusable(&mut tree, node),
        "a cell the table can point at reads as focusable"
    );

    tree.clear_focus();
    assert!(assistive_focus(&mut tree, node), "the table took it");
    assert_eq!(read_focused_cell(&tree, table), Some((3, 0)));
    assert_eq!(tree.focused(), Some(table), "the keyboard is on the table");
    assert_eq!(platform_focus(&mut tree), Some(node));

    // While a cell editor is open it keeps the keyboard, as it does against
    // Ctrl+arrow: the focused cell stays where it is.
    let editing = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.editing_cell_signal().clone()
    };
    editing.set(Some((3, 0)));
    let other = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.cell_map
            .borrow()
            .iter()
            .find(|&&(pos, _)| pos == (5, 1))
            .map(|&(_, id)| id)
            .expect("row 5 is realized")
    };
    assert!(!assistive_focus(&mut tree, widget_id_to_node_id(other)));
    assert_eq!(read_focused_cell(&tree, table), Some((3, 0)));
}

/// The id of the realized cell at `pos`, if it is realized.
fn realized_cell(tree: &WidgetTree, table: WidgetId, pos: (usize, usize)) -> Option<WidgetId> {
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    tv.cell_map
        .borrow()
        .iter()
        .find(|&&(p, _)| p == pos)
        .map(|&(_, id)| id)
}

/// Whether the cell at `pos` is realized and lies wholly inside the table,
/// after the layout pass the next frame would run.
fn cell_in_view(tree: &mut WidgetTree, table: WidgetId, pos: (usize, usize)) -> bool {
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let Some(cell) = realized_cell(tree, table, pos) else {
        return false;
    };
    let (view, cell) = (tree.bounds(table), tree.bounds(cell));
    cell.y >= view.y - 0.01 && cell.y + cell.height <= view.y + view.height + 0.01
}

/// An assistive `Focus` on a realized cell below the viewport shows it, as
/// Ctrl+ArrowDown onto it would. Windows found data-grid's row 21 read out
/// and left below the grid.
#[test]
fn an_assistive_focus_on_a_cell_below_the_viewport_scrolls_it_into_view() {
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_widgets_testkit::item_focus_test_support::assistive_focus;

    let (mut tree, table, _model) = build_table(100);
    focus_at(&mut tree, table, 0, 0);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let below = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.cell_map
            .borrow()
            .iter()
            .map(|&((row, _), _)| row)
            .max()
            .expect("cells are realized")
    };
    assert!(
        !cell_in_view(&mut tree, table, (below, 0)),
        "row {below} is realized below the viewport"
    );
    let node = widget_id_to_node_id(realized_cell(&tree, table, (below, 0)).unwrap());

    assert_eq!(
        tree.focused(),
        Some(table),
        "the table already has the keys"
    );
    assert!(assistive_focus(&mut tree, node), "the table took it");
    assert_eq!(read_focused_cell(&tree, table), Some((below, 0)));
    assert!(
        cell_in_view(&mut tree, table, (below, 0)),
        "row {below} was scrolled into view"
    );
}

// ── Taking focus reveals the row the cursor is on ───────────────────────────

/// Taking focus scrolls the keyboard cursor's row into the realized window.
///
/// Only the rows near the viewport are realized, so a cursor placed before the
/// table is looked at (a restored session, a "jump to what is happening now")
/// usually sits outside that window. Nothing then speaks for it: no row node
/// carries `selected`, the `cell_map` lookup in `accessibility()` finds nothing
/// so no `active_descendant` is nominated, and a screen reader taking focus
/// here is told nothing at all. The first arrow press steps past the row as
/// well, because the cursor was somewhere nobody was shown.
///
/// Asserted on the accessibility tree, since that is what the failure was
/// about: the cell has to be a node a platform can name.
#[test]
fn taking_focus_reveals_the_focused_cells_row() {
    use teksilo_core::accessibility::widget_id_to_node_id;

    let (mut tree, table, _model) = build_table(1000);
    let table_node_id = widget_id_to_node_id(table);
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };

    // Place the cursor far below the viewport WITHOUT giving the table focus.
    // `set_focused_cell` on its own never scrolls: only the key handler does
    // (`ensure_row_visible` in `table_view/keyboard.rs`), and no key was
    // pressed.
    {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .set_focused_cell(500, 1);
    }
    tree.request_frame();
    tree.layout(viewport);

    let update = tree.sync_accessibility();
    assert_eq!(
        update
            .nodes
            .iter()
            .find(|(id, _)| *id == table_node_id)
            .and_then(|(_, n)| n.active_descendant()),
        None,
        "row 500 starts far outside the realized window, which is the case \
         this is about"
    );

    tree.focus(table);
    tree.layout(viewport);

    let update = tree.sync_accessibility();
    let active = update
        .nodes
        .iter()
        .find(|(id, _)| *id == table_node_id)
        .and_then(|(_, n)| n.active_descendant())
        .expect(
            "taking focus has to bring the cursor's row into the realized \
             window, or nothing in the tree can be told about it",
        );
    let cell = update
        .nodes
        .iter()
        .find(|(id, _)| *id == active)
        .map(|(_, n)| n)
        .expect("active_descendant must reference a node present in the TreeUpdate");
    assert_eq!(cell.role(), Role::GridCell);
    assert_eq!(
        cell.row_index(),
        Some(501),
        "1-based, and it must be the cursor's own row rather than whichever \
         row the viewport happened to be showing"
    );
}

/// The rest of the header-trigger contract: Tab walks from one "Filter" to
/// the next, Ctrl+A on a trigger selects no rows, the selection band shows
/// its inactive colour while a trigger has focus, and a rebuild of the view
/// while a trigger has focus (a sort change, as using a filter does) leaves
/// the keys with the header and the grid with none of them.
#[test]
fn header_triggers_keep_the_keys_across_triggers_select_all_and_a_rebuild() {
    use crate::primitives::VStack;
    use teksilo_canvas::DecorationKind;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_tokens::SurfaceRole;

    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col().filterable(true))
            .add_column(name_col().filterable(true))
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(table).child(sink));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(viewport);
    let colors = teksilo_core::presets::intui::light().colors;
    let active = SurfaceRole::Selected.resolve(&colors).to_array();
    let inactive = SurfaceRole::SelectedInactive.resolve(&colors).to_array();
    let bands = |tree: &mut WidgetTree| -> Vec<[f32; 4]> {
        tree.render()
            .decorations
            .iter()
            .filter(|d| matches!(d.kind, DecorationKind::WidgetBackground))
            .map(|d| d.color)
            .collect()
    };
    let in_header = |tree: &WidgetTree| {
        let f = tree.focused().expect("focused");
        f != table && tree.is_descendant_of(f, table)
    };

    focus_at(&mut tree, table, 0, 0);
    sel.select(0);
    tree.layout(viewport);
    assert!(
        bands(&mut tree).contains(&active),
        "the grid's band is active"
    );
    assert!(
        tree.can_handle("edit.select_all"),
        "the grid takes select-all"
    );

    tree.press_key(Key::Tab, Modifiers::CTRL);
    tree.layout(viewport);
    assert!(in_header(&tree), "on the first trigger");
    let first = tree.focused();
    let b = bands(&mut tree);
    assert!(
        b.contains(&inactive) && !b.contains(&active),
        "inactive band: {b:?}"
    );

    tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(
        sel.selected_indices(),
        vec![0],
        "Ctrl+A on a trigger selects no rows"
    );
    assert!(
        !tree.can_handle("edit.select_all"),
        "an Edit menu's Select All greys while a trigger has focus"
    );

    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(viewport);
    assert!(in_header(&tree), "Tab goes on to the second trigger");
    assert_ne!(tree.focused(), first);

    // Rebuild the view while the second trigger has focus: the header is
    // built anew, and focus lands on the new header's trigger.
    let second = tree.focused();
    {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .set_sort(Some("name"), SortDirection::Descending);
    }
    tree.layout(viewport);
    assert_ne!(tree.focused(), second, "the old trigger is gone");
    assert!(in_header(&tree), "focus is on a trigger of the new header");
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((0, 0)),
        "keys stay off the grid"
    );
    let b = bands(&mut tree);
    assert!(
        !b.contains(&active),
        "no active band after the rebuild: {b:?}"
    );

    // And back to the grid, which takes the keys again.
    while tree.focused() != Some(table) {
        assert!(in_header(&tree));
        tree.press_key(Key::Tab, Modifiers::SHIFT);
        tree.layout(viewport);
    }
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((1, 0)));
}

/// The header's strings follow a locale switch: the "Filter <column>"
/// trigger name is resolved when the header builds, and the switch rebuilds
/// it.
#[test]
fn the_filter_trigger_is_renamed_by_a_locale_switch() {
    use teksilo_widgets_testkit::locale_switch_test::speaking;

    let (manager, mut tree) = speaking("en-US", crate::test_locales());
    tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(p);
    assert!(tree.find_by_label("Filter by Name").is_some());

    manager.set_locale("fr-FR".parse().unwrap());
    tree.set_locale("fr-FR".to_string());
    tree.layout(p);
    let found = tree.find_by_label("Filtrer Name").is_some();
    teksilo_i18n::thread_local::clear();
    assert!(found, "the trigger is renamed in French");
}

/// A locale switch with focus on a header trigger rebuilds the header and
/// keeps focus on its (renamed) trigger: the keys stay off the grid, and
/// the grid does not reveal its cursor's row.
#[test]
fn a_locale_switch_keeps_focus_on_the_header_trigger() {
    use crate::primitives::VStack;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_widgets_testkit::locale_switch_test::speaking;

    let (manager, mut tree) = speaking("en-US", crate::test_locales());
    let table = tree.add(
        TableView::new(rows(1000))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(table).child(sink));
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    };
    tree.layout(p);
    let scroll = |tree: &WidgetTree| {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .scroll_y_signal()
            .clone()
    };

    focus_at(&mut tree, table, 500, 0);
    tree.layout(p);
    tree.press_key(Key::Tab, Modifiers::CTRL);
    tree.layout(p);
    scroll(&tree).set(0.0);
    tree.layout(p);
    let old = tree
        .find_by_label("Filter by Name")
        .expect("English trigger");
    let focused = tree.focused().expect("focused");
    assert!(focused == old || tree.is_descendant_of(focused, old));

    manager.set_locale("fr-FR".parse().unwrap());
    tree.set_locale("fr-FR".to_string());
    tree.layout(p);
    let new = tree.find_by_label("Filtrer Name");
    let focused = tree.focused();
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    tree.layout(p);
    let cursor = read_focused_cell(&tree, table);
    let scrolled = scroll(&tree).get();
    teksilo_i18n::thread_local::clear();

    let new = new.expect("the trigger renamed in French");
    let focused = focused.expect("focus kept");
    assert!(
        focused == new || tree.is_descendant_of(focused, new),
        "focus is on the new header's trigger"
    );
    assert_eq!(cursor, Some((500, 0)), "the keys stay off the grid");
    assert_eq!(scrolled, 0.0, "and the grid revealed nothing");
}

/// Select All is offered only where it would do something: a selection that
/// can hold several rows or cells, over rows that exist. That is the
/// selection's cardinality, not the mode: a `MultiRow` table handed a single
/// model holds one row. Elsewhere the table passes it on, so an Edit menu's
/// row greys, and Ctrl+A selects nothing.
#[test]
fn select_all_is_offered_only_where_it_selects() {
    // (mode, the model takes several entries, rows, offered)
    for (mode, model_multi, rows_n, offered) in [
        (TableSelectionMode::MultiRow, true, 5, true),
        (TableSelectionMode::MultiCell, true, 5, true),
        (TableSelectionMode::SingleRow, false, 5, false),
        (TableSelectionMode::SingleCell, false, 5, false),
        (TableSelectionMode::None, false, 5, false),
        (TableSelectionMode::MultiRow, false, 5, false),
        (TableSelectionMode::MultiCell, false, 5, false),
        (TableSelectionMode::MultiRow, true, 0, false),
    ] {
        let mut view = TableView::new(rows(rows_n))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(mode);
        let row_sel = SelectionModel::new(if model_multi {
            SelectionMode::Multi
        } else {
            SelectionMode::Single
        });
        let cell_sel = super::CellSelectionModel::new(if model_multi {
            TableSelectionMode::MultiCell
        } else {
            TableSelectionMode::SingleCell
        });
        if mode.is_cell_mode() {
            view = view.cell_selection(cell_sel.clone());
        } else if mode != TableSelectionMode::None {
            view = view.selection(row_sel.clone());
        }
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(view);
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        tree.focus(table);
        let case = format!("{mode:?}, multi model {model_multi}, {rows_n} rows");
        assert_eq!(tree.can_handle("edit.select_all"), offered, "{case}");
        tree.press_key(
            teksilo_core::event::Key::A,
            teksilo_core::event::Modifiers::COMMAND,
        );
        let selected = row_sel.selected_indices().len() + cell_sel.count();
        assert_eq!(selected > 1, offered, "Ctrl+A acts as offered: {case}");
    }
}

/// A click on a row takes focus before the clicked cell becomes the cursor,
/// so revealing "the cursor's row" then would scroll away from the row the
/// user just clicked, on screen already. Neither from a header trigger nor
/// from outside the table does a click scroll.
#[test]
fn a_click_into_the_grid_does_not_scroll_to_the_old_cursor() {
    use crate::primitives::VStack;
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_core::widget_builder::WidgetBuilder;

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(1000))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(table).child(sink));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    };
    tree.layout(viewport);
    let tv = |tree: &WidgetTree| {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        (tv.scroll_y_signal().clone(), tv.focused_cell_signal().get())
    };
    let click = |tree: &mut WidgetTree, y: f32| {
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
    };
    let row_y = cp::HEADER_HEIGHT + 2.0 * 20.0 + 10.0; // third visible row

    for from_trigger in [true, false] {
        // The cursor on row 0, focus away from the grid, the rows scrolled
        // down to row 300.
        focus_at(&mut tree, table, 0, 0);
        if from_trigger {
            tree.press_key(Key::Tab, Modifiers::CTRL);
            let filter = tree
                .find_by_label("Filter by Name")
                .expect("filter trigger");
            let focused = tree.focused().expect("focused");
            assert!(focused == filter || tree.is_descendant_of(focused, filter));
        } else {
            tree.focus(sink);
        }
        let (scroll, _) = tv(&tree);
        scroll.set(6000.0);
        tree.layout(viewport);
        assert_eq!(scroll.get(), 6000.0);

        click(&mut tree, row_y);
        let (scroll, cursor) = tv(&tree);
        assert_eq!(tree.focused(), Some(table), "the click focuses the grid");
        assert_eq!(
            scroll.get(),
            6000.0,
            "no jump (from_trigger: {from_trigger})"
        );
        assert_eq!(
            cursor.map(|(r, _)| r),
            Some(302),
            "the clicked row is the cursor"
        );
    }
}

/// Focus given back as a context menu closes is no arrival: with the cursor
/// scrolled away, a right click on a visible row and Escape leave the rows
/// where they are. An application that moves the cursor and then focuses the
/// table still gets the row shown.
#[test]
fn closing_a_context_menu_does_not_scroll_to_the_old_cursor() {
    use crate::button::Button;
    use crate::primitives::VStack;
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers, PointerButton, WidgetEvent};
    use teksilo_core::widget_builder::WidgetBuilder;

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(1000))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .context_menu(|_, _| Some(Box::new(Button::new(lit!("Copy"))))),
    );
    let _root = tree.add(VStack::new().child(table));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    };
    tree.layout(viewport);
    let tv = |tree: &WidgetTree| {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .scroll_y_signal()
            .clone()
    };

    focus_at(&mut tree, table, 0, 0);
    tree.layout(viewport);
    tv(&tree).set(6000.0);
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
    assert_ne!(tree.focused(), Some(table), "the menu has focus");
    tree.press_key(Key::Escape, Modifiers::NONE);
    tree.layout(viewport);
    assert_eq!(tree.focused(), Some(table), "Escape gives focus back");
    assert_eq!(tv(&tree).get(), 6000.0, "and the rows stay where they were");

    // The application's way: move the cursor, then focus the table.
    let sink_focus = tree.add(Button::new(lit!("elsewhere")));
    tree.focus(sink_focus);
    {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .set_focused_cell(900, 0);
    }
    tree.focus(table);
    tree.layout(viewport);
    assert!(tv(&tree).get() > 6000.0, "row 900 is shown");
}

/// A control in the `empty_view` (a "Clear filter" button) is not the grid
/// either: with focus on it the table does not outline itself as focused.
#[test]
fn focus_in_the_empty_view_leaves_the_table_unringed() {
    use crate::button::Button;
    use crate::primitives::VStack;
    use teksilo_core::event::{Key, Modifiers};

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(0))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .empty_view(|| Box::new(Button::new(lit!("Clear filter")))),
    );
    let _root = tree.add(VStack::new().child(table));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(viewport);
    let ring = teksilo_tokens::BorderRole::Focused
        .resolve(&teksilo_core::presets::intui::light().colors)
        .to_array();
    // The container ring: four edges in the focus colour, the top one as
    // wide as the table and at its top (the button's own ring is a shape
    // below the header).
    let outlined = |tree: &mut WidgetTree| {
        let b = tree.bounds(table);
        tree.render()
            .decorations
            .iter()
            .any(|d| d.color == ring && d.rect[2] >= b.width - 4.0 && d.rect[1] <= b.y + 2.0)
    };

    tree.focus(table);
    tree.press_key(Key::Escape, Modifiers::NONE); // keyboard modality
    tree.layout(viewport);
    assert_eq!(tree.focused(), Some(table));
    assert!(
        outlined(&mut tree),
        "the focused, empty table outlines itself"
    );

    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.layout(viewport);
    let button = tree.find_by_label("Clear filter").expect("the button");
    let focused = tree.focused().expect("focused");
    assert!(focused == button || tree.is_descendant_of(focused, button));
    assert!(
        !outlined(&mut tree),
        "focus is on the button, not the table"
    );
}

/// The reveal follows the grid taking focus, not the view: focus arriving on
/// the header's "Filter" trigger leaves the rows where they are, and the
/// grid taking focus back from the trigger reveals the cursor's row.
#[test]
fn the_reveal_follows_the_grid_not_the_header_trigger() {
    use crate::primitives::VStack;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_core::widget_builder::WidgetBuilder;

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(1000))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    let sink = tree.add(TextWidget::new(lit!("sink")).focusable(true));
    let _root = tree.add(VStack::new().child(table).child(sink));
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    };
    tree.layout(viewport);
    let scroll_y = |tree: &WidgetTree| {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .scroll_y_signal()
            .get()
    };
    {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .set_focused_cell(500, 0);
    }
    tree.focus(sink);
    tree.layout(viewport);
    assert_eq!(scroll_y(&tree), 0.0);

    // Shift+Tab from the sink: the trigger, the last tab stop in the table.
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    tree.layout(viewport);
    let filter = tree
        .find_by_label("Filter by Name")
        .expect("filter trigger");
    let focused = tree.focused().expect("focused");
    assert!(focused == filter || tree.is_descendant_of(focused, filter));
    assert_eq!(scroll_y(&tree), 0.0, "the rows stay put under the trigger");

    // Shift+Tab again: the grid, which brings its cursor's row into view.
    tree.press_key(Key::Tab, Modifiers::SHIFT);
    tree.layout(viewport);
    assert_eq!(tree.focused(), Some(table));
    assert!(scroll_y(&tree) > 0.0, "row 500 is revealed");
}

/// With no cell navigated to yet, the selected row is the one revealed.
///
/// A table restored into a selection has no `focused_cell`, so resolving the
/// current row only from the cursor would leave that selection off-screen and
/// unrealized: no row node carrying `selected` for AT-SPI to announce either.
/// Same fallback order the context-menu key already uses.
#[test]
fn taking_focus_reveals_the_selected_row_when_no_cell_has_been_navigated_to() {
    let model = rows(1000);
    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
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

    let realized_selected_rows = |tree: &mut WidgetTree| -> Vec<usize> {
        tree.sync_accessibility()
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Row && n.is_selected() == Some(true))
            .filter_map(|(_, n)| n.row_index())
            .collect()
    };

    assert!(
        realized_selected_rows(&mut tree).is_empty(),
        "row 500 starts far outside the realized window, which is the case \
         this is about"
    );

    tree.focus(table);
    tree.layout(viewport);

    assert_eq!(
        realized_selected_rows(&mut tree),
        vec![501],
        "taking focus has to bring the selected row into the realized window \
         (1-based row index), or nothing in the tree can be told about it"
    );
}

/// And a row already on screen does not jump.
///
/// Ensure-visible, not scroll-to: somebody who can see the table must not have
/// it lurch when they click or Tab into it.
#[test]
fn taking_focus_does_not_move_a_row_already_in_view() {
    let (mut tree, table, _model) = build_table(1000);
    let viewport = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };

    let scroll = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_focused_cell(2, 1);
        tv.scroll_y_signal().clone()
    };
    tree.request_frame();
    tree.layout(viewport);
    let before = scroll.get();

    tree.focus(table);
    tree.layout(viewport);

    assert_eq!(
        scroll.get(),
        before,
        "row 2 is already visible, so the table must not scroll at all"
    );
}

// ── Cell state survives a column reorder/pin ───────────────────────────────
//
// `focused_cell`, `editing_cell`, and `CellSelectionModel` all store
// `(row, display_position)`. A drag-to-reorder or a pin toggle only bumps
// the rebuild version (see the `column_order_signal` / `column_pinning_signal`
// effects in `TableView::build`) — without a remap, the stored display
// position would silently relabel onto whatever column now sits there.
// These mirror the `begin_edit_resolves_before_the_view_is_mounted` tests'
// style: pinning makes display order diverge from declaration order, so a
// shortcut that merely keeps the same index (agreeing by accident when
// nothing moved) would fail them.

#[test]
fn column_pinning_remaps_focused_cell_to_follow_its_column() {
    // Unpinned, display order is declaration order: id@0, name@1.
    let (mut tree, table, _) = build_table(3);
    focus_at(&mut tree, table, 1, 1); // focus `name`, at display position 1
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        // Pinning `name` Leading swaps it ahead of `id` — display order
        // becomes [name, id]. A stale (1, 1) would now land on `id`.
        tv.set_column_pinning("name", super::PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((1, 0)),
        "focus must follow `name` to its new display position"
    );
}

#[test]
fn column_pinning_remaps_editing_cell_to_follow_its_column() {
    let (mut tree, table, _) = build_table(3);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.begin_edit(1, "name"); // name @ display position 1
        assert_eq!(tv.editing_cell_signal().get(), Some((1, 1)));
        tv.set_column_pinning("name", super::PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(
        tv.editing_cell_signal().get(),
        Some((1, 0)),
        "the open editor must follow `name` to its new display position, not \
         relabel onto whatever column now sits at position 1"
    );
}

#[test]
fn column_pinning_remaps_cell_selection_to_follow_its_column() {
    let model = rows(3);
    let cs = super::CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    cs.select(1, 1); // select `name` at display position 1
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_pinning("name", super::PinnedSide::Leading);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert!(
        cs.is_selected(1, 0),
        "selection must follow `name` to its new display position"
    );
    assert!(!cs.is_selected(1, 1));
}

#[test]
fn set_column_order_remaps_focused_cell_across_a_full_permutation() {
    // Three columns: id (decl 0), name (decl 1), extra (decl 2) — all
    // unpinned, so display order starts as declaration order.
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .add_column(
                Column::<Row>::new("extra", lit!("Extra"), |_row, _: &CellContext| {
                    Box::new(crate::primitives::TextWidget::new(lit!("…")))
                })
                .width(ColumnWidth::Fixed(40.0)),
            )
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 2); // focus `extra`, at display position 2
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        // New display order: [extra, id, name] — `extra` moves from
        // position 2 to position 0.
        tv.set_column_order(vec![
            "extra".to_string(),
            "id".to_string(),
            "name".to_string(),
        ]);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((0, 0)),
        "focus must follow `extra` to its new display position"
    );
}

// ── Edit hooks + filter signal + row drag-drop ────────────────────────────

#[test]
fn editing_cell_signal_round_trips() {
    let (tree, table, _) = build_table(5);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(tv.editing_cell_signal().get(), None);
    tv.begin_edit(2, "name");
    let editing = tv.editing_cell_signal().get();
    assert!(matches!(editing, Some((2, _))));
    tv.end_edit();
    assert_eq!(tv.editing_cell_signal().get(), None);
}

#[test]
fn f2_triggers_edit_request() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let fired_for: Rc<RefCell<Option<(usize, String)>>> = Rc::new(RefCell::new(None));
    let f = fired_for.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().editable(true))
            .row_height(20.0)
            .edit_triggers(super::EditTriggers::F2)
            .on_cell_edit_request(move |row, col_id, _ctx| {
                *f.borrow_mut() = Some((row, col_id.to_string()));
            }),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 1, 1);
    tree.press_key(Key::F2, Modifiers::NONE);
    assert_eq!(*fired_for.borrow(), Some((1, "name".to_string())));
}

#[test]
fn typing_triggers_edit_request_in_f2_or_type_mode() {
    use std::cell::Cell;
    use std::rc::Rc;
    let fired = Rc::new(Cell::new(0));
    let f = fired.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            // Mark the focused column editable; the gate keeps F2 /
            // type-to-edit a no-op on non-editable columns.
            .add_column(id_col().editable(true))
            .add_column(name_col())
            .row_height(20.0)
            .edit_triggers(super::EditTriggers::F2 | super::EditTriggers::ANY_KEY)
            .on_cell_edit_request(move |_, _, _| f.set(f.get() + 1)),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::Character('x'), Modifiers::NONE);
    assert_eq!(fired.get(), 1);
}

#[test]
fn typing_does_not_trigger_edit_when_only_f2() {
    use std::cell::Cell;
    use std::rc::Rc;
    let fired = Rc::new(Cell::new(0));
    let f = fired.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .edit_triggers(super::EditTriggers::F2)
            .on_cell_edit_request(move |_, _, _| f.set(f.get() + 1)),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::Character('x'), Modifiers::NONE);
    assert_eq!(fired.get(), 0);
}

#[test]
fn escape_ends_edit_before_clearing_focus() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 1, 0);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.begin_edit(1, "id");
    }
    // First Escape ends edit; focus stays.
    tree.press_key(Key::Escape, Modifiers::NONE);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(tv.editing_cell_signal().get(), None);
    assert_eq!(tv.focused_cell_signal().get(), Some((1, 0)));
    // Second Escape clears focus.
    let _ = tv;
    let _ = any;
    tree.press_key(Key::Escape, Modifiers::NONE);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(tv.focused_cell_signal().get(), None);
}

#[test]
fn begin_edit_resolves_before_the_view_is_mounted() {
    // Seeding a freshly constructed view with an edit target the caller
    // already holds is only possible on the builder. `display_indices` is
    // filled by `build()`, so before the fix a pre-mount call resolved
    // against an empty cache and silently did nothing.
    //
    // `name` is pinned Leading, so display order is [name, id] and the
    // correct answer for "id" is 1, not its declaration index 0 — which is
    // what makes this a test of `display_order()` rather than of a shortcut
    // that happens to agree when nothing is pinned.
    let view = TableView::new(rows(5))
        .add_column(id_col())
        .add_column(name_col().pinned(super::PinnedSide::Leading))
        .row_height(20.0);

    view.begin_edit(1, "id");
    assert_eq!(view.editing_cell_signal().get(), Some((1, 1)));

    view.end_edit();
    view.begin_edit(0, "no-such-column");
    assert_eq!(view.editing_cell_signal().get(), None);
    view.begin_edit(9999, "id");
    assert_eq!(view.editing_cell_signal().get(), None);

    // The seed survives mounting.
    view.begin_edit(1, "id");
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(view);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(tv.editing_cell_signal().get(), Some((1, 1)));
}

#[test]
fn filters_signal_is_writable() {
    let (tree, table, _) = build_table(5);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    tv.set_filter("name", "abc");
    assert_eq!(
        tv.filters_signal().get().get("name").cloned(),
        Some("abc".to_string())
    );
    tv.set_filter("name", "");
    assert_eq!(tv.filters_signal().get().get("name"), None);
    tv.set_filter("name", "x");
    tv.set_filter("id", "1");
    tv.clear_filters();
    assert!(tv.filters_signal().get().is_empty());
}

#[test]
fn enter_invokes_on_row_activate() {
    use std::cell::Cell;
    use std::rc::Rc;
    let activated = Rc::new(Cell::new(None::<usize>));
    let a = activated.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .on_row_activate(move |row, _ctx| a.set(Some(row))),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 3, 0);
    tree.press_key(Key::Enter, Modifiers::NONE);
    assert_eq!(activated.get(), Some(3));
}

#[test]
fn reorderable_on_list_model_lays_out_cleanly() {
    // `reorderable(true)` over a `ListModel` source: the move is
    // routed through the source's `accept_drop` (a `ListModel` reorders in
    // place). This smoke test documents the contract — the table compiles
    // and lays out cleanly with reorder enabled.
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .reorderable(true),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let info = tree.accessibility_node(table);
    assert_eq!(info.role(), Role::Grid);
}

// ── Empty state ────────────────────────────────────────────────────────────

#[test]
fn empty_view_renders_when_no_rows() {
    let model: ListModel<Row> = ListModel::new();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .empty_view(|| Box::new(TextWidget::new(lit!("nothing here")))),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // No rows at all when the source is empty.
    // Find the empty TextWidget — search by name field via accessibility.
    let mut found = false;
    let mut walker = vec![_table];
    while let Some(id) = walker.pop() {
        let info = tree.accessibility_node(id);
        if let Some(name) = info.name()
            && name == "nothing here"
        {
            found = true;
            break;
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    assert!(found, "expected the empty_view widget to be rendered");
}

// ── Filter popover ─────────────────────────────────────────────────────────

#[test]
fn filterable_column_exposes_filter_trigger_in_a11y_tree() {
    // The filter glyph is wrapped in a `Popover` named for its column
    // ("Filter by Name"); locating it via `find_by_label` confirms the
    // affordance is present for filterable columns.
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let trigger = tree.find_by_label("Filter by Name");
    assert!(
        trigger.is_some(),
        "filterable column must expose a 'Filter by <column>' trigger via the Popover"
    );
}

#[test]
fn non_filterable_column_does_not_expose_filter_trigger() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert!(
        tree.find_by_label("Filter by Name").is_none(),
        "columns without `.filterable(true)` must not advertise a filter trigger"
    );
}

#[test]
fn filter_popover_opens_via_trigger_click() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // OverlayTrigger routes its opener onto the trigger child, so a
    // pointer click on the wrapper hit-tests into the child where the
    // handler lives. AccessAction dispatched at the wrapper id alone
    // no longer fires (handlers aren't on the wrapper node).
    let trigger = tree
        .find_by_label("Filter by Name")
        .expect("trigger present");
    tree.click(trigger);
    assert_eq!(
        tree.active_overlays().len(),
        1,
        "clicking the filter trigger should open exactly one overlay"
    );
}

#[test]
fn filter_popover_content_hosts_a_text_input() {
    use crate::table_view::filter::FilterPopoverContent;
    // Smoke test: the popover content materialises a real `TextInput`
    // (Role::TextInput) so AT can find it and the editor receives
    // focus when the popover opens. Keystroke→signal wiring is
    // exercised indirectly via the data-grid example and via
    // `filters_signal_is_writable` for the upstream side.
    let content = FilterPopoverContent::new("seed");
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let id = tree.add(content);
    tree.layout(SizeProposal {
        width: Some(280.0),
        height: Some(60.0),
    });
    let mut walker = vec![id];
    let mut found = None;
    while let Some(n) = walker.pop() {
        if tree.accessibility_node(n).role() == Role::TextInput {
            found = Some(n);
            break;
        }
        for c in tree.children(n) {
            walker.push(c);
        }
    }
    assert!(
        found.is_some(),
        "FilterPopoverContent must contain a TextInput accessible node"
    );
}

// ── Resize coordinate-system regression ────────────────────────────────────

#[test]
fn resize_drag_right_grows_column_for_non_first_column() {
    // Regression: the HeaderCell's resize handler used to compare a
    // window-space `position.x` against the cell-local width
    // (`position.x > cell_w - resize_zone`), which fired the resize
    // from anywhere inside any column past the first one — and the
    // visual result felt inverted from the cursor direction. Verify
    // that grabbing the trailing edge of a non-first column and
    // dragging right enlarges that column.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col()) // Fixed(60), display_pos 0
            .add_column(name_col()) // Flex(1), display_pos 1
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    // id width = 60. name takes the rest = 340. Grab name's trailing
    // edge at window x ≈ 399.
    use crate::styles::recipe_table_style as cp;
    let resize_handle = cp::RESIZE_HANDLE_WIDTH;
    let down_x = 400.0 - resize_handle * 0.5;
    let drag_to_x = down_x + 30.0;
    let down_y = cp::HEADER_HEIGHT * 0.5;

    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(drag_to_x, down_y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(drag_to_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    let widths = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.column_widths_signal().get()
    };
    let name_w = widths.get("name").copied().unwrap_or(0.0);
    assert!(
        name_w > 350.0,
        "drag right should enlarge column past its baseline ~340; got {}",
        name_w
    );
}

#[test]
fn resize_pointer_down_in_filter_zone_does_not_start_resize() {
    // When a column is filterable, the trailing region holds the
    // filter glyph + its padding. The header's pointer handler must
    // leave that band alone so a click reaches the popover trigger
    // — not get swallowed by sort or accidentally start a resize.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    use crate::styles::recipe_table_style as cp;
    // Click well inside the filter-zone band — past the resize zone
    // but before the sort/label region.
    let click_x = 400.0
        - cp::RESIZE_HANDLE_WIDTH
        - (cp::FILTER_INDICATOR_SIZE + cp::CELL_PADDING_HORIZONTAL) * 0.5;
    let click_y = cp::HEADER_HEIGHT * 0.5;
    let mods = Modifiers::NONE;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(click_x, click_y),
        PointerButton::Primary,
        mods,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(
        click_x + 20.0,
        click_y,
    )));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(click_x + 20.0, click_y),
        PointerButton::Primary,
        mods,
    ));
    let widths = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.column_widths_signal().get()
    };
    assert!(
        !widths.contains_key("name"),
        "PointerDown in the filter zone must not commit a resize override"
    );
}

// ── Bugs reported from real interaction ────────────────────────────────────

#[test]
fn filter_popover_editor_gains_focus_on_mouse_click() {
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col().filterable(true))
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    let trigger = tree
        .find_by_label("Filter by Name")
        .expect("trigger present");
    tree.click(trigger);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    // Find the editor inside the popover overlay.
    let editor = {
        let mut walker: Vec<WidgetId> = tree.overlay_manager().active_content_ids();
        let mut found = None;
        while let Some(n) = walker.pop() {
            if tree.accessibility_node(n).role() == Role::TextInput {
                found = Some(n);
                break;
            }
            for c in tree.children(n) {
                walker.push(c);
            }
        }
        found.expect("TextInput must exist inside the filter popover overlay")
    };
    // Click the centre of the editor — auto-focus should land on it.
    tree.click(editor);
    assert_eq!(
        tree.focused(),
        Some(editor),
        "clicking the popover's filter editor should focus it"
    );
}

#[test]
fn header_resize_works_when_table_is_nested_in_panel() {
    // Mirrors the real data-grid layout: VStack → Panel → TableView.
    // The original regression test put the table at root and missed
    // any coordinate-system bug introduced by nesting.
    use crate::{panel::Panel, primitives::VStack};
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = TableView::new(rows(5))
        .add_column(id_col())
        .add_column(name_col())
        .row_height(20.0)
        .show_internal_scrollbars(false);
    let table_id = tree.add(table);
    let layout = VStack::new()
        .spacing(6.0)
        .child(Panel::new().child(table_id));
    tree.add(layout);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let table_bounds = tree.bounds(table_id);
    use crate::styles::recipe_table_style as cp;

    // Trailing edge of "name" in window coords (table is offset by the
    // VStack/Panel padding, so we have to ask the arena where the
    // table actually sits).
    let resize_handle = cp::RESIZE_HANDLE_WIDTH;
    let down_x = table_bounds.right() - resize_handle * 0.5;
    let drag_to_x = down_x + 30.0;
    let down_y = table_bounds.y + cp::HEADER_HEIGHT * 0.5;

    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(drag_to_x, down_y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(drag_to_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    let widths = {
        let any = tree.widget_as_any(table_id).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.column_widths_signal().get()
    };
    let name_w = widths.get("name").copied().unwrap_or(0.0);
    assert!(
        name_w > 100.0,
        "drag-resize on a nested table must commit a width override (got name={})",
        name_w
    );
}

#[test]
fn cursor_resets_to_default_when_pointer_leaves_resize_zone() {
    // After hovering the trailing edge (cursor=ColResize), moving the
    // pointer away from the zone — even within the same cell — must
    // restore the default cursor. Otherwise the cursor stays stuck
    // looking like a resize affordance over non-resize regions.
    use teksilo_canvas::Point;
    use teksilo_core::event::WidgetEvent;
    use teksilo_core::widget::CursorIcon;

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    use crate::styles::recipe_table_style as cp;
    let header_y = cp::HEADER_HEIGHT * 0.5;
    // Hover near the right edge of "name" → cursor becomes ColResize.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(398.0, header_y)));
    assert_eq!(
        tree.current_cursor(),
        CursorIcon::ColResize,
        "expected ColResize on the trailing edge"
    );
    // Now hover well inside the cell, away from the edge.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(200.0, header_y)));
    assert_eq!(
        tree.current_cursor(),
        CursorIcon::Default,
        "cursor must reset to Default once the pointer leaves the trailing-edge zone"
    );
}

#[test]
fn header_resizing_works_in_full_data_grid_layout() {
    // Reproduces the data-grid example layout: pinned-leading id column
    // + multiple flex columns + filterable name column + scrollable
    // body. Asserts that grabbing the trailing edge of "name" actually
    // commits a width override.
    use crate::{panel::Panel, primitives::VStack};
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    fn id_c() -> Column<Row> {
        Column::<Row>::new("id", lit!("ID"), |r, _: &CellContext| {
            Box::new(TextWidget::new(lit!(r.id.to_string())))
        })
        .width(ColumnWidth::Fixed(60.0))
        .pinned(crate::table_view::column::PinnedSide::Leading)
        .sortable(true)
    }
    fn name_c() -> Column<Row> {
        Column::<Row>::new("name", lit!("Name"), |r, _: &CellContext| {
            Box::new(TextWidget::new(lit!(r.name.clone())))
        })
        .width(ColumnWidth::Flex(2.0))
        .sortable(true)
        .filterable(true)
    }

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = TableView::new(rows(50))
        .add_column(id_c())
        .add_column(name_c())
        .row_height(28.0)
        .selection_mode(TableSelectionMode::MultiRow)
        .selection(SelectionModel::new(SelectionMode::Multi));
    let table_id = tree.add(table);
    let layout = VStack::new()
        .spacing(6.0)
        .child(Panel::new().child(table_id));
    tree.add(layout);
    tree.layout(SizeProposal {
        width: Some(600.0),
        height: Some(400.0),
    });

    // Hit the right edge of the cell. We can't compute the absolute
    // trailing edge of "name" from layout alone (Panel adds padding,
    // VStack adds spacing) — read it from the table's own widths.
    use crate::styles::recipe_table_style as cp;
    let (name_w_at_layout, table_bounds) = {
        let any = tree.widget_as_any(table_id).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        let w = tv.column_widths_signal().get();
        (w.get("name").copied(), tree.bounds(table_id))
    };
    // No override yet — flex resolved to (table_w - 60 - scrollbar).
    assert!(name_w_at_layout.is_none());

    // The "name" column's trailing edge sits at table_bounds.right
    // minus the scrollbar reservation (12 px). resize zone is the
    // last `resize_handle_width` of that.
    let scrollbar_thickness = 12.0_f32;
    let trailing_x = table_bounds.right() - scrollbar_thickness;
    let down_x = trailing_x - cp::RESIZE_HANDLE_WIDTH * 0.5;
    let down_y = table_bounds.y + cp::HEADER_HEIGHT * 0.5;
    let drop_x = down_x + 60.0;

    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(drop_x, down_y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(drop_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    let widths = {
        let any = tree.widget_as_any(table_id).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.column_widths_signal().get()
    };
    assert!(
        widths.contains_key("name"),
        "drag-resize on a filterable column inside a Panel must commit a width override"
    );
}

#[test]
fn body_row_does_not_paint_over_header_after_scroll() {
    // Regression: when scrolled, body rows whose top is above the
    // header band used to paint *over* the header because they were
    // listed before the header in `children()` and the framework
    // paints children in order. With the fixed z-order (header last),
    // the header always ends up on top.
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(50))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Scroll halfway through.
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_y_signal().set(80.0);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // Walk the table's direct children — the row-group (which
    // contains all body rows) must come BEFORE the header row, so
    // the header z-orders on top in paint.
    let children = tree.children(table);
    let mut header_pos: Option<usize> = None;
    let mut rowgroup_pos: Option<usize> = None;
    for (i, child) in children.iter().copied().enumerate() {
        let role = tree.accessibility_node(child).role();
        if role == Role::Row {
            header_pos = Some(i);
        } else if role == Role::RowGroup {
            rowgroup_pos = Some(i);
        }
    }
    let h = header_pos.expect("header row must be a direct child");
    let g = rowgroup_pos.expect("row-group must be a direct child");
    assert!(
        h > g,
        "header (idx {}) must paint after the row-group (idx {})",
        h,
        g
    );
}

// ── Horizontal scroll ────────────────────────────────────────────────────

/// A 3-column fixture: `id` (Leading pinned, 60px), `name` (unpinned,
/// `middle_w` px), `extra` (Trailing pinned, 60px) — the shared
/// pinned-columns horizontal-scroll rig.
fn build_pinned_scroll_table(middle_w: f32, table_w: f32) -> (WidgetTree, WidgetId) {
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(
                Column::<Row>::new("id", lit!("ID"), |row, _: &CellContext| {
                    Box::new(TextWidget::new(lit!(row.id.to_string())))
                })
                .width(ColumnWidth::Fixed(60.0))
                .pinned(super::PinnedSide::Leading),
            )
            .add_column(
                Column::<Row>::new("name", lit!("Name"), |row, _: &CellContext| {
                    Box::new(TextWidget::new(lit!(row.name.clone())))
                })
                .width(ColumnWidth::Fixed(middle_w)),
            )
            .add_column(
                Column::<Row>::new("extra", lit!("Extra"), |_row, _: &CellContext| {
                    Box::new(TextWidget::new(lit!("x")))
                })
                .width(ColumnWidth::Fixed(60.0))
                .pinned(super::PinnedSide::Trailing),
            )
            .row_height(20.0)
            // Cell selection: this fixture drives the *column* cursor.
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(super::CellSelectionModel::new(
                TableSelectionMode::MultiCell,
            )),
    );
    tree.layout(SizeProposal {
        width: Some(table_w),
        height: Some(200.0),
    });
    (tree, table)
}

/// `n` unpinned Fixed columns of `col_w` px each, in a `table_w`-wide table
/// — the shared "content overflows the viewport, nothing pinned" rig.
fn build_wide_unpinned_table(col_w: f32, n: usize, table_w: f32) -> (WidgetTree, WidgetId) {
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let mut tv = TableView::new(model);
    for i in 0..n {
        let id = format!("c{i}");
        tv = tv.add_column(
            Column::<Row>::new(id.clone(), lit!(id.clone()), |row, _: &CellContext| {
                Box::new(TextWidget::new(lit!(row.name.clone())))
            })
            .width(ColumnWidth::Fixed(col_w)),
        );
    }
    // Cell selection: this fixture exists to drive the *column* cursor, and
    // a row-selection table has no column cursor for Home/End to move.
    let table = tree.add(
        tv.row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(super::CellSelectionModel::new(
                TableSelectionMode::MultiCell,
            )),
    );
    tree.layout(SizeProposal {
        width: Some(table_w),
        height: Some(200.0),
    });
    (tree, table)
}

fn scroll_x_of(tree: &WidgetTree, table: WidgetId) -> f32 {
    let any = tree.widget_as_any(table).unwrap();
    any.downcast_ref::<TableView<Row>>()
        .unwrap()
        .scroll_x_signal()
        .get()
}

fn max_scroll_x_of(tree: &WidgetTree, table: WidgetId) -> f32 {
    let any = tree.widget_as_any(table).unwrap();
    any.downcast_ref::<TableView<Row>>()
        .unwrap()
        .max_scroll_x_signal()
        .get()
}

fn set_scroll_x(tree: &WidgetTree, table: WidgetId, x: f32) {
    let any = tree.widget_as_any(table).unwrap();
    any.downcast_ref::<TableView<Row>>()
        .unwrap()
        .scroll_x_signal()
        .set(x);
}

/// An assistive `Focus` on a realized cell right of the Middle pane's
/// viewport scrolls the columns to it, as Ctrl+ArrowRight onto it would.
#[test]
fn an_assistive_focus_on_a_cell_right_of_the_viewport_scrolls_the_columns() {
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_widgets_testkit::item_focus_test_support::assistive_focus;
    let (mut tree, table) = build_wide_unpinned_table(200.0, 3, 300.0);
    focus_at(&mut tree, table, 0, 0);
    tree.layout(SizeProposal {
        width: Some(300.0),
        height: Some(200.0),
    });
    assert!(scroll_x_of(&tree, table).abs() < 0.01);
    let cell = realized_cell(&tree, table, (0, 2)).expect("the third column is realized");
    assert!(assistive_focus(&mut tree, widget_id_to_node_id(cell)));
    assert_eq!(read_focused_cell(&tree, table), Some((0, 2)));
    let scrolled = scroll_x_of(&tree, table);
    assert!(
        (scrolled - max_scroll_x_of(&tree, table)).abs() < 0.01 && scrolled > 0.0,
        "the columns scrolled to the last one: {scrolled}"
    );
}

/// A table below a page's view, above it or partly in it: an assistive `Focus`
/// on one of its cells shows the cell's row in the page, not short of it nor
/// past it, whether the table had focus already or takes it with the action
/// (the focus follow reveals the table first, then the row's chase runs with
/// a rectangle from before that scroll), and whether the table fits the page
/// or is taller than it.
#[test]
fn an_assistive_focus_on_a_cell_of_a_table_in_a_page_shows_it_there() {
    use crate::primitives::{FixedSize, VStack};
    use crate::scroll_area::ScrollArea;
    use teksilo_core::accessibility::widget_id_to_node_id;
    use teksilo_widgets_testkit::item_focus_test_support::assistive_focus;

    let size = SizeProposal::exact(400.0, 250.0);
    for table_height in [200.0_f32, 500.0] {
        // Where the page starts: at its top (the view below it), at its
        // bottom (the view above it), or with the view's top 100 dp down the
        // page, its first rows in sight. The last is the one where the row
        // shows until the focus follow, revealing the whole view, scrolls
        // the page on and takes it out of sight.
        for place in ["below the page", "above the page", "partly in view"] {
            let from_below = place != "above the page";
            for focused in [false, true] {
                let case = format!("a {table_height} dp table {}, focused {focused}", place);
                let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
                let table = tree.add(
                    TableView::new(rows(100))
                        .add_column(id_col())
                        .add_column(name_col())
                        .row_height(20.0),
                );
                let page = tree.add(
                    VStack::new()
                        .child(FixedSize::new().width(400.0).height(300.0))
                        .child(
                            FixedSize::new()
                                .width(400.0)
                                .height(table_height)
                                .child(table),
                        )
                        .child(FixedSize::new().width(400.0).height(300.0)),
                );
                let outer = ScrollArea::from_id(page).smooth_scrolling(false);
                let outer_y = outer.scroll_y_signal().clone();
                let max_y = outer.max_scroll_y_signal().clone();
                let outer_id = tree.add(outer);
                tree.layout(size);
                if focused {
                    tree.focus(table);
                    tree.layout(size);
                }
                outer_y.set(match place {
                    "below the page" => 0.0,
                    "above the page" => max_y.get(),
                    _ => 200.0,
                });
                tree.layout(size);
                // A row near the table's near edge, realized in its viewport
                // (below the header).
                let index = if from_below {
                    1
                } else {
                    (table_height / 20.0) as usize - 4
                };
                let cell_of = |tree: &WidgetTree| {
                    realized_cell(tree, table, (index, 0))
                        .unwrap_or_else(|| panic!("{case}: row {index} is realized"))
                };
                let view = tree.bounds(outer_id);
                let before = tree.bounds(cell_of(&tree));
                let out_of_view =
                    before.y + before.height <= view.y || before.y >= view.y + view.height;
                assert_eq!(
                    out_of_view,
                    place != "partly in view",
                    "{case}: row {index} {before:?} against the page {view:?}"
                );
                let node = widget_id_to_node_id(cell_of(&tree));
                assert!(
                    assistive_focus(&mut tree, node),
                    "{case}: the table took it"
                );
                tree.layout(size);
                tree.layout(size);
                assert_eq!(tree.focused(), Some(table), "{case}");
                let cell = tree.bounds(cell_of(&tree));
                assert!(
                    cell.y >= view.y - 0.5 && cell.y + cell.height <= view.y + view.height + 0.5,
                    "{case}: row {index} {cell:?} shows in the page {view:?} (scroll {})",
                    outer_y.get()
                );
            }
        }
    }
}

#[test]
fn scroll_x_clamps_after_the_pane_widens() {
    // Three unpinned Fixed columns totalling 600px in a narrow 300px table
    // force horizontal scroll. Widening the table live shrinks
    // `max_scroll_x` below the current position — `scroll_x` must clamp
    // down with it rather than stranding the view past the content edge.
    let (mut tree, table) = build_wide_unpinned_table(200.0, 3, 300.0);
    let max = max_scroll_x_of(&tree, table);
    assert!(max > 0.0, "columns must overflow the narrow table");
    set_scroll_x(&tree, table, max);
    assert_eq!(scroll_x_of(&tree, table), max);

    tree.layout(SizeProposal {
        width: Some(700.0),
        height: Some(200.0),
    });
    assert_eq!(max_scroll_x_of(&tree, table), 0.0, "content now fits");
    assert_eq!(
        scroll_x_of(&tree, table),
        0.0,
        "scroll_x must clamp down with the new (smaller) max_scroll_x"
    );
}

#[test]
fn pinned_columns_keep_their_bands_under_scroll() {
    let (mut tree, table) = build_pinned_scroll_table(400.0, 200.0);

    let cells0 = body_row_cells(&tree, table);
    assert_eq!(cells0.len(), 3, "id, name, extra");
    let id_x0 = tree.bounds(cells0[0]).x;
    let name_x0 = tree.bounds(cells0[1]).x;
    let extra_x0 = tree.bounds(cells0[2]).x;

    // The Middle band (and only it) must clip — otherwise a scrolled `name`
    // cell could paint over the pinned `id`/`extra` bands.
    let raw_bands = tree.children(first_body_row_id(&tree, table));
    assert_eq!(raw_bands.len(), 3, "leading + middle + trailing bands");
    assert!(
        !tree.widget_clips_children(raw_bands[0]),
        "the Leading band never needs to clip"
    );
    assert!(
        tree.widget_clips_children(raw_bands[1]),
        "the Middle band must clip"
    );
    assert!(
        !tree.widget_clips_children(raw_bands[2]),
        "the Trailing band never needs to clip"
    );

    let max = max_scroll_x_of(&tree, table);
    assert!(max > 0.0);
    set_scroll_x(&tree, table, 50.0_f32.min(max));
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: Some(200.0),
    });

    let cells1 = body_row_cells(&tree, table);
    assert_eq!(
        tree.bounds(cells1[0]).x,
        id_x0,
        "Leading column never moves"
    );
    assert_eq!(
        tree.bounds(cells1[2]).x,
        extra_x0,
        "Trailing column never moves"
    );
    let name_x1 = tree.bounds(cells1[1]).x;
    assert!(
        (name_x1 - (name_x0 - 50.0)).abs() < 0.5,
        "the Middle column shifts left by exactly scroll_x: got {name_x1}, want ~{}",
        name_x0 - 50.0
    );
}

#[test]
fn header_and_body_x_offsets_agree_under_scroll() {
    let (mut tree, table) = build_pinned_scroll_table(400.0, 200.0);
    set_scroll_x(&tree, table, 37.0);
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: Some(200.0),
    });

    let header_cells = header_row_cells(&tree, table);
    let body_cells = body_row_cells(&tree, table);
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
fn shift_wheel_scrolls_horizontally() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{ScrollDelta, WidgetEvent};
    let (mut tree, table) = build_wide_unpinned_table(200.0, 4, 300.0);
    // Pointer in the table body (below the header).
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
        scroll_x_of(&tree, table) > 0.0,
        "Shift+wheel must remap a vertical-only wheel to horizontal scroll"
    );
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(
        tv.scroll_y_signal().get(),
        0.0,
        "Shift+wheel must not also scroll vertically"
    );
}

#[test]
fn ensure_col_visible_follows_focus_in_both_directions() {
    // 5 unpinned 150px columns (750px total) in a 300px table.
    let (mut tree, table) = build_wide_unpinned_table(150.0, 5, 300.0);
    focus_at(&mut tree, table, 0, 0);
    assert_eq!(scroll_x_of(&tree, table), 0.0);

    // End jumps to the last column (display index 4), off the right edge —
    // scroll_x must advance to bring it into view.
    tree.press_key(Key::End, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 4)));
    let scrolled_right = scroll_x_of(&tree, table);
    assert!(
        scrolled_right > 0.0,
        "ensure-column-visible must scroll right to reveal column 4"
    );

    // Home jumps back to column 0, off the left edge of the now-scrolled
    // viewport — scroll_x must retreat back to 0.
    tree.press_key(Key::Home, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
    assert_eq!(
        scroll_x_of(&tree, table),
        0.0,
        "ensure-column-visible must scroll left back to 0 for column 0"
    );
}

#[test]
fn ensure_col_visible_never_scrolls_for_a_pinned_column() {
    // `id` is Leading-pinned; jumping the cursor there must never move
    // scroll_x even while the Middle pane is scrolled.
    let (mut tree, table) = build_pinned_scroll_table(400.0, 200.0);
    let max = max_scroll_x_of(&tree, table);
    set_scroll_x(&tree, table, max);
    focus_at(&mut tree, table, 0, 1); // `name`, the Middle column
    tree.press_key(Key::Home, Modifiers::NONE); // -> column 0, `id` (Leading)
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
    assert_eq!(
        scroll_x_of(&tree, table),
        max,
        "a Leading-pinned column is always visible; scroll_x must not move"
    );
}

#[test]
fn resize_handle_hit_tests_correctly_under_scroll() {
    // Two unpinned 300px columns in a 200px table: at scroll_x = 150 the
    // first column's trailing (resize) edge sits at local x = 300 - 150 =
    // 150, inside the viewport — the drag must resize THAT column using
    // window-space pointer deltas unaffected by the scroll offset.
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    let (mut tree, table) = build_wide_unpinned_table(300.0, 2, 200.0);
    let max = max_scroll_x_of(&tree, table);
    set_scroll_x(&tree, table, 150.0_f32.min(max));
    tree.layout(SizeProposal {
        width: Some(200.0),
        height: Some(200.0),
    });

    let table_bounds = tree.bounds(table);
    let resize_x = table_bounds.x + 150.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
    let resize_y = table_bounds.y + cp::HEADER_HEIGHT * 0.5;
    let drop_x = resize_x + 20.0;

    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(resize_x, resize_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(drop_x, resize_y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(drop_x, resize_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    let widths = tv.column_widths_signal().get();
    assert!(
        widths.contains_key("c0"),
        "dragging the first column's resize handle under scroll must commit its width override, got {widths:?}"
    );
    let got = widths["c0"];
    assert!(
        (got - 320.0).abs() < 1.0,
        "expected c0 to grow to ~320px, got {got}"
    );
}

// ── Helpers ────────────────────────────────────────────────────────────────

/// The first BODY `Role::Row` the walk reaches — distinguished from the
/// header (same `Role::Row`, but `Role::ColumnHeader` children once
/// band-flattened) by having at least one cell child. Either cell role
/// counts: a cell-selection table announces `Role::GridCell` so its selected
/// state reaches UIA, and a row-selection one stays on `Role::Cell`.
fn first_body_row_id(tree: &WidgetTree, root: WidgetId) -> WidgetId {
    let mut walker = vec![root];
    while let Some(id) = walker.pop() {
        if tree.accessibility_node(id).role() == Role::Row {
            let flat = flatten_through_bands(tree, tree.children(id));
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

/// The header strip's `Role::Row` — the one whose (band-flattened) children
/// are all `Role::ColumnHeader`.
fn header_row_widget_id(tree: &WidgetTree, root: WidgetId) -> WidgetId {
    let mut walker = vec![root];
    while let Some(id) = walker.pop() {
        if tree.accessibility_node(id).role() == Role::Row {
            let flat = flatten_through_bands(tree, tree.children(id));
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

fn body_row_cells(tree: &WidgetTree, root: WidgetId) -> Vec<WidgetId> {
    flatten_through_bands(tree, tree.children(first_body_row_id(tree, root)))
}

fn header_row_cells(tree: &WidgetTree, root: WidgetId) -> Vec<WidgetId> {
    flatten_through_bands(tree, tree.children(header_row_widget_id(tree, root)))
}

/// Walk the tree and return the cell IDs of the first (lowest row_index)
/// `Role::Row` found.
fn first_visible_row_cells(tree: &WidgetTree, root: WidgetId) -> Vec<WidgetId> {
    // Cells appear in tree order because place_children iterates them in
    // order; we just take the first row's children in tree order.
    let mut walker = vec![root];
    let mut best: Option<WidgetId> = None;
    while let Some(id) = walker.pop() {
        let info = tree.accessibility_node(id);
        if info.role() == Role::Row && best.is_none() {
            best = Some(id);
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    let row = best.expect("no Role::Row found");
    flatten_through_bands(tree, tree.children(row))
}

/// Expand any AT-transparent id (no `accessibility()` override, so the
/// walker's `AccessNodeBuilder` default of `Role::Unknown`) in `ids` into
/// its own children, recursively — the pane-band wrapper `RowBand` inserts
/// under column pinning (see `table_view::body`'s module docs) never calls
/// `set_role`, so this recovers the flat cell/header-cell list regardless
/// of whether the row split into Leading/Middle/Trailing bands.
fn flatten_through_bands(tree: &WidgetTree, ids: Vec<WidgetId>) -> Vec<WidgetId> {
    let mut out = Vec::new();
    for id in ids {
        if matches!(
            tree.accessibility_node(id).role(),
            Role::GenericContainer | Role::Unknown
        ) {
            out.extend(flatten_through_bands(tree, tree.children(id)));
        } else {
            out.push(id);
        }
    }
    out
}

fn count_role(tree: &WidgetTree, root: WidgetId, role: Role) -> usize {
    let mut walker = vec![root];
    let mut n = 0;
    while let Some(id) = walker.pop() {
        let info = tree.accessibility_node(id);
        if info.role() == role {
            n += 1;
        }
        for c in tree.children(id) {
            walker.push(c);
        }
    }
    n
}

// -----------------------------------------------------------------------------
// TableStyle::make_header_cell wiring.
// -----------------------------------------------------------------------------

#[test]
fn header_cells_route_through_table_style_make_header_cell() {
    // Installing a custom `TableStyle` whose `make_header_cell`
    // returns a sentinel widget proves the header cell wires its
    // chrome through the trait instead of building it inline. The
    // sentinel here is `RectWidget` with a `Selected` background —
    // every header cell ends up with this id as its root, so we can
    // count how many `Role::ColumnHeader` AT nodes have it as their
    // first descendant.
    use std::cell::Cell;
    use std::rc::Rc;
    use teksilo_core::build_context::BuildContext;
    use teksilo_core::styles::{
        TableGridRecipe, TableHeaderCellConfig, TableRowConfig, TableStyle,
    };
    use teksilo_core::widget_id::WidgetId;

    struct CountingStyle {
        calls: Rc<Cell<u32>>,
    }
    impl TableStyle for CountingStyle {
        fn make_header_cell(
            &self,
            cfg: &TableHeaderCellConfig,
            ctx: &mut BuildContext,
        ) -> WidgetId {
            self.calls.set(self.calls.get() + 1);
            // Return the label slot directly so we don't perturb
            // layout — a passthrough style.
            let _ = ctx;
            cfg.label
        }
        fn make_sort_indicator(
            &self,
            _direction: teksilo_core::styles::SortDirection,
            ctx: &mut BuildContext,
        ) -> WidgetId {
            ctx.add(crate::primitives::Spacer::new())
        }
        fn make_row_background(&self, _cfg: &TableRowConfig, ctx: &mut BuildContext) -> WidgetId {
            ctx.add(crate::primitives::Spacer::new())
        }
        fn grid(&self) -> TableGridRecipe {
            TableGridRecipe::default()
        }
    }

    let calls = Rc::new(Cell::new(0_u32));
    let style: Rc<dyn TableStyle> = Rc::new(CountingStyle {
        calls: calls.clone(),
    });
    let mut theme = teksilo_core::presets::intui::light();
    theme.style_slots.table = Some(style);
    let mut tree = WidgetTree::new().with_theme(theme);
    tree.add(
        TableView::new(rows(2))
            .add_column(id_col())
            .add_column(name_col()),
    );
    tree.layout(SizeProposal::exact(400.0, 240.0));
    let _ = tree.render();

    // One call per header cell — two columns means two calls.
    assert_eq!(
        calls.get(),
        2,
        "TableStyle::make_header_cell must be called once per header cell",
    );
}

// -- Boundary scroll chaining -----------------------------------------------

/// A TableView (40 × 20px rows in a ~120px viewport) above a filler inside an
/// outer ScrollArea, so chaining from the inner table to the outer area is
/// observable.
fn nested_table_fixture(inner: OverscrollBehavior) -> (WidgetTree, Signal<f32>, Signal<f32>) {
    use crate::primitives::{FixedSize, VStack};
    use crate::scroll_area::ScrollArea;
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let tv = TableView::new(rows(40))
        .add_column(id_col())
        .add_column(name_col())
        .row_height(20.0)
        .overscroll_behavior(inner);
    let inner_y = tv.scroll_y_signal().clone();
    let tv_id = tree.add(tv);
    let viewport = tree.add(FixedSize::new().width(220.0).height(120.0).child(tv_id));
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
fn nested_table_chains_to_outer_at_boundary() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, inner_y, outer_y) = nested_table_fixture(OverscrollBehavior::Chain);
    // Pointer in the table body (below the header).
    tree.pointer_move(Point::new(110.0, 90.0));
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
        "inner table should scroll down; got {inner_bottom}"
    );
    assert!(
        outer_y.get() < 0.01,
        "outer must not move while the inner absorbs"
    );

    tree.pointer_move(Point::new(110.0, 90.0));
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
        "outer scrolled because the inner chained the boundary"
    );
}

#[test]
fn keyboard_selection_chases_outer_scroll_area() {
    // A 200px TableView (20px rows, 20 rows) whose lower rows are below a 100px
    // outer ScrollArea's fold. Keyboard row nav keeps focus on the container
    // (rows/cells aren't focusable), so the focus-driven follow can't reveal the
    // focused row — ctx.ensure_visible must.
    use crate::primitives::{FixedSize, VStack};
    use crate::scroll_area::ScrollArea;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers};

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let tv = TableView::new(rows(20))
        .add_column(id_col())
        .add_column(name_col())
        .row_height(20.0);
    let tv_id = tree.add(tv);
    let tv_box = tree.add(FixedSize::new().width(220.0).height(200.0).child(tv_id));
    let filler = tree.add(
        FixedSize::new()
            .width(220.0)
            .height(200.0)
            .child(TextWidget::new(lit!(""))),
    );
    let outer_content = tree.add(VStack::new().child(tv_box).child(filler));
    let outer = ScrollArea::from_id(outer_content).smooth_scrolling(false);
    let outer_y = outer.scroll_y_signal().clone();
    let _outer = tree.add(outer);
    let sz = SizeProposal {
        width: Some(220.0),
        height: Some(100.0),
    };
    tree.layout(sz);

    tree.focus(tv_id);
    tree.layout(sz);
    outer_y.set(0.0);
    tree.layout(sz);
    assert!(outer_y.get().abs() < 0.01, "reset outer to top");
    // Place the pointer so the table's own focus/hover state is sane.
    tree.pointer_move(Point::new(110.0, 50.0));

    for _ in 0..20 {
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
    }
    tree.layout(sz);
    assert!(
        outer_y.get() > 0.01,
        "row nav below the fold must scroll the enclosing ScrollArea (got {})",
        outer_y.get()
    );
}

#[test]
fn nested_table_contain_blocks_chaining() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, ScrollDelta, WidgetEvent};
    let (mut tree, _inner_y, outer_y) = nested_table_fixture(OverscrollBehavior::Contain);
    tree.pointer_move(Point::new(110.0, 90.0));
    tree.dispatch_event(WidgetEvent::scroll(
        ScrollDelta::Pixels { x: 0.0, y: 9999.0 },
        Modifiers::NONE,
    ));
    tree.layout(SizeProposal {
        width: Some(220.0),
        height: Some(150.0),
    });
    tree.pointer_move(Point::new(110.0, 90.0));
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

// ── RTL (right-to-left) column layout ───────────────────────────────────────

use teksilo_core::environment::LayoutDirection;

/// Re-lay a freshly built table under RTL at the same 400×200 viewport.
fn relayout_rtl(tree: &mut WidgetTree) {
    tree.set_layout_direction(LayoutDirection::RightToLeft);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
}

#[test]
fn rtl_reverses_column_x_order_with_scrollbar() {
    // 50 rows → vertical scrollbar present. Body = 400 − 12 = 388;
    // id Fixed=60, name Flex=328. Under RTL the scrollbar moves to the
    // physical left, so the band starts at x=12 and columns fill it from
    // the right: id at 400−60=340, name at 340−328=12.
    let (mut tree, table, _) = build_table(50);
    relayout_rtl(&mut tree);

    let cells = first_visible_row_cells(&tree, table);
    assert_eq!(cells.len(), 2);
    let id_cell = tree.bounds(cells[0]);
    let name_cell = tree.bounds(cells[1]);

    // Widths are direction-neutral.
    assert!((id_cell.width - 60.0).abs() < 0.5, "id w {}", id_cell.width);
    assert!(
        (name_cell.width - 328.0).abs() < 0.5,
        "name w {}",
        name_cell.width
    );
    // Display column 0 (id) is now physically rightmost.
    assert!(
        id_cell.x > name_cell.x,
        "RTL: id.x={} should be right of name.x={}",
        id_cell.x,
        name_cell.x
    );
    assert!((id_cell.x - 340.0).abs() < 0.5, "id.x {}", id_cell.x);
    // The band shifted right by SCROLLBAR_THICKNESS (scrollbar now on the left).
    assert!(
        (name_cell.x - 12.0).abs() < 0.5,
        "name.x {} (band should start at SCROLLBAR_THICKNESS)",
        name_cell.x
    );
}

#[test]
fn rtl_right_anchors_content_without_scrollbar() {
    // 5 rows → no scrollbar. Body = 400; id=60, name Flex=340. RTL fills
    // from the right edge: id at 340, name at 0 (band_left = 0).
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let model = rows(5);
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    relayout_rtl(&mut tree);

    let cells = first_visible_row_cells(&tree, table);
    let id_cell = tree.bounds(cells[0]);
    let name_cell = tree.bounds(cells[1]);
    assert!((id_cell.x - 340.0).abs() < 0.5, "id.x {}", id_cell.x);
    assert!(
        name_cell.x.abs() < 0.5,
        "name.x {} (content right-anchored, no scrollbar gap)",
        name_cell.x
    );
}

#[test]
fn ltr_keeps_columns_left_to_right_control() {
    // Control for the RTL tests: same table, LTR, id leftmost.
    let (tree, table, _) = build_table(50);
    let cells = first_visible_row_cells(&tree, table);
    let id_cell = tree.bounds(cells[0]);
    let name_cell = tree.bounds(cells[1]);
    assert!(
        id_cell.x < name_cell.x,
        "LTR: id.x={} should be left of name.x={}",
        id_cell.x,
        name_cell.x
    );
    assert!(id_cell.x.abs() < 0.5, "id.x {}", id_cell.x);
}

#[test]
fn rtl_swaps_arrow_key_column_navigation() {
    // Columns run right-to-left, so ArrowLeft moves to the visually-left
    // column = the higher display index, and ArrowRight moves back.
    let (mut tree, table, _) = build_table(10);
    tree.set_layout_direction(LayoutDirection::RightToLeft);
    focus_at(&mut tree, table, 0, 0);

    tree.press_key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((0, 1)),
        "RTL ArrowLeft should advance to the next display column"
    );
    tree.press_key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(
        read_focused_cell(&tree, table),
        Some((0, 0)),
        "RTL ArrowRight should step back toward column 0"
    );
    // Home/End move rows here (this table selects rows), so they leave the
    // column alone in either direction — there is nothing for RTL to mirror.
    tree.press_key(Key::End, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((9, 0)));
    tree.press_key(Key::Home, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
}

#[test]
fn rtl_leaves_home_and_end_logical_in_a_cell_grid() {
    use teksilo_core::environment::LayoutDirection;
    let (mut tree, table, _) = build_cell_table(5);
    tree.set_layout_direction(LayoutDirection::RightToLeft);
    focus_at(&mut tree, table, 0, 0);
    // Leading is column 0 whichever way the columns run, so Home/End are the
    // one pair the mirroring must *not* touch.
    tree.press_key(Key::End, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 1)));
    tree.press_key(Key::Home, Modifiers::NONE);
    assert_eq!(read_focused_cell(&tree, table), Some((0, 0)));
}

#[test]
fn rtl_live_resize_tracks_without_drift() {
    // Regression guard for the RTL-specific Live-resize drift: under RTL
    // the resize handle is at a column's physical-LEFT edge, and widening
    // moves that edge left. A cell-local drag anchor would shift with it
    // mid-drag (the relayout below is the exact trigger); the window-space
    // anchor keeps the delta honest. With the old cell-local anchor this
    // test would read ~80 instead of ~100.
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col()) // Fixed(60), display 0 → physical RIGHT under RTL
            .add_column(name_col())
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    relayout_rtl(&mut tree);

    // No scrollbar: id occupies window x [340, 400]; its RTL resize handle
    // is just inside the physical-left edge at x≈340.
    let resize_handle = cp::RESIZE_HANDLE_WIDTH;
    let down_x = 340.0 + resize_handle * 0.5;
    let down_y = cp::HEADER_HEIGHT * 0.5;

    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    // Drag left in two steps with a relayout between — the relayout moves
    // id's physical-left edge, which is what used to corrupt the delta.
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x - 20.0, down_y)));
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x - 40.0, down_y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(down_x - 40.0, down_y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    let id_w = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.column_widths_signal()
            .get()
            .get("id")
            .copied()
            .unwrap_or(0.0)
    };
    assert!(
        (id_w - 100.0).abs() < 6.0,
        "RTL drag-left by 40px should widen id from 60 to ~100 (no drift); got {}",
        id_w
    );
}

// ── Variable row heights ───────────────────────────────────────────────────

/// Fixed-size leaf for height-driven cell delegates.
#[derive(Debug)]
struct FixedLeaf(f32, f32);
impl teksilo_core::widget::Widget for FixedLeaf {
    fn layout_response(
        &self,
        _proposal: SizeProposal,
        _ctx: &teksilo_core::widget::LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        teksilo_canvas::Size::new(self.0, self.1).into()
    }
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
fn exact_row_height_fn_positions_rows() {
    let heights = [60.0_f32, 20.0, 40.0];
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .show_header(false)
            .row_height_fn(move |i| heights[i]),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    let spans = row_spans(&tree, table);
    assert_eq!(spans.len(), 3);
    assert!((spans[0].0 - 0.0).abs() < 0.01 && (spans[0].1 - 60.0).abs() < 0.01);
    assert!((spans[1].0 - 60.0).abs() < 0.01 && (spans[1].1 - 20.0).abs() < 0.01);
    assert!((spans[2].0 - 80.0).abs() < 0.01 && (spans[2].1 - 40.0).abs() < 0.01);
}

#[test]
fn auto_row_height_measures_tallest_cell() {
    // Column A cells are 30 px tall, column B cells 44 px — the row must
    // measure to the tallest cell (44), not the 20 px estimate.
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let col_a = Column::<Row>::new("a", lit!("A"), |_row, _: &CellContext| {
        Box::new(FixedLeaf(50.0, 30.0))
    })
    .width(ColumnWidth::Fixed(60.0));
    let col_b = Column::<Row>::new("b", lit!("B"), |_row, _: &CellContext| {
        Box::new(FixedLeaf(50.0, 44.0))
    })
    .width(ColumnWidth::Flex(1.0));
    let table = tree.add(
        TableView::new(model)
            .add_column(col_a)
            .add_column(col_b)
            .show_header(false)
            .auto_row_height(20.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    let spans = row_spans(&tree, table);
    assert!(
        (spans[0].1 - 44.0).abs() < 0.01,
        "row height must be the tallest cell, got {}",
        spans[0].1
    );
    assert!(
        (spans[1].0 - 44.0).abs() < 0.01,
        "row 1 must sit below the measured row 0, got {}",
        spans[1].0
    );
}

#[test]
fn page_down_with_variable_heights_lands_on_offset_row() {
    use teksilo_core::event::{Key, Modifiers};
    // Heights alternate 20 / 60 px (tops 0, 20, 80, 100, 160, 180, 240…).
    // Viewport 200 from row 0 → the row containing y = 200 is row 5
    // (top 180), NOT row 10 that a fixed rows-per-page would produce.
    let model = rows(100);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .show_header(false)
            .row_height_fn(|i| if i % 2 == 0 { 20.0 } else { 60.0 }),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::PageDown, Modifiers::NONE);
    let after = read_focused_cell(&tree, table).unwrap();
    assert_eq!(
        after.0, 5,
        "PageDown must land on the row one viewport below (offset-driven)"
    );
}

#[test]
fn append_through_sort_filter_keeps_measured_prefix() {
    use teksilo_data::SortFilterListModel;
    // Auto-measure through a SortFilterListModel: the proxy emits
    // blanket `Reset`s, but its `first_changed_index` side-channel must
    // keep the measured prefix on append — row 1 stays at the measured
    // 30 px, it doesn't snap back to the 50 px estimate.
    let model = rows(4);
    let proxy = SortFilterListModel::new(model.clone());
    let col = Column::<Row>::new("a", lit!("A"), |_row, _: &CellContext| {
        Box::new(FixedLeaf(50.0, 30.0))
    })
    .width(ColumnWidth::Flex(1.0));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::from_source(proxy)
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

    model.push(Row {
        id: 99,
        name: "new".into(),
    });
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    let spans = row_spans(&tree, table);
    assert_eq!(spans.len(), 5);
    assert!(
        (spans[1].0 - 30.0).abs() < 0.01,
        "measured prefix must survive an append through SortFilterListModel, got y {}",
        spans[1].0
    );
}

#[test]
fn row_drop_insertion_with_variable_heights() {
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    // Heights [40, 10, 40, 40, 40]: dropping at y = 35 (lower half of
    // the tall row 0) must insert before row 1 — the naive midpoint
    // formula would skip past the short row 1.
    let heights = [40.0_f32, 10.0, 40.0, 40.0, 40.0];
    let model = rows(5);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(model.clone())
            .add_column(id_col())
            .add_column(name_col())
            .show_header(false)
            .row_height_fn(move |i| heights.get(i).copied().unwrap_or(40.0))
            .reorderable(true),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // Drag row 4 (id 4, spans 130..170) up to y = 35.
    let from = Point::new(150.0, 150.0);
    tree.dispatch_event(WidgetEvent::pointer_down(
        from,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x + 10.0, from.y)));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x, 35.0)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(from.x, 35.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    // Insertion before row 1: ids become [0, 4, 1, 2, 3].
    let ids: Vec<u32> = (0..model.len())
        .map(|i| model.with_item(i, |r| r.id).unwrap())
        .collect();
    assert_eq!(ids, vec![0, 4, 1, 2, 3]);
}

#[test]
fn reorder_drag_routes_to_source_accept_drop_without_mutating() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_canvas::Point;
    use teksilo_core::ObserverHandle;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::{
        DataChange, DragEligibility, DragSource, DropCommit, DropPosition, DropQuery, DropResponse,
        ListDataSource,
    };

    // The redesign's controlled path: a reorderable table routes the drop to
    // the SOURCE's accept_drop. An externally-owned source CAPTURES the
    // resolved move and returns true WITHOUT mutating its own store — the
    // old `on_reorder` hook, now expressed through the source trait.
    struct CapturingSource {
        items: Vec<Row>,
        captured: Rc<RefCell<Vec<(usize, usize)>>>,
    }
    impl ListDataSource for CapturingSource {
        type Item = Row;
        type Key = usize;
        fn len(&self) -> usize {
            self.items.len()
        }
        fn with_item<R>(&self, i: usize, f: impl FnOnce(&Row) -> R) -> Option<R> {
            self.items.get(i).map(f)
        }
        fn key_at(&self, i: usize) -> Option<usize> {
            (i < self.items.len()).then_some(i)
        }
        fn observe_changes(&self, _f: impl Fn(&DataChange) + 'static) -> ObserverHandle {
            ObserverHandle::new(Rc::new(()) as Rc<dyn std::any::Any>, 0, Rc::new(|_| {}))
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
    let items: Vec<Row> = (0..5)
        .map(|i| Row {
            id: i,
            name: format!("row {i}"),
        })
        .collect();
    let heights = [40.0_f32, 10.0, 40.0, 40.0, 40.0];
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::from_source(CapturingSource {
            items,
            captured: captured.clone(),
        })
        .add_column(id_col())
        .add_column(name_col())
        .show_header(false)
        .row_height_fn(move |i| heights.get(i).copied().unwrap_or(40.0))
        .reorderable(true),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // Drag row 4 (spans 130..170) up to y = 35 → insert before row 1.
    let from = Point::new(150.0, 150.0);
    tree.dispatch_event(WidgetEvent::pointer_down(
        from,
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x + 10.0, from.y)));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(from.x, 35.0)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(from.x, 35.0),
        PointerButton::Primary,
        Modifiers::NONE,
    ));

    assert_eq!(
        *captured.borrow(),
        vec![(4, 1)],
        "the drop is routed to the source's accept_drop with the resolved move"
    );
}
#[test]
fn auto_row_height_totals_settle_after_measurement() {
    // Regression: the root computes `max_scroll_y` before the pane's
    // measure pass. Without the pane's total-refresh poke, rows that
    // measure TALLER than the estimate left the totals stale forever —
    // the bottom of the content was unreachable and the last visible
    // row sat cut at the viewport edge.
    let model = rows(50);
    let col = Column::<Row>::new("a", lit!("A"), |_row, _: &CellContext| {
        Box::new(FixedLeaf(50.0, 44.0))
    })
    .width(ColumnWidth::Flex(1.0));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(col)
            .show_header(false)
            .auto_row_height(30.0),
    );
    for _ in 0..5 {
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
    }
    let max_scroll = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.max_scroll_y_signal().get()
    };
    // Realized rows measured 44 px; unrealized ones still estimate 30.
    // The total must at least exceed the all-estimate figure and the
    // scroll range must reach every measured row realized so far.
    assert!(
        max_scroll > 1300.0 + 0.5,
        "max_scroll must pick up measured heights, got {max_scroll} (stale = 1300)"
    );

    // Scroll to the (corrected) bottom and let realization settle: the
    // last row must end exactly at the viewport bottom — fully
    // reachable, nothing cut beyond reach.
    let scroll = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_y_signal().clone()
    };
    // Each measure → total-refresh → root re-place cycle spans two
    // layout passes; scrolling to the (growing) bottom extends the
    // measured region step by step — loop until the range stabilizes,
    // exactly like a user holding the wheel / thumb across frames.
    // Rows jumped over stay at their estimate (virtualization never
    // measures unrealized rows), so the total converges to
    // measured-so-far + estimates, not to the fully-measured figure.
    let read_max = |tree: &WidgetTree| {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.max_scroll_y_signal().get()
    };
    let mut settled = false;
    for _ in 0..60 {
        let max_before = read_max(&tree);
        scroll.set(max_before);
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
        // Compare AFTER the layout — the total-refresh poke updates the
        // max during the pass.
        let max_after = read_max(&tree);
        if (max_after - max_before).abs() < 0.01 && (scroll.get() - max_after).abs() < 0.01 {
            settled = true;
            break;
        }
    }
    assert!(settled, "scroll range must converge");

    // The user-facing invariant the total-refresh poke restores: at max
    // scroll the LAST row ends exactly at the viewport bottom — fully
    // reachable. (Pre-fix, the stale total left ~700 px of measured
    // content beyond the reachable range, with the last visible row's
    // lines cut at the viewport edge forever.)
    let max_scroll = {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.max_scroll_y_signal().get()
    };
    assert!(
        (scroll.get() - max_scroll).abs() < 0.01,
        "scroll must settle at max"
    );
    let spans = row_spans(&tree, table);
    let last_bottom = spans.last().map(|(y, h)| y + h).unwrap();
    assert!(
        (last_bottom - 200.0).abs() < 1.0,
        "at max scroll the last row must end at the viewport bottom, got {last_bottom}"
    );
}

#[test]
fn root_painted_row_decorations_clip_to_widget_bounds() {
    // Regression: alt-row stripes / grid lines / selection bands are
    // painted by the TableView root itself — `clips_children` doesn't
    // cover a widget's own paint, so the partially visible bottom
    // row's full-height stripe and its grid line bled past the
    // table's bottom edge ("the colored line overflows, not the
    // text"). The root paint now wraps the body band in a
    // SetClip/ClearClip pair.
    use teksilo_canvas::DrawCommand;

    let model = rows(50);
    let sel = SelectionModel::new(SelectionMode::Multi);
    sel.select(4); // the partial bottom row → selection band too
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let _table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .show_header(false)
            .row_height_fn(|_| 44.0) // 200 / 44 → bottom row is partial
            .alternating_rows(true)
            .grid_lines(super::GridLines::Horizontal)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });

    let frame = tree.render();
    let mut clips: Vec<[f32; 4]> = Vec::new();
    let mut saw_raw_overflow = false;
    for cmd in &frame.draw_order {
        match cmd {
            DrawCommand::SetClip(r) => clips.push([r.x, r.y, r.width, r.height]),
            DrawCommand::ClearClip => {
                clips.pop();
            }
            DrawCommand::Decoration(i) => {
                let rect = frame.decorations[*i].rect;
                let raw_bottom = rect[1] + rect[3];
                // Effective visible bottom = rect ∩ all active clips.
                let mut bottom = raw_bottom;
                for c in &clips {
                    bottom = bottom.min(c[1] + c[3]);
                }
                if raw_bottom > 200.5 {
                    saw_raw_overflow = true;
                }
                assert!(
                    bottom <= 200.5,
                    "a painted rect's visible region extends below the table \
                     (raw rect {rect:?}, effective bottom {bottom})"
                );
            }
            _ => {}
        }
    }
    // Sanity: the scenario must actually exercise the bug — at least
    // one raw rect (the partial bottom row's stripe / grid line)
    // extends past the bounds and relies on the clip.
    assert!(
        saw_raw_overflow,
        "expected a partial bottom-row decoration spanning past the bounds"
    );
}

#[test]
fn lazy_loading_rows_render_placeholder_cells_and_request_the_window() {
    // A windowed table source with nothing resident: every visible row is
    // `Loading`, so the body pane must render placeholder cells (not skip the
    // rows) and the table must nudge the source to load the realized window.
    use std::cell::RefCell;
    use std::ops::Range;
    use std::rc::Rc;
    use teksilo_core::ObserverHandle;
    use teksilo_data::{DataChange, ListDataSource, RowState};

    struct Windowed {
        total: usize,
        requested: Rc<RefCell<Vec<Range<usize>>>>,
    }
    impl ListDataSource for Windowed {
        type Item = Row;
        type Key = usize;
        fn len(&self) -> usize {
            self.total
        }
        fn with_item<R>(&self, _i: usize, _f: impl FnOnce(&Row) -> R) -> Option<R> {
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
        fn observe_changes(&self, _f: impl Fn(&DataChange) + 'static) -> ObserverHandle {
            ObserverHandle::new(Rc::new(()) as Rc<dyn std::any::Any>, 0, Rc::new(|_| {}))
        }
    }

    let requested = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::from_source(Windowed {
            total: 1000,
            requested: requested.clone(),
        })
        .add_column(id_col())
        .add_column(name_col())
        .show_header(false)
        .row_height(30.0),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(300.0),
    });

    // The body pane is the table's first child (header suppressed). 300px /
    // 30px = 10 visible + buffer → the loading rows realize as placeholder
    // row widgets, NOT skipped.
    let body_pane = tree.children(table)[0];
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
fn selection_band_desaturates_when_window_inactive() {
    use teksilo_canvas::DecorationKind;
    use teksilo_tokens::SurfaceRole;

    let model = rows(5);
    let sel = SelectionModel::new(SelectionMode::Single);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    sel.select(0); // even row → no AltRow stripe to confuse the colour match
    tree.focus(table); // view_focused = true

    let colors = teksilo_core::presets::intui::light().colors;
    let active = SurfaceRole::Selected.resolve(&colors).to_array();
    let inactive = SurfaceRole::SelectedInactive.resolve(&colors).to_array();
    assert_ne!(active, inactive);

    let band_colors = |tree: &mut WidgetTree| -> Vec<[f32; 4]> {
        tree.render()
            .decorations
            .iter()
            .filter(|d| matches!(d.kind, DecorationKind::WidgetBackground))
            .map(|d| d.color)
            .collect()
    };

    // Active window + focused view: the vivid Selected band is painted.
    let bands = band_colors(&mut tree);
    assert!(
        bands.contains(&active),
        "active window: vivid Selected band expected, got {bands:?}"
    );
    assert!(
        !bands.contains(&inactive),
        "active window: no muted band expected"
    );

    // Window blur: the band desaturates to SelectedInactive even though the
    // view keeps keyboard focus.
    tree.set_window_active(false);
    let bands = band_colors(&mut tree);
    assert!(
        bands.contains(&inactive),
        "inactive window: muted SelectedInactive band expected, got {bands:?}"
    );
    assert!(
        !bands.contains(&active),
        "inactive window: no vivid band expected"
    );

    // Reactivate: vivid band returns.
    tree.set_window_active(true);
    let bands = band_colors(&mut tree);
    assert!(
        bands.contains(&active),
        "reactivated window: vivid band returns, got {bands:?}"
    );
}

// ── Column resize grip ─────────────────────────────────────────────────────
//
// The grip straddles a column divider — `RESIZE_HANDLE_WIDTH` px into the cell
// on *each* side of it — so a cell owns the resize for its own trailing
// boundary AND for the one it shares with its predecessor. These tests pin
// that contract down from both halves, in both directions, plus the clamping
// and lifecycle rules that used to let a drag decouple from the pointer.

mod resize_grip {
    use super::*;
    use crate::styles::recipe_table_style as cp;
    use crate::table_view::column::{ColumnResizePolicy, PinnedSide};
    use teksilo_canvas::Point;
    use teksilo_core::environment::LayoutDirection;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    fn down(tree: &mut WidgetTree, x: f32, y: f32) {
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
    }
    fn moved(tree: &mut WidgetTree, x: f32, y: f32) {
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(x, y)));
    }
    fn up(tree: &mut WidgetTree, x: f32, y: f32) {
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(x, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
    }

    fn overrides(tree: &WidgetTree, table: WidgetId) -> std::collections::HashMap<String, f32> {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .column_widths_signal()
            .get()
    }

    fn relayout(tree: &mut WidgetTree) {
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(200.0),
        });
    }

    /// `id` Fixed(60) then `name` Flex(1) at a 400 px viewport with no
    /// scrollbars: `id` spans `[0, 60]`, `name` spans `[60, 400]`, and their
    /// divider sits at x = 60.
    fn two_column_table() -> (WidgetTree, WidgetId) {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col())
                .add_column(name_col())
                .row_height(20.0)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        (tree, table)
    }

    #[test]
    fn grip_reaches_into_the_next_column_so_a_one_pixel_overshoot_still_resizes() {
        // Regression: the grip used to live entirely inside the cell that owns
        // the divider (`local_x > cell_w - 4`). Aiming at the seam and landing
        // one pixel late put the press in the NEXT cell's label region, where
        // it cycled the sort or started a column-reorder drag — the divider
        // was only grabbable from one side.
        let (mut tree, table) = two_column_table();
        let y = cp::HEADER_HEIGHT * 0.5;
        // x = 61 is one pixel PAST the id/name divider, i.e. inside `name`.
        down(&mut tree, 61.0, y);
        moved(&mut tree, 91.0, y);
        up(&mut tree, 91.0, y);

        let w = overrides(&tree, table);
        assert!(
            (w.get("id").copied().unwrap_or(0.0) - 90.0).abs() < 0.5,
            "grabbing the divider from the trailing column must widen `id` \
             from 60 to 90; got {w:?}"
        );
        assert!(
            !w.contains_key("name"),
            "the pressed cell's own column must not move; got {w:?}"
        );
    }

    #[test]
    fn grip_still_resizes_the_owning_column_from_its_own_trailing_edge() {
        // The other half of the same divider — unchanged behaviour, asserted
        // so widening the grip can't silently swap which column moves.
        let (mut tree, table) = two_column_table();
        let y = cp::HEADER_HEIGHT * 0.5;
        down(&mut tree, 59.0, y);
        moved(&mut tree, 89.0, y);
        up(&mut tree, 89.0, y);

        let w = overrides(&tree, table);
        assert!(
            (w.get("id").copied().unwrap_or(0.0) - 90.0).abs() < 0.5,
            "got {w:?}"
        );
    }

    #[test]
    fn cursor_turns_to_col_resize_on_the_far_side_of_the_divider_too() {
        use teksilo_core::widget::CursorIcon;
        let (mut tree, _table) = two_column_table();
        let y = cp::HEADER_HEIGHT * 0.5;
        moved(&mut tree, 61.0, y);
        assert_eq!(
            tree.current_cursor(),
            CursorIcon::ColResize,
            "the grip's far half must advertise itself like the near half"
        );
    }

    #[test]
    fn drag_clamps_to_max_width_so_the_stored_override_matches_what_renders() {
        // The solver re-clamps every override to `[min_width, max_width]`, so
        // a drag that wrote the raw (unclamped) width left
        // `column_widths_signal` — a public handle apps read back and persist
        // — holding a width the table never renders.
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col())
                .add_column(name_col().max_width(200.0))
                .add_column(
                    Column::<Row>::new("extra", lit!("Extra"), |row, _: &CellContext| {
                        Box::new(TextWidget::new(lit!(row.name.clone())))
                    })
                    .width(ColumnWidth::Flex(1.0)),
                )
                .row_height(20.0)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        // id 60 fixed; leftover 340 split 1:1 → name 170, extra 170.
        // name spans [60, 230]; grab its trailing edge.
        let y = cp::HEADER_HEIGHT * 0.5;
        down(&mut tree, 229.0, y);
        moved(&mut tree, 429.0, y);
        relayout(&mut tree);
        let w = overrides(&tree, table);
        assert!(
            (w.get("name").copied().unwrap_or(0.0) - 200.0).abs() < 0.5,
            "a drag 200 px past the 200 px cap must store the cap, not the raw \
             overshoot; got {w:?}"
        );
        up(&mut tree, 429.0, y);
        let w = overrides(&tree, table);
        assert!(
            (w.get("name").copied().unwrap_or(0.0) - 200.0).abs() < 0.5,
            "and the committed value must agree; got {w:?}"
        );
    }

    #[test]
    fn a_column_narrower_than_the_grip_keeps_a_central_band_for_sorting() {
        // With a fixed 4 dp zone measured from the trailing edge, a 4 px-wide
        // column was 100 % resize zone: every press anywhere on its header
        // started a resize, so sort and reorder became unreachable and the
        // column could never be recovered except through the very gesture that
        // had swallowed everything.
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(
                    Column::<Row>::new("flag", lit!("Flag"), |_row, _: &CellContext| {
                        Box::new(TextWidget::new(lit!("!")))
                    })
                    .width(ColumnWidth::Fixed(4.0))
                    .min_width(2.0)
                    .sortable(true),
                )
                .add_column(name_col())
                .row_height(20.0)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        let y = cp::HEADER_HEIGHT * 0.5;
        // Dead centre of the 4 px column.
        down(&mut tree, 2.0, y);
        up(&mut tree, 2.0, y);

        let sort = {
            let any = tree.widget_as_any(table).unwrap();
            any.downcast_ref::<TableView<Row>>()
                .unwrap()
                .sort_signal()
                .get()
        };
        assert_eq!(
            sort,
            Some(("flag".to_string(), SortDirection::Ascending)),
            "a click in the middle of a very narrow column must still sort it"
        );
        assert!(
            !overrides(&tree, table).contains_key("flag"),
            "and must not have been swallowed as a resize"
        );
    }

    #[test]
    fn the_grip_does_not_reach_across_a_pane_seam() {
        // The first Middle-pane column's leading edge abuts the pinned Leading
        // pane. That boundary is a pane seam, not a column divider: under a
        // nonzero `scroll_x` the column on its far side is not the one
        // visually adjacent to it, so the grip must stop there. The pinned
        // column stays resizable from its OWN edge.
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col().pinned(PinnedSide::Leading))
                .add_column(name_col())
                .row_height(20.0)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        let y = cp::HEADER_HEIGHT * 0.5;

        // One pixel into the Middle pane — must NOT resize the pinned column.
        down(&mut tree, 61.0, y);
        moved(&mut tree, 91.0, y);
        up(&mut tree, 91.0, y);
        assert!(
            !overrides(&tree, table).contains_key("id"),
            "a press across the pane seam must not resize the pinned column"
        );

        // Its own trailing edge still works.
        down(&mut tree, 59.0, y);
        moved(&mut tree, 89.0, y);
        up(&mut tree, 89.0, y);
        let w = overrides(&tree, table);
        assert!(
            (w.get("id").copied().unwrap_or(0.0) - 90.0).abs() < 0.5,
            "the pinned column resizes from its own edge; got {w:?}"
        );
    }

    #[test]
    fn rtl_grip_straddles_the_divider_and_drag_direction_inverts() {
        // Under RTL the display order runs right-to-left, so `id` (display
        // slot 0) sits at [340, 400] and `name` at [0, 340]; their divider is
        // at x = 340 and the far half of the grip lives at `name`'s physical
        // RIGHT edge. Dragging that divider physically LEFT widens `id`.
        let (mut tree, table) = two_column_table();
        tree.set_layout_direction(LayoutDirection::RightToLeft);
        relayout(&mut tree);

        let y = cp::HEADER_HEIGHT * 0.5;
        down(&mut tree, 339.0, y);
        moved(&mut tree, 309.0, y);
        up(&mut tree, 309.0, y);

        let w = overrides(&tree, table);
        assert!(
            (w.get("id").copied().unwrap_or(0.0) - 90.0).abs() < 0.5,
            "RTL: dragging the divider left from the trailing column must \
             widen `id` from 60 to 90; got {w:?}"
        );
    }

    #[test]
    fn on_release_policy_shows_a_guide_line_and_commits_only_on_pointer_up() {
        // `OnRelease` moves nothing until the button comes up, so without the
        // guide line the entire drag had zero positional feedback — the user
        // could not tell whether the gesture had even been recognised.
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col())
                .add_column(name_col())
                .row_height(20.0)
                .column_resize_policy(ColumnResizePolicy::OnRelease)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        let y = cp::HEADER_HEIGHT * 0.5;

        down(&mut tree, 398.0, y);
        moved(&mut tree, 428.0, y);

        let preview = {
            let any = tree.widget_as_any(table).unwrap();
            any.downcast_ref::<TableView<Row>>()
                .unwrap()
                .resize_preview_x
                .get()
        };
        assert!(
            preview.is_some_and(|x| (x - 430.0).abs() < 0.5),
            "the guide must track the prospective divider (400 + 30); got {preview:?}"
        );
        assert!(
            overrides(&tree, table).is_empty(),
            "OnRelease must not commit mid-drag"
        );

        up(&mut tree, 428.0, y);
        let w = overrides(&tree, table);
        assert!(
            (w.get("name").copied().unwrap_or(0.0) - 370.0).abs() < 0.5,
            "commit on release; got {w:?}"
        );
        let preview = {
            let any = tree.widget_as_any(table).unwrap();
            any.downcast_ref::<TableView<Row>>()
                .unwrap()
                .resize_preview_x
                .get()
        };
        assert!(preview.is_none(), "the guide must clear on release");
    }

    #[test]
    fn losing_the_window_mid_drag_abandons_the_resize_instead_of_ghost_dragging() {
        // The OS delivers no PointerUp to a window that lost focus with the
        // button down. The shared drag state used to outlive the gesture, so
        // the next bare PointerMove — no button held — kept dragging the
        // column.
        let (mut tree, table) = two_column_table();
        let y = cp::HEADER_HEIGHT * 0.5;
        down(&mut tree, 398.0, y);
        moved(&mut tree, 428.0, y);
        relayout(&mut tree);
        let during = overrides(&tree, table)
            .get("name")
            .copied()
            .unwrap_or_default();
        assert!((during - 370.0).abs() < 0.5, "sanity: got {during}");

        tree.set_window_active(false);
        moved(&mut tree, 528.0, y);
        relayout(&mut tree);
        let after = overrides(&tree, table)
            .get("name")
            .copied()
            .unwrap_or_default();
        assert!(
            (after - during).abs() < 0.001,
            "a move after deactivation must not keep resizing; {during} → {after}"
        );
    }

    #[test]
    fn a_cancelled_press_on_a_header_picks_no_column_up() {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col())
                .add_column(name_col())
                .row_height(20.0)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        let y = cp::HEADER_HEIGHT * 0.5;
        down(&mut tree, 20.0, y);
        tree.set_window_active(false);
        tree.set_window_active(true);
        // No button is down. A click then drops what these moves picked up.
        for x in [30.0, 40.0, 60.0, 200.0, 300.0] {
            moved(&mut tree, x, y);
        }
        down(&mut tree, 300.0, y);
        up(&mut tree, 300.0, y);
        let any = tree.widget_as_any(table).unwrap();
        let order = any.downcast_ref::<TableView<Row>>().unwrap();
        assert!(order.column_order_signal().get().is_empty());
    }

    #[test]
    fn a_cancelled_press_ends_the_resize_and_its_guide() {
        // Not only the window going away: a modal opening, or the platform
        // taking the pointer, ends the press with no PointerUp.
        use teksilo_core::pointer::{CancelReason, PointerId};
        use teksilo_core::window::NoopWindowOps;
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col())
                .add_column(name_col())
                .row_height(20.0)
                .column_resize_policy(ColumnResizePolicy::OnRelease)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        let preview = |tree: &WidgetTree| {
            let any = tree.widget_as_any(table).unwrap();
            let table = any.downcast_ref::<TableView<Row>>().unwrap();
            table.resize_preview_x.get()
        };
        let y = cp::HEADER_HEIGHT * 0.5;
        down(&mut tree, 398.0, y);
        moved(&mut tree, 428.0, y);
        assert!(preview(&tree).is_some(), "sanity: the guide shows");

        tree.cancel_pointer(
            PointerId::MOUSE,
            CancelReason::ModalOpened,
            &mut NoopWindowOps,
        );
        assert!(preview(&tree).is_none(), "the guide goes with the press");
        moved(&mut tree, 528.0, y);
        up(&mut tree, 528.0, y);
        assert!(preview(&tree).is_none());
        assert!(
            overrides(&tree, table).is_empty(),
            "an interrupted resize sets no width"
        );
    }

    #[test]
    fn a_resizable_column_header_advertises_increment_and_decrement_to_at() {
        // Drag-resize is otherwise pointer-only — unreachable by a screen
        // reader, switch access, or the automation MCP, all of which act
        // through AccessKit.
        use teksilo_core::accesskit::Action;
        let (tree, table) = two_column_table();
        let mut walker = vec![table];
        let mut header = None;
        while let Some(n) = walker.pop() {
            if tree.accessibility_node(n).role() == Role::ColumnHeader {
                header = Some(n);
                break;
            }
            for c in tree.children(n) {
                walker.push(c);
            }
        }
        let header = header.expect("a column header must exist");
        let node = tree.accessibility_node(header);
        let actions = node.actions().to_vec();
        assert!(
            actions.contains(&Action::Increment) && actions.contains(&Action::Decrement),
            "a resizable column header must advertise Increment/Decrement; got {actions:?}"
        );
    }

    #[test]
    fn at_increment_widens_the_column_and_respects_its_bounds() {
        use teksilo_core::accesskit::Action;
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(5))
                .add_column(id_col().max_width(70.0))
                .add_column(name_col())
                .row_height(20.0)
                .show_internal_scrollbars(false),
        );
        relayout(&mut tree);
        let header = tree.find_by_label("ID").expect("the ID header cell");
        // id is Fixed(60) capped at 70; one 8 px step lands at 68.
        assert!(
            tree.dispatch_access_action(
                teksilo_core::accessibility::widget_id_to_node_id(header),
                Action::Increment,
                None,
                &mut teksilo_core::window::ops::NoopWindowOps,
            ),
            "the header must handle the Increment it advertised"
        );
        relayout(&mut tree);
        let w = overrides(&tree, table);
        assert!(
            (w.get("id").copied().unwrap_or(0.0) - 68.0).abs() < 0.5,
            "one Increment must step the column by COLUMN_RESIZE_STEP; got {w:?}"
        );
        // A second step would reach 76 — clamped to the 70 px cap, matching
        // what a pointer drag would have stored.
        assert!(
            tree.dispatch_access_action(
                teksilo_core::accessibility::widget_id_to_node_id(header),
                Action::Increment,
                None,
                &mut teksilo_core::window::ops::NoopWindowOps,
            ),
            "the header must handle the Increment it advertised"
        );
        relayout(&mut tree);
        let w = overrides(&tree, table);
        assert!(
            (w.get("id").copied().unwrap_or(0.0) - 70.0).abs() < 0.5,
            "the AT path must clamp exactly like the drag path; got {w:?}"
        );
    }

    #[test]
    fn the_documented_settings_round_trip_terminates_instead_of_recursing() {
        // docs/table-view.md ("Persistence") wires the table's width signal
        // into a settings signal and the settings signal back into
        // `set_column_widths`. `Signal::set` carries no equality check by
        // design, so an unguarded setter closes that pair into an unbounded
        // mutual recursion — and a `ColumnResizePolicy::Live` drag writes a
        // width on *every* pointer move, so the very first tick of the very
        // first resize would blow the notify-depth guard.
        //
        // Modelled here on the real `imperative::set_column_widths` (the
        // guard `TableView`/`TreeTableView` both route through), with the
        // app-side hop left unguarded exactly as an app would write it.
        use crate::table_view::imperative;
        use std::cell::Cell;
        use std::collections::HashMap;
        use std::rc::Rc;

        let table_widths: Signal<HashMap<String, f32>> = Signal::new(HashMap::new());
        let store: Signal<HashMap<String, f32>> = Signal::new(HashMap::new());
        let notifications = Rc::new(Cell::new(0_u32));

        // table -> store (the app's `observe`, no equality check).
        let _to_store = table_widths.observe({
            let store = store.clone();
            let seen = notifications.clone();
            move |w| {
                seen.set(seen.get() + 1);
                store.set(w.clone());
            }
        });
        // store -> table (the guarded widget setter).
        let _to_table = store.observe({
            let table_widths = table_widths.clone();
            move |w| imperative::set_column_widths(&table_widths, w.clone())
        });

        // One drag tick. Without the guard this recurses until the
        // notify-depth guard panics.
        let mut w = HashMap::new();
        w.insert("name".to_string(), 370.0);
        table_widths.set(w.clone());

        assert_eq!(
            notifications.get(),
            1,
            "the round trip must settle after exactly one pass"
        );
        assert_eq!(table_widths.get(), w);
        assert_eq!(store.get(), w);

        // A no-change write is inert on both edges.
        imperative::set_column_widths(&table_widths, w);
        assert_eq!(notifications.get(), 1, "an unchanged map must not notify");
    }

    #[test]
    fn header_strip_paints_a_separator_at_every_column_boundary() {
        // The separator IS the resize affordance: it is the only thing that
        // shows where the grip is. The body's vertical grid lines are gated on
        // `GridLines` (default `None`) and are clipped to the body anyway, so
        // the header used to offer no cue at all.
        let (mut tree, _table) = two_column_table();
        let frame = tree.render();
        let found = frame.decorations.iter().any(|d| {
            let [x, y, w, h] = d.rect;
            (x - 59.0).abs() < 0.6
                && w <= 1.5
                && y.abs() < 0.6
                && (h - cp::HEADER_HEIGHT).abs() < 0.6
        });
        assert!(
            found,
            "expected a full-height header separator at the id/name divider \
             (x≈59, h={}); decorations={:?}",
            cp::HEADER_HEIGHT,
            frame.decorations.iter().map(|d| d.rect).collect::<Vec<_>>()
        );
    }
}

// ── Editor release, and the spreadsheet selection chords ───────────────────

#[test]
fn an_open_editor_keeps_the_keys_it_needs() {
    // Rows are not focusable nodes, so a key the editor ignores bubbles
    // straight to the table. A single-line editor does nothing with PageDown,
    // and the table used to page the cursor out from under the edit.
    let (mut tree, table, _) = build_table(50);
    focus_at(&mut tree, table, 5, 0);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.editing_cell_signal().set(Some((5, 0)));
    }

    for key in [Key::PageDown, Key::Home, Key::End, Key::PageUp] {
        tree.press_key(key, Modifiers::NONE);
        assert_eq!(
            read_focused_cell(&tree, table),
            Some((5, 0)),
            "{key:?} belongs to the editor while one is open"
        );
    }

    // Escape still reaches the table — it is about the edit, not the text.
    tree.press_key(Key::Escape, Modifiers::NONE);
    let any = tree.widget_as_any(table).unwrap();
    let tv = any.downcast_ref::<TableView<Row>>().unwrap();
    assert_eq!(tv.editing_cell_signal().get(), None);
}

#[test]
fn ctrl_space_selects_the_column_and_shift_space_the_row() {
    // The ARIA grid pattern and Excel both read these two this way. Reading
    // them as the file manager's "toggle the focused item" would take a
    // spreadsheet user's two most-used selection chords.
    let model = rows(4);
    let cs = super::CellSelectionModel::new(TableSelectionMode::MultiCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 1, 1);

    tree.press_key(Key::Space, Modifiers::CTRL);
    let got: Vec<_> = cs.selection_signal().get().into_iter().collect();
    assert_eq!(got, vec![(0, 1), (1, 1), (2, 1), (3, 1)], "the column");

    tree.press_key(Key::Space, Modifiers::SHIFT);
    let got: Vec<_> = cs.selection_signal().get().into_iter().collect();
    assert_eq!(got, vec![(1, 0), (1, 1)], "the row");
}

#[test]
fn ctrl_shift_a_deselects_a_multi_row_table() {
    use teksilo_data::{SelectionMode, SelectionModel};
    let model = rows(6);
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    tree.focus(table);

    tree.press_key(Key::A, Modifiers::COMMAND);
    assert_eq!(sel.count(), 6);
    tree.press_key(Key::A, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(sel.count(), 0);
}

#[test]
fn a_non_selectable_table_stays_pure_structure() {
    // Nothing to select means nothing to drive, so `Role::Table` is right
    // there — the static-structure ARIA role, and what a screen reader should
    // read in browse mode rather than as a navigable grid.
    let model = rows(3);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::None),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(tree.accessibility_node(table).role(), Role::Table);
}

#[test]
fn a_cell_selection_table_announces_grid_cells() {
    // `Role::Cell` gets no UIA `SelectionItem` pattern from AccessKit, so a
    // selected cell announced that way never reports `IsSelected` on Windows.
    // `Role::GridCell` does, and maps identically on macOS and AT-SPI.
    let (tree, table, _) = build_cell_table(3);
    assert!(
        count_role(&tree, table, Role::GridCell) > 0,
        "cell-selection tables announce GridCell"
    );

    // A row-selection table's cells carry their row's selected state, which
    // a `Role::Row` cannot say to UIA: grid cells too.
    let (tree, table, _) = build_table(3);
    assert!(count_role(&tree, table, Role::GridCell) > 0);
    assert_eq!(count_role(&tree, table, Role::Cell), 0);

    // With no selection there is no state to carry: plain cells.
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(3))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::None),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(
        count_role(&tree, table, Role::GridCell),
        0,
        "a table with no selection has no grid cells"
    );
    assert!(count_role(&tree, table, Role::Cell) > 0);
}

#[test]
fn a_row_answers_the_scroll_into_view_an_assistive_client_sends() {
    // The one scroll action all three AccessKit adapters actually consume —
    // UIA's `IScrollItemProvider`, AppKit's `accessibilityScrollToVisible`,
    // AT-SPI's `ScrollTo`. Rows are not focusable nodes, so without it a
    // screen reader has no way to bring one into view. `ListView` and
    // `TreeView` have answered it since they shipped; the tables did not.
    let (mut tree, table, _) = build_table(100);
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    assert_eq!(read_scroll(&tree, table), 0.0);

    // Scroll away, then ask a realized row to reveal itself. The id is
    // resolved *after* the relayout: the pane rebuilds its rows on scroll, so
    // one captured earlier would name a destroyed widget.
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_y_signal().set(600.0);
    }
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    let row = first_body_row_id(&tree, table);
    let mut ops = teksilo_core::window::NoopWindowOps;
    let handled = tree.dispatch_access_action(
        teksilo_core::accessibility::widget_id_to_node_id(row),
        teksilo_core::accesskit::Action::ScrollIntoView,
        None,
        &mut ops,
    );
    assert!(handled, "ScrollIntoView must be serviced");
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    // And it actually moved the viewport, rather than reporting success and
    // doing nothing: the row the walker named sits below the visible band, so
    // revealing it scrolls down to its bottom edge.
    assert!(
        read_scroll(&tree, table) > 600.0,
        "ScrollIntoView must move the viewport toward the row"
    );
}

// ── Regressions from the data-view keyboard review ─────────────────────────

#[test]
fn a_minus_still_opens_the_editor_in_a_flat_table() {
    // `-` is unshifted on a US board, so the tree chords claimed it before
    // the type-to-edit arm ever ran — and a flat table has no subtree to
    // expand, so the key simply vanished. Starting a negative number in an
    // `ANY_KEY` column is exactly the case that broke.
    use std::cell::Cell;
    use std::rc::Rc;
    let fired = Rc::new(Cell::new(0));
    let f = fired.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(5))
            .add_column(id_col().editable(true))
            .add_column(name_col())
            .row_height(20.0)
            .edit_triggers(super::EditTriggers::F2 | super::EditTriggers::ANY_KEY)
            .on_cell_edit_request(move |_, _, _| f.set(f.get() + 1)),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 0, 0);
    tree.press_key(Key::Character('-'), Modifiers::NONE);
    assert_eq!(fired.get(), 1, "the flat table's editor must still open");
}

#[test]
fn ctrl_space_stays_a_toggle_in_a_single_cell_table() {
    // "Select the column" has no reading for a mode that holds one cell, and
    // performing it broke the mode's own invariant.
    let model = rows(4);
    let cs = super::CellSelectionModel::new(TableSelectionMode::SingleCell);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .selection_mode(TableSelectionMode::SingleCell)
            .cell_selection(cs.clone()),
    );
    tree.layout(SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    });
    focus_at(&mut tree, table, 1, 1);

    tree.press_key(Key::Space, Modifiers::CTRL);
    let got: Vec<_> = cs.selection_signal().get().into_iter().collect();
    assert_eq!(got, vec![(1, 1)], "one cell, not the whole column");
}

#[test]
fn a_row_advertises_the_scroll_into_view_it_answers() {
    // Every adapter gates its scroll pattern on the node *supporting* the
    // action, so handling it without advertising it left the row unreachable
    // to a real screen reader even though a synthetic dispatch worked.
    use teksilo_core::accesskit::Action;
    let (tree, table, _) = build_table(50);
    let row = first_body_row_id(&tree, table);
    assert!(
        tree.accessibility_node(row)
            .actions()
            .contains(&Action::ScrollIntoView),
        "the row must advertise the action, not only handle it"
    );
}

// ── A cell's own controls ──────────────────────────────────────────────────

/// A 200-row table whose second column is a checkbox, 35 rows realized.
fn checkbox_table() -> (
    WidgetTree,
    WidgetId,
    teksilo_core::signal::Signal<bool>,
    SizeProposal,
) {
    // One shared signal across every row: the test only needs to observe that
    // Space reached *a* checkbox, and a per-row signal would mean threading a
    // map through the delegate for nothing.
    let checked = teksilo_core::signal::Signal::new(false);
    let ck = checked.clone();
    let model = rows(200);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(
                Column::<Row>::new("done", lit!("Done"), move |_row, _: &CellContext| {
                    Box::new(crate::checkbox::Checkbox::new(ck.clone()))
                })
                .width(ColumnWidth::Fixed(60.0)),
            )
            .row_height(20.0),
    );
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(p);
    tree.focus(table);
    (tree, table, checked, p)
}

#[test]
fn a_table_is_one_tab_stop_however_many_cells_are_realized() {
    // A checkbox column used to put every realized cell in the Tab order — 36
    // stops here, and a different 36 after scrolling. Pressing Tab cannot
    // detect that (the table claims Tab for its cell cursor), which is why
    // this reads the traversal graph directly.
    let (tree, table, _ck, _p) = checkbox_table();
    let stops = tree.tab_stops_within(table);
    assert_eq!(
        stops.len(),
        1,
        "a grid is one Tab stop; got {} — a cell control has leaked into the \
         Tab order, where its presence tracks the scroll position",
        stops.len()
    );
}

#[test]
fn space_checks_the_focused_cell_and_leaves_the_selection_alone() {
    use teksilo_data::{SelectionMode, SelectionModel};
    let checked = teksilo_core::signal::Signal::new(false);
    let ck = checked.clone();
    let sel = SelectionModel::new(SelectionMode::Multi);
    let model = rows(20);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(model)
            .add_column(id_col())
            .add_column(
                Column::<Row>::new("done", lit!("Done"), move |_row, _: &CellContext| {
                    Box::new(crate::checkbox::Checkbox::new(ck.clone()))
                })
                .width(ColumnWidth::Fixed(60.0)),
            )
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(p);
    // Cursor on the checkbox column of row 2.
    focus_at(&mut tree, table, 2, 1);
    sel.select(2);

    tree.press_key(Key::Space, Modifiers::NONE);
    tree.layout(p);
    assert!(checked.get(), "Space reaches the focused cell's checkbox");
    assert_eq!(sel.selected_indices(), vec![2], "selection untouched");

    // The id column publishes no toggle, so Space is the selection there.
    focus_at(&mut tree, table, 2, 0);
    tree.press_key(Key::Space, Modifiers::NONE);
    tree.layout(p);
    assert!(
        checked.get(),
        "the checkbox is not touched from another column"
    );
    assert_eq!(
        sel.selected_indices(),
        Vec::<usize>::new(),
        "row toggled off"
    );
}

/// Ctrl+Space on a checkbox cell toggles the row's selection and leaves the
/// box alone, as Ctrl+Space does on a `ListView` row with a checkbox: Space
/// is "check this", Ctrl+Space is "select this".
#[test]
fn ctrl_space_on_a_checkbox_cell_toggles_the_selection_not_the_box() {
    use teksilo_data::{SelectionMode, SelectionModel};
    let checked = teksilo_core::signal::Signal::new(false);
    let ck = checked.clone();
    let sel = SelectionModel::new(SelectionMode::Multi);
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(20))
            .add_column(id_col())
            .add_column(
                Column::<Row>::new("done", lit!("Done"), move |_row, _: &CellContext| {
                    Box::new(crate::checkbox::Checkbox::new(ck.clone()))
                })
                .width(ColumnWidth::Fixed(60.0)),
            )
            .row_height(20.0)
            .selection_mode(TableSelectionMode::MultiRow)
            .selection(sel.clone()),
    );
    let p = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(p);
    focus_at(&mut tree, table, 0, 1);
    sel.select(0);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);
    tree.press_key(Key::ArrowDown, Modifiers::CTRL);

    tree.press_key(Key::Space, Modifiers::CTRL);
    tree.layout(p);
    assert!(!checked.get(), "Ctrl+Space does not check the box");
    assert_eq!(sel.selected_indices(), vec![0, 2], "it adds the row");

    tree.press_key(Key::Space, Modifiers::CTRL);
    tree.layout(p);
    assert!(!checked.get());
    assert_eq!(sel.selected_indices(), vec![0], "and takes it back out");
}

#[test]
fn resize_drag_moves_the_grabbed_divider_with_the_pointer_and_leaves_preceding_columns_alone() {
    // Three Flex(1) columns at 300 px → 100 each, dividers at 100 and 200.
    // Drag the b|c divider right by 30. The solver shares the leftover among
    // every un-overridden flex column, `a` included — so without the commit
    // freezing `a`, `a` would shrink, `b`'s leading edge would slide left,
    // and the grabbed divider would move by only half the pointer travel.
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    fn flex_col(id: &'static str) -> Column<Row> {
        Column::<Row>::new(id, lit!(id), |row, _: &CellContext| {
            Box::new(TextWidget::new(lit!(row.name.clone())))
        })
        .width(ColumnWidth::Flex(1.0))
    }
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(3))
            .add_column(flex_col("a"))
            .add_column(flex_col("b"))
            .add_column(flex_col("c"))
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    let proposal = SizeProposal {
        width: Some(300.0),
        height: Some(200.0),
    };
    tree.layout(proposal);

    fn header_cells(tree: &WidgetTree, table: WidgetId) -> Vec<WidgetId> {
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
        let mut out = Vec::new();
        walk(tree, table, &mut out);
        out.sort_by(|x, y| tree.bounds(*x).x.total_cmp(&tree.bounds(*y).x));
        out
    }
    let cells = header_cells(&tree, table);
    assert_eq!(cells.len(), 3);
    assert!((tree.bounds(cells[1]).right() - 200.0).abs() < 0.01);

    use crate::styles::recipe_table_style as cp;
    let y = cp::HEADER_HEIGHT * 0.5;
    let down_x = 200.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    // Several small moves with a layout between each, like real frames.
    let mut x = down_x;
    for _ in 0..10 {
        x += 3.0;
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(x, y)));
        tree.layout(proposal);
        let cells = header_cells(&tree, table);
        let divider = tree.bounds(cells[1]).right();
        assert!(
            (divider - (x + cp::RESIZE_HANDLE_WIDTH * 0.5)).abs() < 0.01,
            "the grabbed divider must sit under the pointer: pointer {x}, divider {divider}"
        );
        assert!(
            (tree.bounds(cells[0]).width - 100.0).abs() < 0.01,
            "the column before the divider must not move; got {}",
            tree.bounds(cells[0]).width
        );
    }
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(x, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.layout(proposal);

    let widths = {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .column_widths_signal()
            .get()
    };
    assert!(
        (widths.get("b").copied().unwrap_or(0.0) - 130.0).abs() < 0.01,
        "b grows by the pointer travel; got {widths:?}"
    );
    assert!(
        (widths.get("a").copied().unwrap_or(0.0) - 100.0).abs() < 0.01,
        "a is frozen at the width it had on screen; got {widths:?}"
    );
    assert!(
        !widths.contains_key("c"),
        "c stays flex — it is the column meant to absorb the change; got {widths:?}"
    );
    let cells = header_cells(&tree, table);
    assert!((tree.bounds(cells[2]).width - 70.0).abs() < 0.01);
}

#[test]
fn header_separators_follow_a_column_resize_and_a_horizontal_scroll() {
    // The header strip paints its separators from the shared widths and
    // `scroll_x`, yet its own bounds never change on either — so unless it
    // asks for a repaint, the walker replays its cached frame and the lines
    // stay where they were while the cells (whose bounds did change) move.
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    fn header_separator_xs(tree: &mut WidgetTree) -> Vec<f32> {
        let frame = tree.render();
        let mut xs: Vec<f32> = frame
            .decorations
            .iter()
            .filter(|d| {
                let [_, y, w, h] = d.rect;
                w <= 1.5 && y.abs() < 0.6 && (h - cp::HEADER_HEIGHT).abs() < 0.6
            })
            .map(|d| d.rect[0])
            .collect();
        xs.sort_by(f32::total_cmp);
        xs
    }
    fn fixed_col(id: &'static str) -> Column<Row> {
        Column::<Row>::new(id, lit!(id), |row, _: &CellContext| {
            Box::new(TextWidget::new(lit!(row.name.clone())))
        })
        .width(ColumnWidth::Fixed(100.0))
    }

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(3))
            .add_column(fixed_col("a"))
            .add_column(fixed_col("b"))
            .add_column(fixed_col("c"))
            .row_height(20.0)
            .show_internal_scrollbars(false),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    let dw = cp::GRID_LINE_THICKNESS.max(1.0);
    assert_eq!(
        header_separator_xs(&mut tree),
        vec![100.0 - dw, 200.0 - dw],
        "baseline: a separator at each column boundary"
    );

    // Resize `b` by +30 (grab the b|c divider) — the second separator must
    // move to 230, the first must stay.
    let y = cp::HEADER_HEIGHT * 0.5;
    let down_x = 200.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x + 30.0, y)));
    tree.layout(proposal);
    assert_eq!(
        header_separator_xs(&mut tree),
        vec![100.0 - dw, 230.0 - dw],
        "the separator must follow the resized column while the drag is live"
    );
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(down_x + 30.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.layout(proposal);
    assert_eq!(header_separator_xs(&mut tree), vec![100.0 - dw, 230.0 - dw]);

    // Widen `c` past the viewport so the strip can scroll, then scroll it:
    // every separator shifts left by the offset.
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_width("c", 300.0);
    }
    tree.layout(proposal);
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.scroll_x_signal().set(40.0);
    }
    tree.layout(proposal);
    assert_eq!(
        header_separator_xs(&mut tree),
        vec![60.0 - dw, 190.0 - dw],
        "the separators must follow a horizontal scroll"
    );
}

#[test]
fn stretch_last_column_fills_the_gap_follows_the_display_order_and_has_no_grip_of_its_own() {
    // Fixed 100 | 80 | 120 at 400 px leave a 100 px gap; with
    // `stretch_last_column` the last one in display order takes it. The
    // three widths are distinct so a reorder is visible in the widths alone.
    use crate::styles::recipe_table_style as cp;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    fn fixed_col(id: &'static str, w: f32) -> Column<Row> {
        Column::<Row>::new(id, lit!(id), |row, _: &CellContext| {
            Box::new(TextWidget::new(lit!(row.name.clone())))
        })
        .width(ColumnWidth::Fixed(w))
    }
    fn header_widths(tree: &WidgetTree, table: WidgetId) -> Vec<f32> {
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
        walk(tree, table, &mut cells);
        cells.sort_by(|x, y| tree.bounds(*x).x.total_cmp(&tree.bounds(*y).x));
        cells.iter().map(|c| tree.bounds(*c).width).collect()
    }
    fn overrides(tree: &WidgetTree, table: WidgetId) -> std::collections::HashMap<String, f32> {
        let any = tree.widget_as_any(table).unwrap();
        any.downcast_ref::<TableView<Row>>()
            .unwrap()
            .column_widths_signal()
            .get()
    }

    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = tree.add(
        TableView::new(rows(3))
            .add_column(fixed_col("a", 100.0))
            .add_column(fixed_col("b", 80.0))
            .add_column(fixed_col("c", 120.0))
            .row_height(20.0)
            .stretch_last_column(true)
            .show_internal_scrollbars(false),
    );
    let proposal = SizeProposal {
        width: Some(400.0),
        height: Some(200.0),
    };
    tree.layout(proposal);
    assert_eq!(
        header_widths(&tree, table),
        vec![100.0, 80.0, 220.0],
        "the last column takes the 100 px gap"
    );

    // Its trailing grip is inert: a drag there writes nothing and moves
    // nothing.
    let y = cp::HEADER_HEIGHT * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(400.0 - cp::RESIZE_HANDLE_WIDTH * 0.5, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(360.0, y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(360.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.layout(proposal);
    assert!(
        overrides(&tree, table).is_empty(),
        "the stretched column must not be resizable; got {:?}",
        overrides(&tree, table)
    );
    assert_eq!(header_widths(&tree, table), vec![100.0, 80.0, 220.0]);

    // Resizing a *preceding* column reflows it: widen `a` by 30.
    let down_x = 100.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
    tree.dispatch_event(WidgetEvent::pointer_down(
        Point::new(down_x, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.dispatch_event(WidgetEvent::pointer_move(Point::new(down_x + 30.0, y)));
    tree.dispatch_event(WidgetEvent::pointer_up(
        Point::new(down_x + 30.0, y),
        PointerButton::Primary,
        Modifiers::NONE,
    ));
    tree.layout(proposal);
    assert_eq!(header_widths(&tree, table), vec![130.0, 80.0, 190.0]);

    // Positional: reorder to a | c | b — now `b` stretches and `c` goes back
    // to its own 120 px.
    {
        let any = tree.widget_as_any(table).unwrap();
        let tv = any.downcast_ref::<TableView<Row>>().unwrap();
        tv.set_column_order(vec!["a".into(), "c".into(), "b".into()]);
    }
    tree.layout(proposal);
    assert_eq!(
        header_widths(&tree, table),
        vec![130.0, 120.0, 150.0],
        "after the reorder the new last column stretches"
    );
}

// ── Adopted column state (`bind_*`) ────────────────────────────────────────
//
// An application's own signals as the table's sort, widths, order and filters.
// The contract is "Column state an application owns" in the module docs: the
// table writes nothing into an adopted signal unprompted, reads past ids it
// does not declare, and keeps them when it writes.

mod adopted_state {
    use super::*;
    use crate::primitives::{FixedSize, VStack};
    use crate::styles::recipe_table_style as cp;
    use std::collections::HashMap;
    use teksilo_canvas::Point;
    use teksilo_core::accesskit::SortDirection as AtSort;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
    use teksilo_data::SortFilterListModel;

    type Sort = Option<(String, SortDirection)>;

    fn table_ref(tree: &WidgetTree, id: WidgetId) -> &TableView<Row> {
        tree.widget_as_any(id)
            .and_then(|any| any.downcast_ref::<TableView<Row>>())
            .expect("a TableView<Row>")
    }

    fn relayout(tree: &mut WidgetTree, w: f32, h: f32) {
        tree.layout(SizeProposal {
            width: Some(w),
            height: Some(h),
        });
    }

    /// The body rows top to bottom, each as its cells' text left to right.
    fn body_texts(tree: &WidgetTree, table: WidgetId) -> Vec<Vec<String>> {
        fn text(tree: &WidgetTree, id: WidgetId) -> String {
            let info = tree.accessibility_node(id);
            if info.role() == Role::Label {
                return info.name().unwrap_or_default().to_string();
            }
            tree.children(id)
                .into_iter()
                .map(|c| text(tree, c))
                .find(|s| !s.is_empty())
                .unwrap_or_default()
        }
        let mut rows: Vec<(f32, Vec<String>)> = Vec::new();
        let mut walker = vec![table];
        while let Some(id) = walker.pop() {
            if tree.accessibility_node(id).role() == Role::Row {
                let mut cells = flatten_through_bands(tree, tree.children(id));
                if cells.iter().any(|&c| {
                    matches!(
                        tree.accessibility_node(c).role(),
                        Role::Cell | Role::GridCell
                    )
                }) {
                    cells.sort_by(|&a, &b| tree.bounds(a).x.total_cmp(&tree.bounds(b).x));
                    let texts = cells.into_iter().map(|c| text(tree, c)).collect();
                    rows.push((tree.bounds(id).y, texts));
                    continue;
                }
            }
            walker.extend(tree.children(id));
        }
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        rows.into_iter().map(|(_, texts)| texts).collect()
    }

    /// The width each body column is laid out at, left to right.
    pub(super) fn body_widths(tree: &WidgetTree, table: WidgetId) -> Vec<f32> {
        let mut cells = body_row_cells(tree, table);
        cells.sort_by(|&a, &b| tree.bounds(a).x.total_cmp(&tree.bounds(b).x));
        cells.into_iter().map(|c| tree.bounds(c).width).collect()
    }

    /// The sort direction the header labelled `label` announces.
    fn header_sort(tree: &WidgetTree, table: WidgetId, label: &str) -> Option<AtSort> {
        let snapshot = tree.accessibility_tree_snapshot();
        header_row_cells(tree, table)
            .into_iter()
            .find_map(|cell| {
                let node_id = teksilo_core::accessibility::widget_id_to_node_id(cell);
                let (_, node) = snapshot.nodes.iter().find(|(id, _)| *id == node_id)?;
                (node.label() == Some(label)).then(|| node.sort_direction())
            })
            .unwrap_or_else(|| panic!("no column header labelled {label:?}"))
    }

    pub(super) fn click(tree: &mut WidgetTree, at: Point) {
        tree.pointer_down_button(at, PointerButton::Primary);
        tree.pointer_up_button(at, PointerButton::Primary);
    }

    /// A pointer drag in even steps, like a real pointer: a header arms its
    /// reorder on the first move past the threshold, so that move has to land
    /// while the pointer is still over the pressed cell.
    pub(super) fn drag(tree: &mut WidgetTree, from: Point, to: Point) {
        tree.dispatch_event(WidgetEvent::pointer_down(
            from,
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        for i in 1..=20 {
            let t = i as f32 / 20.0;
            tree.dispatch_event(WidgetEvent::pointer_move(Point::new(
                from.x + (to.x - from.x) * t,
                from.y + (to.y - from.y) * t,
            )));
        }
        tree.dispatch_event(WidgetEvent::pointer_up(
            to,
            PointerButton::Primary,
            Modifiers::NONE,
        ));
    }

    #[test]
    fn the_getters_return_the_adopted_signals() {
        let sort: Signal<Sort> = Signal::new(None);
        let widths = Signal::new(HashMap::<String, f32>::new());
        let order = Signal::new(Vec::<String>::new());
        let filters = Signal::new(HashMap::<String, String>::new());
        let table = TableView::new(rows(3))
            .add_column(id_col())
            .bind_sort(sort.clone())
            .bind_column_widths(widths.clone())
            .bind_column_order(order.clone())
            .bind_filters(filters.clone());
        assert!(Signal::same(table.sort_signal(), &sort));
        assert!(Signal::same(table.column_widths_signal(), &widths));
        assert!(Signal::same(table.column_order_signal(), &order));
        assert!(Signal::same(table.filters_signal(), &filters));
    }

    #[test]
    fn writing_an_adopted_width_or_order_from_outside_resizes_and_reorders_the_columns() {
        let widths = Signal::new(HashMap::<String, f32>::new());
        let order = Signal::new(Vec::<String>::new());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(3))
                .add_column(id_col())
                .add_column(name_col())
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_column_widths(widths.clone())
                .bind_column_order(order.clone()),
        );
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(body_widths(&tree, table), vec![60.0, 340.0]);

        widths.set(HashMap::from([("id".to_string(), 120.0)]));
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(
            body_widths(&tree, table),
            vec![120.0, 280.0],
            "a width written straight to the adopted map resizes the column"
        );

        order.set(vec!["name".to_string(), "id".to_string()]);
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(
            body_texts(&tree, table)[0],
            vec!["row 0".to_string(), "0".to_string()],
            "an order written straight to the adopted list reorders the columns"
        );
    }

    #[test]
    fn writing_an_adopted_sort_or_filter_from_outside_resorts_and_refilters_the_rows() {
        let sort: Signal<Sort> = Signal::new(None);
        let filters = Signal::new(HashMap::<String, String>::new());
        let proxy = SortFilterListModel::new(rows(12))
            .with_comparator("id", |a: &Row, b: &Row| a.id.cmp(&b.id))
            .with_predicate("name", |needle| {
                let needle = needle.to_string();
                Box::new(move |r: &Row| r.name.ends_with(&needle))
            });
        // The application's one signal drives both the projection and the
        // header — the reason to adopt it rather than mirror it.
        proxy.sort_signal(sort.clone());
        proxy.filters_signal(filters.clone());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::from_source(proxy)
                .add_column(id_col().sortable(true))
                .add_column(name_col().filterable(true))
                .row_height(20.0)
                .bind_sort(sort.clone())
                .bind_filters(filters.clone()),
        );
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(header_sort(&tree, table, "ID"), None);
        assert_eq!(body_texts(&tree, table)[0][0], "0");

        sort.set(Some(("id".to_string(), SortDirection::Descending)));
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(
            header_sort(&tree, table, "ID"),
            Some(AtSort::Descending),
            "the header follows a sort written from outside"
        );
        assert_eq!(body_texts(&tree, table)[0][0], "11", "and the rows re-sort");

        filters.set(HashMap::from([("name".to_string(), "1".to_string())]));
        relayout(&mut tree, 400.0, 400.0);
        let ids: Vec<String> = body_texts(&tree, table)
            .into_iter()
            .map(|r| r[0].clone())
            .collect();
        assert_eq!(
            ids,
            vec!["11", "1"],
            "a filter written from outside refilters"
        );
    }

    #[test]
    fn two_tables_bound_to_the_same_signals_follow_each_others_edits() {
        let sort: Signal<Sort> = Signal::new(None);
        let widths = Signal::new(HashMap::<String, f32>::new());
        let order = Signal::new(Vec::<String>::new());
        let filters = Signal::new(HashMap::<String, String>::new());
        let make = || {
            TableView::new(rows(3))
                .add_column(id_col().sortable(true))
                .add_column(name_col().sortable(true))
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_sort(sort.clone())
                .bind_column_widths(widths.clone())
                .bind_column_order(order.clone())
                .bind_filters(filters.clone())
        };
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let a = tree.add(make());
        let a_box = tree.add(FixedSize::new().width(400.0).height(200.0).child(a));
        let b = tree.add(make());
        let b_box = tree.add(FixedSize::new().width(400.0).height(200.0).child(b));
        let _root = tree.add(VStack::new().child(a_box).child(b_box));
        relayout(&mut tree, 400.0, 400.0);
        let header_y = tree.bounds(a).y + cp::HEADER_HEIGHT * 0.5;

        // A resize drag on `a`'s `id` grip (its trailing edge at x 60).
        let grip = 60.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(grip, header_y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(grip + 30.0, header_y)));
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(grip + 30.0, header_y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(widths.get().get("id"), Some(&90.0));
        assert_eq!(
            body_widths(&tree, b),
            vec![90.0, 310.0],
            "b follows a's resize"
        );

        // A click on `a`'s `Name` header sorts both.
        click(&mut tree, Point::new(200.0, header_y));
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(
            sort.get(),
            Some(("name".to_string(), SortDirection::Ascending))
        );
        assert_eq!(header_sort(&tree, b, "Name"), Some(AtSort::Ascending));

        // Dragging `a`'s `Name` header to the front reorders both.
        drag(
            &mut tree,
            Point::new(200.0, header_y),
            Point::new(5.0, header_y),
        );
        relayout(&mut tree, 400.0, 400.0);
        assert_eq!(order.get(), vec!["name".to_string(), "id".to_string()]);
        assert_eq!(
            body_texts(&tree, b)[0],
            vec!["row 0".to_string(), "0".to_string()]
        );

        // Neither table wrote anything of its own while following the other:
        // every value is the one an edit put there.
        assert_eq!(widths.get().len(), 1, "only the resized column has a width");
        assert!(filters.get().is_empty());
    }

    #[test]
    fn ids_the_table_does_not_declare_are_ignored_when_read_and_kept_when_written() {
        let sort: Signal<Sort> = Signal::new(Some(("ghost".to_string(), SortDirection::Ascending)));
        let widths = Signal::new(HashMap::from([("ghost".to_string(), 500.0)]));
        let order = Signal::new(vec![
            "ghost".to_string(),
            "name".to_string(),
            "id".to_string(),
        ]);
        let filters = Signal::new(HashMap::from([("ghost".to_string(), "x".to_string())]));
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(3))
                .add_column(id_col().sortable(true))
                .add_column(name_col().filterable(true))
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_sort(sort.clone())
                .bind_column_widths(widths.clone())
                .bind_column_order(order.clone())
                .bind_filters(filters.clone()),
        );
        relayout(&mut tree, 400.0, 200.0);
        // `name` (Flex) leads, `id` keeps its declared 60: no width of its own.
        assert_eq!(body_widths(&tree, table), vec![340.0, 60.0]);
        assert_eq!(header_sort(&tree, table, "ID"), None);
        assert_eq!(header_sort(&tree, table, "Name"), None);

        // Drag `id` (x 340..400) to the front: the table's own two columns
        // trade places and the entry it does not have stays where it was.
        let header_y = cp::HEADER_HEIGHT * 0.5;
        drag(
            &mut tree,
            Point::new(370.0, header_y),
            Point::new(5.0, header_y),
        );
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(
            order.get(),
            vec!["ghost".to_string(), "id".to_string(), "name".to_string()]
        );
        assert_eq!(
            body_texts(&tree, table)[0],
            vec!["0".to_string(), "row 0".to_string()]
        );
        assert_eq!(widths.get().get("ghost"), Some(&500.0));
        assert_eq!(filters.get().get("ghost").map(String::as_str), Some("x"));

        // A click on a real column replaces a sort on a missing one.
        click(&mut tree, Point::new(30.0, header_y));
        assert_eq!(
            sort.get(),
            Some(("id".to_string(), SortDirection::Ascending))
        );
    }

    #[test]
    fn adopting_a_signal_keeps_the_values_the_application_put_there() {
        let sort: Signal<Sort> = Signal::new(Some(("name".to_string(), SortDirection::Descending)));
        let widths = Signal::new(HashMap::from([("id".to_string(), 120.0)]));
        let order = Signal::new(vec!["name".to_string(), "id".to_string()]);
        let filters = Signal::new(HashMap::from([("name".to_string(), "row".to_string())]));
        let (sort_0, widths_0, order_0, filters_0) =
            (sort.get(), widths.get(), order.get(), filters.get());

        let model = rows(3);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(model.clone())
                .add_column(id_col().sortable(true))
                .add_column(name_col().sortable(true).filterable(true))
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_sort(sort.clone())
                .bind_column_widths(widths.clone())
                .bind_column_order(order.clone())
                .bind_filters(filters.clone()),
        );
        relayout(&mut tree, 400.0, 200.0);
        // A data change rebuilds the table: still nothing written.
        model.push(Row {
            id: 3,
            name: "row 3".into(),
        });
        relayout(&mut tree, 400.0, 200.0);

        assert_eq!(sort.get(), sort_0);
        assert_eq!(widths.get(), widths_0);
        assert_eq!(order.get(), order_0);
        assert_eq!(filters.get(), filters_0);
        // …and what the table shows is what the signals held.
        assert_eq!(body_widths(&tree, table), vec![280.0, 120.0]);
        assert_eq!(header_sort(&tree, table, "Name"), Some(AtSort::Descending));
        assert!(Signal::same(table_ref(&tree, table).sort_signal(), &sort));
    }

    /// `(label, width)` of each header cell, left to right.
    fn header_layout(tree: &WidgetTree, table: WidgetId) -> Vec<(String, f32)> {
        let mut cells = header_row_cells(tree, table);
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

    fn labels(layout: Vec<(String, f32)>) -> Vec<String> {
        layout.into_iter().map(|(label, _)| label).collect()
    }

    fn fixed_col(id: &'static str) -> Column<Row> {
        Column::<Row>::new(id, lit!(id), |row, _: &CellContext| {
            Box::new(TextWidget::new(lit!(row.name.clone())))
        })
        .width(ColumnWidth::Fixed(100.0))
    }

    #[test]
    fn a_reorder_in_one_view_does_not_move_the_columns_of_another() {
        // Two views over overlapping column sets share one order. Each drag
        // moves the dragged column and nothing else: a drag of `d`, which
        // `a`'s view does not have, must leave that view as it was.
        let order = Signal::new(Vec::<String>::new());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let mut view = |ids: [&'static str; 3]| {
            let mut table = TableView::new(rows(1))
                .row_height(20.0)
                .show_internal_scrollbars(false)
                .bind_column_order(order.clone());
            for id in ids {
                table = table.add_column(fixed_col(id));
            }
            let id = tree.add(table);
            (
                id,
                tree.add(FixedSize::new().width(400.0).height(100.0).child(id)),
            )
        };
        let (a, a_box) = view(["a", "b", "c"]);
        let (b, b_box) = view(["b", "c", "d"]);
        let _root = tree.add(VStack::new().child(a_box).child(b_box));
        relayout(&mut tree, 400.0, 200.0);
        let a_y = tree.bounds(a).y + cp::HEADER_HEIGHT * 0.5;
        let b_y = tree.bounds(b).y + cp::HEADER_HEIGHT * 0.5;

        // In the first view, `c` (x 200..300) to the front.
        drag(&mut tree, Point::new(250.0, a_y), Point::new(5.0, a_y));
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(labels(header_layout(&tree, a)), vec!["c", "a", "b"]);
        assert_eq!(labels(header_layout(&tree, b)), vec!["c", "b", "d"]);

        // In the second, `d` (x 200..300) to the front.
        drag(&mut tree, Point::new(250.0, b_y), Point::new(5.0, b_y));
        relayout(&mut tree, 400.0, 200.0);
        assert_eq!(labels(header_layout(&tree, b)), vec!["d", "c", "b"]);
        assert_eq!(
            labels(header_layout(&tree, a)),
            vec!["c", "a", "b"],
            "moving a column the first view lacks changes nothing in it; order {:?}",
            order.get()
        );
    }

    #[test]
    fn a_resize_writes_only_its_own_column_into_an_adopted_width_map() {
        // Two views of different widths share the width map. Resizing
        // `artist` in the narrow one keeps `name`, the flex column before the
        // grip, where it was there — and nowhere else: the wide view's
        // `name` still takes what is left.
        let flex = |id: &'static str| {
            Column::<Row>::new(id, lit!(id), |row, _: &CellContext| {
                Box::new(TextWidget::new(lit!(row.name.clone())))
            })
            .width(ColumnWidth::Flex(1.0))
        };
        let widths = Signal::new(HashMap::<String, f32>::new());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let mut view = |w: f32| {
            let id = tree.add(
                TableView::new(rows(1))
                    .add_column(flex("name"))
                    .add_column(flex("artist"))
                    .add_column(fixed_col("length").width(ColumnWidth::Fixed(60.0)))
                    .row_height(20.0)
                    .show_internal_scrollbars(false)
                    .bind_column_widths(widths.clone()),
            );
            (
                id,
                tree.add(FixedSize::new().width(w).height(100.0).child(id)),
            )
        };
        let (narrow, narrow_box) = view(400.0);
        let (wide, wide_box) = view(800.0);
        let _root = tree.add(VStack::new().child(narrow_box).child(wide_box));
        relayout(&mut tree, 800.0, 200.0);
        let widths_of = |tree: &WidgetTree, id| {
            header_layout(tree, id)
                .into_iter()
                .map(|(_, w)| w)
                .collect::<Vec<_>>()
        };
        assert_eq!(widths_of(&tree, narrow), vec![170.0, 170.0, 60.0]);

        // Widen `artist` (x 170..340) by 40 from its trailing grip.
        let y = tree.bounds(narrow).y + cp::HEADER_HEIGHT * 0.5;
        let grip = 340.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(grip, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(grip + 40.0, y)));
        relayout(&mut tree, 800.0, 200.0);
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(grip + 40.0, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        relayout(&mut tree, 800.0, 200.0);

        assert_eq!(
            widths.get(),
            HashMap::from([("artist".to_string(), 210.0)]),
            "a shared map holds the column the user resized, and only it"
        );
        assert_eq!(
            widths_of(&tree, narrow),
            vec![170.0, 210.0, 60.0],
            "the view resized in keeps the column before the grip where it was"
        );
        assert_eq!(
            widths_of(&tree, wide),
            vec![530.0, 210.0, 60.0],
            "the other view's flex column takes what is left"
        );

        // A reset from outside is the declared layout again, in both.
        widths.set(HashMap::new());
        relayout(&mut tree, 800.0, 200.0);
        assert_eq!(widths_of(&tree, narrow), vec![170.0, 170.0, 60.0]);
        assert_eq!(widths_of(&tree, wide), vec![370.0, 370.0, 60.0]);
    }

    #[test]
    fn a_reorder_moves_the_dragged_column_and_keeps_every_other_entry_in_place() {
        use crate::table_view::PinnedSide::{self, Leading, None as Unpinned};
        use crate::table_view::table_header::move_dropped_column;
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let shown = |v: &[(&str, PinnedSide)]| {
            v.iter()
                .map(|(id, side)| (id.to_string(), *side))
                .collect::<Vec<_>>()
        };
        // `c` dropped before `a`: it lands right before `a`, and the ids the
        // header lacks stay where they were.
        assert_eq!(
            move_dropped_column(
                &s(&["x", "a", "y", "b", "c"]),
                &shown(&[("c", Unpinned), ("a", Unpinned), ("b", Unpinned)]),
                "c",
            ),
            s(&["x", "c", "a", "y", "b"])
        );
        // A column that did not move is not carried past an id this header
        // lacks: `b` stays ahead of `x`, so a view showing `b` and `x` keeps
        // its order.
        assert_eq!(
            move_dropped_column(
                &s(&["b", "x", "c"]),
                &shown(&[("c", Unpinned), ("b", Unpinned)]),
                "c",
            ),
            s(&["c", "b", "x"])
        );
        // Columns the list never named are appended first, in their current
        // order; dropped last, `a` goes right after the column before it.
        assert_eq!(
            move_dropped_column(
                &s(&["x"]),
                &shown(&[("b", Unpinned), ("c", Unpinned), ("a", Unpinned)]),
                "a",
            ),
            s(&["x", "b", "c", "a"])
        );
        // The neighbour that counts is the one in the dragged column's pane:
        // `c`, pinned at the end of the leading pane, goes after `l`, not
        // before `a`, the next column on screen.
        assert_eq!(
            move_dropped_column(
                &s(&["a", "l", "c"]),
                &shown(&[("l", Leading), ("c", Leading), ("a", Unpinned)]),
                "c",
            ),
            s(&["a", "l", "c"])
        );
    }
}

// ── `TableHeader` on its own ───────────────────────────────────────────────
//
// The header both views compose, mounted with no view around it — the shape
// an application takes when it lays its own rows out under the columns. It
// resolves its widths against its own bounds, publishes them, rebuilds on its
// state and is its reorder drag's drop target, all of which a hosting view
// otherwise does for it.

mod standalone_header {
    use super::adopted_state::{body_widths, click, drag};
    use super::*;
    use crate::primitives::{FixedSize, VStack};
    use crate::styles::recipe_table_style as cp;
    use crate::table_view::{ColumnSpec, PinnedSide, TableHeader};
    use std::collections::HashMap;
    use teksilo_canvas::Point;
    use teksilo_core::accesskit::SortDirection as AtSort;
    use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};

    type Sort = Option<(String, SortDirection)>;

    fn fixed(id: &'static str, w: f32) -> ColumnSpec {
        ColumnSpec::new(id, lit!(id)).width(ColumnWidth::Fixed(w))
    }

    fn mount(header: TableHeader, width: f32) -> (WidgetTree, WidgetId) {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let id = tree.add(header);
        relayout(&mut tree, width);
        (tree, id)
    }

    fn relayout(tree: &mut WidgetTree, width: f32) {
        tree.layout(SizeProposal {
            width: Some(width),
            height: Some(cp::HEADER_HEIGHT),
        });
    }

    fn header_ref(tree: &WidgetTree, id: WidgetId) -> &TableHeader {
        tree.widget_as_any(id)
            .and_then(|any| any.downcast_ref::<TableHeader>())
            .expect("a TableHeader")
    }

    /// `(label, x, width)` of each header cell, left to right.
    fn cells(tree: &WidgetTree, header: WidgetId) -> Vec<(String, f32, f32)> {
        let mut ids = flatten_through_bands(tree, tree.children(header));
        ids.sort_by(|&a, &b| tree.bounds(a).x.total_cmp(&tree.bounds(b).x));
        ids.into_iter()
            .map(|c| {
                let info = tree.accessibility_node(c);
                let b = tree.bounds(c);
                (info.name().unwrap_or_default().to_string(), b.x, b.width)
            })
            .collect()
    }

    /// `(label, sort, column index)` of each `Role::ColumnHeader` node the
    /// header publishes, in column-index order.
    fn announced(tree: &WidgetTree, header: WidgetId) -> Vec<(String, Option<AtSort>, usize)> {
        let snapshot = tree.accessibility_tree_snapshot();
        let mut out: Vec<_> = flatten_through_bands(tree, tree.children(header))
            .into_iter()
            .filter_map(|cell| {
                let node_id = teksilo_core::accessibility::widget_id_to_node_id(cell);
                let (_, node) = snapshot.nodes.iter().find(|(id, _)| *id == node_id)?;
                (node.role() == Role::ColumnHeader).then(|| {
                    (
                        node.label().unwrap_or_default().to_string(),
                        node.sort_direction(),
                        node.column_index()
                            .expect("a column header has a column index"),
                    )
                })
            })
            .collect();
        out.sort_by_key(|(_, _, index)| *index);
        out
    }

    #[test]
    fn a_standalone_header_announces_a_row_of_column_headers_with_their_sort() {
        let sort: Signal<Sort> = Signal::new(None);
        let header = TableHeader::new(vec![
            fixed("title", 150.0).sortable(true),
            fixed("artist", 150.0).sortable(true),
            fixed("length", 100.0),
        ])
        .sort(sort.clone());
        let (mut tree, id) = mount(header, 400.0);

        assert_eq!(tree.accessibility_node(id).role(), Role::Row);
        assert_eq!(
            announced(&tree, id),
            vec![
                ("title".to_string(), None, 0),
                ("artist".to_string(), None, 1),
                ("length".to_string(), None, 2),
            ]
        );

        // A sort written from outside reaches the announced state.
        sort.set(Some(("artist".to_string(), SortDirection::Descending)));
        relayout(&mut tree, 400.0);
        assert_eq!(
            announced(&tree, id)[1],
            ("artist".to_string(), Some(AtSort::Descending), 1)
        );
        assert_eq!(announced(&tree, id)[0].1, None);
    }

    #[test]
    fn a_standalone_header_takes_the_header_height_in_a_stack() {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let header = tree.add(TableHeader::new(vec![fixed("a", 100.0), fixed("b", 100.0)]));
        let below = tree.add(
            FixedSize::new()
                .height(100.0)
                .child(TextWidget::new(lit!(""))),
        );
        let _root = tree.add(VStack::new().child(header).child(below));
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(300.0),
        });
        assert_eq!(tree.bounds(header).height, cp::HEADER_HEIGHT);
        assert_eq!(
            cells(&tree, header)
                .into_iter()
                .map(|(_, _, w)| w)
                .collect::<Vec<_>>(),
            vec![100.0, 100.0]
        );
    }

    /// A standalone header given a free height takes the one the active
    /// `TableStyle` declares, not the IntUI constant.
    #[test]
    fn a_standalone_header_takes_its_styles_header_height_in_a_stack() {
        use crate::styles::recipe_table_style::{RecipeTableStyle, TableRecipe};
        let mut theme = teksilo_core::presets::intui::light();
        theme.style_slots.table = Some(std::rc::Rc::new(RecipeTableStyle::new(TableRecipe {
            header_height: 41.0,
            ..TableRecipe::default()
        })));
        let mut tree = WidgetTree::new().with_theme(theme);
        let header = tree.add(TableHeader::new(vec![fixed("a", 100.0), fixed("b", 100.0)]));
        let _root = tree.add(VStack::new().child(header));
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: Some(300.0),
        });
        assert_eq!(tree.bounds(header).height, 41.0);
    }

    #[test]
    fn a_click_on_a_sortable_header_cycles_the_headers_own_sort() {
        // No `.sort(..)`: the header owns the signal, and the getter hands it
        // out.
        let header = TableHeader::new(vec![
            fixed("title", 200.0).sortable(true),
            fixed("length", 200.0),
        ]);
        let sort = header.sort_signal().clone();
        let (mut tree, id) = mount(header, 400.0);
        assert!(Signal::same(header_ref(&tree, id).sort_signal(), &sort));

        let title = Point::new(100.0, cp::HEADER_HEIGHT * 0.5);
        let mut seen = Vec::new();
        for _ in 0..3 {
            click(&mut tree, title);
            relayout(&mut tree, 400.0);
            seen.push(sort.get());
        }
        assert_eq!(
            seen,
            vec![
                Some(("title".to_string(), SortDirection::Ascending)),
                Some(("title".to_string(), SortDirection::Descending)),
                None,
            ]
        );
        // A column that is not sortable does not sort.
        click(&mut tree, Point::new(300.0, cp::HEADER_HEIGHT * 0.5));
        assert_eq!(sort.get(), None);
    }

    #[test]
    fn a_resize_drag_writes_the_adopted_widths_and_republishes_the_layout() {
        let widths = Signal::new(HashMap::<String, f32>::new());
        let header = TableHeader::new(vec![
            fixed("title", 150.0),
            ColumnSpec::new("artist", lit!("artist")),
            fixed("length", 100.0),
        ])
        .widths(widths.clone());
        let resolved = header.resolved_widths_signal().clone();
        let (mut tree, id) = mount(header, 400.0);
        let layout = |v: &[(&str, f32)]| {
            v.iter()
                .map(|(id, w)| (id.to_string(), *w))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            resolved.get(),
            layout(&[("title", 150.0), ("artist", 150.0), ("length", 100.0)]),
            "the `Flex` column takes what the fixed ones leave"
        );

        let y = cp::HEADER_HEIGHT * 0.5;
        let grip = 150.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(grip, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(grip + 30.0, y)));
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(grip + 30.0, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        relayout(&mut tree, 400.0);

        assert_eq!(
            widths.get(),
            HashMap::from([("title".to_string(), 180.0)]),
            "the map holds the override, not the layout"
        );
        assert_eq!(
            resolved.get(),
            layout(&[("title", 180.0), ("artist", 120.0), ("length", 100.0)])
        );
        assert_eq!(
            cells(&tree, id)
                .into_iter()
                .map(|(_, x, w)| (x, w))
                .collect::<Vec<_>>(),
            vec![(0.0, 180.0), (180.0, 120.0), (300.0, 100.0)]
        );
    }

    /// A row that lines a cell up in `place_children`, reading the header's
    /// published widths when it is placed.
    #[derive(Debug)]
    struct PlacedRow {
        resolved: Signal<Vec<(String, f32)>>,
        first_width: std::rc::Rc<std::cell::Cell<f32>>,
    }

    impl teksilo_core::widget::Widget for PlacedRow {
        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &teksilo_core::widget::LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            proposal.resolve(0.0, 20.0).into()
        }

        fn place_children(
            &self,
            _bounds: teksilo_canvas::Rect,
            _proposal: SizeProposal,
            _children: &mut [teksilo_core::widget::WidgetPlacement],
            _ctx: &teksilo_core::widget::LayoutContext,
        ) {
            let w = self.resolved.get().first().map_or(0.0, |(_, w)| *w);
            self.first_width.set(w);
        }
    }

    #[test]
    fn rows_below_the_header_follow_its_widths_a_pass_late_unless_read_when_placed() {
        // What `resolved_widths_signal`'s docs promise, both halves: written
        // when the header is placed, it reaches a row's `place_children` in
        // the same pass, and a row measured from it on the next one.
        let widths = Signal::new(HashMap::<String, f32>::new());
        let header = TableHeader::new(vec![
            fixed("title", 150.0),
            ColumnSpec::new("artist", lit!("artist")),
            fixed("length", 100.0),
        ])
        .widths(widths.clone());
        let resolved = header.resolved_widths_signal().clone();
        let first = resolved.map(|v| v.first().map_or(0.0, |(_, w)| *w));
        let placed_width = std::rc::Rc::new(std::cell::Cell::new(0.0));
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let header = tree.add(header);
        let measured = tree.add(
            FixedSize::new()
                .width(first)
                .height(20.0)
                .child(TextWidget::new(lit!(""))),
        );
        let placed = tree.add(PlacedRow {
            resolved: resolved.clone(),
            first_width: placed_width.clone(),
        });
        let _root = tree.add(VStack::new().child(header).child(measured).child(placed));
        let layout = |tree: &mut WidgetTree| {
            tree.layout(SizeProposal {
                width: Some(400.0),
                height: Some(300.0),
            })
        };
        layout(&mut tree);
        layout(&mut tree);
        assert_eq!(tree.bounds(measured).width, 150.0);

        widths.set(HashMap::from([("title".to_string(), 180.0)]));
        layout(&mut tree);
        assert_eq!(placed_width.get(), 180.0, "read when placed: this pass");
        assert_eq!(
            tree.bounds(measured).width,
            150.0,
            "measured from the widths: still the last pass's"
        );
        layout(&mut tree);
        assert_eq!(tree.bounds(measured).width, 180.0, "…and this one's next");
    }

    #[test]
    fn dragging_a_header_cell_writes_the_adopted_order() {
        let order = Signal::new(Vec::<String>::new());
        let header = TableHeader::new(vec![
            fixed("title", 150.0),
            fixed("artist", 150.0),
            fixed("length", 100.0),
        ])
        .order(order.clone());
        let (mut tree, id) = mount(header, 400.0);

        let y = cp::HEADER_HEIGHT * 0.5;
        drag(&mut tree, Point::new(350.0, y), Point::new(5.0, y));
        relayout(&mut tree, 400.0);
        assert_eq!(order.get(), vec!["length", "title", "artist"]);
        assert_eq!(
            cells(&tree, id)
                .into_iter()
                .map(|(label, x, _)| (label, x))
                .collect::<Vec<_>>(),
            vec![
                ("length".to_string(), 0.0),
                ("title".to_string(), 100.0),
                ("artist".to_string(), 250.0),
            ]
        );
    }

    #[test]
    fn dragging_a_column_declared_pinned_into_the_scrolling_pane_unpins_it() {
        // `a` is declared leading-pinned. A drop between `b` and `c` must
        // unpin it, not merely rewrite the order behind a pinning that keeps
        // it in front; a drop back into the leading pane restores the
        // declaration, so the override goes.
        let pinning = Signal::new(HashMap::<String, PinnedSide>::new());
        let header = TableHeader::new(vec![
            fixed("a", 100.0).pinned(PinnedSide::Leading),
            fixed("b", 100.0),
            fixed("c", 100.0),
        ])
        .pinning(pinning.clone());
        let (mut tree, id) = mount(header, 400.0);
        let order = |tree: &WidgetTree| {
            cells(tree, id)
                .into_iter()
                .map(|(label, _, _)| label)
                .collect::<Vec<_>>()
        };

        let y = cp::HEADER_HEIGHT * 0.5;
        // Midpoints 50, 150, 250: x 190 is the slot before `c`.
        drag(&mut tree, Point::new(50.0, y), Point::new(190.0, y));
        relayout(&mut tree, 400.0);
        assert_eq!(order(&tree), vec!["b", "a", "c"]);
        assert_eq!(
            pinning.get(),
            HashMap::from([("a".to_string(), PinnedSide::None)])
        );

        // Clearing the map pins `a` again, as declared.
        pinning.set(HashMap::new());
        relayout(&mut tree, 400.0);
        assert_eq!(order(&tree), vec!["a", "b", "c"]);
        // `b` (x 100..200) into the leading pane, after `a`, is pinned there.
        drag(&mut tree, Point::new(150.0, y), Point::new(95.0, y));
        relayout(&mut tree, 400.0);
        assert_eq!(
            pinning.get(),
            HashMap::from([("b".to_string(), PinnedSide::Leading)])
        );
        // A drop of `a` inside the leading pane is the side it declares, so
        // it needs no entry.
        drag(&mut tree, Point::new(50.0, y), Point::new(5.0, y));
        relayout(&mut tree, 400.0);
        assert!(!pinning.get().contains_key("a"), "{:?}", pinning.get());
    }

    #[test]
    fn scroll_x_shifts_the_unpinned_cells_and_leaves_the_pinned_ones() {
        let scroll_x = Signal::new(0.0_f32);
        let header = TableHeader::new(vec![
            fixed("a", 200.0),
            fixed("b", 200.0),
            fixed("c", 200.0),
        ])
        .scroll_x(scroll_x.clone());
        let (mut tree, id) = mount(header, 400.0);
        scroll_x.set(100.0);
        relayout(&mut tree, 400.0);
        assert_eq!(
            cells(&tree, id)
                .into_iter()
                .map(|(_, x, _)| x)
                .collect::<Vec<_>>(),
            vec![-100.0, 100.0, 300.0]
        );

        // With `a` pinned leading it stays put and only `b` and `c` scroll.
        let scroll_x = Signal::new(0.0_f32);
        let header = TableHeader::new(vec![
            fixed("a", 200.0).pinned(PinnedSide::Leading),
            fixed("b", 200.0),
            fixed("c", 200.0),
        ])
        .scroll_x(scroll_x.clone());
        let (mut tree, id) = mount(header, 400.0);
        scroll_x.set(100.0);
        relayout(&mut tree, 400.0);
        assert_eq!(
            cells(&tree, id)
                .into_iter()
                .map(|(label, x, _)| (label, x))
                .collect::<Vec<_>>(),
            vec![
                ("a".to_string(), 0.0),
                ("b".to_string(), 100.0),
                ("c".to_string(), 300.0),
            ]
        );
        // The scrolled-off part of `b` is the pinned column's, so the band
        // clips it rather than painting `b` under `a`.
        assert!(
            tree.children(id).len() > 1,
            "pinning splits the strip into bands"
        );
    }

    #[test]
    fn a_header_over_a_table_bound_to_the_same_signals_drives_its_columns() {
        // The headerless table stands in for rows an application lays out
        // under the header itself; sharing the signals is the whole wiring.
        let widths = Signal::new(HashMap::<String, f32>::new());
        let sort: Signal<Sort> = Signal::new(None);
        let header = TableHeader::new(vec![
            fixed("id", 60.0).sortable(true),
            ColumnSpec::new("name", lit!("name")).sortable(true),
        ])
        .widths(widths.clone())
        .sort(sort.clone());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let header = tree.add(header);
        let table = tree.add(
            TableView::new(rows(3))
                .add_column(id_col().sortable(true))
                .add_column(name_col().sortable(true))
                .row_height(20.0)
                .show_header(false)
                .show_internal_scrollbars(false)
                .bind_column_widths(widths.clone())
                .bind_sort(sort.clone()),
        );
        let table_box = tree.add(FixedSize::new().width(400.0).height(200.0).child(table));
        let _root = tree.add(VStack::new().child(header).child(table_box));
        let layout = |tree: &mut WidgetTree| {
            tree.layout(SizeProposal {
                width: Some(400.0),
                height: Some(400.0),
            })
        };
        layout(&mut tree);

        let y = cp::HEADER_HEIGHT * 0.5;
        let grip = 60.0 - cp::RESIZE_HANDLE_WIDTH * 0.5;
        tree.dispatch_event(WidgetEvent::pointer_down(
            Point::new(grip, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(grip + 40.0, y)));
        tree.dispatch_event(WidgetEvent::pointer_up(
            Point::new(grip + 40.0, y),
            PointerButton::Primary,
            Modifiers::NONE,
        ));
        layout(&mut tree);
        assert_eq!(body_widths(&tree, table), vec![100.0, 300.0]);

        // The other way: the table's own setter shows on the header.
        {
            let any = tree.widget_as_any(table).unwrap();
            let tv = any.downcast_ref::<TableView<Row>>().unwrap();
            tv.set_sort(Some("name"), SortDirection::Ascending);
        }
        layout(&mut tree);
        assert_eq!(
            announced(&tree, header)[1],
            ("name".to_string(), Some(AtSort::Ascending), 1)
        );
    }
}

// -- Row and header heights come from the style -------------------------------

/// Every node under `root` whose type name ends in `name`, sorted top to
/// bottom.
fn nodes_typed_by_y(tree: &WidgetTree, root: WidgetId, name: &str) -> Vec<WidgetId> {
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

/// `(header height, first row's offset below the table's top, the first
/// three row heights, the pitch between the first two rows)`, as laid out.
fn table_band_geometry(tree: &WidgetTree, table: WidgetId) -> (f32, f32, Vec<f32>, f32) {
    let top = tree.bounds(table).y;
    let headers = nodes_typed_by_y(tree, table, "TableHeader");
    assert_eq!(headers.len(), 1, "one hosted header");
    let rows = nodes_typed_by_y(tree, table, "BodyRow");
    assert!(rows.len() >= 3, "at least three realized rows");
    let heights = rows[..3].iter().map(|r| tree.bounds(*r).height).collect();
    (
        tree.bounds(headers[0]).height,
        tree.bounds(rows[0]).y - top,
        heights,
        tree.bounds(rows[1]).y - tree.bounds(rows[0]).y,
    )
}

/// A theme whose table style declares heights no constant carries.
fn theme_with_table_heights(row: f32, header: f32) -> teksilo_core::styles::Theme {
    use crate::styles::recipe_table_style::{RecipeTableStyle, TableRecipe};
    let mut theme = teksilo_core::presets::intui::light();
    theme.style_slots.table = Some(std::rc::Rc::new(RecipeTableStyle::new(TableRecipe {
        row_height: row,
        header_height: header,
        ..TableRecipe::default()
    })));
    theme
}

/// A table with no row or header height of its own lays out the ones its
/// style declares: the header band, the first row's offset below it, every
/// row's height and the pitch the virtualization arithmetic steps by.
#[test]
fn a_table_lays_out_the_row_and_header_heights_its_style_declares() {
    let mut tree = WidgetTree::new().with_theme(theme_with_table_heights(37.0, 41.0));
    let table = tree.add(
        TableView::new(rows(20))
            .add_column(id_col())
            .add_column(name_col()),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_eq!(
        table_band_geometry(&tree, table),
        (41.0, 41.0, vec![37.0; 3], 37.0)
    );
}

/// The view's own `row_height(..)` and `header_height(..)` win over the
/// style.
#[test]
fn a_tables_own_row_and_header_heights_win_over_the_style() {
    let mut tree = WidgetTree::new().with_theme(theme_with_table_heights(37.0, 41.0));
    let table = tree.add(
        TableView::new(rows(20))
            .add_column(id_col())
            .add_column(name_col())
            .row_height(20.0)
            .header_height(30.0),
    );
    tree.layout(SizeProposal::exact(400.0, 300.0));
    assert_eq!(
        table_band_geometry(&tree, table),
        (30.0, 30.0, vec![20.0; 3], 20.0)
    );
}

/// Under IntUI the default table follows the recipe's density ladder: 28 / 32
/// / 44 for a row and 32 / 32 / 44 for the header. Compact is what the table
/// laid out before its style was consulted.
#[test]
fn an_int_ui_table_follows_the_density_ladder() {
    use teksilo_tokens::TargetDensity;
    for (density, row, header) in [
        (TargetDensity::Compact, 28.0, 32.0),
        (TargetDensity::Comfortable, 32.0, 32.0),
        (TargetDensity::Touch, 44.0, 44.0),
    ] {
        let theme = teksilo_core::presets::intui::light().with_density(density);
        let mut tree = WidgetTree::new().with_theme(theme);
        let table = tree.add(
            TableView::new(rows(20))
                .add_column(id_col())
                .add_column(name_col()),
        );
        tree.layout(SizeProposal::exact(400.0, 400.0));
        assert_eq!(
            table_band_geometry(&tree, table),
            (header, header, vec![row; 3], row),
            "{density:?}",
        );
    }
}

#[test]
fn export_os_handoff_reaches_the_row_export() {
    let view = TableView::new(rows(3));
    assert_eq!(
        view.export.os_handoff,
        teksilo_core::OsHandoff::AtWindowEdge
    );
    let view = view
        .export_external(|items: &[Row]| {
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
    use crate::data_views::{ActivateOn, DragTransferMode};
    use crate::table_view::column::EditTriggers;
    use std::cell::RefCell;
    use std::rc::Rc;
    use teksilo_canvas::Point;
    use teksilo_core::event::{Key, Modifiers};
    use teksilo_widgets_testkit::double_click_test::{
        click, click_held_over_a_frame, double_click_across_a_frame,
    };

    fn size() -> SizeProposal {
        SizeProposal::exact(400.0, 200.0)
    }

    struct Built {
        tree: WidgetTree,
        table: WidgetId,
        selection: SelectionModel,
        activated: Rc<RefCell<Vec<usize>>>,
        /// The click count each activation was told, in order.
        counts: Rc<RefCell<Vec<Option<u8>>>>,
        /// `(row, column id, is_selected, is_focused)` of every cell delegate
        /// call, in order.
        built: Rc<RefCell<Vec<(usize, String, bool, bool)>>>,
        edits: Rc<RefCell<Vec<(usize, String)>>>,
        model: ListModel<Row>,
    }

    fn counting_col(
        id: &'static str,
        built: &Rc<RefCell<Vec<(usize, String, bool, bool)>>>,
    ) -> Column<Row> {
        let built = built.clone();
        Column::<Row>::new(id, lit!(id), move |row: &Row, cx: &CellContext| {
            built.borrow_mut().push((
                row.id as usize,
                cx.col_id.clone(),
                cx.is_selected,
                cx.is_focused,
            ));
            Box::new(TextWidget::new(lit!(row.name.clone())))
                as Box<dyn teksilo_core::widget::Widget>
        })
        .width(ColumnWidth::Fixed(150.0))
    }

    struct Setup {
        mode: TableSelectionMode,
        sel_mode: SelectionMode,
        preselect: Option<usize>,
        exportable: bool,
        reorderable: bool,
        edit: EditTriggers,
    }

    impl Default for Setup {
        fn default() -> Self {
            Self {
                mode: TableSelectionMode::SingleRow,
                sel_mode: SelectionMode::Single,
                preselect: None,
                exportable: false,
                reorderable: false,
                edit: EditTriggers::NONE,
            }
        }
    }

    fn build(setup: Setup) -> Built {
        let built = Rc::new(RefCell::new(Vec::new()));
        let activated = Rc::new(RefCell::new(Vec::new()));
        let edits = Rc::new(RefCell::new(Vec::new()));
        let selection = SelectionModel::new(setup.sel_mode);
        if let Some(i) = setup.preselect {
            selection.select(i);
        }
        let log = activated.clone();
        let counts = Rc::new(RefCell::new(Vec::new()));
        let count_log = counts.clone();
        let edit_log = edits.clone();
        let model = rows(8);
        let mut tv = TableView::new(model.clone())
            .reorderable(setup.reorderable)
            .add_column(
                counting_col("a", &built)
                    .editable(setup.edit != EditTriggers::NONE)
                    .edit_triggers(setup.edit),
            )
            .add_column(counting_col("b", &built))
            .row_height(20.0)
            .selection_mode(setup.mode)
            .selection(selection.clone())
            .activate_on(ActivateOn::DoubleClick)
            .on_row_activate_with(move |row, how, _ctx| {
                log.borrow_mut().push(row);
                count_log.borrow_mut().push(how.click_count());
            })
            .on_cell_edit_request(move |row, col, _ctx| {
                edit_log.borrow_mut().push((row, col.to_string()))
            });
        if setup.exportable {
            tv = tv
                .exportable(DragTransferMode::Copy)
                .export_external(|items: &[Row]| {
                    vec![("text/plain".into(), format!("{}", items.len()).into_bytes())]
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
            edits,
            model,
        }
    }

    fn view(b: &Built) -> &TableView<Row> {
        b.tree
            .widget_as_any(b.table)
            .unwrap()
            .downcast_ref::<TableView<Row>>()
            .unwrap()
    }

    fn cell(b: &Built, row: usize, col: usize) -> WidgetId {
        view(b)
            .cell_map
            .borrow()
            .iter()
            .find(|(at, _)| *at == (row, col))
            .map(|(_, id)| *id)
            .unwrap_or_else(|| panic!("cell ({row}, {col}) not realized"))
    }

    /// The `Role::Row` node above a cell.
    fn row_of(b: &Built, cell: WidgetId) -> WidgetId {
        let mut at = b.tree.parent(cell).unwrap();
        while b.tree.accessibility_node(at).role() != Role::Row {
            at = b.tree.parent(at).unwrap();
        }
        at
    }

    fn cell_center(b: &Built, row: usize, col: usize) -> Point {
        b.tree.bounds(cell(b, row, col)).center()
    }

    fn all_cells(b: &Built) -> Vec<((usize, usize), WidgetId)> {
        let mut v = view(b).cell_map.borrow().clone();
        v.sort();
        v
    }

    fn rebuilt_rows(b: &Built) -> Vec<usize> {
        let mut rows: Vec<usize> = b.built.borrow().iter().map(|c| c.0).collect();
        rows.sort();
        rows.dedup();
        rows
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
                mode: TableSelectionMode::MultiRow,
                sel_mode: SelectionMode::Multi,
                ..Setup::default()
            },
            Setup {
                exportable: true,
                ..Setup::default()
            },
        ] {
            let label = format!(
                "{:?} {:?} {}",
                setup.mode, setup.preselect, setup.exportable
            );
            let mut b = build(setup);
            let at = cell_center(&b, 2, 1);
            double_click_across_a_frame(&mut b.tree, at, size());
            assert_eq!(*b.activated.borrow(), vec![2], "{label}");
            // The activation is told it was the second click of the run.
            assert_eq!(*b.counts.borrow(), vec![Some(2)], "{label}");
            b.tree.assert_no_leaked_pointer_state();
        }
    }

    #[test]
    fn a_double_click_edits_a_cell_of_a_row_the_first_click_selects() {
        let mut b = build(Setup {
            edit: EditTriggers::DOUBLE_CLICK,
            ..Setup::default()
        });
        let at = cell_center(&b, 3, 0);
        double_click_across_a_frame(&mut b.tree, at, size());
        assert_eq!(*b.edits.borrow(), vec![(3, "a".to_string())]);
        assert_eq!(view(&b).editing_cell_signal().get(), Some((3, 0)));
        b.tree.assert_no_leaked_pointer_state();
    }

    #[test]
    fn a_selection_move_keeps_every_node_and_rebuilds_only_the_two_rows() {
        let mut b = build(Setup {
            preselect: Some(1),
            ..Setup::default()
        });
        let chrome = b.tree.children(b.table);
        let cells = all_cells(&b);
        let row4 = row_of(&b, cell(&b, 4, 0));
        let at = cell_center(&b, 4, 1);
        click(&mut b.tree, at);
        b.tree.layout(size());
        assert!(b.selection.is_selected(4));
        assert_eq!(b.tree.children(b.table), chrome, "the root did not rebuild");
        assert_eq!(all_cells(&b), cells, "every cell keeps its node");
        assert_eq!(row_of(&b, cell(&b, 4, 0)), row4, "the row keeps its node");
        assert_eq!(rebuilt_rows(&b), vec![1, 4]);

        // A programmatic move: the row and cell nodes' AT state follows.
        b.built.borrow_mut().clear();
        b.selection.select(6);
        b.tree.layout(size());
        assert_eq!(all_cells(&b), cells);
        assert_eq!(rebuilt_rows(&b), vec![4, 6]);
        assert!(
            b.tree
                .accessibility_node(row_of(&b, cell(&b, 6, 0)))
                .is_selected()
        );
        assert!(!b.tree.accessibility_node(row4).is_selected());
        assert!(b.tree.accessibility_node(cell(&b, 6, 1)).is_selected());
        assert!(!b.tree.accessibility_node(cell(&b, 4, 1)).is_selected());
        b.tree.assert_no_leaked_pointer_state();
    }

    /// The selection band is painted by the root from the live selection:
    /// a programmatic selection that moves no cursor still repaints it.
    #[test]
    fn a_programmatic_selection_repaints_the_band() {
        let mut b = build(Setup {
            preselect: Some(1),
            ..Setup::default()
        });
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
        b.selection.select(5);
        b.tree.layout(size());
        assert_eq!(band_rows(&mut b), vec![5]);
    }

    /// The same with nothing else to repaint: the only cell of the row being
    /// selected is being edited, so no cell rebuilds and only the root's own
    /// binding can bring the band.
    #[test]
    fn the_band_repaints_when_no_cell_rebuilds() {
        let built = Rc::new(RefCell::new(Vec::new()));
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(8))
                .add_column(counting_col("a", &built).width(ColumnWidth::Fixed(300.0)))
                .row_height(20.0)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone()),
        );
        tree.layout(size());
        tree.layout(size());
        {
            let any = tree.widget_as_any(table).unwrap();
            let view = any.downcast_ref::<TableView<Row>>().unwrap();
            view.editing_cell_signal().set(Some((2, 0)));
        }
        tree.layout(size());
        let first_cell = {
            let any = tree.widget_as_any(table).unwrap();
            let view = any.downcast_ref::<TableView<Row>>().unwrap();
            view.cell_map
                .borrow()
                .iter()
                .find(|(at, _)| *at == (0, 0))
                .unwrap()
                .1
        };
        let top = tree.bounds(first_cell).y;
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
    /// rebuilds: the selected row's only cell is being edited, so only the
    /// root's own AccessibilityOnly binding can re-walk the tree.
    #[test]
    fn the_screen_reader_hears_a_selection_when_no_cell_rebuilds() {
        use teksilo_core::accessibility::widget_id_to_node_id;
        let built = Rc::new(RefCell::new(Vec::new()));
        let selection = SelectionModel::new(SelectionMode::Single);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            TableView::new(rows(8))
                .add_column(counting_col("a", &built).width(ColumnWidth::Fixed(300.0)))
                .row_height(20.0)
                .selection_mode(TableSelectionMode::SingleRow)
                .selection(selection.clone()),
        );
        tree.layout(size());
        tree.layout(size());
        {
            let any = tree.widget_as_any(table).unwrap();
            let view = any.downcast_ref::<TableView<Row>>().unwrap();
            view.editing_cell_signal().set(Some((2, 0)));
        }
        tree.layout(size());
        let cell = {
            let any = tree.widget_as_any(table).unwrap();
            let view = any.downcast_ref::<TableView<Row>>().unwrap();
            view.cell_map
                .borrow()
                .iter()
                .find(|(at, _)| *at == (2, 0))
                .unwrap()
                .1
        };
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
        let mut b = build(Setup::default());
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
        assert_eq!(active(&mut b), Some(widget_id_to_node_id(cell(&b, 2, 1))));
        b.tree.focus(b.table);
        b.tree.press_key(Key::ArrowDown, Modifiers::NONE);
        b.tree.layout(size());
        assert_eq!(active(&mut b), Some(widget_id_to_node_id(cell(&b, 3, 1))));
        b.tree.press_key(Key::Enter, Modifiers::NONE);
        b.tree.layout(size());
        assert_eq!(
            *b.activated.borrow(),
            vec![3],
            "Enter activates the cursor's row"
        );
    }

    #[test]
    fn the_cell_cursor_reaches_the_delegate_without_a_selection() {
        let mut b = build(Setup {
            mode: TableSelectionMode::None,
            ..Setup::default()
        });
        b.tree.focus(b.table);
        view(&b).set_focused_cell(2, 1);
        b.tree.layout(size());
        b.built.borrow_mut().clear();
        b.tree.press_key(Key::ArrowDown, Modifiers::NONE);
        b.tree.layout(size());
        let calls = b.built.borrow().clone();
        assert!(
            calls.contains(&(3, "b".to_string(), false, true)),
            "the cell the cursor moved to is told it is focused: {calls:?}"
        );
        assert!(
            calls.contains(&(2, "b".to_string(), false, false)),
            "{calls:?}"
        );
        assert_eq!(calls.len(), 2, "no other cell is rebuilt: {calls:?}");
    }

    #[test]
    fn a_press_held_over_a_frame_still_selects_and_leaks_nothing() {
        let mut b = build(Setup {
            reorderable: true,
            ..Setup::default()
        });
        let at = cell_center(&b, 3, 1);
        click_held_over_a_frame(&mut b.tree, at, size());
        assert!(b.selection.is_selected(3));
        assert!(b.activated.borrow().is_empty());
        b.tree.assert_no_leaked_pointer_state();

        // And a row drag whose press the selection rebuilt cells under, at a
        // frame during the hold, still completes.
        let at = cell_center(&b, 1, 1);
        b.tree
            .pointer_down_button(at, teksilo_core::event::PointerButton::Primary);
        b.tree.layout(size());
        assert!(b.selection.is_selected(1));
        let to = Point::new(at.x + 2.0, at.y + 75.0);
        b.tree
            .dispatch_event(teksilo_core::event::WidgetEvent::pointer_move(Point::new(
                at.x + 2.0,
                at.y + 10.0,
            )));
        b.tree
            .dispatch_event(teksilo_core::event::WidgetEvent::pointer_move(to));
        b.tree
            .dispatch_event(teksilo_core::event::WidgetEvent::pointer_up(
                to,
                teksilo_core::event::PointerButton::Primary,
                Modifiers::NONE,
            ));
        b.tree.layout(size());
        assert_ne!(
            b.model.with_item(1, |r| r.id),
            Some(1),
            "the dragged row moved"
        );
    }

    /// A selection change made while a cell is being edited leaves the
    /// editor alone: rebuilding it would throw away what the user typed.
    #[test]
    fn a_selection_change_does_not_rebuild_the_cell_being_edited() {
        let mut b = build(Setup::default());
        view(&b).editing_cell_signal().set(Some((2, 0)));
        b.tree.layout(size());
        let editing = cell(&b, 2, 0);
        let content = b.tree.children(b.tree.children(editing)[0]);
        b.built.borrow_mut().clear();
        b.selection.select(2);
        b.tree.layout(size());
        assert_eq!(
            b.tree.children(b.tree.children(editing)[0]),
            content,
            "the editing cell's delegate output is the same widget"
        );
        assert!(
            !b.built.borrow().iter().any(|c| c.0 == 2 && c.1 == "a"),
            "the editing cell's delegate did not run again: {:?}",
            b.built.borrow()
        );
    }
}

/// A table whose name column opens a `TextInput` on the shared text when typed
/// on, the cursor on its second row.
fn typed_table() -> (WidgetTree, WidgetId, Signal<String>, Signal<bool>) {
    let text = Signal::new("before".to_string());
    let enter = Signal::new(false);
    let (shared, submitted) = (text.clone(), enter.clone());
    let name = Column::<Row>::new("name", lit!("Name"), move |_, cx: &CellContext| {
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
    let table = tree.add(TableView::new(rows(5)).add_column(name).row_height(20.0));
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
    any.downcast_ref::<TableView<Row>>()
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

/// A cell with nothing to type into drops the key: it goes to no other widget,
/// and the table does not go on keeping the keys that follow.
#[test]
fn a_key_kept_for_a_cell_without_an_editor_goes_nowhere() {
    use teksilo_core::WidgetBuilder;
    let other = Signal::new("other".to_string());
    let heard = std::rc::Rc::new(std::cell::Cell::new(0));
    let (seen, asked) = (heard.clone(), std::rc::Rc::new(std::cell::Cell::new(0)));
    let requests = asked.clone();
    let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
    let table = TableView::new(rows(5))
        .add_column(name_col().editable(true))
        .row_height(20.0)
        .on_cell_edit_request(move |_, _, _| requests.set(requests.get() + 1));
    let field = crate::text_input::TextInput::new(other.clone());
    tree.add(
        crate::primitives::VStack::new()
            .child(field)
            .child(crate::primitives::Expand::new().child(table))
            .on_key(move |event, _| {
                if matches!(event, teksilo_core::event::WidgetEvent::KeyDown { .. }) {
                    seen.set(seen.get() + 1);
                }
                teksilo_core::event::EventResponse::Ignored
            }),
    );
    frame(&mut tree);
    // The field, then the table.
    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.press_key(Key::Tab, Modifiers::NONE);
    tree.press_key(Key::ArrowDown, Modifiers::NONE);
    let before = heard.get();
    tree.press_key(Key::Character('x'), Modifiers::NONE);
    frame(&mut tree);
    assert_eq!(asked.get(), 1);
    assert_eq!(heard.get(), before, "given to no one");
    assert_eq!(other.get(), "other");
    tree.press_key(Key::Character('y'), Modifiers::NONE);
    assert_eq!(heard.get(), before + 1, "not kept");
}

/// Where the keyboard goes when a cell's editor closes. The name column has a
/// filter, whose button in the header is the next thing that takes the focus.
mod focus_after_an_edit {
    use super::*;

    struct Built {
        tree: WidgetTree,
        table: WidgetId,
        model: ListModel<Row>,
        /// A field beside the table.
        field: WidgetId,
    }

    /// The editor of the name on the second row is open, and has the keyboard.
    fn editing() -> Built {
        use teksilo_core::WidgetBuilder;
        let name = Column::<Row>::new("name", lit!("Name"), |row, cx: &CellContext| {
            if cx.is_editing {
                Box::new(crate::text_input::TextInput::new(Signal::new(
                    row.name.clone(),
                )))
            } else {
                Box::new(TextWidget::new(lit!(row.name.clone())))
            }
        })
        .width(ColumnWidth::Flex(1.0))
        .filterable(true)
        .editable(true);
        let more = Column::<Row>::new("more", lit!("More"), |_, _: &CellContext| {
            Box::new(TextWidget::new(lit!("more")).focusable(true))
        })
        .width(ColumnWidth::Fixed(60.0));
        let model = rows(5);
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let table = tree.add(
            // A projection: its rows have an identity the editor follows.
            TableView::from_source(teksilo_data::SortFilterListModel::new(model.clone()))
                .add_column(name)
                .add_column(more)
                .row_height(20.0),
        );
        let field = tree.add(TextWidget::new(lit!("beside")).focusable(true));
        tree.add(
            crate::primitives::VStack::new()
                .child(field)
                .child(crate::primitives::Expand::new().child(table)),
        );
        frame(&mut tree);
        tree.focus(table);
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        tree.press_key(Key::ArrowDown, Modifiers::NONE);
        tree.press_key(Key::F2, Modifiers::NONE);
        frame(&mut tree);
        let b = Built {
            tree,
            table,
            model,
            field,
        };
        assert!(in_editor(&b), "the editor has the keyboard");
        b
    }

    fn view(b: &Built) -> &TableView<Row> {
        let any = b.tree.widget_as_any(b.table).unwrap();
        any.downcast_ref().unwrap()
    }

    fn cell(b: &Built, row: usize, col: usize) -> WidgetId {
        realized_cell(&b.tree, b.table, (row, col)).expect("a cell on screen")
    }

    fn in_editor(b: &Built) -> bool {
        let Some((row, col)) = edited_cell(&b.tree, b.table) else {
            return false;
        };
        let cell = cell(b, row, col);
        b.tree
            .focused()
            .is_some_and(|at| b.tree.is_descendant_of(at, cell))
    }

    /// Escape closes the editor and the keys are the table's again: F2 opens
    /// the same cell.
    #[test]
    fn escape_gives_the_keyboard_back_to_the_table() {
        let mut b = editing();
        b.tree.press_key(Key::Escape, Modifiers::NONE);
        frame(&mut b.tree);
        assert_eq!(edited_cell(&b.tree, b.table), None);
        assert_eq!(b.tree.focused(), Some(b.table));

        b.tree.press_key(Key::F2, Modifiers::NONE);
        frame(&mut b.tree);
        assert_eq!(edited_cell(&b.tree, b.table), Some((1, 0)));
        assert!(in_editor(&b), "and again");
        b.tree.press_key(Key::Escape, Modifiers::NONE);
        frame(&mut b.tree);
        assert_eq!(b.tree.focused(), Some(b.table));
    }

    /// An application that ends the edit itself, as on Enter.
    #[test]
    fn the_end_of_an_edit_gives_the_keyboard_back_to_the_table() {
        let mut b = editing();
        view(&b).end_edit();
        frame(&mut b.tree);
        assert_eq!(b.tree.focused(), Some(b.table));
    }

    /// The row being edited goes away, alone or with all the others.
    #[test]
    fn the_keyboard_goes_to_the_table_when_the_edited_row_goes() {
        let mut b = editing();
        b.model.remove(1);
        frame(&mut b.tree);
        assert_eq!(edited_cell(&b.tree, b.table), None);
        assert_eq!(b.tree.focused(), Some(b.table));

        let mut b = editing();
        b.model.clear();
        frame(&mut b.tree);
        assert_eq!(b.tree.focused(), Some(b.table));
    }

    /// The editor goes on, in a table built again around it.
    #[test]
    fn an_editor_keeps_the_keyboard_while_the_table_changes() {
        let mut b = editing();
        b.model.remove(0);
        frame(&mut b.tree);
        assert_eq!(edited_cell(&b.tree, b.table), Some((0, 0)));
        assert!(in_editor(&b));
    }

    /// The user is elsewhere when the edit ends: the table takes nothing.
    #[test]
    fn an_edit_that_ends_takes_the_keyboard_from_no_one() {
        let mut b = editing();
        b.tree.focus(b.field);
        view(&b).end_edit();
        frame(&mut b.tree);
        assert_eq!(b.tree.focused(), Some(b.field));

        // Before the table is built again.
        let mut b = editing();
        view(&b).end_edit();
        b.tree.focus(b.field);
        frame(&mut b.tree);
        assert_eq!(b.tree.focused(), Some(b.field));

        // In a cell of the table that is not edited.
        let mut b = editing();
        let other = cell(&b, 2, 1);
        let button = b.tree.focusables_in_tab_order(other)[0];
        b.tree.focus(button);
        view(&b).end_edit();
        frame(&mut b.tree);
        assert!(b.tree.focused().is_some());
        assert_ne!(b.tree.focused(), Some(b.table));
    }

    /// The table had the keyboard back once. It does not take it again when
    /// it is built again and nothing has the focus.
    #[test]
    fn an_edit_gives_the_keyboard_back_only_once() {
        let mut b = editing();
        b.tree.press_key(Key::Escape, Modifiers::NONE);
        frame(&mut b.tree);
        b.tree.clear_focus();
        b.model.remove(0);
        frame(&mut b.tree);
        assert_eq!(b.tree.focused(), None);
    }

    /// The rows scroll until the editor is not built any more. The buttons of
    /// the rows that come do not get the keyboard.
    #[test]
    fn an_editor_scrolled_away_leaves_the_keyboard_to_the_table() {
        let mut b = editing();
        for i in 5..100 {
            b.model.push(Row {
                id: i,
                name: format!("row {i}"),
            });
        }
        frame(&mut b.tree);
        assert!(in_editor(&b));
        view(&b).scroll_to_row(90);
        frame(&mut b.tree);
        assert!(realized_cell(&b.tree, b.table, (1, 0)).is_none());
        assert_eq!(b.tree.focused(), Some(b.table));
    }
}
