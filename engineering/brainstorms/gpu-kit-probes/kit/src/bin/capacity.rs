// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! How many wide lines and triangles this machine draws, offscreen, at
//! 1920x1080 with a depth buffer and 4 samples, through the probe's units.
//!
//! Each row: the time to list and upload the geometry once, then the median
//! time of a picture in which only the camera moved (submit, then wait until
//! the GPU has finished it). No window is opened.

use std::time::Instant;

use gpu_kit_probe::{Lines, Mesh, MeshVertex, Orbit, Stroke, Target, ViewBinding};
use teksilo_gpu::wgpu;

const SIZE: (u32, u32) = (1920, 1080);

/// A small generator, so that the probe has no dependency for it.
struct Random(u64);
impl Random {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn point(&mut self, reach: f32) -> [f32; 3] {
        [
            (self.next() - 0.5) * reach,
            (self.next() - 0.5) * reach,
            (self.next() - 0.5) * reach * 0.3,
        ]
    }
}

struct Targets {
    resolved: wgpu::TextureView,
    samples: wgpu::TextureView,
    depth: wgpu::TextureView,
}

fn texture(device: &wgpu::Device, format: wgpu::TextureFormat, samples: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: SIZE.0,
                height: SIZE.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}

/// One picture, as `GpuFrame::begin` opens its pass; the time until the GPU
/// is done with it.
fn picture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    targets: &Targets,
    draw: &mut dyn FnMut(&mut wgpu::RenderPass<'_>),
) -> f64 {
    let start = Instant::now();
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.samples,
                resolve_target: Some(&targets.resolved),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        draw(&mut pass);
    }
    queue.submit([encoder.finish()]);
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    start.elapsed().as_secs_f64() * 1e3
}

fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let Some((_renderer, device, queue)) = pollster::block_on(
        teksilo_render::test_support::create_offscreen_renderer("kit capacity"),
    ) else {
        println!("no adapter");
        return;
    };
    let info = device.adapter_info();
    println!(
        "adapter: {} ({:?}, {:?})",
        info.name, info.device_type, info.backend
    );
    println!(
        "max_buffer_size: {} MiB",
        device.limits().max_buffer_size >> 20
    );
    println!(
        "bytes per line segment: {}",
        Lines::<u32>::BYTES_PER_SEGMENT
    );
    println!("bytes per mesh vertex: {}", size_of::<MeshVertex>());

    let target = Target {
        color: wgpu::TextureFormat::Rgba8UnormSrgb,
        depth: Some(wgpu::TextureFormat::Depth32Float),
        samples: 4,
    };
    let targets = Targets {
        resolved: texture(&device, target.color, 1),
        samples: texture(&device, target.color, 4),
        depth: texture(&device, wgpu::TextureFormat::Depth32Float, 4),
    };
    let binding = ViewBinding::new(&device, target);
    let camera = |i: u32| {
        Orbit {
            target: [0.0; 3],
            yaw: -0.9 + i as f32 * 0.05,
            pitch: 0.6,
            distance: 1400.0,
        }
        .view(SIZE, 1.0)
    };
    let stroke = Stroke {
        color: [0.9, 0.9, 0.9, 1.0],
        width: 1.5,
        on_top: false,
    };

    println!("\nlines, 1.5 points wide            list+upload ms   picture ms (camera only)");
    for (name, count, length) in [
        ("short (1/100 of the scene)", 10_000_usize, 10.0_f32),
        ("short", 100_000, 10.0),
        ("short", 1_000_000, 10.0),
        ("short", 4_000_000, 10.0),
        ("long (across the scene)", 10_000, 1000.0),
        ("long", 100_000, 1000.0),
        // A million long lines is left out: several seconds of fill in one
        // submission is how a driver decides a GPU hangs.
    ] {
        let mut lines = Lines::<u32>::new(&device, &binding);
        let start = Instant::now();
        lines.sync(&device, 1, |list| {
            let mut random = Random(0x9E37_79B9_7F4A_7C15);
            for _ in 0..count {
                let from = random.point(1000.0);
                let step = random.point(length * 2.0);
                list.segment(
                    from,
                    [from[0] + step[0], from[1] + step[1], from[2] + step[2]],
                    stroke,
                );
            }
        });
        let first = picture(&device, &queue, &targets, &mut |pass| {
            binding.set(&queue, pass, &camera(0));
            lines.draw(pass);
        });
        let upload = start.elapsed().as_secs_f64() * 1e3;
        let times = (1..=15)
            .map(|i| {
                picture(&device, &queue, &targets, &mut |pass| {
                    binding.set(&queue, pass, &camera(i));
                    lines.draw(pass);
                })
            })
            .collect();
        let _ = first;
        println!(
            "{name:<28} {count:>9}   {upload:>10.1}   {:>10.2}",
            median(times)
        );
    }

    println!("\ntriangles (a lit terrain)          list+upload ms   picture ms (camera only)");
    for side in [100_usize, 224, 708, 1000, 1224] {
        let mut mesh = Mesh::<u32>::new(&device, &binding);
        let start = Instant::now();
        mesh.sync(&device, 1, || terrain(side));
        picture(&device, &queue, &targets, &mut |pass| {
            binding.set(&queue, pass, &camera(0));
            mesh.draw(pass);
        });
        let upload = start.elapsed().as_secs_f64() * 1e3;
        let times = (1..=15)
            .map(|i| {
                picture(&device, &queue, &targets, &mut |pass| {
                    binding.set(&queue, pass, &camera(i));
                    mesh.draw(pass);
                })
            })
            .collect();
        println!(
            "{:<28} {:>9}   {upload:>10.1}   {:>10.2}",
            "",
            side * side * 2,
            median(times)
        );
    }
}

/// `side` x `side` squares of two triangles each, 1000 units across.
fn terrain(side: usize) -> Vec<MeshVertex> {
    let height = |x: f32, y: f32| 40.0 * ((x * 0.013).sin() + (y * 0.017).cos());
    let step = 1000.0 / side as f32;
    let at = |i: usize, j: usize| {
        let (x, y) = (i as f32 * step - 500.0, j as f32 * step - 500.0);
        let z = height(x, y);
        let (dx, dy) = (height(x + 1.0, y) - z, height(x, y + 1.0) - z);
        let n = [-dx, -dy, 1.0];
        let l = (n[0] * n[0] + n[1] * n[1] + 1.0).sqrt();
        MeshVertex {
            position: [x, y, z],
            normal: n.map(|v| v / l),
            color: [60, 110, 200, 255],
        }
    };
    let mut out = Vec::with_capacity(side * side * 6);
    for i in 0..side {
        for j in 0..side {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            out.extend([a, b, c, a, c, d]);
        }
    }
    out
}
