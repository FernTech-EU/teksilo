// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the map with wgpu.

use std::time::{Duration, Instant};

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use teksilo::core::styles::Theme;
use teksilo::gpu::wgpu::util::{BufferInitDescriptor, DeviceExt};
use teksilo::gpu::{GpuCanvas, GpuFrame, GpuRenderer, GpuSetup, GpuTarget, Next, wgpu};
use teksilo::prelude::*;

use crate::camera::Camera;
use crate::document::{Document, READING, SMALLEST};

/// How long the camera has to be still before the full picture.
const STILL: Duration = Duration::from_millis(150);
/// How much larger than usual a name has to be while the camera moves.
const MOVING: f32 = 1.3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_projection: Mat4,
    background: Vec4,
    link: Vec4,
    accent: Vec4,
    on_accent: Vec4,
    plate: Vec4,
    ink: Vec4,
    size: Vec2,
    per_unit: f32,
    dp: f32,
    reading: f32,
    smallest: f32,
    fade_from: f32,
    fade: f32,
    selected: u32,
    hovered: u32,
    current: u32,
    _pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ball {
    at: Vec3,
    radius: f32,
    color: Vec3,
    cell: u32,
    width: f32,
}

/// Everything that lives on the device.
pub struct Resources {
    nodes: wgpu::RenderPipeline,
    names: wgpu::RenderPipeline,
    links: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    sheet_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// The sheet as it was last drawn, with what gives it to the shader.
    sheet: Option<(wgpu::TextureView, wgpu::BindGroup)>,
    /// Made again when the map changes, or the places of the names.
    map: Option<Map>,
}

/// The buffers made from one state of the map.
struct Map {
    /// Its version, and the sheet's.
    of: (u64, u64),
    /// In the order of `nodes`.
    keys: Vec<u64>,
    radius: f32,
    nodes: wgpu::Buffer,
    links: wgpu::Buffer,
}

pub struct MapRenderer {
    pub doc: Document,
    pub sheet: GpuCanvas,
    pub theme: Signal<Theme>,
    pub motion: Motion,
}

/// Whether the camera moves: the recipe of the guide.
#[derive(Default)]
pub struct Motion {
    camera: Option<Camera>,
    moved: Option<Instant>,
}

impl Motion {
    /// Whether to draw a lighter picture of `camera`, and what `render` returns
    /// then.
    fn of(&mut self, camera: Camera) -> (bool, Next) {
        if self
            .camera
            .replace(camera)
            .is_some_and(|last| last != camera)
        {
            self.moved = Some(Instant::now());
        }
        match self.moved {
            Some(at) if at.elapsed() < STILL => (true, Next::At(at + STILL)),
            _ => (false, Next::Idle),
        }
    }
}

impl MapRenderer {
    fn upload(&self, device: &wgpu::Device, of: (u64, u64)) -> Map {
        let graph = self.doc.graph();
        let mut keys = Vec::with_capacity(graph.len());
        let mut nodes = Vec::with_capacity(graph.len());
        let mut links: Vec<[Vec3; 2]> = Vec::with_capacity(graph.len());
        for (key, node) in graph.nodes() {
            let place = self.doc.names.place(&node.name);
            keys.push(key);
            nodes.push(Ball {
                at: node.at,
                radius: node.radius(),
                color: color(node.hue),
                cell: place.map_or(0, |place| place.cell + 1),
                width: place.map_or(0.0, |place| place.width),
            });
            if let Some(above) = node.parent.and_then(|parent| graph.node(parent)) {
                // From one surface to the other.
                let along = (node.at - above.at).normalize();
                links.push([
                    above.at + along * above.radius(),
                    node.at - along * node.radius(),
                ]);
            }
        }
        let buffer = |label, contents| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some(label),
                contents,
                usage: wgpu::BufferUsages::VERTEX,
            })
        };
        Map {
            of,
            keys,
            radius: graph.radius(),
            nodes: buffer("nodes", bytemuck::cast_slice(&nodes)),
            links: buffer("links", bytemuck::cast_slice(&links)),
        }
    }

    /// The bind group of the sheet, which is another texture each time the sheet
    /// was drawn.
    fn sheet_group(&self, resources: &mut Resources, frame: &GpuFrame<'_>) -> wgpu::BindGroup {
        let view = frame.canvas(&self.sheet);
        if let Some((old, group)) = &resources.sheet
            && *old == view
        {
            return group.clone();
        }
        let group = frame
            .device()
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sheet"),
                layout: &resources.sheet_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&resources.sampler),
                    },
                ],
            });
        resources.sheet = Some((view, group.clone()));
        group
    }

    /// Have the names of the nodes in the view on the sheet, the nearest first.
    fn want_names(&self, size: Vec2) {
        let mut seen = self.doc.seen(size);
        seen.retain(|seen| seen.name.is_some());
        seen.sort_by(|a, b| b.radius.total_cmp(&a.radius));
        let graph = self.doc.graph();
        let names = seen.iter().filter_map(|seen| graph.node(seen.key));
        self.doc.names.want(names.map(|node| node.name.as_str()));
    }
}

/// Of a node, in linear light.
fn color(hue: Option<f32>) -> Vec3 {
    let Some(hue) = hue else {
        return Vec3::splat(0.4);
    };
    let turns = Vec3::new(0.0, 1.0 / 3.0, 2.0 / 3.0) + hue;
    let wave = (turns * std::f32::consts::TAU).map(f32::cos) * 0.5 + 0.5;
    0.08 + 0.6 * wave * wave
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

impl GpuRenderer for MapRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let device = gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("map.wgsl"));
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[entry(
                0,
                wgpu::ShaderStages::VERTEX_FRAGMENT,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        });
        let sheet_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sheet"),
            entries: &[
                entry(
                    0,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    1,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("map"),
            bind_group_layouts: &[Some(&globals_layout), Some(&sheet_layout)],
            immediate_size: 0,
        });
        let node = wgpu::VertexBufferLayout {
            array_stride: size_of::<Ball>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Uint32, 4 => Float32
            ],
        };
        let link = wgpu::VertexBufferLayout {
            array_stride: size_of::<[Vec3; 2]>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
        };
        let pipeline = |name, buffer| pipeline(device, &module, &layout, gpu.target, name, buffer);
        Ok(Resources {
            nodes: pipeline("node", node.clone()),
            names: pipeline("name", node),
            links: pipeline("link", link),
            globals_group: device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("globals"),
                layout: &globals_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: globals.as_entire_binding(),
                }],
            }),
            globals,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("sheet"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            sheet_layout,
            sheet: None,
            map: None,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let camera = self.doc.camera.get();
        let (lighter, next) = self.motion.of(camera);
        let (width, height) = frame.size();
        let size = Vec2::new(width as f32, height as f32);
        if !lighter {
            self.want_names(size / frame.scale());
        }

        let of = (self.doc.version.get(), self.doc.names.drawn.get());
        let map = match resources.map.take() {
            Some(map) if map.of == of => map,
            _ => self.upload(frame.device(), of),
        };
        let sheet = self.sheet_group(resources, frame);
        let map = &*resources.map.insert(map);

        let theme = self.theme.get();
        let colors = &theme.colors;
        let text = frame.scale() * self.doc.text_scale.get();
        // Of a key, one past the last for none.
        let index = |key: Option<u64>| {
            let at = key.and_then(|key| map.keys.binary_search(&key).ok());
            at.unwrap_or(map.keys.len()) as u32
        };
        let globals = Globals {
            view_projection: camera.view_projection(frame.aspect()),
            background: linear(colors.surface_sunken),
            link: linear(colors.text_secondary),
            accent: linear(colors.accent),
            on_accent: linear(colors.text_on_accent),
            plate: linear(colors.surface_raised),
            ink: linear(colors.text_primary),
            size,
            per_unit: camera
                .points_per_unit(camera.target, size.y)
                .map_or(1.0, |per_unit| per_unit * camera.distance),
            dp: frame.scale(),
            reading: READING * text,
            smallest: SMALLEST * text * if lighter { MOVING } else { 1.0 },
            fade_from: camera.distance,
            fade: 0.6 / map.radius,
            selected: index(self.doc.selected()),
            hovered: index(self.doc.hovered.get()),
            current: index(self.doc.current.get()),
            _pad: 0,
        };
        frame
            .queue()
            .write_buffer(&resources.globals, 0, bytemuck::bytes_of(&globals));

        let [r, g, b, _] = globals.background.as_dvec4().to_array();
        let mut pass = frame.begin(wgpu::Color { r, g, b, a: 1.0 });
        pass.set_bind_group(0, &resources.globals_group, &[]);
        pass.set_bind_group(1, &sheet, &[]);
        let nodes = map.keys.len() as u32;
        pass.set_vertex_buffer(0, map.nodes.slice(..));
        pass.set_pipeline(&resources.nodes);
        pass.draw(0..32, 0..nodes);
        pass.set_pipeline(&resources.names);
        pass.draw(0..4, 0..nodes);
        // Each node but the root has one. A buffer with nothing in it has no slice.
        if nodes > 1 {
            pass.set_vertex_buffer(0, map.links.slice(..));
            pass.set_pipeline(&resources.links);
            pass.draw(0..4, 0..nodes - 1);
        }
        next
    }
}

fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    target: GpuTarget,
    name: &str,
    buffer: wgpu::VertexBufferLayout<'_>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: Some(layout),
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
            topology: wgpu::PrimitiveTopology::TriangleStrip,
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
