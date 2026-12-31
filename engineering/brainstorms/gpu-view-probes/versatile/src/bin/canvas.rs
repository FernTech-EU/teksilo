// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Teksilo's text drawn into textures by the window's own Renderer, before the window's pass; and a drag with the secondary button.
use std::{cell::RefCell, rc::Rc, time::Instant};
use teksilo_canvas::{Canvas, Point, Rect, SizeProposal};
use teksilo_core::{
    WidgetBuilder, WidgetTree,
    event::{PointerButton, WidgetEvent},
    gesture::DragPhase,
};
use teksilo_gpu::wgpu;
use teksilo_i18n::lit;
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};
use teksilo_widgets::primitives::{RectWidget, TextWidget, VStack};
fn main() {
    let (mut renderer, device, queue) =
        pollster::block_on(require_test_renderer("canvas")).expect("an adapter");
    let ts = teksilo_text::SharedTypesetter::new_with_default_font();
    let tex = |w: u32, h: u32| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    let mut tree = WidgetTree::new().with_text_backend(ts.as_text_backend());
    let mut col = VStack::new();
    for i in 0..20 {
        col = col.child(TextWidget::new(lit!(format!("Row {i} of the window"))));
    }
    tree.add(col);
    let mut seen = 0u64;
    let mut window = |renderer: &mut teksilo_render::Renderer,
                      labels: Option<usize>|
     -> (Vec<u8>, Option<Vec<u8>>, f64, f64) {
        tree.layout(SizeProposal::exact(400.0, 500.0));
        let main = tree.render();
        let t = Instant::now();
        // As a widget's paint would: the same typesetter, in the same frame, before the atlas goes up.
        let sheet = labels.map(|n| {
            let mut c = Canvas::with_text_backend(ts.as_text_backend());
            let style = teksilo_tokens::TextStyle {
                size: 14.0,
                ..Default::default()
            };
            for i in 0..n {
                c.draw_text(
                    &format!("Node {i}"),
                    Rect::new((i % 16) as f32 * 128.0, (i / 16) as f32 * 24.0, 128.0, 24.0),
                    &style,
                    teksilo_tokens::Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }
            c.into_render_frame()
        });
        let shaped = t.elapsed().as_secs_f64() * 1e3;
        let a = ts.bridge().borrow_mut().atlas_info(seen);
        if !a.pixels.is_empty() {
            renderer.upload_atlas(a.width, a.height, &a.pixels);
            seen = a.version;
        }
        let t = Instant::now();
        let sheet = sheet.map(|f| {
            let s = tex(2048, 1024);
            renderer.render(
                &f,
                &s.create_view(&Default::default()),
                1.0,
                2048,
                1024,
                [0.0; 4],
            );
            s
        });
        let drawn = t.elapsed().as_secs_f64() * 1e3;
        let out = tex(400, 500);
        renderer.render(
            &main,
            &out.create_view(&Default::default()),
            1.0,
            400,
            500,
            [0.0; 4],
        );
        (
            read_texture_rgba(&device, &queue, &out, 400, 500),
            sheet.map(|s| read_texture_rgba(&device, &queue, &s, 2048, 1024)),
            shaped,
            drawn,
        )
    };
    let (plain, ..) = window(&mut renderer, None);
    for n in [1, 100, 500] {
        let (with, sheet, shaped, drawn) = window(&mut renderer, Some(n));
        let sheet = sheet.unwrap();
        let inked = (0..n)
            .filter(|i| {
                let (x0, y0) = (i % 16 * 128, i / 16 * 24);
                (0..24 * 128).any(|k| sheet[((y0 + k / 128) * 2048 + x0 + k % 128) * 4 + 3] > 100)
            })
            .count();
        // Straight color over a transparent clear leaves color already multiplied by alpha.
        let over = sheet.chunks(4).filter(|p| p[0] > 0 && p[3] == 0).count();
        println!(
            "{n} labels: {inked} inked, {over} colored pixels without alpha; shaping {shaped:.2} ms, encode and submit {drawn:.2} ms; window's pixels unchanged: {}",
            with == plain
        );
    }

    let log = Rc::new(RefCell::new(vec![]));
    let l = log.clone();
    let mut tree = WidgetTree::new();
    tree.add(RectWidget::new().on_drag(move |p, _| {
        l.borrow_mut().push(match p {
            DragPhase::Started { button, .. } => format!("started {button:?}"),
            DragPhase::Ended { .. } => "ended".into(),
            _ => "moved".into(),
        })
    }));
    tree.layout(SizeProposal::exact(200.0, 200.0));
    tree.pointer_down_button(Point::new(50.0, 50.0), PointerButton::Secondary);
    for k in 1..4 {
        tree.dispatch_event(WidgetEvent::pointer_move(Point::new(
            50.0 + 20.0 * k as f32,
            50.0,
        )));
    }
    tree.pointer_up_button(Point::new(110.0, 50.0), PointerButton::Secondary);
    println!("secondary drag without a menu: {:?}", log.borrow());
}
