// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Draws the part with the units of `teksilo::gpu::kit`.

use teksilo::gpu::kit::{Grid, Lines, Look, Marks, Mesh, Palette, Style, View};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, Next};
use teksilo::prelude::*;

use crate::Document;
use crate::part::Dimension;

const FACE: Style = Style(0);
const EDGE: Style = Style(1);
const DIMENSION: Style = Style(2);
const GROUND: Style = Style(3);

/// Everything that lives on the device.
pub struct Resources {
    view: View,
    faces: Mesh,
    edges: Lines,
    dimensions: Lines,
    grid: Grid,
}

pub struct PartRenderer {
    pub document: Document,
    pub palette: Signal<Palette>,
    /// The feature the keyboard is on, by its key.
    pub current: Signal<Option<u64>>,
}

/// The styles of the picture, in the colors of the window.
pub fn styled(palette: &Palette) -> Palette {
    let face = palette.color(TextRole::Secondary).mix(Color::WHITE, 0.35);
    let edge = Look::new(TextRole::Primary).width(1.4).lifted();
    let dimension = Look::new(SurfaceRole::Accent).width(1.4).lifted();
    palette
        .clone()
        .style(FACE, Look::new(face))
        .style(EDGE, edge)
        .style(DIMENSION, dimension)
        .style(GROUND, Look::new(BorderRole::DividerStrong))
}

impl GpuRenderer for PartRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let view = View::new(gpu.device, gpu.target);
        Ok(Resources {
            faces: Mesh::new(&view),
            edges: Lines::new(&view),
            dimensions: Lines::new(&view),
            grid: Grid::new(&view),
            view,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let Resources {
            view,
            faces,
            edges,
            dimensions,
            grid,
        } = resources;
        let doc = &self.document;
        let (part, selected) = (doc.part(), doc.selected());
        // Made again when the part changes.
        faces.sync(part, |list| {
            doc.with_mesh(|mesh| {
                for triangle in mesh.triangles() {
                    let feature = FACE.key(triangle[0].feature);
                    let normals = triangle.map(|v| v.normal);
                    list.smooth(triangle.map(|v| v.position), normals, feature);
                }
            });
        });
        edges.sync(part, |list| {
            doc.with_mesh(|mesh| {
                for &[from, to] in &mesh.edges {
                    list.segment(from, to, EDGE);
                }
            });
        });
        dimensions.sync((part, selected), |list| {
            for d in Dimension::ALL {
                if d.feature() == selected {
                    for [from, to] in part.dimension_lines(d) {
                        list.segment(from, to, DIMENSION);
                    }
                }
            }
        });
        faces.mark(Marks {
            selected: Some(selected as u32),
            hovered: doc.hovered.get().map(|f| f as u32),
            current: self.current.get().map(|key| key as u32),
        });
        let camera = doc.camera.get();
        grid.sync(&camera, GROUND);

        let mut pass = view.begin(frame, &camera, &self.palette.get());
        faces.draw(&mut pass);
        if doc.show_grid.get() {
            grid.draw(&mut pass);
        }
        if doc.show_edges.get() {
            edges.draw(&mut pass);
        }
        dimensions.draw(&mut pass);
        Next::Idle
    }
}
