// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws the tracks and the clips with the units of `teksilo::gpu::kit`, and the
//! waveforms in them with a shader of its own.

use bytemuck::{Pod, Zeroable};
use teksilo::gpu::kit::{
    Look, Marks, Paint, Palette, RectList, Rects, Shader, Style, View, linear,
};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, Next, wgpu};
use teksilo::prelude::*;

use crate::axes::{Axes, graduation};
use crate::document::Document;
use crate::model::{Clip, TRACKS};
use crate::sound::{self, LEVELS, SAMPLES, SOUNDS, Sounds};

const TRACK: Style = Style(0);
const OTHER_TRACK: Style = Style(1);
const GRADUATION: Style = Style(2);
const CLIP: Style = Style(3);
/// Over the clip or the track the keyboard is on: there is its frame alone.
const KEYBOARD: Style = Style(4);

/// What the waveforms need to know that the view does not. Mirrors `Sound` in
/// the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    per_pixel: f32,
    strip: f32,
    level: u32,
    block: u32,
    blocks: u32,
    rest: [u32; 3],
}

/// The waveform of a clip.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Wave {
    /// In device pixels: left, top, right and bottom.
    rect: [f32; 4],
    color: [f32; 4],
    sound: u32,
    sample: u32,
    fraction: f32,
}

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
    view: View,
    shapes: Rects,
    keyboard: Rects,
    waveforms: wgpu::RenderPipeline,
    waves: wgpu::Buffer,
    globals: wgpu::Buffer,
    peaks: wgpu::Buffer,
    /// Which sounds are in `peaks`.
    there: [bool; SOUNDS],
    bind_group: wgpu::BindGroup,
}

pub struct TimelineRenderer {
    pub document: Document,
    pub sounds: Sounds,
    pub palette: Signal<Palette>,
    pub text_scale: Signal<f32>,
    /// The object the keyboard is on.
    pub current: Signal<Option<u64>>,
}

/// The height of the name of a clip, in logical points.
pub fn name_height(text_scale: f32) -> f32 {
    18.0 * text_scale
}

/// The styles of the picture, in the colors of the window.
pub fn styled(palette: &Palette) -> Palette {
    let ink = palette.color(TextRole::Primary);
    palette
        .clone()
        .style(TRACK, Look::new(ink.with_alpha(0.03)))
        .style(OTHER_TRACK, Look::new(ink.with_alpha(0.06)))
        .style(GRADUATION, Look::new(ink.with_alpha(0.12)))
        .style(CLIP, Look::new(ink).rounded(4.0))
        .style(KEYBOARD, Look::new(Color::TRANSPARENT).rounded(4.0))
}

/// One color for each sound, around the wheel.
fn hue(sound: usize) -> Color {
    Color::from_hsv(sound as f32 * 0.618 * 360.0 % 360.0, 0.55, 0.8)
}

impl TimelineRenderer {
    /// Everything the picture shows, from the back to the front.
    fn list(&self, list: &mut RectList, waves: &mut Vec<Wave>, size: Size, scale: f32) {
        let doc = &self.document;
        let [time, tracks] = doc.axes.get();
        // From the corner of the view, near what shows. It is given points.
        list.origin([time.start, tracks.start]);
        let mut rect = |rect: Rect, paint: Paint| {
            let [from, to] = corners([time, tracks], rect);
            list.rect(from, to, paint);
        };

        let lane = doc.lane();
        for track in 0..TRACKS.len() {
            let style = [TRACK, OTHER_TRACK][track % 2];
            let y = tracks.at(track as f64);
            rect(Rect::new(0.0, y, size.width, lane - 1.0), style.into());
        }
        let step = graduation(&time);
        let mut at = (time.start / step as f64).ceil() as i64 * step;
        loop {
            // On whole pixels.
            let x = (time.at(at as f64) * scale).round() / scale;
            if x >= size.width {
                break;
            }
            let width = scale.round().max(1.0) / scale;
            rect(Rect::new(x, 0.0, width, size.height), GRADUATION.into());
            at += step;
        }

        let palette = self.palette.get();
        let ground = palette.color(SurfaceRole::Sunken);
        let ink = palette.color(TextRole::Primary);
        let selected = doc.selected.get();
        let heard: Vec<bool> = doc.heard.iter().map(Signal::get).collect();
        doc.each_shown(|clip| {
            let of = doc.rect(clip);
            if of.right() < 0.0 || of.x > size.width || of.bottom() < 0.0 || of.y > size.height {
                return;
            }
            let color = hue(clip.sound);
            let loud = if heard[clip.track] { 1.0 } else { 0.35 };
            let paint = CLIP.color(ground.mix(color, 0.6 * loud));
            let selected = selected.contains(&clip.key);
            rect(of, paint.key(clip.key as u32).selected(selected));

            // An hour is too wide for the numbers of a shader: what is far
            // outside is cut here, and its corners are not seen.
            let cut = of.x.max(-32.0);
            let (sample, fraction) = playing_at(clip, time.span(cut - of.x));
            let (right, bottom) = (of.right().min(size.width + 32.0), of.bottom());
            waves.push(Wave {
                rect: [cut, of.y, right, bottom].map(|v| v * scale),
                color: linear(color.mix(ink, 0.6).with_alpha(loud)),
                sound: (clip.sound * sound_blocks()) as u32,
                sample,
                fraction,
            });
        });
    }

    /// Where the clip or the track of this key is in a view of `size`.
    fn keyboard_on(&self, key: u64, size: Size) -> Option<Rect> {
        let doc = &self.document;
        let Some(track) = Document::track_of(key) else {
            return doc.clip(key).map(|clip| doc.rect(&clip));
        };
        let y = doc.axes.get()[1].at(track as f64);
        Some(Rect::new(0.0, y, size.width, doc.lane()))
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

/// A rectangle of the view in samples and tracks, from what its corner shows.
fn corners([time, tracks]: Axes, rect: Rect) -> [[f32; 2]; 2] {
    [(rect.x, rect.y), (rect.right(), rect.bottom())]
        .map(|(x, y)| [time.span(x) as f32, tracks.span(y) as f32])
}

/// The sample of its sound a clip plays `after` its start, whole and rest.
fn playing_at(clip: &Clip, after: f64) -> (u32, f32) {
    let whole = after.floor();
    let sample = (clip.offset + whole as i64).rem_euclid(SAMPLES as i64);
    (sample as u32, (after - whole) as f32)
}

fn buffer(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("timeline"),
        size,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl GpuRenderer for TimelineRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let device = gpu.device;
        if device.limits().max_storage_buffers_per_shader_stage == 0 {
            return Err("this GPU gives a shader no storage buffer to read the sound from".into());
        }
        let view = View::flat(device, gpu.target);
        let globals = buffer(
            device,
            size_of::<Globals>() as u64,
            wgpu::BufferUsages::UNIFORM,
        );
        // Zero until a sound is there: silence.
        let peaks = buffer(
            device,
            SOUND_BYTES * SOUNDS as u64,
            wgpu::BufferUsages::STORAGE,
        );
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let storage = wgpu::BufferBindingType::Storage { read_only: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("timeline"),
            entries: &[
                entry(0, wgpu::BufferBindingType::Uniform),
                entry(1, storage),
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
        let source = [View::WGSL, include_str!("waveform.wgsl")].concat();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("waveform"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let waves = wgpu::VertexBufferLayout {
            array_stride: size_of::<Wave>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x4, 1 => Float32x4, 2 => Uint32x2, 3 => Float32
            ],
        };
        let strip = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let waveforms = Shader::new(&module, "wave_vertex", "wave_fragment")
            .buffer(waves)
            .group(&layout)
            .primitive(strip);
        Ok(Resources {
            shapes: Rects::new(&view),
            keyboard: Rects::new(&view),
            waveforms: view.pipeline(&waveforms),
            view,
            waves: buffer(device, 64 << 10, wgpu::BufferUsages::VERTEX),
            globals,
            peaks,
            there: [false; SOUNDS],
            bind_group,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let (width, height) = frame.size();
        let scale = frame.scale();
        let size = Size::new(width as f32 / scale, height as f32 / scale);
        let mut waves = Vec::new();
        resources
            .shapes
            .write(frame, |list| self.list(list, &mut waves, size, scale));
        let axes = self.document.axes.get();
        let current = self
            .current
            .get()
            .and_then(|key| self.keyboard_on(key, size));
        if let Some(rect) = current {
            let [from, to] = corners(axes, rect);
            resources.keyboard.write(frame, |list| {
                list.origin(axes.map(|axis| axis.start))
                    .rect(from, to, KEYBOARD.key(0));
            });
            resources.keyboard.mark(Marks {
                current: Some(0),
                ..Marks::default()
            });
        }
        let bytes: &[u8] = bytemuck::cast_slice(&waves);
        if bytes.len() as u64 > resources.waves.size() {
            let size = (bytes.len() as u64).next_power_of_two();
            resources.waves = buffer(frame.device(), size, wgpu::BufferUsages::VERTEX);
        }
        frame.queue().write_buffer(&resources.waves, 0, bytes);
        let more = self.upload_sound(resources, frame.queue());

        let per_pixel = axes[0].per_point / f64::from(scale);
        // The coarsest level that still has a whole block under each pixel.
        let level = (per_pixel.log2() / 2.0)
            .floor()
            .clamp(0.0, f64::from(LEVELS - 1)) as u32;
        let globals = Globals {
            per_pixel: per_pixel as f32,
            strip: name_height(self.text_scale.get()) * scale,
            level: sound::start_of(level) as u32,
            block: 1 << (2 * level),
            blocks: (SAMPLES >> (2 * level)) as u32,
            rest: [0; 3],
        };
        frame
            .queue()
            .write_buffer(&resources.globals, 0, bytemuck::bytes_of(&globals));

        let mut pass = resources.view.begin(frame, &axes, &self.palette.get());
        resources.shapes.draw(&mut pass);
        pass.set_pipeline(&resources.waveforms);
        pass.set_bind_group(1, &resources.bind_group, &[]);
        pass.set_vertex_buffer(0, resources.waves.slice(..));
        pass.draw(0..4, 0..waves.len() as u32);
        if current.is_some() {
            resources.keyboard.draw(&mut pass);
        }
        if more { Next::NextFrame } else { Next::Idle }
    }
}
