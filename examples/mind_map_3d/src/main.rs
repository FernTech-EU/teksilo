// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A mind map with depth: a thousand nodes drawn with wgpu, beside their
//! outline.
//!
//! ```bash
//! cargo run -p mind-map-3d
//! ```
//!
//! It is drawn with the units of [`teksilo::gpu::kit`] ([`render`]), and shows:
//! - **Text in the picture**: the names are [`Labels`](teksilo::gpu::kit::Labels),
//!   which a nearer node hides and which shrink with the distance.
//! - **Widgets that come and go on the model** ([`editor`]): the node being
//!   renamed has a real field, an item of an
//!   [`AnchorLayer`](teksilo::widgets::AnchorLayer) that stays on it while the
//!   camera comes. Nodes are added and removed while the camera moves.
//! - **One model, two views** ([`document`]): a
//!   [`TreeView`] and the picture show the same nodes
//!   and the same selection.
//! - **The picture, heard and travelled**: Enter goes into the map, an arrow
//!   moves to the nearest node on its side, Escape gives the camera back.
//! - **A drag without end**: the edge of the screen does not stop it.
//! - **A lighter picture while the camera moves**: the smallest names come back
//!   150 ms after it stops. The map is then not drawn again.
//!
//! Drag to orbit, drag with the middle or the right button to pan, turn the wheel
//! or pinch to zoom at the pointer. Click a node to select it, twice to rename it;
//! a right click opens its menu. In the outline, Enter goes before a node.

mod document;
mod editor;
mod graph;
mod render;
#[cfg(test)]
mod tests;

use teksilo::core::accesskit::Live;
use teksilo::gpu::kit::Palette;
use teksilo::gpu::{GpuDepth, GpuStatus, GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::tokens::{Alignment, Orientation};
use teksilo::widgets::{
    Button, Center, Checkbox, Expand, FixedSize, MaxSize, Padding, PaneDescriptor, Panel, Splitter,
    SplitterModel, StandardTreeItem, TextWidget, TreeView, VStack, Wrap, ZStack,
};

use crate::document::Document;
use crate::editor::Editor;
use crate::graph::ROOT;
use crate::render::MapRenderer;

/// The nodes as rows, which follow the selection made in the picture.
fn outline(editor: &Editor, ctx: &mut BuildContext) -> impl Widget {
    let doc = &editor.doc;
    let tree = TreeView::from_source_keyed(
        doc.outline.clone(),
        doc.selection.clone(),
        |name: &String, row, selected| {
            Box::new(
                StandardTreeItem::new(lit!(name.clone()))
                    .depth(row.depth)
                    .has_children(row.has_children)
                    .is_expanded(row.is_expanded)
                    .selected(selected)
                    .on_chevron_toggle_rc(row.toggle_callback()),
            )
        },
    )
    .type_ahead_label(String::clone);
    let (rows, shown) = (tree.handle(), doc.clone());
    ctx.effect(&doc.selection.selection_signal(), move |_| {
        let Some(key) = shown.selected() else { return };
        let above: Vec<u64> = shown.graph().above(key).collect();
        for key in above.iter().rev() {
            if !shown.outline.is_expanded(key) {
                shown.outline.expand(key);
            }
        }
        if let Some(row) = shown.outline.flat_index_of(&key) {
            rows.ensure_index_visible(row);
        }
    });
    let to = editor.clone();
    tree.on_activate(move |row, _| {
        if let Some(key) = to.doc.outline.key_at(row) {
            to.go_to(key);
        }
    })
    .access_label(lit!("Outline"))
}

/// The panel in the corner, which does all of it without a pointer.
fn panel(editor: &Editor, dark: &Signal<bool>) -> impl Widget {
    let doc = &editor.doc;
    let count = doc.clone();
    let count = doc
        .version
        .map(move |_| format!("{} nodes", count.graph().len()));
    let selection = doc.selection.selection_signal();
    let some = selection.map(|keys| !keys.is_empty());
    let not_root = selection.map(|keys| !keys.is_empty() && !keys.contains(&ROOT));
    let button = |name: &'static str, run: fn(&Editor, &mut EventContext)| {
        let editor = editor.clone();
        Button::new(lit!(name)).on_activate_fn(move |ctx| run(&editor, ctx))
    };
    let on_selected = |run: fn(&Editor, u64, &mut EventContext)| {
        let editor = editor.clone();
        move |ctx: &mut EventContext| {
            if let Some(key) = editor.doc.selected() {
                run(&editor, key, ctx);
            }
        }
    };
    Panel::new().child(
        FixedSize::new().width(190.0).child(
            VStack::new()
                .spacing(10.0)
                .child(TextWidget::new(lit!("")).text(count))
                .child(
                    Wrap::new()
                        .spacing(6.0)
                        .line_spacing(6.0)
                        .child(button("Add", |editor, _| editor.add()))
                        .child(
                            Button::new(lit!("Rename"))
                                .enabled(some)
                                .on_activate_fn(on_selected(|editor, key, _| editor.rename(key))),
                        )
                        .child(
                            Button::new(lit!("Remove"))
                                .enabled(not_root)
                                .on_activate_fn(on_selected(Editor::remove)),
                        )
                        .child(button("Whole map", |editor, _| editor.whole())),
                )
                .child(
                    Checkbox::new(dark.clone())
                        .label(lit!("Dark theme"))
                        .on_change(|dark, ctx| {
                            ctx.set_theme(if dark { intui::dark() } else { intui::light() })
                        }),
                ),
        ),
    )
}

/// What takes the map's place when it cannot be drawn.
fn failure(view: &GpuViewHandle) -> impl Widget {
    let reason = view.status().map(|status| match status {
        GpuStatus::Failed(reason) => format!("The map is not drawn: {reason}."),
        _ => String::new(),
    });
    let redraw = view.redraw();
    let content = VStack::new()
        .spacing(10.0)
        .child(TextWidget::new(lit!("")).text(reason))
        .child(Button::new(lit!("Draw it again")).on_activate_fn(move |_| redraw.request()))
        .access_live(Live::Polite);
    // Over the panel in a small window. What is beside the message lets the
    // pointer through to what is under it.
    let message = Panel::new().child(MaxSize::width(380.0).child(content));
    Center::new().child(message).event_pass_through(true)
}

/// The window's content.
struct MapWindow {
    doc: Document,
    /// Made with the view.
    editor: Signal<Option<Editor>>,
    root: Option<WidgetId>,
}

impl MapWindow {
    fn new(doc: Document) -> Self {
        Self {
            doc,
            editor: Signal::new(None),
            root: None,
        }
    }
}

impl std::fmt::Debug for MapWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MapWindow")
    }
}

impl Widget for MapWindow {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let mut doc = self.doc.clone();
        doc.text_scale = ctx.text_scale_signal();
        let theme = ctx.theme_signal();
        let palette = Palette::signal(ctx).map(render::styled);
        let renderer = MapRenderer {
            doc: doc.clone(),
            palette: palette.clone(),
            motion: Default::default(),
        };
        let view = GpuView::new(renderer)
            .label(lit!("Mind map, 3D view"))
            .depth(GpuDepth::Depth32Float)
            .samples(4)
            .canvas(doc.names.canvas())
            .redraw_on(&palette)
            .redraw_on(&doc.camera)
            .redraw_on(&doc.version)
            .redraw_on(&doc.selection.selection_signal())
            .redraw_on(&doc.hovered)
            .redraw_on(&doc.current);
        let handle = view.handle();
        let editor = Editor::new(&doc, &handle, ctx);
        let current = doc.current.clone();
        ctx.effect(&editor.objects.current(), move |on| current.set(*on));

        let failure = Expand::new().child(failure(&handle));
        let failure = ctx.add(failure.event_pass_through(true));
        let failed = handle.status().map(|s| matches!(s, GpuStatus::Failed(_)));
        ctx.visible_when(failure, failed);
        let dark = ctx.signal(theme.get().appearance == ThemeAppearance::Dark);
        let map = editor.mount(view, ctx);
        let layers = ZStack::new()
            .alignment(Alignment::TOP_TRAILING)
            .child(map)
            .child(editor.field_layer())
            .child(Padding::uniform(16.0).child(panel(&editor, &dark)))
            .child(failure);
        let outline = outline(&editor, ctx);
        let panes = vec![
            PaneDescriptor::new()
                .size(260.0)
                .min_size(160.0)
                .stretch(0.0)
                .collapsible(true),
            PaneDescriptor::new().min_size(320.0),
        ];
        let panes = SplitterModel::from_panes(panes, Orientation::Horizontal);
        let root = ctx.add(Splitter::new(panes).pane(outline).pane(layers));
        self.editor.set(Some(editor));
        self.root = Some(root);
        vec![root]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.root
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root.into_iter().collect()
    }
}

fn main() {
    TeksiloAppBuilder::new()
        .install_automation_bridge_in_debug()
        .install_inspector_in_debug()
        .theme(intui::dark())
        .initial_window(
            WindowConfig::new()
                .title("Teksilo mind map")
                .size(1100, 720)
                .root(|tree, _state| tree.add(MapWindow::new(Document::new()))),
        )
        .run();
}
