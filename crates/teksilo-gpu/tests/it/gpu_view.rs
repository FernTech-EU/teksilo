// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! When a [`GpuView`] draws, what it shows, and what a failure costs.
//!
//! Each test returns early without an adapter unless
//! `TEKSILO_TEST_REQUIRE_ADAPTER` insists on one.

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use teksilo_canvas::live_image::{LiveImageConsumer, LiveImageDraw, LiveImageSource};
use teksilo_canvas::wake::{CountingWaker, RedrawWaker};
use teksilo_canvas::{Canvas, Rect, SizeProposal, Transform2D};
use teksilo_core::{
    BindingLevel, BuildContext, LayoutContext, LayoutResponse, PaintContext, Signal, Widget,
    WidgetId, WidgetPlacement, WidgetTree,
};
use teksilo_gpu::{
    GpuCanvas, GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuTarget, GpuView,
    GpuViewHandle, Next, wgpu,
};
use teksilo_render::Renderer;
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};
use teksilo_text::SharedTypesetter;

pub const W: u32 = 80;
pub const H: u32 = 60;

/// Two full-screen triangles crossing in depth: red nearer on the left, blue
/// on the right.
const CROSSED: &str = "
struct V { @builtin(position) p: vec4f, @location(0) c: vec3f }
@vertex fn v(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
    let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    let first = n == 0u;
    let z = select(0.5 + q.x * 0.4, 0.5 - q.x * 0.4, first);
    return V(vec4f(q, z, 1.0), select(vec3f(0.0, 0.0, 1.0), vec3f(1.0, 0.0, 0.0), first));
}
@fragment fn f(i: V) -> @location(0) vec4f { return vec4f(i.c, 1.0); }";

/// A full-screen triangle, red, blue or white by instance.
const FILL: &str = "
struct V { @builtin(position) p: vec4f, @location(0) c: vec3f }
@vertex fn v(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
    let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return V(vec4f(q, 0.5, 1.0), vec3f(f32(n != 1u), f32(n == 2u), f32(n != 0u)));
}
@fragment fn f(i: V) -> @location(0) vec4f { return vec4f(i.c, 1.0); }";

pub type Draw = Box<dyn Fn(&mut GpuFrame<'_>, GpuTarget)>;

#[derive(Default)]
pub struct Script {
    /// Drawn after the crossed triangles.
    pub then: RefCell<Option<Draw>>,
    pub refuse: Cell<bool>,
    shader: Cell<&'static str>,
    pub next: RefCell<Vec<Next>>,
    pub setups: Cell<u32>,
    /// How many sets of resources are alive.
    held: Cell<u32>,
    pub sizes: RefCell<Vec<(u32, u32)>>,
    pub panic: Cell<bool>,
}

struct Crossed {
    script: Rc<Script>,
}

struct Held {
    target: GpuTarget,
    script: Rc<Script>,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.script.held.set(self.script.held.get() - 1);
    }
}

impl GpuRenderer for Crossed {
    type Resources = Held;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Held, Box<dyn Error>> {
        let script = self.script.clone();
        script.setups.set(script.setups.get() + 1);
        if script.refuse.get() {
            return Err("this GPU draws no triangles".into());
        }
        script.held.set(script.held.get() + 1);
        Ok(Held {
            target: gpu.target,
            script,
        })
    }

    fn render(&mut self, held: &mut Held, frame: &mut GpuFrame<'_>) -> Next {
        let target = held.target;
        self.script.sizes.borrow_mut().push(frame.size());
        if self.script.panic.get() {
            panic!("the model is broken");
        }
        let depth_stencil = target.depth.map(|format| wgpu::DepthStencilState {
            format,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
        });
        let pipeline = pipeline(
            frame.device(),
            self.script.shader.get(),
            target.color.into(),
            depth_stencil,
            target.samples,
        );
        let mut pass = frame.begin(wgpu::Color::BLACK);
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..2);
        drop(pass);
        if let Some(then) = &*self.script.then.borrow() {
            then(frame, target);
        }
        let mut next = self.script.next.borrow_mut();
        if next.is_empty() {
            Next::Idle
        } else {
            next.remove(0)
        }
    }
}

pub fn pipeline(
    device: &wgpu::Device,
    shader: &str,
    color: wgpu::ColorTargetState,
    depth_stencil: Option<wgpu::DepthStencilState>,
    samples: u32,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(shader.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(color)],
        }),
        primitive: Default::default(),
        depth_stencil,
        multisample: wgpu::MultisampleState {
            count: samples,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

/// Views under a caret-like square that repaints alone, all over the whole root.
struct Root {
    views: Vec<GpuView>,
    shown: Signal<bool>,
    blink: Signal<bool>,
    live: Live,
    zoom: f32,
    children: Vec<WidgetId>,
}

impl std::fmt::Debug for Root {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Root")
    }
}

impl Widget for Root {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        if self.children.is_empty() {
            for view in self.views.drain(..) {
                let view = ctx.add(view);
                ctx.visible_when(view, self.shown.clone());
                if self.zoom != 1.0 {
                    ctx.set_transform(view, Transform2D::scale(self.zoom, self.zoom));
                }
                self.children.push(view);
            }
            self.children
                .push(ctx.add(Blink(self.blink.clone(), self.live.clone())));
        }
        self.children.clone()
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _: SizeProposal,
        children: &mut [WidgetPlacement],
        _: &LayoutContext,
    ) {
        for child in children {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }

    fn children(&self) -> Vec<WidgetId> {
        self.children.clone()
    }
}

/// A live picture the window shows in its corner, if any.
type Live = Rc<RefCell<Option<LiveImageConsumer>>>;

#[derive(Debug)]
struct Blink(Signal<bool>, Live);

impl Widget for Blink {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let id = ctx.self_id();
        self.0
            .bind_to(id, ctx.binding_registry(), BindingLevel::RepaintOnly);
        vec![]
    }

    fn layout_response(&self, proposal: SizeProposal, _: &LayoutContext) -> LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn paint(&self, _: Rect, canvas: &mut Canvas, _: &PaintContext) {
        if let Some(live) = &*self.1.borrow() {
            let corner = Rect::new(0.0, H as f32 - 8.0, 8.0, 8.0);
            canvas.draw_live_image(live, &LiveImageDraw::new(corner, corner));
        }
        if self.0.get() {
            canvas.fill_rect(
                Rect::new(38.0, 28.0, 4.0, 4.0),
                teksilo_tokens::Color::WHITE,
            );
        }
    }
}

pub struct Window {
    pub tree: WidgetTree,
    pub renderer: Renderer,
    /// With the version of the atlas the renderer has.
    text: Option<(SharedTypesetter, u64)>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub waker: Arc<CountingWaker>,
    pub script: Rc<Script>,
    /// The first view.
    pub view: GpuViewHandle,
    pub shown: Signal<bool>,
    pub blink: Signal<bool>,
    /// Device pixels per logical point.
    pub scale: f32,
    live: Live,
}

impl Window {
    pub fn open(configure: impl FnOnce(GpuView) -> GpuView) -> Option<Self> {
        let script = Rc::new(Script::default());
        script.shader.set(CROSSED);
        let view = configure(
            GpuView::new(Crossed {
                script: script.clone(),
            })
            .label("Crossed triangles")
            .depth(GpuDepth::Depth32Float)
            .samples(4),
        );
        let mut window = Self::around(vec![view])?;
        window.script = script;
        Some(window)
    }

    /// A window that draws text.
    pub fn with_text(view: GpuView, typesetter: &SharedTypesetter, zoom: f32) -> Option<Self> {
        let mut window = Self::zoomed(vec![view], zoom)?;
        window.tree = window.tree.with_text_backend(typesetter.as_text_backend());
        window.text = Some((typesetter.clone(), 0));
        Some(window)
    }

    /// Give the renderer the glyphs of the last paint, and tell whether older
    /// ones are gone.
    fn sync_glyphs(&mut self) -> bool {
        let Some((typesetter, seen)) = &mut self.text else {
            return false;
        };
        let atlas = typesetter.bridge().borrow_mut().atlas_info(*seen);
        if atlas.version != *seen && atlas.width > 0 {
            self.renderer
                .upload_atlas(atlas.width, atlas.height, &atlas.pixels);
            *seen = atlas.version;
        }
        atlas.glyphs_evicted
    }

    /// Show `source` in the corner.
    pub fn show_live(&self, source: &LiveImageSource) {
        let consumer = source.attach(None);
        let _ = consumer.take_geometry();
        consumer.record_layout_meta(source.meta());
        *self.live.borrow_mut() = Some(consumer);
        self.blink.set(true);
    }

    pub fn around(views: Vec<GpuView>) -> Option<Self> {
        Self::zoomed(views, 1.0)
    }

    pub fn zoomed(views: Vec<GpuView>, zoom: f32) -> Option<Self> {
        let (renderer, device, queue) = pollster::block_on(require_test_renderer("gpu_view"))?;
        let handle = views[0].handle();
        let (shown, blink) = (Signal::new(true), Signal::new(false));
        let live = Live::default();
        let waker = Arc::new(CountingWaker::new());
        let mut tree = WidgetTree::new();
        tree.set_redraw_waker(Some(waker.clone() as Arc<dyn RedrawWaker>));
        tree.add(Root {
            views,
            shown: shown.clone(),
            blink: blink.clone(),
            live: live.clone(),
            zoom,
            children: vec![],
        });
        Some(Self {
            tree,
            renderer,
            text: None,
            device,
            queue,
            waker,
            script: Rc::default(),
            view: handle,
            shown,
            blink,
            scale: 1.0,
            live,
        })
    }

    /// One frame of the window, as pixels.
    pub fn frame_at(&mut self, width: u32, height: u32) -> Vec<u8> {
        self.tree
            .layout(SizeProposal::exact(width as f32, height as f32));
        let mut frame = self.tree.render();
        // As `teksilo-app` does it: paint everything again, and only then draw.
        if self.sync_glyphs() {
            let (typesetter, _) = self.text.as_ref().unwrap();
            typesetter.bridge().borrow_mut().invalidate_cache();
            self.tree.invalidate_all_paints();
            drop(frame);
            frame = self.tree.render();
            assert!(!self.sync_glyphs(), "evicted again");
        }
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
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.renderer.render(
            &frame,
            &texture.create_view(&Default::default()),
            self.scale,
            width,
            height,
            [0.0; 4],
        );
        let error = pollster::block_on(scope.pop());
        assert!(error.is_none(), "the window's own pass: {error:?}");
        read_texture_rgba(&self.device, &self.queue, &texture, width, height)
    }

    pub fn frame(&mut self) -> Vec<u8> {
        self.frame_at(W, H)
    }

    /// Draw until nothing asks for another frame, as the event loop does.
    pub fn settle(&mut self) {
        for _ in 0..50 {
            let before = self.waker.count();
            self.frame();
            if self.waker.count() == before {
                return;
            }
        }
        panic!("the window never comes to rest");
    }
}

pub fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let at = ((y * W + x) * 4) as usize;
    pixels[at..at + 4].try_into().unwrap()
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

#[test]
fn it_draws_with_depth_under_the_widgets_after_it() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.blink.set(true);
    let pixels = w.frame();
    assert_eq!(pixel(&pixels, 2, 30), RED);
    assert_eq!(pixel(&pixels, W - 3, 30), BLUE);
    assert_eq!(pixel(&pixels, 39, 29), WHITE);
    assert_eq!(*w.script.sizes.borrow(), [(W, H)]);
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn repainting_the_interface_does_not_run_it() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    for i in 0..40 {
        w.blink.set(i % 2 == 0);
        let pixels = w.frame();
        assert_eq!(pixel(&pixels, 39, 29) == WHITE, i % 2 == 0);
        assert_eq!(pixel(&pixels, 2, 30), RED);
    }
    assert_eq!(w.view.renders(), 1);
}

#[test]
fn several_changes_before_a_frame_are_one_wake_and_one_render() {
    let camera = Signal::new(0.0_f32);
    let Some(mut w) = Window::open(|v| v.redraw_on(&camera)) else {
        return;
    };
    w.settle();
    let wakes = w.waker.count();
    for i in 1..=3 {
        camera.set(i as f32);
    }
    assert_eq!(w.waker.count(), wakes + 1);
    w.settle();
    assert_eq!(w.view.renders(), 2);
}

#[test]
fn hidden_it_neither_runs_nor_wakes_the_window_and_catches_up_when_shown() {
    let camera = Signal::new(0.0_f32);
    let Some(mut w) = Window::open(|v| v.redraw_on(&camera)) else {
        return;
    };
    w.settle();
    w.shown.set(false);
    w.settle();
    let wakes = w.waker.count();
    for i in 1..=10 {
        camera.set(i as f32);
        w.frame();
    }
    assert_eq!((w.waker.count(), w.view.renders()), (wakes, 1));
    w.shown.set(true);
    let pixels = w.frame();
    assert_eq!(pixel(&pixels, 2, 30), RED);
    assert_eq!(w.view.renders(), 2);
}

#[test]
fn an_animation_runs_every_frame_until_it_ends() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    *w.script.next.borrow_mut() = vec![Next::NextFrame; 5];
    w.settle();
    assert_eq!(w.view.renders(), 6);
}

#[test]
fn a_moment_in_the_future_wakes_the_window_then_and_not_before() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let at = Instant::now() + Duration::from_millis(80);
    *w.script.next.borrow_mut() = vec![Next::At(at)];
    w.settle();
    assert_eq!(w.view.renders(), 1);
    assert_eq!(w.tree.wake_at_handle().get(), Some(at));
    std::thread::sleep(at.saturating_duration_since(Instant::now()));
    w.settle();
    assert_eq!(w.view.renders(), 2);
}

#[test]
fn a_new_size_is_drawn_in_the_frame_that_has_it() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    w.frame_at(120, 90);
    assert_eq!(*w.script.sizes.borrow(), [(W, H), (120, 90)]);
    assert_eq!(w.script.setups.get(), 1);
}

#[test]
fn a_shader_that_fails_keeps_the_last_picture_and_is_not_tried_every_frame() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    w.script.shader.set("@vertex fn v() -> nonsense {}");
    w.view.redraw().request();
    w.settle();
    let status = w.view.status().get();
    assert!(matches!(status, GpuStatus::Failed(_)), "{status:?}");
    for _ in 0..5 {
        w.blink.set(!w.blink.get());
        assert_eq!(pixel(&w.frame(), 2, 30), RED);
    }
    assert_eq!(w.view.renders(), 2);

    w.script.shader.set(CROSSED);
    w.view.redraw().request();
    w.settle();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
    assert_eq!(w.script.setups.get(), 2, "set up again after a failure");
}

#[test]
fn a_panic_is_a_failure_of_the_view_alone() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.script.panic.set(true);
    w.blink.set(true);
    let pixels = w.frame();
    assert_eq!(pixel(&pixels, 39, 29), WHITE);
    assert_eq!(
        w.view.status().get(),
        GpuStatus::Failed("the model is broken".into())
    );
    w.settle();
    assert_eq!(w.view.renders(), 1);
}

#[test]
fn a_lost_device_leaves_nothing_on_it_and_the_view_draws_on_the_next() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    assert_eq!((w.script.setups.get(), w.script.held.get()), (1, 1));

    // Every window on the device tells every view of the process: once is a
    // loss, the rest is news of the same one.
    let wakes = w.waker.count();
    teksilo_render::gpu_content::device_lost(&w.device);
    teksilo_render::gpu_content::device_lost(&w.device);
    assert_eq!(w.script.held.get(), 0, "dropped before another is opened");
    assert_eq!(w.view.status().get(), GpuStatus::Preparing);
    assert!(
        w.waker.count() > wakes,
        "the window is asked to draw it again"
    );

    assert_eq!(pixel(&w.frame(), 2, 30), RED);
    assert_eq!((w.script.setups.get(), w.script.held.get()), (2, 1));
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn a_view_that_loses_every_device_is_not_run_again_until_it_is_asked_to() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    teksilo_render::gpu_content::device_lost(&w.device);
    w.settle();
    teksilo_render::gpu_content::device_lost(&w.device);
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    for _ in 0..3 {
        w.blink.set(!w.blink.get());
        w.frame();
    }
    assert_eq!((w.view.renders(), w.script.held.get()), (2, 0));

    w.view.redraw().request();
    assert_eq!(pixel(&w.frame(), 2, 30), RED);
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn a_failed_view_lets_go_of_its_resources() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    w.script.panic.set(true);
    w.view.redraw().request();
    w.settle();
    assert_eq!(w.script.held.get(), 0);
}

#[test]
fn a_request_from_another_thread_is_drawn() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    let redraw = w.view.redraw();
    std::thread::spawn(move || redraw.request()).join().unwrap();
    w.settle();
    assert_eq!(w.view.renders(), 2);
}

#[test]
fn a_refused_setup_says_why_and_is_tried_again_only_when_asked() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.script.refuse.set(true);
    w.blink.set(true);
    assert_eq!(pixel(&w.frame(), 39, 29), WHITE);
    let refused = GpuStatus::Failed("this GPU draws no triangles".into());
    assert_eq!(w.view.status().get(), refused);
    for _ in 0..20 {
        w.blink.set(!w.blink.get());
        w.frame();
    }
    w.frame_at(120, 90);
    assert_eq!(w.script.setups.get(), 1);
    for tries in 2..=4 {
        w.view.redraw().request();
        w.settle();
        assert_eq!(w.script.setups.get(), tries);
    }
    assert_eq!((w.view.renders(), w.script.held.get()), (0, 0));

    w.script.refuse.set(false);
    w.view.redraw().request();
    assert_eq!(pixel(&w.frame(), 2, 30), RED);
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn a_refused_setup_is_tried_again_after_a_lost_gpu() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.script.refuse.set(true);
    w.settle();
    teksilo_render::gpu_content::device_lost(&w.device);
    w.settle();
    assert_eq!(w.script.setups.get(), 2, "the next GPU may do");
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    w.frame_at(120, 90);
    assert_eq!(w.script.setups.get(), 2);
}

/// A sheet drawn again because the theme, the scale or the window's focus
/// changed is not a request, nor is another size.
#[test]
fn a_view_that_waits_for_a_request_is_not_run_for_its_sheet_nor_its_size() {
    let ink = Signal::new(0u32);
    let sheet = GpuCanvas::new(8.0, 8.0, |_, _| {}).redraw_on(&ink);
    let Some(mut w) = Window::open(|v| v.canvas(&sheet)) else {
        return;
    };
    let change = |w: &mut Window| {
        ink.set(ink.get() + 1);
        w.settle();
        w.frame_at(100 + ink.get(), 90);
    };
    w.script.refuse.set(true);
    w.settle();
    change(&mut w);
    change(&mut w);
    assert_eq!(w.script.setups.get(), 1);

    w.script.refuse.set(false);
    w.view.redraw().request();
    w.settle();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
    let renders = w.view.renders();
    change(&mut w);
    assert!(w.view.renders() > renders, "it waits no longer");

    teksilo_render::gpu_content::device_lost(&w.device);
    w.settle();
    teksilo_render::gpu_content::device_lost(&w.device);
    let setups = w.script.setups.get();
    change(&mut w);
    assert_eq!(w.script.setups.get(), setups);
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    w.view.redraw().request();
    w.settle();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn a_stencil_masks_within_the_pass_and_starts_at_zero() {
    let Some(mut w) = Window::open(|v| v.depth(GpuDepth::Depth24PlusStencil8)) else {
        return;
    };
    *w.script.then.borrow_mut() = Some(Box::new(|frame, target| {
        let fill = |compare, pass_op, write_mask| {
            let face = wgpu::StencilFaceState {
                compare,
                pass_op,
                ..Default::default()
            };
            let mut color = wgpu::ColorTargetState::from(target.color);
            color.write_mask = write_mask;
            let depth_stencil = wgpu::DepthStencilState {
                format: target.depth.unwrap(),
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState {
                    front: face,
                    back: face,
                    read_mask: 0xff,
                    write_mask: 0xff,
                },
                bias: Default::default(),
            };
            pipeline(
                frame.device(),
                FILL,
                color,
                Some(depth_stencil),
                target.samples,
            )
        };
        use wgpu::{ColorWrites, CompareFunction, StencilOperation};
        let mask = fill(
            CompareFunction::Always,
            StencilOperation::Replace,
            ColorWrites::empty(),
        );
        let inside = fill(
            CompareFunction::Equal,
            StencilOperation::Keep,
            ColorWrites::ALL,
        );
        let mut pass = frame.begin(wgpu::Color::BLACK);
        pass.set_pipeline(&mask);
        pass.set_stencil_reference(1);
        pass.set_scissor_rect(0, 0, W / 2, H);
        pass.draw(0..3, 0..1);
        pass.set_scissor_rect(0, 0, W, H);
        pass.set_pipeline(&inside);
        pass.draw(0..3, 2..3);
        pass.set_stencil_reference(0);
        pass.draw(0..3, 1..2);
    }));
    for _ in 0..2 {
        w.view.redraw().request();
        let pixels = w.frame();
        assert_eq!(w.view.status().get(), GpuStatus::Ready);
        assert_eq!(pixel(&pixels, 2, 30), WHITE);
        assert_eq!(pixel(&pixels, W - 3, 30), BLUE);
    }
}

#[test]
fn a_pass_of_the_renderers_own_goes_over_the_picture() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    *w.script.then.borrow_mut() = Some(Box::new(|frame, target| {
        let fill = pipeline(frame.device(), FILL, target.color.into(), None, 1);
        let (view, [x, y, width, height]) = (frame.color_view(), frame.viewport());
        assert_eq!([x, y, width, height], [0.0, 0.0, W as f32, H as f32]);
        let mut pass = frame
            .encoder()
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        pass.set_viewport(x, y, width, height, 0.0, 1.0);
        pass.set_scissor_rect(0, 0, W, 10);
        pass.set_pipeline(&fill);
        pass.draw(0..3, 2..3);
    }));
    let pixels = w.frame();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
    assert_eq!(pixel(&pixels, 2, 5), WHITE);
    assert_eq!(pixel(&pixels, 2, 30), RED);
    assert_eq!(pixel(&pixels, W - 3, 30), BLUE);
}

#[test]
fn a_renderer_copies_into_the_picture() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    *w.script.then.borrow_mut() = Some(Box::new(|frame, target| {
        let size = wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        };
        let stamp = frame.device().create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: target.color,
            usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(16),
            rows_per_image: None,
        };
        frame
            .queue()
            .write_texture(stamp.as_image_copy(), &[255; 64], layout, size);
        let picture = frame.color_view().texture();
        let mut to = picture.as_image_copy();
        to.origin = wgpu::Origin3d { x: 10, y: 20, z: 0 };
        frame
            .encoder()
            .copy_texture_to_texture(stamp.as_image_copy(), to, size);
    }));
    let pixels = w.frame();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
    assert_eq!(pixel(&pixels, 12, 22), WHITE);
    assert_eq!(pixel(&pixels, 15, 22), RED);
}

/// Has nothing to draw.
struct Nothing;

impl GpuRenderer for Nothing {
    type Resources = ();

    fn setup(&mut self, _: &GpuSetup<'_>) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn render(&mut self, _: &mut (), _: &mut GpuFrame<'_>) -> Next {
        Next::Idle
    }
}

#[test]
fn a_label_that_changes_is_heard_and_a_decorative_view_has_none() {
    let label = Signal::new("Day".to_string());
    let mut tree = WidgetTree::new();
    let id = tree.add(GpuView::new(Nothing).label(label.clone()));
    tree.layout(SizeProposal::exact(40.0, 40.0));
    let named = |tree: &mut WidgetTree| {
        let id = teksilo_core::accessibility::widget_id_to_node_id(id);
        let update = tree.sync_accessibility();
        let (_, node) = update.nodes.iter().find(|(n, _)| *n == id).unwrap();
        node.label().map(str::to_string)
    };
    assert_eq!(named(&mut tree).as_deref(), Some("Day"));
    label.set("Night".into());
    tree.layout(SizeProposal::exact(40.0, 40.0));
    assert_eq!(named(&mut tree).as_deref(), Some("Night"));

    let mut tree = WidgetTree::new();
    let id = tree.add(GpuView::new(Nothing).a11y_hidden());
    tree.layout(SizeProposal::exact(40.0, 40.0));
    let id = teksilo_core::accessibility::widget_id_to_node_id(id);
    let update = tree.sync_accessibility();
    assert!(
        update
            .nodes
            .iter()
            .all(|(n, node)| *n != id || node.is_hidden())
    );
}
