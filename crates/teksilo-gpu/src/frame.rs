// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::error::Error;
use std::ops::Range;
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
    ///
    /// Return an error where this GPU cannot do what the renderer needs: the
    /// view shows [`GpuStatus::Failed`](crate::GpuStatus::Failed) with its
    /// message, and asks again only at the next redraw request, or on the next
    /// GPU if this one is lost for the first time within a minute.
    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Self::Resources, Box<dyn Error>>;

    /// Draw one picture. Called only when a redraw was asked for or the size
    /// or scale changed, never because the interface around it repainted.
    fn render(&mut self, resources: &mut Self::Resources, frame: &mut GpuFrame<'_>) -> Next;
}

/// When a renderer runs again without being asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Next {
    /// When something asks for it.
    Idle,
    /// In the window's next frame. An animation returns this until it ends.
    NextFrame,
    /// At a moment in the future. Held back while the view is hidden.
    At(Instant),
}

/// A depth target, for [`GpuView::depth`](crate::GpuView::depth). Every device
/// has these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GpuDepth {
    /// The most precise, and what a reversed depth is made for.
    Depth32Float,
    /// With 8 bits of stencil, to mask one shape with another.
    Depth24PlusStencil8,
}

impl GpuDepth {
    pub(crate) fn format(self) -> wgpu::TextureFormat {
        match self {
            Self::Depth32Float => wgpu::TextureFormat::Depth32Float,
            Self::Depth24PlusStencil8 => wgpu::TextureFormat::Depth24PlusStencil8,
        }
    }
}

/// The formats a renderer's pipelines must be built for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct GpuTarget {
    /// The color target. sRGB: a shader writes linear color.
    pub color: wgpu::TextureFormat,
    /// The depth target, when the view has one. Cleared to 0, for a reversed
    /// depth: nearer is greater. A stencil it holds is cleared to 0 too.
    pub depth: Option<wgpu::TextureFormat>,
    /// Samples per pixel.
    pub samples: u32,
}

impl GpuTarget {
    /// For pipelines that draw somewhere else than in a view: in a texture of
    /// the application's own, or in a test. A view gives its own in
    /// [`GpuSetup::target`].
    pub fn new(
        color: wgpu::TextureFormat,
        depth: Option<wgpu::TextureFormat>,
        samples: u32,
    ) -> Self {
        Self {
            color,
            depth,
            samples,
        }
    }
}

/// What [`GpuRenderer::setup`] is given.
#[derive(Debug)]
#[non_exhaustive]
pub struct GpuSetup<'a> {
    /// The window's device.
    pub device: &'a wgpu::Device,
    /// Its queue.
    pub queue: &'a wgpu::Queue,
    /// What the pipelines draw to.
    pub target: GpuTarget,
}

type Told = Box<dyn FnOnce(&[u8])>;

/// Bytes on their way back from the GPU, and who waits for them.
pub(crate) struct ReadBack {
    pub(crate) copy: wgpu::Buffer,
    pub(crate) answer: Told,
}

/// One picture being drawn.
pub struct GpuFrame<'a> {
    pub(crate) device: &'a wgpu::Device,
    pub(crate) queue: &'a wgpu::Queue,
    pub(crate) encoder: &'a mut wgpu::CommandEncoder,
    pub(crate) color: &'a wgpu::TextureView,
    pub(crate) multisampled: Option<&'a wgpu::TextureView>,
    pub(crate) depth: Option<&'a wgpu::TextureView>,
    /// Of the whole picture.
    pub(crate) size: (u32, u32),
    /// Where `color` is in it, when it is one tile of an export.
    pub(crate) origin: (u32, u32),
    pub(crate) scale: f32,
    /// What the renderer asks to be told, `None` in an export.
    pub(crate) read_backs: Option<&'a mut Vec<ReadBack>>,
}

impl<'a> GpuFrame<'a> {
    /// The window's device.
    pub fn device(&self) -> &'a wgpu::Device {
        self.device
    }

    /// Its queue, for `write_buffer`. The view submits the encoder itself.
    pub fn queue(&self) -> &'a wgpu::Queue {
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

    /// The picture itself, one sample per pixel, for passes of the renderer's
    /// own: over what [`begin`](Self::begin) drew (load it, do not clear it), or
    /// instead of it. Its [`texture`](wgpu::TextureView::texture) can also be
    /// copied to and from.
    pub fn color_view(&self) -> &'a wgpu::TextureView {
        self.color
    }

    /// The viewport (x, y, width, height) that places the whole picture on
    /// [`color_view`](Self::color_view). [`begin`](Self::begin) sets it; give it
    /// to `set_viewport` in a pass of the renderer's own. In an
    /// [export](crate::GpuViewHandle::export) the view may be one tile of the
    /// picture, and the viewport is larger than it.
    pub fn viewport(&self) -> [f32; 4] {
        let (x, y) = self.origin;
        let (width, height) = self.size;
        [-(x as f32), -(y as f32), width as f32, height as f32]
    }

    /// The texture of a sheet given to the view with
    /// [`GpuView::canvas`](crate::GpuView::canvas), at any size: sample it with
    /// coordinates from 0 to 1. Its colors are premultiplied by their alpha, as
    /// the picture's are.
    ///
    /// It is another texture each time the sheet was drawn again, and the same one
    /// otherwise: keep in `Resources` the bind group with the view it was made for, and compare.
    /// A sheet that this view was not given, or that the GPU had no memory for, is
    /// a failure of the view.
    pub fn canvas(&self, canvas: &crate::GpuCanvas) -> wgpu::TextureView {
        canvas.0.texture()
    }

    /// Give `answer` the bytes of a part of `buffer`, as they are at this point
    /// of the [`encoder`](Self::encoder): what a compute pass found, or the texel
    /// under the pointer once `copy_texture_to_buffer` has put it there.
    ///
    /// The answer comes on the UI thread a few milliseconds after the GPU has done
    /// its work, without a frame being drawn for it. It may write a signal. A view's
    /// answers come in the order it asked for them. **It may never come**, and is then
    /// dropped: when the view goes away, when the GPU is lost, when this picture
    /// fails. In an export nothing is read back.
    ///
    /// The buffer has the `COPY_SRC` usage, and the two ends of the range are
    /// multiples of 4. A mistake is a failure of the view.
    pub fn read_back(
        &mut self,
        buffer: &wgpu::Buffer,
        range: Range<wgpu::BufferAddress>,
        answer: impl FnOnce(&[u8]) + 'static,
    ) {
        let Some(read_backs) = self.read_backs.as_deref_mut() else {
            return;
        };
        assert!(range.start < range.end, "nothing to read back in {range:?}");
        let size = range.end - range.start;
        let copy = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu_view_read_back"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.encoder
            .copy_buffer_to_buffer(buffer, range.start, &copy, 0, size);
        read_backs.push(ReadBack {
            copy,
            answer: Box::new(answer),
        });
    }

    /// The encoder, for passes of the renderer's own.
    pub fn encoder(&mut self) -> &mut wgpu::CommandEncoder {
        self.encoder
    }

    /// Open the pass that draws the picture: `clear` fills the color target,
    /// depth and stencil are cleared to 0, samples are resolved at its end.
    /// Depth, stencil and samples are not kept, so open it once per picture.
    pub fn begin(&mut self, clear: wgpu::Color) -> wgpu::RenderPass<'_> {
        let (view, resolve_target, store) = match self.multisampled {
            Some(samples) => (samples, Some(self.color), wgpu::StoreOp::Discard),
            None => (self.color, None, wgpu::StoreOp::Store),
        };
        let [x, y, width, height] = self.viewport();
        let mut pass = self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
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
                    stencil_ops: view.texture().format().has_stencil_aspect().then_some(
                        wgpu::Operations {
                            load: wgpu::LoadOp::Clear(0),
                            store: wgpu::StoreOp::Discard,
                        },
                    ),
                }
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_viewport(x, y, width, height, 0.0, 1.0);
        pass
    }
}
