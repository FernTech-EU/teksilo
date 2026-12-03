// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! `WidgetCatalog` impls for `teksilo-widgets`.
//!
//! Gated behind the `preview` Cargo feature so production builds and
//! headless tests don't pull in the catalog data or the `inventory`
//! submission machinery.
//!
//! Per-widget impls are grouped by file section. Each one declares an
//! `id`, a `group`, a `display_name`, a `KnobSpec` of tweakable
//! properties, a `Vec<PreviewVariant>` of canonical scenarios, and a
//! `build` closure that constructs a fresh widget instance from the
//! `KnobValues` runtime view. The `register_widget_catalog!` macro
//! wires each impl into the global `inventory` so the previewer's
//! navigator surfaces it.
//!
//! Coverage in v1:
//! - Tier A (flat knob surface): Button, Checkbox, RadioButton, Toggle,
//!   Slider, ProgressBar, Badge, Link, ComboBox, SegmentedControl,
//!   IconWidget, Divider, LiveImage (on a source holding one commit of a
//!   fixed test card).
//! - Tier B (composites with fixture variants): Card, Panel, GroupBox,
//!   GroupHeader, IconButton, Snackbar, Breadcrumb, Toolbar,
//!   StatusBar, Accordion, RadioGroup, SplitButton.
//! - Tier C (data-driven / structural): ListView, TreeView, MenuList,
//!   ScrollArea, Splitter, TabWidget, ToolBox, Repeater.
//! - Skipped (modal / event-heavy / overlay-driven): Dialog,
//!   MessageBox, Popover, Wizard, MenuBar, MenuContext, TitleBar,
//!   ShortcutSettings, ImageWidget. These need additional context
//!   (intent registry, modal manager, raster resources) the catalog
//!   does not provide.
//!
//! The impls are split by the crate that will own the type they are for,
//! one file each under `preview_catalog/`, so that extracting a crate moves
//! one file: `base`, `controls`, `fields`, `pickers`, `collections`,
//! `containers` and `dialogs`. `text` and `editors` have no entry. This file
//! keeps the module list and the tests that look entries up across groups.

// The base's entries are in `teksilo-widgets-base`; the groups below reach its
// shared helpers under their old name, `super::base`.
use teksilo_widgets_base::preview_catalog as base;
mod collections;
mod containers;
mod controls;
mod dialogs;
mod fields;
mod pickers;

/// Keeps every group's catalog entries in a binary; see
/// `teksilo_widgets_base::preview_catalog::__preview_anchor`. One anchor per
/// group file, because each module can be its own object file.
pub(crate) fn __preview_anchor() {
    collections::__preview_anchor();
    containers::__preview_anchor();
    controls::__preview_anchor();
    dialogs::__preview_anchor();
    fields::__preview_anchor();
    pickers::__preview_anchor();
}

#[cfg(all(test, feature = "preview"))]
mod build_with_children_tests {
    use crate::primitives::TextWidget;
    use teksilo_canvas::SizeProposal;
    use teksilo_core::widget_tree::WidgetTree;
    use teksilo_i18n::lit;
    use teksilo_preview::{CatalogEntry, KnobValues, SlottedChild, WidgetCategory, find_by_id};

    fn knobs_for(entry: &dyn CatalogEntry) -> KnobValues {
        KnobValues::from_spec(&entry.knobs(), None)
    }

    /// Collect every descendant id under `root` (exclusive).
    fn descendants(
        tree: &WidgetTree,
        root: teksilo_core::widget_id::WidgetId,
    ) -> Vec<teksilo_core::widget_id::WidgetId> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            for ch in tree.children(n) {
                out.push(ch);
                stack.push(ch);
            }
        }
        out
    }

    #[test]
    fn leaf_button_default_ignores_children() {
        let entry = find_by_id("button").expect("button registered");
        assert_eq!(entry.category(), WidgetCategory::Leaf);
        assert!(entry.icon().is_some());
        let knobs = knobs_for(entry);
        let mut tree = WidgetTree::new();
        let stray = tree.add(TextWidget::new(lit!("x")));
        let w = entry.build_with_children(
            "default",
            &knobs,
            vec![SlottedChild {
                slot: None,
                id: stray,
            }],
        );
        let id = tree.add_boxed(w);
        tree.layout(SizeProposal::exact(400.0, 200.0));
        // The leaf default ignores injected children — the stray is not adopted.
        assert!(!descendants(&tree, id).contains(&stray));
    }

    #[test]
    fn vstack_container_a_wires_ordered_children() {
        let entry = find_by_id("vstack").expect("vstack registered");
        assert_eq!(entry.category(), WidgetCategory::ContainerA);
        assert!(entry.icon().is_some());
        let knobs = knobs_for(entry);
        let mut tree = WidgetTree::new();
        let a = tree.add(TextWidget::new(lit!("A")));
        let b = tree.add(TextWidget::new(lit!("B")));
        let c = tree.add(TextWidget::new(lit!("C")));
        let w = entry.build_with_children(
            "default",
            &knobs,
            vec![
                SlottedChild { slot: None, id: a },
                SlottedChild { slot: None, id: b },
                SlottedChild { slot: None, id: c },
            ],
        );
        let id = tree.add_boxed(w);
        tree.layout(SizeProposal::exact(400.0, 300.0));
        assert_eq!(tree.children(id), vec![a, b, c]);
    }

    #[test]
    fn card_container_b_routes_named_slots() {
        let entry = find_by_id("card").expect("card registered");
        assert_eq!(entry.category(), WidgetCategory::ContainerB);
        assert_eq!(entry.slots(), &["header", "content", "footer"][..]);
        let knobs = knobs_for(entry);
        let mut tree = WidgetTree::new();
        let header = tree.add(TextWidget::new(lit!("H")));
        let content = tree.add(TextWidget::new(lit!("C")));
        let footer = tree.add(TextWidget::new(lit!("F")));
        let w = entry.build_with_children(
            "default",
            &knobs,
            vec![
                SlottedChild {
                    slot: Some("header".into()),
                    id: header,
                },
                SlottedChild {
                    slot: Some("content".into()),
                    id: content,
                },
                SlottedChild {
                    slot: Some("footer".into()),
                    id: footer,
                },
            ],
        );
        let id = tree.add_boxed(w);
        tree.layout(SizeProposal::exact(400.0, 300.0));
        let all = descendants(&tree, id);
        assert!(all.contains(&header), "header slot wired");
        assert!(all.contains(&content), "content slot wired");
        assert!(all.contains(&footer), "footer slot wired");
    }

    #[test]
    fn curated_widgets_have_icons() {
        for id in [
            "vstack",
            "hstack",
            "zstack",
            "grid",
            "padding",
            "expand",
            "center",
            "spacer",
            "button",
            "text_widget",
            "checkbox",
            "text_input",
            "toggle",
            "combo_box",
            "slider",
            "card",
            "panel",
            "scroll_area",
        ] {
            let entry = find_by_id(id).unwrap_or_else(|| panic!("{id} registered"));
            assert!(entry.icon().is_some(), "{id} should have an icon");
        }
    }
}
