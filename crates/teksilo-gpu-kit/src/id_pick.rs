// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use teksilo_canvas::Point;
use teksilo_gpu::{GpuFrame, GpuTarget, wgpu};

use crate::view::{Shader, View};

/// How far from the pointer an item is found, in device pixels, and the side of
/// the square that is drawn around it.
const MIDDLE: u32 = 7;
const SIDE: u32 = 2 * MIDDLE + 1;
const ROW: u32 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;

/// What is under the pointer, as the GPU draws it: for items that only a shader
/// of the application's own knows the shape of, or too many to go through.
///
/// Such a shader draws the number of each item in the place of its color, for a
/// few pixels around the pointer. The answer comes some frames later.
pub struct IdPick {
    ids: wgpu::Texture,
    back: wgpu::Buffer,
    globals: wgpu::BindGroup,
}

impl IdPick {
    /// Keep it with the units of `view`.
    pub fn new(view: &View) -> Self {
        let side = wgpu::Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 1,
        };
        Self {
            ids: view.device().create_texture(&wgpu::TextureDescriptor {
                label: Some("teksilo_gpu_kit ids"),
                size: side,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            }),
            back: view.device().create_buffer(&wgpu::BufferDescriptor {
                label: Some("teksilo_gpu_kit ids"),
                size: u64::from(ROW * SIDE),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            globals: view.group().clone(),
        }
    }

    /// The pipeline that draws the ids: as [`View::pipeline`], but the fragment
    /// function returns a `u32`, 0 where there is nothing. There is no depth:
    /// what is drawn last is found.
    pub fn pipeline(view: &View, shader: &Shader<'_>) -> wgpu::RenderPipeline {
        view.pipeline_for(shader, FORMAT.into(), GpuTarget::new(FORMAT, None, 1))
    }

    /// Draw the ids around `at`, in logical points from the corner of the view,
    /// and say later which one is the nearest, within 7 device pixels. `None` is
    /// nothing there.
    ///
    /// Call it in [`render`](teksilo_gpu::GpuRenderer::render), before
    /// [`View::begin`]: it shows what that camera sees. `draw` has the view as
    /// group 0.
    pub fn pick(
        &self,
        frame: &mut GpuFrame<'_>,
        at: Point,
        draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
        answer: impl FnOnce(Option<u32>) + 'static,
    ) {
        let ((width, height), scale) = (frame.size(), frame.scale());
        let ids = self.ids.create_view(&Default::default());
        let mut pass = frame
            .encoder()
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("teksilo_gpu_kit ids"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &ids,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        // The picture, moved so that the pointer is in the middle of the square,
        // or beside the square for a pointer far out of the view: a viewport has
        // a largest place.
        let [left, top] = [(at.x, width), (at.y, height)].map(|(at, side)| {
            let (least, most) = (-((side + SIDE) as f32), SIDE as f32);
            (MIDDLE as f32 - (at * scale).floor()).clamp(least, most)
        });
        pass.set_viewport(left, top, width as f32, height as f32, 0.0, 1.0);
        pass.set_bind_group(0, &self.globals, &[]);
        draw(&mut pass);
        drop(pass);
        frame.encoder().copy_texture_to_buffer(
            self.ids.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.back,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(ROW),
                    rows_per_image: None,
                },
            },
            self.ids.size(),
        );
        frame.read_back(&self.back, 0..u64::from(ROW * SIDE), move |bytes| {
            answer(nearest(bytes));
        });
    }
}

/// The id nearest to the middle of the square, whose corners are too far.
fn nearest(bytes: &[u8]) -> Option<u32> {
    let ids = bytes.chunks(ROW as usize).enumerate().flat_map(|(y, row)| {
        let (ids, _) = row[..4 * SIDE as usize].as_chunks::<4>();
        ids.iter().enumerate().map(move |(x, id)| (x, y, id))
    });
    ids.filter_map(|(x, y, id)| {
        let id = Some(u32::from_ne_bytes(*id)).filter(|id| *id != 0)?;
        let middle = MIDDLE as usize;
        Some((x.abs_diff(middle).pow(2) + y.abs_diff(middle).pow(2), id))
    })
    .filter(|(far, _)| *far <= (MIDDLE as usize).pow(2))
    .min()
    .map(|(_, id)| id)
}
