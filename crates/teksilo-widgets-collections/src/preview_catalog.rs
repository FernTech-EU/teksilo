// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The catalog entries of the types of the `teksilo-widgets-collections`
//! crate (design: `WidgetCatalog` is foreign, so each impl must sit with its
//! type).
//!
//! Not an API: the whole module is `#[doc(hidden)]` (used by teksilo-widgets).

use crate::combo_box::ComboBox;
use crate::font_picker::FontPicker;
use crate::grid_view::{GridSizing, GridView};
use crate::list_view::ListView;
use crate::primitives::{Center, FixedSize, Padding, RectWidget, TextWidget};
use crate::standard_item::{StandardListItem, StandardTreeItem};
use crate::tree_view::TreeView;
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_i18n::lit;
use teksilo_preview::{
    KnobOverrides, KnobSpec, KnobValues, PreviewVariant, WidgetCatalog, register_widget_catalog_at,
};
use teksilo_tokens::{SurfaceRole, TextRole, TextStyleRole};
use teksilo_widgets_base::preview_catalog::{icons, scenario_for};

// ---------------------------------------------------------------------------
// ComboBox
// ---------------------------------------------------------------------------

impl WidgetCatalog for ComboBox<String> {
    fn id() -> &'static str {
        "combo_box"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "ComboBox"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .opt_text("selected", "Selected", Some("Apple"))
            .text("placeholder", "Placeholder", "Select a fruit…")
            .opt_text("label", "A11y label", Some("Fruit"))
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("with-selection"),
            PreviewVariant::knobs("empty", KnobOverrides::new().opt_text("selected", None)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let items = vec![
            "Apple".to_string(),
            "Banana".to_string(),
            "Cherry".to_string(),
            "Date".to_string(),
            "Elderberry".to_string(),
        ];
        // ComboBox<String> takes `Signal<Option<String>>` — the knob's
        // `opt_text` accessor returns exactly that, so we use it
        // directly. User clicks on items mutate the knob signal,
        // which the inspector's editor sees and re-renders.
        let placeholder = knobs.text("placeholder").get();
        let enabled = knobs.bool_("enabled").get();
        let mut cb = ComboBox::new(items, knobs.opt_text("selected"))
            .placeholder(lit!(placeholder))
            .enabled(enabled);
        if let Some(label) = knobs.opt_text("label").get() {
            cb = cb.label(lit!(label));
        }
        Box::new(cb)
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::combo_box())
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/combo_box.rs",
    ComboBox<String>
);

// ---------------------------------------------------------------------------
// FontPicker
// ---------------------------------------------------------------------------

impl WidgetCatalog for FontPicker {
    fn id() -> &'static str {
        "font_picker"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "FontPicker"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .opt_text("selected", "Selected", Some("Georgia"))
            .opt_text("label", "A11y label", Some("Font"))
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs("empty", KnobOverrides::new().opt_text("selected", None)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        // A fixed family list keeps the preview deterministic (and PNG
        // export stable) instead of enumerating the host's system fonts.
        // Names that resolve on the host render their own-font samples;
        // others fall back to the default face.
        let enabled = knobs.bool_("enabled").get();
        let mut fp = FontPicker::new(knobs.opt_text("selected"))
            .families([
                "Georgia",
                "Verdana",
                "Arial",
                "Courier New",
                "Times New Roman",
                "Trebuchet MS",
            ])
            .enabled(enabled);
        if let Some(label) = knobs.opt_text("label").get() {
            fp = fp.label(lit!(label));
        }
        Box::new(fp)
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::combo_box())
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/font_picker.rs",
    FontPicker
);

// =========================================================================
// Tier C — data-driven / structural
// =========================================================================

// ---------------------------------------------------------------------------
// ListView
// ---------------------------------------------------------------------------

impl WidgetCatalog for ListView<String> {
    fn id() -> &'static str {
        "list_view"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "ListView"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_short() -> Box<dyn Widget> {
            let model = teksilo_data::ListModel::from_vec(vec![
                "Apple".to_string(),
                "Banana".to_string(),
                "Cherry".to_string(),
                "Date".to_string(),
                "Elderberry".to_string(),
                "Fig".to_string(),
            ]);
            Box::new(
                FixedSize::new()
                    .width(280.0_f32)
                    .height(220.0_f32)
                    .child(ListView::new(model, |_idx, item, selected| {
                        Box::new(StandardListItem::new(lit!(item.clone())).selected(selected))
                    })),
            )
        }
        vec![PreviewVariant::scenario("short", build_short)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/list_view.rs",
    ListView<String>
);

// ---------------------------------------------------------------------------
// GridView
// ---------------------------------------------------------------------------

impl WidgetCatalog for GridView<String> {
    fn id() -> &'static str {
        "grid_view"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "GridView"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn items(n: usize) -> teksilo_data::ListModel<String> {
            teksilo_data::ListModel::from_vec((0..n).map(|i| format!("Tile {i}")).collect())
        }
        // RectWidget is a leaf, so layer the label over it in a ZStack.
        fn tile_z(caption: &str, selected: bool) -> Box<dyn Widget> {
            let bg = if selected {
                SurfaceRole::AccentSubtle
            } else {
                SurfaceRole::Raised
            };
            Box::new(
                crate::primitives::ZStack::new()
                    .child(RectWidget::new().background(bg))
                    .child(Center::new().child(
                        TextWidget::new(lit!(caption.to_string())).color(TextRole::Primary),
                    )),
            )
        }
        fn framed(grid: GridView<String>) -> Box<dyn Widget> {
            Box::new(
                FixedSize::new()
                    .width(360.0_f32)
                    .height(320.0_f32)
                    .child(grid),
            )
        }

        fn adaptive() -> Box<dyn Widget> {
            framed(
                GridView::new(items(40), |tc| tile_z(tc.item, tc.is_selected))
                    .sizing(GridSizing::Adaptive {
                        min_width: 90.0,
                        max_width: None,
                        height: 64.0,
                    })
                    .spacing(8.0),
            )
        }
        fn fixed_columns() -> Box<dyn Widget> {
            framed(
                GridView::new(items(40), |tc| tile_z(tc.item, tc.is_selected))
                    .column_count(4, 64.0)
                    .spacing(8.0),
            )
        }
        fn selectable() -> Box<dyn Widget> {
            use teksilo_data::{SelectionMode, SelectionModel};
            let sel = SelectionModel::new(SelectionMode::Multi);
            sel.select(2);
            framed(
                GridView::new(items(40), |tc| tile_z(tc.item, tc.is_selected))
                    .sizing(GridSizing::Adaptive {
                        min_width: 90.0,
                        max_width: None,
                        height: 64.0,
                    })
                    .spacing(8.0)
                    .selection(sel),
            )
        }
        fn waterfall() -> Box<dyn Widget> {
            // `.item_height` drives the exact per-item height, so the tile
            // widget itself can stay plain.
            framed(
                GridView::new(items(40), |tc| tile_z(tc.item, tc.is_selected))
                    .column_count(3, 64.0)
                    .waterfall(64.0)
                    .item_height(|i| 48.0 + (i % 5) as f32 * 18.0)
                    .spacing(8.0),
            )
        }

        vec![
            PreviewVariant::scenario("adaptive", adaptive),
            PreviewVariant::scenario("fixed_columns", fixed_columns),
            PreviewVariant::scenario("selection", selectable),
            PreviewVariant::scenario("waterfall", waterfall),
        ]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/grid_view.rs",
    GridView<String>
);

// ---------------------------------------------------------------------------
// TreeView
// ---------------------------------------------------------------------------

impl WidgetCatalog for TreeView<String> {
    fn id() -> &'static str {
        "tree_view"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "TreeView"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            let model = teksilo_data::TreeModel::<String>::new();
            let root = model.insert_root(0, "Project".to_string());
            let crates_node = model.insert_child(root, 0, "crates".to_string());
            model.insert_child(crates_node, 0, "teksilo-core".to_string());
            model.insert_child(crates_node, 1, "teksilo-widgets".to_string());
            model.insert_child(crates_node, 2, "teksilo-render".to_string());
            let docs = model.insert_child(root, 1, "docs".to_string());
            model.insert_child(docs, 0, "architecture.md".to_string());
            Box::new(FixedSize::new().width(280.0_f32).height(220.0_f32).child(
                TreeView::new_with_context(model, |item, entry, selected, ctx| {
                    Box::new(
                        StandardTreeItem::new(lit!(item.clone()))
                            .from_entry(entry)
                            .selected(selected)
                            .on_chevron_toggle_rc(ctx.toggle_callback()),
                    )
                }),
            ))
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/tree_view.rs",
    TreeView<String>
);

// ---------------------------------------------------------------------------
// StandardListItem
// ---------------------------------------------------------------------------

impl WidgetCatalog for StandardListItem {
    fn id() -> &'static str {
        "standard_list_item"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "StandardListItem"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_single_line() -> Box<dyn Widget> {
            Box::new(StandardListItem::new(lit!("Single-line item")))
        }
        fn build_with_all_primary_slots() -> Box<dyn Widget> {
            Box::new(
                StandardListItem::new(lit!("With every primary slot"))
                    .leading_slot(TextWidget::new(lit!("●")).color(TextRole::Accent))
                    .center_slot(TextWidget::new(lit!("•")).color(TextRole::Secondary))
                    .trailing_slot(TextWidget::new(lit!("12")).color(TextRole::Secondary)),
            )
        }
        fn build_two_line_with_subtitle_slots() -> Box<dyn Widget> {
            Box::new(
                StandardListItem::new(lit!("Title line"))
                    .subtitle(lit!("Subtitle line"))
                    .leading_slot(TextWidget::new(lit!("●")).color(TextRole::Accent))
                    .subtitle_leading_slot(TextWidget::new(lit!("•")).color(TextRole::Secondary))
                    .subtitle_trailing_slot(
                        TextWidget::new(lit!("just now")).color(TextRole::Secondary),
                    )
                    .trailing_slot(TextWidget::new(lit!("∗")).color(TextRole::Accent)),
            )
        }
        fn build_with_checkbox() -> Box<dyn Widget> {
            let checked = Signal::new(true);
            Box::new(StandardListItem::new(lit!("With two-state checkbox")).checkbox(checked))
        }
        fn build_with_tristate_checkbox() -> Box<dyn Widget> {
            use teksilo_data::CheckState;
            let s = Signal::new(CheckState::Indeterminate);
            Box::new(StandardListItem::new(lit!("With tristate checkbox")).tristate_checkbox(s))
        }
        fn build_selected() -> Box<dyn Widget> {
            Box::new(StandardListItem::new(lit!("Selected")).selected(true))
        }
        fn build_disabled() -> Box<dyn Widget> {
            Box::new(StandardListItem::new(lit!("Disabled")).enabled(false))
        }
        vec![
            PreviewVariant::scenario("single_line", build_single_line),
            PreviewVariant::scenario("all_primary_slots", build_with_all_primary_slots),
            PreviewVariant::scenario("two_line", build_two_line_with_subtitle_slots),
            PreviewVariant::scenario("checkbox", build_with_checkbox),
            PreviewVariant::scenario("tristate_checkbox", build_with_tristate_checkbox),
            PreviewVariant::scenario("selected", build_selected),
            PreviewVariant::scenario("disabled", build_disabled),
        ]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/standard_item.rs",
    StandardListItem
);

// ---------------------------------------------------------------------------
// StandardTreeItem
// ---------------------------------------------------------------------------

impl WidgetCatalog for StandardTreeItem {
    fn id() -> &'static str {
        "standard_tree_item"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "StandardTreeItem"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_collapsed_branch() -> Box<dyn Widget> {
            Box::new(
                StandardTreeItem::new(lit!("Folder (collapsed)"))
                    .depth(0)
                    .has_children(true)
                    .is_expanded(false),
            )
        }
        fn build_expanded_branch() -> Box<dyn Widget> {
            Box::new(
                StandardTreeItem::new(lit!("Folder (expanded)"))
                    .depth(0)
                    .has_children(true)
                    .is_expanded(true),
            )
        }
        fn build_leaf_indented() -> Box<dyn Widget> {
            Box::new(
                StandardTreeItem::new(lit!("Deep leaf"))
                    .depth(2)
                    .has_children(false),
            )
        }
        fn build_with_tristate_checkbox() -> Box<dyn Widget> {
            use teksilo_data::CheckState;
            let s = Signal::new(CheckState::Indeterminate);
            Box::new(
                StandardTreeItem::new(lit!("Folder with tristate"))
                    .depth(1)
                    .has_children(true)
                    .is_expanded(true)
                    .tristate_checkbox(s),
            )
        }
        fn build_two_line() -> Box<dyn Widget> {
            Box::new(
                StandardTreeItem::new(lit!("Folder"))
                    .subtitle(lit!("3 items · last week"))
                    .depth(0)
                    .has_children(true)
                    .is_expanded(false)
                    .subtitle_trailing_slot(TextWidget::new(lit!("3")).color(TextRole::Secondary)),
            )
        }
        vec![
            PreviewVariant::scenario("collapsed_branch", build_collapsed_branch),
            PreviewVariant::scenario("expanded_branch", build_expanded_branch),
            PreviewVariant::scenario("leaf_indented", build_leaf_indented),
            PreviewVariant::scenario("tristate_checkbox", build_with_tristate_checkbox),
            PreviewVariant::scenario("two_line", build_two_line),
        ]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/standard_item.rs",
    StandardTreeItem
);

// ---------------------------------------------------------------------------
// Repeater
// ---------------------------------------------------------------------------

impl WidgetCatalog for crate::repeater::Repeater<String> {
    fn id() -> &'static str {
        "repeater"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "Repeater"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            let model = teksilo_data::ListModel::from_vec(vec![
                "Alpha".to_string(),
                "Beta".to_string(),
                "Gamma".to_string(),
                "Delta".to_string(),
            ]);
            Box::new(
                crate::repeater::Repeater::new(model, |item| {
                    Box::new(
                        Padding::symmetric(4.0, 8.0).child(
                            TextWidget::new(lit!(item.clone()))
                                .style(TextStyleRole::Body)
                                .color(TextRole::Primary),
                        ),
                    )
                })
                .spacing(4.0),
            )
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-collections/src/repeater.rs",
    crate::repeater::Repeater<String>
);

/// Keeps this group's catalog entries in a binary: called through
/// `teksilo_widgets::link_preview_catalog` (see
/// `teksilo_widgets_base::preview_catalog::__preview_anchor`).
// Used by teksilo-widgets.
#[doc(hidden)]
#[inline(never)]
pub fn __preview_anchor() {
    std::hint::black_box(());
}
