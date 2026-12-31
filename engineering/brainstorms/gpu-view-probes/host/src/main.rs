// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Does the API sketched in gpu-view.md hold together? Host side and app side in one file.
use std::{any::Any, cell::{Cell, RefCell}, panic::{catch_unwind, AssertUnwindSafe}, rc::Rc, time::Instant};

// ---- the wgpu-free layer (canvas): an opaque payload in the frame -------------------------
mod canvas {
    use std::{any::Any, rc::Rc};
    #[derive(Clone)] pub struct ExternalQuad { pub content: Rc<dyn Any>, pub rect: [f32; 4] }
}
// ---- the API an app sees ------------------------------------------------------------------
#[derive(Clone, Copy)] pub struct GpuTarget { pub format: wgpu::TextureFormat, pub depth: Option<wgpu::TextureFormat>, pub samples: u32 }
pub struct Gpu { pub device: wgpu::Device, pub queue: wgpu::Queue }
#[derive(Debug, PartialEq, Clone, Copy)] pub enum Next { Idle, NextFrame }
pub struct GpuFrame<'a> { pub gpu: &'a Gpu, encoder: &'a mut wgpu::CommandEncoder, color: &'a wgpu::TextureView, msaa: Option<&'a wgpu::TextureView>, depth: Option<&'a wgpu::TextureView>, pub size: (u32, u32) }
impl GpuFrame<'_> {
    pub fn encoder(&mut self) -> &mut wgpu::CommandEncoder { self.encoder }
    /// A pass on the managed targets: MSAA resolved, depth cleared to 0 (reversed Z), both discarded.
    pub fn begin(&mut self, clear: wgpu::Color) -> wgpu::RenderPass<'_> {
        let (view, resolve, store) = match self.msaa { Some(m) => (m, Some(self.color), wgpu::StoreOp::Discard), None => (self.color, None, wgpu::StoreOp::Store) };
        self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("app"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, resolve_target: resolve, depth_slice: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store } })],
            depth_stencil_attachment: self.depth.map(|view| wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
            timestamp_writes: None, occlusion_query_set: None, multiview_mask: None })
    }
}
pub trait GpuRenderer: 'static { fn setup(&mut self, gpu: &Gpu, target: GpuTarget); fn render(&mut self, frame: &mut GpuFrame<'_>) -> Next; }

// ---- the host -----------------------------------------------------------------------------
struct Targets { size: (u32, u32), color: wgpu::Texture, color_v: wgpu::TextureView, msaa: Option<wgpu::TextureView>, depth: Option<wgpu::TextureView> }
struct Hosted { renderer: RefCell<Box<dyn GpuRenderer>>, target: GpuTarget, ready: Cell<bool>, dirty: Cell<bool>, targets: RefCell<Option<Targets>>, error: RefCell<Option<String>>, renders: Cell<u32> }
#[derive(Clone)] struct Payload(Rc<Hosted>);
/// Run `f` so that nothing it does to the device escapes: three scopes and a panic guard.
fn contained<R>(d: &wgpu::Device, f: impl FnOnce() -> R) -> Result<R, String> {
    let v = d.push_error_scope(wgpu::ErrorFilter::Validation); let o = d.push_error_scope(wgpu::ErrorFilter::OutOfMemory); let i = d.push_error_scope(wgpu::ErrorFilter::Internal);
    let r = catch_unwind(AssertUnwindSafe(f));
    let errs: Vec<String> = [pollster::block_on(i.pop()), pollster::block_on(o.pop()), pollster::block_on(v.pop())].into_iter().flatten().map(|e| e.to_string()).collect();
    match r { Err(_) => Err("panicked".into()), Ok(_) if !errs.is_empty() => Err(errs[0].lines().next().unwrap_or("").to_string()), Ok(r) => Ok(r) }
}
fn tex(d: &wgpu::Device, s: (u32, u32), f: wgpu::TextureFormat, n: u32, u: wgpu::TextureUsages) -> wgpu::Texture {
    d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: s.0, height: s.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: n, dimension: wgpu::TextureDimension::D2, format: f, usage: u, view_formats: &[] })
}
/// Before the UI pass is recorded: re-render only what asked for it.
fn prepare(gpu: &Gpu, quads: &[canvas::ExternalQuad]) -> bool {
    let mut again = false;
    for q in quads {
        let Some(Payload(h)) = q.content.downcast_ref::<Payload>() else { continue };
        let size = (q.rect[2] as u32, q.rect[3] as u32);
        let stale = h.targets.borrow().as_ref().is_none_or(|t| t.size != size);
        if !(h.dirty.replace(false) || stale) { continue }
        let res = contained(&gpu.device, || {
            use wgpu::TextureUsages as U;
            let t = stale.then(|| { let color = tex(&gpu.device, size, h.target.format, 1, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC);
                let t = |f, n| tex(&gpu.device, size, f, n, U::RENDER_ATTACHMENT | U::TRANSIENT_ATTACHMENT).create_view(&Default::default());
                Targets { size, color_v: color.create_view(&Default::default()), color, msaa: (h.target.samples > 1).then(|| t(h.target.format, h.target.samples)), depth: h.target.depth.map(|f| t(f, h.target.samples)) } });
            let mut r = h.renderer.borrow_mut();
            if !h.ready.replace(true) { r.setup(gpu, h.target) }
            let held = h.targets.borrow(); let tg = t.as_ref().or(held.as_ref()).unwrap();
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            let next = r.render(&mut GpuFrame { gpu, encoder: &mut enc, color: &tg.color_v, msaa: tg.msaa.as_ref(), depth: tg.depth.as_ref(), size });
            gpu.queue.submit([enc.finish()]); // its own submit: a bad one never reaches the UI's
            drop(held); (t, next)
        });
        h.renders.set(h.renders.get() + 1);
        match res { Ok((t, next)) => { if let Some(t) = t { *h.targets.borrow_mut() = Some(t) } h.error.replace(None); if next == Next::NextFrame { h.dirty.set(true); again = true } }
                    Err(e) => { h.error.replace(Some(e)); } }
    }
    again
}
fn pixel(gpu: &Gpu, h: &Hosted, x: u32, y: u32) -> [u8; 4] {
    let t = h.targets.borrow(); let t = t.as_ref().unwrap(); let bpr = (t.size.0 * 4).next_multiple_of(256);
    let b = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (bpr * t.size.1) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut e = gpu.device.create_command_encoder(&Default::default());
    e.copy_texture_to_buffer(t.color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: None } }, t.color.size());
    gpu.queue.submit([e.finish()]); b.slice(..).map_async(wgpu::MapMode::Read, |_| {}); gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let r = b.slice(..).get_mapped_range().unwrap(); let o = (y * bpr + x * 4) as usize; [r[o], r[o+1], r[o+2], r[o+3]]
}

// ---- an app: two crossing triangles (needs a depth test), an animation that ends by itself --
#[derive(Default)] struct Cad { pipe: Option<wgpu::RenderPipeline>, frames_left: u32, break_shader: Rc<Cell<bool>>, target: Option<GpuTarget> }
fn pipeline(d: &wgpu::Device, t: GpuTarget, src: &str) -> wgpu::RenderPipeline {
    let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) });
    d.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: None, layout: None, vertex: wgpu::VertexState { module: &m, entry_point: None, compilation_options: Default::default(), buffers: &[] },
        fragment: Some(wgpu::FragmentState { module: &m, entry_point: None, compilation_options: Default::default(), targets: &[Some(t.format.into())] }), primitive: Default::default(),
        depth_stencil: t.depth.map(|format| wgpu::DepthStencilState { format, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Greater), stencil: Default::default(), bias: Default::default() }),
        multisample: wgpu::MultisampleState { count: t.samples, ..Default::default() }, multiview_mask: None, cache: None })
}
const WGSL: &str = "struct V{@builtin(position)p:vec4f,@location(0)c:vec3f}
@vertex fn v(@builtin(vertex_index)i:u32,@builtin(instance_index)n:u32)->V{let q=vec2f(f32((i<<1u)&2u),f32(i&2u))*2.0-1.0;let z=select(0.5+q.x*0.4,0.5-q.x*0.4,n==1u);return V(vec4f(q,z,1.0),select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),n==1u));}
@fragment fn f(i:V)->@location(0)vec4f{return vec4f(i.c,1.);}";
impl GpuRenderer for Cad {
    fn setup(&mut self, gpu: &Gpu, t: GpuTarget) { self.target = Some(t); self.pipe = Some(pipeline(&gpu.device, t, WGSL)); }
    fn render(&mut self, f: &mut GpuFrame<'_>) -> Next {
        if self.break_shader.get() { self.pipe = Some(pipeline(&f.gpu.device, self.target.unwrap(), "@vertex fn v() -> nonsense {}")); }
        let mut p = f.begin(wgpu::Color::BLACK); p.set_pipeline(self.pipe.as_ref().unwrap()); p.draw(0..3, 0..2); drop(p);
        if self.frames_left > 0 { self.frames_left -= 1; Next::NextFrame } else { Next::Idle }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let i = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let a = pollster::block_on(i.request_adapter(&Default::default())).unwrap(); println!("{} {:?}", a.get_info().name, a.get_info().backend);
    let (device, queue) = pollster::block_on(a.request_device(&wgpu::DeviceDescriptor { required_limits: wgpu::Limits::downlevel_defaults().using_resolution(a.limits()), ..Default::default() })).unwrap();
    let gpu = Gpu { device, queue };
    let broken = Rc::new(Cell::new(false));
    let target = GpuTarget { format: wgpu::TextureFormat::Rgba8UnormSrgb, depth: Some(wgpu::TextureFormat::Depth32Float), samples: 4 };
    let h = Rc::new(Hosted { renderer: RefCell::new(Box::new(Cad { frames_left: 5, break_shader: broken.clone(), ..Default::default() })), target, ready: Cell::new(false), dirty: Cell::new(true), targets: RefCell::new(None), error: RefCell::new(None), renders: Cell::new(0) });
    let content: Rc<dyn Any> = Rc::new(Payload(h.clone()));
    let quad = |w, hh| [canvas::ExternalQuad { content: content.clone(), rect: [0., 0., w, hh] }];
    let mut n = 0; while prepare(&gpu, &quad(2560., 1440.)) { n += 1 } println!("animation: {n} self-requested frames, then idle; renders={}", h.renders.get());
    for _ in 0..1000 { prepare(&gpu, &quad(2560., 1440.)); } println!("1000 UI-only frames: renders still {}", h.renders.get());
    println!("depth test: left={:?} right={:?} (one blue, one red expected)", pixel(&gpu, &h, 10, 700), pixel(&gpu, &h, 2550, 700));
    let mut us = vec![]; for _ in 0..300 { h.dirty.set(true); let t = Instant::now(); prepare(&gpu, &quad(2560., 1440.)); us.push(t.elapsed().as_micros()); let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely()); } us.sort();
    println!("host overhead of one contained render at 2560x1440, 4x MSAA + depth: CPU p50={}us p99={}us", us[150], us[297]);
    broken.set(true); h.dirty.set(true); prepare(&gpu, &quad(2560., 1440.));
    println!("broken shader: contained as {:?}; last picture kept: {:?}", h.error.borrow(), pixel(&gpu, &h, 10, 700));
    h.renderer.replace(Box::new(Cad { target: Some(target), ..Default::default() })); h.ready.set(false); h.dirty.set(true); prepare(&gpu, &quad(1280., 720.));
    println!("repaired and resized: error={:?} pixel={:?}", h.error.borrow(), pixel(&gpu, &h, 10, 350));
}
