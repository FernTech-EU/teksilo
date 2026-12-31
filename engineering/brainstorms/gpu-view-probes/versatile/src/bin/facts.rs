// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Tiled export, Teksilo's text in a 3D pass, a producer thread, a scrolled-out view, hidden timers, memory at rest.
use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use teksilo_canvas::{
    Canvas, Rect, SizeProposal,
    wake::{CountingWaker, RedrawWaker},
};
use teksilo_core::{Signal, WidgetTree};
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
use teksilo_render::{
    Renderer,
    test_support::{read_texture_rgba, require_test_renderer},
};
use teksilo_widgets::ScrollArea;
use teksilo_widgets::primitives::{FixedSize, RectWidget, Switcher, VStack};

fn texture(
    d: &wgpu::Device,
    w: u32,
    h: u32,
    samples: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}
const SRGB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const Z: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
fn pipeline(
    d: &wgpu::Device,
    wgsl: &str,
    samples: u32,
    depth: bool,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    let m = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
            targets: &[Some(wgpu::ColorTargetState {
                format: SRGB,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: depth.then(|| wgpu::DepthStencilState {
            format: Z,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: samples,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

// ---- A: the viewport moved by a tile's origin gives the pixels of the whole picture.
const FAN: &str = "
struct V { @builtin(position) p: vec4f, @location(0) c: vec3f }
@vertex fn v(@builtin(vertex_index) i: u32) -> V { let k = i / 3u; let a = f32(k) * 0.37 + f32(i % 3u) * 2.1; let r = 0.2 + 0.011 * f32(k % 90u);
  return V(vec4f(cos(a) * r, sin(a) * r, fract(f32(k) * 0.618), 1.0), vec3f(fract(f32(k) * 0.13), fract(f32(k) * 0.29), fract(f32(k) * 0.71))); }
@fragment fn f(i: V) -> @location(0) vec4f { return vec4f(i.c, 1.0); }";
fn tiles(d: &wgpu::Device, q: &wgpu::Queue) {
    let pipe = pipeline(d, FAN, 4, true, None);
    let (w, h) = (1000u32, 700u32);
    let draw = |x: u32, y: u32, tw: u32, th: u32| {
        use wgpu::TextureUsages as U;
        let color = texture(d, tw, th, 1, SRGB, U::RENDER_ATTACHMENT | U::COPY_SRC);
        let (ms, z) = (
            texture(d, tw, th, 4, SRGB, U::RENDER_ATTACHMENT),
            texture(d, tw, th, 4, Z, U::RENDER_ATTACHMENT),
        );
        let (c, m, z) = (
            color.create_view(&Default::default()),
            ms.create_view(&Default::default()),
            z.create_view(&Default::default()),
        );
        let mut e = d.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &m,
                    resolve_target: Some(&c),
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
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
            p.draw(0..900, 0..1);
        }
        q.submit([e.finish()]);
        read_texture_rgba(d, q, &color, tw, th)
    };
    let whole = draw(0, 0, w, h);
    let mut joined = vec![0u8; whole.len()];
    let (tw, th) = (256u32, 192u32);
    for y in (0..h).step_by(th as usize) {
        for x in (0..w).step_by(tw as usize) {
            let (cw, ch) = (tw.min(w - x), th.min(h - y));
            let t = draw(x, y, cw, ch);
            for r in 0..ch {
                let (a, b) = (((y + r) * w + x) as usize * 4, (r * cw) as usize * 4);
                joined[a..a + cw as usize * 4].copy_from_slice(&t[b..b + cw as usize * 4]);
            }
        }
    }
    let off = whole
        .chunks(4)
        .zip(joined.chunks(4))
        .filter(|(a, b)| a != b)
        .count();
    println!(
        "A tiles: {off} pixels of {} differ from the picture drawn whole ({} lit); max texture here {}",
        w * h,
        whole.chunks(4).filter(|p| p[0] > 0).count(),
        d.limits().max_texture_dimension_2d
    );
}

// ---- B: Teksilo's own text and shapes, drawn by a second Renderer on the same device, as a texture in a depth-tested pass.
const LABEL: &str = "
@group(0) @binding(0) var t: texture_2d<f32>; @group(0) @binding(1) var s: sampler;
struct V { @builtin(position) p: vec4f, @location(0) u: vec2f }
@vertex fn v(@builtin(vertex_index) i: u32) -> V { let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return V(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.5, 1.0), q); }
@fragment fn f(i: V) -> @location(0) vec4f { return textureSample(t, s, i.u); }";
const WALL: &str = "
@vertex fn v(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return vec4f(q * 2.0 - 1.0, 0.8, 1.0); }
@fragment fn f(@builtin(position) p: vec4f) -> @location(0) vec4f { if (p.x > 200.0) { discard; } return vec4f(0.0, 0.0, 1.0, 1.0); }";
struct Labelled;
struct LabelRes {
    wall: wgpu::RenderPipeline,
    label: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
}
impl GpuRenderer for Labelled {
    type Resources = LabelRes;
    fn setup(&mut self, g: &GpuSetup<'_>) -> LabelRes {
        let d = g.device;
        use wgpu::TextureUsages as U;
        let t0 = Instant::now();
        let mut own = Renderer::new(d.clone(), g.queue.clone(), SRGB);
        let t1 = t0.elapsed();
        let t0 = Instant::now();
        let typesetter = teksilo_text::SharedTypesetter::new_with_default_font();
        let t2 = t0.elapsed();
        let t0 = Instant::now();
        let mut c = Canvas::with_text_backend(typesetter.as_text_backend());
        let style = teksilo_tokens::TextStyle {
            size: 40.0,
            ..Default::default()
        };
        c.draw_text(
            "Poutre 12",
            Rect::new(110.0, 60.0, 280.0, 60.0),
            &style,
            teksilo_tokens::Color::new(1.0, 1.0, 1.0, 1.0),
        );
        let frame = c.into_render_frame();
        let a = typesetter.bridge().borrow_mut().atlas_info(0);
        own.upload_atlas(a.width, a.height, &a.pixels);
        let tex = texture(
            d,
            400,
            200,
            1,
            SRGB,
            U::RENDER_ATTACHMENT | U::TEXTURE_BINDING,
        );
        own.render(
            &frame,
            &tex.create_view(&Default::default()),
            1.0,
            400,
            200,
            [0.0; 4],
        );
        println!(
            "B text: second Renderer {t1:.1?}, second typesetter {t2:.1?}, one label shaped, uploaded and drawn {:.1?}, glyph atlas {}x{}",
            t0.elapsed(),
            a.width,
            a.height
        );
        let label = pipeline(
            d,
            LABEL,
            1,
            true,
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        );
        let bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &label.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(
                        &tex.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(
                        &d.create_sampler(&Default::default()),
                    ),
                },
            ],
        });
        LabelRes {
            wall: pipeline(d, WALL, 1, true, None),
            label,
            bind,
        }
    }
    fn render(&mut self, r: &mut LabelRes, f: &mut GpuFrame<'_>) -> Next {
        let mut p = f.begin(wgpu::Color::BLACK);
        p.set_pipeline(&r.wall);
        p.draw(0..3, 0..1);
        p.set_pipeline(&r.label);
        p.set_bind_group(0, &r.bind, &[]);
        p.draw(0..3, 0..1);
        Next::Idle
    }
}

// ---- C: a thread draws on a clone of the device; the view shows its newest texture.
#[derive(Default)]
struct Slot {
    device: Mutex<Option<(wgpu::Device, wgpu::Queue)>>,
    newest: Mutex<Option<wgpu::Texture>>,
    stop: AtomicBool,
}
struct Shown(Arc<Slot>);
struct ShownRes {
    pipe: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
}
impl GpuRenderer for Shown {
    type Resources = ShownRes;
    fn setup(&mut self, g: &GpuSetup<'_>) -> ShownRes {
        *self.0.device.lock().unwrap() = Some((g.device.clone(), g.queue.clone()));
        ShownRes {
            pipe: pipeline(g.device, LABEL, 1, false, None),
            sampler: g.device.create_sampler(&Default::default()),
        }
    }
    fn render(&mut self, r: &mut ShownRes, f: &mut GpuFrame<'_>) -> Next {
        let newest = self.0.newest.lock().unwrap().clone();
        let bind = newest.map(|t| {
            f.device().create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &r.pipe.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(
                            &t.create_view(&Default::default()),
                        ),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&r.sampler),
                    },
                ],
            })
        });
        let mut p = f.begin(wgpu::Color::BLACK);
        if let Some(b) = &bind {
            p.set_pipeline(&r.pipe);
            p.set_bind_group(0, b, &[]);
            p.draw(0..3, 0..1);
        }
        Next::Idle
    }
}

struct Plain(Rc<RefCell<Vec<Next>>>);
impl GpuRenderer for Plain {
    type Resources = ();
    fn setup(&mut self, _: &GpuSetup<'_>) {}
    fn render(&mut self, _: &mut (), f: &mut GpuFrame<'_>) -> Next {
        drop(f.begin(wgpu::Color::GREEN));
        self.0.borrow_mut().pop().unwrap_or(Next::Idle)
    }
}

fn vram(d: &wgpu::Device) -> u64 {
    let r = d.generate_allocator_report().expect("a report");
    r.allocations
        .iter()
        .filter(|a| a.name.starts_with("gpu_view"))
        .map(|a| a.size)
        .sum()
}

fn main() {
    let (mut renderer, device, queue) =
        pollster::block_on(require_test_renderer("facts")).expect("an adapter");
    let mut frame = |tree: &mut WidgetTree, w: u32, h: u32| -> Vec<u8> {
        tree.layout(SizeProposal::exact(w as f32, h as f32));
        let fr = tree.render();
        let t = texture(
            &device,
            w,
            h,
            1,
            SRGB,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        renderer.render(
            &fr,
            &t.create_view(&Default::default()),
            1.0,
            w,
            h,
            [0.0; 4],
        );
        read_texture_rgba(&device, &queue, &t, w, h)
    };
    tiles(&device, &queue);

    let mut tree = WidgetTree::new();
    let v = GpuView::new(Labelled).label("l").depth(Z);
    let st = v.handle();
    tree.add(v);
    let px = frame(&mut tree, 400, 200);
    let white = |lo: usize, hi: usize| {
        px.chunks(4)
            .enumerate()
            .filter(|(i, p)| (lo..hi).contains(&(i % 400)) && p[0] > 128)
            .count()
    };
    println!(
        "  status {:?}; text pixels behind the wall (x<200): {}, beside it: {}",
        st.status().get(),
        white(0, 200),
        white(200, 400)
    );

    let slot = Arc::new(Slot::default());
    let v = GpuView::new(Shown(slot.clone())).label("t");
    let h = v.handle();
    let ask = h.redraw();
    let mut tree = WidgetTree::new();
    tree.add(v);
    frame(&mut tree, 200, 100);
    let s = slot.clone();
    let producer = std::thread::spawn(move || {
        let mut n = 0u32;
        while !s.stop.load(Ordering::Relaxed) {
            let Some((d, q)) = s.device.lock().unwrap().clone() else {
                continue;
            };
            let t = texture(
                &d,
                200,
                100,
                1,
                SRGB,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let g = (n % 200) as f64 / 255.0;
            let view = t.create_view(&Default::default());
            let mut e = d.create_command_encoder(&Default::default());
            drop(e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 1.0,
                            g,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            }));
            q.submit([e.finish()]);
            *s.newest.lock().unwrap() = Some(t);
            ask.request();
            n += 1;
            std::thread::sleep(Duration::from_millis(2));
        }
        n
    });
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..100 {
        let p = frame(&mut tree, 200, 100);
        seen.insert(p[4 * 5000 + 1]);
        assert!(p.chunks(4).all(|c| c == &p[..4]));
        std::thread::sleep(Duration::from_millis(3));
    }
    slot.stop.store(true, Ordering::Relaxed);
    println!(
        "C thread: {} pictures published, {} different ones shown over 100 frames, none torn, status {:?}",
        producer.join().unwrap(),
        seen.len(),
        h.status().get()
    );

    let waker = Arc::new(CountingWaker::new());
    let mut tree = WidgetTree::new();
    tree.set_redraw_waker(Some(waker.clone() as Arc<dyn RedrawWaker>));
    let v = GpuView::new(Plain(Default::default())).label("s");
    let h = v.handle();
    let ask = h.redraw();
    let area = ScrollArea::new().child(
        VStack::new()
            .child(FixedSize::new().width(100.0).height(100.0).child(v))
            .child(
                FixedSize::new()
                    .width(100.0)
                    .height(3000.0)
                    .child(RectWidget::new()),
            ),
    );
    let y = area.scroll_y_signal().clone();
    tree.add(area);
    for _ in 0..5 {
        frame(&mut tree, 200, 200);
    }
    y.set(1500.0);
    for _ in 0..5 {
        frame(&mut tree, 200, 200);
    }
    let (w0, r0) = (waker.count(), h.renders());
    for _ in 0..60 {
        ask.request();
        frame(&mut tree, 200, 200);
    }
    println!(
        "D scrolled out of a ScrollArea: 60 requests = {} wakes of the window, {} renders",
        waker.count() - w0,
        h.renders() - r0
    );

    let waker = Arc::new(CountingWaker::new());
    let mut tree = WidgetTree::new();
    tree.set_redraw_waker(Some(waker.clone() as Arc<dyn RedrawWaker>));
    let script = Rc::new(RefCell::new(vec![]));
    let page = Signal::new(0usize);
    let v = GpuView::new(Plain(script.clone())).label("h");
    let h = v.handle();
    let ask = h.redraw();
    tree.add(
        Switcher::new(page.clone())
            .child(v)
            .child(RectWidget::new()),
    );
    for _ in 0..5 {
        frame(&mut tree, 100, 100);
    }
    script
        .borrow_mut()
        .push(Next::At(Instant::now() + Duration::from_millis(40)));
    ask.request();
    frame(&mut tree, 100, 100);
    page.set(1);
    for _ in 0..3 {
        frame(&mut tree, 100, 100);
    }
    let armed = tree.wake_at_handle().get().is_some();
    let (w0, r0) = (waker.count(), h.renders());
    std::thread::sleep(Duration::from_millis(60));
    for _ in 0..3 {
        frame(&mut tree, 100, 100);
    }
    println!(
        "F hidden with Next::At pending: timer still armed {armed}; after it, {} wakes, {} renders, armed again {}",
        waker.count() - w0,
        h.renders() - r0,
        tree.wake_at_handle().get().is_some()
    );

    let before = vram(&device);
    let mut trees = vec![];
    for n in 1..=4 {
        let v = GpuView::new(Plain(Default::default()))
            .label("m")
            .depth(Z)
            .samples(4);
        let mut t = WidgetTree::new();
        t.add(v);
        frame(&mut t, 1920, 1080);
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        trees.push(t);
        println!(
            "E memory: {n} idle 1920x1080 views, 4 samples and depth: +{} MiB of video memory",
            (vram(&device) - before) / 1024 / 1024
        );
    }
}
