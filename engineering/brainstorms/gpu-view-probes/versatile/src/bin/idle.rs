// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! In a real window: does a GPU answer arrive while the application is at rest?
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
};
use std::time::{Duration, Instant};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
use teksilo::prelude::*;
struct R {
    heavy: Option<wgpu::RenderPipeline>,
    mode: String,
    sent: Option<Instant>,
    got: Arc<Mutex<Option<Duration>>>,
    renders: Arc<AtomicU32>,
}
impl GpuRenderer for R {
    type Resources = wgpu::Buffer;
    fn setup(&mut self, g: &GpuSetup<'_>) -> wgpu::Buffer {
        let m = g.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl("@vertex fn v(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0); }
      @fragment fn f(@builtin(position) p: vec4f) -> @location(0) vec4f { var x = p.x; for (var i = 0; i < 3000; i++) { x = fract(x * 1.0001 + p.y); } return vec4f(x, 0.0, 0.0, 1.0); }".into()) });
        self.heavy = Some(
            g.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: None,
                    layout: None,
                    vertex: wgpu::VertexState {
                        module: &m,
                        entry_point: None,
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &m,
                        entry_point: None,
                        compilation_options: Default::default(),
                        targets: &[Some(g.target.color.into())],
                    }),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                }),
        );
        g.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
    fn render(&mut self, b: &mut wgpu::Buffer, f: &mut GpuFrame<'_>) -> Next {
        let n = self.renders.fetch_add(1, Ordering::SeqCst);
        {
            let mut p = f.begin(wgpu::Color::GREEN);
            if n >= 3 && self.sent.is_none() {
                if let Some(h) = &self.heavy {
                    p.set_pipeline(h);
                    p.draw(0..3, 0..1);
                }
            }
        }
        if n < 3 {
            return Next::NextFrame;
        }
        if self.sent.is_none() {
            let t = Instant::now();
            self.sent = Some(t);
            let got = self.got.clone();
            f.encoder().clear_buffer(b, 0, None);
            f.encoder()
                .map_buffer_on_submit(b, wgpu::MapMode::Read, .., move |r| {
                    eprintln!("mode= callback ok={}", r.is_ok());
                    *got.lock().unwrap() = Some(t.elapsed());
                });
        }
        if self.got.lock().unwrap().is_some() {
            return Next::Idle;
        }
        match self.mode.as_str() {
            "idle" => Next::Idle,
            "frames" => Next::NextFrame,
            _ => Next::At(Instant::now() + Duration::from_millis(2)),
        }
    }
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let got = Arc::new(Mutex::new(None));
    let renders = Arc::new(AtomicU32::new(0));
    {
        let (got, renders, mode) = (got.clone(), renders.clone(), mode.clone());
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(5));
            println!(
                "mode={mode}: answer after {:?}, renders={}",
                got.lock().unwrap(),
                renders.load(Ordering::SeqCst)
            );
            std::process::exit(0)
        });
    }
    let r = std::cell::RefCell::new(Some(R {
        heavy: None,
        mode,
        sent: None,
        got,
        renders,
    }));
    TeksiloAppBuilder::new()
        .theme(intui::light())
        .initial_window(
            WindowConfig::new()
                .title("idle")
                .size(400, 300)
                .root(move |tree, _| {
                    tree.add(GpuView::new(r.borrow_mut().take().unwrap()).label("x"))
                }),
        )
        .run();
}
