// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use bytemuck::{Pod, Zeroable};
use teksilo_gpu::wgpu;

use crate::batch::{Batch, List, Marks, Shared};
use crate::math::V3;
use crate::palette::{Paint, PaintData};
use crate::view::{Pass, View};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Segment {
    ends: [[f32; 3]; 2],
    paint: PaintData,
}

/// Lines to give a [`Lines`]. Plain data, which a thread can fill when there
/// are many: 36 bytes a segment.
#[derive(Debug, Clone, Default)]
pub struct LineList {
    origin: V3,
    segments: Vec<Segment>,
}

/// Lines that several views show: see [`Shared`].
pub type LineBuffer = Shared<LineList>;

impl LineList {
    /// Count every position from `origin`. Give one near the lines where the
    /// positions of the world are too large for an `f32`, a map's for example.
    pub fn origin(&mut self, origin: impl Into<[f64; 3]>) -> &mut Self {
        self.origin = origin.into();
        self
    }

    /// A line between two points.
    pub fn segment(
        &mut self,
        from: impl Into<[f32; 3]>,
        to: impl Into<[f32; 3]>,
        paint: impl Into<Paint>,
    ) -> &mut Self {
        self.segments.push(Segment {
            ends: [from.into(), to.into()],
            paint: paint.into().into(),
        });
        self
    }

    /// A line from each point to the next.
    pub fn polyline<P: Into<[f32; 3]>>(
        &mut self,
        points: impl IntoIterator<Item = P>,
        paint: impl Into<Paint>,
    ) -> &mut Self {
        let paint = paint.into();
        let mut points = points.into_iter().map(Into::into);
        let Some(mut from) = points.next() else {
            return self;
        };
        for to in points {
            self.segment(from, to, paint);
            from = to;
        }
        self
    }
}

impl List for LineList {
    fn origin(&self) -> V3 {
        self.origin
    }

    fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.segments)
    }

    fn count(&self) -> u32 {
        self.segments.len() as u32
    }
}

/// Lines with round ends and joins. Their style gives their width, in logical
/// points or in units of the model, and never less than a pixel.
///
/// Two segments of a polyline cover the same pixels where they join, which shows
/// where their color lets one see through and nothing of the depth hides the
/// second one, as in a [flat](View::flat) view.
pub struct Lines(Batch<LineList>);

impl Lines {
    /// Lines of this view alone.
    pub fn new(view: &View) -> Self {
        Self::shared(view, &LineBuffer::default())
    }

    /// Lines that other views show too.
    pub fn shared(view: &View, buffer: &LineBuffer) -> Self {
        let strip = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let items = wgpu::VertexBufferLayout {
            array_stride: size_of::<Segment>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Uint32, 4 => Uint32
            ],
        };
        let pipeline = view.unit_pipeline("line", strip, items, None);
        Self(Batch::new(view, pipeline, buffer.clone()))
    }

    /// Show the lines of `version`: `fill` lists them if it is not the version
    /// shown already. What they are made from is a good version, and so is a
    /// number the application counts up.
    pub fn sync<V: PartialEq + 'static>(&mut self, version: V, fill: impl FnOnce(&mut LineList)) {
        self.0.sync(version, fill);
    }

    /// Show the state of some of them.
    pub fn mark(&mut self, marks: Marks) {
        self.0.marks = marks;
    }

    /// Once per picture: the second time in one would move the first. Two
    /// [`shared`](Self::shared) units draw the same lines twice.
    pub fn draw(&self, pass: &mut Pass<'_>) {
        if let Some(count) = self.0.bind(pass) {
            pass.draw(0..16, 0..count);
        }
    }
}
