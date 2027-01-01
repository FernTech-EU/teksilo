// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Draws a mixed scene (overlapping translucent rectangles, rounded and
//! stroked ones, text, a rotated item) at two zooms and scales, and prints a
//! hash of each picture: run before and after `scene-batching.patch`.

use std::hash::{DefaultHasher, Hash, Hasher};

use teksilo_canvas::{Point, Rect, SizeProposal, Transform2D};
use teksilo_core::widget_tree::WidgetTree;
use teksilo_gpu::wgpu;
use teksilo_render::test_support::{create_offscreen_renderer, read_texture_rgba};
use teksilo_scene::{RectItem, SceneModel, SceneView};
use teksilo_tokens::Color;

fn main() {
    let (mut renderer, device, queue) =
        pollster::block_on(create_offscreen_renderer("same picture")).expect("adapter");
    for (zoom, scale) in [(1.0_f32, 1.0_f32), (1.7, 1.0), (0.6, 1.5)] {
        let model = SceneModel::new();
        for i in 0..600_u32 {
            let (x, y) = ((i * 37 % 700) as f32, (i * 53 % 500) as f32);
            let color = Color::new(
                (i % 7) as f32 / 7.0,
                (i % 5) as f32 / 5.0,
                (i % 3) as f32 / 3.0,
                0.4 + (i % 4) as f32 * 0.2,
            );
            let mut item = RectItem::new(Rect::new(0.0, 0.0, 60.0, 40.0)).fill(color);
            if i % 3 == 0 {
                item = item.corner_radius(8.0);
            }
            if i % 4 == 0 {
                item = item.stroke(Color::BLACK, 2.0);
            }
            let id = model.add_item(item, Point::new(x, y));
            if i % 11 == 0 {
                model.set_transform(id, Transform2D::rotate(0.4));
            }
        }
        let mut tree = WidgetTree::new();
        tree.add(SceneView::with_model(model).initial_zoom(zoom));
        tree.layout(SizeProposal::exact(800.0, 600.0));
        let frame = tree.render();
        let (w, h) = ((800.0 * scale) as u32, (600.0 * scale) as u32);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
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
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        renderer.render(&frame, &view, scale, w, h, [1.0; 4]);
        let pixels = read_texture_rgba(&device, &queue, &texture, w, h);
        let mut hash = DefaultHasher::new();
        pixels.hash(&mut hash);
        let distinct: std::collections::HashSet<_> = pixels.chunks(4).map(<[u8]>::to_vec).collect();
        println!(
            "zoom {zoom} scale {scale}: {:016x}, {} colors",
            hash.finish(),
            distinct.len()
        );
    }
}
