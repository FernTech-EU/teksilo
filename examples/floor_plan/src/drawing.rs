// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the plan with wgpu: the floors, the walls and the labels, each kind in
//! one instanced draw. It also answers which wall is under a click.

use bytemuck::{Pod, Zeroable};
use teksilo::core::styles::Theme;
use teksilo::gpu::wgpu::util::DeviceExt;
use teksilo::gpu::{GpuCanvas, GpuFrame, GpuRenderer, GpuSetup, Next, wgpu};
use teksilo::prelude::*;

use crate::editor::{Ask, Editor};
use crate::labels;
use crate::plan::ROOMS;

/// Mirrors `Globals` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    ink: [f32; 4],
    ground: [f32; 4],
    accent: [f32; 4],
    ring: [f32; 4],
    turn: [f32; 2],
    pan: [f32; 2],
    size: [f32; 2],
    scale: f32,
    zoom: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WallInstance {
    rect: [f32; 4],
    /// Its kind, and whether it is lifted.
    style: u32,
    label: u32,
}

const LIFTED: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HouseInstance {
    origin: [f32; 2],
    mirrored: f32,
}

/// A corner of a room, with its pattern, or a name, with its cell.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FloorVertex {
    at: [f32; 2],
    what: u32,
}

/// How far from the click a wall is taken, in pixels: the side of the square of
/// ids, and its middle.
const SIDE: u32 = 15;
const MIDDLE: u32 = SIDE / 2;
const ROW: u32 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
const IDS: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;

pub struct Resources {
    globals: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    sheet_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// The sheet as it was last drawn, with what gives it to the shader.
    sheet: Option<(wgpu::TextureView, wgpu::BindGroup)>,

    walls: wgpu::Buffer,
    houses: wgpu::Buffer,
    floors: wgpu::Buffer,
    /// The vertices of `floors`: triangles that fill the rooms, the rectangles
    /// around the rooms, the names.
    outlines: u32,
    covers: u32,

    outline: wgpu::RenderPipeline,
    cover: wgpu::RenderPipeline,
    wall: wgpu::RenderPipeline,
    /// Where the GPU can draw the edges of triangles.
    edges: Option<wgpu::RenderPipeline>,
    wall_label: wgpu::RenderPipeline,
    room_label: wgpu::RenderPipeline,
    ring: wgpu::RenderPipeline,

    id: wgpu::RenderPipeline,
    ids: wgpu::Texture,
    ids_back: wgpu::Buffer,
}

pub struct Drawing {
    pub editor: Editor,
    pub sheet: GpuCanvas,
    pub theme: Signal<Theme>,
    /// The edges of the triangles instead of the walls.
    pub wireframe: Signal<bool>,
    /// Whether the GPU can do it: known once the view has one.
    pub has_wireframe: Signal<bool>,
    /// The last click answered.
    pub answered: u64,
}

type Rgb = [f32; 3];

/// A theme color, encoded in sRGB, as the linear light a shader works in.
fn linear(c: Color) -> Rgb {
    [c.r(), c.g(), c.b()].map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

fn opaque([r, g, b]: Rgb) -> [f32; 4] {
    [r, g, b, 1.0]
}

/// The triangles of the rooms, then the rectangles around them, then the names.
/// Returns where the second and the third begin.
fn floors() -> (Vec<FloorVertex>, u32, u32) {
    let vertex = |(x, y): (f32, f32), what| FloorVertex {
        at: [x / 2.0, y / 2.0],
        what,
    };
    let mut vertices = Vec::new();
    // A room with a corner that goes in is not the sum of triangles from its
    // first corner: some go out of it and others over each other. Each one
    // flips the stencil, so what is left is what is in the room.
    for room in &ROOMS {
        for side in room.corners[1..].windows(2) {
            vertices.extend([room.corners[0], side[0], side[1]].map(|at| vertex(at, 0)));
        }
    }
    let covers = vertices.len() as u32;
    for room in &ROOMS {
        let over = |pick: fn(&(f32, f32)) -> f32, best: fn(f32, f32) -> f32| {
            room.corners.iter().map(pick).reduce(best).expect("corners")
        };
        let (left, right) = (over(|c| c.0, f32::min), over(|c| c.0, f32::max));
        let (top, bottom) = (over(|c| c.1, f32::min), over(|c| c.1, f32::max));
        let corners = [(left, top), (right, top), (left, bottom), (right, bottom)];
        for n in [0, 1, 2, 2, 1, 3] {
            vertices.push(vertex(corners[n], room.pattern as u32));
        }
    }
    let names = vertices.len() as u32;
    for (cell, room) in ROOMS.iter().enumerate() {
        let name = labels::label(cell, room.name);
        vertices.extend([vertex(room.name_at, name); 4]);
    }
    (vertices, covers, names)
}

/// What a pipeline of the picture has of its own.
struct Draws<'a> {
    vertex: &'a str,
    fragment: &'a str,
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    topology: wgpu::PrimitiveTopology,
    polygons: wgpu::PolygonMode,
    stencil: wgpu::StencilFaceState,
    writes: wgpu::ColorWrites,
}

impl Drawing {
    fn instance(&self, wall: usize) -> WallInstance {
        let plan = &self.editor.plan;
        let it = plan.wall(wall);
        let Rect {
            x,
            y,
            width,
            height,
        } = it.rect;
        let lifted = if plan.is_lifted(wall) { LIFTED } else { 0 };
        // The swing of a door is where its length would be.
        let label = if it.kind == crate::plan::Kind::Door {
            0
        } else {
            labels::length_label(plan, it.length())
        };
        WallInstance {
            rect: [x, y, width, height],
            style: it.kind as u32 | lifted,
            label,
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

    /// Draw the ids of the walls around a click, and ask for them.
    fn pick(&mut self, resources: &Resources, frame: &mut GpuFrame<'_>, at: Point, ask: Ask) {
        let (width, height) = frame.size();
        let ids = resources.ids.create_view(&Default::default());
        let mut pass = frame
            .encoder()
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ids"),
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
        // The picture, moved so that the click is in the middle of the texture.
        let middle = MIDDLE as f32;
        let (left, top) = (middle - at.x.floor(), middle - at.y.floor());
        pass.set_viewport(left, top, width as f32, height as f32, 0.0, 1.0);
        pass.set_bind_group(0, &resources.globals_group, &[]);
        pass.set_pipeline(&resources.id);
        pass.set_vertex_buffer(0, resources.walls.slice(..));
        pass.draw(0..4, 0..self.editor.plan.walls().len() as u32);
        drop(pass);
        frame.encoder().copy_texture_to_buffer(
            resources.ids.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &resources.ids_back,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(ROW),
                    rows_per_image: None,
                },
            },
            resources.ids.size(),
        );
        let editor = self.editor.clone();
        let size = u64::from(ROW * SIDE);
        frame.read_back(&resources.ids_back, 0..size, move |bytes| {
            editor.answered(ask, nearest(bytes));
        });
    }
}

/// The wall nearest to the middle of the square of ids.
fn nearest(bytes: &[u8]) -> Option<usize> {
    let ids = bytes.chunks(ROW as usize).enumerate().flat_map(|(y, row)| {
        let (ids, _) = row[..4 * SIDE as usize].as_chunks::<4>();
        ids.iter().enumerate().map(move |(x, id)| (x, y, id))
    });
    ids.filter_map(|(x, y, id)| {
        let id = u32::from_ne_bytes(*id).checked_sub(1)?;
        let middle = MIDDLE as usize;
        let away = x.abs_diff(middle).pow(2) + y.abs_diff(middle).pow(2);
        Some((away, id as usize))
    })
    .min()
    .map(|(_, id)| id)
}

impl GpuRenderer for Drawing {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        use wgpu::{BufferUsages, PrimitiveTopology, VertexFormat, VertexStepMode};
        let device = gpu.device;
        let plan = &self.editor.plan;

        let buffer = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage: usage | BufferUsages::COPY_DST,
            })
        };
        let count = plan.walls().len();
        let walls: Vec<WallInstance> = (0..count).map(|wall| self.instance(wall)).collect();
        plan.take_changed();
        let houses: Vec<HouseInstance> = plan
            .houses()
            .iter()
            .map(|house| HouseInstance {
                origin: [house.origin.x, house.origin.y],
                mirrored: if house.mirrored { 1.0 } else { 0.0 },
            })
            .collect();
        let (floors, outlines, names) = floors();
        let globals = buffer(
            "globals",
            bytemuck::bytes_of(&Globals::zeroed()),
            BufferUsages::UNIFORM,
        );

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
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
        let of_fragment = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let sheet_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sheet"),
            entries: &[
                of_fragment(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                of_fragment(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("plan"),
            bind_group_layouts: &[Some(&globals_layout), Some(&sheet_layout)],
            immediate_size: 0,
        });
        let ids_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ids"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::include_wgsl!("drawing.wgsl"));

        let wall_attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Uint32x2];
        let house_attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32];
        let floor_attributes = [
            wgpu::VertexAttribute {
                format: VertexFormat::Float32x2,
                offset: 0,
                shader_location: 2,
            },
            wgpu::VertexAttribute {
                format: VertexFormat::Uint32,
                offset: 8,
                shader_location: 3,
            },
        ];
        fn layout_of<T>(
            step_mode: VertexStepMode,
            attributes: &[wgpu::VertexAttribute],
        ) -> Option<wgpu::VertexBufferLayout<'_>> {
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<T>() as u64,
                step_mode,
                attributes,
            })
        }
        let by_wall = [layout_of::<WallInstance>(
            VertexStepMode::Instance,
            &wall_attributes,
        )];
        let by_house = [
            layout_of::<HouseInstance>(VertexStepMode::Instance, &house_attributes),
            layout_of::<FloorVertex>(VertexStepMode::Vertex, &floor_attributes),
        ];

        let pipeline = |draws: Draws<'_>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(draws.vertex),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(draws.vertex),
                    compilation_options: Default::default(),
                    buffers: draws.buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(draws.fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.target.color,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: draws.writes,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: draws.topology,
                    polygon_mode: draws.polygons,
                    ..Default::default()
                },
                depth_stencil: gpu.target.depth.map(|format| wgpu::DepthStencilState {
                    format,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::Always),
                    stencil: wgpu::StencilState {
                        front: draws.stencil,
                        back: draws.stencil,
                        read_mask: !0,
                        write_mask: !0,
                    },
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: gpu.target.samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        };
        let plain = |vertex, fragment, buffers| Draws {
            vertex,
            fragment,
            buffers,
            topology: PrimitiveTopology::TriangleStrip,
            polygons: wgpu::PolygonMode::Fill,
            stencil: wgpu::StencilFaceState::IGNORE,
            writes: wgpu::ColorWrites::ALL,
        };
        let has_wireframe = device
            .features()
            .contains(wgpu::Features::POLYGON_MODE_LINE);
        if self.has_wireframe.get() != has_wireframe {
            self.has_wireframe.set(has_wireframe);
        }

        let ids = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ids"),
            size: wgpu::Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: IDS,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Ok(Resources {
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
            sheet: None,

            walls: buffer("walls", bytemuck::cast_slice(&walls), BufferUsages::VERTEX),
            houses: buffer(
                "houses",
                bytemuck::cast_slice(&houses),
                BufferUsages::VERTEX,
            ),
            floors: buffer(
                "floors",
                bytemuck::cast_slice(&floors),
                BufferUsages::VERTEX,
            ),
            outlines,
            covers: names,

            outline: pipeline(Draws {
                topology: PrimitiveTopology::TriangleList,
                stencil: wgpu::StencilFaceState {
                    compare: wgpu::CompareFunction::Always,
                    pass_op: wgpu::StencilOperation::Invert,
                    ..Default::default()
                },
                writes: wgpu::ColorWrites::empty(),
                ..plain("outline", "nothing", &by_house)
            }),
            // It empties the stencil as it goes, so the rooms of a house come in
            // an order in which none is covered by the rectangle of another one
            // before its own.
            cover: pipeline(Draws {
                topology: PrimitiveTopology::TriangleList,
                stencil: wgpu::StencilFaceState {
                    compare: wgpu::CompareFunction::NotEqual,
                    pass_op: wgpu::StencilOperation::Zero,
                    ..Default::default()
                },
                ..plain("cover", "floor_color", &by_house)
            }),
            wall: pipeline(plain("wall", "wall_color", &by_wall)),
            edges: has_wireframe.then(|| {
                pipeline(Draws {
                    polygons: wgpu::PolygonMode::Line,
                    ..plain("wall", "wall_edges", &by_wall)
                })
            }),
            wall_label: pipeline(plain("wall_label", "label_color", &by_wall)),
            room_label: pipeline(plain("room_label", "label_color", &by_house)),
            ring: pipeline(plain("ring", "ring_color", &[])),

            id: device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("ids"),
                layout: Some(&ids_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("wall"),
                    compilation_options: Default::default(),
                    buffers: &by_wall,
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("wall_id"),
                    compilation_options: Default::default(),
                    targets: &[Some(IDS.into())],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            }),
            ids,
            ids_back: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ids"),
                size: u64::from(ROW * SIDE),
                usage: BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            sheet_layout,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let (width, height) = frame.size();
        let size = [width as f32, height as f32];
        let to_picture = self.editor.camera.to_picture(size[0], size[1]);
        let [cos, sin, _, _, pan_x, pan_y] = to_picture.m;
        let zoom = cos.hypot(sin);
        let plan = self.editor.plan.clone();
        for wall in plan.take_changed() {
            let at = (wall * size_of::<WallInstance>()) as u64;
            let instance = self.instance(wall);
            let bytes = bytemuck::bytes_of(&instance);
            frame.queue().write_buffer(&resources.walls, at, bytes);
        }

        // Black on white on paper, without what is only for the screen.
        let paper = self.editor.paper.get();
        let theme = self.theme.get();
        let (ink, ground) = if paper {
            ([0.0; 3], [1.0; 3])
        } else {
            (
                linear(theme.colors.text_primary),
                linear(theme.colors.surface_sunken),
            )
        };
        let ring = self.editor.current.get();
        let ring = ring.filter(|key| !paper && !plan.is_lifted(*key as usize));
        let ring = ring.map(|key| self.editor.rect_of(key));
        let globals = Globals {
            ink: opaque(ink),
            ground: opaque(ground),
            accent: opaque(linear(theme.colors.focus_ring)),
            ring: ring.map_or([0.0; 4], |ring| ring.to_array()),
            turn: [cos, sin],
            pan: [pan_x, pan_y],
            size,
            scale: frame.scale(),
            zoom,
        };
        frame
            .queue()
            .write_buffer(&resources.globals, 0, bytemuck::bytes_of(&globals));

        let sheet = self.sheet_group(resources, frame);
        let ask = self.editor.ask.get();
        if ask.count != self.answered && !paper {
            self.answered = ask.count;
            self.pick(resources, frame, to_picture.apply_point(ask.at), ask);
        }

        let walls = 0..plan.walls().len() as u32;
        let houses = 0..plan.houses().len() as u32;
        let wireframe = resources.edges.as_ref().filter(|_| self.wireframe.get());
        let [r, g, b] = ground.map(f64::from);
        let mut pass = frame.begin(wgpu::Color { r, g, b, a: 1.0 });
        pass.set_bind_group(0, &resources.globals_group, &[]);
        pass.set_bind_group(1, &sheet, &[]);

        pass.set_vertex_buffer(0, resources.houses.slice(..));
        pass.set_vertex_buffer(1, resources.floors.slice(..));
        pass.set_pipeline(&resources.outline);
        pass.draw(0..resources.outlines, houses.clone());
        pass.set_pipeline(&resources.cover);
        pass.draw(resources.outlines..resources.covers, houses.clone());

        pass.set_vertex_buffer(0, resources.walls.slice(..));
        pass.set_pipeline(wireframe.unwrap_or(&resources.wall));
        pass.draw(0..4, walls.clone());

        // See `label` in the shader: they would all be too small to read.
        if 15.0 * zoom >= 5.0 * globals.scale {
            pass.set_pipeline(&resources.wall_label);
            pass.draw(0..4, walls);
            pass.set_vertex_buffer(0, resources.houses.slice(..));
            pass.set_pipeline(&resources.room_label);
            for room in 0..ROOMS.len() as u32 {
                let first = resources.covers + 4 * room;
                pass.draw(first..first + 4, houses.clone());
            }
        }
        if ring.is_some() {
            pass.set_pipeline(&resources.ring);
            pass.draw(0..4, 0..1);
        }
        Next::Idle
    }
}
