// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A scan of five million points, and distances measured in it.
//!
//! ```bash
//! cargo run -p point-cloud --release
//! cargo run -p point-cloud -- --points 200000
//! ```
//!
//! It is drawn with the units of [`teksilo::gpu::kit`] and without a shader of
//! its own ([`render`]), and shows:
//! - **Millions of items**: [`Points`](teksilo::gpu::kit::Points) in tiles, given
//!   to the GPU once, one tile a picture, while the window answers.
//! - **Data that comes from a thread** ([`scan`]): each tile shows when it is
//!   ready, through an [`EventSource`](teksilo::core::event_source::EventSource).
//! - **Positions in a national grid**: millions of meters from its origin, to the
//!   millimeter, because a list counts from an origin of its own.
//! - **Picking without the GPU** ([`document`]): the application finds the point
//!   under the pointer in its own tiles, along
//!   [`Orbit::ray`](teksilo::gpu::kit::Orbit::ray).
//! - **A lighter picture while the camera moves**, from two million points on:
//!   one point in four, larger. Seen from near, all the points of the tiles that
//!   show.
//!
//! Click two points to measure between them, Escape gives up. Drag to orbit, drag
//! with the middle or the right button to pan, turn the wheel or pinch to zoom at
//! the pointer. A right click opens a menu.

mod document;
mod editor;
mod render;
mod scan;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use teksilo::core::accesskit::Live;
use teksilo::gpu::kit::Palette;
use teksilo::gpu::{GpuDepth, GpuStatus, GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::tokens::{Orientation, VAlignment};
use teksilo::widgets::{
    Button, Center, Expand, HStack, ListView, MaxSize, Padding, PaneDescriptor, Panel, Splitter,
    SplitterModel, StandardListItem, TextWidget, VStack, Wrap, ZStack,
};

use crate::document::{Document, Measure, position};
use crate::editor::Editor;
use crate::render::ScanRenderer;
use crate::scan::{HIGHEST, Scanner, Tile};

/// The colors of the heights, from the ground up.
#[derive(Debug)]
struct Ramp;

impl Widget for Ramp {
    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(120.0, 10.0).into()
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, _: &PaintContext) {
        const STEPS: usize = 48;
        let width = bounds.width / STEPS as f32;
        for n in 0..STEPS {
            let color = render::color(HIGHEST * n as f32 / (STEPS - 1) as f32);
            let x = bounds.x + n as f32 * width;
            canvas.fill_rect(Rect::new(x, bounds.y, width, bounds.height), color);
        }
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_hidden();
    }
}

/// The measures as rows, which follow the selection made in the picture.
fn measures(editor: &Editor, ctx: &mut BuildContext) -> impl Widget {
    let doc = &editor.doc;
    let list = ListView::new(doc.measures.clone(), |_, measure: &Measure, selected| {
        Box::new(
            StandardListItem::new(lit!(measure.length()))
                .subtitle(lit!(measure.parts()))
                .selected(selected),
        )
    })
    .auto_item_height(44.0)
    .selection(doc.selection.clone());
    let rows = list.handle();
    ctx.effect(&doc.selection.selection_signal(), move |selected| {
        if let Some(&row) = selected.first() {
            rows.ensure_index_visible(row);
        }
    });
    let (to, remove) = (editor.clone(), editor.clone());
    list.on_activate(move |row, _| {
        let measure = to.doc.measures.with_item(row, Measure::clone);
        if let Some(measure) = measure {
            to.go_to(&measure);
        }
    })
    .access_label(lit!("Measures"))
    .on_key(move |event, ctx| match event {
        WidgetEvent::KeyDown {
            key: Key::Delete | Key::Backspace,
            ..
        } => {
            remove.remove(ctx);
            EventResponse::Handled
        }
        _ => EventResponse::Ignored,
    })
}

/// What the scan is, what is under the pointer, and the measures.
fn panel(editor: &Editor, ctx: &mut BuildContext) -> impl Widget {
    let doc = &editor.doc;
    let count = doc.points.map(|n| format!("{} points", grouped(*n)));
    let under = doc.under.map(|at| match at {
        Some(at) => position(*at).replace(", height", "\nheight"),
        None => "No point of the scan\nunder the pointer".to_string(),
    });
    let hint = doc.first.map(|first| match first {
        Some(_) => "Click the other end. Escape gives it up.".to_string(),
        None => "Click two points to measure between them.".to_string(),
    });
    let some = doc
        .selection
        .selection_signal()
        .map(|rows| !rows.is_empty());
    let (whole, remove) = (editor.clone(), editor.clone());
    let text = |text: Signal<String>| TextWidget::new(lit!("")).text(text);
    let scale = HStack::new()
        .spacing(6.0)
        .alignment(VAlignment::Center)
        .child(TextWidget::new(lit!("0 m")))
        .child(Ramp)
        .child(TextWidget::new(lit!(format!("{HIGHEST} m"))));
    let buttons = Wrap::new()
        .spacing(6.0)
        .line_spacing(6.0)
        .child(Button::new(lit!("Whole scan")).on_activate_fn(move |_| whole.whole(false)))
        .child(
            Button::new(lit!("Remove"))
                .enabled(some)
                .on_activate_fn(move |ctx| remove.remove(ctx)),
        );
    let facts = VStack::new()
        .spacing(10.0)
        .child(text(count))
        .child(scale)
        .child(text(under))
        .child(text(hint))
        .child(buttons);
    VStack::new()
        .child(Padding::uniform(12.0).child(facts))
        .child(Expand::new().child(measures(editor, ctx)))
}

/// 1234567 as "1 234 567".
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut text = String::new();
    for (at, digit) in digits.char_indices() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push('\u{202f}');
        }
        text.push(digit);
    }
    text
}

/// What takes the picture's place when it cannot be drawn.
fn failure(view: &GpuViewHandle) -> impl Widget {
    let reason = view.status().map(|status| match status {
        GpuStatus::Failed(reason) => format!("The scan is not drawn: {reason}."),
        _ => String::new(),
    });
    let redraw = view.redraw();
    let content = VStack::new()
        .spacing(10.0)
        .child(TextWidget::new(lit!("")).text(reason))
        .child(Button::new(lit!("Draw it again")).on_activate_fn(move |_| redraw.request()))
        .access_live(Live::Polite);
    Center::new().child(Panel::new().child(MaxSize::width(380.0).child(content)))
}

/// The window's content.
struct ScanWindow {
    doc: Document,
    /// Whether the scan comes from the application's event source.
    loads: bool,
    /// Made with the view.
    editor: Signal<Option<Editor>>,
    root: Option<WidgetId>,
}

impl ScanWindow {
    fn new(doc: Document, loads: bool) -> Self {
        Self {
            doc,
            loads,
            editor: Signal::new(None),
            root: None,
        }
    }
}

impl std::fmt::Debug for ScanWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ScanWindow")
    }
}

impl Widget for ScanWindow {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let mut doc = self.doc.clone();
        doc.text_scale = ctx.text_scale_signal();
        if self.loads {
            // Listening starts the scan from its first tile.
            doc.clear_scan();
            let doc = doc.clone();
            ctx.subscribe_event((), move |tile: &Arc<Tile>| doc.add_tile(tile.clone()));
        }
        let palette = Palette::signal(ctx).map(render::styled);
        let renderer = ScanRenderer {
            doc: doc.clone(),
            palette: palette.clone(),
            motion: Default::default(),
        };
        let view = GpuView::new(renderer)
            .label(lit!("Scan of a village square, 3D view"))
            .depth(GpuDepth::Depth32Float)
            .samples(4)
            .canvas(doc.lengths.canvas())
            .redraw_on(&palette)
            .redraw_on(&doc.camera)
            .redraw_on(&doc.points)
            .redraw_on(&doc.version)
            .redraw_on(&doc.selection.selection_signal())
            .redraw_on(&doc.current)
            .redraw_on(&doc.first)
            .redraw_on(&doc.under);
        let handle = view.handle();
        let editor = Editor::new(&doc, &handle, ctx);
        let current = doc.current.clone();
        ctx.effect(&editor.objects.current(), move |on| {
            current.set(on.map(|key| key as u32));
        });

        let failure = ctx.add(Expand::new().child(failure(&handle)));
        let failed = handle.status().map(|s| matches!(s, GpuStatus::Failed(_)));
        ctx.visible_when(failure, failed);
        let picture = editor.mount(view, ctx);
        let panel = panel(&editor, ctx);
        let panes = vec![
            PaneDescriptor::new()
                .size(260.0)
                .min_size(220.0)
                .stretch(0.0),
            PaneDescriptor::new().min_size(320.0),
        ];
        let panes = SplitterModel::from_panes(panes, Orientation::Horizontal);
        let layers = ZStack::new().child(picture).child(failure);
        let root = ctx.add(Splitter::new(panes).pane(panel).pane(layers));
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

/// `--points N`. Without optimization the thread is slow.
fn points() -> usize {
    let after = std::env::args().skip_while(|arg| arg != "--points").nth(1);
    let default = if cfg!(debug_assertions) {
        1_000_000
    } else {
        5_000_000
    };
    after.and_then(|n| n.parse().ok()).unwrap_or(default)
}

fn main() {
    TeksiloAppBuilder::new()
        .install_automation_bridge_in_debug()
        .install_inspector_in_debug()
        .theme(intui::dark())
        .event_source(Scanner { points: points() })
        .initial_window(
            WindowConfig::new()
                .title("Teksilo point cloud")
                .size(1100, 720)
                .min_size(560, 320)
                .root(|tree, _state| tree.add(ScanWindow::new(Document::new(), true))),
        )
        .run();
}
