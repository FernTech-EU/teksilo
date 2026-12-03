// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Center — a single-child wrapper that centers its child within the available
//! space.
//!
//! On a **bounded axis** (the parent proposes an exact size), `Center` fills
//! that dimension and places the child in the middle. On an **unbounded axis**
//! (the parent leaves it open, as a stack does on its main axis), `Center`
//! shrink-wraps to the child's natural size rather than collapsing to zero —
//! this prevents the child from overflowing a prior sibling. `Center` always
//! reports `flex = 0`, so it never claims slack from a stack's distribution
//! pass; to center content *within leftover space*, wrap it in an `Expand`:
//! `Expand::horizontal().child(Center::new().child(w))`.
//!
//! The child is measured **under the constraint `Center` received** (a
//! loose-but-bounded proposal, like Flutter's `Center`): rigid children keep
//! their natural size and are centered, while adaptive children respond to
//! the bound — an ellipsis `TextWidget` truncates at the slot width instead
//! of overflowing symmetrically, and wrapping text reports its real wrapped
//! height.
//!
//! ## When to use
//!
//! - Center a small widget inside a bounded slot (e.g., an icon in a fixed
//!   square cell).
//! - Shrink-wrap and center an element inside a layout that provides an exact
//!   proposal in both axes.
//!
//! For claiming *all* remaining stack space and then centering within it, use
//! [`Expand`](crate::primitives::Expand) wrapping `Center` instead.
//!
//! ```rust
//! # extern crate teksilo_widgets_base as teksilo_widgets;
//! # use teksilo_widgets::primitives::{Center, RectWidget};
//! // Center a rect in the full slot provided by its parent
//! let _centered = Center::new().child(RectWidget::new());
//! ```

use teksilo_canvas::{Point, Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::widget::{LayoutContext, PaintContext, PendingChild, Widget, WidgetPlacement};
use teksilo_core::widget_id::WidgetId;

/// Centers a single child within the space this widget is **given**.
///
/// Sizing follows the incoming constraint, per axis: `Center` **fills a
/// bounded axis** (the tree root, or inside an `Expand` / wrapper that
/// proposes exact bounds) and **shrink-wraps to the child on an unbounded
/// axis**. So a bare `Center` does *not* claim slack inside an `HStack` /
/// `VStack` — those leave their main axis open, and `Center` sizes to its
/// child there (like Flutter's `Center` / `Align`, or Compose's `Box`),
/// rather than collapsing to zero and letting the child overflow.
///
/// Centering and *expanding* are separate concerns: `Center` reports
/// `flex = 0` and is a pure alignment wrapper, never a space-claiming one. To
/// center a child *within the leftover space* of a stack, give it flex with
/// `Expand` — `Expand::horizontal { Center { child } }` (the analogue of
/// Flutter's `Expanded(child: Center(...))`).
#[derive(Debug)]
pub struct Center {
    child_id: Option<WidgetId>,
    pending_child: Option<PendingChild>,
}

impl Center {
    /// Create a new `Center` with no child attached.
    pub fn new() -> Self {
        Self {
            child_id: None,
            pending_child: None,
        }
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
}

impl Default for Center {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Center {
    fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
        if let Some(pending) = self.pending_child.take() {
            self.child_id = Some(match pending {
                PendingChild::Id(id) => id,
                PendingChild::Deferred(w) => ctx.add_boxed(w),
            });
        }
        self.child_id.into_iter().collect()
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        // Fill a bounded axis; shrink-wrap to the child on an unbounded one.
        // A stack leaves its main axis open (`None`) when querying children, so
        // resolving that to `0` (the old behavior) made `Center` collapse to
        // zero width/height there and its child overflowed. Sizing to the child
        // instead keeps `Center` a well-behaved, non-greedy alignment wrapper
        // (`flex = 0`): it occupies its child on the open axis and fills only
        // axes the parent actually bounded.
        //
        // The child is measured at the *incoming* proposal, not `unspecified()`,
        // so a bounded axis reaches it (Flutter's loose-but-bounded constraint):
        // an ellipsis `TextWidget` caps itself at the offered width instead of
        // reporting its full untruncated line, and a wrapping child measured
        // under a bounded width reports its real wrapped height on the open
        // axis (height-for-width) rather than a one-line lie.
        let child = self
            .child_id
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or(Size::ZERO);
        Size::new(
            proposal.width.unwrap_or(child.width),
            proposal.height.unwrap_or(child.height),
        )
        .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        ctx: &LayoutContext,
    ) {
        // Offer the resolved bounds so adaptive children (ellipsis text,
        // wrapping paragraphs) cap themselves at the slot instead of taking
        // their unbounded natural size and overflowing symmetrically around
        // the center. Rigid children ignore the proposal and are centered at
        // their natural size, exactly as before.
        let child_proposal = SizeProposal::exact(bounds.width, bounds.height);
        for child in children.iter_mut() {
            let child_size = ctx
                .child_size(child.id, child_proposal)
                .unwrap_or(bounds.size());
            let dx = (bounds.width - child_size.width) / 2.0;
            let dy = (bounds.height - child_size.height) / 2.0;
            child.origin = Point::new(bounds.x + dx, bounds.y + dy);
            child.size = child_size;
        }
    }

    fn paint(&self, _bounds: Rect, _canvas: &mut teksilo_canvas::Canvas, _ctx: &PaintContext) {}

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_role(teksilo_core::accesskit::Role::GenericContainer);
    }

    fn children(&self) -> Vec<WidgetId> {
        self.child_id.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_canvas::Size;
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
    fn centers_child() {
        let mut tree = WidgetTree::new();
        let child = tree.add(FixedLeaf(40.0, 20.0));
        let _center = tree.add(Center::new().child(child));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let cb = tree.bounds(child);
        assert!((cb.x - 80.0).abs() < 0.01); // (200-40)/2
        assert!((cb.y - 40.0).abs() < 0.01); // (100-20)/2
    }

    #[test]
    fn claims_full_space() {
        let mut tree = WidgetTree::new();
        let child = tree.add(FixedLeaf(40.0, 20.0));
        let center = tree.add(Center::new().child(child));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let cb = tree.bounds(center);
        assert!((cb.width - 200.0).abs() < 0.01);
        assert!((cb.height - 100.0).abs() < 0.01);
    }

    /// A leaf that caps itself at the proposed width — the shape of an
    /// ellipsis `TextWidget` (`min(natural, proposal)`).
    #[derive(Debug)]
    struct AdaptiveLeaf {
        natural_width: f32,
        height: f32,
    }
    impl Widget for AdaptiveLeaf {
        fn layout_response(
            &self,
            proposal: SizeProposal,
            _ctx: &LayoutContext,
        ) -> teksilo_core::widget::LayoutResponse {
            let w = match proposal.width {
                Some(max) => self.natural_width.min(max),
                None => self.natural_width,
            };
            Size::new(w, self.height).into()
        }
    }

    /// Regression: `Center` must offer its bounds to the child so an
    /// adaptive child (ellipsis text) caps itself at the slot instead of
    /// being placed at its unbounded natural size, overflowing on both
    /// sides of the center. This is what lets a `single_line()` placeholder
    /// truncate with a trailing "…" inside a narrow field.
    #[test]
    fn caps_adaptive_child_at_bounds() {
        let mut tree = WidgetTree::new();
        let child = tree.add(AdaptiveLeaf {
            natural_width: 300.0,
            height: 16.0,
        });
        let _center = tree.add(Center::new().child(child));
        tree.layout(SizeProposal::exact(100.0, 40.0));

        let cb = tree.bounds(child);
        assert!(
            (cb.width - 100.0).abs() < 0.01,
            "adaptive child must be capped at Center's width (100), got {}",
            cb.width
        );
        assert!((cb.x - 0.0).abs() < 0.01, "capped child fills, x = 0");
        assert!((cb.y - 12.0).abs() < 0.01, "still vertically centered");

        // A child narrower than the slot stays centered at its natural size.
        let mut t2 = WidgetTree::new();
        let small = t2.add(AdaptiveLeaf {
            natural_width: 40.0,
            height: 16.0,
        });
        let _c2 = t2.add(Center::new().child(small));
        t2.layout(SizeProposal::exact(100.0, 40.0));
        let sb = t2.bounds(small);
        assert!((sb.width - 40.0).abs() < 0.01);
        assert!((sb.x - 30.0).abs() < 0.01, "(100-40)/2");
    }

    /// Regression: a bare `Center` inside an `HStack` must **shrink-wrap its
    /// child**, not collapse to zero width and let the child overflow left over
    /// a prior sibling. (Old `proposal.resolve(0,0)` yielded width 0, so the
    /// child was "centered" around x=0 and overlapped the logo.) Also asserts
    /// the conventional escape — `Expand { Center { .. } }` — claims the slack
    /// and centers within it.
    #[test]
    fn center_in_hstack_shrink_wraps_child_without_overflow() {
        use crate::primitives::{Expand, HStack};

        // Bare Center: HStack { Fixed(50), Center { Fixed(40) } } in 300px.
        let mut tree = WidgetTree::new();
        let logo = tree.add(FixedLeaf(50.0, 20.0));
        let title = tree.add(FixedLeaf(40.0, 20.0));
        let center = tree.add(Center::new().child(title));
        let _row = tree.add(HStack::new().child(logo).child(center));
        tree.layout(SizeProposal::exact(300.0, 20.0));

        assert!(
            (tree.bounds(center).width - 40.0).abs() < 0.01,
            "Center should shrink-wrap its child (40), got {}",
            tree.bounds(center).width
        );
        let logo_right = tree.bounds(logo).x + tree.bounds(logo).width;
        assert!(
            tree.bounds(title).x >= logo_right - 0.01,
            "title must not overflow left over the logo: title.x={}, logo right={}",
            tree.bounds(title).x,
            logo_right
        );

        // Conventional fill+center: Expand claims the 250 slack, Center fills it
        // and centers the 40px title → title.x = 50 + (250-40)/2 = 155.
        let mut t2 = WidgetTree::new();
        let logo2 = t2.add(FixedLeaf(50.0, 20.0));
        let title2 = t2.add(FixedLeaf(40.0, 20.0));
        let center2 = t2.add(Center::new().child(title2));
        let exp = t2.add(Expand::horizontal().child(center2));
        let _row2 = t2.add(HStack::new().child(logo2).child(exp));
        t2.layout(SizeProposal::exact(300.0, 20.0));

        assert!(
            (t2.bounds(exp).width - 250.0).abs() < 0.01,
            "Expand should claim the slack (250), got {}",
            t2.bounds(exp).width
        );
        assert!(
            (t2.bounds(title2).x - 155.0).abs() < 0.5,
            "title should be centered in the remaining space (~155), got {}",
            t2.bounds(title2).x
        );
    }
}
