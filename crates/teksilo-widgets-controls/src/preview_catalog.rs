// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The catalog entries of the types of the `teksilo-widgets-controls` crate
//! (design: `WidgetCatalog` is foreign, so each impl must sit with its type),
//! and the sample row of buttons the base's Card entry shows.
//!
//! Not an API: the whole module is `#[doc(hidden)]` (used by teksilo-widgets).

use crate::avatar::{Avatar, AvatarPresence, AvatarShape, AvatarSize};
use crate::badge::Badge;
use crate::breadcrumb::{Breadcrumb, BreadcrumbItem};
use crate::button::{Button, ButtonVariant};
use crate::checkbox::Checkbox;
use crate::icon_button::{IconButton, IconButtonSize};
use crate::link::Link;
use crate::menu_item::MenuItem;
use crate::primitives::FixedSize;
use crate::progress_bar::ProgressBar;
use crate::radio_button::RadioButton;
use crate::radio_group::RadioGroup;
use crate::radio_tile::RadioTile;
use crate::radio_tile_group::{RadioTileGroup, TileLayout};
use crate::segmented_control::{SegmentDisplay, SegmentOverflow, SegmentedControl};
use crate::slider::Slider;
use crate::split_button::SplitButton;
use crate::toggle::Toggle;
use teksilo_core::signal::Signal;
use teksilo_core::styles::CheckboxVariant;
use teksilo_core::widget::Widget;
use teksilo_i18n::lit;
use teksilo_preview::{
    KnobOverrides, KnobSpec, KnobValues, PreviewVariant, WidgetCatalog, register_widget_catalog_at,
};
use teksilo_tokens::{SurfaceRole, TextRole};
use teksilo_widgets_base::preview_catalog::{icons, scenario_for};

// ---------------------------------------------------------------------------
// Button
// ---------------------------------------------------------------------------

/// Maps a `variant` enum-knob index to `ButtonVariant` (declaration order).
fn button_variant(idx: usize) -> ButtonVariant {
    match idx {
        0 => ButtonVariant::Filled,
        1 => ButtonVariant::Tinted,
        2 => ButtonVariant::Outlined,
        4 => ButtonVariant::Ghost,
        5 => ButtonVariant::Link,
        6 => ButtonVariant::Destructive,
        _ => ButtonVariant::Plain,
    }
}

/// Maps a `variant` enum-knob index to `CheckboxVariant` (declaration order).
fn checkbox_variant(idx: usize) -> CheckboxVariant {
    match idx {
        1 => CheckboxVariant::Rounded,
        2 => CheckboxVariant::Circle,
        _ => CheckboxVariant::Square,
    }
}

impl WidgetCatalog for Button {
    fn id() -> &'static str {
        "button"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Button"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("label", "Label", "Click me")
            .ctor(0)
            .enum_(
                "variant",
                "Variant",
                "ButtonVariant",
                &[
                    "Filled",
                    "Tinted",
                    "Outlined",
                    "Plain",
                    "Ghost",
                    "Link",
                    "Destructive",
                ],
                3,
            )
            .bool_("enabled", "Enabled", true)
            .opt_text("tooltip", "Tooltip", None)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "primary",
                KnobOverrides::new()
                    .enum_("variant", 0)
                    .text("label", "Save"),
            ),
            PreviewVariant::knobs(
                "flat",
                KnobOverrides::new()
                    .enum_("variant", 4)
                    .text("label", "More…"),
            ),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
            PreviewVariant::knobs(
                "with-tooltip",
                KnobOverrides::new()
                    .text("label", "Help")
                    .opt_text("tooltip", Some("Open the help documentation")),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let label = knobs.text("label").get();
        let variant = button_variant(knobs.enum_("variant").get());
        let enabled = knobs.bool_("enabled").get();
        let tooltip = knobs.opt_text("tooltip").get();
        let mut b = Button::new(lit!(label)).variant(variant).enabled(enabled);
        if let Some(t) = tooltip {
            b = b.tooltip(lit!(t));
        }
        Box::new(b)
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::button())
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/button.rs", Button);

// ---------------------------------------------------------------------------
// Checkbox
// ---------------------------------------------------------------------------

impl WidgetCatalog for Checkbox {
    fn id() -> &'static str {
        "checkbox"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Checkbox"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .bool_("checked", "Checked", false)
            .ctor(0)
            .enum_(
                "variant",
                "Variant",
                "CheckboxVariant",
                &["Square", "Rounded", "Circle"],
                0,
            )
            .text("label", "Label", "Enable feature")
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("unchecked"),
            PreviewVariant::knobs("checked", KnobOverrides::new().bool_("checked", true)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let label = knobs.text("label").get();
        let checked = knobs.bool_("checked");
        let enabled = knobs.bool_("enabled").get();
        Box::new(
            Checkbox::new(checked)
                .variant(checkbox_variant(knobs.enum_("variant").get()))
                .label(lit!(label))
                .enabled(enabled),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::checkbox())
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/checkbox.rs", Checkbox);

// ---------------------------------------------------------------------------
// RadioButton
// ---------------------------------------------------------------------------

impl WidgetCatalog for RadioButton {
    fn id() -> &'static str {
        "radio_button"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "RadioButton"
    }
    fn knobs() -> KnobSpec {
        // The knob's `selected` choice is the same `Signal<usize>` the
        // RadioButton reads as its group selector. Index 0 = "Yes" =
        // radio (value 0) selected; 1 = "No" = group on a different
        // value so radio 0 is unselected. Using the knob's signal
        // directly avoids needing a bridge.
        KnobSpec::new()
            .choice("selected", "Selected", &["Yes", "No"], 1)
            .opt_text("label", "Label", Some("Option"))
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("unselected"),
            PreviewVariant::knobs("selected", KnobOverrides::new().choice("selected", 0)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
            PreviewVariant::knobs("no-label", KnobOverrides::new().opt_text("label", None)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let label = knobs.opt_text("label").get();
        let enabled = knobs.bool_("enabled").get();
        let mut r = RadioButton::new(0, knobs.choice("selected")).enabled(enabled);
        if let Some(label) = label {
            r = r.label(lit!(label));
        }
        Box::new(r)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/radio_button.rs",
    RadioButton
);

// ---------------------------------------------------------------------------
// Toggle
// ---------------------------------------------------------------------------

impl WidgetCatalog for Toggle {
    fn id() -> &'static str {
        "toggle"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Toggle"
    }
    fn knobs() -> KnobSpec {
        // Toggle's `accessibility()` insists on a non-empty label
        // (debug_assert!) — required for screen readers. Keep the
        // knob mandatory rather than optional.
        KnobSpec::new()
            .bool_("on", "On", false)
            .text("label", "Label", "Enable feature")
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("off"),
            PreviewVariant::knobs("on", KnobOverrides::new().bool_("on", true)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let on = knobs.bool_("on");
        let label = knobs.text("label").get();
        let enabled = knobs.bool_("enabled").get();
        Box::new(Toggle::new(on).label(lit!(label)).enabled(enabled))
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::toggle())
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/toggle.rs", Toggle);

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

impl WidgetCatalog for Slider {
    fn id() -> &'static str {
        "slider"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Slider"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .f32_("value", "Value", 0.5, 0.0, 1.0)
            .ctor(0)
            .enum_(
                "orientation",
                "Orientation",
                "Orientation",
                &["Horizontal", "Vertical"],
                0,
            )
            .f32_step("step", "Step (0 = continuous)", 0.0, 0.0, 0.5, 0.05)
            .bool_("enabled", "Enabled", true)
            .opt_text("label", "Label", None)
            .bool_("value_tooltip", "Value readout", false)
            .bool_("default_value", "Double-click resets to 0.5", false)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs("min", KnobOverrides::new().f32_("value", 0.0)),
            PreviewVariant::knobs("max", KnobOverrides::new().f32_("value", 1.0)),
            PreviewVariant::knobs(
                "stepped",
                KnobOverrides::new().f32_("value", 0.5).f32_("step", 0.1),
            ),
            PreviewVariant::knobs("vertical", KnobOverrides::new().enum_("orientation", 1)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
            PreviewVariant::knobs(
                "with-label",
                KnobOverrides::new().opt_text("label", Some("Volume")),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        use teksilo_tokens::Orientation;
        let orient = match knobs.enum_("orientation").get() {
            1 => Orientation::Vertical,
            _ => Orientation::Horizontal,
        };
        let step = knobs.f32_("step").get();
        let enabled = knobs.bool_("enabled").get();
        let label = knobs.opt_text("label").get();
        let mut s = Slider::new(knobs.f32_("value"), 0.0, 1.0)
            .orientation(orient)
            .enabled(enabled);
        if step > 0.0 {
            s = s.step(step);
        }
        if let Some(label) = label {
            s = s.label(lit!(label));
        }
        if knobs.bool_("value_tooltip").get() {
            s = s.value_tooltip(|v| lit!(format!("{:.0} %", v * 100.0)));
        }
        if knobs.bool_("default_value").get() {
            s = s.default_value(0.5);
        }
        // Vertical sliders need a fixed height to be visible.
        let widget: Box<dyn Widget> = if matches!(orient, Orientation::Vertical) {
            Box::new(FixedSize::new().height(160.0_f32).child(s))
        } else {
            Box::new(s)
        };
        widget
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::slider())
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/slider.rs", Slider);

// ---------------------------------------------------------------------------
// ProgressBar
// ---------------------------------------------------------------------------

impl WidgetCatalog for ProgressBar {
    fn id() -> &'static str {
        "progress_bar"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "ProgressBar"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .f32_("value", "Value", 0.4, 0.0, 1.0)
            .bool_("indeterminate", "Indeterminate", false)
            .choice("orientation", "Orientation", &["Horizontal", "Vertical"], 0)
            .opt_text("label", "Label", None)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("determinate"),
            PreviewVariant::knobs("empty", KnobOverrides::new().f32_("value", 0.0)),
            PreviewVariant::knobs("full", KnobOverrides::new().f32_("value", 1.0)),
            PreviewVariant::knobs(
                "indeterminate",
                KnobOverrides::new().bool_("indeterminate", true),
            ),
            PreviewVariant::knobs("vertical", KnobOverrides::new().choice("orientation", 1)),
            PreviewVariant::knobs(
                "with-label",
                KnobOverrides::new()
                    .f32_("value", 0.7)
                    .opt_text("label", Some("Uploading…")),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        use teksilo_tokens::Orientation;
        let indeterminate = knobs.bool_("indeterminate").get();
        let orient = match knobs.choice("orientation").get() {
            1 => Orientation::Vertical,
            _ => Orientation::Horizontal,
        };
        let label = knobs.opt_text("label").get();
        let mut bar = if indeterminate {
            ProgressBar::indeterminate()
        } else {
            ProgressBar::new(knobs.f32_("value").get())
        };
        bar = bar.orientation(orient);
        if let Some(label) = label {
            bar = bar.label(lit!(label));
        }
        let widget: Box<dyn Widget> = if matches!(orient, Orientation::Vertical) {
            Box::new(FixedSize::new().height(160.0_f32).child(bar))
        } else {
            Box::new(bar)
        };
        widget
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/progress_bar.rs",
    ProgressBar
);

// ---------------------------------------------------------------------------
// Badge
// ---------------------------------------------------------------------------

impl WidgetCatalog for Badge {
    fn id() -> &'static str {
        "badge"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Badge"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("label", "Label", "NEW")
            .surface_role("background", "Background", SurfaceRole::Accent)
            .text_role("text_role", "Text colour", TextRole::OnAccent)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("accent"),
            PreviewVariant::knobs("long", KnobOverrides::new().text("label", "EXPERIMENTAL")),
            PreviewVariant::knobs("short", KnobOverrides::new().text("label", "•")),
            PreviewVariant::knobs(
                "success",
                KnobOverrides::new()
                    .text("label", "OK")
                    .surface_role("background", SurfaceRole::StatusSuccess)
                    .text_role("text_role", TextRole::Success),
            ),
            PreviewVariant::knobs(
                "warning",
                KnobOverrides::new()
                    .text("label", "BETA")
                    .surface_role("background", SurfaceRole::StatusWarning)
                    .text_role("text_role", TextRole::Warning),
            ),
            PreviewVariant::knobs(
                "error",
                KnobOverrides::new()
                    .text("label", "ERR")
                    .surface_role("background", SurfaceRole::StatusError)
                    .text_role("text_role", TextRole::Error),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let bg = knobs.surface_role("background");
        let fg = knobs.text_role("text_role");
        Box::new(
            Badge::new(lit!(knobs.text("label").get()))
                .background(bg)
                .text_role(fg),
        )
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/badge.rs", Badge);

// ---------------------------------------------------------------------------
// Avatar
// ---------------------------------------------------------------------------

impl WidgetCatalog for Avatar {
    fn id() -> &'static str {
        "avatar"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Avatar"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            // Free-form name; initials are derived (`Jane Doe` → `JD`).
            .text("name", "Name", "Jane Doe")
            // Optional override for the displayed initials when the
            // user wants something other than the auto-derived form.
            .opt_text("initials_override", "Initials override", None)
            .choice(
                "size",
                "Size",
                &["Small (24)", "Medium (32)", "Large (48)", "XLarge (64)"],
                1,
            )
            .choice("shape", "Shape", &["Circle", "RoundedSquare", "Square"], 0)
            .choice(
                "presence",
                "Presence",
                &["None", "Online", "Offline", "Away", "Busy"],
                0,
            )
            .choice(
                "presence_corner",
                "Presence corner",
                &[
                    "BottomTrailing",
                    "BottomLeading",
                    "TopTrailing",
                    "TopLeading",
                ],
                0,
            )
            .bool_("border", "Show ring", false)
            .bool_("clickable", "Clickable", false)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "small",
                KnobOverrides::new().choice("size", 0).text("name", "AB"),
            ),
            PreviewVariant::knobs(
                "large",
                KnobOverrides::new()
                    .choice("size", 2)
                    .text("name", "Sherlock Holmes"),
            ),
            PreviewVariant::knobs(
                "xlarge",
                KnobOverrides::new()
                    .choice("size", 3)
                    .text("name", "Marie Curie"),
            ),
            PreviewVariant::knobs(
                "rounded-square",
                KnobOverrides::new()
                    .choice("shape", 1)
                    .text("name", "Project X"),
            ),
            PreviewVariant::knobs("online", KnobOverrides::new().choice("presence", 1)),
            PreviewVariant::knobs("away", KnobOverrides::new().choice("presence", 3)),
            PreviewVariant::knobs("busy", KnobOverrides::new().choice("presence", 4)),
            PreviewVariant::knobs("with-ring", KnobOverrides::new().bool_("border", true)),
            PreviewVariant::knobs("clickable", KnobOverrides::new().bool_("clickable", true)),
            PreviewVariant::knobs("single-letter", KnobOverrides::new().text("name", "Cher")),
            PreviewVariant::knobs(
                "email-derived",
                KnobOverrides::new().text("name", "jane.doe@example.com"),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let name = knobs.text("name").get();
        let size = match knobs.choice("size").get() {
            0 => AvatarSize::Small,
            2 => AvatarSize::Large,
            3 => AvatarSize::XLarge,
            _ => AvatarSize::Medium,
        };
        let shape = match knobs.choice("shape").get() {
            1 => AvatarShape::RoundedSquare,
            2 => AvatarShape::Square,
            _ => AvatarShape::Circle,
        };
        let presence = match knobs.choice("presence").get() {
            1 => Some(AvatarPresence::Online),
            2 => Some(AvatarPresence::Offline),
            3 => Some(AvatarPresence::Away),
            4 => Some(AvatarPresence::Busy),
            _ => None,
        };
        let presence_corner = match knobs.choice("presence_corner").get() {
            1 => crate::avatar::AvatarCorner::BottomLeading,
            2 => crate::avatar::AvatarCorner::TopTrailing,
            3 => crate::avatar::AvatarCorner::TopLeading,
            _ => crate::avatar::AvatarCorner::BottomTrailing,
        };
        let border = knobs.bool_("border").get();
        let clickable = knobs.bool_("clickable").get();
        let initials_override = knobs.opt_text("initials_override").get();

        let mut a = if let Some(initials) = initials_override {
            Avatar::with_initials(lit!(&initials))
        } else {
            Avatar::with_name(lit!(&name))
        }
        .size(size)
        .shape(shape)
        .presence_corner(presence_corner);

        if let Some(p) = presence {
            a = a.presence(p);
        }
        if border {
            a = a.border(2.0);
        }
        if clickable {
            a = a.label(lit!("Open user menu")).on_activate_fn(|_ctx| {});
        }
        Box::new(a)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/avatar.rs", Avatar);

// ---------------------------------------------------------------------------
// Link
// ---------------------------------------------------------------------------

impl WidgetCatalog for Link {
    fn id() -> &'static str {
        "link"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "Link"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("label", "Label", "Read more")
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(Link::new(lit!(knobs.text("label").get())).enabled(knobs.bool_("enabled").get()))
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-controls/src/link.rs", Link);

// ---------------------------------------------------------------------------
// SegmentedControl
// ---------------------------------------------------------------------------

/// Maps a `display` enum-knob index to `SegmentDisplay` (declaration order).
fn segment_display(idx: usize) -> SegmentDisplay {
    match idx {
        1 => SegmentDisplay::Text,
        2 => SegmentDisplay::Icon,
        3 => SegmentDisplay::IconText,
        _ => SegmentDisplay::Auto,
    }
}

/// Maps an `overflow` enum-knob index to `SegmentOverflow` (declaration order).
fn segment_overflow(idx: usize) -> SegmentOverflow {
    match idx {
        1 => SegmentOverflow::Compress,
        _ => SegmentOverflow::Menu,
    }
}

impl WidgetCatalog for SegmentedControl {
    fn id() -> &'static str {
        "segmented_control"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "SegmentedControl"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .choice("selected", "Selected", &["Day", "Week", "Month"], 0)
            .choice(
                "display",
                "Display",
                &["Auto", "Text", "Icon", "Icon+Text"],
                0,
            )
            .choice("overflow", "Overflow", &["Menu", "Compress"], 0)
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs("middle", KnobOverrides::new().choice("selected", 1)),
            PreviewVariant::knobs("icon-only", KnobOverrides::new().choice("display", 2)),
            PreviewVariant::knobs("compress", KnobOverrides::new().choice("overflow", 1)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        // A knob `choice` is positional by construction and the option
        // list is closed, so the positional binding is the honest one here.
        Box::new(
            SegmentedControl::indexed(knobs.choice("selected"))
                .segments([lit!("Day"), lit!("Week"), lit!("Month")])
                .display(segment_display(knobs.choice("display").get()))
                .overflow(segment_overflow(knobs.choice("overflow").get()))
                .enabled(knobs.bool_("enabled").get()),
        )
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/segmented_control.rs",
    SegmentedControl
);

// ---------------------------------------------------------------------------
// IconButton
// ---------------------------------------------------------------------------

impl WidgetCatalog for IconButton {
    fn id() -> &'static str {
        "icon_button"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "IconButton"
    }
    fn variants() -> Vec<PreviewVariant> {
        // Stand-alone scenarios (default visual mode).
        fn build_search_toolbar() -> Box<dyn Widget> {
            Box::new(IconButton::search().toolbar())
        }
        fn build_add_hero() -> Box<dyn Widget> {
            Box::new(IconButton::add().hero())
        }
        // Embedded scenarios — the JetBrains "built-in" dim look.
        fn build_browse_embedded() -> Box<dyn Widget> {
            Box::new(IconButton::browse().embedded())
        }
        fn build_clear_embedded_compact() -> Box<dyn Widget> {
            Box::new(IconButton::clear().embedded().size(IconButtonSize::Compact))
        }
        vec![
            PreviewVariant::scenario("search-toolbar", build_search_toolbar),
            PreviewVariant::scenario("add-hero", build_add_hero),
            PreviewVariant::scenario("browse-embedded", build_browse_embedded),
            PreviewVariant::scenario("clear-embedded-compact", build_clear_embedded_compact),
        ]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/icon_button.rs",
    IconButton
);

// ---------------------------------------------------------------------------
// Breadcrumb
// ---------------------------------------------------------------------------

impl WidgetCatalog for Breadcrumb {
    fn id() -> &'static str {
        "breadcrumb"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "Breadcrumb"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_path() -> Box<dyn Widget> {
            Box::new(
                Breadcrumb::new()
                    .item(BreadcrumbItem::new(lit!("Home",)))
                    .item(BreadcrumbItem::new(lit!("Projects",)))
                    .item(BreadcrumbItem::new(lit!("Teksilo",)))
                    .item(BreadcrumbItem::new(lit!("crates",))),
            )
        }
        vec![PreviewVariant::scenario("path", build_path)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/breadcrumb.rs",
    Breadcrumb
);

// ---------------------------------------------------------------------------
// RadioGroup
// ---------------------------------------------------------------------------

impl WidgetCatalog for RadioGroup {
    fn id() -> &'static str {
        "radio_group"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "RadioGroup"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            let selected = Signal::new(0_usize);
            Box::new(
                RadioGroup::new()
                    .child(RadioButton::new(0, selected.clone()).label(lit!("First")))
                    .child(RadioButton::new(1, selected.clone()).label(lit!("Second")))
                    .child(RadioButton::new(2, selected).label(lit!("Third"))),
            )
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/radio_group.rs",
    RadioGroup
);

// ---------------------------------------------------------------------------
// RadioTile
// ---------------------------------------------------------------------------
impl WidgetCatalog for RadioTile {
    fn id() -> &'static str {
        "radio_tile"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "RadioTile"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .choice("selected", "Selected", &["Yes", "No"], 0)
            .opt_text("title", "Title", Some("Single file"))
            .opt_text(
                "description",
                "Description",
                Some("One .skrib archive (zip). Portable, easy to back up."),
            )
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("selected"),
            PreviewVariant::knobs("unselected", KnobOverrides::new().choice("selected", 1)),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
            PreviewVariant::knobs(
                "no-description",
                KnobOverrides::new().opt_text("description", None),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let title = knobs.opt_text("title").get();
        let description = knobs.opt_text("description").get();
        let enabled = knobs.bool_("enabled").get();
        let mut tile = RadioTile::new()
            .selection(0, knobs.choice("selected"))
            .enabled(enabled);
        if let Some(title) = title {
            tile = tile.title(lit!(title));
        }
        if let Some(description) = description {
            tile = tile.description(lit!(description));
        }
        Box::new(FixedSize::new().width(300.0).child(tile))
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/radio_tile.rs",
    RadioTile
);

// ---------------------------------------------------------------------------
// RadioTileGroup
// ---------------------------------------------------------------------------
impl WidgetCatalog for RadioTileGroup {
    fn id() -> &'static str {
        "radio_tile_group"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "RadioTileGroup"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_row() -> Box<dyn Widget> {
            let selected = Signal::new(0_usize);
            Box::new(
                FixedSize::new().width(560.0).child(
                    RadioTileGroup::new(selected)
                        .tile(
                            RadioTile::new()
                                .title(lit!("Single file"))
                                .description(lit!(
                                    "One .skrib archive (zip). Portable, easy to back up."
                                )),
                        )
                        .tile(RadioTile::new().title(lit!("Bundle")).description(lit!(
                            "A folder holding every text & asset. Friendlier to version control."
                        )))
                        .layout(TileLayout::Row),
                ),
            )
        }
        fn build_grid() -> Box<dyn Widget> {
            let selected = Signal::new(1_usize);
            Box::new(
                FixedSize::new().width(560.0).child(
                    RadioTileGroup::new(selected)
                        .tiles((0..4).map(|i| {
                            RadioTile::new()
                                .title(lit!(format!("Option {}", i + 1)))
                                .description(lit!("A selectable option in the grid."))
                        }))
                        .layout(TileLayout::Grid {
                            min_tile_width: 240.0,
                        }),
                ),
            )
        }
        vec![
            PreviewVariant::scenario("row", build_row),
            PreviewVariant::scenario("grid", build_grid),
        ]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/radio_tile_group.rs",
    RadioTileGroup
);

// ---------------------------------------------------------------------------
// SplitButton
// ---------------------------------------------------------------------------

impl WidgetCatalog for SplitButton {
    fn id() -> &'static str {
        "split_button"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "SplitButton"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            Box::new(
                SplitButton::new_static()
                    .item(MenuItem::new(lit!("Save")))
                    .item(MenuItem::new(lit!("Save As…")))
                    .item(MenuItem::new(lit!("Save All"))),
            )
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-controls/src/split_button.rs",
    SplitButton
);

// The Card entry (in teksilo-widgets-base) shows these buttons in its footer:
// the base cannot build a `Button`, which belongs to this group's crate.
inventory::submit! {
    teksilo_widgets_base::preview_catalog::SampleActions(|| {
        vec![
            Box::new(Button::new(lit!("Cancel")).variant(ButtonVariant::Plain)),
            Box::new(Button::new(lit!("Save")).variant(ButtonVariant::Filled)),
        ]
    })
}

/// Keeps this module, and so its `inventory` submissions, in every binary that
/// calls it: `teksilo_widgets::link_preview_catalog` does, for the previewer
/// (see `teksilo_widgets_base::preview_catalog::__preview_anchor`).
// Used by teksilo-widgets.
#[doc(hidden)]
#[inline(never)]
pub fn __preview_anchor() {
    std::hint::black_box(());
}
