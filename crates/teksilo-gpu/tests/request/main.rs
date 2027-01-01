// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What an application asks of the GPU, and what its renderer finds.
//!
//! A binary of its own, with one test: a request is the process's, made before
//! its GPU is open.

use std::error::Error;

use teksilo_canvas::SizeProposal;
use teksilo_core::WidgetTree;
use teksilo_gpu::{GpuFrame, GpuRenderer, GpuRequest, GpuSetup, GpuStatus, GpuView, Next, wgpu};
use teksilo_render::test_support::{read_texture_rgba, require_test_renderer};

const SIDE: u32 = 64;
const LINES: wgpu::Features = wgpu::Features::POLYGON_MODE_LINE;
/// No GPU has all three: the first is a desktop's, the others a phone's or an
/// Apple one's.
const TOO_MUCH: wgpu::Features = wgpu::Features::TEXTURE_COMPRESSION_BC
    .union(wgpu::Features::TEXTURE_COMPRESSION_ASTC_HDR)
    .union(wgpu::Features::TEXTURE_FORMAT_NV12);

/// A triangle, as a wireframe, that refuses a GPU without `needs`.
struct Wireframe {
    needs: wgpu::Features,
}

impl GpuRenderer for Wireframe {
    type Resources = wgpu::RenderPipeline;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Self::Resources, Box<dyn Error>> {
        let missing = self.needs - gpu.device.features();
        if !missing.is_empty() {
            return Err(format!("this drawing needs {missing:?}").into());
        }
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(
                    "@vertex fn v(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                        var p = array(vec2f(-0.9, -0.9), vec2f(0.9, -0.9), vec2f(0.0, 0.9));
                        return vec4f(p[i], 0.5, 1.0);
                    }
                    @fragment fn f() -> @location(0) vec4f { return vec4f(1.0); }"
                        .into(),
                ),
            });
        Ok(gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    polygon_mode: wgpu::PolygonMode::Line,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    targets: &[Some(gpu.target.color.into())],
                }),
                multiview_mask: None,
                cache: None,
            }))
    }

    fn render(&mut self, pipeline: &mut wgpu::RenderPipeline, frame: &mut GpuFrame<'_>) -> Next {
        let mut pass = frame.begin(wgpu::Color::BLACK);
        pass.set_pipeline(pipeline);
        pass.draw(0..3, 0..1);
        Next::Idle
    }
}

#[test]
fn a_renderer_has_what_was_asked_for_or_says_what_it_lacks() {
    GpuRequest::new().features(LINES).ask();
    // A library's own, whose limits are more than any GPU has.
    GpuRequest::new()
        .features(TOO_MUCH)
        .limits(wgpu::Limits {
            max_storage_buffers_per_shader_stage: 8,
            max_texture_dimension_2d: u32::MAX,
            ..wgpu::Limits::downlevel_defaults()
        })
        .ask();
    let Some((mut renderer, device, queue)) = pollster::block_on(require_test_renderer("request"))
    else {
        return;
    };
    assert!(device.features().contains(LINES), "this GPU has wireframes");
    assert!(device.limits().max_storage_buffers_per_shader_stage >= 8);
    // Heard already: it changes nothing.
    GpuRequest::new().features(LINES).ask();

    let mut draw = |needs| {
        let view = GpuView::new(Wireframe { needs }).label("A wireframe");
        let handle = view.handle();
        let mut tree = WidgetTree::new();
        tree.add(view);
        tree.layout(SizeProposal::exact(SIDE as f32, SIDE as f32));
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: SIDE,
                height: SIDE,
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
        let target = texture.create_view(&Default::default());
        renderer.render(&tree.render(), &target, 1.0, SIDE, SIDE, [0.0; 4]);
        let pixels = read_texture_rgba(&device, &queue, &texture, SIDE, SIDE);
        let lit = pixels.as_chunks::<4>().0.iter().filter(|p| p[0] > 0);
        (handle.status().get(), lit.count())
    };
    let (status, lit) = draw(LINES);
    assert_eq!(status, GpuStatus::Ready);
    assert!((100..400).contains(&lit), "{lit} pixels are no outline");

    let (status, lit) = draw(LINES | TOO_MUCH);
    let GpuStatus::Failed(why) = status else {
        panic!("{status:?}");
    };
    assert!(why.contains("this drawing needs"), "{why}");
    assert_eq!(lit, 0);
}
