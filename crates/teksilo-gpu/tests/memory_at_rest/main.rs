// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! What a view keeps on the GPU: its picture, and for two seconds the depth
//! and the samples it was drawn with, which the views of one size share. An
//! exported picture leaves nothing. A sheet that was drawn again leaves the last
//! one only. What was asked of a lost GPU is answered.
//!
//! A binary of its own, with one test: what is kept belongs to the process,
//! and the test loses its device.

use std::cell::Cell;
use std::error::Error;
use std::rc::Rc;
use std::time::{Duration, Instant};

use teksilo_canvas::{RenderFrame, SizeProposal};
use teksilo_core::{Signal, WidgetTree};
use teksilo_gpu::{
    GpuCanvas, GpuDepth, GpuExport, GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuView,
    GpuViewHandle, Next, wgpu,
};
use teksilo_render::gpu_content::device_lost;
use teksilo_render::gpu_reclaim::{gpu_turn, next_gpu_turn, pending_reclaims, release_lost};
use teksilo_render::gpu_scratch::{KEPT_FOR, kept_scratches};
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};
use teksilo_render::{DeviceHealth, Renderer};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const FULL_HD: (u32, u32) = (1920, 1080);
const MIB: u64 = 1 << 20;

struct Green {
    sheet: GpuCanvas,
    broken: Rc<Cell<bool>>,
    /// Goes with each answer that was asked for, and is told when one comes.
    answers: Rc<Cell<u32>>,
}

impl GpuRenderer for Green {
    type Resources = ();

    fn setup(&mut self, _: &GpuSetup<'_>) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn render(&mut self, _: &mut (), frame: &mut GpuFrame<'_>) -> Next {
        frame.canvas(&self.sheet);
        frame.begin(wgpu::Color::GREEN);
        assert!(!self.broken.get(), "the model is broken");
        let values = frame.device().create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 4,
            usage: wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let answers = self.answers.clone();
        frame.read_back(&values, 0..4, move |_| answers.set(answers.get() + 1));
        Next::Idle
    }
}

/// A window filled by one view, on the device the others are on.
struct Window {
    tree: WidgetTree,
    renderer: Renderer,
    device: wgpu::Device,
    queue: wgpu::Queue,
    view: GpuViewHandle,
    sheet: GpuCanvas,
    sheet_changed: Signal<()>,
    broken: Rc<Cell<bool>>,
    answers: Rc<Cell<u32>>,
}

impl Window {
    fn open(device: &wgpu::Device, queue: &wgpu::Queue, health: &DeviceHealth) -> Self {
        let (broken, answers) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)));
        let sheet_changed = Signal::new(());
        let sheet = GpuCanvas::new(1024.0, 1024.0, |_, _| {}).redraw_on(&sheet_changed);
        let view = GpuView::new(Green {
            sheet: sheet.clone(),
            broken: broken.clone(),
            answers: answers.clone(),
        })
        .label("Green")
        .canvas(&sheet)
        .depth(GpuDepth::Depth32Float)
        .samples(4);
        let handle = view.handle();
        let mut tree = WidgetTree::new();
        tree.add(view);
        let (device, queue) = (device.clone(), queue.clone());
        Self {
            tree,
            renderer: Renderer::with_device_health(
                device.clone(),
                queue.clone(),
                FORMAT,
                health.clone(),
            ),
            device,
            queue,
            view: handle,
            sheet,
            sheet_changed,
            broken,
            answers,
        }
    }

    /// Draw the view again, and return the window's first pixel.
    fn frame(&mut self, size: (u32, u32)) -> [u8; 4] {
        self.view.redraw().request();
        self.still_frame(size)
    }

    /// The window again, with the picture the view has.
    fn still_frame(&mut self, size: (u32, u32)) -> [u8; 4] {
        let texture = self.window_frame(size);
        let pixels = read_texture_rgba(&self.device, &self.queue, &texture, size.0, size.1);
        pixels[..4].try_into().unwrap()
    }

    /// Draw the view again without waiting for the GPU, as a window does.
    fn unread_frame(&mut self, size: (u32, u32)) -> wgpu::Texture {
        self.view.redraw().request();
        self.window_frame(size)
    }

    fn window_frame(&mut self, size: (u32, u32)) -> wgpu::Texture {
        self.tree
            .layout(SizeProposal::exact(size.0 as f32, size.1 as f32));
        let frame = self.tree.render();
        self.draw(&frame, size)
    }

    fn draw(&mut self, frame: &RenderFrame, (width, height): (u32, u32)) -> wgpu::Texture {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        self.renderer
            .render(frame, &view, 1.0, width, height, [0.0; 4]);
        texture
    }
}

/// The memory of the textures called `name`, where the backend can tell.
fn memory(device: &wgpu::Device, name: &str) -> Option<u64> {
    let report = device.generate_allocator_report()?;
    let named = report.allocations.iter().filter(|a| a.name == name);
    Some(named.map(|a| a.size).sum())
}

/// Turn the event loop until the GPU needs no more of it.
fn rest(from: Instant) {
    let deadline = Instant::now() + Duration::from_secs(10);
    gpu_turn(from);
    while next_gpu_turn(from).is_some() {
        assert!(Instant::now() < deadline, "the GPU never comes to rest");
        std::thread::sleep(Duration::from_millis(1));
        gpu_turn(from);
    }
}

#[test]
fn at_rest_a_view_keeps_its_picture_only() {
    // Whether there is an adapter, and what to do without one.
    if pollster::block_on(require_test_renderer("memory_at_rest")).is_none() {
        return;
    }
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let health = DeviceHealth::install(&device);
    let mut windows: [Window; 4] = std::array::from_fn(|_| Window::open(&device, &queue, &health));

    // In motion: one depth and one multisampled texture for the four of them.
    for _ in 0..3 {
        for w in &mut windows {
            assert_eq!(w.frame(FULL_HD), [0, 255, 0, 255]);
        }
    }
    assert_eq!(kept_scratches(), 2);
    let pictures = memory(&device, "gpu_view_color");
    if let (Some(pictures), Some(shared)) = (pictures, memory(&device, "gpu_scratch")) {
        assert!(pictures < 4 * 9 * MIB, "{pictures} bytes of pictures");
        assert!(
            (60 * MIB..72 * MIB).contains(&shared),
            "{shared} bytes shared"
        );
    }

    // The event loop is asked back once, two seconds after the last picture.
    while pending_reclaims() != 0 {
        gpu_turn(Instant::now());
    }
    let now = Instant::now();
    let due = next_gpu_turn(now).expect("two textures are kept");
    assert!(due <= now + KEPT_FOR);
    gpu_turn(due - Duration::from_millis(1));
    assert_eq!(kept_scratches(), 2, "not before");
    rest(now + KEPT_FOR);
    assert_eq!(kept_scratches(), 0);
    assert!(matches!(memory(&device, "gpu_scratch"), None | Some(0)));
    assert_eq!(memory(&device, "gpu_view_color"), pictures);
    assert_eq!(next_gpu_turn(Instant::now()), None);
    for w in &mut windows {
        assert_eq!(w.still_frame(FULL_HD), [0, 255, 0, 255]);
    }
    assert_eq!(kept_scratches(), 0, "no picture was drawn again");

    // A sheet drawn again replaces the one before, which goes without another
    // frame.
    let sheets = memory(&device, "gpu_canvas");
    if let Some(sheets) = sheets {
        // Four of 1024 by 1024 pixels.
        assert!((16 * MIB..18 * MIB).contains(&sheets), "{sheets} bytes");
    }
    for _ in 0..3 {
        windows[0].sheet_changed.set(());
        drop(windows[0].window_frame(FULL_HD));
        assert_eq!(pending_reclaims(), 1, "the event loop has to come back");
    }
    rest(Instant::now() + KEPT_FOR);
    assert_eq!(memory(&device, "gpu_canvas"), sheets);

    // The next picture makes them again. Nothing polled the device since it was
    // drawn: letting go of them does, or they would stay on it.
    let [w, others @ ..] = &mut windows;
    w.unread_frame(FULL_HD);
    assert_eq!(kept_scratches(), 2);
    rest(Instant::now() + KEPT_FOR);
    assert!(matches!(memory(&device, "gpu_scratch"), None | Some(0)));

    // A window resized by hand keeps those of its last size only.
    for step in 0..20 {
        assert_eq!(w.frame((300 + step, 200)), [0, 255, 0, 255]);
        assert_eq!(kept_scratches(), 2, "at step {step}");
    }

    // A picture that failed leaves none: they may be what failed.
    w.broken.set(true);
    w.frame((400, 200));
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    assert_eq!(kept_scratches(), 0);
    w.broken.set(false);
    assert_eq!(w.frame((400, 200)), [0, 255, 0, 255]);

    // A picture that leaves its window is freed without another frame.
    rest(Instant::now() + KEPT_FOR);
    w.draw(&RenderFrame::new(), (400, 200));
    assert_eq!(pending_reclaims(), 1);
    rest(Instant::now());

    // An export leaves nothing, and its tiles are of 2048 pixels at most.
    let export = |w: &Window| {
        let image = Rc::new(Cell::new(None));
        let given = image.clone();
        let asked = GpuExport::new(4096, 2048);
        w.view.export(asked, move |i| given.set(Some(i)));
        image
    };
    let image = export(w);
    if let Some(shared) = memory(&device, "gpu_scratch") {
        assert!((80 * MIB..160 * MIB).contains(&shared), "{shared} bytes");
    }
    rest(Instant::now() + KEPT_FOR);
    let green = image.take().unwrap().unwrap();
    assert!(
        green
            .rgba
            .as_chunks()
            .0
            .iter()
            .all(|p| *p == [0, 255, 0, 255])
    );
    for name in ["gpu_view_export", "gpu_scratch", "gpu_view_read_back"] {
        let left = memory(&device, name);
        assert!(matches!(left, None | Some(0)), "{left:?} bytes of {name}");
    }

    // On a lost device nothing is kept, for however short a time: an answer to a
    // renderer never comes, and there is no image.
    let w = &mut others[0];
    w.unread_frame(FULL_HD);
    let on_its_way = export(w);
    let heard = w.answers.get();
    assert_eq!(Rc::strong_count(&w.answers), 3, "one answer is on its way");
    assert_eq!(kept_scratches(), 4);
    health.report_lost("the test says so");
    let too_late = export(w);
    release_lost(Instant::now());
    assert_eq!(kept_scratches(), 0);
    assert_eq!(Rc::strong_count(&w.answers), 2);
    for image in [&on_its_way, &too_late] {
        assert!(image.take().is_none(), "no answer while GPUs are let go of");
    }
    assert!(next_gpu_turn(Instant::now()).is_some());
    gpu_turn(Instant::now());
    for image in [&on_its_way, &too_late] {
        assert!(image.take().unwrap().unwrap_err().contains("lost"));
    }
    assert_eq!(w.answers.get(), heard);
    assert_eq!(next_gpu_turn(Instant::now()), None);

    // The application still has its sheets, and nothing of them is on the GPU.
    device_lost(&w.device);
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    assert!(matches!(memory(&device, "gpu_canvas"), None | Some(0)));
    assert!(format!("{:?}", w.sheet).contains("stale: true"));
    let again = export(w);
    gpu_turn(Instant::now());
    assert!(again.take().unwrap().unwrap_err().contains("no picture"));
}
