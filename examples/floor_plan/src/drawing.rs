// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the plan: the floors, the walls and the labels, each kind in one
//! instanced draw with a shader of its own, on what `teksilo::gpu::kit` gives.

use bytemuck::{Pod, Zeroable};
use teksilo::gpu::kit::{IdPick, Look, Marks, Palette, Rects, Shader, Style, View};
use teksilo::gpu::wgpu::util::DeviceExt;
use teksilo::gpu::{GpuCanvas, GpuFrame, GpuRenderer, GpuSetup, Next, wgpu};
use teksilo::prelude::*;

use crate::editor::{Ask, Editor, corners};
use crate::labels;
use crate::plan::{Kind, ROOMS};

/// The shader knows these two by their number.
const INK: Style = Style(0);
const GROUND: Style = Style(1);
/// Of what the keyboard is on: there is its frame alone.
const KEYBOARD: Style = Style(2);

/// The styles of the picture, in the colors of the window.
pub fn styled(palette: &Palette) -> Palette {
    palette
        .clone()
        .style(INK, Look::new(TextRole::Primary))
        .style(GROUND, Look::new(SurfaceRole::Sunken))
        .style(KEYBOARD, Look::new(Color::TRANSPARENT))
}

/// Black on white, whatever the theme.
fn on_paper(palette: Palette) -> Palette {
    palette
        .background(Color::WHITE)
        .style(INK, Look::new(Color::BLACK))
        .style(GROUND, Look::new(Color::WHITE))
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

pub struct Resources {
    view: View,
    ids: IdPick,
    keyboard: Rects,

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
    wall_id: wgpu::RenderPipeline,
    /// Where the GPU can draw the edges of triangles.
    edges: Option<wgpu::RenderPipeline>,
    wall_label: wgpu::RenderPipeline,
    room_label: wgpu::RenderPipeline,
}

pub struct Drawing {
    pub editor: Editor,
    pub sheet: GpuCanvas,
    pub palette: Signal<Palette>,
    /// The edges of the triangles instead of the walls.
    pub wireframe: Signal<bool>,
    /// Whether the GPU can do it: known once the view has one.
    pub has_wireframe: Signal<bool>,
    /// The last click answered.
    pub answered: u64,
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
        let label = if it.kind == Kind::Door {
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
}

impl GpuRenderer for Drawing {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        use wgpu::{PrimitiveTopology, VertexStepMode};
        let device = gpu.device;
        let plan = &self.editor.plan;

        let vertices = |label, contents: &[u8]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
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
        let source = [View::WGSL, include_str!("drawing.wgsl")].concat();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("plan"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });

        let by_wall = wgpu::VertexBufferLayout {
            array_stride: size_of::<WallInstance>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Uint32x2],
        };
        let by_house = wgpu::VertexBufferLayout {
            array_stride: size_of::<HouseInstance>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32],
        };
        let by_corner = wgpu::VertexBufferLayout {
            array_stride: size_of::<FloorVertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![2 => Float32x2, 3 => Uint32],
        };
        let strip = wgpu::PrimitiveState {
            topology: PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let of_walls = |vertex, fragment| {
            Shader::new(&module, vertex, fragment)
                .buffer(by_wall.clone())
                .primitive(strip)
        };
        let of_houses = |vertex, fragment| {
            Shader::new(&module, vertex, fragment)
                .buffer(by_house.clone())
                .buffer(by_corner.clone())
        };
        let has_wireframe = device
            .features()
            .contains(wgpu::Features::POLYGON_MODE_LINE);
        if self.has_wireframe.get() != has_wireframe {
            self.has_wireframe.set(has_wireframe);
        }

        let view = View::flat(device, gpu.target);
        Ok(Resources {
            ids: IdPick::new(&view),
            keyboard: Rects::new(&view),

            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("sheet"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            sheet: None,

            walls: vertices("walls", bytemuck::cast_slice(&walls)),
            houses: vertices("houses", bytemuck::cast_slice(&houses)),
            floors: vertices("floors", bytemuck::cast_slice(&floors)),
            outlines,
            covers: names,

            outline: view.pipeline(
                &of_houses("outline", "nothing")
                    .stencil(wgpu::StencilFaceState {
                        compare: wgpu::CompareFunction::Always,
                        pass_op: wgpu::StencilOperation::Invert,
                        ..Default::default()
                    })
                    .writes(wgpu::ColorWrites::empty()),
            ),
            // It empties the stencil as it goes, so the rooms of a house come in
            // an order in which none is covered by the rectangle of another one
            // before its own.
            cover: view.pipeline(&of_houses("cover", "floor_color").stencil(
                wgpu::StencilFaceState {
                    compare: wgpu::CompareFunction::NotEqual,
                    pass_op: wgpu::StencilOperation::Zero,
                    ..Default::default()
                },
            )),
            wall: view.pipeline(&of_walls("wall", "wall_color")),
            wall_id: IdPick::pipeline(&view, &of_walls("wall", "wall_id")),
            edges: has_wireframe.then(|| {
                view.pipeline(
                    &of_walls("wall", "wall_edges").primitive(wgpu::PrimitiveState {
                        polygon_mode: wgpu::PolygonMode::Line,
                        ..strip
                    }),
                )
            }),
            wall_label: view.pipeline(&of_walls("wall_label", "label_color").group(&sheet_layout)),
            room_label: view.pipeline(
                &of_houses("room_label", "label_color")
                    .group(&sheet_layout)
                    .primitive(strip),
            ),
            sheet_layout,
            view,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let ((width, height), scale) = (frame.size(), frame.scale());
        let picture = Size::new(width as f32 / scale, height as f32 / scale);
        // A sheet of paper has another shape than the view.
        let camera = self.editor.camera.get();
        let camera = camera.framed(self.editor.camera.size.get(), picture);
        let plan = self.editor.plan.clone();
        for wall in plan.take_changed() {
            let at = (wall * size_of::<WallInstance>()) as u64;
            let instance = self.instance(wall);
            let bytes = bytemuck::bytes_of(&instance);
            frame.queue().write_buffer(&resources.walls, at, bytes);
        }
        let sheet = self.sheet_group(resources, frame);
        let walls = 0..plan.walls().len() as u32;
        let houses = 0..plan.houses().len() as u32;

        // Paper has nothing of what is only for the screen.
        let paper = self.editor.paper.get();
        let palette = self.palette.get();
        let palette = if paper { on_paper(palette) } else { palette };
        let on = self.editor.current.get();
        let on = on.filter(|key| !paper && !plan.is_lifted(*key as usize));
        if let Some(key) = on {
            let [from, to] = corners(self.editor.rect_of(key));
            // Two points away from it, for the frame is inside.
            let around = 8.0 / camera.zoom;
            resources.keyboard.write(frame, |list| {
                let size = [0, 1].map(|n| (to[n] - from[n] + 2.0 * around) as f32);
                list.origin(from.map(|v| v - around))
                    .rect([0.0; 2], size, KEYBOARD.key(0));
            });
            resources.keyboard.mark(Marks {
                current: Some(0),
                ..Marks::default()
            });
        }
        let ask = self.editor.ask.get();
        if ask.count != self.answered && !paper {
            self.answered = ask.count;
            let Ask { at, .. } = ask;
            let editor = self.editor.clone();
            let Resources {
                wall_id,
                walls: buffer,
                ..
            } = &*resources;
            resources.ids.pick(
                frame,
                camera.project([at.x.into(), at.y.into()]),
                |pass| {
                    pass.set_pipeline(wall_id);
                    pass.set_vertex_buffer(0, buffer.slice(..));
                    pass.draw(0..4, walls.clone());
                },
                // See `wall_id` in the shader.
                move |id| editor.answered(ask, id.map(|id| id as usize - 1)),
            );
        }

        let wireframe = resources.edges.as_ref().filter(|_| self.wireframe.get());
        let mut pass = resources.view.begin(frame, &camera, &palette);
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
        if 15.0 * camera.zoom >= 5.0 {
            pass.set_bind_group(1, &sheet, &[]);
            pass.set_pipeline(&resources.wall_label);
            pass.draw(0..4, walls);
            pass.set_vertex_buffer(0, resources.houses.slice(..));
            pass.set_pipeline(&resources.room_label);
            for room in 0..ROOMS.len() as u32 {
                let first = resources.covers + 4 * room;
                pass.draw(first..first + 4, houses.clone());
            }
        }
        if on.is_some() {
            resources.keyboard.draw(&mut pass);
        }
        Next::Idle
    }
}
