// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! RotatedLabel: a single-line label painted rotated 90° for horizontal
//! (vertical-strip) ToolBox headers. The footprint is the label's natural
//! size with width/height swapped; the label glyphs are rotated via a
//! transform scope while the header rect itself stays axis-aligned, so
//! hit-testing / layout / drag all work in normal coordinates.

use std::cell::Cell;

use teksilo_canvas::{Point, Rect, Size, SizeProposal, Transform2D};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::build_context::BuildContext;
use teksilo_core::color_prop::{ColorProp, TextStyleProp};
use teksilo_core::signal::Signal;
use teksilo_core::widget::{LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_id::WidgetId;
use teksilo_i18n::LocalizedString;
use teksilo_tokens::TextStyleRole;

use crate::primitives::TextWidget;

/// `T(pivot) · R(theta) · T(-pivot)` — rotation about a world-space pivot.
fn pivoted_rotation(pivot: Point, theta: f32) -> Transform2D {
    let (s, c) = theta.sin_cos();
    Transform2D {
        m: [
            c,
            s,
            -s,
            c,
            pivot.x * (1.0 - c) + pivot.y * s,
            pivot.y * (1.0 - c) - pivot.x * s,
        ],
    }
}

#[derive(Debug)]
// Used by teksilo-widgets.
#[doc(hidden)]
pub struct RotatedLabel {
    label: LocalizedString,
    color: ColorProp,
    style: TextStyleProp,
    child_id: Option<WidgetId>,
    natural: Cell<Size>,
    transform_signal: Option<Signal<Transform2D>>,
}

impl RotatedLabel {
    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn new(label: LocalizedString, color: impl Into<ColorProp>) -> Self {
        Self {
            label,
            color: color.into(),
            style: TextStyleRole::Body.into(),
            child_id: None,
            natural: Cell::new(Size::ZERO),
            transform_signal: None,
        }
    }

    /// Override the rotated label's text style (defaults to
    /// [`TextStyleRole::Body`]).
    pub(crate) fn style(mut self, style: impl Into<TextStyleProp>) -> Self {
        self.style = style.into();
        self
    }
}

impl Widget for RotatedLabel {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let child = ctx.add(
            TextWidget::new(self.label.clone())
                .color(self.color.clone())
                .style(self.style.clone())
                .single_line()
                .a11y_hidden(),
        );
        self.child_id = Some(child);
        let t = ctx.signal(Transform2D::IDENTITY);
        ctx.set_transform(ctx.self_id(), t.clone());
        self.transform_signal = Some(t);
        vec![child]
    }

    fn layout_response(
        &self,
        _proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        // Measure the label at its single-line intrinsic size, then swap
        // width/height for the rotated footprint.
        let natural = self
            .child_id
            .and_then(|id| {
                ctx.child_size(
                    id,
                    SizeProposal {
                        width: None,
                        height: None,
                    },
                )
            })
            .unwrap_or(Size::ZERO);
        self.natural.set(natural);
        Size::new(natural.height, natural.width).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        let natural = self.natural.get();
        // Centre the (un-rotated) child on the slot centre; a 90° rotation
        // about that centre maps its W×H onto the slot's H×W exactly.
        let cx = bounds.x + bounds.width * 0.5;
        let cy = bounds.y + bounds.height * 0.5;
        let origin = Point::new(cx - natural.width * 0.5, cy - natural.height * 0.5);
        for child in children.iter_mut() {
            child.origin = origin;
            child.size = natural;
        }
        if let Some(t) = &self.transform_signal {
            // -90°: text reads bottom-to-top (the desktop convention for a
            // leading-edge vertical tab/strip).
            t.set(pivoted_rotation(
                Point::new(cx, cy),
                -std::f32::consts::FRAC_PI_2,
            ));
        }
    }

    fn clips_children(&self) -> bool {
        false
    }

    fn accessibility(&self, _builder: &mut AccessNodeBuilder) {
        // The header node carries the accessible name; the rotated label
        // is decorative chrome.
    }

    fn children(&self) -> Vec<WidgetId> {
        self.child_id.into_iter().collect()
    }
}
