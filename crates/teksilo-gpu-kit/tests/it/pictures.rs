// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What each unit draws, read back, and when it sends something to the GPU.
//! They return early without an adapter.

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::SizeProposal;
use teksilo_core::presets::intui;
use teksilo_core::signal::Signal;
use teksilo_core::styles::PaintState;
use teksilo_core::widget::{LayoutContext, Widget};
use teksilo_gpu::wgpu;
use teksilo_gpu_kit::testing::Window;
use teksilo_gpu_kit::{
    Grid, LineBuffer, Lines, Look, Marks, Mesh, MeshBuffer, Orbit, Palette, Points, Shader, Style,
    View,
};
use teksilo_tokens::{Color, SurfaceRole, TextRole};

use crate::support::*;

const BLUE_10: Style = Style(0);

#[test]
fn a_line_is_as_wide_as_its_style_says_with_round_ends() {
    let Some(pixels) = picture(Lines::new, |view, lines, frame| {
        lines.sync((), |list| {
            list.segment([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], BLUE_10);
        });
        lines.draw(&mut view.begin(frame, &PLAN, &on_black(ACTIVE)));
    }) else {
        return;
    };
    let (bounds, count) = found(&pixels, is_blue);
    // Ten high, and half a disc of ten at each end.
    assert_eq!(bounds, Some([25, 45, 74, 54]));
    let expected = 40.0 * 10.0 + std::f32::consts::PI * 25.0;
    assert!((count as f32 - expected).abs() < 8.0, "{count} pixels");
    assert_eq!(pixels.at(26, 46), [0, 0, 0], "the end is round");
}

#[test]
fn a_corner_of_a_polyline_has_no_notch() {
    let Some(pixels) = picture(Lines::new, |view, lines, frame| {
        lines.sync((), |list| {
            let points = [[-30.0, -30.0, 0.0], [0.0, 30.0, 0.0], [30.0, -30.0, 0.0]];
            list.polyline(points, BLUE_10);
        });
        lines.draw(&mut view.begin(frame, &PLAN, &on_black(ACTIVE)));
    }) else {
        return;
    };
    // The top of the corner, where two bare rectangles leave a hole.
    assert!(is_blue(pixels.at(50, 16)), "{:?}", pixels.at(50, 16));
}

#[test]
fn a_width_is_in_points_or_in_units_and_never_under_a_pixel() {
    let draw = |zoom: f64, look: Look| {
        let (pixels, _) = (
            picture(Lines::new, move |view, lines, frame| {
                lines.sync((), |list| {
                    list.segment([-20.0, 0.25, 0.0], [20.0, 0.25, 0.0], BLUE_10);
                });
                let palette = on_black(ACTIVE).style(BLUE_10, look.clone());
                lines.draw(&mut view.begin(frame, &Plan { zoom, ..PLAN }, &palette));
            })?,
            (),
        );
        let column = (0..SIDE).filter(|&y| is_blue(pixels.at(50, y)));
        Some(column.count())
    };
    let Some(points) = draw(2.0, Look::new(BLUE).width(6.0)) else {
        return;
    };
    assert_eq!(points, 6);
    let units = Look::new(BLUE).width(6.0).in_model_units();
    assert_eq!(draw(2.0, units.clone()), Some(12));
    assert_eq!(draw(0.5, units), Some(3));
    let thin = Look::new(BLUE).width(0.1);
    assert_eq!(draw(1.0, thin), Some(1));
}

#[test]
fn high_contrast_widens_the_lines() {
    let state = PaintState {
        high_contrast: true,
        ..ACTIVE
    };
    let Some(pixels) = picture(Lines::new, move |view, lines, frame| {
        lines.sync((), |list| {
            list.segment([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], BLUE_10);
        });
        lines.draw(&mut view.begin(frame, &PLAN, &on_black(state)));
    }) else {
        return;
    };
    let column = (0..SIDE).filter(|&y| is_blue(pixels.at(50, y)));
    assert!(column.count() >= 14);
}

#[test]
fn a_color_of_its_own_wins_over_the_style_and_is_exact() {
    let own = teksilo_tokens::Color::new(0.5, 0.25, 0.75, 1.0);
    let Some(pixels) = picture(Lines::new, move |view, lines, frame| {
        lines.sync((), |list| {
            list.segment([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], BLUE_10.color(own));
        });
        lines.draw(&mut view.begin(frame, &PLAN, &on_black(ACTIVE)));
    }) else {
        return;
    };
    for (seen, wanted) in pixels.at(50, 50).into_iter().zip([128_u8, 64, 191]) {
        assert!(seen.abs_diff(wanted) <= 1, "{:?}", pixels.at(50, 50));
    }
}

/// The corners of a square of 40, counter-clockwise from above.
fn square(z: f32) -> [[[f32; 3]; 3]; 2] {
    let corner = |x: f32, y: f32| [x * 20.0, y * 20.0, z];
    let [a, b, c, d] = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ];
    [[a, b, c], [a, c, d]]
}

#[test]
fn a_mesh_shows_its_front_hides_what_is_behind_and_is_edged_by_a_lifted_line() {
    let Some(pixels) = picture(
        |view| (Mesh::new(view), Lines::new(view)),
        |view, (mesh, lines), frame| {
            mesh.sync((), |list| {
                for corners in square(0.0) {
                    list.triangle(corners, Style(1));
                }
                // Lower, drawn after, and turned away above: neither shows.
                for corners in square(-50.0) {
                    list.triangle(corners, BLUE_10);
                }
                for [a, b, c] in square(50.0) {
                    list.triangle([c, b, a], BLUE_10);
                }
            });
            lines.sync((), |list| {
                list.segment([-40.0, 0.0, 0.0], [40.0, 0.0, 0.0], Style(2));
            });
            let palette = on_black(ACTIVE)
                .style(Style(1), Look::new(GREEN))
                .style(Style(2), Look::new(RED).width(4.0).lifted());
            let mut pass = view.begin(frame, &PLAN, &palette);
            mesh.draw(&mut pass);
            lines.draw(&mut pass);
        },
    ) else {
        return;
    };
    assert_eq!(found(&pixels, is_blue).1, 0);
    let (bounds, _) = found(&pixels, |[r, g, _]| g > 200 && r < 50);
    assert_eq!(bounds, Some([30, 30, 69, 69]));
    assert_eq!(pixels.at(50, 50), [255, 0, 0], "the line on the face");
}

/// Nothing that is not in front hides them, however near the eye it is, and the
/// nearer one of two hides the other whatever their order.
#[test]
fn what_is_in_front_shows_through_a_mesh_in_its_own_order() {
    for z in [0.0, 70.0] {
        shows_through_a_mesh_at(z);
    }
}

fn shows_through_a_mesh_at(z: f32) {
    let Some(pixels) = picture(
        |view| (Mesh::new(view), Lines::new(view), Points::new(view)),
        move |view, (mesh, lines, points), frame| {
            mesh.sync((), |list| {
                for corners in square(z) {
                    list.triangle(corners, Style(1));
                }
            });
            lines.sync((), |list| {
                list.segment([0.0, -40.0, -30.0], [0.0, 40.0, -30.0], Style(2));
                list.segment(
                    [-40.0, 0.0, -50.0],
                    [40.0, 0.0, -50.0],
                    Style(2).color(BLUE),
                );
            });
            points.sync((), |list| {
                list.point([10.0, 0.0, -40.0], Style(3).color(GREEN));
                list.point([0.0, 10.0, -40.0], Style(3).color(GREEN));
            });
            let palette = on_black(ACTIVE)
                .style(Style(1), Look::new(Color::WHITE))
                .style(Style(2), Look::new(RED).width(4.0).in_front())
                .style(Style(3), Look::new(RED).width(8.0).in_front());
            let mut pass = view.begin(frame, &PLAN, &palette);
            lines.draw(&mut pass);
            points.draw(&mut pass);
            mesh.draw(&mut pass);
        },
    ) else {
        return;
    };
    let (red, green, blue) = ([255, 0, 0], [0, 255, 0], [0, 0, 255]);
    assert_eq!(pixels.at(50, 50), red, "the nearer line");
    assert_eq!(pixels.at(35, 50), blue, "through the mesh");
    assert_eq!(pixels.at(60, 50), green, "the point is before this line");
    assert_eq!(pixels.at(50, 40), red, "and behind that one");
    assert_eq!(pixels.at(53, 40), green, "beside which it shows");
    assert_eq!(pixels.at(65, 65), [255, 255, 255], "the mesh is there");
}

/// A face follows its style as a line does: the one in front shows through a
/// nearer one, and a lifted one before another at its place.
#[test]
fn a_mesh_is_in_front_or_lifted_as_its_style_says() {
    for (look, z) in [
        (Look::new(GREEN).in_front(), -50.0),
        (Look::new(GREEN).lifted(), 0.0),
    ] {
        let Some(pixels) = picture(Mesh::new, move |view, mesh, frame| {
            mesh.sync((), |list| {
                for corners in square(0.0) {
                    list.triangle(corners, Style(1));
                }
                for corners in square(z) {
                    list.triangle(corners, Style(2));
                }
            });
            let palette = on_black(ACTIVE)
                .style(Style(1), Look::new(RED))
                .style(Style(2), look.clone());
            mesh.draw(&mut view.begin(frame, &PLAN, &palette));
        }) else {
            return;
        };
        assert_eq!(found(&pixels, |[r, _, _]| r > 50).1, 0, "at {z}");
        assert_eq!(found(&pixels, |[_, g, _]| g > 200).1, 1600, "at {z}");
    }
}

/// What has no key, or one of the two numbers that are none, is in no state.
#[test]
fn the_two_largest_numbers_are_no_keys() {
    let Some(pixels) = picture(Lines::new, |view, lines, frame| {
        lines.sync((), |list| {
            for (y, key) in [(20.0, u32::MAX), (-20.0, u32::MAX - 1)] {
                list.segment([-30.0, y, 0.0], [30.0, y, 0.0], BLUE_10.key(key));
            }
            list.segment([-30.0, 0.0, 0.0], [30.0, 0.0, 0.0], BLUE_10);
        });
        lines.mark(Marks {
            selected: Some(u32::MAX),
            hovered: Some(u32::MAX - 1),
            current: None,
        });
        lines.draw(&mut view.begin(frame, &PLAN, &on_black(ACTIVE)));
    }) else {
        return;
    };
    let lit = found(&pixels, |color| color != [0, 0, 0]).1;
    assert_eq!(found(&pixels, |color| color == [0, 0, 255]).1, lit);
}

/// A mark changes what is drawn and sends no item again.
#[test]
fn marks_show_what_is_selected_hovered_and_current() {
    let listed = Rc::new(Cell::new(0));
    let marks = Signal::new(Marks::default());
    let (count, shown) = (listed.clone(), marks.clone());
    let view = view(Mesh::new, move |view, mesh, frame| {
        mesh.sync((), |list| {
            count.set(count.get() + 1);
            for corners in square(0.0) {
                list.triangle(corners, BLUE_10.key(7));
            }
        });
        mesh.mark(shown.get());
        mesh.draw(&mut view.begin(frame, &PLAN, &on_black(ACTIVE)));
    })
    .redraw_on(&marks);
    let Some(mut window) = Window::with_gpu(view, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    let plain = window.pixels();
    let mut seen = vec![plain.clone()];
    let key = Some(7);
    for marked in [
        Marks {
            selected: key,
            ..Default::default()
        },
        Marks {
            hovered: key,
            ..Default::default()
        },
        Marks {
            current: key,
            ..Default::default()
        },
    ] {
        marks.set(marked);
        let pixels = window.pixels();
        assert!(!seen.contains(&pixels), "{marked:?} shows");
        seen.push(pixels);
    }
    let (_, left) = found(&seen[3], is_blue);
    assert!((1000..1400).contains(&left), "a quarter is striped: {left}");
    marks.set(Marks {
        selected: Some(8),
        ..Default::default()
    });
    assert!(window.pixels() == plain, "the key of another item");
    assert_eq!(listed.get(), 1);
}

/// White stripes on a white line would show nothing.
#[test]
fn the_stripes_show_on_an_item_of_any_color() {
    let of = |theme: teksilo_core::styles::Theme, color: Color, current: Option<u32>| {
        picture(
            |view| (Lines::new(view), Mesh::new(view)),
            move |view, (lines, mesh), frame| {
                lines.sync((), |list| {
                    list.segment([-30.0, 30.0, 0.0], [30.0, 30.0, 0.0], BLUE_10.key(7));
                });
                mesh.sync((), |list| {
                    for corners in square(0.0) {
                        list.triangle(corners, BLUE_10.key(7));
                    }
                });
                let marks = Marks {
                    current,
                    ..Default::default()
                };
                lines.mark(marks);
                mesh.mark(marks);
                let palette = Palette::of(&theme, ACTIVE)
                    .background(GREEN)
                    .style(BLUE_10, Look::new(color).width(10.0));
                let mut pass = view.begin(frame, &PLAN, &palette);
                lines.draw(&mut pass);
                mesh.draw(&mut pass);
            },
        )
    };
    let luminance = |at: [u8; 3]| {
        let [r, g, b] = at.map(|v| (f32::from(v) / 255.0).powf(2.2));
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    for theme in [intui::light(), intui::dark()] {
        for color in [
            Color::WHITE,
            Color::BLACK,
            Color::new(0.5, 0.5, 0.5, 1.0),
            BLUE,
        ] {
            let plain = of(theme.clone(), color, None);
            let (Some(plain), Some(marked)) = (plain, of(theme.clone(), color, Some(7))) else {
                return;
            };
            // Of the line, above, and of the face.
            let (mut all, mut seen) = ([0, 0], [0, 0]);
            for (x, y) in (0..SIDE).flat_map(|x| (0..SIDE).map(move |y| (x, y))) {
                if plain.at(x, y) == [0, 255, 0] {
                    continue;
                }
                let unit = usize::from(y > 26);
                all[unit] += 1;
                let [a, b] = [&plain, &marked].map(|picture| luminance(picture.at(x, y)));
                seen[unit] += u32::from(a.max(b) >= 2.9 * a.min(b));
            }
            for unit in [0, 1] {
                let share = seen[unit] as f32 / all[unit] as f32;
                assert!((0.2..0.3).contains(&share), "{unit} {color:?}: {share}");
            }
        }
    }
}

/// Two widgets side by side.
#[derive(Debug)]
struct Pair(
    Vec<teksilo_core::WidgetId>,
    Option<[teksilo_gpu::GpuView; 2]>,
);

impl Widget for Pair {
    fn build(&mut self, ctx: &mut teksilo_core::BuildContext) -> Vec<teksilo_core::WidgetId> {
        self.0 = self
            .1
            .take()
            .expect("once")
            .map(|view| ctx.add(view))
            .into();
        self.0.clone()
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        _: &LayoutContext,
    ) -> teksilo_core::LayoutResponse {
        proposal.resolve(0.0, 0.0).into()
    }

    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _: SizeProposal,
        children: &mut [teksilo_core::WidgetPlacement],
        _: &LayoutContext,
    ) {
        let half = teksilo_canvas::Size::new(bounds.width * 0.5, bounds.height);
        for (i, child) in children.iter_mut().enumerate() {
            child.origin.x = bounds.x + half.width * i as f32;
            child.origin.y = bounds.y;
            child.size = half;
        }
    }

    fn children(&self) -> Vec<teksilo_core::WidgetId> {
        self.0.clone()
    }
}

/// Two views show one document: it goes to the GPU once, and once again when
/// it changes.
#[test]
fn two_views_share_one_upload() {
    let (lines, faces) = (LineBuffer::default(), MeshBuffer::default());
    let version = Signal::new(0);
    let listed = Rc::new(Cell::new((0, 0)));
    let one = || {
        let (lines, faces) = (lines.clone(), faces.clone());
        let (version, listed) = (version.clone(), listed.clone());
        let redraw = version.clone();
        view(
            move |view| (Lines::shared(view, &lines), Mesh::shared(view, &faces)),
            move |view, (lines, mesh), frame| {
                lines.sync(version.get(), |list| {
                    listed.set((listed.get().0 + 1, listed.get().1));
                    let to = 10.0 + 5.0 * version.get() as f32;
                    list.segment([0.0, 0.0, 0.0], [to, 0.0, 0.0], BLUE_10);
                });
                mesh.sync(version.get(), |list| {
                    listed.set((listed.get().0, listed.get().1 + 1));
                    for corners in square(-10.0) {
                        list.triangle(corners, Style(1));
                    }
                });
                let mut pass = view.begin(frame, &PLAN, &on_black(ACTIVE));
                mesh.draw(&mut pass);
                lines.draw(&mut pass);
            },
        )
        .redraw_on(&redraw)
    };
    let pair = Pair(Vec::new(), Some([one(), one()]));
    let Some(mut window) = Window::with_gpu(pair, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    let halves_agree = |window: &mut Window| {
        let pixels = window.pixels();
        assert!(found(&pixels, is_blue).1 > 100);
        for (x, y) in (0..SIDE / 2).flat_map(|x| (0..SIDE).map(move |y| (x, y))) {
            assert_eq!(pixels.at(x, y), pixels.at(x + SIDE / 2, y), "at {x}, {y}");
        }
    };
    halves_agree(&mut window);
    assert_eq!(listed.get(), (1, 1));
    version.set(1);
    halves_agree(&mut window);
    assert_eq!(listed.get(), (2, 2));
}

/// A theme change, and a repaint of the window, send no item to the GPU again;
/// a repaint does not even draw the picture.
#[test]
fn only_a_new_version_is_sent_again() {
    #[derive(Debug)]
    struct Content {
        listed: Rc<Cell<u32>>,
        view: Rc<std::cell::OnceCell<teksilo_gpu::GpuViewHandle>>,
        root: Vec<teksilo_core::WidgetId>,
    }
    impl Widget for Content {
        fn build(&mut self, ctx: &mut teksilo_core::BuildContext) -> Vec<teksilo_core::WidgetId> {
            let palette = Palette::signal(ctx).map(|palette| {
                let ink = Look::new(TextRole::Primary).width(10.0);
                palette.clone().style(BLUE_10, ink)
            });
            let (listed, colors) = (self.listed.clone(), palette.clone());
            let view = view(Lines::new, move |view, lines, frame| {
                lines.sync((), |list| {
                    listed.set(listed.get() + 1);
                    list.segment([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], BLUE_10);
                });
                lines.draw(&mut view.begin(frame, &PLAN, &colors.get()));
            })
            .redraw_on(&palette);
            self.view.set(view.handle()).expect("built once");
            self.root = vec![ctx.add(view)];
            self.root.clone()
        }

        fn layout_response(
            &self,
            proposal: SizeProposal,
            _: &LayoutContext,
        ) -> teksilo_core::LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }

        fn children(&self) -> Vec<teksilo_core::WidgetId> {
            self.root.clone()
        }
    }
    let listed = Rc::new(Cell::new(0));
    let handle = Rc::<std::cell::OnceCell<_>>::default();
    let content = Content {
        listed: listed.clone(),
        view: handle.clone(),
        root: Vec::new(),
    };
    let Some(mut window) = Window::with_gpu(content, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    let view = handle.get().expect("built");
    let colors = |theme: &teksilo_core::styles::Theme| {
        let palette = Palette::of(theme, ACTIVE);
        [TextRole::Primary.into(), SurfaceRole::Sunken.into()]
            .map(|role: teksilo_core::ColorProp| palette.color(role))
    };
    let check = |window: &mut Window, theme| {
        let pixels = window.pixels();
        let [ink, ground] = colors(&theme);
        for (at, wanted) in [((50, 50), ink), ((50, 10), ground)] {
            let seen = pixels.at(at.0, at.1);
            let wanted = wanted.to_array();
            for (seen, wanted) in seen.into_iter().zip(wanted) {
                assert!((f32::from(seen) - wanted * 255.0).abs() < 2.0);
            }
        }
    };
    check(&mut window, intui::light());
    window.tree.set_theme(intui::dark());
    check(&mut window, intui::dark());
    assert_eq!(listed.get(), 1, "a theme is not a new version");

    let renders = view.renders();
    for _ in 0..5 {
        window.tree.set_window_active(true);
        window.pixels();
    }
    assert_eq!(view.renders(), renders, "nothing changed");
}

/// Where an `f32` has steps of a whole unit, the picture is the one at the
/// origin.
#[test]
fn positions_far_from_the_origin_of_the_world_are_as_exact() {
    let at = |origin: [f64; 3]| {
        picture(Lines::new, move |view, lines, frame| {
            lines.sync((), |list| {
                list.origin(origin)
                    .segment([-20.0, 0.5, 0.0], [20.25, 7.75, 0.0], BLUE_10);
            });
            let plan = Plan {
                at: [origin[0] + 0.3, origin[1] - 0.6, origin[2]],
                zoom: 1.0,
            };
            lines.draw(&mut view.begin(frame, &plan, &on_black(ACTIVE)));
        })
    };
    let Some(here) = at([0.0; 3]) else {
        return;
    };
    assert!(found(&here, is_blue).1 > 300);
    assert!(at([16_777_216.0 * 4.0, 1.0e8, 0.0]) == Some(here));
}

#[test]
fn a_shader_of_the_application_draws_between_the_units() {
    let source = [
        View::WGSL,
        "@vertex fn corner_vertex(@location(0) at: vec3f) -> @builtin(position) vec4f {
            return kit_clip(at);
        }
        @fragment fn corner_fragment() -> @location(0) vec4f {
            return vec4f(0.0, 0.5, 0.0, 0.5);
        }",
    ]
    .concat();
    let Some(pixels) = picture(
        move |view| {
            (
                Mesh::new(view),
                None::<(wgpu::RenderPipeline, wgpu::Buffer)>,
            )
        },
        move |view, (mesh, own), frame| {
            mesh.sync((), |list| {
                for corners in square(0.0) {
                    list.triangle(corners, BLUE_10);
                }
            });
            let (pipeline, corners) = own.get_or_insert_with(|| {
                use wgpu::util::DeviceExt;
                let device = frame.device();
                let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: None,
                    source: wgpu::ShaderSource::Wgsl(source.as_str().into()),
                });
                let corners = wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3],
                };
                let triangle: [[f32; 3]; 3] =
                    [[-40.0, -40.0, 5.0], [40.0, -40.0, 5.0], [-40.0, 40.0, 5.0]];
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::cast_slice(&triangle),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                (
                    view.pipeline(
                        &Shader::new(&module, "corner_vertex", "corner_fragment").buffer(corners),
                    ),
                    buffer,
                )
            });
            let mut pass = view.begin(frame, &PLAN, &on_black(ACTIVE));
            mesh.draw(&mut pass);
            pass.set_pipeline(pipeline);
            pass.set_vertex_buffer(0, corners.slice(..));
            pass.draw(0..3, 0..1);
        },
    ) else {
        return;
    };
    let [_, g, b] = pixels.at(40, 60);
    assert!(g > 150 && (150..250).contains(&b), "over the mesh: {g} {b}");
    let [_, g, b] = pixels.at(15, 80);
    assert!(g > 150 && b == 0, "and beside it: {g} {b}");
    assert!(is_blue(pixels.at(65, 35)));
}

#[test]
fn a_grid_follows_the_camera_and_is_listed_only_over_a_line() {
    let camera = Orbit::new([0.0; 3], 500.0);
    assert_eq!(Grid::step(&camera), 20.0);
    let steps: Vec<f64> = [25.0, 50.0, 125.0, 250.0, 2500.0]
        .map(|distance| Grid::step(&Orbit::new([0.0; 3], distance)))
        .into();
    assert_eq!(steps, [1.0, 2.0, 5.0, 10.0, 100.0]);

    let show = |target: [f64; 3]| {
        let mut camera = Orbit::new(target, 500.0);
        camera.pitch = std::f64::consts::FRAC_PI_2;
        picture(Grid::new, move |view, grid, frame| {
            grid.sync(&camera, BLUE_10);
            let palette = on_black(ACTIVE).style(BLUE_10, Look::new(BLUE));
            grid.draw(&mut view.begin(frame, &camera, &palette));
        })
    };
    let Some(here) = show([0.0; 3]) else {
        return;
    };
    let (_, count) = found(&here, |[_, _, b]| b > 100);
    assert!(count > 1000, "{count}");
    assert!(
        show([60_000_000.0, 40.0, 0.0]) == Some(here),
        "the same further"
    );

    // One grid, whose camera moves.
    let camera = Signal::new(Orbit::new([0.0; 3], 500.0));
    let moving = camera.clone();
    let view = view(Grid::new, move |view, grid, frame| {
        let mut camera = moving.get();
        camera.pitch = std::f64::consts::FRAC_PI_2;
        grid.sync(&camera, BLUE_10);
        let palette = on_black(ACTIVE).style(BLUE_10, Look::new(BLUE));
        grid.draw(&mut view.begin(frame, &camera, &palette));
    })
    .redraw_on(&camera);
    let mut window = Window::with_gpu(view, intui::light(), (SIDE, SIDE)).unwrap();
    window.pixels();
    let mut further = camera.get();
    further.target = [400.0, 40.0, 0.0];
    camera.set(further);
    assert!(window.pixels() == show([0.0; 3]).unwrap(), "it came along");
}

/// The middle of a picture is where the camera looks; a line that goes from
/// there to behind the eye leaves by the bottom, whichever end is first.
#[test]
fn a_line_that_goes_behind_the_eye_is_cut_there() {
    let mut camera = Orbit::new([0.0; 3], 100.0);
    camera.pitch = 0.0;
    let [x, y, _] = camera.eye().map(|v| v as f32);
    let ends = [[0.0, 0.0, 0.0], [2.0 * x, 2.0 * y, -20.0]];
    for [from, to] in [ends, [ends[1], ends[0]]] {
        let Some(pixels) = picture(Lines::new, move |view, lines, frame| {
            lines.sync((), |list| {
                list.segment(from, to, BLUE_10);
            });
            lines.draw(&mut view.begin(frame, &camera, &on_black(ACTIVE)));
        }) else {
            return;
        };
        let (bounds, count) = found(&pixels, is_blue);
        assert_eq!(bounds, Some([45, 45, 54, 99]), "{from:?}");
        assert!((520..=550).contains(&count), "{count}");
    }
}

/// What a click handler may do in the middle of a picture's life: the view
/// fails once, and everything the units held is made again.
#[test]
fn after_a_failure_the_items_are_sent_again() {
    let listed = Rc::new(Cell::new(0));
    let (count, fail) = (listed.clone(), Rc::new(Cell::new(false)));
    let failing = fail.clone();
    let view = view(Lines::new, move |view, lines, frame| {
        assert!(!failing.take(), "on purpose");
        lines.sync((), |list| {
            count.set(count.get() + 1);
            list.segment([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], BLUE_10);
        });
        lines.draw(&mut view.begin(frame, &PLAN, &on_black(ACTIVE)));
    });
    let handle = view.handle();
    let Some(mut window) = Window::with_gpu(view, intui::light(), (SIDE, SIDE)) else {
        return;
    };
    let before = window.pixels();
    fail.set(true);
    handle.redraw().request();
    window.pixels();
    assert!(matches!(
        handle.status().get(),
        teksilo_gpu::GpuStatus::Failed(_)
    ));
    handle.redraw().request();
    window.frame();
    assert!(window.pixels() == before);
    assert_eq!(listed.get(), 2);
}
