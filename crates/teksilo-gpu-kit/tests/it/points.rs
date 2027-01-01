// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What `Points` draws, read back. They return early without an adapter.

use teksilo_gpu_kit::testing::Pixels;
use teksilo_gpu_kit::{Look, Marks, Orbit, Points, Style};

use crate::support::*;

const BLUE_DOT: Style = Style(0);

fn points(at: Vec<[f32; 3]>, zoom: f64, look: Look, marks: Marks) -> Option<Pixels> {
    picture(Points::new, move |view, points, frame| {
        points.sync((), |list| {
            for (key, at) in at.iter().enumerate() {
                list.point(*at, BLUE_DOT.key(key as u32));
            }
        });
        points.mark(marks);
        let palette = on_black(ACTIVE).style(BLUE_DOT, look.clone());
        points.draw(&mut view.begin(frame, &Plan { zoom, ..PLAN }, &palette));
    })
}

#[test]
fn a_point_is_a_disc_as_wide_as_its_style_says() {
    let one = |zoom, look| points(vec![[0.0; 3]], zoom, look, Marks::default());
    let Some(pixels) = one(2.0, Look::new(BLUE).width(20.0)) else {
        return;
    };
    let (bounds, count) = found(&pixels, is_blue);
    assert_eq!(bounds, Some([40, 40, 59, 59]));
    let expected = std::f32::consts::PI * 100.0;
    assert!((count as f32 - expected).abs() < 12.0, "{count} pixels");

    // In units of the model it grows with the zoom, and its middle faces the
    // light here.
    let ball = Look::new(BLUE).width(20.0).in_model_units();
    let pixels = one(2.0, ball).unwrap();
    assert_eq!(pixels.at(50, 50), [0, 0, 255]);
    let (bounds, _) = found(&pixels, |[_, _, b]| b > 0);
    assert_eq!(bounds, Some([30, 30, 69, 69]));
    let [_, _, edge] = pixels.at(50, 31);
    assert!(edge > 100 && edge < 220, "lit as a ball: {edge}");
}

/// No pixel is on the wrong side of these circles by more than `most`.
fn are_round(pixels: &Pixels, middles: &[[f32; 2]], width: f32, most: f32) {
    for (x, y) in (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y))) {
        let (to_x, to_y) = (x as f32 + 0.5, y as f32 + 0.5);
        let apart = middles.iter().map(|[x, y]| (to_x - x).hypot(to_y - y));
        let out = apart.fold(f32::INFINITY, f32::min) - width / 2.0;
        if out.abs() > most {
            let blue = is_blue(pixels.at(x, y));
            assert_eq!(blue, out < 0.0, "{width} wide, {out} out at {x} {y}");
        }
    }
}

/// The smallest are squares, which cover what a round one does.
#[test]
fn a_disc_of_any_size_is_round_and_in_its_place() {
    // Sixteen of them, each at another place in its pixel.
    let at = (0..16).map(|i| [(i % 4) as f32 * 23.3 - 35.0, (i / 4) as f32 * 23.3 - 35.0]);
    let at: Vec<[f32; 2]> = at.collect();
    let middles: Vec<[f32; 2]> = at.iter().map(|[x, y]| [50.0 + x, 50.0 - y]).collect();
    for width in [2.0, 3.0, 3.1, 4.5, 6.0, 6.1, 12.0, 20.0, 24.0] {
        let look = Look::new(BLUE).width(width);
        let at = at.iter().map(|[x, y]| [*x, *y, 0.0]).collect();
        let Some(pixels) = points(at, 1.0, look, Marks::default()) else {
            return;
        };
        let most = if width > 3.0 { 0.25 } else { 0.45 };
        are_round(&pixels, &middles, width, most);
    }
}

/// A list tells how large its largest is, whichever point that one is.
#[test]
fn a_large_disc_is_round_beside_small_ones() {
    let Some(pixels) = picture(Points::new, move |view, points, frame| {
        points.sync((), |list| {
            list.point([-48.0, -48.0, 0.0], Style(1));
            list.point([0.0; 3], BLUE_DOT);
            list.point([48.0, 48.0, 0.0], Style(1));
        });
        let palette = on_black(ACTIVE)
            .style(Style(1), Look::new(RED).width(2.0))
            .style(BLUE_DOT, Look::new(BLUE).width(96.0));
        points.draw(&mut view.begin(frame, &PLAN, &palette));
    }) else {
        return;
    };
    are_round(&pixels, &[[50.0, 50.0]], 96.0, 0.25);
}

/// Its ring is as round and as wide as the one of a large point.
#[test]
fn a_small_point_that_is_selected_has_a_ring() {
    let Some(pixels) = picture(Points::new, move |view, points, frame| {
        points.sync((), |list| {
            list.point([0.0; 3], BLUE_DOT.key(0).selected(true));
        });
        let palette = on_black(ACTIVE).style(BLUE_DOT, Look::new(BLUE).width(2.0));
        points.draw(&mut view.begin(frame, &PLAN, &palette));
    }) else {
        return;
    };
    let marked = |list: [u8; 3]| list != [0, 0, 0];
    let (bounds, _) = found(&pixels, marked);
    assert_eq!(bounds, Some([46, 46, 53, 53]));
    assert!(!marked(pixels.at(46, 46)), "round");
}

#[test]
fn a_point_is_never_under_a_pixel() {
    // Wherever it is in its pixel.
    let at = |i: i32| {
        [
            (i % 7) as f32 * 9.13 - 30.0,
            (i / 7) as f32 * 9.37 - 30.0,
            0.0,
        ]
    };
    let look = Look::new(BLUE).width(0.01);
    let Some(pixels) = points((0..49).map(at).collect(), 1.0, look, Marks::default()) else {
        return;
    };
    for i in 0..49 {
        let [x, y, _] = at(i);
        let (x, y) = ((50.0 + x) as u32, (50.0 - y) as u32);
        assert!(is_blue(pixels.at(x, y)), "{i}: {:?}", pixels.at(x, y));
    }
}

#[test]
fn the_state_of_a_point_is_a_ring_around_it_and_it_keeps_its_color() {
    let look = Look::new(BLUE).width(20.0);
    let both = Marks {
        selected: Some(0),
        current: Some(0),
        hovered: None,
    };
    let Some(pixels) = points(vec![[0.0; 3]], 1.0, look.clone(), both) else {
        return;
    };
    assert!(is_blue(pixels.at(50, 50)) && is_blue(pixels.at(50, 42)));
    let theme = teksilo_core::presets::intui::light();
    let byte = |c: teksilo_tokens::Color| [c.r(), c.g(), c.b()].map(|v| (v * 255.0).round() as u8);
    let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 3);
    // The radius is 10, and each ring 3 points: the one of the selection is
    // inside.
    let (accent, ink) = (pixels.at(50, 38), pixels.at(50, 35));
    assert!(close(accent, byte(theme.colors.accent)), "{accent:?}");
    assert!(close(ink, byte(theme.colors.text_primary)), "{ink:?}");
    assert_eq!(pixels.at(50, 32), [0, 0, 0]);

    // Another point has none.
    let other = Marks {
        selected: Some(7),
        ..Marks::default()
    };
    let pixels = points(vec![[0.0; 3]], 1.0, look, other).unwrap();
    assert_eq!(pixels.at(50, 38), [0, 0, 0]);
}

#[test]
fn a_nearer_point_hides_the_others_whatever_their_order() {
    let at = [[0.0, 0.0, 50.0], [5.0, 0.0, 0.0]];
    let Some(pixels) = picture(Points::new, move |view, points, frame| {
        points.sync((), |list| {
            list.point(at[0], BLUE_DOT.color(GREEN));
            list.point(at[1], BLUE_DOT.color(RED));
        });
        let palette = on_black(ACTIVE).style(BLUE_DOT, Look::new(BLUE).width(20.0));
        points.draw(&mut view.begin(frame, &PLAN, &palette));
    }) else {
        return;
    };
    assert_eq!(pixels.at(55, 50), [0, 255, 0]);
    assert_eq!(pixels.at(63, 50), [255, 0, 0]);
}

/// The light comes from above whatever side the ball is seen from.
#[test]
fn a_ball_is_lit_from_the_light_and_not_from_the_eye() {
    for yaw in [0.0, 1.0, 3.0] {
        let mut orbit = Orbit::new([0.0; 3], 10.0);
        (orbit.yaw, orbit.pitch) = (yaw, 0.0);
        let Some(pixels) = picture(Points::new, move |view, points, frame| {
            points.sync((), |list| {
                list.point([0.0; 3], BLUE_DOT);
            });
            let palette =
                on_black(ACTIVE).style(BLUE_DOT, Look::new(BLUE).width(6.0).in_model_units());
            points.draw(&mut view.begin(frame, &orbit, &palette));
        }) else {
            return;
        };
        let [top, bottom] = [30, 70].map(|y| i32::from(pixels.at(50, y)[2]));
        assert!(top > bottom + 20, "{yaw}: {top} {bottom}");
    }
}
