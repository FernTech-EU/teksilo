// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! What an error raised outside every render does: it ends a debug build, and
//! is only written in a release one.
//!
//! A binary of its own, with one test: a device has one handler, and the tests
//! of `it` share a device.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use teksilo_canvas::SizeProposal;
use teksilo_core::WidgetTree;
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuView, GpuViewHandle, Next, wgpu};
use teksilo_render::Renderer;
use teksilo_render::test_support::require_test_renderer;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

struct Plain;

impl GpuRenderer for Plain {
    type Resources = ();

    fn setup(&mut self, _: &GpuSetup<'_>) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn render(&mut self, _: &mut (), frame: &mut GpuFrame<'_>) -> Next {
        frame.begin(wgpu::Color::BLACK);
        Next::Idle
    }
}

/// A window on a device of its own.
struct Window {
    tree: WidgetTree,
    renderer: Renderer,
    device: wgpu::Device,
    view: GpuViewHandle,
}

impl Window {
    fn open() -> Self {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()));
        let (device, queue) =
            pollster::block_on(adapter.unwrap().request_device(&Default::default())).unwrap();
        let view = GpuView::new(Plain).label("Plain");
        let handle = view.handle();
        let mut tree = WidgetTree::new();
        tree.add(view);
        Self {
            tree,
            renderer: Renderer::new(device.clone(), queue, FORMAT),
            device,
            view: handle,
        }
    }

    fn frame(&mut self) {
        self.view.redraw().request();
        self.tree.layout(SizeProposal::exact(16.0, 16.0));
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 16,
                height: 16,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.renderer.render(
            &self.tree.render(),
            &texture.create_view(&Default::default()),
            1.0,
            16,
            16,
            [0.0; 4],
        );
        assert_eq!(self.view.status().get(), GpuStatus::Ready);
    }
}

fn fail_on_a_thread(device: &wgpu::Device) -> std::thread::Result<()> {
    let device = device.clone();
    std::thread::spawn(move || {
        let _module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl("nonsense".into()),
        });
    })
    .join()
}

#[test]
fn an_error_outside_a_render_ends_a_debug_build_only() {
    if pollster::block_on(require_test_renderer("uncaptured_errors")).is_none() {
        return;
    }
    // The second device is what a window goes on with after a lost GPU.
    for _ in 0..2 {
        let mut window = Window::open();
        window.frame();
        let outcome = fail_on_a_thread(&window.device);
        assert_eq!(outcome.is_err(), cfg!(debug_assertions));
        if let Err(panic) = outcome {
            let message = panic.downcast_ref::<String>().unwrap();
            assert!(message.starts_with("teksilo-render: "), "{message}");
        }
        window.frame();
        assert_eq!(window.view.renders(), 2);
    }

    // One the application sets itself stays.
    let mut window = Window::open();
    window.frame();
    let errors = Arc::new(AtomicU32::new(0));
    let count = errors.clone();
    window
        .device
        .on_uncaptured_error(Arc::new(move |_: wgpu::Error| {
            count.fetch_add(1, Ordering::Relaxed);
        }));
    window.frame();
    fail_on_a_thread(&window.device).unwrap();
    assert_eq!(errors.load(Ordering::Relaxed), 1);
}
