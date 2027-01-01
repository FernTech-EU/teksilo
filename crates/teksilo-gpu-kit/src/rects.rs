// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use bytemuck::{Pod, Zeroable};
use teksilo_gpu::{GpuFrame, wgpu};

use crate::batch::{Batch, List, Marks, Shared};
use crate::math::V3;
use crate::palette::{Paint, PaintData};
use crate::view::{Pass, View};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Item {
    corners: [[f32; 2]; 2],
    paint: PaintData,
}

/// Rectangles to give a [`Rects`]. Plain data, which a thread can fill when
/// there are many: 28 bytes a rectangle.
#[derive(Debug, Clone, Default)]
pub struct RectList {
    origin: V3,
    items: Vec<Item>,
}

impl RectList {
    /// Count every position from `origin`: see
    /// [`LineList::origin`](crate::LineList::origin).
    pub fn origin(&mut self, origin: impl Into<[f64; 2]>) -> &mut Self {
        let [x, y] = origin.into();
        self.origin = [x, y, 0.0];
        self
    }

    /// The one between two opposite corners. It may be much larger than the
    /// picture.
    pub fn rect(
        &mut self,
        from: impl Into<[f32; 2]>,
        to: impl Into<[f32; 2]>,
        paint: impl Into<Paint>,
    ) -> &mut Self {
        self.items.push(Item {
            corners: [from.into(), to.into()],
            paint: paint.into().into(),
        });
        self
    }
}

impl List for RectList {
    fn origin(&self) -> V3 {
        self.origin
    }

    fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.items)
    }

    fn count(&self) -> u32 {
        self.items.len() as u32
    }
}

/// Rectangles on the plane a camera looks straight at:
/// [`PanZoom`](crate::PanZoom) or two [`Axis`](crate::Axis). Their style gives
/// their color and [rounds](crate::Look::rounded) their corners.
///
/// One that is thinner than a pixel gets lighter. What is selected has a frame,
/// and so has what the keyboard is on, in dashes: with a color without alpha,
/// there is the frame alone.
pub struct Rects {
    batch: Batch<RectList>,
    /// Of the last [`write`](Self::write), for its memory.
    list: RectList,
}

impl Rects {
    /// Rectangles of this view alone.
    pub fn new(view: &View) -> Self {
        let strip = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let items = wgpu::VertexBufferLayout {
            array_stride: size_of::<Item>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4, 3 => Uint32, 4 => Uint32
            ],
        };
        let pipeline = view.unit_pipeline("rect", strip, items, None);
        Self {
            batch: Batch::new(view, pipeline, Shared::default()),
            list: RectList::default(),
        }
    }

    /// Show the rectangles of `version`: see [`Lines::sync`](crate::Lines::sync).
    pub fn sync<V: PartialEq + 'static>(&mut self, version: V, fill: impl FnOnce(&mut RectList)) {
        self.batch.sync(version, fill);
    }

    /// Show the rectangles `fill` lists, in this picture: for a list made from
    /// so much that any picture has a new one. With an origin near what shows,
    /// it is exact at any zoom.
    pub fn write(&mut self, frame: &GpuFrame<'_>, fill: impl FnOnce(&mut RectList)) {
        self.list.items.clear();
        self.list.origin = Default::default();
        fill(&mut self.list);
        self.batch.write(frame, &self.list);
    }

    /// Show the state of some of them.
    pub fn mark(&mut self, marks: Marks) {
        self.batch.marks = marks;
    }

    /// Once per picture: see [`Lines::draw`](crate::Lines::draw).
    pub fn draw(&self, pass: &mut Pass<'_>) {
        if let Some(count) = self.batch.bind(pass) {
            pass.draw(0..4, 0..count);
        }
    }
}
