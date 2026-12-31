// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, atomic::*, mpsc};
use std::time::{Duration, Instant};
use wgpu::*;

const F: TextureFormat = TextureFormat::Rgba8UnormSrgb;

struct G { ad: Adapter, d: Device, q: Queue }

fn adapter(which: &str) -> Option<Adapter> {
    let i = Instance::new(InstanceDescriptor::new_without_display_handle());
    let b = if which == "gl" { Backends::GL } else { Backends::VULKAN };
    pollster::block_on(i.enumerate_adapters(b)).into_iter().find(|a| {
        let cpu = a.get_info().device_type == DeviceType::Cpu;
        which == "gl" || (cpu == (which == "lvp"))
    })
}
fn open_on(ad: &Adapter, full: bool) -> (Device, Queue) {
    let l = if full { ad.limits() } else { Limits::downlevel_defaults().using_resolution(ad.limits()) };
    pollster::block_on(ad.request_device(&DeviceDescriptor { required_limits: l, ..Default::default() })).expect("device")
}
fn open(which: &str) -> G {
    let ad = adapter(which).expect("adapter");
    let (d, q) = open_on(&ad, false);
    G { ad, d, q }
}
fn one(e: &Error) -> String {
    let k = match e { Error::OutOfMemory{..} => "OOM", Error::Validation{..} => "VALIDATION", Error::Internal{..} => "INTERNAL" };
    let s: String = e.to_string().split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{k}: {}", s.chars().take(230).collect::<String>())
}
fn guard<R>(d: &Device, f: impl FnOnce() -> R) -> (R, Option<String>) {
    let a = d.push_error_scope(ErrorFilter::OutOfMemory);
    let b = d.push_error_scope(ErrorFilter::Internal);
    let c = d.push_error_scope(ErrorFilter::Validation);
    let r = f();
    let mut o = None;
    for s in [c, b, a] { if let Some(e) = pollster::block_on(s.pop()) { o.get_or_insert(one(&e)); } }
    (r, o)
}
fn tex(d: &Device, w: u32, h: u32) -> Texture {
    d.create_texture(&TextureDescriptor { label: Some("t"), size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: F,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::TEXTURE_BINDING, view_formats: &[] })
}
fn enc(d: &Device) -> CommandEncoder { d.create_command_encoder(&Default::default()) }
fn pass<'a>(e: &'a mut CommandEncoder, v: &TextureView, load: LoadOp<Color>) -> RenderPass<'a> {
    e.begin_render_pass(&RenderPassDescriptor { label: None, color_attachments: &[Some(RenderPassColorAttachment {
        view: v, resolve_target: None, depth_slice: None, ops: Operations { load, store: StoreOp::Store } })],
        depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None })
}
fn clear(e: &mut CommandEncoder, t: &Texture, g: f64) {
    let v = t.create_view(&Default::default());
    drop(pass(e, &v, LoadOp::Clear(Color { r: 0.0, g, b: 0.0, a: 1.0 })));
}
fn read(d: &Device, q: &Queue, t: &Texture) -> [u8; 4] {
    let b = d.create_buffer(&BufferDescriptor { label: None, size: 256, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut e = enc(d);
    e.copy_texture_to_buffer(TexelCopyTextureInfo { texture: t, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
        TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None } },
        Extent3d { width: 1, height: 1, depth_or_array_layers: 1 });
    q.submit([e.finish()]);
    b.slice(..).map_async(MapMode::Read, |_| {});
    let _ = d.poll(PollType::wait_indefinitely());
    let r = b.slice(..4).get_mapped_range();
    match r { Ok(m) => [m[0], m[1], m[2], m[3]], Err(e) => { println!("   map failed {e:?}"); [9; 4] } }
}
fn bad_shader(d: &Device) -> ShaderModule {
    d.create_shader_module(ShaderModuleDescriptor { label: Some("bad"), source: ShaderSource::Wgsl("fn vs( { nope".into()) })
}
fn good_shader(d: &Device, extra: &str) -> ShaderModule {
    d.create_shader_module(ShaderModuleDescriptor { label: Some("good"), source: ShaderSource::Wgsl(format!("
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{{ let p=array(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3)); return vec4f(p[i],0,1); }}
@fragment fn fs(@builtin(position) p: vec4f)->@location(0) vec4f{{ var x = p.x; {extra} return vec4f(0,1,x*0.0,1); }}").into()) })
}
fn pipe(d: &Device, m: &ShaderModule, f: TextureFormat) -> RenderPipeline {
    d.create_render_pipeline(&RenderPipelineDescriptor { label: Some("p"), layout: None,
        vertex: VertexState { module: m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(), depth_stencil: None, multisample: Default::default(),
        fragment: Some(FragmentState { module: m, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(f.into())] }),
        multiview_mask: None, cache: None })
}
fn bad_cmd(d: &Device, e: &mut CommandEncoder) {
    let b = d.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::COPY_DST | BufferUsages::COPY_SRC, mapped_at_creation: false });
    let c = d.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::COPY_DST, mapped_at_creation: false });
    e.copy_buffer_to_buffer(&b, 0, &c, 8, 16);
}
fn heavy(d: &Device) -> (ComputePipeline, BindGroup) {
    let m = d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl("
@group(0) @binding(0) var<storage,read_write> o: array<u32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) g: vec3u){ var x=g.x+1u; for(var i=0u;i<20000u;i++){ x = x*1664525u + 1013904223u + i; } o[g.x % 64u]=x; }".into()) });
    let p = d.create_compute_pipeline(&ComputePipelineDescriptor { label: None, layout: None, module: &m, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    let b = d.create_buffer(&BufferDescriptor { label: None, size: 256, usage: BufferUsages::STORAGE, mapped_at_creation: false });
    let g = d.create_bind_group(&BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[BindGroupEntry { binding: 0, resource: b.as_entire_binding() }] });
    (p, g)
}
fn heavy_cb(d: &Device, h: &(ComputePipeline, BindGroup), n: u32) -> CommandBuffer {
    let mut e = enc(d);
    { let mut p = e.begin_compute_pass(&Default::default()); p.set_pipeline(&h.0); p.set_bind_group(0, &h.1, &[]); p.dispatch_workgroups(n, 1, 1); }
    e.finish()
}
fn stats(name: &str, v: &mut Vec<Duration>) {
    v.sort();
    let n = v.len(); if n == 0 { return; }
    println!("   {name}: n={n} median={:?} p99={:?} max={:?}", v[n / 2], v[n * 99 / 100], v[n - 1]);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (t, w) = (a[1].as_str(), a.get(2).map(String::as_str).unwrap_or("gpu"));
    std::panic::set_hook(Box::new(|_| {}));
    println!("== {t} on {w}");
    let ptext = |r: Box<dyn std::any::Any + Send>| r.downcast_ref::<String>().cloned().or(r.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().split_whitespace().take(22).collect::<Vec<_>>().join(" ");
    match t {
        "default" => {
            let g = open(w);
            for (n, f) in [("shader", Box::new(|| { bad_shader(&g.d); }) as Box<dyn Fn()>),
                ("pipeline entry point", Box::new(|| { let m = d_shader_no_fs(&g.d); pipe(&g.d, &m, F); })),
                ("encoder finish", Box::new(|| { let mut e = enc(&g.d); bad_cmd(&g.d, &mut e); println!("   (recorded without panic)"); let _ = e.finish(); }))] {
                match catch_unwind(AssertUnwindSafe(|| f())) { Ok(()) => println!("{n}: no panic"), Err(p) => println!("{n}: PANIC: {}", ptext(p)) }
            }
            let t = tex(&g.d, 4, 4); let mut e = enc(&g.d); clear(&mut e, &t, 1.0); g.q.submit([e.finish()]);
            println!("device after 3 caught panics: readback {:?}", read(&g.d, &g.q, &t));
        }
        "scopes" => {
            let g = open(w);
            let (m, e1) = guard(&g.d, || bad_shader(&g.d)); println!("shader: {e1:?}");
            let (p, e2) = guard(&g.d, || pipe(&g.d, &m, F)); println!("pipeline from the invalid module: {e2:?}");
            let t = tex(&g.d, 4, 4); let v = t.create_view(&Default::default());
            let mut e = enc(&g.d);
            let (_, e3) = guard(&g.d, || { let mut ps = pass(&mut e, &v, LoadOp::Clear(Color::WHITE)); ps.set_pipeline(&p); ps.draw(0..3, 0..1); }); println!("record pass with invalid pipeline: {e3:?}");
            let (cb, e4) = guard(&g.d, || e.finish()); println!("finish: {e4:?}");
            let (_, e5) = guard(&g.d, || g.q.submit([cb])); println!("submit: {e5:?}");
            // panic in a closure with scopes open
            let r = catch_unwind(AssertUnwindSafe(|| guard(&g.d, || panic!("app panics")))); println!("closure panics inside scopes: caught={}", r.is_err());
            let (_, e6) = guard(&g.d, || ()); println!("scopes balanced afterwards: {e6:?}");
            // unbalanced inner scope kept by app
            let r = catch_unwind(AssertUnwindSafe(|| guard(&g.d, || std::mem::forget(g.d.push_error_scope(ErrorFilter::Validation)))));
            println!("app leaks a scope guard: {:?}", r.map(|x| x.1).map_err(ptext));
        }
        "poison" => {
            let g = open(w);
            let (ta, tb) = (tex(&g.d, 4, 4), tex(&g.d, 4, 4));
            let mut e = enc(&g.d); clear(&mut e, &ta, 1.0);
            let (_, r) = guard(&g.d, || bad_cmd(&g.d, &mut e)); println!("app records an invalid copy in the framework encoder, scope says: {r:?}");
            clear(&mut e, &tb, 1.0);
            let (cb, f) = guard(&g.d, || e.finish()); println!("finish: {f:?}");
            let (_, s) = guard(&g.d, || g.q.submit([cb])); println!("submit: {s:?}");
            println!("framework targets after: {:?} {:?} (green = drawn)", read(&g.d, &g.q, &ta), read(&g.d, &g.q, &tb));
        }
        "multi" => {
            let g = open(w);
            // dirty some memory first
            for _ in 0..8 { let t = tex(&g.d, 512, 512); let mut e = enc(&g.d); clear(&mut e, &t, 0.5); g.q.submit([e.finish()]); }
            let _ = g.d.poll(PollType::wait_indefinitely());
            let (ta, tc) = (tex(&g.d, 512, 512), tex(&g.d, 512, 512));
            let mut a = enc(&g.d); clear(&mut a, &ta, 1.0);
            let mut b = enc(&g.d); bad_cmd(&g.d, &mut b);
            let mut c = enc(&g.d); clear(&mut c, &tc, 1.0);
            let (bb, f) = guard(&g.d, || b.finish()); println!("bad finish: {f:?}");
            let (ix, s) = guard(&g.d, || g.q.submit([a.finish(), bb, c.finish()])); println!("submit [ok, bad, ok]: {s:?} index {ix:?}");
            println!("first {:?}, third {:?} (green = executed)", read(&g.d, &g.q, &ta), read(&g.d, &g.q, &tc));
            let mut a = enc(&g.d); clear(&mut a, &ta, 1.0);
            let mut b = enc(&g.d); bad_cmd(&g.d, &mut b); let (bb, _) = guard(&g.d, || b.finish());
            let (_, s) = guard(&g.d, || g.q.submit([bb])); println!("separate bad submit: {}", s.is_some());
            let (_, s) = guard(&g.d, || g.q.submit([a.finish()])); println!("then ok submit: {s:?}, target {:?}", read(&g.d, &g.q, &ta));
        }
        "threadscope" => {
            let g = open(w);
            g.d.on_uncaptured_error(Arc::new(|e: Error| println!("   uncaptured handler on {:?}: {}", std::thread::current().name(), one(&e).chars().take(90).collect::<String>())));
            let (_, e) = guard(&g.d, || std::thread::scope(|s| { std::thread::Builder::new().name("app-worker".into()).spawn_scoped(s, || { bad_shader(&g.d); }).unwrap(); }));
            println!("main thread scope saw: {e:?}");
        }
        "oom" => {
            let ad = adapter(w).unwrap(); let (d, q) = open_on(&ad, true); let l = d.limits();
            println!("limits: buffer {} tex2d {} layers {}", l.max_buffer_size, l.max_texture_dimension_2d, l.max_texture_array_layers);
            d.set_device_lost_callback(|r, m| println!("   LOST {r:?} {m}"));
            let (t, e) = guard(&d, || d.create_texture(&TextureDescriptor { label: Some("huge"), size: Extent3d { width: l.max_texture_dimension_2d, height: l.max_texture_dimension_2d, depth_or_array_layers: l.max_texture_array_layers.min(256) },
                mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Rgba32Float, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, view_formats: &[] }));
            println!("huge texture: {e:?}"); drop(t);
            let (_, e) = guard(&d, || d.create_buffer(&BufferDescriptor { label: Some("huge"), size: l.max_buffer_size + 4, usage: BufferUsages::COPY_DST, mapped_at_creation: false }));
            println!("buffer above limit: {e:?}");
            let t = tex(&d, 4, 4); let mut e = enc(&d); clear(&mut e, &t, 1.0); q.submit([e.finish()]); println!("device after: {:?}", read(&d, &q, &t));
        }
        "destroy" => {
            let g = open(w);
            g.d.set_device_lost_callback(|r, m| println!("   framework latch {r:?} {m}"));
            g.d.set_device_lost_callback(|r, m| println!("   app callback {r:?} {m}"));
            g.d.on_uncaptured_error(Arc::new(|e: Error| println!("   uncaptured {}", one(&e))));
            g.d.destroy();
            let _ = g.d.poll(PollType::Poll);
            let (t, e) = guard(&g.d, || tex(&g.d, 4, 4)); println!("create_texture after destroy: {e:?}");
            let (_, e) = guard(&g.d, || { let mut e = enc(&g.d); clear(&mut e, &t, 1.0); g.q.submit([e.finish()]) }); println!("render+submit after destroy: {e:?}");
        }
        "locked" => {
            let g = open(w); let t = tex(&g.d, 4, 4); let v = t.create_view(&Default::default());
            let mut e = enc(&g.d);
            let kept = pass(&mut e, &v, LoadOp::Clear(Color::WHITE)).forget_lifetime();
            let (_, r) = guard(&g.d, || clear(&mut e, &t, 1.0)); println!("second pass while a forgotten pass is open: {r:?}");
            let (_, r) = guard(&g.d, || drop(kept)); println!("late drop: {r:?}");
            let (_, r) = guard(&g.d, || e.finish()); println!("finish: {r:?}");
            // debug group leak inside a pass
            let mut e = enc(&g.d); { let mut p = pass(&mut e, &v, LoadOp::Load); p.push_debug_group("app"); }
            let (_, r) = guard(&g.d, || e.finish()); println!("unbalanced debug group in shared pass: {r:?}");
            // incompatible pipeline in shared pass
            let m = good_shader(&g.d, ""); let p2 = pipe(&g.d, &m, TextureFormat::Rgba16Float);
            let mut e = enc(&g.d); { let mut p = pass(&mut e, &v, LoadOp::Load); p.set_pipeline(&p2); p.draw(0..3, 0..1); }
            let (_, r) = guard(&g.d, || e.finish()); println!("app pipeline of another format in shared pass: {r:?}");
        }
        "contention" => {
            let g = open(w); let t = tex(&g.d, 256, 256); let ui = tex(&g.d, 256, 256);
            let run = |g: &G, label: &str| {
                let (mut sub, mut rec) = (vec![], vec![]); let end = Instant::now() + Duration::from_millis(1200);
                while Instant::now() < end {
                    let a = Instant::now(); let mut e = enc(&g.d); for _ in 0..4 { clear(&mut e, &ui, 1.0); } let cb = e.finish(); rec.push(a.elapsed());
                    let a = Instant::now(); g.q.submit([cb]); sub.push(a.elapsed());
                    std::thread::sleep(Duration::from_millis(4));
                }
                println!(" {label}"); stats("UI record+finish", &mut rec); stats("UI submit", &mut sub);
            };
            run(&g, "alone");
            let stop = AtomicBool::new(false);
            std::thread::scope(|s| {
                s.spawn(|| { let mut n = 0u32; while !stop.load(Ordering::Relaxed) { let mut e = enc(&g.d); let v = t.create_view(&Default::default());
                    for _ in 0..500 { drop(pass(&mut e, &v, LoadOp::Load)); } g.q.submit([e.finish()]); n += 1; let _ = g.d.poll(PollType::wait_indefinitely()); } println!("   worker submits {n}"); });
                run(&g, "with a worker recording 500 passes per submission, waiting each"); stop.store(true, Ordering::Relaxed);
            });
            let stop = AtomicBool::new(false);
            std::thread::scope(|s| {
                s.spawn(|| { let mut v = vec![]; let mut k = 0; while !stop.load(Ordering::Relaxed) { k += 1;
                    let body: String = (0..400).map(|i| format!("x = sin(x*{}.{k:03} + {i}.0) + cos(x+{i}.5)*exp(x*0.01);", i + 1)).collect();
                    let m = good_shader(&g.d, &body); let a = Instant::now(); let p = pipe(&g.d, &m, F); v.push(a.elapsed()); drop(p); } stats("worker create_render_pipeline (big shader)", &mut v); });
                run(&g, "with a worker compiling pipelines"); stop.store(true, Ordering::Relaxed);
            });
        }
        "waitlock" => {
            let g = open(w); let h = heavy(&g.d);
            let n: u32 = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(256);
            let a0 = Instant::now(); g.q.submit([heavy_cb(&g.d, &h, n)]); println!("heavy submit returned in {:?}", a0.elapsed());
            let _ = g.d.poll(PollType::wait_indefinitely()); println!("heavy job lasts {:?}", a0.elapsed());
            let ui = tex(&g.d, 64, 64); let victim = tex(&g.d, 64, 64); let victim2 = tex(&g.d, 64, 64);
            let ix = g.q.submit([heavy_cb(&g.d, &h, n)]);
            let t0 = Instant::now();
            std::thread::scope(|s| {
                s.spawn(|| { let _ = g.d.poll(PollType::Wait { submission_index: Some(ix.clone()), timeout: None }); println!("   worker poll(Wait) returned at {:?}", t0.elapsed()); });
                std::thread::sleep(Duration::from_millis(5));
                let x = Instant::now(); let mut e = enc(&g.d); clear(&mut e, &ui, 1.0); let sx = g.q.submit([e.finish()]); println!("   UI record+submit during the wait {:?}", x.elapsed());
                let done = Arc::new(AtomicBool::new(false)); let d2 = done.clone(); g.q.on_submitted_work_done(move || d2.store(true, Ordering::SeqCst));
                let x = Instant::now(); drop(victim); println!("   UI drop(texture) {:?}", x.elapsed());
                let x = Instant::now(); let _ = g.d.poll(PollType::Poll); println!("   UI poll(Poll) {:?} work done {}", x.elapsed(), done.load(Ordering::SeqCst));
                let x = Instant::now(); victim2.destroy(); println!("   UI texture.destroy() {:?} at {:?}", x.elapsed(), t0.elapsed());
                let x = Instant::now(); let r = g.d.poll(PollType::Wait { submission_index: Some(sx.clone()), timeout: Some(Duration::from_millis(1)) }); println!("   UI poll wait 1ms: {r:?} {:?}", x.elapsed());
                let _ = g.d.poll(PollType::Wait { submission_index: Some(sx), timeout: None }); println!("   the UI's trivial frame completed on the GPU at {:?}", t0.elapsed());
            });
        }
        "order" => {
            let g = open(w); let t = tex(&g.d, 1024, 1024); let (tx, rx) = mpsc::sync_channel::<f64>(0); let (tx2, rx2) = mpsc::sync_channel::<()>(0);
            let mut bad = 0;
            std::thread::scope(|s| {
                let (gg, tt) = (&g, &t);
                s.spawn(move || { for i in 0..300 { let v = (i % 2) as f64; let mut e = enc(&gg.d); for _ in 0..20 { clear(&mut e, tt, 1.0 - v); } clear(&mut e, tt, v); gg.q.submit([e.finish()]); tx.send(v).unwrap(); rx2.recv().unwrap(); } });
                while let Ok(v) = rx.recv() { let p = read(&g.d, &g.q, &t); if (p[1] == 255) != (v == 1.0) { bad += 1; } let _ = tx2.send(()); }
            });
            println!("A submits, then B submits a read of the texture: {bad}/300 wrong");
            // recorded before, submitted after
            let r = tex(&g.d, 4, 4);
            let mut reader = enc(&g.d); let m = g.d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl("
@group(0) @binding(0) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{ let p=array(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3)); return vec4f(p[i],0,1); }
@fragment fn fs()->@location(0) vec4f{ return textureLoad(t, vec2i(0,0), 0); }".into()) });
            let p = pipe(&g.d, &m, F); let bg = g.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&t.create_view(&Default::default())) }] });
            { let rv = r.create_view(&Default::default()); let mut ps = pass(&mut reader, &rv, LoadOp::Clear(Color::BLACK)); ps.set_pipeline(&p); ps.set_bind_group(0, &bg, &[]); ps.draw(0..3, 0..1); }
            let cb = reader.finish();
            let mut wr = enc(&g.d); clear(&mut wr, &t, 0.0); g.q.submit([wr.finish()]); let mut wr = enc(&g.d); clear(&mut wr, &t, 1.0); g.q.submit([wr.finish()]);
            g.q.submit([cb]); println!("composite recorded BEFORE the app's submit, submitted after: {:?}", read(&g.d, &g.q, &r));
            fn ss<T: Send + Sync>() {} ss::<Device>(); ss::<Queue>(); ss::<CommandEncoder>(); ss::<CommandBuffer>(); ss::<RenderPass<'static>>(); ss::<Texture>(); ss::<RenderBundle>();
            println!("Device Queue CommandEncoder CommandBuffer RenderPass Texture RenderBundle: Send + Sync (compiled)");
        }
        "second" => {
            let mem = || { let r = std::fs::read_to_string("/proc/self/statm").unwrap(); r.split(' ').nth(1).unwrap().parse::<u64>().unwrap() * 4 / 1024 };
            let key = if a.get(4).is_some() { "drm-total-" } else { "drm-memory-" }; let vram = || { let mut m = std::collections::HashMap::new(); for f in std::fs::read_dir("/proc/self/fdinfo").unwrap().flatten() { let s = std::fs::read_to_string(f.path()).unwrap_or_default(); let mut id = String::new(); let mut k = 0u64;
                for l in s.lines() { if let Some(x) = l.strip_prefix("drm-client-id:") { id = x.trim().into(); } if l.starts_with("drm-") { if l.starts_with(key) { k += l.split_whitespace().nth(1).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) * if l.contains("MiB") { 1024 } else { 1 }; } } } if !id.is_empty() { m.insert(id, k); } } m.values().sum::<u64>() };
            let th = || std::fs::read_dir("/proc/self/task").unwrap().count();
            let x = Instant::now(); let ad = adapter(w).unwrap(); println!("instance+adapter {:?}, rss {} MiB, gem {} KiB, threads {}", x.elapsed(), mem(), vram(), th());
            let mut keep = vec![];
            for i in 0..4 { let x = Instant::now(); let hints = if a.get(3).is_some_and(|h| h == "small") { MemoryHints::MemoryUsage } else { MemoryHints::Performance }; let (d, q) = pollster::block_on(ad.request_device(&DeviceDescriptor { memory_hints: hints, required_limits: Limits::downlevel_defaults().using_resolution(ad.limits()), ..Default::default() })).unwrap(); let el = x.elapsed(); let t = tex(&d, 64, 64); let mut e = enc(&d); clear(&mut e, &t, 1.0); q.submit([e.finish()]); let _ = d.poll(PollType::wait_indefinitely()); println!("device {i}: request_device {el:?}, first frame done {:?}, rss {} MiB, gem {} KiB, threads {}", x.elapsed(), mem(), vram(), th()); keep.push((d, q, t)); }
            let (e, r) = guard(&keep[0].0, || { let mut e = enc(&keep[0].0); clear(&mut e, &keep[1].2, 1.0); e.finish() }); println!("texture of device 1 used in device 0's encoder: {r:?}"); drop(e);
        }
        "formats" => {
            let g = open(w); let sampler = good_shader(&g.d, ""); drop(sampler);
            let mk = |f: TextureFormat, vf: &[TextureFormat]| g.d.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: 4, height: 4, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: f, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: vf });
            let m = g.d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl("
@group(0) @binding(0) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{ let p=array(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3)); return vec4f(p[i],0,1); }
@fragment fn fs()->@location(0) vec4f{ return textureLoad(t, vec2i(0,0), 0); }".into()) });
            // Teksilo's compositor: ALPHA_BLENDING (straight) into Rgba8UnormSrgb over white
            let pp = |b: BlendState| g.d.create_render_pipeline(&RenderPipelineDescriptor { label: None, layout: None, vertex: VertexState { module: &m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] }, primitive: Default::default(), depth_stencil: None, multisample: Default::default(), fragment: Some(FragmentState { module: &m, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format: F, blend: Some(b), write_mask: ColorWrites::ALL })] }), multiview_mask: None, cache: None });
            let (straight, premul) = (pp(BlendState::ALPHA_BLENDING), pp(BlendState::PREMULTIPLIED_ALPHA_BLENDING));
            let comp = |t: &Texture, sv: Option<TextureFormat>, rv: Option<TextureFormat>, c: Color, p: &RenderPipeline| { let mut e = enc(&g.d);
                drop(pass(&mut e, &t.create_view(&TextureViewDescriptor { format: rv, ..Default::default() }), LoadOp::Clear(c)));
                let o = tex(&g.d, 4, 4); let ov = o.create_view(&Default::default());
                let bg = g.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&t.create_view(&TextureViewDescriptor { format: sv, ..Default::default() })) }] });
                { let mut ps = pass(&mut e, &ov, LoadOp::Clear(Color::WHITE)); ps.set_pipeline(p); ps.set_bind_group(0, &bg, &[]); ps.draw(0..3, 0..1); } g.q.submit([e.finish()]); read(&g.d, &g.q, &o) };
            let half = Color { r: 0.5, g: 0.5, b: 0.5, a: 1.0 };
            println!("app writes 0.5 opaque; composited byte:");
            println!("  Rgba8UnormSrgb: {:?}", comp(&mk(F, &[]), None, None, half, &straight));
            println!("  Rgba8Unorm sampled as is: {:?}", comp(&mk(TextureFormat::Rgba8Unorm, &[]), None, None, half, &straight));
            if w != "gl" { println!("  Rgba8Unorm rendered raw, sampled through an Rgba8UnormSrgb view: {:?}", comp(&mk(TextureFormat::Rgba8Unorm, &[F]), Some(F), None, half, &straight)); } else { println!("  view_formats: {:?}", guard(&g.d, || mk(TextureFormat::Rgba8Unorm, &[F])).1); }
            println!("  Rgba16Float: {:?}", comp(&mk(TextureFormat::Rgba16Float, &[]), None, None, half, &straight));
            let red = Color { r: 0.5, g: 0.0, b: 0.0, a: 0.5 }; // 50% red, premultiplied
            println!("50% red premultiplied over white: straight pipeline {:?}, premultiplied pipeline {:?}", comp(&mk(F, &[]), None, None, red, &straight), comp(&mk(F, &[]), None, None, red, &premul));
            let (_, r) = guard(&g.d, || mk(TextureFormat::Rgba8Unorm, &[TextureFormat::Rgba16Float])); println!("view_formats other than srgb twin: {r:?}");
            // transient MSAA + depth
            let tr = |f, u, s| g.d.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: s, dimension: TextureDimension::D2, format: f, usage: u, view_formats: &[] });
            let (t, r) = guard(&g.d, || tr(F, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TRANSIENT_ATTACHMENT, 4)); println!("transient MSAA colour: {r:?} (adapter transient_saves_memory={:?})", g.ad.get_info().transient_saves_memory);
            let (_, r) = guard(&g.d, || { let mut e = enc(&g.d); clear(&mut e, &t, 1.0); e.finish() }); println!("transient with StoreOp::Store: {r:?}");
            let (_, r) = guard(&g.d, || tr(TextureFormat::Depth32Float, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TRANSIENT_ATTACHMENT | TextureUsages::TEXTURE_BINDING, 4)); println!("transient + TEXTURE_BINDING: {r:?}");
        }
        "features" => {
            let ad = adapter(w).unwrap(); let i = ad.get_info(); println!("{} {:?} {} {}", i.name, i.backend, i.driver, i.driver_info);
            let f = ad.features();
            for (n, x) in [("POLYGON_MODE_LINE", Features::POLYGON_MODE_LINE), ("DEPTH_CLIP_CONTROL", Features::DEPTH_CLIP_CONTROL), ("INDIRECT_FIRST_INSTANCE", Features::INDIRECT_FIRST_INSTANCE), ("MULTI_DRAW_INDIRECT_COUNT", Features::MULTI_DRAW_INDIRECT_COUNT), ("TIMESTAMP_QUERY", Features::TIMESTAMP_QUERY), ("FLOAT32_FILTERABLE", Features::FLOAT32_FILTERABLE), ("DEPTH32FLOAT_STENCIL8", Features::DEPTH32FLOAT_STENCIL8), ("DUAL_SOURCE_BLENDING", Features::DUAL_SOURCE_BLENDING), ("PRIMITIVE_INDEX", Features::PRIMITIVE_INDEX), ("IMMEDIATES", Features::IMMEDIATES), ("EXPERIMENTAL_RAY_QUERY", Features::EXPERIMENTAL_RAY_QUERY), ("TEXTURE_COMPRESSION_BC", Features::TEXTURE_COMPRESSION_BC), ("ETC2", Features::TEXTURE_COMPRESSION_ETC2), ("ASTC", Features::TEXTURE_COMPRESSION_ASTC), ("CLIP_DISTANCES", Features::CLIP_DISTANCES), ("PIPELINE_CACHE", Features::PIPELINE_CACHE), ("SHADER_BARYCENTRICS", Features::SHADER_BARYCENTRICS), ("EXTERNAL_MEMORY_FD", Features::VULKAN_EXTERNAL_MEMORY_FD), ("EXTERNAL_MEMORY_DMA_BUF", Features::VULKAN_EXTERNAL_MEMORY_DMA_BUF)] { print!("{n}={} ", f.contains(x) as u8); }
            println!("\nmissing downlevel flags: {:?}", DownlevelFlags::all() - ad.get_downlevel_capabilities().flags);
            let l = ad.limits(); println!("limits: color_att {} storage/stage {} storage size {} tex2d {} bind_groups {} immediates {} buffer {}", l.max_color_attachments, l.max_storage_buffers_per_shader_stage, l.max_storage_buffer_binding_size, l.max_texture_dimension_2d, l.max_bind_groups, l.max_immediate_size, l.max_buffer_size);
            let x = ad.get_texture_format_features(F); println!("srgb8 msaa flags {:?}", x.flags);
            let g = open(w); let m = good_shader(&g.d, "");
            let (_, r) = guard(&g.d, || g.d.create_render_pipeline(&RenderPipelineDescriptor { label: None, layout: None, vertex: VertexState { module: &m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] }, primitive: PrimitiveState { polygon_mode: PolygonMode::Line, ..Default::default() }, depth_stencil: None, multisample: Default::default(), fragment: None, multiview_mask: None, cache: None }));
            println!("wireframe pipeline on a Teksilo-like device: {r:?}");
        }
        "hang" => {
            assert_eq!(w, "lvp", "never on the real GPU");
            let g = open(w); g.d.set_device_lost_callback(|r, m| println!("   LOST {r:?} {m}"));
            let m = g.d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl("
@group(0) @binding(0) var<storage,read_write> o: array<atomic<u32>>;
@compute @workgroup_size(1) fn main(){ loop { atomicAdd(&o[0],1u); if atomicLoad(&o[1])==7u { break; } } }".into()) });
            let p = g.d.create_compute_pipeline(&ComputePipelineDescriptor { label: None, layout: None, module: &m, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
            let b = g.d.create_buffer(&BufferDescriptor { label: None, size: 256, usage: BufferUsages::STORAGE, mapped_at_creation: false });
            let bg = g.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[BindGroupEntry { binding: 0, resource: b.as_entire_binding() }] });
            let mut e = enc(&g.d); { let mut ps = e.begin_compute_pass(&Default::default()); ps.set_pipeline(&p); ps.set_bind_group(0, &bg, &[]); ps.dispatch_workgroups(1, 1, 1); }
            let x = Instant::now(); let ix = g.q.submit([e.finish()]); println!("submit of an endless shader returned in {:?}", x.elapsed());
            println!("wait 2 s: {:?}", g.d.poll(PollType::Wait { submission_index: Some(ix), timeout: Some(Duration::from_secs(2)) }));
            let ui = tex(&g.d, 4, 4); let mut e = enc(&g.d); clear(&mut e, &ui, 1.0); let x = Instant::now(); let ix = g.q.submit([e.finish()]); println!("framework submit returns in {:?}", x.elapsed());
            println!("framework frame, wait 2 s: {:?}", g.d.poll(PollType::Wait { submission_index: Some(ix), timeout: Some(Duration::from_secs(2)) }));
            unsafe { unsafe extern "C" { fn _exit(c: i32) -> !; } _exit(0) }
        }
        _ => panic!(),
    }
}
fn d_shader_no_fs(d: &Device) -> ShaderModule {
    d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl("@vertex fn vs()->@builtin(position) vec4f{ return vec4f(0); }".into()) })
}
