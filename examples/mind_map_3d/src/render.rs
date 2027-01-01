// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the map with the units of `teksilo::gpu::kit`.

use teksilo::gpu::kit::{Labels, Lines, Look, Marks, Motion, Orbit, Palette, Points, Style, View};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, Next};
use teksilo::prelude::*;

use crate::document::{Document, READING, SMALLEST, TEXT_PER_RADIUS};
use crate::graph::{RADII, radius};

const LINK: Style = Style(0);

/// Of the nodes at a depth: how large they are. Each has its own color.
fn ball(depth: i32) -> Style {
    Style(1 + (depth as usize).min(RADII - 1) as u8)
}

/// Of their names, which are larger where they are.
fn name(depth: i32) -> Style {
    Style(ball(depth).0 + RADII as u8)
}

/// Everything that lives on the device.
pub struct Resources {
    view: View,
    nodes: Points,
    names: Labels,
    links: Lines,
}

pub struct MapRenderer {
    pub doc: Document,
    pub palette: Signal<Palette>,
    pub motion: Motion<Orbit>,
}

/// The styles of the picture, in the colors of the window.
pub fn styled(palette: &Palette) -> Palette {
    let link = Look::new(TextRole::Secondary).width(1.3);
    let mut palette = palette.clone().style(LINK, link);
    for depth in 0..RADII as i32 {
        let radius = radius(depth);
        let node = Look::new(TextRole::Secondary).width(2.0 * radius);
        let text = Look::new(TextRole::Primary)
            .on(SurfaceRole::Raised)
            .width(radius * TEXT_PER_RADIUS);
        palette = palette
            .style(ball(depth), node.in_model_units())
            .style(name(depth), text.in_model_units());
    }
    palette
}

/// The color of a branch of the map.
fn color(hue: Option<f32>) -> Color {
    match hue {
        Some(hue) => Color::from_hsv(hue * 360.0, 0.6, 0.8),
        None => Color::from_rgb(0.7, 0.7, 0.7),
    }
}

impl GpuRenderer for MapRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let view = View::new(gpu.device, gpu.target);
        Ok(Resources {
            nodes: Points::new(&view),
            names: Labels::new(&view, &self.doc.names).sizes(SMALLEST..=READING),
            links: Lines::new(&view),
            view,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let Resources {
            view,
            nodes,
            names,
            links,
        } = resources;
        let (doc, camera) = (&self.doc, self.doc.camera.get());
        let (moving, next) = self.motion.moving(camera);

        // Made again when the map changes.
        let (graph, version) = (doc.graph(), doc.version.get());
        nodes.sync(version, |list| {
            for (key, node) in graph.nodes() {
                let paint = ball(node.depth).color(color(node.hue));
                list.point(node.at, paint.key(key as u32));
            }
        });
        names.sync(frame, version, |list| {
            for (key, node) in graph.nodes() {
                let paint = name(node.depth).key(key as u32);
                list.under(node.at, node.radius(), &node.name, paint);
            }
        });
        links.sync(version, |list| {
            for (_, node) in graph.nodes() {
                if let Some(above) = node.parent.and_then(|parent| graph.node(parent)) {
                    // From one surface to the other.
                    let along = (node.at - above.at).normalize();
                    let from = above.at + along * above.radius();
                    list.segment(from, node.at - along * node.radius(), LINK);
                }
            }
        });
        let marks = Marks {
            selected: doc.selected().map(|key| key as u32),
            hovered: doc.hovered.get().map(|key| key as u32),
            current: doc.current.get().map(|key| key as u32),
        };
        nodes.mark(marks);
        names.mark(marks);
        names.lighter(moving);

        let mut pass = view.begin(frame, &camera, &self.palette.get());
        nodes.draw(&mut pass);
        names.draw(&mut pass);
        links.draw(&mut pass);
        next
    }
}
