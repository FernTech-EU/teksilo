// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The catalog entries of the types of the `teksilo-widgets-containers`
//! crate (design: `WidgetCatalog` is foreign, so each impl must sit with its
//! type).
//!
//! Not an API: the whole module is `#[doc(hidden)]` (used by teksilo-widgets).

use crate::button::{Button, ButtonVariant};
use crate::checkbox::Checkbox;
use crate::group_box::GroupBox;
use crate::group_header::GroupHeader;
use crate::panel::Panel;
use crate::primitives::{Center, FixedSize, Padding, Spacer, TextWidget, VStack};
use crate::splitter::{PaneDescriptor, Splitter, SplitterModel};
use crate::status_bar::StatusBar;
use crate::tab_widget::TabWidget;
use crate::tool_box::ToolBox;
use crate::toolbar::Toolbar;
use teksilo_core::signal::Signal;
use teksilo_core::widget::Widget;
use teksilo_i18n::lit;
use teksilo_preview::{
    KnobOverrides, KnobSpec, KnobValues, PreviewVariant, WidgetCatalog, register_widget_catalog_at,
};
use teksilo_tokens::{Orientation, SurfaceRole, TextRole, TextStyleRole};
use teksilo_widgets_base::preview_catalog::{sample_text, scenario_for};

// ---------------------------------------------------------------------------
// GroupBox
// ---------------------------------------------------------------------------

impl WidgetCatalog for GroupBox {
    fn id() -> &'static str {
        "group_box"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "GroupBox"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new().text("title", "Title", "Notifications")
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs("alt-title", KnobOverrides::new().text("title", "Privacy")),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            GroupBox::new(lit!(knobs.text("title").get(),)).child(
                VStack::new()
                    .spacing(8.0)
                    .child(Checkbox::new(Signal::new(true)).label(lit!("Sounds")))
                    .child(Checkbox::new(Signal::new(false)).label(lit!("Badges")))
                    .child(Checkbox::new(Signal::new(true)).label(lit!("Banners"))),
            ),
        )
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-containers/src/group_box.rs",
    GroupBox
);

// ---------------------------------------------------------------------------
// GroupHeader
// ---------------------------------------------------------------------------

impl WidgetCatalog for GroupHeader {
    fn id() -> &'static str {
        "group_header"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "GroupHeader"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new().text("label", "Label", "Section title")
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            // Demonstrates the role-based styling API: a bold, accent-colored
            // header that tracks runtime theme changes.
            PreviewVariant::defaults("accent"),
        ]
    }
    fn build(variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let header = GroupHeader::new(lit!(knobs.text("label").get(),));
        match variant {
            "accent" => Box::new(
                header
                    .style(teksilo_tokens::TextStyleRole::BodyBold)
                    .color(teksilo_tokens::TextRole::Accent),
            ),
            _ => Box::new(header),
        }
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-containers/src/group_header.rs",
    GroupHeader
);

// ---------------------------------------------------------------------------
// Toolbar (the chrome widget — distinct from the previewer's toolbar pane)
// ---------------------------------------------------------------------------

impl WidgetCatalog for Toolbar {
    fn id() -> &'static str {
        "toolbar"
    }
    fn group() -> &'static str {
        "Chrome"
    }
    fn display_name() -> &'static str {
        "Toolbar"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            Box::new(
                Toolbar::new()
                    .child(Button::new(lit!("New")).variant(ButtonVariant::Ghost))
                    .child(Button::new(lit!("Open…")).variant(ButtonVariant::Ghost))
                    .child(Button::new(lit!("Save")).variant(ButtonVariant::Ghost)),
            )
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-containers/src/toolbar.rs", Toolbar);

// ---------------------------------------------------------------------------
// StatusBar
// ---------------------------------------------------------------------------

impl WidgetCatalog for StatusBar {
    fn id() -> &'static str {
        "status_bar"
    }
    fn group() -> &'static str {
        "Chrome"
    }
    fn display_name() -> &'static str {
        "StatusBar"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            Box::new(
                StatusBar::new()
                    .child(
                        TextWidget::new(lit!("Ready"))
                            .style(TextStyleRole::Tiny)
                            .color(TextRole::Secondary),
                    )
                    .child(Spacer::new())
                    .child(
                        TextWidget::new(lit!("Ln 42, Col 17"))
                            .style(TextStyleRole::Tiny)
                            .color(TextRole::Secondary),
                    ),
            )
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-containers/src/status_bar.rs",
    StatusBar
);

// ---------------------------------------------------------------------------
// Splitter
// ---------------------------------------------------------------------------

impl WidgetCatalog for Splitter {
    fn id() -> &'static str {
        "splitter"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "Splitter"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_horizontal() -> Box<dyn Widget> {
            let left = Panel::new()
                .background(SurfaceRole::Sunken)
                .padding(12.0)
                .child(sample_text("Left pane"));
            let right = Panel::new()
                .background(SurfaceRole::Raised)
                .padding(12.0)
                .child(sample_text("Right pane"));
            Box::new(
                FixedSize::new().width(420.0_f32).height(220.0_f32).child(
                    Splitter::new(SplitterModel::new(2, Orientation::Horizontal))
                        .pane(left)
                        .pane(right),
                ),
            )
        }
        fn build_three_pane() -> Box<dyn Widget> {
            let model = SplitterModel::from_panes(
                vec![
                    PaneDescriptor::new()
                        .size(120.0)
                        .collapsible(true)
                        .stretch(0.0),
                    PaneDescriptor::new().stretch(1.0),
                    PaneDescriptor::new()
                        .size(120.0)
                        .collapsible(true)
                        .stretch(0.0),
                ],
                Orientation::Horizontal,
            );
            let pane = |label: &str, role| {
                Panel::new()
                    .background(role)
                    .padding(12.0)
                    .child(sample_text(label))
            };
            Box::new(
                FixedSize::new().width(480.0_f32).height(220.0_f32).child(
                    Splitter::new(model)
                        .pane(pane("Sidebar", SurfaceRole::Sunken))
                        .pane(pane("Editor", SurfaceRole::Raised))
                        .pane(pane("Inspector", SurfaceRole::Sunken)),
                ),
            )
        }
        vec![
            PreviewVariant::scenario("horizontal", build_horizontal),
            PreviewVariant::scenario("three_pane", build_three_pane),
        ]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-containers/src/splitter.rs",
    Splitter
);

// ---------------------------------------------------------------------------
// TabWidget
// ---------------------------------------------------------------------------

impl WidgetCatalog for TabWidget {
    fn id() -> &'static str {
        "tab_widget"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "TabWidget"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_three_tabs() -> Box<dyn Widget> {
            use crate::tab_widget::{TabId, TabInfo};
            let selected: Signal<Option<TabId>> = Signal::new(None);
            Box::new(
                FixedSize::new().width(420.0_f32).height(220.0_f32).child(
                    TabWidget::new(selected)
                        .static_tab(
                            TabInfo::new().title(lit!("Overview")),
                            Center::new().child(sample_text("Overview tab content")),
                        )
                        .static_tab(
                            TabInfo::new().title(lit!("Details")),
                            Center::new().child(sample_text("Details tab content")),
                        )
                        .static_tab(
                            TabInfo::new().title(lit!("Settings")),
                            Center::new().child(sample_text("Settings tab content")),
                        ),
                ),
            )
        }
        vec![PreviewVariant::scenario("three-tabs", build_three_tabs)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-containers/src/tab_widget.rs",
    TabWidget
);

// ---------------------------------------------------------------------------
// ToolBox
// ---------------------------------------------------------------------------

impl WidgetCatalog for ToolBox {
    fn id() -> &'static str {
        "tool_box"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "ToolBox"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_three_items() -> Box<dyn Widget> {
            let selected = Signal::new(0_usize);
            Box::new(
                FixedSize::new().width(280.0_f32).height(280.0_f32).child(
                    ToolBox::new(selected)
                        .item(
                            lit!("General"),
                            Padding::uniform(12.0).child(sample_text("General settings")),
                        )
                        .item(
                            lit!("Editor"),
                            Padding::uniform(12.0).child(sample_text("Editor settings")),
                        )
                        .item(
                            lit!("Keymap"),
                            Padding::uniform(12.0).child(sample_text("Keymap settings")),
                        ),
                ),
            )
        }
        vec![PreviewVariant::scenario("three-items", build_three_items)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-containers/src/tool_box.rs", ToolBox);

/// Keeps this group's catalog entries in a binary: called through
/// `teksilo_widgets::link_preview_catalog` (see
/// `teksilo_widgets_base::preview_catalog::__preview_anchor`).
// Used by teksilo-widgets.
#[doc(hidden)]
#[inline(never)]
pub fn __preview_anchor() {
    std::hint::black_box(());
}
