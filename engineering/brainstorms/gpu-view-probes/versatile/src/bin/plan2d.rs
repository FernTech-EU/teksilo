// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A plan drawn on the GPU under a transparent SceneView that shares its pan and zoom.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
use teksilo_canvas::{Point, Rect, SizeProposal};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_core::*;
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};
use teksilo_scene::{RectItem, Scene, SceneModel, SceneView};
use teksilo_tokens::{Color, PointerKind};
use teksilo_widgets::primitives::ZStack;
use wgpu::util::DeviceExt;
const W: u32 = 800;
const H: u32 = 600;
const WGSL: &str = "
struct G { pan: vec2f, zoom: f32, n: f32, size: vec2f, pad: vec2f }
@group(0) @binding(0) var<uniform> g: G;
@vertex fn v(@builtin(vertex_index) i: u32, @location(0) r: vec4f) -> @builtin(position) vec4f {
  let q = vec2f(f32(i & 1u), f32(i >> 1u));
  let p = (r.xy + q * r.zw) * g.zoom + g.pan;
  return vec4f(p.x / g.size.x * 2.0 - 1.0, 1.0 - p.y / g.size.y * 2.0, 0.0, 1.0);
}
@fragment fn f() -> @location(0) vec4f { return vec4f(0.0, 1.0, 0.0, 1.0); }";
#[derive(Clone)]
struct Cam {
    x: Signal<f32>,
    y: Signal<f32>,
    z: Signal<f32>,
}
struct Plan {
    cam: Cam,
    walls: Vec<[f32; 4]>,
}
struct Res {
    pipe: wgpu::RenderPipeline,
    uni: wgpu::Buffer,
    bind: wgpu::BindGroup,
    inst: wgpu::Buffer,
}
impl GpuRenderer for Plan {
    type Resources = Res;
    fn setup(&mut self, g: &GpuSetup<'_>) -> Res {
        let d = g.device;
        let m = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &m,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 16,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &m,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(g.target.color.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: g.target.samples,
                ..Default::default()
            },
            multiview_mask: None,
            cache: None,
        });
        let uni = d.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uni.as_entire_binding(),
            }],
        });
        let inst = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&self.walls),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Res {
            pipe,
            uni,
            bind,
            inst,
        }
    }
    fn render(&mut self, r: &mut Res, f: &mut GpuFrame<'_>) -> Next {
        let (w, h) = f.size();
        let s = f.scale();
        f.queue().write_buffer(
            &r.uni,
            0,
            bytemuck::cast_slice(&[
                self.cam.x.get() * s,
                self.cam.y.get() * s,
                self.cam.z.get() * s,
                0.0,
                w as f32,
                h as f32,
                0.0,
                0.0,
            ]),
        );
        let mut p = f.begin(wgpu::Color::BLACK);
        p.set_pipeline(&r.pipe);
        p.set_bind_group(0, &r.bind, &[]);
        p.set_vertex_buffer(0, r.inst.slice(..));
        p.draw(0..4, 0..self.walls.len() as u32);
        Next::Idle
    }
}
fn main() {
    let (mut renderer, device, queue) =
        pollster::block_on(require_test_renderer("plan2d")).expect("an adapter");
    for walls in [1usize, 100_000] {
        let cam = Cam {
            x: Signal::new(0.0),
            y: Signal::new(0.0),
            z: Signal::new(1.0),
        };
        let mut all = vec![[100.0f32, 100.0, 200.0, 40.0]];
        all.extend((1..walls).map(|i| {
            [
                -5000.0 + (i % 400) as f32 * 10.0,
                -5000.0 + (i / 400) as f32 * 10.0,
                6.0,
                6.0,
            ]
        }));
        let view = GpuView::new(Plan {
            cam: cam.clone(),
            walls: all,
        })
        .label("Plan")
        .redraw_on(&cam.x)
        .redraw_on(&cam.y)
        .redraw_on(&cam.z);
        let handle = view.handle();
        let model = SceneModel::from_scene(Scene::new());
        let taps = Rc::new(RefCell::new(vec![]));
        let t = taps.clone();
        let scene = SceneView::with_model(model.clone())
            .view_state(
                cam.x.clone(),
                cam.y.clone(),
                cam.z.clone(),
                Signal::new(0.0),
            )
            .selection_mode(teksilo_scene::SceneSelectionMode::Multi)
            .drag_mode(teksilo_scene::DragMode::ScrollHandDrag);
        let scene: Box<dyn Widget> = if std::env::args().count() > 1 {
            Box::new(scene)
        } else {
            Box::new(scene.on_tap(move |e, _| t.borrow_mut().push(e.position)))
        };
        let mut tree = WidgetTree::new();
        let stack = tree.add(ZStack::new().child(view).child(scene));
        let size = SizeProposal::exact(W as f32, H as f32);
        let mut shot = |tree: &mut WidgetTree| {
            tree.layout(size);
            let fr = tree.render();
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: W,
                    height: H,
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
            renderer.render(
                &fr,
                &tex.create_view(&Default::default()),
                1.0,
                W,
                H,
                [0.0; 4],
            );
            let px = read_texture_rgba(&device, &queue, &tex, W, H);
            let (mut g, mut r) = (0, 0);
            for p in px.chunks(4) {
                if p[1] > 128 && p[0] < 128 {
                    g += 1
                }
                if p[0] > 128 && p[1] < 128 {
                    r += 1
                }
            }
            (g, r)
        };
        println!(
            "walls={walls}: seen through an empty scene (green, red)={:?}",
            shot(&mut tree)
        );
        if walls == 1 {
            let item = model.add_item(
                RectItem::new(Rect::new(0.0, 0.0, 200.0, 40.0))
                    .fill(Color::new(1.0, 0.0, 0.0, 1.0)),
                Point::new(100.0, 100.0),
            );
            println!(
                "  covered by an item of the same place: {:?}",
                shot(&mut tree)
            );
            let before = handle.renders();
            tree.pointer_down_button(Point::new(600.0, 400.0), event::PointerButton::Primary);
            for k in 1..=10 {
                tree.dispatch_event(event::WidgetEvent::pointer_move(Point::new(
                    600.0 + k as f32 * 4.1,
                    400.0 + k as f32 * 3.3,
                )));
                shot(&mut tree);
            }
            tree.pointer_up_button(Point::new(641.0, 433.0), event::PointerButton::Primary);
            println!(
                "  after a drag on empty space: pan=({:.2},{:.2}) {:?} renders +{}",
                cam.x.get(),
                cam.y.get(),
                shot(&mut tree),
                handle.renders() - before
            );
            for z in [1.37, 0.61, 2.9] {
                cam.z.set(z);
                println!("  zoom {z}: {:?}", shot(&mut tree));
            }
            cam.z.set(1.0);
            shot(&mut tree);
            model.remove(item);
            shot(&mut tree);
            tree.tap_with(PointerKind::Mouse, Point::new(500.0, 500.0));
            println!(
                "  tap on empty scene reaches the application: {:?}",
                taps.borrow()
            );
        }
        let mut v = vec![];
        let _ = stack;
        for i in 0..150 {
            cam.x.set(i as f32 * 1.3);
            let s = Instant::now();
            shot(&mut tree);
            v.push(s.elapsed().as_secs_f64() * 1e3);
        }
        v.sort_by(f64::total_cmp);
        println!(
            "  pan frame with pixels read back: p50={:.2} p99={:.2} ms",
            v[75], v[148]
        );
    }
}
