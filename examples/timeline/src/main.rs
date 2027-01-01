// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A timeline drawn with wgpu: one hour of sound, 24 tracks, 2000 clips with
//! their waveforms, from the whole hour down to one sample.
//!
//! ```bash
//! cargo run -p timeline --release
//! ```
//!
//! What it shows:
//! - **Two axes that zoom apart.** Time is an `f64` ([`axes`]), and the vertices
//!   are an `f32` from the corner of the view, so a sample of the last second is
//!   as sharp as the first one.
//! - **A picture that costs the same at any zoom.** The clips are one instanced
//!   draw and the peaks of the sounds are read at the level a pixel needs
//!   ([`render`], [`sound`]). Threads compute them, and each asks for a picture
//!   when it is done.
//! - **Three things painted by the window over the picture** ([`overlay`]): the
//!   names, the playhead, the selection rectangle. Playing moves the playhead
//!   and runs the renderer only when the view turns the page.
//! - **Editing by hand** ([`view`]): a drag moves or trims the selected clips,
//!   which stick to their neighbours, and never overlap. The right button pans,
//!   its click opens the menu.
//! - **Everything the hand does, from the keyboard and for a screen reader**:
//!   the clips are [`AccessObjects`], and Alt with an arrow moves one.
//! - **Real widgets around and in it**: the track names follow the picture in an
//!   [`AnchorLayer`], and so does the field that renames a clip.

mod axes;
mod document;
mod model;
mod overlay;
mod render;
mod sound;
#[cfg(test)]
mod tests;
mod view;

use teksilo::core::accesskit::Live;
use teksilo::core::{BindingLevel, PaintContext, WidgetPlacement};
use teksilo::gpu::kit::{Axis, Palette};
use teksilo::gpu::{GpuStatus, GpuView, GpuViewHandle};
use teksilo::prelude::*;
use teksilo::widgets::scroll_bar::{ScrollBar, ScrollBarOrientation, ScrollBarVariant};
use teksilo::widgets::{
    Anchor, AnchorItem, AnchorLayer, AnchorOutside, AnchorPlacement, Button, Center, Checkbox,
    Expand, FixedSize, HStack, MaxSize, Padding, Panel, Spacer, TextWidget, VStack, ZStack,
};

use crate::axes::clock;
use crate::document::Document;
use crate::model::{LENGTH, RATE, TRACKS};
use crate::overlay::{Names, Playhead, Ruler};
use crate::render::{TimelineRenderer, name_height};
use crate::view::Editor;

/// The width of the track names, beside the view.
const HEADERS: f32 = 150.0;
const BAR: f32 = 12.0;

/// The view between the names of the tracks and its scroll bar. It tells the
/// document the size of the view.
#[derive(Debug)]
struct Stage {
    size: Signal<Size>,
    /// The names, the view and the bar.
    parts: [WidgetId; 3],
}

impl Widget for Stage {
    fn build(&mut self, _: &mut BuildContext) -> Vec<WidgetId> {
        self.children()
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _: SizeProposal,
        children: &mut [WidgetPlacement],
        _: &LayoutContext,
    ) {
        let Rect { x, y, height, .. } = bounds;
        let view = Size::new((bounds.width - HEADERS - BAR).max(0.0), height);
        let places = [
            (x, HEADERS),
            (x + HEADERS, view.width),
            (x + HEADERS + view.width, BAR),
        ];
        for (child, (x, width)) in children.iter_mut().zip(places) {
            child.origin = Point::new(x, y);
            child.size = Size::new(width, height);
        }
        if self.size.get() != view {
            self.size.set(view);
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        self.parts.to_vec()
    }
}

/// Where the playhead is, in the toolbar. It is painted and not a label, which
/// would be read again by a screen reader at each frame: the ruler says it.
struct Clock(Document);

impl std::fmt::Debug for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Clock")
    }
}

impl Widget for Clock {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let (id, registry) = (ctx.self_id(), ctx.binding_registry());
        self.0
            .playhead
            .bind_to(id, registry, BindingLevel::RepaintOnly);
        vec![]
    }

    fn layout_response(&self, _: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        let style = &ctx.theme.typography.body;
        Size::new(96.0 * ctx.text_scale, style.size * style.line_height).into()
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, ctx: &PaintContext) {
        let text = clock(self.0.playhead.get(), RATE as i64 / 100);
        let style = &ctx.theme.typography.body;
        canvas.draw_text(&text, bounds, style, ctx.theme.colors.text_primary);
    }

    fn accessibility(&self, builder: &mut teksilo::core::AccessNodeBuilder) {
        builder.set_hidden();
    }
}

fn toolbar(doc: &Document, dark: &Signal<bool>) -> impl Widget {
    let play = doc.clone();
    let playing = doc
        .playing
        .map(|playing| if *playing { "Pause" } else { "Play" }.to_string());
    let zoom = |name: &'static str, factor: f64| {
        let doc = doc.clone();
        Button::new(lit!(name)).on_activate_fn(move |_| doc.zoom_here(factor))
    };
    let all = doc.clone();
    Padding::uniform(8.0).child(
        HStack::new()
            .spacing(12.0)
            .child(
                Button::new(lit!("Play"))
                    .label(playing)
                    .on_activate_fn(move |ctx| play.play_or_pause(ctx)),
            )
            .child(Clock(doc.clone()))
            .child(Checkbox::new(doc.snap.clone()).label(lit!("Snap")))
            .child(Checkbox::new(doc.follow.clone()).label(lit!("Follow")))
            .child(Spacer::new())
            .child(zoom("Zoom in", 2.0))
            .child(zoom("Zoom out", 0.5))
            .child(Button::new(lit!("Show all")).on_activate_fn(move |_| all.show_all()))
            .child(
                Checkbox::new(dark.clone())
                    .label(lit!("Dark theme"))
                    .on_change(|dark, ctx| {
                        ctx.set_theme(if dark { intui::dark() } else { intui::light() })
                    }),
            ),
    )
}

/// The names of the tracks, on their rows of the picture. A box that is not
/// checked dims the clips of its track.
fn headers(doc: &Document, rows: &Signal<Axis>) -> AnchorLayer {
    let mut layer = AnchorLayer::new().track(rows);
    for (track, name) in TRACKS.into_iter().enumerate() {
        let doc = doc.clone();
        let heard = Checkbox::new(doc.heard[track].clone()).label(lit!(name));
        layer = layer.item(
            AnchorItem::new(heard, move |_| {
                let middle = doc.axes.get()[1].at(track as f64 + 0.5);
                Anchor::At(Point::new(0.0, middle))
            })
            .placement(AnchorPlacement::Trailing { gap: 8.0 })
            .outside(AnchorOutside::Hide),
        );
    }
    layer
}

/// What takes the picture's place when it cannot be drawn.
fn failure(view: &GpuViewHandle) -> impl Widget {
    let reason = view.status().map(|status| match status {
        GpuStatus::Failed(reason) => format!("The timeline is not drawn: {reason}."),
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

/// What a scroll bar shows and writes, kept equal to one side of the view.
#[derive(Clone)]
struct Scrolled {
    at: Signal<f32>,
    farthest: Signal<f32>,
    shown: Signal<f32>,
}

impl Scrolled {
    fn new() -> Self {
        Self {
            at: Signal::new(0.0),
            farthest: Signal::new(0.0),
            shown: Signal::new(1.0),
        }
    }

    fn bar(&self, orientation: ScrollBarOrientation) -> ScrollBar {
        let Self {
            at,
            farthest,
            shown,
        } = self.clone();
        ScrollBar::new(orientation, at, farthest, shown)
            .thickness(BAR)
            .variant(ScrollBarVariant::Permanent)
    }

    fn follow(&self, at: f64, room: f64, all: f64) {
        for (signal, value) in [
            (&self.farthest, (all - room).max(0.0)),
            (&self.shown, (room / all).min(1.0)),
            (&self.at, at),
        ] {
            if signal.get() != value as f32 {
                signal.set(value as f32);
            }
        }
    }
}

impl Document {
    /// Keep the scroll bars, and the rows of the track names, with the view.
    /// Returns the two bars and the rows.
    fn scroll_bars(&self, ctx: &mut BuildContext) -> (Scrolled, Scrolled, Signal<Axis>) {
        let (across, down) = (Scrolled::new(), Scrolled::new());
        let rows = Signal::new(self.axes.get()[1]);
        let follow = {
            let (doc, across, down, rows) =
                (self.clone(), across.clone(), down.clone(), rows.clone());
            move || {
                let ([time, tracks], size) = (doc.axes.get(), doc.size.get());
                let width = time.span(size.width);
                across.follow(time.start / RATE, width / RATE, LENGTH as f64 / RATE);
                // In points, which is what a notch of the wheel over it is.
                let points = |count: f64| count / tracks.per_point;
                let all = points(TRACKS.len() as f64);
                down.follow(points(tracks.start), f64::from(size.height), all);
                if rows.get() != tracks {
                    rows.set(tracks);
                }
            }
        };
        follow();
        let again = follow.clone();
        ctx.effect(&self.axes, move |_| follow());
        let doc = self.clone();
        ctx.effect(&self.size, move |_| {
            doc.look(doc.axes.get());
            again();
        });
        // An `f32` loses some samples of an hour: what came from the view is not
        // given back to it.
        let doc = self.clone();
        ctx.effect(&across.at, move |&at| {
            let [mut time, tracks] = doc.axes.get();
            if at != (time.start / RATE) as f32 {
                time.start = f64::from(at) * RATE;
                doc.look([time, tracks]);
            }
        });
        let doc = self.clone();
        ctx.effect(&down.at, move |&at| {
            let [time, mut tracks] = doc.axes.get();
            if at != (tracks.start / tracks.per_point) as f32 {
                tracks.start = f64::from(at) * tracks.per_point;
                doc.look([time, tracks]);
            }
        });
        (across, down, rows)
    }

    /// A track is as high as the name of a clip and its waveform.
    fn fit_lanes(&self, text_scale: f32) {
        let [time, mut tracks] = self.axes.get();
        tracks.per_point = 1.0 / f64::from(46.0 + name_height(text_scale));
        self.look([time, tracks]);
    }

    fn play_or_pause(&self, ctx: &mut EventContext) {
        let playing = !self.playing.get();
        if playing && self.playhead.get() >= LENGTH as f64 {
            self.seek(0.0);
        }
        self.playing.set(playing);
        if !playing {
            let at = clock(self.playhead.get(), RATE as i64 / 10);
            ctx.announce(format!("Stopped at {at}"));
        }
    }
}

/// The window's content.
struct TimelineWindow {
    doc: Document,
    root: Option<WidgetId>,
}

impl TimelineWindow {
    fn new(doc: Document) -> Self {
        Self { doc, root: None }
    }
}

impl std::fmt::Debug for TimelineWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TimelineWindow")
    }
}

impl Widget for TimelineWindow {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let doc = self.doc.clone();
        let text_scale = ctx.text_scale_signal();
        let palette = Palette::signal(ctx).map(render::styled);
        doc.fit_lanes(text_scale.get());
        let lanes = doc.clone();
        ctx.effect(&text_scale, move |&scale| lanes.fit_lanes(scale));
        let (across, down, rows) = doc.scroll_bars(ctx);

        let objects = doc.objects();
        let current = objects.current();
        let sounds = sound::silence();
        let renderer = TimelineRenderer {
            document: doc.clone(),
            sounds: sounds.clone(),
            palette: palette.clone(),
            text_scale,
            current: current.clone(),
        };
        let mut view = GpuView::new(renderer)
            .label(lit!("Timeline"))
            .redraw_on(&palette)
            .redraw_on(&doc.axes)
            .redraw_on(&doc.version)
            .redraw_on(&doc.dragged)
            .redraw_on(&doc.selected)
            .redraw_on(&current);
        for heard in doc.heard.iter() {
            view = view.redraw_on(heard);
        }
        let handle = view.handle();
        let editor = Editor::new(doc.clone(), objects, &handle);
        let redraw = handle.redraw();
        sound::compute(&sounds, move || redraw.request());
        let failure_id = ctx.add(Expand::new().child(failure(&handle)));
        let failed = handle.status().map(|s| matches!(s, GpuStatus::Failed(_)));
        ctx.visible_when(failure_id, failed);
        #[cfg(test)]
        doc.view.set(Some(handle));

        let picture = editor.attach(view, ctx);
        let layers = ctx.add(
            ZStack::new()
                .child(picture)
                .child(Names(doc.clone()))
                .child(editor.rename_layer())
                .child(Playhead::new(doc.clone()))
                .child(failure_id),
        );
        let stage = Stage {
            size: doc.size.clone(),
            parts: [
                ctx.add(headers(&doc, &rows)),
                layers,
                ctx.add(down.bar(ScrollBarOrientation::Vertical)),
            ],
        };
        let beside = |width: f32| FixedSize::new().width(width).child(Spacer::new());
        let dark = ctx.signal(true);
        let root = ctx.add(
            VStack::new()
                .child(toolbar(&doc, &dark))
                .child(
                    HStack::new()
                        .child(beside(HEADERS))
                        .child(Expand::horizontal().child(Ruler(doc.clone())))
                        .child(beside(BAR)),
                )
                .child(Expand::new().child(stage))
                .child(
                    HStack::new()
                        .child(beside(HEADERS))
                        .child(
                            Expand::horizontal()
                                .child(across.bar(ScrollBarOrientation::Horizontal)),
                        )
                        .child(beside(BAR)),
                ),
        );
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
                .title("Teksilo timeline")
                .size(1100, 720)
                .root(|tree, _state| tree.add(TimelineWindow::new(Document::new()))),
        )
        .run();
}
