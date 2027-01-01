// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The recipes of `docs/gpu-view.md`, word for word, and run: on a GPU that is
//! lost too.

use std::cell::{Cell, OnceCell, RefCell};
use std::error::Error;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use teksilo_core::Signal;
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuView, Next, wgpu};
use teksilo_render::gpu_content::device_lost;

use crate::gpu_view::{Window, pixel};

mod lighter;
mod on_a_thread;
mod shared_mesh;

/// The guide shows each recipe as it is here. It is not in a published crate.
#[test]
fn the_guide_shows_the_recipes_as_they_are() {
    let guide = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/gpu-view.md");
    let Ok(guide) = std::fs::read_to_string(guide) else {
        return;
    };
    for recipe in [
        include_str!("recipes/on_a_thread.rs"),
        include_str!("recipes/shared_mesh.rs"),
        include_str!("recipes/lighter.rs"),
    ] {
        let (_, code) = recipe.split_once("\n\n").unwrap();
        assert!(
            guide
                .replace("\r\n", "\n")
                .contains(&code.replace("\r\n", "\n")),
            "docs/gpu-view.md does not show this:\n{code}"
        );
    }
}

/// Wait for a picture that is `right`, a minute at most.
fn wait_for(w: &mut Window, right: impl Fn([u8; 4]) -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let seen = pixel(&w.frame(), 40, 10);
        if right(seen) {
            return;
        }
        assert!(Instant::now() < end, "still {seen:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A picture of one color, its red the camera's.
fn plain(device: &wgpu::Device, queue: &wgpu::Queue, job: on_a_thread::Job) -> wgpu::TextureView {
    let picture = device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: job.size.0,
                height: job.size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &picture,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: f64::from(job.camera),
                    g: 1.0,
                    b: 0.0,
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    queue.submit([encoder.finish()]);
    picture
}

#[test]
fn a_picture_made_on_a_thread_is_shown_and_the_thread_goes_with_the_gpu() {
    let camera = Signal::new(0.0_f32);
    let draw: on_a_thread::Draw = Arc::new(plain);
    let redraw = Rc::new(OnceCell::new());
    let view = GpuView::new(on_a_thread::OnAThread {
        camera: camera.clone(),
        draw: draw.clone(),
        redraw: redraw.clone(),
    })
    .label("Made elsewhere")
    .redraw_on(&camera);
    redraw.set(view.handle().redraw()).unwrap();
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    wait_for(&mut w, |seen| seen == [0, 255, 0, 255]);

    // Faster than the thread can follow: it ends on the last one.
    for n in 1..=50 {
        camera.set(n as f32 / 50.0);
        w.frame();
    }
    wait_for(&mut w, |seen| seen == [255, 255, 0, 255]);
    w.settle();
    let renders = w.view.renders();
    std::thread::sleep(Duration::from_millis(50));
    w.frame();
    assert_eq!(w.view.renders(), renders, "at rest");

    // The renderer's, this test's, and the thread's.
    assert_eq!(Arc::strong_count(&draw), 3);
    device_lost(&w.device);
    assert_eq!(Arc::strong_count(&draw), 2, "the thread is over");
    wait_for(&mut w, |seen| seen == [255, 255, 0, 255]);
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn a_thread_that_panics_is_a_failure_of_the_view() {
    let redraw = Rc::new(OnceCell::new());
    let view = GpuView::new(on_a_thread::OnAThread {
        camera: Signal::new(0.0),
        draw: Arc::new(|_, _, _| panic!("no such model")),
        redraw: redraw.clone(),
    });
    redraw.set(view.handle().redraw()).unwrap();
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    // Nothing asks for it but the thread.
    let end = Instant::now() + Duration::from_secs(60);
    while !matches!(w.view.status().get(), GpuStatus::Failed(_)) {
        assert!(Instant::now() < end, "still {:?}", w.view.status().get());
        w.frame();
        std::thread::sleep(Duration::from_millis(5));
    }
}

struct OnMesh {
    meshes: shared_mesh::Meshes,
    loads: Rc<Cell<u32>>,
    seen: Rc<RefCell<Vec<wgpu::Buffer>>>,
}

impl GpuRenderer for OnMesh {
    type Resources = Rc<shared_mesh::Mesh>;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Self::Resources, Box<dyn Error>> {
        Ok(self.meshes.get(gpu, || {
            self.loads.set(self.loads.get() + 1);
            vec![0; 64]
        }))
    }

    fn render(&mut self, mesh: &mut Self::Resources, _: &mut GpuFrame<'_>) -> Next {
        self.seen.borrow_mut().push(mesh.vertices.clone());
        Next::Idle
    }
}

#[test]
fn views_share_one_mesh_and_make_it_again_once_on_the_next_gpu() {
    let meshes = shared_mesh::Meshes::default();
    let (loads, seen) = (Rc::new(Cell::new(0)), Rc::new(RefCell::new(Vec::new())));
    let view = || {
        GpuView::new(OnMesh {
            meshes: meshes.clone(),
            loads: loads.clone(),
            seen: seen.clone(),
        })
        .label("One of three")
    };
    let Some(mut w) = Window::around(vec![view(), view(), view()]) else {
        return;
    };
    let all_one = |buffers: Vec<wgpu::Buffer>| {
        assert_eq!(buffers.len(), 3);
        assert!(buffers.iter().all(|b| *b == buffers[0]));
        buffers[0].clone()
    };
    w.settle();
    assert_eq!(loads.get(), 1);
    let first = all_one(seen.take());

    device_lost(&w.device);
    w.settle();
    assert_eq!(loads.get(), 2);
    assert_ne!(all_one(seen.take()), first);

    // A second window finds it too, and it goes with the last view.
    let Some(mut other) = Window::around(vec![view()]) else {
        return;
    };
    other.settle();
    drop((w, other));
    assert_eq!(loads.get(), 2);
    let Some(mut w) = Window::around(vec![view()]) else {
        return;
    };
    w.settle();
    assert_eq!(loads.get(), 3);
}

struct Hurrying {
    camera: Signal<f32>,
    motion: lighter::Motion,
    drawn: Rc<RefCell<Vec<bool>>>,
}

impl GpuRenderer for Hurrying {
    type Resources = ();

    fn setup(&mut self, _: &GpuSetup<'_>) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn render(&mut self, (): &mut (), _: &mut GpuFrame<'_>) -> Next {
        let (lighter, next) = self.motion.of(self.camera.get());
        self.drawn.borrow_mut().push(lighter);
        next
    }
}

#[test]
fn the_picture_is_lighter_while_the_camera_moves_and_full_once_it_is_still() {
    let (camera, drawn) = (Signal::new(0.0), Rc::default());
    let view = GpuView::new(Hurrying {
        camera: camera.clone(),
        motion: Default::default(),
        drawn: Rc::clone(&drawn),
    })
    .label("Hurrying")
    .redraw_on(&camera);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    w.settle();
    for n in 1..=3 {
        camera.set(n as f32);
        w.frame();
    }
    assert_eq!(drawn.take(), [false, true, true, true]);
    std::thread::sleep(Duration::from_millis(200));
    w.frame();
    w.frame();
    assert_eq!(drawn.take(), [false]);
}
