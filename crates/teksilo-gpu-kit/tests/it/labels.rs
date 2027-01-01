// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What `Labels` draws, read back. They return early without an adapter.

use teksilo_canvas::{Point, Rect};
use teksilo_core::presets::intui;
use teksilo_gpu::GpuView;
use teksilo_gpu_kit::testing::{Pixels, Window};
use teksilo_gpu_kit::{LabelList, LabelSheet, Labels, Lines, Look, Marks, Palette, Points, Style};
use teksilo_tokens::Color;

use crate::support::*;

const NAME: Style = Style(1);

struct Shown {
    sheet: LabelSheet,
    zoom: f64,
    look: Look,
    text_scale: f32,
    lighter: bool,
    marks: Marks,
}

impl Shown {
    /// Red on a blue plate.
    fn new(size: f32) -> Self {
        Self {
            sheet: LabelSheet::new(),
            zoom: 1.0,
            look: Look::new(RED).on(BLUE).width(size),
            text_scale: 1.0,
            lighter: false,
            marks: Marks::default(),
        }
    }

    fn view(self, fill: impl Fn(&mut LabelList) + 'static) -> GpuView {
        let (sheet, of) = (self.sheet.clone(), self.sheet);
        view(
            move |view| Labels::new(view, &sheet).sizes(8.0..=20.0),
            move |view, labels, frame| {
                labels.sync(frame, (), &fill);
                labels.lighter(self.lighter);
                labels.mark(self.marks);
                let palette = Palette::text_scale(on_black(ACTIVE), self.text_scale)
                    .style(NAME, self.look.clone());
                let plan = Plan {
                    zoom: self.zoom,
                    ..PLAN
                };
                labels.draw(&mut view.begin(frame, &plan, &palette));
            },
        )
        .canvas(of.canvas())
    }
}

/// The plate, with the text on it.
fn plate(pixels: &Pixels) -> Option<Rect> {
    let (bounds, _) = found(pixels, |[r, _, b]| r > 100 || b > 100);
    bounds.map(|[left, top, right, bottom]| {
        let (x, y) = (left as f32, top as f32);
        Rect::new(x, y, right as f32 + 1.0 - x, bottom as f32 + 1.0 - y)
    })
}

fn near(a: Rect, b: Rect) -> bool {
    let apart = [
        a.x - b.x,
        a.y - b.y,
        a.right() - b.right(),
        a.bottom() - b.bottom(),
    ];
    apart.iter().all(|v| v.abs() <= 1.0)
}

#[test]
fn a_label_is_under_its_ball_where_the_sheet_says() {
    let shown = Shown::new(12.0);
    let sheet = shown.sheet.clone();
    let view = shown.view(|list| {
        list.under([5.0, 10.0, 0.0], 8.0, "Water", NAME);
    });
    let Some(pixels) = picture_of(view) else {
        return;
    };
    let said = sheet.under(Point::new(55.0, 40.0), 8.0, "Water", 12.0);
    assert!(said.width > 30.0 && said.y == 52.0, "{said:?}");
    let drawn = plate(&pixels).unwrap();
    assert!(near(drawn, said), "{drawn:?} {said:?}");
    let (_, red) = found(&pixels, |[r, _, _]| r > 120);
    assert!(red > 40, "the text is on it: {red}");

    // The right way up.
    let view = Shown::new(20.0).view(|list| {
        list.label([0.0; 3], "....", NAME);
    });
    let (dots, _) = found(&picture_of(view).unwrap(), |[r, _, _]| r > 120);
    assert!(dots.unwrap()[1] > 52, "{dots:?}");

    // In the middle of its position without a ball.
    let view = Shown::new(12.0).view(|list| {
        list.label([0.0; 3], "Water", NAME);
    });
    let drawn = plate(&picture_of(view).unwrap()).unwrap();
    let middle = drawn.center();
    assert!((middle.x - 50.0).abs() < 1.0 && (middle.y - 50.0).abs() < 1.0);
}

#[test]
fn a_text_is_as_large_as_its_style_says_within_bounds() {
    let high = |shown: Shown| {
        let view = shown.view(|list| {
            list.label([0.0; 3], "ab", NAME);
        });
        let pixels = picture_of(view)?;
        Some(plate(&pixels).map_or(0.0, |plate| plate.height))
    };
    let Some(points) = high(Shown::new(10.0)) else {
        return;
    };
    assert_eq!(points, 14.0);
    let larger = Shown {
        text_scale: 1.5,
        ..Shown::new(10.0)
    };
    assert_eq!(high(larger), Some(21.0), "for a user who asked for it");
    let of_the_model = |zoom| {
        let shown = Shown::new(5.0);
        Shown {
            zoom,
            look: shown.look.clone().in_model_units(),
            ..shown
        }
    };
    assert_eq!(high(of_the_model(2.0)), Some(14.0));
    assert_eq!(high(of_the_model(1.0)), Some(0.0), "too small to be read");
    assert_eq!(high(of_the_model(50.0)), Some(28.0), "no larger than 20");
    // A text that is there is not drawn smaller for it, and fewer are while the
    // camera moves.
    let there = |size, lighter| {
        let shown = Shown {
            lighter,
            ..Shown::new(size)
        };
        shown.sheet.want(["ab"]);
        high(shown)
    };
    assert_eq!(there(7.5, false), Some(0.0));
    assert_eq!(there(10.0, true), Some(0.0));
    assert_eq!(there(15.0, true), Some(21.0));
}

#[test]
fn without_a_plate_only_the_text_is_drawn_and_hides_something() {
    let sheet = LabelSheet::new();
    let of = sheet.clone();
    let view = view(
        move |view| (Labels::new(view, &of), Points::new(view)),
        |view, (labels, points), frame| {
            labels.sync(frame, (), |list| {
                list.label([0.0, 0.0, 20.0], "mmm", NAME);
            });
            points.sync((), |list| {
                list.point([0.0, 0.0, 10.0], Style(2));
            });
            let palette = on_black(ACTIVE)
                .style(NAME, Look::new(RED).width(20.0))
                .style(Style(2), Look::new(GREEN).width(60.0));
            let mut pass = view.begin(frame, &PLAN, &palette);
            labels.draw(&mut pass);
            points.draw(&mut pass);
        },
    )
    .canvas(sheet.canvas());
    let Some(pixels) = picture_of(view) else {
        return;
    };
    let (text, red) = found(&pixels, |[r, _, _]| r > 200);
    let [left, top, right, bottom] = text.unwrap();
    assert!(red > 40);
    let (mut green, mut all) = (0, 0);
    for y in top..=bottom {
        for x in left..=right {
            all += 1;
            green += u32::from(pixels.at(x, y) == [0, 255, 0]);
        }
    }
    // What is behind shows between the letters.
    assert!(green * 5 > all, "{green} of {all}");
}

#[test]
fn a_nearer_point_hides_a_label_and_a_farther_one_does_not() {
    let draw = |ball: f32| {
        let sheet = LabelSheet::new();
        let of = sheet.clone();
        let view = view(
            move |view| (Labels::new(view, &of), Points::new(view)),
            move |view, (labels, points), frame| {
                labels.sync(frame, (), |list| {
                    list.under([0.0, 10.0, 0.0], 5.0, "Water", NAME);
                });
                points.sync((), |list| {
                    list.point([0.0, 0.0, ball], Style(2));
                });
                let palette = on_black(ACTIVE)
                    .style(NAME, Look::new(RED).on(BLUE).width(10.0))
                    .style(Style(2), Look::new(GREEN).width(90.0));
                let mut pass = view.begin(frame, &PLAN, &palette);
                labels.draw(&mut pass);
                points.draw(&mut pass);
            },
        )
        .canvas(sheet.canvas());
        Some(plate(&picture_of(view)?).is_some())
    };
    let Some(behind) = draw(50.0) else { return };
    assert!(!behind, "it is hidden");
    // It is as far as the near side of its own ball.
    assert_eq!(draw(5.0), Some(true));
}

#[test]
fn the_state_of_a_label_is_in_its_plate() {
    let draw = |marks: Marks| {
        let shown = Shown {
            marks,
            ..Shown::new(20.0)
        };
        let view = shown.view(|list| {
            list.label([0.0; 3], "ab", NAME.key(3));
        });
        picture_of(view)
    };
    let Some(none) = draw(Marks::default()) else {
        return;
    };
    // At the left of the text, and on the edge.
    let Rect { x, y, .. } = plate(&none).unwrap();
    let (inside, edge) = ((x as u32 + 2, y as u32 + 5), (x as u32, y as u32 + 5));
    assert_eq!(none.at(inside.0, inside.1), [0, 0, 255]);
    let colors = intui::light().colors;
    let byte = |c: Color| [c.r(), c.g(), c.b()].map(|v| (v * 255.0).round() as u8);
    let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 3);
    let selected = draw(Marks {
        selected: Some(3),
        ..Marks::default()
    })
    .unwrap();
    assert!(close(selected.at(inside.0, inside.1), byte(colors.accent)));
    let on_accent = byte(colors.text_on_accent);
    let near = |a: [u8; 3]| a.iter().zip(on_accent).all(|(a, b)| a.abs_diff(b) < 60);
    let (x, y) = (x as u32, y as u32);
    let text = (x + 3..100 - x - 3).flat_map(|x| (y + 3..100 - y - 3).map(move |y| (x, y)));
    let text = text.filter(|&(x, y)| near(selected.at(x, y))).count();
    assert!(text > 10, "the text shows on it: {text}");
    let current = draw(Marks {
        current: Some(3),
        ..Marks::default()
    })
    .unwrap();
    assert_eq!(current.at(inside.0, inside.1), [0, 0, 255]);
    assert!(close(current.at(edge.0, edge.1), byte(colors.text_primary)));
}

/// More texts than the sheet has room for: the nearest are on it, and the view
/// does not draw again and again to have them all.
#[test]
fn a_sheet_that_is_full_is_left_alone() {
    let shown = Shown::new(12.0);
    let sheet = shown.sheet.clone();
    // In units of the model, and all at one place, where a label is asked for
    // whatever hides it.
    let view = shown.view(|list| {
        for i in 0..900 {
            list.label([0.0, 0.0, i as f32 * 0.01], &format!("Number {i}"), NAME);
        }
    });
    let renders = view.handle();
    let Some(mut window) = Window::with_gpu(view, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    window.settle();
    let there = (0..900)
        .filter(|i| {
            let text = format!("Number {i}");
            sheet.under(Point::new(0.0, 0.0), 0.0, &text, 10.0).width > 0.0
        })
        .count();
    assert!(there > 200 && there < 900, "{there}");
    let before = (renders.renders(), sheet.drawn().get());
    window.settle();
    assert_eq!((renders.renders(), sheet.drawn().get()), before);
}

/// A line that goes through the middle of its label has a half nearer than it.
#[test]
fn a_label_in_front_hides_the_nearer_lines_in_front() {
    let sheet = LabelSheet::new();
    let of = sheet.clone();
    let view = view(
        move |view| (Labels::new(view, &sheet), Lines::new(view)),
        |view, (labels, lines), frame| {
            labels.sync(frame, (), |list| {
                list.label([0.0; 3], "Water", NAME);
            });
            lines.sync((), |list| {
                list.segment([-45.0, 0.0, 40.0], [45.0, 0.0, 40.0], Style(2));
            });
            let palette = on_black(ACTIVE)
                .style(NAME, Look::new(BLUE).on(BLUE).width(12.0).in_front())
                .style(Style(2), Look::new(GREEN).width(4.0).in_front());
            let mut pass = view.begin(frame, &PLAN, &palette);
            lines.draw(&mut pass);
            labels.draw(&mut pass);
        },
    );
    let Some(pixels) = picture_of(view.canvas(of.canvas())) else {
        return;
    };
    assert_eq!(pixels.at(50, 50), [0, 0, 255]);
    assert_eq!(pixels.at(10, 50), [0, 255, 0]);
}
