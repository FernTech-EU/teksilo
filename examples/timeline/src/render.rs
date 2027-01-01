// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the tracks, the clips and their waveforms with wgpu.

use bytemuck::{Pod, Zeroable};
use teksilo::core::styles::Theme;
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, Next, wgpu};
use teksilo::prelude::*;

use crate::document::Document;
use crate::model::{Clip, TRACKS};
use crate::sound::{self, LEVELS, SAMPLES, SOUNDS, Sounds};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    line: [f32; 4],
    ring: [f32; 4],
    size: [f32; 2],
    scale: f32,
    per_pixel: f32,
    strip: f32,
    level: u32,
    block: u32,
    blocks: u32,
}

/// A track, a graduation or a clip.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Shape {
    rect: [f32; 4],
    fill: [f32; 4],
    wave: [f32; 4],
    flags: u32,
    sound: u32,
    sample: u32,
    fraction: f32,
}

const SELECTED: u32 = 1;
const CURRENT: u32 = 2;
const SOUND: u32 = 4;

/// What one sound takes in the buffer of the peaks.
const SOUND_BYTES: u64 = 4 * sound_blocks() as u64;

const fn sound_blocks() -> usize {
    let (mut blocks, mut level) = (0, 0);
    while level < LEVELS {
        blocks += SAMPLES >> (2 * level);
        level += 1;
    }
    blocks
}

pub struct Resources {
    bodies: wgpu::RenderPipeline,
    waveforms: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    peaks: wgpu::Buffer,
    /// Which sounds are in `peaks`.
    there: [bool; SOUNDS],
    bind_group: wgpu::BindGroup,
    shapes: wgpu::Buffer,
}

pub struct TimelineRenderer {
    document: Document,
    sounds: Sounds,
    theme: Signal<Theme>,
    text_scale: Signal<f32>,
    /// The object the keyboard is on.
    current: Signal<Option<u64>>,
    /// Kept from one picture to the next for its memory.
    shapes: Vec<Shape>,
}

/// The height of the name of a clip, in logical points.
pub fn name_height(text_scale: f32) -> f32 {
    18.0 * text_scale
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

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn with_alpha([r, g, b]: Rgb, a: f32) -> [f32; 4] {
    [r, g, b, a]
}

/// One color for each sound, around the wheel.
fn hue(sound: usize) -> Rgb {
    let turn = sound as f32 * 0.618;
    std::array::from_fn(|i| {
        let angle = std::f32::consts::TAU * (turn + i as f32 / 3.0);
        0.35 + 0.3 * angle.cos()
    })
}

impl TimelineRenderer {
    pub fn new(
        document: Document,
        sounds: Sounds,
        theme: Signal<Theme>,
        text_scale: Signal<f32>,
        current: Signal<Option<u64>>,
    ) -> Self {
        Self {
            document,
            sounds,
            theme,
            text_scale,
            current,
            shapes: Vec::new(),
        }
    }

    /// Everything the picture shows, from the back to the front.
    fn list_shapes(&mut self, (width, height): (f32, f32), scale: f32) {
        let theme = self.theme.get();
        let colors = &theme.colors;
        let (ground, ink) = (linear(colors.surface_sunken), linear(colors.text_primary));
        let shapes = &mut self.shapes;
        shapes.clear();
        let plain = |rect: [f32; 4], color: Rgb| Shape {
            rect,
            fill: with_alpha(color, 1.0),
            wave: [0.0; 4],
            flags: 0,
            sound: 0,
            sample: 0,
            fraction: 0.0,
        };

        let doc = &self.document;
        let axes = doc.axes.get();
        for track in 0..TRACKS.len() {
            let y = axes.y(track) * scale;
            let bottom = y + axes.lane as f32 * scale - scale;
            if y < height && bottom > 0.0 {
                let shade = if track % 2 == 0 { 0.03 } else { 0.06 };
                shapes.push(plain([0.0, y, width, bottom], mix(ground, ink, shade)));
            }
        }
        let step = axes.graduation();
        let mut at = (axes.start / step as f64).ceil() as i64 * step;
        loop {
            let x = (axes.x(at as f64) * scale).round();
            if x >= width {
                break;
            }
            let line = [x, 0.0, x + scale.round().max(1.0), height];
            shapes.push(plain(line, mix(ground, ink, 0.15)));
            at += step;
        }

        let selected = doc.selected.get();
        let current = self.current.get();
        let heard: Vec<bool> = doc.heard.iter().map(Signal::get).collect();
        doc.each_shown(|clip| {
            let rect = doc.rect(clip);
            let (top, bottom) = (rect.y * scale, (rect.y + rect.height) * scale);
            let (left, right) = (rect.x * scale, (rect.x + rect.width) * scale);
            if right < 0.0 || left > width || bottom < 0.0 || top > height {
                return;
            }
            // An hour is too wide for the numbers of a shader: what is far
            // outside is cut here, and its corners are not seen.
            let cut = left.max(-32.0);
            let (sample, fraction) = playing_at(
                clip,
                f64::from(cut - left) * axes.per_point / f64::from(scale),
            );
            let color = hue(clip.sound);
            let loud = if heard[clip.track] { 1.0 } else { 0.35 };
            shapes.push(Shape {
                rect: [cut, top, right.min(width + 32.0), bottom],
                fill: with_alpha(mix(ground, color, 0.6 * loud), 1.0),
                wave: with_alpha(mix(color, ink, 0.6), loud),
                flags: SOUND
                    | if selected.contains(&clip.key) {
                        SELECTED
                    } else {
                        0
                    }
                    | if current == Some(clip.key) {
                        CURRENT
                    } else {
                        0
                    },
                sound: (clip.sound * sound_blocks()) as u32,
                sample,
                fraction,
            });
        });
        if let Some(track) = current.and_then(Document::track_of) {
            let y = axes.y(track) * scale;
            let mut row = plain([0.0, y, width, y + axes.lane as f32 * scale], ground);
            row.fill = [0.0; 4];
            row.flags = CURRENT;
            shapes.push(row);
        }
    }

    /// Put one more sound on the GPU, if one is ready. Returns whether another
    /// one is.
    fn upload_sound(&self, resources: &mut Resources, queue: &wgpu::Queue) -> bool {
        let mut ready = (0..SOUNDS)
            .filter(|&n| !resources.there[n])
            .filter_map(|n| Some((n, self.sounds[n].get()?)));
        let next = ready.next();
        let more = ready.next().is_some();
        if let Some((n, peaks)) = next {
            let at = n as u64 * SOUND_BYTES;
            queue.write_buffer(&resources.peaks, at, bytemuck::cast_slice(peaks));
            resources.there[n] = true;
        }
        more
    }
}

/// The sample of its sound a clip plays `after` its start, whole and rest.
fn playing_at(clip: &Clip, after: f64) -> (u32, f32) {
    let whole = after.floor();
    let sample = (clip.offset + whole as i64).rem_euclid(SAMPLES as i64);
    (sample as u32, (after - whole) as f32)
}

impl GpuRenderer for TimelineRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let device = gpu.device;
        if device.limits().max_storage_buffers_per_shader_stage == 0 {
            return Err("this GPU gives a shader no storage buffer to read the sound from".into());
        }
        let buffer = |label, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let globals = buffer(
            "globals",
            size_of::<Globals>() as u64,
            wgpu::BufferUsages::UNIFORM,
        );
        // Zero until a sound is there: silence.
        let peaks = buffer(
            "peaks",
            SOUND_BYTES * SOUNDS as u64,
            wgpu::BufferUsages::STORAGE,
        );
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let storage = wgpu::BufferBindingType::Storage { read_only: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("timeline"),
            entries: &[
                entry(0, both, wgpu::BufferBindingType::Uniform),
                entry(1, wgpu::ShaderStages::FRAGMENT, storage),
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("timeline"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: globals.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: peaks.as_entire_binding(),
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("timeline"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::include_wgsl!("timeline.wgsl"));
        let pipeline = |fragment: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("shape"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Shape>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Uint32x3,
                            4 => Float32
                        ],
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.target.color,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: gpu.target.samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        };
        Ok(Resources {
            bodies: pipeline("body"),
            waveforms: pipeline("waveform"),
            globals,
            peaks,
            there: [false; SOUNDS],
            bind_group,
            shapes: buffer("shapes", 64 << 10, wgpu::BufferUsages::VERTEX),
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let (width, height) = frame.size();
        let (width, height) = (width as f32, height as f32);
        let scale = frame.scale();
        self.list_shapes((width, height), scale);
        let bytes: &[u8] = bytemuck::cast_slice(&self.shapes);
        if bytes.len() as u64 > resources.shapes.size() {
            resources.shapes = frame.device().create_buffer(&wgpu::BufferDescriptor {
                label: Some("shapes"),
                size: (bytes.len() as u64).next_power_of_two(),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        frame.queue().write_buffer(&resources.shapes, 0, bytes);
        let more = self.upload_sound(resources, frame.queue());

        let theme = self.theme.get();
        let per_pixel = self.document.axes.get().per_point / f64::from(scale);
        // The coarsest level that still has a whole block under each pixel.
        let level = (per_pixel.log2() / 2.0)
            .floor()
            .clamp(0.0, f64::from(LEVELS - 1)) as u32;
        let globals = Globals {
            line: with_alpha(linear(theme.colors.text_primary), 1.0),
            ring: with_alpha(linear(theme.colors.focus_ring), 1.0),
            size: [width, height],
            scale,
            per_pixel: per_pixel as f32,
            strip: name_height(self.text_scale.get()) * scale,
            level: sound::start_of(level) as u32,
            block: 1 << (2 * level),
            blocks: (SAMPLES >> (2 * level)) as u32,
        };
        frame
            .queue()
            .write_buffer(&resources.globals, 0, bytemuck::bytes_of(&globals));

        let [r, g, b] = linear(theme.colors.surface_sunken).map(f64::from);
        let mut pass = frame.begin(wgpu::Color { r, g, b, a: 1.0 });
        pass.set_bind_group(0, &resources.bind_group, &[]);
        pass.set_vertex_buffer(0, resources.shapes.slice(..));
        for pipeline in [&resources.bodies, &resources.waveforms] {
            pass.set_pipeline(pipeline);
            pass.draw(0..4, 0..self.shapes.len() as u32);
        }
        if more { Next::NextFrame } else { Next::Idle }
    }
}
