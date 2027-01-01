// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Where the axis titles are drawn: whole, and beside the tick labels.

use std::cell::RefCell;
use std::rc::Rc;

use teksilo_canvas::text_backend::MockTextBackend;
use teksilo_canvas::{DrawCommand, Rect, RenderFrame, SizeProposal, TextBackend, Transform2D};
use teksilo_charts::{
    AxisConfig, BarChart, ChartDatum, ChartModel, ChartSeries, LegendPosition, LineChart,
};
use teksilo_core::WidgetTree;
use teksilo_core::widget::Widget;

const SIZE: (f32, f32) = (400.0, 240.0);

fn model() -> ChartModel<String> {
    ChartModel::from_series_vec(vec![ChartSeries::new("Revenue").data(vec![
        ChartDatum::new("Q1".to_string(), 41.0),
        ChartDatum::new("Q2".to_string(), 68.0),
    ])])
}

fn axis(title: &str) -> AxisConfig {
    AxisConfig::new().label(title)
}

fn draw(chart: impl Widget + 'static) -> Rc<RenderFrame> {
    let text: Rc<RefCell<dyn TextBackend>> = Rc::new(RefCell::new(MockTextBackend::new()));
    let mut tree = WidgetTree::new()
        .with_theme(teksilo_core::presets::intui::light())
        .with_text_backend(text);
    tree.add(chart);
    tree.layout(SizeProposal::exact(SIZE.0, SIZE.1));
    tree.render()
}

/// Every glyph's box where it shows, and whether it is turned on its side.
fn glyphs(frame: &RenderFrame) -> Vec<(Rect, bool)> {
    let (mut stack, mut set) = (vec![Transform2D::IDENTITY], Transform2D::IDENTITY);
    let mut out = Vec::new();
    for command in &frame.draw_order {
        match command {
            DrawCommand::PushTransform(t) => {
                stack.push(t.then(stack.last().unwrap()));
                set = Transform2D::IDENTITY;
            }
            DrawCommand::PopTransform => {
                stack.pop();
                set = Transform2D::IDENTITY;
            }
            DrawCommand::SetTransform(t) => set = *t,
            DrawCommand::Glyph(i) => {
                let [x, y, w, h] = frame.glyphs[*i].screen;
                let whole = set.then(stack.last().unwrap());
                let turned = whole.m[0].abs() < 0.01;
                out.push((whole.apply_rect(Rect::new(x, y, w, h)), turned));
            }
            _ => {}
        }
    }
    out
}

fn assert_titles_are_whole_and_clear(frame: &RenderFrame, title: &str, legend: f32) {
    let all = glyphs(frame);
    let turned: Vec<Rect> = all.iter().filter(|g| g.1).map(|g| g.0).collect();
    assert_eq!(turned.len(), title.chars().count(), "the whole y title");
    assert!(
        turned.iter().all(|glyph| glyph.x >= legend - 0.01),
        "on the legend"
    );
    // To a hundredth of a pixel. The mock's lines are taller than the band the
    // charts keep for a line, so the upright text is only read across.
    for (glyph, turned) in &all {
        let across = glyph.x >= -0.01 && glyph.right() <= SIZE.0 + 0.01;
        let down = glyph.y >= -0.01 && glyph.bottom() <= SIZE.1 + 0.01;
        assert!(across && (down || !turned), "{glyph:?} is cut");
    }
    for (upright, _) in all.iter().filter(|g| !g.1) {
        for title in &turned {
            assert!(
                upright.right() <= title.x
                    || title.right() <= upright.x
                    || upright.bottom() <= title.y
                    || title.bottom() <= upright.y,
                "{title:?} is over {upright:?}"
            );
        }
    }
}

#[test]
fn the_y_title_is_whole_and_clear_of_the_tick_labels() {
    for legend in [
        None,
        Some(LegendPosition::Leading),
        Some(LegendPosition::Bottom),
    ] {
        // A leading legend is wider than its one label, of 7 characters.
        let beside = if legend == Some(LegendPosition::Leading) {
            7.0 * 8.0
        } else {
            0.0
        };
        let bar = BarChart::new(model())
            .axis_y(axis("USD (k)"))
            .axis_x(axis("Quarter"))
            .legend(legend.is_some())
            .legend_position(legend.unwrap_or(LegendPosition::Bottom));
        assert_titles_are_whole_and_clear(&draw(bar), "USD (k)", beside);
        let line = LineChart::new(model())
            .axis_y(axis("USD (k)"))
            .axis_x(axis("Quarter"))
            .legend(legend.is_some())
            .legend_position(legend.unwrap_or(LegendPosition::Bottom));
        assert_titles_are_whole_and_clear(&draw(line), "USD (k)", beside);
    }
}

#[test]
fn the_x_title_is_under_tilted_labels() {
    the_x_title_is_under_the_labels_of(axis("Quarter").label_angle(45.0));
}

#[test]
fn the_x_title_is_under_the_labels_of_an_axis_without_a_line() {
    the_x_title_is_under_the_labels_of(axis("Quarter").show_axis_line(false));
}

fn the_x_title_is_under_the_labels_of(axis_x: AxisConfig) {
    let chart = BarChart::new(model())
        .axis_y(axis("USD (k)"))
        .axis_x(axis_x);
    let frame = draw(chart);
    let all = glyphs(&frame);
    // The title's seven glyphs are the last drawn.
    let (labels, title) = all.split_at(all.len() - "Quarter".len());
    let top = title.iter().map(|g| g.0.y).fold(f32::MAX, f32::min);
    for (label, _) in labels {
        // A glyph of the mock is a little higher than the line it is on.
        assert!(label.bottom() <= top + 1.0, "{label:?} reaches {top}");
    }
}
