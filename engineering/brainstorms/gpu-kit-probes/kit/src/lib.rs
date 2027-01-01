// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A probe, not a library: the smallest version of the units
//! `engineering/brainstorms/gpu-kit.md` weighs, written to answer three
//! questions with a compiler and a GPU instead of an opinion.
//!
//! 1. Do units that live in the application's own `GpuRenderer::Resources`
//!    and draw into the application's own pass fit `teksilo-gpu` as it is,
//!    with no change to it? (`tests/through_gpu_view.rs`)
//! 2. Can the interface take the application's own math types without
//!    naming a math crate? (`impl Into<[f32; 3]>`, same test, with glam)
//! 3. How many wide lines and triangles does this machine draw?
//!    (`src/bin/capacity.rs`)
//!
//! It depends on wgpu only through `teksilo_gpu::wgpu`.

use bytemuck::{Pod, Zeroable};
use teksilo_gpu::wgpu::util::{BufferInitDescriptor, DeviceExt};
use teksilo_gpu::{GpuTarget, wgpu};
use teksilo_tokens::Color;

/// A theme color, encoded in sRGB, as the linear light a shader works in.
pub fn linear(c: Color) -> [f32; 4] {
    let decode = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    [decode(c.r()), decode(c.g()), decode(c.b()), c.a()]
}

/// [`linear`], as what `GpuFrame::begin` clears with.
pub fn clear(c: Color) -> wgpu::Color {
    let [r, g, b, a] = linear(c).map(f64::from);
    wgpu::Color { r, g, b, a }
}

// ── The view: what a camera gives, what every unit reads ──

/// A view of the world for one picture. Plain numbers, column-major.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub clip_from_world: [[f32; 4]; 4],
    pub to_light: [f32; 3],
    /// The picture, in device pixels.
    pub size: (u32, u32),
    /// Device pixels per logical point.
    pub scale: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ViewUniform {
    clip_from_world: [[f32; 4]; 4],
    to_light: [f32; 4],
    size: [f32; 2],
    scale: f32,
    _pad: f32,
}

/// What the units draw into. `GpuTarget` is `#[non_exhaustive]` and has no
/// constructor, so nothing outside a `GpuView` can make one: a unit that took
/// it could not be drawn in a test of its own. Found by this probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub color: wgpu::TextureFormat,
    pub depth: Option<wgpu::TextureFormat>,
    pub samples: u32,
}

impl From<GpuTarget> for Target {
    fn from(t: GpuTarget) -> Self {
        Self {
            color: t.color,
            depth: t.depth,
            samples: t.samples,
        }
    }
}

/// The view on the device: one uniform buffer, bound as group 0.
pub struct ViewBinding {
    buffer: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    group: wgpu::BindGroup,
    module: wgpu::ShaderModule,
    target: Target,
}

impl ViewBinding {
    pub fn new(device: &wgpu::Device, target: impl Into<Target>) -> Self {
        let target = target.into();
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kit view"),
            size: size_of::<ViewUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kit view"),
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
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kit view"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self {
            buffer,
            layout,
            group,
            module: device.create_shader_module(wgpu::include_wgsl!("view.wgsl")),
            target,
        }
    }

    /// Give the device this picture's view and bind it.
    pub fn set(&self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>, view: &View) {
        let uniform = ViewUniform {
            clip_from_world: view.clip_from_world,
            to_light: [view.to_light[0], view.to_light[1], view.to_light[2], 0.0],
            size: [view.size.0 as f32, view.size.1 as f32],
            scale: view.scale,
            _pad: 0.0,
        };
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&uniform));
        pass.set_bind_group(0, &self.group, &[]);
    }

    /// The layout of group 0, for a pipeline of the application's own that
    /// reads the same view.
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// A pipeline for the target of the view, with the reversed depth
    /// `GpuFrame::begin` clears for. The application's own shaders go through
    /// it as well as the kit's.
    pub fn pipeline(
        &self,
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        name: &str,
        buffer: wgpu::VertexBufferLayout<'_>,
    ) -> wgpu::RenderPipeline {
        let strip = buffer.step_mode == wgpu::VertexStepMode::Instance;
        let target = self.target;
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(
                &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(name),
                    bind_group_layouts: &[Some(&self.layout)],
                    immediate_size: 0,
                }),
            ),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some(&format!("{name}_vertex")),
                compilation_options: Default::default(),
                buffers: &[Some(buffer)],
            },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(&format!("{name}_fragment")),
                compilation_options: Default::default(),
                targets: &[Some(target.color.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: if strip {
                    wgpu::PrimitiveTopology::TriangleStrip
                } else {
                    wgpu::PrimitiveTopology::TriangleList
                },
                cull_mode: (!strip).then_some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: target.depth.map(|format| wgpu::DepthStencilState {
                format,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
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
}

// ── A buffer that follows a version of the model ──

/// What one unit holds on the device: made again when the application's
/// version of the data is another one, and after a GPU loss, since the unit
/// is then a new one that holds nothing.
struct Uploaded<V> {
    of: Option<V>,
    buffer: Option<wgpu::Buffer>,
    count: u32,
}

impl<V: PartialEq> Uploaded<V> {
    fn new() -> Self {
        Self {
            of: None,
            buffer: None,
            count: 0,
        }
    }

    fn sync<T: Pod>(&mut self, device: &wgpu::Device, version: V, build: impl FnOnce() -> Vec<T>) {
        if self.of.as_ref() == Some(&version) {
            return;
        }
        let items = build();
        self.count = items.len() as u32;
        self.buffer = (!items.is_empty()).then(|| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some("kit"),
                contents: bytemuck::cast_slice(&items),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        self.of = Some(version);
    }
}

// ── Lines ──

/// How a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    /// Linear.
    pub color: [f32; 4],
    /// In logical points.
    pub width: f32,
    /// In front of the faces it bounds.
    pub on_top: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Segment {
    from: [f32; 3],
    width: f32,
    to: [f32; 3],
    lift: f32,
    color: [u8; 4],
}

/// The segments of one version of the model, as the application lists them.
#[derive(Default)]
pub struct LineList(Vec<Segment>);

impl LineList {
    pub fn segment(&mut self, from: impl Into<[f32; 3]>, to: impl Into<[f32; 3]>, stroke: Stroke) {
        self.0.push(Segment {
            from: from.into(),
            width: stroke.width,
            to: to.into(),
            lift: if stroke.on_top { 0.002 } else { 0.0 },
            color: stroke
                .color
                .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8),
        });
    }

    pub fn polyline<P: Into<[f32; 3]>>(
        &mut self,
        points: impl IntoIterator<Item = P>,
        stroke: Stroke,
    ) {
        let mut last: Option<[f32; 3]> = None;
        for point in points {
            let point = point.into();
            if let Some(last) = last {
                self.segment(last, point, stroke);
            }
            last = Some(point);
        }
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Lines of a width given in logical points.
pub struct Lines<V> {
    pipeline: wgpu::RenderPipeline,
    uploaded: Uploaded<V>,
}

impl<V: PartialEq> Lines<V> {
    pub const BYTES_PER_SEGMENT: u64 = size_of::<Segment>() as u64;

    pub fn new(device: &wgpu::Device, view: &ViewBinding) -> Self {
        Self {
            pipeline: view.pipeline(
                device,
                &view.module,
                "line",
                wgpu::VertexBufferLayout {
                    array_stride: size_of::<Segment>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Unorm8x4],
                },
            ),
            uploaded: Uploaded::new(),
        }
    }

    /// List the segments again if `version` is not the one on the device.
    pub fn sync(&mut self, device: &wgpu::Device, version: V, list: impl FnOnce(&mut LineList)) {
        self.uploaded.sync(device, version, || {
            let mut lines = LineList::default();
            list(&mut lines);
            lines.0
        });
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(buffer) = &self.uploaded.buffer {
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..4, 0..self.uploaded.count);
        }
    }
}

// ── Meshes ──

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Linear.
    pub color: [u8; 4],
}

/// Triangles facing outwards, lit from the view.
pub struct Mesh<V> {
    pipeline: wgpu::RenderPipeline,
    uploaded: Uploaded<V>,
}

impl<V: PartialEq> Mesh<V> {
    pub fn new(device: &wgpu::Device, view: &ViewBinding) -> Self {
        Self {
            pipeline: view.pipeline(
                device,
                &view.module,
                "mesh",
                wgpu::VertexBufferLayout {
                    array_stride: size_of::<MeshVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4],
                },
            ),
            uploaded: Uploaded::new(),
        }
    }

    pub fn sync(
        &mut self,
        device: &wgpu::Device,
        version: V,
        build: impl FnOnce() -> Vec<MeshVertex>,
    ) {
        self.uploaded.sync(device, version, build);
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(buffer) = &self.uploaded.buffer {
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..self.uploaded.count, 0..1);
        }
    }
}

// ── An orbit camera with no math crate in its interface ──

/// In the units of the model, z up. The target is `f64`: the eye goes around
/// it in `f32`, which is where the precision is needed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    pub target: [f64; 3],
    /// Around z, from the x axis.
    pub yaw: f32,
    /// Above the horizon.
    pub pitch: f32,
    pub distance: f32,
}

const FOV: f32 = 0.6;
const NEAR: f32 = 1.0;

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Orbit {
    fn target32(&self) -> V3 {
        self.target.map(|v| v as f32)
    }

    pub fn eye(&self) -> V3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let t = self.target32();
        let d = self.distance;
        [t[0] + d * cp * cy, t[1] + d * cp * sy, t[2] + d * sp]
    }

    /// Clip space with a reversed, infinite depth.
    pub fn clip_from_world(&self, aspect: f32) -> [[f32; 4]; 4] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let up = [-sp * cy, -sp * sy, cp];
        let eye = self.eye();
        let f = normalize(sub(self.target32(), eye));
        let s = normalize(cross(f, up));
        let u = cross(s, f);
        let view = [
            [s[0], u[0], -f[0], 0.0],
            [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0],
        ];
        let focal = 1.0 / (0.5 * FOV).tan();
        let projection = [
            [focal / aspect, 0.0, 0.0, 0.0],
            [0.0, focal, 0.0, 0.0],
            [0.0, 0.0, 0.0, -1.0],
            [0.0, 0.0, NEAR, 0.0],
        ];
        let mut out = [[0.0; 4]; 4];
        for (c, column) in out.iter_mut().enumerate() {
            for (r, cell) in column.iter_mut().enumerate() {
                *cell = (0..4).map(|k| projection[k][r] * view[c][k]).sum();
            }
        }
        out
    }

    /// The view of a picture of `size` device pixels.
    pub fn view(&self, size: (u32, u32), scale: f32) -> View {
        let towards_eye = normalize(sub(self.eye(), self.target32()));
        let fixed = normalize([0.3, -0.5, 1.0]);
        View {
            clip_from_world: self.clip_from_world(size.0 as f32 / size.1 as f32),
            to_light: normalize([
                towards_eye[0] + fixed[0],
                towards_eye[1] + fixed[1],
                towards_eye[2] + fixed[2],
            ]),
            size,
            scale,
        }
    }
}
