// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use bytemuck::{Pod, Zeroable};
use teksilo_gpu::wgpu;

use crate::batch::{Batch, List, Marks, Shared};
use crate::math::{V3, cross, normalize, sub};
use crate::palette::{Paint, PaintData};
use crate::view::{Pass, View};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    /// The last one is not read.
    normal: [i16; 4],
    paint: PaintData,
}

/// Triangles to give a [`Mesh`]. Plain data, which a thread can fill when there
/// are many: 96 bytes a triangle.
///
/// A triangle is seen from the side its corners turn counter-clockwise on, and
/// not from the other.
#[derive(Debug, Clone, Default)]
pub struct MeshList {
    origin: V3,
    vertices: Vec<Vertex>,
}

/// A mesh that several views show: see [`Shared`].
pub type MeshBuffer = Shared<MeshList>;

impl MeshList {
    /// See [`LineList::origin`](crate::LineList::origin).
    pub fn origin(&mut self, origin: impl Into<[f64; 3]>) -> &mut Self {
        self.origin = origin.into();
        self
    }

    /// A flat triangle.
    pub fn triangle(
        &mut self,
        corners: [impl Into<[f32; 3]>; 3],
        paint: impl Into<Paint>,
    ) -> &mut Self {
        let corners = corners.map(Into::into);
        let [a, b, c] = corners.map(|corner| corner.map(f64::from));
        let normal = normalize(cross(sub(b, a), sub(c, a))).map(|v| v as f32);
        self.smooth(corners, [normal; 3], paint)
    }

    /// A triangle of a rounded surface, with the normal of the surface at each
    /// corner.
    pub fn smooth(
        &mut self,
        corners: [impl Into<[f32; 3]>; 3],
        normals: [impl Into<[f32; 3]>; 3],
        paint: impl Into<Paint>,
    ) -> &mut Self {
        let paint = paint.into().into();
        let corners = corners.map(Into::into).into_iter();
        for (position, normal) in corners.zip(normals.map(Into::into)) {
            let [x, y, z] = normal.map(|v| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16);
            self.vertices.push(Vertex {
                position,
                normal: [x, y, z, 0],
                paint,
            });
        }
        self
    }
}

impl List for MeshList {
    fn origin(&self) -> V3 {
        self.origin
    }

    fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.vertices)
    }

    fn count(&self) -> u32 {
        self.vertices.len() as u32
    }
}

/// Lit triangles.
pub struct Mesh(Batch<MeshList>);

impl Mesh {
    /// A mesh of this view alone.
    pub fn new(view: &View) -> Self {
        Self::shared(view, &MeshBuffer::default())
    }

    /// A mesh that other views show too.
    pub fn shared(view: &View, buffer: &MeshBuffer) -> Self {
        let one_side = wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        };
        let items = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Snorm16x4, 2 => Unorm8x4, 3 => Uint32, 4 => Uint32
            ],
        };
        let pipeline = view.unit_pipeline("mesh", one_side, items, None);
        Self(Batch::new(view, pipeline, buffer.clone()))
    }

    /// See [`Lines::sync`](crate::Lines::sync).
    pub fn sync<V: PartialEq + 'static>(&mut self, version: V, fill: impl FnOnce(&mut MeshList)) {
        self.0.sync(version, fill);
    }

    /// Show the state of some of its parts.
    pub fn mark(&mut self, marks: Marks) {
        self.0.marks = marks;
    }

    /// Once per picture, as [`Lines::draw`](crate::Lines::draw).
    pub fn draw(&self, pass: &mut Pass<'_>) {
        if let Some(count) = self.0.bind(pass) {
            pass.draw(0..count, 0..1);
        }
    }
}
