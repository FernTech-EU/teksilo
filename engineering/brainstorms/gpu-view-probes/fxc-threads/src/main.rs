// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! fxc-probe <fxc|dxc path> <same|vertex|distinct> <threads> <seconds>
//! Is it safe to create pipelines from several threads on one D3D12 device?
//!   same      every thread builds the same shader (vertex and fragment blobs shared)
//!   vertex    one vertex shader, a fragment shader per thread (only the vertex blob shared)
//!   distinct  a shader per thread, nothing shared: Teksilo on one thread, an engine on others
use std::{sync::{Arc, atomic::{AtomicU64, Ordering}}, time::{Duration, Instant}};
fn wgsl(v: u32, f: u32) -> String { format!("@vertex fn v(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{{return vec4f(f32(i)*{v}.0,0.,0.,1.);}} @fragment fn f()->@location(0) vec4f{{return vec4f({f}.0/100.0);}}") }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let shader_compiler = if a[1] == "fxc" { wgpu::Dx12Compiler::Fxc } else { wgpu::Dx12Compiler::DynamicDxc { dxc_path: a[1].clone() } };
    let (mode, n, secs) = (a[2].clone(), a[3].parse::<u32>().unwrap(), a[4].parse::<u64>().unwrap());
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
    d.backends = wgpu::Backends::DX12; d.backend_options.dx12.shader_compiler = shader_compiler;
    let inst = wgpu::Instance::new(d);
    eprintln!("instance ok");
    let all = pollster::block_on(inst.enumerate_adapters(wgpu::Backends::DX12)); eprintln!("adapters: {:?}", all.iter().map(|a| a.get_info().name).collect::<Vec<_>>());
    let ad = all.into_iter().find(|a| std::env::var("PROBE_ANY").is_ok() || a.get_info().device_type == wgpu::DeviceType::Cpu).expect("no WARP adapter");
    let i = ad.get_info(); eprintln!("{} {:?} driver={}", i.name, i.device_type, i.driver_info);
    let (dev, _q) = pollster::block_on(ad.request_device(&Default::default())).unwrap();
    let count = Arc::new(AtomicU64::new(0)); let end = Instant::now() + Duration::from_secs(secs);
    let ts: Vec<_> = (0..n).map(|t| { let (dev, count, mode) = (dev.clone(), count.clone(), mode.clone()); std::thread::spawn(move || {
        let (v, f) = match &*mode { "same" => (1, 1), "vertex" => (1, t + 1), "distinct" => (t + 1, t + 1), _ => panic!("mode") };
        let m = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(wgsl(v, f).into()) });
        while Instant::now() < end {
            let p = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: None, layout: None,
                vertex: wgpu::VertexState { module: &m, entry_point: None, compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState { module: &m, entry_point: None, compilation_options: Default::default(), targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())] }),
                primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None });
            drop(p); count.fetch_add(1, Ordering::Relaxed);
        }}) }).collect();
    for t in ts { t.join().unwrap() }
    println!("survived pipelines={}", count.load(Ordering::Relaxed));
}
