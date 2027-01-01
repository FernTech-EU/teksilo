// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A box with its edges and a ground grid, drawn by the probe's units inside
//! an ordinary `GpuRenderer`, through a real `GpuView` in a headless window.
//!
//! What it settles: the units need nothing from `teksilo-gpu` that it does
//! not already give, an application's glam vectors go in without the probe
//! naming glam, the picture is drawn once and not again for a repaint, and a
//! new version of the model is one upload.

use std::cell::Cell;
use std::rc::Rc;

use glam::Vec3;
use gpu_kit_probe::{Lines, Mesh, MeshVertex, Orbit, Stroke, ViewBinding, clear, linear};
use teksilo_canvas::SizeProposal;
use teksilo_core::presets::intui;
use teksilo_core::styles::Theme;
use teksilo_core::{Signal, WidgetTree};
use teksilo_gpu::{GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};

// ── The application: everything below this line is what a developer writes ──

/// The model: a box of a size, and whether its edges show.
#[derive(Clone)]
struct Document {
    size: Signal<f32>,
    camera: Signal<Orbit>,
    theme: Signal<Theme>,
    /// How many times the geometry was listed, for the test.
    listed: Rc<Cell<u32>>,
}

struct BoxRenderer(Document);

struct Resources {
    view: ViewBinding,
    faces: Mesh<u32>,
    lines: Lines<u32>,
}

impl GpuRenderer for BoxRenderer {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn std::error::Error>> {
        let view = ViewBinding::new(gpu.device, gpu.target);
        Ok(Resources {
            faces: Mesh::new(gpu.device, &view),
            lines: Lines::new(gpu.device, &view),
            view,
        })
    }

    fn render(&mut self, r: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let document = &self.0;
        let colors = document.theme.get().colors;
        let half = document.size.get();
        let version = half.to_bits();

        r.faces.sync(frame.device(), version, || {
            document.listed.set(document.listed.get() + 1);
            box_faces(half, linear(colors.accent))
        });
        r.lines.sync(frame.device(), version, |lines| {
            let edge = Stroke {
                color: linear(colors.text_primary),
                width: 2.0,
                on_top: true,
            };
            let grid = Stroke {
                color: linear(colors.divider_strong),
                width: 1.0,
                on_top: false,
            };
            // glam vectors, straight in.
            for i in -5..=5 {
                let at = i as f32 * 40.0;
                lines.segment(
                    Vec3::new(at, -200.0, -half),
                    Vec3::new(at, 200.0, -half),
                    grid,
                );
                lines.segment(
                    Vec3::new(-200.0, at, -half),
                    Vec3::new(200.0, at, -half),
                    grid,
                );
            }
            for z in [-half, half] {
                let ring = [
                    (-1.0, -1.0),
                    (1.0, -1.0),
                    (1.0, 1.0),
                    (-1.0, 1.0),
                    (-1.0, -1.0),
                ];
                lines.polyline(ring.map(|(x, y)| Vec3::new(x * half, y * half, z)), edge);
            }
        });

        let view = document.camera.get().view(frame.size(), frame.scale());
        let queue = frame.queue();
        let mut pass = frame.begin(clear(colors.surface_sunken));
        r.view.set(queue, &mut pass, &view);
        r.faces.draw(&mut pass);
        r.lines.draw(&mut pass);
        Next::Idle
    }
}

/// Six faces, two triangles each, facing outwards.
fn box_faces(half: f32, color: [f32; 4]) -> Vec<MeshVertex> {
    let color = color.map(|c| (c * 255.0).round() as u8);
    let mut out = Vec::new();
    for axis in 0..3 {
        for sign in [-1.0_f32, 1.0] {
            let mut normal = [0.0; 3];
            normal[axis] = sign;
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |a: f32, b: f32| {
                let mut p = [0.0; 3];
                p[axis] = sign * half;
                p[u] = a * half;
                p[v] = b * half * sign;
                MeshVertex {
                    position: p,
                    normal,
                    color,
                }
            };
            let quad = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            out.extend([quad[0], quad[1], quad[2], quad[0], quad[2], quad[3]]);
        }
    }
    out
}

// ── The headless window ──

const W: u32 = 320;
const H: u32 = 240;

fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let at = ((y * W + x) * 4) as usize;
    pixels[at..at + 4].try_into().unwrap()
}

#[test]
fn the_units_draw_inside_an_ordinary_renderer() {
    let Some((mut renderer, device, queue)) = pollster::block_on(require_test_renderer("kit"))
    else {
        eprintln!("no adapter: nothing checked");
        return;
    };
    println!("adapter: {:?}", device.adapter_info().name);
    let theme = intui::light();
    let document = Document {
        size: Signal::new(60.0),
        camera: Signal::new(Orbit {
            target: [0.0; 3],
            yaw: -0.9,
            pitch: 0.6,
            distance: 500.0,
        }),
        theme: Signal::new(theme.clone()),
        listed: Rc::default(),
    };
    let view = GpuView::new(BoxRenderer(document.clone()))
        .depth(GpuDepth::Depth32Float)
        .samples(4)
        .redraw_on(&document.size)
        .redraw_on(&document.camera)
        .redraw_on(&document.theme);
    let handle = view.handle();
    let mut tree = WidgetTree::new();
    tree.add(view);

    let mut frame = |tree: &mut WidgetTree| {
        tree.layout(SizeProposal::exact(W as f32, H as f32));
        let frame = tree.render();
        let texture = device.create_texture(&wgpu::TextureDescriptor {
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
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        renderer.render(
            &frame,
            &texture.create_view(&Default::default()),
            1.0,
            W,
            H,
            [0.0; 4],
        );
        let error = pollster::block_on(scope.pop());
        assert!(error.is_none(), "{error:?}");
        read_texture_rgba(&device, &queue, &texture, W, H)
    };

    let pixels = frame(&mut tree);
    let background = theme.colors.surface_sunken;
    let as_bytes =
        |c: teksilo_tokens::Color| [c.r(), c.g(), c.b()].map(|v| (v * 255.0).round() as u8);
    assert_eq!(
        pixel(&pixels, 4, 4)[..3],
        as_bytes(background),
        "the corner is the background"
    );
    let centre = pixel(&pixels, W / 2, H / 2);
    assert_ne!(
        centre[..3],
        as_bytes(background),
        "the box is in the middle"
    );
    // The accent is blue: lit, it stays bluer than it is red.
    assert!(
        centre[2] > centre[0],
        "the box has the accent's hue: {centre:?}"
    );
    let edge = as_bytes(theme.colors.text_primary);
    let edges = pixels.chunks_exact(4).filter(|p| p[..3] == edge).count();
    assert!(
        edges > 100,
        "the edges are drawn in the text color: {edges} pixels"
    );
    println!("pixels of the exact edge color: {edges}");

    // Nothing changed: nothing is drawn, nothing is listed.
    for _ in 0..5 {
        frame(&mut tree);
    }
    assert_eq!(handle.renders(), 1);
    assert_eq!(document.listed.get(), 1);

    // The camera moves: one picture, no upload.
    document.camera.set(Orbit {
        yaw: 0.3,
        ..document.camera.get()
    });
    frame(&mut tree);
    assert_eq!((handle.renders(), document.listed.get()), (2, 1));

    // The model changes: one picture, one upload.
    document.size.set(90.0);
    let larger = frame(&mut tree);
    assert_eq!((handle.renders(), document.listed.get()), (3, 2));
    let count = |p: &[u8]| {
        p.chunks_exact(4)
            .filter(|p| p[..3] != as_bytes(background))
            .count()
    };
    assert!(count(&larger) > count(&pixels));
}

#[test]
fn the_probe_camera_is_the_examples_camera() {
    use glam::Mat4;
    use glam::camera::rh::{proj::directx, view::look_at_mat4};
    let orbit = Orbit {
        target: [10.0, -20.0, 5.0],
        yaw: -0.9,
        pitch: 0.6,
        distance: 500.0,
    };
    let (sy, cy) = orbit.yaw.sin_cos();
    let (sp, cp) = orbit.pitch.sin_cos();
    let target = Vec3::new(10.0, -20.0, 5.0);
    let eye = target + orbit.distance * Vec3::new(cp * cy, cp * sy, sp);
    let up = Vec3::new(-sp * cy, -sp * sy, cp);
    let theirs =
        directx::perspective_infinite_reverse(0.6, 1.5, 1.0) * look_at_mat4(eye, target, up);
    let ours = Mat4::from_cols_array_2d(&orbit.clip_from_world(1.5));
    assert!(ours.abs_diff_eq(theirs, 1e-3), "{ours:?}\n{theirs:?}");
}
