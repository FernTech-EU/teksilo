// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A large picture drawn in tiles, every tile in one turn of the event loop and read back in the next ones: how long
//! the turn lasts, how long the GPU is busy, and the memory it takes.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};
use std::time::{Duration, Instant};
use teksilo_gpu::wgpu;
use teksilo_render::test_support::require_test_renderer;
const SRGB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const Z: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const TILE: u32 = 2048;
// 100 000 triangles about 1 % of the picture wide, all over it, at their own depths.
const SHADER: &str = "
struct V { @builtin(position) p: vec4f, @location(0) c: vec3f }
@vertex fn v(@builtin(vertex_index) i: u32) -> V { let k = f32(i / 3u); let a = f32(i % 3u) * 2.1;
  let o = vec2f(fract(k * 0.7548777), fract(k * 0.5698403)) * 2.0 - 1.0;
  return V(vec4f(o + vec2f(cos(a), sin(a)) * 0.01, fract(k * 0.618), 1.0), vec3f(fract(k * 0.13), fract(k * 0.29), 0.5)); }
@fragment fn f(i: V) -> @location(0) vec4f { return vec4f(i.c, 1.0); }";

fn main() {
    let (_renderer, d, q) =
        pollster::block_on(require_test_renderer("export")).expect("an adapter");
    let m = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &m,
            entry_point: Some("v"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &m,
            entry_point: Some("f"),
            compilation_options: Default::default(),
            targets: &[Some(SRGB.into())],
        }),
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: Z,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: 4,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    });
    let target = |samples, format, usage| {
        d.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: TILE,
                height: TILE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
    };
    let transient = wgpu::TextureUsages::TRANSIENT_ATTACHMENT;
    for (name, w, h) in [
        ("A3", 3508u32, 4961u32),
        ("A1", 7016, 9933),
        ("A0", 9933, 14043),
    ] {
        let start = Instant::now();
        // One set of targets, drawn to again for each tile.
        let (color, ms, z) = (
            target(1, SRGB, wgpu::TextureUsages::COPY_SRC),
            target(4, SRGB, transient),
            target(4, Z, transient),
        );
        let mapped = Arc::new(AtomicUsize::new(0));
        let mut pending = vec![];
        for y in (0..h).step_by(TILE as usize) {
            for x in (0..w).step_by(TILE as usize) {
                let (tw, th) = (TILE.min(w - x), TILE.min(h - y));
                let row = (tw * 4).next_multiple_of(256);
                let buffer = d.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: (row * th) as u64,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                let mut e = d.create_command_encoder(&Default::default());
                {
                    let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &ms,
                            resolve_target: Some(&color),
                            depth_slice: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                                store: wgpu::StoreOp::Discard,
                            },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &z,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(0.0),
                                store: wgpu::StoreOp::Discard,
                            }),
                            stencil_ops: None,
                        }),
                        ..Default::default()
                    });
                    p.set_viewport(-(x as f32), -(y as f32), w as f32, h as f32, 0.0, 1.0);
                    p.set_pipeline(&pipe);
                    p.draw(0..300_000, 0..1);
                }
                e.copy_texture_to_buffer(
                    color.texture().as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &buffer,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(row),
                            rows_per_image: None,
                        },
                    },
                    wgpu::Extent3d {
                        width: tw,
                        height: th,
                        depth_or_array_layers: 1,
                    },
                );
                q.submit([e.finish()]);
                let n = mapped.clone();
                buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                    r.expect("mapped");
                    n.fetch_add(1, SeqCst);
                });
                pending.push((x, y, tw, th, row, buffer));
            }
        }
        let turn = start.elapsed();
        let tiles = pending.len();
        // The event loop's reclaim poll, and at most one tile copied out per turn.
        let mut image = vec![0u8; w as usize * h as usize * 4];
        let (mut worst, mut gpu, mut done) = (Duration::ZERO, None, 0);
        let mut pending = pending.into_iter();
        while done < tiles {
            let t = Instant::now();
            d.poll(wgpu::PollType::Poll).expect("polled");
            if mapped.load(SeqCst) == tiles && gpu.is_none() {
                gpu = Some(start.elapsed());
            }
            if mapped.load(SeqCst) > done {
                let (x, y, tw, th, row, buffer) = pending.next().unwrap();
                let bytes = buffer.slice(..).get_mapped_range().expect("mapped");
                for r in 0..th {
                    let to = ((y + r) as usize * w as usize + x as usize) * 4;
                    let from = (r * row) as usize;
                    image[to..to + tw as usize * 4]
                        .copy_from_slice(&bytes[from..from + tw as usize * 4]);
                }
                done += 1;
            }
            worst = worst.max(t.elapsed());
            std::thread::sleep(Duration::from_millis(1));
        }
        let drawn = image.chunks_exact(4).filter(|p| p[2] != 255).count();
        println!(
            "{name} {w}x{h}: {tiles} tiles; the turn that draws them {:.1} ms; GPU done after {:.0} ms; whole {:.0} ms, \
             longest later turn {:.1} ms; staging {} MiB; {:.0} % of the pixels drawn",
            turn.as_secs_f64() * 1e3,
            gpu.unwrap_or_default().as_secs_f64() * 1e3,
            start.elapsed().as_secs_f64() * 1e3,
            worst.as_secs_f64() * 1e3,
            w as u64 * h as u64 * 4 >> 20,
            100.0 * drawn as f64 / (w as f64 * h as f64),
        );
    }
}
