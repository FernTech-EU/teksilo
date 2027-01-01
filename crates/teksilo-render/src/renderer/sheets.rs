// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Teksilo's drawing in a texture of its own, for a picture drawn outside the
//! renderer to sample: with the atlases and the pipelines of the window, in
//! submissions of its own, before the window's frame.

use std::sync::Once;

use teksilo_canvas::live_image::internal::{mip_level_size, mip_levels};
use teksilo_canvas::{DrawCommand, RenderFrame};

use super::Renderer;
use crate::gpu_content::Sheet;
use crate::live_texture::MipShader;

pub(super) struct SheetMips {
    shader: MipShader,
    pipeline: wgpu::RenderPipeline,
}

impl Renderer {
    /// Draw `sheet` at `scale_factor`, or smaller where the GPU has no texture
    /// that large.
    pub(super) fn draw_sheet(&mut self, sheet: Sheet, scale_factor: f32) {
        let Sheet {
            mut frame,
            size: (width, height),
            mipmaps,
            done,
        } = sheet;
        leave_out_pictures(&mut frame);
        let largest = self.max_texture_dimension;
        let scale = scale_factor.min(largest as f32 / width.max(height));
        let size = [width, height].map(|side| ((side * scale).round() as u32).clamp(1, largest));
        let levels = if mipmaps {
            mip_levels(size[0], size[1])
        } else {
            1
        };

        // An error is the sheet's: on the window's frame it would end the program.
        let filters = [
            wgpu::ErrorFilter::Validation,
            wgpu::ErrorFilter::OutOfMemory,
            wgpu::ErrorFilter::Internal,
        ];
        let scopes = filters.map(|filter| self.device.push_error_scope(filter));
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gpu_canvas"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let level = |k| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("gpu_canvas_level"),
                base_mip_level: k,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let views = (0..levels).map(level).collect::<Vec<_>>();
        self.render_frame(&frame, &views[0], scale, size[0], size[1], [0.0; 4], None);
        if levels > 1 {
            self.draw_levels(&views, size);
        }
        let mut error = None;
        for scope in scopes.into_iter().rev() {
            // Resolved at once on a native device.
            if let Some(e) = pollster::block_on(scope.pop()) {
                error = Some(e.to_string());
            }
        }
        done(match error {
            Some(error) => Err(error),
            None => Ok(texture.create_view(&Default::default())),
        });
    }

    /// Every level above the first from the one below it.
    fn draw_levels(&mut self, views: &[wgpu::TextureView], size: [u32; 2]) {
        let device = &self.device;
        let SheetMips { shader, pipeline } = self.sheet_mips.get_or_insert_with(|| {
            let shader = MipShader::new(device);
            let pipeline = shader.pipeline(device, "fs_premultiplied", self.format);
            SheetMips { shader, pipeline }
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("gpu_canvas_levels"),
        });
        for (k, below) in (1..).zip(views.windows(2)) {
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("gpu_canvas_level"),
                layout: &shader.layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&below[0]),
                }],
            });
            let (w, h) = mip_level_size(size[0], size[1], k);
            crate::fullscreen::run_fullscreen_pass(
                &mut encoder,
                pipeline,
                &group,
                &[],
                &below[1],
                w,
                h,
                wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                None,
                "gpu_canvas_level",
            );
        }
        self.last_submission = self.queue.submit([encoder.finish()]);
    }
}

/// A sheet is drawn when it changes, and these change without it.
fn leave_out_pictures(frame: &mut RenderFrame) {
    let drawn = frame.draw_order.len();
    frame.draw_order.retain(|command| {
        !matches!(
            command,
            DrawCommand::LiveImage(_) | DrawCommand::GpuContent(_) | DrawCommand::AnimatedQuad(_)
        )
    });
    if cfg!(debug_assertions) && frame.draw_order.len() < drawn {
        static SAID: Once = Once::new();
        SAID.call_once(|| {
            eprintln!(
                "teksilo-render: a GpuCanvas shows no live image, GpuView or shader animation"
            );
        });
    }
}
