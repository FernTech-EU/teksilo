// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::time::Instant;

/// What an application draws in a [`GpuView`](crate::GpuView). It runs on the
/// UI thread, so it reads signals and shared models directly.
pub trait GpuRenderer: 'static {
    /// Everything the renderer makes on the device: pipelines, buffers,
    /// textures. The view keeps it, and drops it when the device goes away. Do
    /// not keep a wgpu object, the device or the queue anywhere else: on
    /// Windows a single one left behind prevents the GPU from being opened
    /// again after it was lost.
    type Resources: 'static;

    /// Build what [`render`](Self::render) draws with. Called before the first
    /// render, and again on another device or after a failure.
    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Self::Resources;

    /// Draw one picture. Called only when a redraw was asked for or the size
    /// or scale changed, never because the interface around it repainted.
    fn render(&mut self, resources: &mut Self::Resources, frame: &mut GpuFrame<'_>) -> Next;
}

/// When a renderer runs again without being asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// When something asks for it.
    Idle,
    /// In the window's next frame. An animation returns this until it ends.
    NextFrame,
    /// At a moment in the future. Held back while the view is hidden.
    At(Instant),
}

/// The formats a renderer's pipelines must be built for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuTarget {
    /// The color target. sRGB: a shader writes linear color.
    pub color: wgpu::TextureFormat,
    /// The depth target, when the view has one. Cleared to 0, for a reversed
    /// depth: nearer is greater.
    pub depth: Option<wgpu::TextureFormat>,
    /// Samples per pixel.
    pub samples: u32,
}

/// What [`GpuRenderer::setup`] is given.
#[derive(Debug)]
pub struct GpuSetup<'a> {
    /// The window's device.
    pub device: &'a wgpu::Device,
    /// Its queue.
    pub queue: &'a wgpu::Queue,
    /// What the pipelines draw to.
    pub target: GpuTarget,
}

/// One picture being drawn.
pub struct GpuFrame<'a> {
    pub(crate) device: &'a wgpu::Device,
    pub(crate) queue: &'a wgpu::Queue,
    pub(crate) encoder: &'a mut wgpu::CommandEncoder,
    pub(crate) color: &'a wgpu::TextureView,
    pub(crate) multisampled: Option<&'a wgpu::TextureView>,
    pub(crate) depth: Option<&'a wgpu::TextureView>,
    pub(crate) size: (u32, u32),
    pub(crate) scale: f32,
}

impl GpuFrame<'_> {
    /// The window's device.
    pub fn device(&self) -> &wgpu::Device {
        self.device
    }

    /// Its queue, for `write_buffer`. The view submits the encoder itself.
    pub fn queue(&self) -> &wgpu::Queue {
        self.queue
    }

    /// The picture's size in device pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Width over height.
    pub fn aspect(&self) -> f32 {
        self.size.0 as f32 / self.size.1 as f32
    }

    /// Device pixels per logical point.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The encoder, for passes of the renderer's own before the one
    /// [`begin`](Self::begin) opens.
    pub fn encoder(&mut self) -> &mut wgpu::CommandEncoder {
        self.encoder
    }

    /// Open the pass that draws the picture: `clear` fills the color target,
    /// depth is cleared to 0, samples are resolved at its end. Depth and
    /// samples are not kept, so open it once per picture.
    pub fn begin(&mut self, clear: wgpu::Color) -> wgpu::RenderPass<'_> {
        let (view, resolve_target, store) = match self.multisampled {
            Some(samples) => (samples, Some(self.color), wgpu::StoreOp::Discard),
            None => (self.color, None, wgpu::StoreOp::Store),
        };
        self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gpu_view"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store,
                },
            })],
            depth_stencil_attachment: self.depth.map(|view| {
                wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
}
