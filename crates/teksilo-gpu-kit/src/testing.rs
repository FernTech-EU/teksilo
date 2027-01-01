// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A window without a screen, for the tests of an application that draws in a
//! [`GpuView`](teksilo_gpu::GpuView). Behind the feature `testing`: name it in
//! `[dev-dependencies]` only.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use teksilo_canvas::SizeProposal;
use teksilo_core::WidgetTree;
use teksilo_core::accesskit::TreeUpdate;
use teksilo_core::event_source::TreeAppContext;
use teksilo_core::styles::Theme;
use teksilo_core::widget::Widget;
use teksilo_core::window::NoopWindowOps;
use teksilo_gpu::wgpu;
use teksilo_render::Renderer;
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};
use teksilo_text::SharedTypesetter;

/// A window of one logical point per pixel, unless it is given another
/// [`scale`](Self::set_scale), with real text and a simulated
/// clock.
///
/// Its [`tree`](Self::tree) has the methods that play the user: `press_key`,
/// `pointer_down_button`, `touch_down`, `pinch`, `advance_time` and the like.
/// Call [`frame`](Self::frame) after them.
pub struct Window {
    /// What is in it.
    pub tree: WidgetTree,
    size: (u32, u32),
    typesetter: SharedTypesetter,
    gpu: Option<Gpu>,
}

struct Gpu {
    renderer: Renderer,
    device: wgpu::Device,
    queue: wgpu::Queue,
    target: wgpu::Texture,
    atlas: u64,
}

impl Window {
    /// Open it on `content`, and draw nothing: a `GpuView` in it never renders.
    pub fn without_gpu(content: impl Widget, theme: Theme, size: (u32, u32)) -> Self {
        Self::open(content, theme, size, None)
    }

    /// Open it on `content` and draw it for real. `None` on a machine without a
    /// GPU: return from the test there. With the environment variable
    /// `TEKSILO_TEST_REQUIRE_ADAPTER` it panics instead.
    pub fn with_gpu(content: impl Widget, theme: Theme, size: (u32, u32)) -> Option<Self> {
        let (renderer, device, queue) =
            pollster::block_on(require_test_renderer("teksilo_gpu_kit"))?;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("window"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let gpu = Gpu {
            renderer,
            device,
            queue,
            target,
            atlas: 0,
        };
        Some(Self::open(content, theme, size, Some(gpu)))
    }

    fn open(content: impl Widget, theme: Theme, size: (u32, u32), gpu: Option<Gpu>) -> Self {
        let typesetter = SharedTypesetter::new_with_default_font();
        let mut tree = WidgetTree::new()
            .with_theme(theme)
            .with_text_backend(typesetter.as_text_backend());
        // A text editor asks for it, as it does in the event loop.
        let mut state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        let text = Box::new(typesetter.clone());
        state.insert(TypeId::of::<SharedTypesetter>(), text);
        tree.set_app_context(Rc::new(TreeAppContext::empty().with_app_state(state)));
        tree.add(content);
        // The simulated clock from the start, never the real one.
        tree.advance_time(Duration::from_millis(1));
        let mut window = Self {
            tree,
            size,
            typesetter,
            gpu,
        };
        window.settle();
        window
    }

    /// Go to a screen of this many pixels per logical point. The window keeps
    /// its pixels: at 2 it has half as many points each way.
    pub fn set_scale(&mut self, scale: f32) {
        self.tree.set_device_scale_factor(scale);
    }

    /// One frame, and what a screen reader is told of it.
    pub fn frame(&mut self) -> TreeUpdate {
        self.draw();
        self.tree.sync_accessibility()
    }

    /// One frame, and how long it holds the thread of a window: to measure, in
    /// a release build. It then waits for the GPU, so that one frame is not in
    /// the time of the next.
    pub fn timed_frame(&mut self) -> Duration {
        let began = Instant::now();
        self.draw();
        self.tree.refresh_accessibility();
        let took = began.elapsed();
        if let Some(gpu) = &self.gpu {
            let done = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            done.expect("the GPU answers");
        }
        took
    }

    fn draw(&mut self) {
        let (width, height) = self.size;
        let scale = self.tree.device_scale_factor();
        let [across, down] = [width, height].map(|side| side as f32 / scale);
        self.tree.layout(SizeProposal::exact(across, down));
        self.tree.run_mount_actions(&mut NoopWindowOps);
        let frame = self.tree.render();
        if let Some(gpu) = &mut self.gpu {
            let atlas = self.typesetter.bridge().borrow_mut().atlas_info(gpu.atlas);
            if !atlas.pixels.is_empty() {
                gpu.renderer
                    .upload_atlas(atlas.width, atlas.height, &atlas.pixels);
                gpu.atlas = atlas.version;
            }
            let target = gpu.target.create_view(&Default::default());
            gpu.renderer
                .render(&frame, &target, scale, width, height, [0.0; 4]);
        }
    }

    /// Frames until what is under way is over, as an animated move of the
    /// camera: two seconds of the simulated clock.
    pub fn settle(&mut self) -> TreeUpdate {
        for _ in 0..4 {
            self.frame();
            self.tree.advance_time(Duration::from_millis(500));
        }
        self.frame()
    }

    /// A turn of the event loop that gives what was asked of the GPU, as
    /// [`GpuFrame::read_back`](teksilo_gpu::GpuFrame::read_back), when it is
    /// there: call it until it is.
    pub fn turn(&mut self) {
        teksilo_render::gpu_reclaim::gpu_turn(Instant::now());
    }

    /// What the window shows, after one more frame. Panics in a window without
    /// a GPU.
    pub fn pixels(&mut self) -> Pixels {
        self.frame();
        let gpu = self.gpu.as_ref().expect("a window with a GPU");
        let (width, height) = self.size;
        Pixels {
            rgba: read_texture_rgba(&gpu.device, &gpu.queue, &gpu.target, width, height),
            width,
        }
    }
}

/// A picture of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    rgba: Vec<u8>,
    width: u32,
}

impl Pixels {
    /// The red, green and blue of a pixel.
    pub fn at(&self, x: u32, y: u32) -> [u8; 3] {
        assert!(x < self.width, "{x} is out of the window");
        let at = (y * self.width + x) as usize * 4;
        [self.rgba[at], self.rgba[at + 1], self.rgba[at + 2]]
    }
}
