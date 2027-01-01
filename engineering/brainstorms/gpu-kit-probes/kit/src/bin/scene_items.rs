// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What a `SceneView` costs when N lightweight items are all visible: the
//! question "extend teksilo-scene" has to answer for a plan or a network map.
//!
//! Three costs of one pan step: the layout pass, the paint walk that records
//! the frame, and the renderer drawing that frame offscreen at 1920x1080
//! (until the GPU is done). No window is opened.

use std::time::Instant;

use teksilo_canvas::{Point, Rect, SizeProposal};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_gpu::wgpu;
use teksilo_scene::{RectItem, SceneModel, SceneView};
use teksilo_tokens::Color;

fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let Some((mut renderer, device, queue)) = pollster::block_on(
        teksilo_render::test_support::create_offscreen_renderer("kit scene"),
    ) else {
        println!("no adapter");
        return;
    };
    let _ = &queue;
    let target = device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 1920,
                height: 1080,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default());
    println!("adapter: {}", device.adapter_info().name);
    println!(
        "visible items   build ms   layout ms   paint walk ms   GPU draw ms   records in the frame"
    );
    for count in [10_usize, 1_000, 10_000, 100_000, 300_000] {
        let side = (count as f32).sqrt().ceil() as usize;
        let (w, h) = (1920.0_f32, 1080.0_f32);
        let model = SceneModel::new();
        let start = Instant::now();
        for i in 0..count {
            let x = (i % side) as f32 * (w / side as f32);
            let y = (i / side) as f32 * (h / side as f32);
            model.add_item(
                RectItem::new(Rect::new(0.0, 0.0, 1.5, 1.5)).fill(Color::WHITE),
                Point::new(x, y),
            );
        }
        let mut tree = WidgetTree::new();
        let view = SceneView::with_model(model.clone());
        let pan_x = view.pan_x_signal();
        tree.add(view);
        let proposal = SizeProposal::exact(w, h);
        tree.layout(proposal);
        let first = tree.render();
        let shapes = first.decorations.len()
            + first.shapes.len()
            + first.paths.len()
            + first.rasterized.len();
        let commands = first.draw_order.len();
        drop(first);
        let build = start.elapsed().as_secs_f64() * 1e3;

        let (mut layouts, mut renders, mut draws) = (vec![], vec![], vec![]);
        for i in 0..12 {
            pan_x.set(i as f32 * 0.25);
            let t = Instant::now();
            tree.layout(proposal);
            layouts.push(t.elapsed().as_secs_f64() * 1e3);
            let t = Instant::now();
            let frame = tree.render();
            renders.push(t.elapsed().as_secs_f64() * 1e3);
            let t = Instant::now();
            renderer.render(&frame, &target, 1.0, 1920, 1080, [0.0; 4]);
            device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .expect("poll");
            draws.push(t.elapsed().as_secs_f64() * 1e3);
            drop(frame);
        }
        println!(
            "{count:>13}   {build:>8.1}   {:>9.2}   {:>13.2}   {:>11.2}   {shapes:>10} ({commands} draw commands)",
            median(layouts),
            median(renders),
            median(draws)
        );
    }
}
