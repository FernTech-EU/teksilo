// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use bytemuck::{Pod, Zeroable};
use teksilo_canvas::Size;
use teksilo_gpu::{GpuFrame, GpuTarget, wgpu};

use crate::math::{V3, narrow};
use crate::palette::{Palette, PaletteData};

/// What the units and the application's own shaders are told of a picture.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Globals {
    pub(crate) clip_from_origin: [[f32; 4]; 4],
    pub(crate) palette: PaletteData,
    to_light: [f32; 3],
    pub(crate) near: f32,
    origin: [f32; 3],
    pub(crate) scale: f32,
    pub(crate) size: [f32; 2],
    /// [`Palette::scales`].
    pub(crate) scales: [f32; 2],
}

/// Something that looks at the world: [`Orbit`](crate::Orbit), or a camera of
/// the application's own.
pub trait Camera {
    /// What it sees in a view of `size` logical points.
    fn sight(&self, size: Size) -> Sight;
}

/// What a [`Camera`] sees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    clip_from_origin: [[f64; 4]; 4],
    origin: V3,
    to_light: V3,
    near: f64,
}

impl Sight {
    /// `clip_from_origin`, column-major, takes a position of the world less
    /// `origin` to clip space: y up, and a depth of 1 at the nearest and 0 at
    /// the farthest. With an `origin` near the eye the picture keeps its
    /// precision however large the positions are.
    pub fn new(clip_from_origin: [[f64; 4]; 4], origin: impl Into<[f64; 3]>) -> Self {
        Self {
            clip_from_origin,
            origin: origin.into(),
            to_light: [0.0, 0.0, 1.0],
            near: 0.0,
        }
    }

    /// Light the faces that look along `to_light`, a direction of length 1. The
    /// z axis without it.
    pub fn light(self, to_light: impl Into<[f64; 3]>) -> Self {
        Self {
            to_light: to_light.into(),
            ..self
        }
    }

    /// The smallest w of a point before the camera: for a perspective, the
    /// distance of its near plane. 0 without it.
    pub fn near(self, near: f64) -> Self {
        Self { near, ..self }
    }
}

/// How the pictures of a [`GpuView`](teksilo_gpu::GpuView) are drawn: what
/// every unit shares. Make it in
/// [`setup`](teksilo_gpu::GpuRenderer::setup) and keep it in the `Resources`
/// with the units made from it.
pub struct View {
    device: wgpu::Device,
    target: GpuTarget,
    /// Whether what is drawn covers what was, whatever its depth.
    flat: bool,
    globals: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    group: wgpu::BindGroup,
    batch_layout: wgpu::BindGroupLayout,
    /// Group 2 of the labels: their sheet, and how to read it.
    pub(crate) sheet_layout: wgpu::BindGroupLayout,
    units: wgpu::ShaderModule,
    /// Those of the units, by the name of their shaders.
    pipelines: RefCell<HashMap<&'static str, wgpu::RenderPipeline>>,
}

impl View {
    /// The beginning of a shader that reads the view: put it before a shader of
    /// the application's own, which then has
    ///
    /// - `view`, as group 0, with `styles`, `accent`, `on_accent`, `ink`,
    ///   `to_light`, `size` (device pixels), `scale` (device pixels per logical
    ///   point) and `text_scale` (what the user asked text to be multiplied by);
    /// - `kit_clip(position: vec3f) -> vec4f`;
    /// - `kit_pixels_per_unit(w: f32) -> f32`, device pixels in a unit of the
    ///   model up the picture, where `w` is the one of `kit_clip`: 1 for a
    ///   camera without perspective;
    /// - `kit_lit(color: vec3f, normal: vec3f) -> vec3f`.
    ///
    /// Its colors are linear. Its names begin with `Kit` and `kit_`, but for
    /// `view`.
    pub const WGSL: &str = include_str!("view.wgsl");

    /// For the device and the target of a [`GpuSetup`](teksilo_gpu::GpuSetup).
    /// Where the target has a depth, the nearest item hides the others.
    pub fn new(device: &wgpu::Device, target: GpuTarget) -> Self {
        Self::open(device, target, false)
    }

    /// The same for a picture in two dimensions: what is drawn covers what was
    /// drawn before it, and a depth the target has is neither read nor written.
    pub fn flat(device: &wgpu::Device, target: GpuTarget) -> Self {
        Self::open(device, target, true)
    }

    fn open(device: &wgpu::Device, target: GpuTarget, flat: bool) -> Self {
        let globals = uniform_buffer(device, size_of::<Globals>());
        let layout = uniform_layout(device);
        let units = [
            Self::WGSL,
            include_str!("units.wgsl"),
            &crate::labels::constants(),
        ]
        .concat();
        Self {
            group: uniform_group(device, &layout, &globals),
            batch_layout: uniform_layout(device),
            sheet_layout: crate::labels::sheet_layout(device),
            units: device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("teksilo_gpu_kit"),
                source: wgpu::ShaderSource::Wgsl(units.into()),
            }),
            pipelines: RefCell::default(),
            device: device.clone(),
            target,
            flat,
            globals,
            layout,
        }
    }

    /// Begin the picture `camera` sees, over the palette's background. Like
    /// [`GpuFrame::begin`], once per picture.
    pub fn begin<'f>(
        &self,
        frame: &'f mut GpuFrame<'_>,
        camera: &impl Camera,
        palette: &Palette,
    ) -> Pass<'f> {
        let (scale, (width, height)) = (frame.scale(), frame.size());
        let size = [width as f32, height as f32];
        let sight = camera.sight(Size::new(size[0] / scale, size[1] / scale));
        let globals = Globals {
            clip_from_origin: narrow(&sight.clip_from_origin),
            palette: palette.data(),
            to_light: sight.to_light.map(|v| v as f32),
            near: sight.near as f32,
            origin: sight.origin.map(|v| v as f32),
            scale,
            size,
            scales: palette.scales(),
        };
        let queue = frame.queue();
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
        let mut pass = Pass {
            queue: queue.clone(),
            pass: frame.begin(palette.clear()),
            origin: sight.origin,
            globals,
        };
        self.bind(&mut pass);
        pass
    }

    /// Bind the view as group 0. [`begin`](Self::begin) has done it: only
    /// after a pipeline that has another group 0.
    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.group, &[]);
    }

    /// A pipeline of the application's own, for the view's target.
    pub fn pipeline(&self, shader: &Shader<'_>) -> wgpu::RenderPipeline {
        let color = wgpu::ColorTargetState {
            format: self.target.color,
            blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            write_mask: shader.writes,
        };
        self.pipeline_for(shader, color, self.target)
    }

    /// The same for another target than the view's.
    pub(crate) fn pipeline_for(
        &self,
        shader: &Shader<'_>,
        color: wgpu::ColorTargetState,
        target: GpuTarget,
    ) -> wgpu::RenderPipeline {
        let groups: Vec<_> = std::iter::once(Some(&self.layout))
            .chain(shader.groups.iter().copied().map(Some))
            .collect();
        let layout = wgpu::PipelineLayoutDescriptor {
            label: Some(shader.vertex),
            bind_group_layouts: &groups,
            immediate_size: 0,
        };
        let buffers: Vec<_> = shader.buffers.iter().cloned().map(Some).collect();
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(shader.vertex),
                layout: Some(&self.device.create_pipeline_layout(&layout)),
                vertex: wgpu::VertexState {
                    module: shader.module,
                    entry_point: Some(shader.vertex),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader.module,
                    entry_point: Some(shader.fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(color)],
                }),
                primitive: shader.primitive,
                depth_stencil: target.depth.map(|format| wgpu::DepthStencilState {
                    format,
                    depth_write_enabled: Some(!self.flat),
                    depth_compare: Some(match self.flat {
                        true => wgpu::CompareFunction::Always,
                        false => wgpu::CompareFunction::Greater,
                    }),
                    stencil: wgpu::StencilState {
                        front: shader.stencil,
                        back: shader.stencil,
                        read_mask: !0,
                        write_mask: !0,
                    },
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: target.samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
    }

    /// Group 0.
    pub(crate) fn group(&self) -> &wgpu::BindGroup {
        &self.group
    }

    pub(crate) fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The one of a unit, made once however many of them there are. Its
    /// functions are `{name}_vertex` and `{name}_fragment`.
    pub(crate) fn unit_pipeline(
        &self,
        name: &'static str,
        primitive: wgpu::PrimitiveState,
        items: wgpu::VertexBufferLayout<'_>,
        group_2: Option<&wgpu::BindGroupLayout>,
    ) -> wgpu::RenderPipeline {
        let make = || {
            let (vertex, fragment) = (format!("{name}_vertex"), format!("{name}_fragment"));
            let mut shader = Shader::new(&self.units, &vertex, &fragment)
                .group(&self.batch_layout)
                .primitive(primitive)
                .buffer(items);
            shader.groups.extend(group_2);
            self.pipeline(&shader)
        };
        let mut pipelines = self.pipelines.borrow_mut();
        pipelines.entry(name).or_insert_with(make).clone()
    }

    /// The buffer of a unit's own numbers, and group 1 with it.
    pub(crate) fn batch(&self, size: usize) -> (wgpu::Buffer, wgpu::BindGroup) {
        let buffer = uniform_buffer(&self.device, size);
        let group = uniform_group(&self.device, &self.batch_layout, &buffer);
        (buffer, group)
    }
}

fn uniform_buffer(device: &wgpu::Device, size: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("teksilo_gpu_kit"),
        size: size as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn uniform_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("teksilo_gpu_kit"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

fn uniform_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("teksilo_gpu_kit"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}

/// The pass that draws one picture, from [`View::begin`]. Units are drawn in
/// it, and as it is a [`wgpu::RenderPass`] too, so is anything else.
pub struct Pass<'f> {
    pass: wgpu::RenderPass<'f>,
    queue: wgpu::Queue,
    origin: V3,
    pub(crate) globals: Globals,
}

impl Pass<'_> {
    pub(crate) fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// From the camera's origin to `origin`.
    pub(crate) fn offset(&self, origin: V3) -> [f32; 3] {
        crate::math::sub(origin, self.origin).map(|v| v as f32)
    }
}

impl<'f> Deref for Pass<'f> {
    type Target = wgpu::RenderPass<'f>;

    fn deref(&self) -> &Self::Target {
        &self.pass
    }
}

impl DerefMut for Pass<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.pass
    }
}

/// A shader of the application's own, for [`View::pipeline`]: two functions of a
/// module that begins with [`View::WGSL`].
///
/// It draws opaque or translucent triangles, with the premultiplied color the
/// fragment function returns. In a view that has a depth they are tested
/// against it and written to it, unless it is [`flat`](View::flat).
pub struct Shader<'a> {
    module: &'a wgpu::ShaderModule,
    vertex: &'a str,
    fragment: &'a str,
    groups: Vec<&'a wgpu::BindGroupLayout>,
    buffers: Vec<wgpu::VertexBufferLayout<'a>>,
    primitive: wgpu::PrimitiveState,
    stencil: wgpu::StencilFaceState,
    writes: wgpu::ColorWrites,
}

impl<'a> Shader<'a> {
    /// The functions `vertex` and `fragment` of `module`.
    pub fn new(module: &'a wgpu::ShaderModule, vertex: &'a str, fragment: &'a str) -> Self {
        Self {
            module,
            vertex,
            fragment,
            groups: Vec::new(),
            buffers: Vec::new(),
            primitive: Default::default(),
            stencil: wgpu::StencilFaceState::IGNORE,
            writes: wgpu::ColorWrites::ALL,
        }
    }

    /// The layout of group 1, then of the next ones.
    pub fn group(mut self, layout: &'a wgpu::BindGroupLayout) -> Self {
        self.groups.push(layout);
        self
    }

    /// The layout of vertex buffer 0, then of the next ones.
    pub fn buffer(mut self, layout: wgpu::VertexBufferLayout<'a>) -> Self {
        self.buffers.push(layout);
        self
    }

    /// Other than a list of triangles seen from both sides.
    pub fn primitive(self, primitive: wgpu::PrimitiveState) -> Self {
        Self { primitive, ..self }
    }

    /// Test and write the stencil, for a view whose
    /// [`depth`](teksilo_gpu::GpuView::depth) has one.
    pub fn stencil(self, stencil: wgpu::StencilFaceState) -> Self {
        Self { stencil, ..self }
    }

    /// Write only these parts of the color: none, to write the stencil alone.
    pub fn writes(self, writes: wgpu::ColorWrites) -> Self {
        Self { writes, ..self }
    }
}
