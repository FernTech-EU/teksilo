// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! When a [`GpuCanvas`] is drawn, and what its texture holds.

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::rc::Rc;

use teksilo_canvas::live_image::{LiveImageSource, LivePixelFormat};
use teksilo_canvas::{Canvas, Rect};
use teksilo_core::presets::intui;
use teksilo_core::{PaintContext, Signal};
use teksilo_gpu::{
    GpuCanvas, GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuTarget, GpuView, Next, wgpu,
};
use teksilo_render::test_support::read_texture_rgba;
use teksilo_text::SharedTypesetter;
use teksilo_tokens::{Color, TextStyle};

use crate::gpu_view::{H, W, Window, pipeline, pixel};

/// The sheet over the whole picture at a depth of 0.5, over green where it is
/// transparent, and a red square nearer than it in the middle.
const SHOW: &str = "
@group(0) @binding(0) var sheet: texture_2d<f32>;
struct V { @builtin(position) p: vec4f, @location(0) at: vec2f, @location(1) red: f32 }
@vertex fn v(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
    let q = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
    let near = n == 1u;
    return V(vec4f(q * select(1.0, 0.25, near), select(0.5, 0.9, near), 1.0),
             vec2f(q.x, -q.y) * 0.5 + 0.5, f32(near));
}
@fragment fn f(i: V) -> @location(0) vec4f {
    let c = textureLoad(sheet, vec2u(i.at * vec2f(textureDimensions(sheet))), 0);
    return mix(c + vec4f(0.0, 1.0 - c.a, 0.0, 0.0), vec4f(1.0, 0.0, 0.0, 1.0), i.red);
}";

struct Shows {
    sheet: GpuCanvas,
    log: Rc<Log>,
}

#[derive(Default)]
struct Log {
    renders: Cell<u32>,
    /// The sheet's texture at each render.
    textures: RefCell<Vec<wgpu::TextureView>>,
}

impl GpuRenderer for Shows {
    type Resources = GpuTarget;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<GpuTarget, Box<dyn Error>> {
        Ok(gpu.target)
    }

    fn render(&mut self, target: &mut GpuTarget, frame: &mut GpuFrame<'_>) -> Next {
        self.log.renders.set(self.log.renders.get() + 1);
        let sheet = frame.canvas(&self.sheet);
        let depth = target.depth.map(|format| wgpu::DepthStencilState {
            format,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
        });
        let (color, samples) = (target.color.into(), target.samples);
        let pipeline = strip(frame.device(), color, depth, samples);
        let group = frame
            .device()
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&sheet),
                }],
            });
        let mut pass = frame.begin(wgpu::Color::BLACK);
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        // The nearer one first: the sheet has to fail the depth test behind it.
        pass.draw(0..6, 1..2);
        pass.draw(0..6, 0..1);
        drop(pass);
        self.log.textures.borrow_mut().push(sheet);
        Next::Idle
    }
}

fn strip(
    device: &wgpu::Device,
    color: wgpu::ColorTargetState,
    depth: Option<wgpu::DepthStencilState>,
    samples: u32,
) -> wgpu::RenderPipeline {
    // Two triangles out of a list.
    let shader = SHOW.replace(
        "f32(i & 1u), f32(i >> 1u)",
        "f32((0x1Au >> i) & 1u), f32((0x34u >> i) & 1u)",
    );
    pipeline(device, &shader, color, depth, samples)
}

fn view(sheet: &GpuCanvas) -> (GpuView, Rc<Log>) {
    let log = Rc::new(Log::default());
    let shows = Shows {
        sheet: sheet.clone(),
        log: log.clone(),
    };
    let view = GpuView::new(shows)
        .label("A sheet")
        .depth(GpuDepth::Depth32Float)
        .canvas(sheet);
    (view, log)
}

/// A sheet of the picture's size in one color, which counts how often it is
/// drawn.
fn plain(color: &Signal<Color>) -> (GpuCanvas, Rc<Cell<u32>>) {
    let drawn = Rc::new(Cell::new(0));
    let (count, shown) = (drawn.clone(), color.clone());
    let sheet = GpuCanvas::new(W as f32, H as f32, move |canvas, _| {
        count.set(count.get() + 1);
        canvas.fill_rect(Rect::new(0.0, 0.0, W as f32 / 2.0, H as f32), shown.get());
    });
    (sheet.redraw_on(color), drawn)
}

fn pixels_of(w: &Window, texture: &wgpu::TextureView) -> Vec<u8> {
    let (texture, queue) = (texture.texture(), &w.queue);
    read_texture_rgba(&w.device, queue, texture, texture.width(), texture.height())
}

/// The only pixel of the smallest copy.
fn read_level(w: &Window, texture: &wgpu::Texture, level: u32) -> [u8; 4] {
    let small = w.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d::default(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: texture.format(),
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut encoder = w.device.create_command_encoder(&Default::default());
    let from = wgpu::TexelCopyTextureInfo {
        mip_level: level,
        ..texture.as_image_copy()
    };
    encoder.copy_texture_to_texture(from, small.as_image_copy(), wgpu::Extent3d::default());
    w.queue.submit([encoder.finish()]);
    let pixels = read_texture_rgba(&w.device, &w.queue, &small, 1, 1);
    pixels.try_into().unwrap()
}

#[test]
fn a_sheet_is_drawn_when_it_changes_and_not_with_the_picture() {
    let ink = Signal::new(Color::WHITE);
    let (sheet, drawn) = plain(&ink);
    let (view, log) = view(&sheet);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    let pixels = w.frame();
    assert_eq!(pixel(&pixels, 5, 5), [255; 4], "the sheet");
    assert_eq!(
        pixel(&pixels, W - 5, 5),
        [0, 255, 0, 255],
        "where it is empty"
    );
    assert_eq!(pixel(&pixels, W / 2 - 3, H / 2), [255, 0, 0, 255], "hidden");
    assert_eq!((drawn.get(), log.renders.get()), (1, 1));

    for _ in 0..100 {
        w.view.redraw().request();
        w.frame();
    }
    for k in 0..20 {
        w.blink.set(k % 2 == 0);
        w.frame();
    }
    assert_eq!((drawn.get(), log.renders.get()), (1, 101));
    let textures = log.textures.take();
    assert!(textures.iter().all(|t| *t == textures[0]), "one texture");

    ink.set(Color::BLACK);
    assert_eq!(pixel(&w.frame(), 5, 5), [0, 0, 0, 255]);
    assert_eq!((drawn.get(), log.renders.get()), (2, 102));
    assert!(log.textures.take()[0] != textures[0], "another texture");

    w.tree.set_theme(intui::dark());
    w.settle();
    assert_eq!((drawn.get(), log.renders.get()), (3, 103), "a theme");
    w.tree.set_window_active(false);
    w.settle();
    assert_eq!((drawn.get(), log.renders.get()), (4, 104), "a window left");
    w.tree.set_user_text_scale(1.5);
    w.settle();
    assert_eq!((drawn.get(), log.renders.get()), (5, 105), "a text size");
    teksilo_render::gpu_content::text_changed();
    w.settle();
    assert_eq!((drawn.get(), log.renders.get()), (6, 106), "a contrast");
    w.tree.set_accessibility_preferences(false, true, 1.0);
    w.settle();
    assert_eq!((drawn.get(), log.renders.get()), (7, 107), "less motion");
}

#[test]
fn a_hidden_sheet_waits_and_catches_up_when_shown() {
    let ink = Signal::new(Color::WHITE);
    let (sheet, drawn) = plain(&ink);
    let (view, _) = view(&sheet);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    w.settle();
    w.shown.set(false);
    w.settle();
    let wakes = w.waker.count();
    ink.set(Color::BLACK);
    teksilo_render::gpu_content::text_changed();
    assert_eq!(w.waker.count(), wakes, "the window rests");
    w.settle();
    assert_eq!(drawn.get(), 1);
    w.shown.set(true);
    w.settle();
    assert_eq!(pixel(&w.frame(), 5, 5), [0, 0, 0, 255]);
    assert_eq!(drawn.get(), 2);
}

#[test]
fn after_a_lost_gpu_it_is_drawn_again_and_nothing_is_left() {
    let ink = Signal::new(Color::WHITE);
    let (sheet, drawn) = plain(&ink);
    let (view, log) = view(&sheet);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    w.settle();
    teksilo_render::gpu_content::device_lost(&w.device);
    w.settle();
    assert_eq!(pixel(&w.frame(), 5, 5), [255; 4]);
    assert_eq!(drawn.get(), 2);
    let textures = log.textures.take();
    assert!(textures[0] != *textures.last().unwrap());
}

/// A label per line, in one sheet.
fn names(count: usize) -> (GpuCanvas, Rc<Cell<u32>>) {
    let drawn = Rc::new(Cell::new(0));
    let times = drawn.clone();
    let sheet = GpuCanvas::new(256.0, 24.0 * count as f32, move |canvas, _| {
        times.set(times.get() + 1);
        let style = TextStyle {
            size: 14.0,
            ..Default::default()
        };
        for i in 0..count {
            let cell = Rect::new(0.0, 24.0 * i as f32, 256.0, 24.0);
            canvas.draw_text(&format!("Node {i}"), cell, &style, Color::WHITE);
        }
    });
    (sheet, drawn)
}

fn inked_lines(pixels: &[u8]) -> usize {
    let lines = pixels.as_chunks::<{ 24 * 256 * 4 }>().0.iter();
    lines
        .filter(|line| line.as_chunks::<4>().0.iter().any(|p| p[3] > 100))
        .count()
}

#[test]
fn every_label_is_there_after_the_atlas_lets_go_of_glyphs() {
    let typesetter = SharedTypesetter::new_with_default_font();
    let again = Signal::new(());
    let (sheet, drawn) = names(40);
    let sheet = sheet.redraw_on(&again);
    let (view, log) = view(&sheet);
    let Some(mut w) = Window::with_text(view, &typesetter, 1.0) else {
        return;
    };
    w.settle();
    let first = pixels_of(&w, &log.textures.take()[0]);
    assert_eq!(inked_lines(&first), 40);

    // The atlas lets go of them, and hears of it in the frame that records the
    // sheet: what was recorded first points at glyphs that are gone.
    for _ in 0..250 {
        let mut bridge = typesetter.bridge().borrow_mut();
        bridge.service_mut().atlas_snapshot(true);
    }
    drawn.set(0);
    again.set(());
    w.frame();
    assert_eq!(drawn.get(), 2, "nothing was evicted");
    let after = pixels_of(&w, log.textures.take().last().unwrap());
    assert!(first == after, "the labels changed");
}

#[test]
fn a_sheet_leaves_the_live_pictures_of_the_window_alone() {
    let ink = Signal::new(Color::WHITE);
    let (sheet, drawn) = plain(&ink);
    let (view, _) = view(&sheet);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    let live = LiveImageSource::new(LivePixelFormat::Rgba8);
    let writer = live.writer();
    // Above 4 MiB, a texture that a frame does not draw is gone.
    let pixels = vec![200; 1100 * 1100 * 4];
    writer.write_frame(1100, 1100, &pixels, 1100 * 4).unwrap();
    w.show_live(&live);
    w.settle();
    let before = w.renderer.live_texture_stats();
    assert_eq!(before.textures, 1);
    for shade in 1..5 {
        ink.set(Color::new(0.1 * shade as f32, 0.0, 0.0, 1.0));
        w.frame();
    }
    assert_eq!(drawn.get(), 5);
    assert_eq!(w.renderer.live_texture_stats(), before);
}

#[test]
fn smaller_copies_fade_to_the_mean_and_not_to_black() {
    let sheet = GpuCanvas::new(64.0, 64.0, |canvas, _| {
        canvas.fill_rect(Rect::new(0.0, 0.0, 32.0, 64.0), Color::WHITE);
    })
    .mipmaps(true);
    let (view, log) = view(&sheet);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    w.settle();
    let sheet = log.textures.take().remove(0);
    let texture = sheet.texture();
    assert_eq!(texture.mip_level_count(), 7, "64 x 64 down to 1 x 1");
    let last = read_level(&w, texture, 6);
    // Half white and half nothing, multiplied by its alpha: color and alpha
    // both half, the color encoded.
    assert!((last[3] as i32 - 128).abs() <= 3, "{last:?}");
    assert!((last[0] as i32 - 188).abs() <= 3, "{last:?}");
    let (r, a) = (last[0], last[3]);
    assert_eq!(last, [r, r, r, a]);
}

#[test]
fn a_sheet_too_large_for_the_gpu_is_smaller() {
    let wide = GpuCanvas::new(1e6, 1000.0, |canvas: &mut Canvas, _: &PaintContext<'_>| {
        canvas.fill_rect(Rect::new(0.0, 0.0, 1e6, 1000.0), Color::WHITE);
    });
    let (view, log) = view(&wide);
    let Some(mut w) = Window::around(vec![view]) else {
        return;
    };
    w.settle();
    let largest = w.device.limits().max_texture_dimension_2d;
    let sheet = log.textures.take().remove(0);
    assert_eq!(sheet.texture().width(), largest);
    assert_eq!(pixel(&w.frame(), 5, 5), [255; 4]);
}

#[test]
fn a_sheet_that_the_view_was_not_given_is_a_failure_of_the_view() {
    let sheet = GpuCanvas::new(8.0, 8.0, |_, _| {});
    let log = Rc::new(Log::default());
    let Some(mut w) = Window::around(vec![GpuView::new(Shows { sheet, log }).label("Lost")]) else {
        return;
    };
    w.settle();
    let GpuStatus::Failed(message) = w.view.status().get() else {
        panic!("it drew");
    };
    assert!(message.contains("GpuView::canvas"), "{message}");
}

#[test]
fn a_sheet_is_drawn_at_the_scale_of_the_window_whatever_the_view_is_under() {
    let typesetter = SharedTypesetter::new_with_default_font();
    let scales = Rc::new(RefCell::new(vec![]));
    let (seen, backend) = (scales.clone(), typesetter.as_text_backend());
    let sheet = GpuCanvas::new(8.0, 8.0, move |_, ctx: &PaintContext<'_>| {
        seen.borrow_mut()
            .push((ctx.scale_factor, backend.borrow().raster_scale()));
    });
    let (view, log) = view(&sheet);
    let Some(mut w) = Window::with_text(view, &typesetter, 2.0) else {
        return;
    };
    w.scale = 3.0;
    w.settle();
    assert_eq!(*scales.borrow(), [(1.0, 1.0)]);
    assert_eq!(log.textures.take()[0].texture().width(), 24);
}
