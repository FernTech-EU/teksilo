// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the scan and its measures with the units of `teksilo::gpu::kit`, and
//! no shader of its own.

use teksilo::gpu::kit::{
    Labels, LineList, Lines, Look, Marks, Motion, Orbit, Palette, PointList, Points, Style, View,
};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, Next};
use teksilo::prelude::*;

use crate::document::{Document, TEXT};
use crate::scan::{HIGHEST, SIDE, SITE, Tile};

const DOT: Style = Style(0);
const LINE: Style = Style(1);
const END: Style = Style(2);
const LENGTH: Style = Style(3);

/// Of the points of a tile, one of these many is enough for a picture of a
/// camera that moves. They are larger then.
const PART: usize = 4;
/// From how many points on.
const MANY: usize = if cfg!(test) { 100_000 } else { 2_000_000 };
/// And only where the points are this near to one another on the screen, in
/// logical points: seen from nearer, those left out would be missed.
const DENSE: f64 = 0.75;

/// Everything that lives on the device.
pub struct Resources {
    view: View,
    /// A tile each, in the order they came: the part for a camera that moves,
    /// and the rest.
    tiles: Vec<[Points; 2]>,
    measures: Lines,
    lengths: Labels,
    /// Of the next measure.
    line: Lines,
    ends: Points,
}

pub struct ScanRenderer {
    pub doc: Document,
    pub palette: Signal<Palette>,
    pub motion: Motion<Orbit>,
}

/// The styles of the picture, in the colors of the window.
pub fn styled(palette: &Palette) -> Palette {
    let length = Look::new(TextRole::Primary).on(SurfaceRole::Raised);
    palette
        .clone()
        .style(DOT, Look::new(TextRole::Primary).width(2.0))
        .style(LINE, Look::new(TextRole::Primary).width(2.5).in_front())
        .style(END, Look::new(TextRole::Primary).width(9.0).in_front())
        .style(LENGTH, length.width(TEXT).in_front())
}

/// The color of a height, from dark blue to yellow: colors that people who
/// confuse red and green tell apart, and whose lightness goes up with it.
pub fn color(height: f32) -> Color {
    const STEPS: [[f32; 3]; 5] = [
        [0.28, 0.16, 0.47],
        [0.23, 0.32, 0.55],
        [0.13, 0.57, 0.55],
        [0.37, 0.79, 0.38],
        [0.99, 0.91, 0.15],
    ];
    // Most of it is near the ground.
    let at = (height / HIGHEST).clamp(0.0, 1.0).sqrt() * 3.999;
    let (from, to) = (STEPS[at as usize], STEPS[at as usize + 1]);
    let [r, g, b] = [0, 1, 2].map(|n| from[n] + (to[n] - from[n]) * at.fract());
    Color::from_rgb(r, g, b)
}

/// One of the two parts of a tile.
fn list(tile: &Tile, part: usize, list: &mut PointList) {
    list.origin(tile.origin);
    for (n, dot) in tile.dots.iter().enumerate() {
        if (n % PART != 0) as usize == part {
            let color = color(dot.at[2] + 2.0);
            let [r, g, b] = [color.r(), color.g(), color.b()].map(|v| v * dot.light);
            list.point(dot.at, DOT.color(Color::from_rgb(r, g, b)));
        }
    }
}

/// From the corner of the site, where an `f32` is exact.
fn on_site(at: [f64; 3]) -> [f32; 3] {
    [0, 1, 2].map(|n| (at[n] - SITE[n]) as f32)
}

impl GpuRenderer for ScanRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let view = View::new(gpu.device, gpu.target);
        Ok(Resources {
            tiles: Vec::new(),
            measures: Lines::new(&view),
            lengths: Labels::new(&view, &self.doc.lengths),
            line: Lines::new(&view),
            ends: Points::new(&view),
            view,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let Resources {
            view,
            tiles,
            measures,
            lengths,
            line,
            ends,
        } = resources;
        let (doc, camera) = (&self.doc, self.doc.camera.get());
        let (moving, mut next) = self.motion.moving(camera);

        // One more tile a picture: 80 000 points take the thread of the window a
        // few milliseconds, all of them a fifth of a second.
        let scan = doc.tiles();
        if let Some(tile) = scan.get(tiles.len()) {
            tiles.push([0, 1].map(|part| {
                let mut points = Points::new(view);
                points.sync((), |to| list(tile, part, to));
                points
            }));
            if tiles.len() < scan.len() {
                next = Next::NextFrame;
            }
        }

        // Made again when the measures change.
        let version = doc.version.get();
        measures.sync(version, |list: &mut LineList| {
            list.origin(SITE);
            for measure in doc.all() {
                let [a, b] = measure.ends.map(on_site);
                list.segment(a, b, LINE.key(measure.key));
            }
        });
        lengths.sync(frame, version, |list| {
            list.origin(SITE);
            for measure in doc.all() {
                let paint = LENGTH.key(measure.key);
                list.label(on_site(measure.middle()), &measure.length(), paint);
            }
        });
        let marks = Marks {
            selected: doc.selected().map(|measure| measure.key),
            current: doc.current.get(),
            ..Marks::default()
        };
        measures.mark(marks);
        lengths.mark(marks);

        // And the next one, which follows the pointer.
        let (first, under) = (doc.first.get(), doc.under.get());
        line.sync((first, under), |list| {
            list.origin(SITE);
            if let (Some(a), Some(b)) = (first, under) {
                list.segment(on_site(a), on_site(b), LINE);
            }
        });
        ends.sync((version, first, under), |list| {
            list.origin(SITE);
            let measured = doc.all().into_iter().flat_map(|m| m.ends);
            for end in measured.chain(first).chain(under) {
                list.point(on_site(end), END);
            }
        });

        // A lighter picture while the camera moves.
        let ((width, height), scale) = (frame.size(), frame.scale());
        let size = Size::new(width as f32 / scale, height as f32 / scale);
        let points = doc.points.get();
        let apart = f64::from(SIDE) / (points as f64).sqrt();
        let dense = camera
            .points_per_unit(camera.target, size)
            .is_some_and(|per_meter| apart * per_meter < DENSE);
        let lighter = moving && dense && points > MANY;
        let palette = self.palette.get();
        let palette = match lighter {
            true => palette.style(DOT, Look::new(TextRole::Primary).width(3.0)),
            false => palette,
        };
        let mut pass = view.begin(frame, &camera, &palette);
        for ([part, rest], tile) in tiles.iter_mut().zip(&*scan) {
            if !tile.shows(&camera, size) {
                continue;
            }
            part.draw(&mut pass);
            if !lighter {
                rest.draw(&mut pass);
            }
        }
        measures.draw(&mut pass);
        line.draw(&mut pass);
        ends.draw(&mut pass);
        lengths.draw(&mut pass);
        next
    }
}
