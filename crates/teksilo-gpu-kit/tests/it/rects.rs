// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What `Rects` draws under the two flat cameras, and what a picture of ids
//! answers. They return early without an adapter.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use teksilo_canvas::Point;
use teksilo_core::presets::intui;
use teksilo_gpu::{GpuDepth, GpuStatus, wgpu};
use teksilo_gpu_kit::testing::{Pixels, Window};
use teksilo_gpu_kit::{
    Axis, Camera, IdPick, Look, Marks, Paint, Palette, PanZoom, RectList, Rects, Shader, Style,
    View,
};

use teksilo_tokens::Color;

use crate::support::*;

const BOX: Style = Style(0);

/// A point of the plane a pixel, from the corner of the picture.
fn plain() -> PanZoom {
    PanZoom::default()
}

fn drawn(
    camera: impl Camera + 'static,
    look: Look,
    marks: Marks,
    fill: impl Fn(&mut RectList) + 'static,
) -> Option<Pixels> {
    picture(Rects::new, move |view, rects, frame| {
        rects.sync((), |list| fill(list));
        rects.mark(marks);
        let palette = on_black(ACTIVE).style(BOX, look.clone());
        rects.draw(&mut view.begin(frame, &camera, &palette));
    })
}

fn blue(camera: impl Camera + 'static, fill: impl Fn(&mut RectList) + 'static) -> Option<Pixels> {
    drawn(camera, Look::new(BLUE), Marks::default(), fill)
}

#[test]
fn a_rectangle_covers_its_pixels_whichever_corner_is_first() {
    let Some(pixels) = blue(plain(), |list| {
        list.rect([10.0, 20.0], [40.0, 30.0], BOX);
        list.rect([90.0, 80.0], [60.0, 50.0], BOX);
    }) else {
        return;
    };
    let (bounds, count) = found(&pixels, is_blue);
    assert_eq!((bounds, count), (Some([10, 20, 89, 79]), 300 + 900));

    // By two axes, and far from where an `f32` counts.
    let far = 1.0e9;
    let mut axes = [Axis::new(far..=far * 2.0, 0.01), Axis::new(0.0..=9.0, 0.1)];
    axes[0].start += 5.0;
    let pixels = blue(axes, move |list| {
        list.origin([far, 0.0]);
        list.rect([5.1, 2.0], [5.4, 3.0], BOX);
    });
    let (bounds, count) = found(&pixels.unwrap(), is_blue);
    assert_eq!((bounds, count), (Some([10, 20, 39, 29]), 300));
}

/// Half a pixel of it is half its color, wherever that half is.
#[test]
fn a_rectangle_thinner_than_a_pixel_is_lighter() {
    let Some(pixels) = blue(plain(), |list| {
        list.rect([10.25, 0.0], [10.75, 100.0], BOX);
        list.rect([20.75, 0.0], [21.25, 100.0], BOX);
        list.rect([30.5, 0.0], [32.0, 100.0], BOX);
    }) else {
        return;
    };
    let light = |x| pixels.at(x, 50)[2];
    // Half the light is 188 in sRGB, and a quarter 137.
    for (x, expected) in [(10, 188), (20, 137), (21, 137), (30, 188), (31, 255)] {
        assert!(light(x).abs_diff(expected) < 3, "{x}: {}", light(x));
    }
    assert_eq!([9, 11, 19, 22, 29, 32].map(light), [0; 6]);
}

#[test]
fn a_style_rounds_the_corners() {
    let Some(pixels) = drawn(
        plain(),
        Look::new(BLUE).rounded(10.0),
        Marks::default(),
        |list| {
            list.rect([20.0, 20.0], [80.0, 60.0], BOX);
            // Not past half of its height.
            list.rect([20.0, 80.0], [80.0, 84.0], BOX);
        },
    ) else {
        return;
    };
    assert_eq!(pixels.at(21, 21), [0; 3]);
    assert_eq!(pixels.at(78, 58), [0; 3]);
    assert!(is_blue(pixels.at(50, 20)) && is_blue(pixels.at(20, 40)));
    assert!(is_blue(pixels.at(24, 24)));
    let (_, count) = found(&pixels, |[_, _, b]| b > 187);
    let expected = 60.0 * 40.0 - (4.0 - std::f32::consts::PI) * 100.0 + 236.0;
    assert!((count as f32 - expected).abs() < 12.0, "{count}");
}

/// Every size a style has is in logical points.
#[test]
fn a_screen_of_two_pixels_a_point_shows_it_all_twice_as_large() {
    let view = view(Rects::new, |view, rects, frame| {
        rects.sync((), |list| {
            list.rect([5.0, 5.0], [45.0, 45.0], BOX.key(1));
        });
        rects.mark(Marks {
            selected: Some(1),
            ..Marks::default()
        });
        let palette = on_black(ACTIVE).style(BOX, Look::new(BLUE).rounded(10.0));
        rects.draw(&mut view.begin(frame, &plain(), &palette));
    });
    let Some(mut window) = Window::with_gpu(view, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    window.set_scale(2.0);
    let pixels = window.pixels();
    let (bounds, count) = found(&pixels, is_blue);
    assert_eq!(bounds, Some([14, 14, 85, 85]), "in a frame of 4 pixels");
    let expected = 72.0 * 72.0 - (4.0 - std::f32::consts::PI) * 16.0 * 16.0;
    assert!((count as f32 - expected).abs() < 40.0, "{count}");
    let (bounds, count) = found(&pixels, |[_, _, b]| b > 187);
    assert_eq!(bounds, Some([10, 10, 89, 89]));
    let expected = 80.0 * 80.0 - (4.0 - std::f32::consts::PI) * 20.0 * 20.0;
    assert!((count as f32 - expected).abs() < 40.0, "{count}");
}

#[test]
fn a_rectangle_under_the_pointer_goes_towards_the_color_of_the_selection() {
    let marks = Marks {
        hovered: Some(1),
        ..Marks::default()
    };
    let Some(pixels) = drawn(plain(), Look::new(RED), marks, |list| {
        list.rect([0.0, 0.0], [50.0, 100.0], BOX.key(1));
        list.rect([50.0, 0.0], [100.0, 100.0], BOX.key(2));
    }) else {
        return;
    };
    let [under, other] = [10, 90].map(|x| pixels.at(x, 50));
    assert_eq!(other, [255, 0, 0]);
    assert!(under[0] < 250 && under[2] > 50, "{under:?}");
}

#[test]
fn a_rectangle_turns_with_its_camera() {
    let mut camera = plain();
    camera.rotation = std::f64::consts::FRAC_PI_4;
    camera.bring([0.0, 0.0], Point::new(50.0, 50.0));
    let Some(pixels) = blue(camera, |list| {
        list.rect([-20.0, -20.0], [20.0, 20.0], BOX);
    }) else {
        return;
    };
    let (bounds, count) = found(&pixels, |[_, _, b]| b > 187);
    assert_eq!(bounds, Some([22, 22, 77, 77]));
    assert!((1570..=1630).contains(&count), "{count}");
    assert_eq!(pixels.at(25, 30), [0; 3]);
}

/// From the whole plane to a side of it under the eye.
#[test]
fn a_rectangle_far_larger_than_the_picture_keeps_its_near_sides() {
    let mut camera = plain();
    camera.zoom = 1.0e5;
    camera.bring([0.0, 0.0], Point::new(30.0, 40.0));
    let show = |far: f32| {
        drawn(
            camera,
            Look::new(BLUE).rounded(10.0),
            Marks::default(),
            move |list| {
                list.rect([0.0, 0.0], [far, far], BOX);
            },
        )
    };
    for (far, bounds, covered) in [
        (0.1, [30, 40, 99, 99], 70 * 60),
        (-0.1, [0, 0, 29, 39], 30 * 40),
    ] {
        let Some(pixels) = show(far) else {
            return;
        };
        let (found, count) = found(&pixels, is_blue);
        assert_eq!(found, Some(bounds));
        assert!((covered - 40..covered - 14).contains(&count), "{count}");
        assert!(show(far * 1.0e18) == Some(pixels), "{far}");
    }
}

#[test]
fn what_is_selected_has_a_frame_and_the_keyboard_has_its_own() {
    let marks = Marks {
        current: Some(1),
        ..Marks::default()
    };
    let Some(pixels) = picture(Rects::new, move |view, rects, frame| {
        rects.sync((), |list| {
            list.rect([10.0, 10.0], [40.0, 40.0], Paint::from(BOX).selected(true));
            list.rect([50.0, 10.0], [90.0, 40.0], BOX.key(1));
            list.rect([10.0, 60.0], [40.0, 90.0], BOX);
        });
        rects.mark(marks);
        let palette = Palette::of(&intui::light(), ACTIVE)
            .background(Color::WHITE)
            .style(BOX, Look::new(Color::TRANSPARENT));
        rects.draw(&mut view.begin(frame, &plain(), &palette));
    }) else {
        return;
    };
    let lit = |x0: u32, x1: u32, y0: u32, y1: u32| {
        let mut count = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                count += u32::from(pixels.at(x, y) != [255; 3]);
            }
        }
        count
    };
    // 2 points all around, and nothing in the middle.
    assert_eq!(lit(10, 40, 10, 40), 30 * 30 - 26 * 26);
    assert_eq!(lit(12, 38, 12, 38), 0);
    // Dashes, from 3 to 6 points inside.
    let band = (34 * 24) - (28 * 18);
    let dashes = lit(50, 90, 10, 40);
    assert!((band / 2..band * 3 / 4).contains(&dashes), "{dashes}");
    assert_eq!(lit(50, 90, 10, 13), 0);
    assert_eq!(lit(56, 84, 16, 34), 0);
    assert_eq!(lit(0, 100, 50, 100), 0);
}

/// A list of each picture, longer then shorter, then the one of a version.
#[test]
fn a_list_written_for_a_picture_replaces_the_last_one() {
    let (count, writes) = (Rc::new(Cell::new(1)), Rc::new(Cell::new(true)));
    let (many, write) = (count.clone(), writes.clone());
    let view = view(Rects::new, move |view, rects, frame| {
        let fill = |list: &mut RectList| {
            for n in 0..many.get() {
                let at = [(n % 50) as f32 * 2.0, (n / 50) as f32 * 2.0];
                list.rect(at, [at[0] + 1.0, at[1] + 1.0], BOX);
            }
        };
        if write.get() {
            rects.write(frame, fill);
        } else {
            rects.sync(many.get(), fill);
        }
        rects.draw(&mut view.begin(frame, &plain(), &on_black(ACTIVE)));
    });
    let (redraw, status) = (view.handle().redraw(), view.handle().status());
    let Some(mut window) = Window::with_gpu(view, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    for (many, write) in [
        (1, true),
        (2000, true),
        (3, true),
        (0, true),
        (70, true),
        (5, false),
        (900, true),
        (5, false),
        (6, true),
        // Less than what a version keeps, which is not written over.
        (5, false),
        (3, true),
    ] {
        count.set(many);
        writes.set(write);
        redraw.request();
        let (_, lit) = found(&window.pixels(), is_blue);
        assert_eq!(lit, many, "{write}");
        assert_eq!(status.get(), GpuStatus::Ready, "{many} {write}");
    }
}

/// With a depth that only a unit in three dimensions uses, and a stencil where a
/// shader of the application's own writes a mask, half of it by triangles that
/// turn the other way.
#[test]
fn a_flat_view_draws_in_order_and_gives_its_stencil_to_shaders() {
    let source = [
        View::WGSL,
        "@vertex fn mask_vertex(
            @builtin(vertex_index) i: u32,
            @builtin(instance_index) n: u32,
        ) -> @builtin(position) vec4f {
            let x = abs(f32(n) * 50.0 - f32(i & 1u) * 25.0);
            return kit_clip(vec3f(x, f32(i >> 1u) * 100.0, 0.0));
        }
        @fragment fn mask_fragment() -> @location(0) vec4f { return vec4f(1.0); }
        @vertex fn fill_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
            let clip = kit_clip(vec3f(f32(i & 1u) * 100.0, f32(i >> 1u) * 50.0, 0.0));
            return vec4f(clip.xy, 0.0, 1.0);
        }
        @vertex fn far_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
            let clip = kit_clip(vec3f(f32(i & 1u) * 10.0, 90.0 + f32(i >> 1u) * 10.0, 0.0));
            return vec4f(clip.xy, 0.001, 1.0);
        }
        @fragment fn fill_fragment() -> @location(0) vec4f { return vec4f(0.0, 1.0, 0.0, 1.0); }",
    ]
    .concat();
    let view = teksilo_gpu::GpuView::new(Flat(source))
        .label("test")
        .depth(GpuDepth::Depth24PlusStencil8);
    let Some(pixels) = picture_of(view) else {
        return;
    };
    // The last rectangle covers the first; green is where the mask is, and the
    // mask itself shows nowhere.
    assert!(is_blue(pixels.at(30, 80)) && is_blue(pixels.at(80, 30)));
    assert_eq!(pixels.at(10, 80), [255, 0, 0]);
    assert_eq!(pixels.at(30, 30), [0, 255, 0]);
    assert_eq!(pixels.at(10, 10), [0, 255, 0]);
    assert_eq!(pixels.at(40, 10), [0, 255, 0]);
    // No depth has been written to hide what is far.
    assert_eq!(pixels.at(5, 95), [0, 255, 0]);
}

struct Flat(String);

impl teksilo_gpu::GpuRenderer for Flat {
    type Resources = (View, [Rects; 2], [wgpu::RenderPipeline; 3]);

    fn setup(
        &mut self,
        gpu: &teksilo_gpu::GpuSetup<'_>,
    ) -> Result<Self::Resources, Box<dyn std::error::Error>> {
        let view = View::flat(gpu.device, gpu.target);
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(self.0.as_str().into()),
            });
        let strip = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let face = |compare, pass_op| wgpu::StencilFaceState {
            compare,
            pass_op,
            ..Default::default()
        };
        let mask = Shader::new(&module, "mask_vertex", "mask_fragment")
            .primitive(strip)
            .stencil(face(
                wgpu::CompareFunction::Always,
                wgpu::StencilOperation::Invert,
            ))
            .writes(wgpu::ColorWrites::empty());
        let fill = Shader::new(&module, "fill_vertex", "fill_fragment")
            .primitive(strip)
            .stencil(face(
                wgpu::CompareFunction::NotEqual,
                wgpu::StencilOperation::Zero,
            ));
        let far = Shader::new(&module, "far_vertex", "fill_fragment").primitive(strip);
        let pipelines = [
            view.pipeline(&mask),
            view.pipeline(&fill),
            View::new(gpu.device, gpu.target).pipeline(&far),
        ];
        let units = [Rects::new(&view), Rects::new(&view)];
        Ok((view, units, pipelines))
    }

    fn render(
        &mut self,
        (view, [under, over], pipelines): &mut Self::Resources,
        frame: &mut teksilo_gpu::GpuFrame<'_>,
    ) -> teksilo_gpu::Next {
        under.sync((), |list| {
            list.rect([0.0, 0.0], [100.0, 100.0], BOX.color(RED));
        });
        over.sync((), |list| {
            list.rect([20.0, 20.0], [100.0, 100.0], BOX);
        });
        let mut pass = view.begin(frame, &plain(), &on_black(ACTIVE));
        under.draw(&mut pass);
        over.draw(&mut pass);
        for pipeline in pipelines {
            pass.set_pipeline(pipeline);
            pass.draw(0..4, 0..2);
        }
        teksilo_gpu::Next::Idle
    }
}

#[test]
fn the_gpu_says_which_item_is_the_nearest_to_the_pointer() {
    // 8 from 10 to 20, and 7 from 30 to 40.
    const SOURCE: &str = "
        struct Item {
            @builtin(position) clip: vec4f,
            @location(0) @interpolate(flat) id: u32,
        }
        @vertex fn id_vertex(
            @builtin(vertex_index) i: u32,
            @builtin(instance_index) n: u32,
        ) -> Item {
            let corner = vec2f(f32(i & 1u), f32(i >> 1u));
            let at = vec3f(f32(n) * 20.0 + 10.0 + corner.x * 10.0, 40.0 + corner.y * 60.0, 0.0);
            return Item(kit_clip(at), 8u - n);
        }
        @fragment fn id_fragment(@location(0) @interpolate(flat) id: u32) -> @location(0) u32 {
            return id;
        }";
    let (at, answers) = (Rc::new(Cell::new(None)), Rc::new(RefCell::new(Vec::new())));
    let (asked, answered) = (at.clone(), answers.clone());
    let view = view(
        |view| (IdPick::new(view), None),
        move |view, (ids, pipeline): &mut (IdPick, Option<wgpu::RenderPipeline>), frame| {
            let pipeline = pipeline.get_or_insert_with(|| {
                let module = frame
                    .device()
                    .create_shader_module(wgpu::ShaderModuleDescriptor {
                        label: None,
                        source: wgpu::ShaderSource::Wgsl([View::WGSL, SOURCE].concat().into()),
                    });
                let strip = wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                };
                let shader = Shader::new(&module, "id_vertex", "id_fragment").primitive(strip);
                IdPick::pipeline(view, &shader)
            });
            if let Some(at) = asked.take() {
                let answered = answered.clone();
                let draw = |pass: &mut wgpu::RenderPass<'_>| {
                    pass.set_pipeline(pipeline);
                    pass.draw(0..4, 0..2);
                };
                let answer = move |id| answered.borrow_mut().push(id);
                ids.pick(frame, at, draw, answer);
            }
            view.begin(frame, &plain(), &on_black(ACTIVE));
        },
    );
    let redraw = view.handle().redraw();
    let Some(mut window) = Window::with_gpu(view, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    let mut ask_at = |x: f32, y: f32, scale: f32| {
        window.set_scale(scale);
        at.set(Some(Point::new(x, y)));
        redraw.request();
        for _ in 0..200 {
            window.frame();
            window.turn();
            if let Some(id) = answers.borrow_mut().pop() {
                return id;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("no answer");
    };
    // By the corner at 10, 40: 7.1 pixels from it, then 6.4.
    assert_eq!(ask_at(5.5, 35.5, 1.0), None);
    assert_eq!(ask_at(5.5, 36.5, 1.0), Some(8));
    // Far out of the view, as for a pointer that is held.
    assert_eq!(ask_at(-1e6, 1e6, 1.0), None);
    let mut ask = |x: f32, scale: f32| ask_at(x, 99.0 / scale, scale);
    for (x, id) in [
        (2.5, None),
        (3.5, Some(8)),
        (15.5, Some(8)),
        // 5 pixels from one and 6 from the other.
        (24.5, Some(8)),
        (25.5, Some(7)),
        (46.5, Some(7)),
        (47.5, None),
    ] {
        assert_eq!(ask(x, 1.0), id, "{x}");
    }
    // Where a point is two pixels, 7 pixels are 3.5 of them.
    assert_eq!(ask(15.0, 2.0), Some(8));
    assert_eq!(ask(23.0, 2.0), Some(8));
    assert_eq!(ask(35.0, 2.0), Some(7));
    assert_eq!(ask(43.25, 2.0), Some(7));
    assert_eq!(ask(43.75, 2.0), None);
}
