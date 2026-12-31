// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! When a [`GpuView`] draws, what it shows, and what a failure costs.
//!
//! Each test returns early without an adapter unless
//! `TEKSILO_TEST_REQUIRE_ADAPTER` insists on one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use teksilo_canvas::wake::{CountingWaker, RedrawWaker};
use teksilo_canvas::{Canvas, Rect, SizeProposal};
use teksilo_core::{
    BindingLevel, BuildContext, LayoutContext, LayoutResponse, PaintContext, Signal, Widget,
    WidgetId, WidgetPlacement, WidgetTree,
};
use teksilo_gpu::{
    GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuTarget, GpuView, GpuViewHandle, Next, wgpu,
};
use teksilo_render::Renderer;
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};

const W: u32 = 80;
const H: u32 = 60;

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

#[derive(Default)]
struct Script {
    shader: Cell<&'static str>,
    next: RefCell<Vec<Next>>,
    setups: Cell<u32>,
    /// How many sets of resources are alive.
    held: Cell<u32>,
    sizes: RefCell<Vec<(u32, u32)>>,
    panic: Cell<bool>,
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

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Held {
        let script = self.script.clone();
        script.setups.set(script.setups.get() + 1);
        script.held.set(script.held.get() + 1);
        Held {
            target: gpu.target,
            script,
        }
    }

    fn render(&mut self, held: &mut Held, frame: &mut GpuFrame<'_>) -> Next {
        let target = held.target;
        self.script.sizes.borrow_mut().push(frame.size());
        if self.script.panic.get() {
            panic!("the model is broken");
        }
        let device = frame.device().clone();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(self.script.shader.get().into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
                targets: &[Some(target.color.into())],
            }),
            primitive: Default::default(),
            depth_stencil: target.depth.map(|format| wgpu::DepthStencilState {
                format,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: target.samples,
                ..Default::default()
            },
            multiview_mask: None,
            cache: None,
        });
        let mut pass = frame.begin(wgpu::Color::BLACK);
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..2);
        drop(pass);
        let mut next = self.script.next.borrow_mut();
        if next.is_empty() {
            Next::Idle
        } else {
            next.remove(0)
        }
    }
}

/// A view under a caret-like square that repaints alone, both over the whole
/// root.
struct Root {
    view: Option<GpuView>,
    shown: Signal<bool>,
    blink: Signal<bool>,
    children: Vec<WidgetId>,
}

impl std::fmt::Debug for Root {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Root")
    }
}

impl Widget for Root {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        if let Some(view) = self.view.take() {
            let view = ctx.add(view);
            ctx.visible_when(view, self.shown.clone());
            self.children = vec![view, ctx.add(Blink(self.blink.clone()))];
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

#[derive(Debug)]
struct Blink(Signal<bool>);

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
        if self.0.get() {
            canvas.fill_rect(
                Rect::new(38.0, 28.0, 4.0, 4.0),
                teksilo_tokens::Color::WHITE,
            );
        }
    }
}

struct Window {
    tree: WidgetTree,
    renderer: Renderer,
    device: wgpu::Device,
    queue: wgpu::Queue,
    waker: Arc<CountingWaker>,
    script: Rc<Script>,
    view: GpuViewHandle,
    shown: Signal<bool>,
    blink: Signal<bool>,
}

impl Window {
    fn open(configure: impl FnOnce(GpuView) -> GpuView) -> Option<Self> {
        let (renderer, device, queue) = pollster::block_on(require_test_renderer("gpu_view"))?;
        let script = Rc::new(Script::default());
        script.shader.set(CROSSED);
        let view = configure(
            GpuView::new(Crossed {
                script: script.clone(),
            })
            .label("Crossed triangles")
            .depth(wgpu::TextureFormat::Depth32Float)
            .samples(4),
        );
        let handle = view.handle();
        let (shown, blink) = (Signal::new(true), Signal::new(false));
        let waker = Arc::new(CountingWaker::new());
        let mut tree = WidgetTree::new();
        tree.set_redraw_waker(Some(waker.clone() as Arc<dyn RedrawWaker>));
        tree.add(Root {
            view: Some(view),
            shown: shown.clone(),
            blink: blink.clone(),
            children: vec![],
        });
        Some(Self {
            tree,
            renderer,
            device,
            queue,
            waker,
            script,
            view: handle,
            shown,
            blink,
        })
    }

    /// One frame of the window, as pixels.
    fn frame_at(&mut self, width: u32, height: u32) -> Vec<u8> {
        self.tree
            .layout(SizeProposal::exact(width as f32, height as f32));
        let frame = self.tree.render();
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
            1.0,
            width,
            height,
            [0.0; 4],
        );
        let error = pollster::block_on(scope.pop());
        assert!(error.is_none(), "the window's own pass: {error:?}");
        read_texture_rgba(&self.device, &self.queue, &texture, width, height)
    }

    fn frame(&mut self) -> Vec<u8> {
        self.frame_at(W, H)
    }

    /// Draw until nothing asks for another frame, as the event loop does.
    fn settle(&mut self) {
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

fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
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
