// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! GroupHeader — a horizontal section header: label followed by a trailing
//! rule line that fills the remaining width.
//!
//! Used to segment settings pages, preference sheets, and forms into labelled
//! regions without the heavier chrome of a [`GroupBox`](crate::group_box::GroupBox).
//! Int UI and Jewel use this pattern as a lightweight "soft divider with a
//! caption" between groups of related controls.
//!
//! ```rust
//! # extern crate teksilo_widgets_containers as teksilo_widgets;
//! # use teksilo_widgets::group_header::GroupHeader;
//! # use teksilo_i18n::lit;
//! let _w = GroupHeader::new(lit!("Appearance"));
//! ```
//!
//! Trivially composed from existing primitives:
//! `HStack → TextWidget + Expand(Divider)`.

use teksilo_canvas::{Rect, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::accessibility::text_runs::{TextGeometryHandle, TextRunSource, push_text_runs};
use teksilo_core::build_context::BuildContext;
use teksilo_core::color_prop::{ColorProp, TextStyleProp};
use teksilo_core::widget::{LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_id::WidgetId;
use teksilo_tokens::{TextRole, TextStyleRole};

use crate::primitives::{Divider, Expand, HStack, TextWidget};
use teksilo_i18n::LocalizedString;

/// A labelled section header with a trailing rule line.
pub struct GroupHeader {
    label: LocalizedString,
    /// Optional text-style override for the label. Defaults to
    /// [`TextStyleRole::Body`] — IntelliJ/Jewel group headers render at
    /// normal body size, not as a smaller caption. Accepts a static
    /// [`TextStyle`](teksilo_tokens::TextStyle) or a
    /// [`TextStyleRole`], so the default
    /// (and any role override) tracks runtime theme changes.
    style: Option<TextStyleProp>,
    /// Optional label-color override. Defaults to [`TextRole::Primary`]
    /// (no dimming). Accepts any `impl Into<ColorProp>` — a literal
    /// `Color`, a text/surface role, or a `Signal<Color>` — so accent
    /// headers track runtime theme changes.
    color: Option<ColorProp>,
    /// Horizontal gap between the label and the rule line.
    gap: f32,
    // Build state
    root_child_id: Option<WidgetId>,
    /// What the hidden caption last measured. The header owns its
    /// accessible name, so it also owns the text runs behind it; the label
    /// lends its layout through this handle. Empty until the label has been
    /// placed.
    label_geometry: Option<TextGeometryHandle>,
}

impl GroupHeader {
    /// Create a section header with the given `label`.
    pub fn new(label: impl Into<LocalizedString>) -> Self {
        let ls: LocalizedString = label.into();
        Self {
            label: ls,
            style: None,
            color: None,
            gap: 8.0,
            root_child_id: None,
            label_geometry: None,
        }
    }

    /// Override the label's text style (font, size, weight, …). Accepts a
    /// static [`TextStyle`](teksilo_tokens::TextStyle) or a
    /// [`TextStyleRole`].
    pub fn style(mut self, style: impl Into<TextStyleProp>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Override the label's color. Useful when a consumer wants to
    /// emphasise a header with an accent. Accepts a literal `Color`, a
    /// `TextRole`/`SurfaceRole`, or a `Signal<Color>`.
    pub fn color(mut self, color: impl Into<ColorProp>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Horizontal gap between the label and the rule line. Defaults to 8 dp.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

impl std::fmt::Debug for GroupHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupHeader")
            .field("label", &self.label)
            .field("gap", &self.gap)
            .finish()
    }
}

impl Widget for GroupHeader {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        // Default to the Body text role and the Primary text color role so
        // both the default and any caller override resolve at paint/layout
        // time and track runtime theme changes.
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| TextStyleRole::Body.into());
        let color = self
            .color
            .clone()
            .unwrap_or_else(|| TextRole::Primary.into());

        let label = TextWidget::new(self.label.clone())
            .style(style)
            .color(color)
            .single_line()
            .a11y_hidden();
        self.label_geometry = Some(label.geometry_handle());
        let label_id = ctx.add(label);

        // Fill the remaining horizontal space with a horizontal Divider.
        // `Expand::horizontal()` defaults to flex=1, claiming leftover slack
        // from the parent HStack and stretching the divider to its bounds.
        let rule_id = ctx.add(Expand::horizontal().child(Divider::horizontal()));

        let row_id = ctx.add(
            HStack::new()
                .spacing(self.gap)
                .child(label_id)
                .child(rule_id),
        );
        self.root_child_id = Some(row_id);

        vec![row_id]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        match self.root_child_id {
            Some(id) => ctx
                .child_size(id, proposal)
                .unwrap_or_else(|| proposal.resolve(0.0, 0.0)),
            None => proposal.resolve(0.0, 0.0),
        }
        .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        // A GroupHeader is a section caption: it names the region that
        // follows it without consuming focus or firing actions. `Label`
        // is the closest accesskit role — screen readers read it as a
        // non-interactive caption.
        builder.set_role(teksilo_core::accesskit::Role::Label);

        // The header owns the accessible name, so its caption is hidden
        // from AT — which would leave the text announceable but not
        // reviewable, since `supports_text_ranges` needs `Role::TextRun`
        // children. Borrowing the hidden caption's layout puts them on this
        // node instead, one level up from where they were measured.
        //
        // Those rects are in window space, which is sound only while the
        // caption sits rigidly inside the header: `place_children` gives
        // the row the header's own bounds on every pass, and the row places
        // the caption at its leading edge. A composite that positioned its
        // donor independently would have to register local rects instead.
        let unplaced;
        let source = match self
            .label_geometry
            .as_ref()
            .and_then(|handle| TextRunSource::from_handle(handle, 0))
        {
            Some(source) => source,
            // Never placed — a name probe, or a tree asked for its
            // accessibility before its first layout.
            None => {
                unplaced = self.label.resolve_now();
                TextRunSource::flat(&unplaced, 0)
            }
        };
        let emission = push_text_runs(builder, None, &source);
        // The name must be byte-identical to the runs' concatenation: the
        // consumer derives the document text from the runs, and every
        // divergence is a place where what a reader reviews and what it
        // announces disagree.
        builder.set_name(&emission.value);
    }

    fn children(&self) -> Vec<WidgetId> {
        match self.root_child_id {
            Some(id) => vec![id],
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_core::widget_tree::WidgetTree;
    use teksilo_i18n::lit;

    #[test]
    fn builds_and_lays_out_with_proposed_width() {
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let header = tree.add(GroupHeader::new(lit!("Appearance")));
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: None,
        });
        let b = tree.bounds(header);
        // Header claims the full proposed width (label + spacer + rule).
        assert!(
            (b.width - 400.0).abs() < 0.01,
            "expected header width 400, got {}",
            b.width
        );
        // Height is driven by the label (single line of `small` text),
        // which is taller than the 1 dp divider, so the HStack height
        // equals the label height — strictly positive.
        assert!(b.height > 0.0);
    }

    #[test]
    fn rule_line_absorbs_remaining_width() {
        // The header's root HStack child is `[label, expand(divider)]`.
        // Walk the tree to the Expand and verify its bounds consume the
        // remaining width, not the natural 0-width of a bare Divider.
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let header = tree.add(GroupHeader::new(lit!("X")));
        tree.layout(SizeProposal {
            width: Some(300.0),
            height: None,
        });

        // Collect descendants and find the Divider (role=Splitter).
        let mut queue = vec![header];
        let mut divider_bounds = None;
        while let Some(id) = queue.pop() {
            let info = tree.accessibility_node(id);
            if info.role() == teksilo_core::accesskit::Role::Splitter {
                divider_bounds = Some(tree.bounds(id));
                break;
            }
            queue.extend(tree.children(id));
        }
        let db = divider_bounds.expect("GroupHeader should contain a Divider");
        // The divider should be substantially wider than zero — it fills
        // whatever the label didn't claim.
        assert!(
            db.width > 100.0,
            "rule line should absorb remaining width (got {})",
            db.width
        );
    }

    /// A tree whose text is measured, so the runs carry real extents
    /// rather than the degenerate boxes an unmeasured caption falls back
    /// to.
    fn measured_tree() -> WidgetTree {
        WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light())
            .with_text_backend(std::rc::Rc::new(std::cell::RefCell::new(
                teksilo_canvas::MockTextBackend::new(),
            )))
    }

    /// The `Role::TextRun` children one node published, in tree order.
    fn run_values(
        update: &teksilo_core::accesskit::TreeUpdate,
        owner: WidgetId,
    ) -> Vec<(String, teksilo_core::accesskit::Rect)> {
        let node_id = teksilo_core::accessibility::widget_id_to_node_id(owner);
        let node = update
            .nodes
            .iter()
            .find(|(id, _)| *id == node_id)
            .map(|(_, node)| node)
            .expect("the header is absent from the emitted tree");
        node.children()
            .iter()
            .filter_map(|child| update.nodes.iter().find(|(id, _)| id == child))
            .filter(|(_, node)| node.role() == teksilo_core::accesskit::Role::TextRun)
            .map(|(_, node)| {
                (
                    node.value().unwrap_or_default().to_string(),
                    node.bounds().expect("a run without bounds"),
                )
            })
            .collect()
    }

    #[test]
    fn accessibility_role_and_name() {
        let mut tree = measured_tree();
        let header = tree.add(GroupHeader::new(lit!("Appearance")));
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: None,
        });
        let info = tree.accessibility_node(header);
        assert_eq!(info.role(), teksilo_core::accesskit::Role::Label);
        assert_eq!(info.name(), Some("Appearance"));

        // The caption is hidden from AT, so without borrowed runs the
        // header would be announceable but not reviewable:
        // `supports_text_ranges` is false for a `Role::Label` with no
        // `Role::TextRun` children.
        let update = tree.sync_accessibility();
        let runs = run_values(&update, header);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].0, "Appearance");
        // Borrowed rects are absolute, so the run has the caption's own
        // width rather than the header's full 400 dp.
        assert!(
            runs[0].1.x1 - runs[0].1.x0 < 400.0,
            "the run spans the whole header: {:?}",
            runs[0].1
        );
    }

    #[test]
    fn a_group_header_is_reviewable_by_character() {
        // `supports_text_ranges` is a consumer method and the gate every
        // platform's text API sits behind, and `bounding_boxes` is where a
        // single geometry-less run silently empties a whole label. Neither
        // can be asserted off the emitted node.
        let mut tree = measured_tree();
        let header = tree.add(GroupHeader::new(lit!("Appearance")));
        tree.layout(SizeProposal {
            width: Some(400.0),
            height: None,
        });
        let update = tree.sync_accessibility();
        let node_id = teksilo_core::accessibility::widget_id_to_node_id(header);

        let consumer = accesskit_consumer::Tree::new(update, false);
        let state = consumer.state();
        let mut stack = vec![state.root()];
        let node = loop {
            let node = stack
                .pop()
                .expect("the header is absent from the emitted tree");
            if node.locate().0 == node_id {
                break node;
            }
            stack.extend(node.children());
        };
        assert!(node.supports_text_ranges());
        assert_eq!(node.document_range().text(), "Appearance");
        assert!(
            !node.document_range().bounding_boxes().is_empty(),
            "the header reports no geometry, so a magnifier cannot follow it"
        );
    }

    #[test]
    fn custom_gap_respected() {
        // A large gap should push the rule line start further right,
        // so the rule line width should be smaller than with gap=0.
        fn divider_width(tree: &WidgetTree, root: WidgetId) -> f32 {
            let mut queue = vec![root];
            while let Some(id) = queue.pop() {
                let info = tree.accessibility_node(id);
                if info.role() == teksilo_core::accesskit::Role::Splitter {
                    return tree.bounds(id).width;
                }
                queue.extend(tree.children(id));
            }
            panic!("no divider found");
        }

        let mut tree_default = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let h0 = tree_default.add(GroupHeader::new(lit!("Section")).gap(0.0));
        tree_default.layout(SizeProposal {
            width: Some(400.0),
            height: None,
        });

        let mut tree_wide = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let h60 = tree_wide.add(GroupHeader::new(lit!("Section")).gap(60.0));
        tree_wide.layout(SizeProposal {
            width: Some(400.0),
            height: None,
        });

        let w0 = divider_width(&tree_default, h0);
        let w60 = divider_width(&tree_wide, h60);
        assert!(
            w60 < w0,
            "wider gap should shrink the rule line (gap=0 -> {w0}, gap=60 -> {w60})"
        );
    }
}

#[cfg(test)]
mod menu_list_tests;
