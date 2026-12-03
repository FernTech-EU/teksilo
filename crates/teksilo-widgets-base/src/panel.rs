// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Panel — a themed single-child container that provides a background, border,
//! corner radius, and padding.
//!
//! The equivalent of Qt's `QFrame`: a visual wrapper whose chrome comes from
//! the active [`PanelStyle`](teksilo_core::styles::PanelStyle) trait
//! implementation. The IntUI default (`RecipePanelStyle`) honours four
//! [`PanelVariant`] presets (Plain /
//! Sunken / Raised / Highlighted) while still accepting per-call overrides
//! for background, border colour/width, corner radius, and padding. Apps
//! requiring a custom surface (frosted glass, brutalist frame) supply their
//! own `impl PanelStyle` per-call (`.style(...)`) or theme-wide via
//! `theme.style_slots.panel`.
//!
//! ## Accessibility
//!
//! Emits `Role::Group` by default. Call `.a11y_presentational()` to suppress
//! the group node when the panel is purely decorative (e.g. a toolbar
//! background that should not introduce a spurious container in the AT tree).
//! Either way the content is reachable: a presentational panel drops its own
//! node and keeps its children.
//!
//! ```rust
//! # extern crate teksilo_widgets_base as teksilo_widgets;
//! # use teksilo_widgets::panel::Panel;
//! # use teksilo_widgets::primitives::TextWidget;
//! # use teksilo_i18n::lit;
//! let _w = Panel::new()
//!     .padding(12.0)
//!     .child(TextWidget::new(lit!("Content")));
//! ```

use std::rc::Rc;

use teksilo_canvas::{Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::color_prop::ColorProp;
use teksilo_core::signal::Prop;
use teksilo_core::styles::{PanelStyleConfig, PanelVariant, SharedPanelStyle};
use teksilo_core::widget::{LayoutContext, PendingChild, Widget, WidgetPlacement};
use teksilo_core::widget_id::WidgetId;
#[cfg(test)]
use teksilo_tokens::Color;

/// A themed container with background, border, corner radius, and padding.
pub struct Panel {
    child_id: Option<WidgetId>,
    pending_child: Option<PendingChild>,
    background: Option<ColorProp>,
    border_color: Option<ColorProp>,
    border_width: Option<Prop<f32>>,
    corner_radius: Option<Prop<f32>>,
    padding: Option<Prop<f32>>,
    variant: PanelVariant,
    style_override: Option<SharedPanelStyle>,
    root_child_id: Option<WidgetId>,
    a11y_presentational: bool,
}

impl std::fmt::Debug for Panel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Panel")
            .field("variant", &self.variant)
            .field("a11y_presentational", &self.a11y_presentational)
            .finish()
    }
}

impl Panel {
    /// Construct a panel with default theme values (Plain variant, no manual overrides).
    pub fn new() -> Self {
        Self {
            child_id: None,
            pending_child: None,
            background: None,
            border_color: None,
            border_width: None,
            corner_radius: None,
            padding: None,
            variant: PanelVariant::default(),
            style_override: None,
            root_child_id: None,
            a11y_presentational: false,
        }
    }

    /// Pick the design-language variant. Default `Plain`. The active
    /// `PanelStyle` decides what each variant means visually (the
    /// IntUI default maps Plain → `surface_main`, Sunken →
    /// `surface_sunken`, Raised → `surface_raised`, Highlighted →
    /// `accent_subtle_bg`, with matching border defaults).
    pub fn variant(mut self, variant: PanelVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Per-call style override. Replaces the theme-wide default
    /// `PanelStyle` for just this Panel instance — same role as
    /// `Button::style(...)`. Manual overrides (`background`,
    /// `border_color`, etc.) are still passed to the style via
    /// `PanelStyleConfig`; custom styles are free to honour or ignore
    /// them.
    pub fn style(mut self, style: impl teksilo_core::styles::PanelStyle) -> Self {
        self.style_override = Some(Rc::new(style));
        self
    }

    /// Mark the panel as presentational for assistive tech: the panel's
    /// own node becomes a bare `GenericContainer`, which the platform
    /// adapters drop, so its wrapping chrome (background, border,
    /// padding) doesn't introduce a spurious `Group` node between an
    /// outer widget (Toolbar, StatusBar, etc.) and the real content.
    /// The children stay in the tree, promoted to the panel's parent.
    pub fn a11y_presentational(mut self) -> Self {
        self.a11y_presentational = true;
        self
    }

    /// Set an inline child widget (deferred insertion).
    pub fn child(mut self, widget: impl teksilo_core::IntoTeksiChild) -> Self {
        self.pending_child = Some(teksilo_core::IntoTeksiChild::into_pending(widget));
        self
    }
    /// Attach `widget` when it is `Some`, and do nothing when it is `None`.
    ///
    /// The conditional-child form. `teksu!`'s `if` without an `else` lowers to
    /// this, and it is what `cond.then(|| w)` is for in a builder chain. `None`
    /// adds no arena node, so nothing is laid out, painted, or published to the
    /// accessibility tree, and a stack applies no spacing around it.
    pub fn child_opt(self, widget: Option<impl teksilo_core::IntoTeksiChild>) -> Self {
        match widget {
            Some(w) => self.child(w),
            None => self,
        }
    }

    /// Override the background. Accepts `Color`, a [`SurfaceRole`](teksilo_tokens::SurfaceRole),
    /// or a `Signal<Color>`. Default (unset) is `SurfaceRole::Main`.
    pub fn background(mut self, color: impl Into<ColorProp>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Override the border color. Accepts `Color`, a [`BorderRole`](teksilo_tokens::BorderRole),
    /// or a `Signal<Color>`. Default (unset) is `BorderRole::Default`.
    pub fn border_color(mut self, color: impl Into<ColorProp>) -> Self {
        self.border_color = Some(color.into());
        self
    }

    /// Override the border width (default: the active `PanelStyle` recipe's own
    /// border width — `RecipePanelStyle` uses 1 dp).
    /// Accepts a static `f32` or a reactive `Signal<f32>`.
    pub fn border_width(mut self, width: impl Into<Prop<f32>>) -> Self {
        self.border_width = Some(width.into());
        self
    }

    /// Override the corner radius (default: theme `radius_popup`).
    /// Accepts a static `f32` or a reactive `Signal<f32>`.
    pub fn corner_radius(mut self, radius: impl Into<Prop<f32>>) -> Self {
        self.corner_radius = Some(radius.into());
        self
    }

    /// Override the padding (default: the active `PanelStyle` recipe's own
    /// padding — `RecipePanelStyle`'s 12 dp, density-scaled).
    /// Accepts a static `f32` or a reactive `Signal<f32>`.
    pub fn padding(mut self, padding: impl Into<Prop<f32>>) -> Self {
        self.padding = Some(padding.into());
        self
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Panel {
    fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
        if let Some(pending) = self.pending_child.take() {
            self.child_id = Some(match pending {
                PendingChild::Id(id) => id,
                PendingChild::Deferred(w) => ctx.add_boxed(w),
            });
        }
        let content = match self.child_id {
            Some(id) => id,
            // Headless / empty panel — emit a zero-size placeholder so
            // the style still has a `content: WidgetId` to wrap.
            None => ctx.add(crate::primitives::FixedSize::new().width(0.0).height(0.0)),
        };

        let style: SharedPanelStyle = self
            .style_override
            .clone()
            .or_else(|| ctx.theme().style_slots.panel.clone())
            .unwrap_or_else(|| {
                Rc::new(crate::styles::RecipePanelStyle::for_tokens(
                    &ctx.theme().input,
                ))
            });
        let cfg = PanelStyleConfig {
            content,
            variant: self.variant,
            background_override: self.background.clone(),
            border_color_override: self.border_color.clone(),
            border_width_override: self.border_width.clone(),
            corner_radius_override: self.corner_radius.clone(),
            padding_override: self.padding.clone(),
        };
        let root_id = style.make_body(&cfg, ctx);
        self.root_child_id = Some(root_id);
        vec![root_id]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        if let Some(root) = self.root_child_id
            && let Some(size) = ctx.child_size(root, proposal)
        {
            return (size).into();
        }
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = teksilo_canvas::Point::new(bounds.x, bounds.y);
            child.size = Size::new(bounds.width, bounds.height);
        }
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        if self.a11y_presentational {
            // Dropped by the walker and by every adapter, children kept.
            // Not `set_hidden()`, which an adapter reads as hiding the whole
            // subtree: every toolbar and status bar item went with it.
            builder.set_role(teksilo_core::accesskit::Role::GenericContainer);
            return;
        }
        builder.set_role(teksilo_core::accesskit::Role::Group);
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root_child_id.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_core::widget_tree::WidgetTree;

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

    #[test]
    fn panel_adds_padding_to_child_size() {
        let theme = teksilo_core::presets::intui::light();
        let mut tree = WidgetTree::new().with_theme(theme.clone());
        let child = tree.add(FixedLeaf(80.0, 40.0));
        let panel = tree.add(Panel::new().padding(10.0).child(child));
        tree.layout(SizeProposal::unspecified());

        let pb = tree.bounds(panel);
        assert!((pb.width - 100.0).abs() < 0.01); // 80 + 10*2
        assert!((pb.height - 60.0).abs() < 0.01); // 40 + 10*2
    }

    #[test]
    fn panel_child_positioned_with_padding() {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let child = tree.add(FixedLeaf(80.0, 40.0));
        let _panel = tree.add(Panel::new().padding(12.0).child(child));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let cb = tree.bounds(child);
        assert!((cb.x - 12.0).abs() < 0.01);
        assert!((cb.y - 12.0).abs() < 0.01);
    }

    #[test]
    fn panel_paints_background() {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let child = tree.add(FixedLeaf(50.0, 30.0));
        let _panel = tree.add(
            Panel::new()
                .background(Color::RED)
                .corner_radius(8.0)
                .child(child),
        );
        tree.layout(SizeProposal::exact(200.0, 100.0));
        let frame = tree.render();
        assert!(
            !frame.shapes.is_empty(),
            "panel should render a background shape"
        );
    }
}
