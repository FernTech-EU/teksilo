// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What is painted beside the picture and over it, by the window's own
//! canvas: the ruler, the names of the clips, the playhead. None of them runs
//! the renderer when it changes.

use teksilo::core::accesskit::{Action, Role};
use teksilo::core::event::{EventResponse, WidgetEvent};
use teksilo::core::frame_tick_scheduler::FrameTickSubscription;
use teksilo::core::gesture::DragPhase;
use teksilo::core::widget_builder::HandlerSet;
use teksilo::core::{AccessNodeBuilder, BindingLevel, PaintContext};
use teksilo::prelude::*;
use teksilo::tokens::CornerRadius;

use crate::axes::{clock, graduation, grid};
use crate::document::Document;
use crate::model::{LENGTH, RATE};
use crate::render::name_height;

/// The names of the clips wide enough for one.
pub struct Names(pub Document);

impl std::fmt::Debug for Names {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Names")
    }
}

impl Widget for Names {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let (id, registry, doc) = (ctx.self_id(), ctx.binding_registry(), &self.0);
        doc.axes.bind_to(id, registry, BindingLevel::RepaintOnly);
        doc.version.bind_to(id, registry, BindingLevel::RepaintOnly);
        doc.dragged.bind_to(id, registry, BindingLevel::RepaintOnly);
        ctx.apply_self_handlers(HandlerSet::new().event_pass_through(true));
        vec![]
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, ctx: &PaintContext) {
        let style = &ctx.theme.typography.small;
        let height = name_height(ctx.text_scale);
        let color = ctx.theme.colors.text_primary;
        canvas.set_clip(bounds);
        self.0.each_shown(|clip| {
            let rect = self.0.rect(clip);
            let left = rect.x.max(0.0) + 6.0;
            let right = rect.right().min(bounds.width) - 6.0;
            if right - left < 32.0 || rect.bottom() < 0.0 || rect.y > bounds.height {
                return;
            }
            let at = Rect::new(
                bounds.x + left,
                bounds.y + rect.y + 2.0,
                right - left,
                height,
            );
            canvas.draw_text(&clip.name, at, style, color);
        });
        canvas.clear_clip();
    }

    // The clips are listed with their names by the picture's `AccessObjects`.
    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_hidden();
    }
}

/// The playhead, and the rectangle that selects. It also keeps the time while
/// playing.
pub struct Playhead {
    doc: Document,
    ticks: Option<FrameTickSubscription>,
}

impl Playhead {
    pub fn new(doc: Document) -> Self {
        Self { doc, ticks: None }
    }
}

impl std::fmt::Debug for Playhead {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Playhead")
    }
}

impl Widget for Playhead {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let (id, registry, doc) = (ctx.self_id(), ctx.binding_registry(), &self.doc);
        doc.playing.bind_to(id, registry, BindingLevel::Rebuild);
        doc.playhead
            .bind_to(id, registry, BindingLevel::RepaintOnly);
        doc.axes.bind_to(id, registry, BindingLevel::RepaintOnly);
        doc.marquee.bind_to(id, registry, BindingLevel::RepaintOnly);
        self.ticks = None;
        if doc.playing.get() {
            self.ticks = Some(ctx.subscribe_frame_tick());
            let doc = doc.clone();
            ctx.effect(&ctx.frame_tick(), move |&seconds| doc.play_on(seconds));
        }
        ctx.apply_self_handlers(HandlerSet::new().event_pass_through(true));
        vec![]
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, ctx: &PaintContext) {
        let colors = &ctx.theme.colors;
        canvas.set_clip(bounds);
        if let Some(area) = self.doc.marquee.get() {
            let area = Rect::new(
                bounds.x + area.x,
                bounds.y + area.y,
                area.width,
                area.height,
            );
            canvas.fill_rect(area, colors.accent.with_alpha(0.2));
            canvas.stroke_rect(area, colors.accent, 1.0);
        }
        let x = self.doc.axes.get()[0].at(self.doc.playhead.get());
        if (-1.0..=bounds.width).contains(&x) {
            let line = Rect::new(bounds.x + x - 1.0, bounds.y, 2.0, bounds.height);
            canvas.fill_rect(line, colors.text_error);
        }
        canvas.clear_clip();
    }

    // The ruler is where a screen reader finds the playhead.
    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        builder.set_hidden();
    }
}

impl Document {
    /// Play for a little longer. The view turns the page when the playhead
    /// leaves it, if it was asked to follow.
    fn play_on(&self, seconds: f32) {
        let to = self.playhead.get() + f64::from(seconds) * RATE;
        if to >= LENGTH as f64 {
            self.playing.set(false);
        }
        if self.follow.get() {
            self.seek(to);
        } else {
            self.playhead.set(to.min(LENGTH as f64));
        }
    }
}

/// The time, and the playhead as a slider: click, drag, or the arrows.
pub struct Ruler(pub Document);

impl std::fmt::Debug for Ruler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ruler")
    }
}

impl Widget for Ruler {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let (id, registry, doc) = (ctx.self_id(), ctx.binding_registry(), &self.0);
        doc.axes.bind_to(id, registry, BindingLevel::RepaintOnly);
        doc.playhead
            .bind_to(id, registry, BindingLevel::RepaintOnly);
        // Not told at each frame while it plays: a screen reader asks again when
        // it comes back to it, and playing says where it stopped.
        let (tapped, dragged, keyed, asked) = (doc.clone(), doc.clone(), doc.clone(), doc.clone());
        let step = |doc: &Document, by: f64, ctx: &mut EventContext| {
            doc.seek(doc.playhead.get() + by * grid(&doc.axes.get()[0]) as f64);
            ctx.request_accessibility_update();
        };
        ctx.apply_self_handlers(
            HandlerSet::new()
                .focusable(true)
                .on_tap(move |tap, _| tapped.seek(tapped.axes.get()[0].value(tap.position.x)))
                .on_drag(move |phase, _| {
                    if let DragPhase::Moved { position, .. } = phase {
                        dragged.seek(dragged.axes.get()[0].value(position.x));
                    }
                })
                .on_key(move |event, ctx| {
                    let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
                        return EventResponse::Ignored;
                    };
                    if *modifiers != Modifiers::NONE {
                        return EventResponse::Ignored;
                    }
                    let everything = LENGTH as f64;
                    match key {
                        Key::ArrowLeft => step(&keyed, -1.0, ctx),
                        Key::ArrowRight => step(&keyed, 1.0, ctx),
                        Key::PageUp => step(&keyed, -5.0, ctx),
                        Key::PageDown => step(&keyed, 5.0, ctx),
                        Key::Home => step(&keyed, -everything, ctx),
                        Key::End => step(&keyed, everything, ctx),
                        _ => return EventResponse::Ignored,
                    }
                    EventResponse::Handled
                })
                .on_access_action(move |action, ctx| {
                    match action {
                        Action::Increment => step(&asked, 1.0, ctx),
                        Action::Decrement => step(&asked, -1.0, ctx),
                        _ => return EventResponse::Ignored,
                    }
                    EventResponse::Handled
                }),
        );
        vec![]
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 28.0).into()
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, ctx: &PaintContext) {
        let colors = &ctx.theme.colors;
        let [time, _] = self.0.axes.get();
        let (step, grid) = (graduation(&time), grid(&time));
        canvas.set_clip(bounds);
        let mut at = (time.start / grid as f64).floor() as i64 * grid;
        // One graduation further left, whose number may show.
        at -= step;
        while time.at(at as f64) < bounds.width {
            let x = bounds.x + time.at(at as f64).round();
            let numbered = at.rem_euclid(step) == 0;
            let height = if numbered { bounds.height } else { 6.0 };
            let line = Rect::new(x, bounds.bottom() - height, 1.0, height);
            canvas.fill_rect(line, colors.divider_strong);
            if numbered && at >= 0 {
                let text = clock(at as f64, step);
                let at = Rect::new(x + 5.0, bounds.y + 3.0, 120.0, 18.0);
                canvas.draw_text(
                    &text,
                    at,
                    &ctx.theme.typography.small,
                    colors.text_secondary,
                );
            }
            at += grid;
        }
        let x = bounds.x + time.at(self.0.playhead.get());
        let head = Rect::new(x - 4.0, bounds.bottom() - 10.0, 8.0, 10.0);
        canvas.fill_rounded_rect(head, CornerRadius::uniform(2.0), colors.text_error);
        canvas.clear_clip();
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        let at = self.0.playhead.get();
        builder.set_role(Role::Slider);
        builder.set_name("Playhead");
        builder.set_numeric_value(at / RATE);
        builder.set_min_numeric_value(0.0);
        builder.set_max_numeric_value(LENGTH as f64 / RATE);
        let step = grid(&self.0.axes.get()[0]);
        builder.set_numeric_value_step(step as f64 / RATE);
        builder.set_value(clock(at, step));
        builder.add_action(Action::Increment);
        builder.add_action(Action::Decrement);
    }
}
