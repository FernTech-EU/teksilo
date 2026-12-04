// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The catalog entries of the types that will belong to the
//! `teksilo-widgets-base` crate (design: `WidgetCatalog` is foreign, so each
//! impl must sit with its type).
//!
//! The helpers several groups share live here, because every other group
//! depends on the base: [`scenario_for`] and [`sample_text`], and the
//! [`icons`] the entries return from `WidgetCatalog::icon()`.
//!
//! Not an API: the whole module is `#[doc(hidden)]`, shared with the other
//! widget crates' catalogs (used by teksilo-widgets).

pub mod icons;

use crate::accordion::Accordion;
use crate::card::Card;
use crate::menu_item::MenuItem;
use crate::menu_list::MenuList;
use crate::panel::Panel;
use crate::primitives::{
    Center, Expand, FixedSize, Grid, HStack, IconWidget, Padding, RectWidget, Spacer, TextWidget,
    TrackSize, VStack, ZStack,
};
use crate::scroll_area::ScrollArea;
use teksilo_core::widget::Widget;
use teksilo_i18n::lit;
use teksilo_preview::{
    KnobOverrides, KnobSpec, KnobValues, PreviewVariant, SlottedChild, WidgetCatalog,
    WidgetCategory, register_widget_catalog_at,
};
use teksilo_tokens::{BorderRole, SurfaceRole, TextRole, TextStyleRole};

// =========================================================================
// Layout primitives (designer-facing — ContainerA / Leaf, with runtime
// `build_with_children` so the designer's interpreted canvas can nest them)
// =========================================================================

impl WidgetCatalog for VStack {
    fn id() -> &'static str {
        "vstack"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "VStack"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new().f32_("spacing", "Spacing", 8.0, 0.0, 48.0)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            VStack::new()
                .spacing(knobs.f32_("spacing").get())
                .child(sample_text("Item 1"))
                .child(sample_text("Item 2"))
                .child(sample_text("Item 3")),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::vstack())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut s = VStack::new().spacing(knobs.f32_("spacing").get());
        for c in children {
            s = s.child(c.id);
        }
        Box::new(s)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/vstack.rs",
    VStack
);

impl WidgetCatalog for HStack {
    fn id() -> &'static str {
        "hstack"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "HStack"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new().f32_("spacing", "Spacing", 8.0, 0.0, 48.0)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            HStack::new()
                .spacing(knobs.f32_("spacing").get())
                .child(sample_text("A"))
                .child(sample_text("B"))
                .child(sample_text("C")),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::hstack())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut s = HStack::new().spacing(knobs.f32_("spacing").get());
        for c in children {
            s = s.child(c.id);
        }
        Box::new(s)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/hstack.rs",
    HStack
);

impl WidgetCatalog for ZStack {
    fn id() -> &'static str {
        "zstack"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "ZStack"
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            ZStack::new()
                .child(RectWidget::new().background(SurfaceRole::Raised))
                .child(Center::new().child(sample_text("ZStack"))),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::zstack())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        _knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut s = ZStack::new();
        for c in children {
            s = s.child(c.id);
        }
        Box::new(s)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/zstack.rs",
    ZStack
);

impl WidgetCatalog for Grid {
    fn id() -> &'static str {
        "grid"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "Grid"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .choice("columns", "Columns", &["1", "2", "3", "4"], 1)
            .f32_("gap", "Gap", 8.0, 0.0, 32.0)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let cols = knobs.choice("columns").get() + 1;
        let gap = knobs.f32_("gap").get();
        let mut g = Grid::new()
            .columns(vec![TrackSize::Fractional(1.0); cols])
            .column_gap(gap)
            .row_gap(gap);
        for i in 1..=6 {
            g = g.child(sample_text(&format!("{i}")));
        }
        Box::new(g)
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::grid())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let cols = knobs.choice("columns").get() + 1;
        let gap = knobs.f32_("gap").get();
        let mut g = Grid::new()
            .columns(vec![TrackSize::Fractional(1.0); cols])
            .column_gap(gap)
            .row_gap(gap);
        for c in children {
            g = g.child(c.id);
        }
        Box::new(g)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-base/src/primitives/grid.rs", Grid);

impl WidgetCatalog for Padding {
    fn id() -> &'static str {
        "padding"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "Padding"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new().f32_("amount", "Amount", 16.0, 0.0, 48.0)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(Padding::uniform(knobs.f32_("amount").get()).child(sample_text("Padded content")))
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::padding())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut p = Padding::uniform(knobs.f32_("amount").get());
        if let Some(c) = children.into_iter().next() {
            p = p.child(c.id);
        }
        Box::new(p)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/padding.rs",
    Padding
);

impl WidgetCatalog for Expand {
    fn id() -> &'static str {
        "expand"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "Expand"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new().f32_("flex", "Flex", 1.0, 0.0, 4.0)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            FixedSize::new().width(220.0_f32).height(60.0_f32).child(
                Expand::new()
                    .flex(knobs.f32_("flex").get())
                    .child(RectWidget::new().background(SurfaceRole::AccentSubtle)),
            ),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::expand())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut e = Expand::new().flex(knobs.f32_("flex").get());
        if let Some(c) = children.into_iter().next() {
            e = e.child(c.id);
        }
        Box::new(e)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/expand.rs",
    Expand
);

impl WidgetCatalog for Center {
    fn id() -> &'static str {
        "center"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "Center"
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            FixedSize::new()
                .width(200.0_f32)
                .height(80.0_f32)
                .child(Center::new().child(sample_text("Centered"))),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::center())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        _knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut c0 = Center::new();
        if let Some(c) = children.into_iter().next() {
            c0 = c0.child(c.id);
        }
        Box::new(c0)
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/center.rs",
    Center
);

impl WidgetCatalog for Spacer {
    fn id() -> &'static str {
        "spacer"
    }
    fn group() -> &'static str {
        "Layout"
    }
    fn display_name() -> &'static str {
        "Spacer"
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            HStack::new()
                .child(sample_text("L"))
                .child(Spacer::new())
                .child(sample_text("R")),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::spacer())
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/spacer.rs",
    Spacer
);

impl WidgetCatalog for TextWidget {
    fn id() -> &'static str {
        "text_widget"
    }
    fn group() -> &'static str {
        "Display"
    }
    fn display_name() -> &'static str {
        // Match the actual widget type name (`TextWidget`), like every other
        // catalog entry (`Button`, `VStack`, …). Tools that map source widget
        // names to catalog entries (e.g. teksilo-designer's interpreter) rely
        // on this; "Text" was an inconsistent shorthand.
        "TextWidget"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("text", "Text", "Label")
            .ctor(0)
            .text_role("color", "Color", TextRole::Primary)
            .text_style("style", "Style", TextStyleRole::Body)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "secondary",
                KnobOverrides::new().text_role("color", TextRole::Secondary),
            ),
            PreviewVariant::knobs(
                "bold",
                KnobOverrides::new().text_style("style", TextStyleRole::BodyBold),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            TextWidget::new(lit!(knobs.text("text").get()))
                .style(knobs.text_style("style").get())
                .color(knobs.text_role("color").get()),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::text_widget())
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/text_widget.rs",
    TextWidget
);

// ---------------------------------------------------------------------------
// Divider
// ---------------------------------------------------------------------------

impl WidgetCatalog for crate::primitives::Divider {
    fn id() -> &'static str {
        "divider"
    }
    fn group() -> &'static str {
        "Primitives"
    }
    fn display_name() -> &'static str {
        "Divider"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .choice("orientation", "Orientation", &["Horizontal", "Vertical"], 0)
            .f32_("thickness", "Thickness", 1.0, 0.5, 6.0)
            .border_role("color", "Colour", BorderRole::Divider)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("horizontal"),
            PreviewVariant::knobs("vertical", KnobOverrides::new().choice("orientation", 1)),
            PreviewVariant::knobs("thick", KnobOverrides::new().f32_("thickness", 4.0)),
            PreviewVariant::knobs(
                "strong",
                KnobOverrides::new().border_role("color", BorderRole::DividerStrong),
            ),
            PreviewVariant::knobs(
                "accent",
                KnobOverrides::new().border_role("color", BorderRole::Accent),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let orient = knobs.choice("orientation").get();
        let thickness = knobs.f32_("thickness").get();
        let role = knobs.border_role("color").get();
        let mut d = if orient == 1 {
            crate::primitives::Divider::vertical()
        } else {
            crate::primitives::Divider::horizontal()
        };
        d = d.thickness(thickness).color(role);
        // Wrap a vertical divider in a fixed-height block so it has
        // something to draw across; horizontal in a fixed width.
        let wrapped: Box<dyn Widget> = if orient == 1 {
            Box::new(
                crate::primitives::FixedSize::new()
                    .height(120.0_f32)
                    .child(d),
            )
        } else {
            Box::new(
                crate::primitives::FixedSize::new()
                    .width(220.0_f32)
                    .child(d),
            )
        };
        wrapped
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/divider.rs",
    crate::primitives::Divider
);

// ---------------------------------------------------------------------------
// IconWidget
// ---------------------------------------------------------------------------

impl WidgetCatalog for IconWidget {
    fn id() -> &'static str {
        "icon_widget"
    }
    fn group() -> &'static str {
        "Primitives"
    }
    fn display_name() -> &'static str {
        "IconWidget"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .f32_("size", "Size (dp)", 24.0, 12.0, 96.0)
            .choice("shape", "Shape", &["Square", "Circle", "Triangle"], 0)
            .text_role("color", "Colour", TextRole::Primary)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("square"),
            PreviewVariant::knobs("circle", KnobOverrides::new().choice("shape", 1)),
            PreviewVariant::knobs("triangle", KnobOverrides::new().choice("shape", 2)),
            PreviewVariant::knobs("large", KnobOverrides::new().f32_("size", 64.0)),
            PreviewVariant::knobs(
                "accent",
                KnobOverrides::new().text_role("color", TextRole::Accent),
            ),
            PreviewVariant::knobs(
                "error",
                KnobOverrides::new().text_role("color", TextRole::Error),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        use teksilo_canvas::{Path, Point};
        let size = knobs.f32_("size").get();
        let shape = knobs.choice("shape").get();
        let mut path = Path::new();
        match shape {
            0 => {
                path.move_to(Point::new(2.0, 2.0));
                path.line_to(Point::new(size - 2.0, 2.0));
                path.line_to(Point::new(size - 2.0, size - 2.0));
                path.line_to(Point::new(2.0, size - 2.0));
                path.close();
            }
            1 => {
                let r = (size / 2.0) - 2.0;
                let c = Point::new(size / 2.0, size / 2.0);
                // Approximate a circle with cubic-bezier arcs (4 quadrants).
                let k = 0.552_284_8 * r;
                path.move_to(Point::new(c.x + r, c.y));
                path.cubic_to(
                    Point::new(c.x + r, c.y + k),
                    Point::new(c.x + k, c.y + r),
                    Point::new(c.x, c.y + r),
                );
                path.cubic_to(
                    Point::new(c.x - k, c.y + r),
                    Point::new(c.x - r, c.y + k),
                    Point::new(c.x - r, c.y),
                );
                path.cubic_to(
                    Point::new(c.x - r, c.y - k),
                    Point::new(c.x - k, c.y - r),
                    Point::new(c.x, c.y - r),
                );
                path.cubic_to(
                    Point::new(c.x + k, c.y - r),
                    Point::new(c.x + r, c.y - k),
                    Point::new(c.x + r, c.y),
                );
                path.close();
            }
            _ => {
                path.move_to(Point::new(size / 2.0, 2.0));
                path.line_to(Point::new(size - 2.0, size - 2.0));
                path.line_to(Point::new(2.0, size - 2.0));
                path.close();
            }
        }
        let role = knobs.text_role("color").get();
        Box::new(IconWidget::from_path(path, size).color(role))
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/icon_widget.rs",
    IconWidget
);

// ---------------------------------------------------------------------------
// LiveImage
// ---------------------------------------------------------------------------

/// The catalog's test card, 96 × 64 and the same every time: colour bars in
/// the top half, a checker in the bottom half and a white diagonal across
/// both, so a fit, an orientation and a scaling filter each show.
fn live_test_card() -> (u32, u32, Vec<u8>) {
    const BARS: [[u8; 3]; 6] = [
        [230, 230, 230],
        [230, 200, 40],
        [40, 200, 210],
        [60, 190, 60],
        [210, 60, 190],
        [210, 50, 50],
    ];
    let (w, h) = (96u32, 64u32);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let rgb = if x * h / w == y {
                [255, 255, 255]
            } else if y < h / 2 {
                BARS[(x * BARS.len() as u32 / w) as usize]
            } else if (x / 8 + y / 8) % 2 == 0 {
                [40, 44, 52]
            } else {
                [120, 126, 140]
            };
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    (w, h, px)
}

/// A [`LiveImage`](crate::primitives::live_image::LiveImage) on a source holding one commit of [`live_test_card`],
/// or none: the catalog's stand-in for a producer. It owns the writer, which
/// a source needs to keep its pixels: once its last writer drops, it frees
/// them and shows nothing.
#[derive(Debug)]
struct OneCommitPicture {
    source: crate::primitives::live_image::LiveImageSource,
    _writer: crate::primitives::live_image::LiveImageWriter,
    fit: crate::primitives::ImageFit,
    sizing: crate::primitives::live_image::LiveImageSizing,
    scaling: crate::primitives::live_image::ScalingFilter,
    orientation: crate::primitives::live_image::ImageOrientation,
    background: bool,
    child: Option<teksilo_core::widget_id::WidgetId>,
}

impl Widget for OneCommitPicture {
    fn build(
        &mut self,
        ctx: &mut teksilo_core::build_context::BuildContext,
    ) -> Vec<teksilo_core::widget_id::WidgetId> {
        let mut image = crate::primitives::live_image::LiveImage::new(self.source.clone())
            .fit(self.fit)
            .sizing(self.sizing)
            .scaling(self.scaling)
            .orientation(self.orientation)
            .placeholder(lit!("Waiting for frames"))
            .alt(lit!("Test card"));
        if matches!(
            self.sizing,
            crate::primitives::live_image::LiveImageSizing::Aspect
        ) {
            image = image.width(240.0);
        }
        if self.background {
            image = image.background(SurfaceRole::Sunken);
        }
        let id = ctx.add(image);
        self.child = Some(id);
        vec![id]
    }

    fn layout_response(
        &self,
        proposal: teksilo_canvas::SizeProposal,
        ctx: &teksilo_core::widget::LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        self.child
            .and_then(|id| ctx.child_layout_response(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0).into())
    }

    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: teksilo_canvas::SizeProposal,
        children: &mut [teksilo_core::widget::WidgetPlacement],
        _ctx: &teksilo_core::widget::LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }

    fn children(&self) -> Vec<teksilo_core::widget_id::WidgetId> {
        self.child.into_iter().collect()
    }
}

impl WidgetCatalog for crate::primitives::live_image::LiveImage {
    fn id() -> &'static str {
        "live_image"
    }
    fn group() -> &'static str {
        "Primitives"
    }
    fn display_name() -> &'static str {
        "LiveImage"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .choice(
                "fit",
                "Fit",
                &["Contain", "Cover", "Fill", "ScaleDown", "None"],
                0,
            )
            .choice("sizing", "Sizing", &["Aspect", "Fill", "Natural"], 0)
            .choice("scaling", "Scaling", &["Linear", "Nearest", "Trilinear"], 0)
            .choice(
                "orientation",
                "Orientation",
                &[
                    "Normal",
                    "Rotate90",
                    "Rotate180",
                    "Rotate270",
                    "FlipHorizontal",
                ],
                0,
            )
            .bool_("background", "Background", false)
            // A source with a writer and no frame yet: the placeholder.
            .bool_("committed", "Has a frame", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs("nearest", KnobOverrides::new().choice("scaling", 1)),
            PreviewVariant::knobs(
                "cover",
                KnobOverrides::new().choice("fit", 1).choice("sizing", 1),
            ),
            PreviewVariant::knobs("rotated", KnobOverrides::new().choice("orientation", 1)),
            PreviewVariant::knobs("natural", KnobOverrides::new().choice("sizing", 2)),
            PreviewVariant::knobs(
                "waiting",
                KnobOverrides::new()
                    .bool_("committed", false)
                    .bool_("background", true),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let source = crate::primitives::live_image::LiveImageSource::builder(
            crate::primitives::live_image::LivePixelFormat::Rgba8,
        )
        .label("catalog-test-card")
        .build();
        let writer = source.writer();
        if knobs.bool_("committed").get() {
            let (w, h, px) = live_test_card();
            // A valid frame of a fixed size: it cannot be refused.
            let _ = writer.write_frame(w, h, &px, (w * 4) as usize);
        }
        Box::new(OneCommitPicture {
            source,
            _writer: writer,
            fit: match knobs.choice("fit").get() {
                1 => crate::primitives::ImageFit::Cover,
                2 => crate::primitives::ImageFit::Fill,
                3 => crate::primitives::ImageFit::ScaleDown,
                4 => crate::primitives::ImageFit::None,
                _ => crate::primitives::ImageFit::Contain,
            },
            sizing: match knobs.choice("sizing").get() {
                1 => crate::primitives::live_image::LiveImageSizing::Fill,
                2 => crate::primitives::live_image::LiveImageSizing::Natural,
                _ => crate::primitives::live_image::LiveImageSizing::Aspect,
            },
            scaling: match knobs.choice("scaling").get() {
                1 => crate::primitives::live_image::ScalingFilter::Nearest,
                2 => crate::primitives::live_image::ScalingFilter::Trilinear,
                _ => crate::primitives::live_image::ScalingFilter::Linear,
            },
            orientation: match knobs.choice("orientation").get() {
                1 => crate::primitives::live_image::ImageOrientation::Rotate90,
                2 => crate::primitives::live_image::ImageOrientation::Rotate180,
                3 => crate::primitives::live_image::ImageOrientation::Rotate270,
                4 => crate::primitives::live_image::ImageOrientation::FlipHorizontal,
                _ => crate::primitives::live_image::ImageOrientation::Normal,
            },
            background: knobs.bool_("background").get(),
            child: None,
        })
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-base/src/primitives/live_image.rs",
    crate::primitives::live_image::LiveImage
);

// =========================================================================
// Tier B — composites with fixture variants
// =========================================================================
//
// These widgets' interesting states are structural ("with header +
// footer", "expanded with content", "two segments"), so their
// `variants()` are hand-authored: a scenario builder where no flat knob
// surface fits (IconButton, Breadcrumb, Toolbar, StatusBar, RadioGroup,
// RadioTileGroup, SplitButton), knob presets where one does (Card,
// Panel, GroupBox, GroupHeader, Snackbar, Accordion, RadioTile).

// ---------------------------------------------------------------------------
// Card
// ---------------------------------------------------------------------------

// Used by teksilo-widgets.
#[doc(hidden)]
pub fn sample_text(label: &str) -> TextWidget {
    TextWidget::new(lit!(label))
        .style(TextStyleRole::Body)
        .color(TextRole::Primary)
}

impl WidgetCatalog for Card {
    fn id() -> &'static str {
        "card"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "Card"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("title", "Title", "Card title")
            .text(
                "body",
                "Body",
                "Card body text. Cards group related controls into a labelled rectangular region.",
            )
            .bool_("show_header", "Show header", true)
            .bool_("show_footer", "Show footer", false)
            .surface_role("background", "Background", SurfaceRole::Main)
            .f32_("corner_radius", "Corner radius", 8.0, 0.0, 32.0)
            .f32_("padding", "Padding", 16.0, 0.0, 48.0)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "with-footer",
                KnobOverrides::new()
                    .text("title", "Settings")
                    .text("body", "Configure the application settings here.")
                    .bool_("show_footer", true),
            ),
            PreviewVariant::knobs(
                "headerless",
                KnobOverrides::new().bool_("show_header", false),
            ),
            PreviewVariant::knobs(
                "raised",
                KnobOverrides::new().surface_role("background", SurfaceRole::Raised),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let mut card = Card::new()
            .background(knobs.surface_role("background"))
            .corner_radius(knobs.f32_("corner_radius").get())
            .padding(knobs.f32_("padding").get())
            .content(
                TextWidget::new(lit!(knobs.text("body").get()))
                    .style(TextStyleRole::Body)
                    .color(TextRole::Primary),
            );
        if knobs.bool_("show_header").get() {
            card = card.header(
                TextWidget::new(lit!(knobs.text("title").get()))
                    .style(TextStyleRole::BodyBold)
                    .color(TextRole::Primary),
            );
        }
        if knobs.bool_("show_footer").get() {
            let mut footer = HStack::new().spacing(8.0).child(Spacer::new());
            for action in sample_actions() {
                footer = footer.child(action);
            }
            card = card.footer(footer);
        }
        Box::new(card)
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::card())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerB
    }
    fn slots() -> &'static [&'static str] {
        &["header", "content", "footer"]
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut card = Card::new()
            .background(knobs.surface_role("background"))
            .corner_radius(knobs.f32_("corner_radius").get())
            .padding(knobs.f32_("padding").get());
        for c in children {
            match c.slot.as_deref() {
                Some("header") => card = card.header(c.id),
                Some("footer") => card = card.footer(c.id),
                _ => card = card.content(c.id),
            }
        }
        Box::new(card)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-base/src/card.rs", Card);

// ---------------------------------------------------------------------------
// Panel
// ---------------------------------------------------------------------------

impl WidgetCatalog for Panel {
    fn id() -> &'static str {
        "panel"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "Panel"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .surface_role("background", "Background", SurfaceRole::Raised)
            .border_role("border_color", "Border colour", BorderRole::Default)
            .f32_("border_width", "Border width", 1.0, 0.0, 4.0)
            .f32_("corner_radius", "Corner radius", 6.0, 0.0, 32.0)
            .f32_("padding", "Padding", 16.0, 0.0, 48.0)
            .text("content", "Sample content", "Panel content")
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "accent",
                KnobOverrides::new()
                    .surface_role("background", SurfaceRole::AccentSubtle)
                    .border_role("border_color", BorderRole::Accent)
                    .text("content", "Accent panel"),
            ),
            PreviewVariant::knobs(
                "sunken",
                KnobOverrides::new()
                    .surface_role("background", SurfaceRole::Sunken)
                    .text("content", "Sunken panel"),
            ),
            PreviewVariant::knobs("no-border", KnobOverrides::new().f32_("border_width", 0.0)),
            PreviewVariant::knobs("rounded", KnobOverrides::new().f32_("corner_radius", 16.0)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            Panel::new()
                .background(knobs.surface_role("background"))
                .border_color(knobs.border_role("border_color"))
                .border_width(knobs.f32_("border_width").get())
                .corner_radius(knobs.f32_("corner_radius").get())
                .padding(knobs.f32_("padding").get())
                .child(sample_text(&knobs.text("content").get())),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::panel())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        let mut p = Panel::new()
            .background(knobs.surface_role("background"))
            .border_color(knobs.border_role("border_color"))
            .border_width(knobs.f32_("border_width").get())
            .corner_radius(knobs.f32_("corner_radius").get())
            .padding(knobs.f32_("padding").get());
        if let Some(c) = children.into_iter().next() {
            p = p.child(c.id);
        }
        Box::new(p)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-base/src/panel.rs", Panel);

// ---------------------------------------------------------------------------
// Accordion
// ---------------------------------------------------------------------------

impl WidgetCatalog for Accordion {
    fn id() -> &'static str {
        "accordion"
    }
    fn group() -> &'static str {
        "Containers"
    }
    fn display_name() -> &'static str {
        "Accordion"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("title", "Title", "Advanced")
            .bool_("expanded", "Expanded", false)
            .text("content", "Content body", "Hidden until expanded.")
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("collapsed"),
            PreviewVariant::knobs(
                "expanded",
                KnobOverrides::new()
                    .bool_("expanded", true)
                    .text("content", "Now visible because the section is expanded."),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let title = knobs.text("title").get();
        let body = knobs.text("content").get();
        // The accordion's `expanded` Signal IS the bool knob — clicking
        // the header in the canvas mutates the signal, the inspector
        // toggle reflects it.
        let expanded = knobs.bool_("expanded");
        Box::new(Accordion::new(lit!(title), expanded).content(sample_text(&body)))
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-base/src/accordion.rs", Accordion);

// ---------------------------------------------------------------------------
// MenuList
// ---------------------------------------------------------------------------

impl WidgetCatalog for MenuList {
    fn id() -> &'static str {
        "menu_list"
    }
    fn group() -> &'static str {
        "Menus"
    }
    fn display_name() -> &'static str {
        "MenuList"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_default() -> Box<dyn Widget> {
            Box::new(
                MenuList::new()
                    .item(MenuItem::new(lit!("New")))
                    .item(MenuItem::new(lit!("Open…")))
                    .item(MenuItem::new(lit!("Save")))
                    .item(MenuItem::new(lit!("Save As…")))
                    .item(MenuItem::new(lit!("Close"))),
            )
        }
        vec![PreviewVariant::scenario("default", build_default)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-base/src/menu_list.rs", MenuList);

// ---------------------------------------------------------------------------
// ScrollArea
// ---------------------------------------------------------------------------

impl WidgetCatalog for ScrollArea {
    fn id() -> &'static str {
        "scroll_area"
    }
    fn group() -> &'static str {
        "Data"
    }
    fn display_name() -> &'static str {
        "ScrollArea"
    }
    fn variants() -> Vec<PreviewVariant> {
        fn build_long_content() -> Box<dyn Widget> {
            let mut col = VStack::new().spacing(4.0);
            for i in 1..=40 {
                col = col.child(
                    Padding::symmetric(4.0, 8.0).child(
                        TextWidget::new(lit!(format!("Row {}", i)))
                            .style(TextStyleRole::Body)
                            .color(TextRole::Primary),
                    ),
                );
            }
            Box::new(
                FixedSize::new()
                    .width(280.0_f32)
                    .height(180.0_f32)
                    .child(ScrollArea::new().child(col)),
            )
        }
        vec![PreviewVariant::scenario("long-content", build_long_content)]
    }
    fn build(variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        scenario_for::<Self>(variant)
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::scroll_area())
    }
    fn category() -> WidgetCategory {
        WidgetCategory::ContainerA
    }
    fn build_with_children(
        _variant: &str,
        _knobs: &KnobValues,
        children: Vec<SlottedChild>,
    ) -> Box<dyn Widget> {
        match children.into_iter().next() {
            Some(c) => Box::new(ScrollArea::from_id(c.id)),
            None => Box::new(ScrollArea::new()),
        }
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-base/src/scroll_area.rs", ScrollArea);

// =========================================================================
// Helpers
// =========================================================================

/// Resolve a variant name to its scenario builder result. Used by
/// every Tier B/C `build(...)` method whose variants are all
/// `Scenario`-shaped — saves ~6 lines per impl. Falls back to the
/// first declared variant when `name` is unknown.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn scenario_for<W: WidgetCatalog>(name: &str) -> Box<dyn Widget> {
    let variants = W::variants();
    let chosen = variants
        .iter()
        .find(|v| v.name() == name)
        .or_else(|| variants.first());
    match chosen {
        Some(PreviewVariant::Scenario { builder, .. }) => builder(),
        _ => Box::new(
            TextWidget::new(lit!(format!("(no scenario for variant '{}')", name)))
                .style(TextStyleRole::Small)
                .color(TextRole::Secondary),
        ),
    }
}

/// Keeps this module, and so its `inventory` submissions, in every binary that
/// calls it: `teksilo_widgets::link_preview_catalog` does, for the previewer.
/// A linker drops an object file of a library that nothing references, and
/// the submissions are only referenced by the registry that iterates them.
// Used by teksilo-widgets.
#[doc(hidden)]
#[inline(never)]
pub fn __preview_anchor() {
    std::hint::black_box(());
}

/// The sample action buttons (Cancel, Save) shown in the footer of the Card
/// entry's `with-footer` variant. They are built by the crate that owns
/// `Button`, which is above this one, so it submits the builder here:
/// `inventory::submit! { SampleActions(|| vec![...]) }`.
// Used by teksilo-widgets.
#[doc(hidden)]
pub struct SampleActions(pub fn() -> Vec<Box<dyn Widget>>);

inventory::collect!(SampleActions);

/// The submitted [`SampleActions`], or two plain labels when no crate
/// submitted any (a binary that links this crate's catalog alone).
fn sample_actions() -> Vec<Box<dyn Widget>> {
    match inventory::iter::<SampleActions>().next() {
        Some(actions) => (actions.0)(),
        None => vec![
            Box::new(sample_text("Cancel")),
            Box::new(sample_text("Save")),
        ],
    }
}
