// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A minimal focusable leaf, for tests that only need something to take focus.

use teksilo_canvas::{Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::accesskit::{Action, Role};
use teksilo_core::build_context::BuildContext;
use teksilo_core::widget::{LayoutContext, LayoutResponse, Widget};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;

/// A leaf that takes keyboard focus and does nothing else.
///
/// It is a Tab stop, advertises `Focus`, and reads to an assistive technology
/// as a button called `label`, so a reader's "focus moved to ..." can name it.
/// It paints nothing and ignores activation. Use it where a test needs a
/// neighbour for the focus to come from or go to, instead of a real `Button`.
#[derive(Debug, Clone)]
pub struct FocusSink {
    label: String,
    size: Size,
}

impl FocusSink {
    /// A sink named `label`, 80 by 24 logical pixels.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: Size::new(80.0, 24.0),
        }
    }

    /// The size the sink asks for.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }
}

impl Widget for FocusSink {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        ctx.apply_self_handlers(HandlerSet::new().focusable(true));
        Vec::new()
    }

    fn layout_response(&self, _proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        self.size.into()
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_role(Role::Button);
        builder.set_name(self.label.clone());
        builder.add_action(Action::Focus);
    }
}
