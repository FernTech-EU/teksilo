// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use bytemuck::{Pod, Zeroable};
use teksilo_gpu::wgpu;

use crate::batch::{Batch, List, Marks, Shared};
use crate::math::V3;
use crate::palette::{Paint, PaintData, SELECTED};
use crate::view::{Pass, View};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Dot {
    at: [f32; 3],
    paint: PaintData,
}

/// Points to give a [`Points`]. Plain data, which a thread can fill when there
/// are many: 24 bytes a point.
#[derive(Debug, Clone, Default)]
pub struct PointList {
    origin: V3,
    points: Vec<Dot>,
    /// A bit each, and [`SELECTED`] above them.
    styles: u32,
}

/// Points that several views show: see [`Shared`].
pub type PointBuffer = Shared<PointList>;

impl PointList {
    /// Count every position from `origin`: see
    /// [`LineList::origin`](crate::LineList::origin).
    pub fn origin(&mut self, origin: impl Into<[f64; 3]>) -> &mut Self {
        self.origin = origin.into();
        self
    }

    /// One point.
    pub fn point(&mut self, at: impl Into<[f32; 3]>, paint: impl Into<Paint>) -> &mut Self {
        let paint = PaintData::from(paint.into());
        self.styles |= 1 << (paint.style & 15) | (paint.style & SELECTED) << 16;
        self.points.push(Dot {
            at: at.into(),
            paint,
        });
        self
    }
}

impl List for PointList {
    fn origin(&self) -> V3 {
        self.origin
    }

    fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.points)
    }

    fn count(&self) -> u32 {
        self.points.len() as u32
    }

    fn styles(&self) -> u32 {
        self.styles
    }
}

/// Points, as wide as their style says and never less than a pixel: flat discs
/// where that is in logical points, lit balls where it is in units of the
/// model.
///
/// A ball is a disc that faces the eye, as far as its center: what goes through
/// a ball is cut there.
///
/// Small discs cost the least: a few million of them, up to 3 logical points
/// wide and with no state to show, take what half a million larger ones do.
pub struct Points(Batch<PointList>);

impl Points {
    /// Points of this view alone.
    pub fn new(view: &View) -> Self {
        Self::shared(view, &PointBuffer::default())
    }

    /// Points that other views show too.
    pub fn shared(view: &View, buffer: &PointBuffer) -> Self {
        let strip = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let items = wgpu::VertexBufferLayout {
            array_stride: size_of::<Dot>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 2 => Unorm8x4, 3 => Uint32, 4 => Uint32
            ],
        };
        let pipeline = view.unit_pipeline("point", strip, items, None);
        Self(Batch::new(view, pipeline, buffer.clone()))
    }

    /// Show the points of `version`: see [`Lines::sync`](crate::Lines::sync).
    pub fn sync<V: PartialEq + 'static>(&mut self, version: V, fill: impl FnOnce(&mut PointList)) {
        self.0.sync(version, fill);
    }

    /// Show the state of some of them.
    pub fn mark(&mut self, marks: Marks) {
        self.0.marks = marks;
    }

    /// Once per picture: see [`Lines::draw`](crate::Lines::draw).
    pub fn draw(&mut self, pass: &mut Pass<'_>) {
        let corners = self.corners(pass);
        self.0.sizes[0] = corners as f32;
        if let Some(count) = self.0.bind(pass) {
            pass.draw(0..corners, 0..count);
        }
    }

    /// How many make the largest of them round, to a quarter of a pixel. Most of
    /// what a small point costs is its corners.
    fn corners(&self, pass: &Pass<'_>) -> u32 {
        let styles = self.0.styles();
        // A ring is around a disc, and the light is the one of a ball.
        if self.0.marks != Marks::default() || styles >> 16 != 0 {
            return 32;
        }
        let of_list = pass.globals.palette.styles.iter().enumerate();
        let radius = of_list
            .filter(|(n, _)| styles >> n & 1 != 0)
            .map(|(_, style)| match style.in_model_units {
                0 => style.width * 0.5,
                _ => f32::INFINITY,
            })
            .fold(0.0, f32::max);
        match radius * pass.globals.scale * pass.globals.scales[1] {
            ..=1.5 => 4,
            ..=3.0 => 8,
            ..=12.0 => 16,
            _ => 32,
        }
    }
}
