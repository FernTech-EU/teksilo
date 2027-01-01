// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Draws the part with wgpu.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use teksilo::core::styles::Theme;
use teksilo::gpu::wgpu::util::{BufferInitDescriptor, DeviceExt};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuTarget, Next, wgpu};
use teksilo::prelude::*;

use crate::Document;
use crate::part::{Dimension, Feature, Part, Vertex};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_projection: Mat4,
    face: Vec4,
    selected_face: Vec4,
    line: [Vec4; 3],
    to_light: Vec4,
    size: Vec2,
    width: f32,
    selected: u32,
    hovered: u32,
    current: u32,
    _pad: [u32; 2],
}

/// What a line is, which decides its color and its width.
#[derive(Clone, Copy)]
enum Kind {
    Edge,
    Dimension,
    Grid,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Line {
    ends: [Vec3; 2],
    kind: u32,
}

/// Everything that lives on the device.
pub struct Resources {
    faces: wgpu::RenderPipeline,
    lines: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// Made again when the part changes.
    geometry: Option<Geometry>,
}

/// The buffers made from one state of the part.
struct Geometry {
    of: (Part, Feature),
    vertices: wgpu::Buffer,
    lines: wgpu::Buffer,
    /// Where each kind starts in `lines`: grid, edges, dimensions, the end.
    ranges: [u32; 4],
}

pub struct PartRenderer {
    document: Document,
    theme: Signal<Theme>,
    /// The feature the keyboard is on, by its key.
    current: Signal<Option<u64>>,
}

impl PartRenderer {
    pub fn new(document: Document, theme: Signal<Theme>, current: Signal<Option<u64>>) -> Self {
        Self {
            document,
            theme,
            current,
        }
    }

    fn upload(&self, device: &wgpu::Device, of: (Part, Feature)) -> Geometry {
        let (part, selected) = of;
        self.document.with_mesh(|mesh| {
            let line = |ends, kind: Kind| Line {
                ends,
                kind: kind as u32,
            };
            let mut lines: Vec<Line> = grid().map(|ends| line(ends, Kind::Grid)).collect();
            let edges = lines.len();
            lines.extend(mesh.edges.iter().map(|&ends| line(ends, Kind::Edge)));
            let dimensions = lines.len();
            for d in Dimension::ALL {
                if d.feature() == selected {
                    lines.extend(part.dimension_lines(d).map(|e| line(e, Kind::Dimension)));
                }
            }
            let buffer = |label, contents| {
                device.create_buffer_init(&BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage: wgpu::BufferUsages::VERTEX,
                })
            };
            Geometry {
                of,
                vertices: buffer("part", bytemuck::cast_slice(&mesh.vertices)),
                lines: buffer("lines", bytemuck::cast_slice(&lines)),
                ranges: [0, edges, dimensions, lines.len()].map(|n| n as u32),
            }
        })
    }
}

/// Lines every 20 mm on the ground.
fn grid() -> impl Iterator<Item = [Vec3; 2]> {
    const HALF: i32 = 10;
    const STEP: f32 = 20.0;
    let reach = HALF as f32 * STEP;
    (-HALF..=HALF).flat_map(move |i| {
        let at = i as f32 * STEP;
        [
            [Vec3::new(at, -reach, 0.0), Vec3::new(at, reach, 0.0)],
            [Vec3::new(-reach, at, 0.0), Vec3::new(reach, at, 0.0)],
        ]
    })
}

/// A theme color, encoded in sRGB, as the linear light a shader works in.
fn linear(c: Color) -> Vec4 {
    let decode = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec4::new(decode(c.r()), decode(c.g()), decode(c.b()), c.a())
}

impl GpuRenderer for PartRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let device = gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("view.wgsl"));
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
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
        Ok(Resources {
            faces: pipeline(
                device,
                &module,
                &layout,
                gpu.target,
                "face",
                wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Uint32],
                },
            ),
            lines: pipeline(
                device,
                &module,
                &layout,
                gpu.target,
                "line",
                wgpu::VertexBufferLayout {
                    array_stride: size_of::<Line>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Uint32],
                },
            ),
            bind_group: device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("globals"),
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: globals.as_entire_binding(),
                }],
            }),
            globals,
            geometry: None,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let of = (self.document.part(), self.document.selected());
        let geometry = match resources.geometry.take() {
            Some(geometry) if geometry.of == of => geometry,
            _ => self.upload(frame.device(), of),
        };
        let geometry = &*resources.geometry.insert(geometry);

        let camera = self.document.camera.get();
        let theme = self.theme.get();
        let colors = &theme.colors;
        let (width, height) = frame.size();
        let globals = Globals {
            view_projection: camera.view_projection(frame.aspect()),
            face: linear(colors.text_secondary).lerp(Vec4::ONE, 0.35),
            selected_face: linear(colors.accent),
            line: [
                linear(colors.text_primary),
                linear(colors.accent),
                linear(colors.divider_strong),
            ],
            to_light: (camera.eye() - camera.target)
                .normalize()
                .lerp(Vec3::new(0.3, -0.5, 1.0).normalize(), 0.5)
                .normalize()
                .extend(0.0),
            size: Vec2::new(width as f32, height as f32),
            width: 1.4 * frame.scale(),
            selected: of.1 as u32,
            hovered: self
                .document
                .hovered
                .get()
                .map_or(Feature::ALL.len() as u32, |f| f as u32),
            current: self
                .current
                .get()
                .map_or(Feature::ALL.len() as u32, |key| key as u32),
            _pad: [0; 2],
        };
        frame
            .queue()
            .write_buffer(&resources.globals, 0, bytemuck::bytes_of(&globals));

        let background = linear(colors.surface_sunken).as_dvec4();
        let mut pass = frame.begin(wgpu::Color {
            r: background.x,
            g: background.y,
            b: background.z,
            a: 1.0,
        });
        pass.set_bind_group(0, &resources.bind_group, &[]);
        pass.set_pipeline(&resources.faces);
        pass.set_vertex_buffer(0, geometry.vertices.slice(..));
        pass.draw(
            0..(geometry.vertices.size() / size_of::<Vertex>() as u64) as u32,
            0..1,
        );

        pass.set_pipeline(&resources.lines);
        pass.set_vertex_buffer(0, geometry.lines.slice(..));
        let [grid, edges, dimensions, end] = geometry.ranges;
        if self.document.show_grid.get() {
            pass.draw(0..4, grid..edges);
        }
        if self.document.show_edges.get() {
            pass.draw(0..4, edges..dimensions);
        }
        pass.draw(0..4, dimensions..end);
        Next::Idle
    }
}

fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    globals: &wgpu::BindGroupLayout,
    target: GpuTarget,
    name: &str,
    buffer: wgpu::VertexBufferLayout<'_>,
) -> wgpu::RenderPipeline {
    let strip = buffer.step_mode == wgpu::VertexStepMode::Instance;
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: Some(
            &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(name),
                bind_group_layouts: &[Some(globals)],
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
