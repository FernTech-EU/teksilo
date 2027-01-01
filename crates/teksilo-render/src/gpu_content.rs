// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Pictures that code outside the renderer draws on its device.
//!
//! A frame's [`GpuContentQuad`](teksilo_canvas::GpuContentQuad)s are asked for
//! their texture before the window's pass is recorded. The renderer never
//! decides that a picture is out of date: it says which size it needs, and
//! the source draws again or hands over the picture it has. A frame that
//! redraws only the interface therefore costs a source nothing.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use teksilo_canvas::{DrawCommand, GpuContent, RenderFrame, Transform2D};

use crate::device_health::DeviceHealth;
use crate::vertex::apply_affine;

/// What a [`GpuContentSource`] is asked for.
#[derive(Debug)]
pub struct GpuPictureRequest<'a> {
    /// The window's device.
    pub device: &'a wgpu::Device,
    /// Its queue. A source submits its own command buffers, before the
    /// window's.
    pub queue: &'a wgpu::Queue,
    /// Its lost-device latch.
    // Used by teksilo-gpu (what it shares and frees on the device).
    #[doc(hidden)]
    pub health: &'a DeviceHealth,
    /// Device pixels the picture covers, neither side 0.
    pub size: (u32, u32),
    /// Device pixels per logical point where the picture is drawn: the
    /// window's scale times its ancestors'.
    pub scale: f32,
}

/// A picture handed over by a [`GpuContentSource`].
#[derive(Debug, Clone)]
pub struct GpuPicture {
    /// A filterable float view, sampled in the window's pass. An sRGB format,
    /// or one holding linear color.
    pub view: wgpu::TextureView,
    /// Ignore the alpha channel. Otherwise color is premultiplied by it.
    pub opaque: bool,
}

/// Draws a picture on the window's device when asked, or returns the one it
/// already has.
pub trait GpuContentSource: 'static {
    /// The picture for this frame, `None` when there is none to show.
    /// Called on the UI thread for every frame the picture is part of.
    fn picture(&self, request: &GpuPictureRequest<'_>) -> Option<GpuPicture>;

    /// `device` was lost. Drop everything made on it, the device and its queue
    /// included, before this returns: Direct3D 12 opens no other device on a
    /// GPU while one object of the lost one is left. The next
    /// [`picture`](Self::picture) comes with another device.
    fn device_lost(&self, device: &wgpu::Device);

    /// What the window's renderer has to draw for this source before it asks
    /// for the picture, each given once.
    // Used by teksilo-gpu (`GpuCanvas`), as the next one.
    #[doc(hidden)]
    fn take_sheets(&self) -> Vec<Sheet> {
        Vec::new()
    }

    /// Text is drawn another way from now on: its contrast or its fit to the
    /// pixels changed.
    #[doc(hidden)]
    fn text_changed(&self) {}
}

/// Teksilo's own drawing, to be made into a texture of the source's.
#[doc(hidden)]
pub struct Sheet {
    pub frame: RenderFrame,
    /// In logical points.
    pub size: (f32, f32),
    pub mipmaps: bool,
    /// Given the texture, its color premultiplied by its alpha, or why there is
    /// none.
    #[allow(clippy::type_complexity)]
    pub done: Box<dyn FnOnce(Result<wgpu::TextureView, String>)>,
}

thread_local! {
    /// Every source given to [`gpu_content`], a hidden view's included: no
    /// frame reaches those.
    static SOURCES: RefCell<Vec<Weak<dyn GpuContentSource>>> = const { RefCell::new(Vec::new()) };
}

fn sources() -> Vec<Rc<dyn GpuContentSource>> {
    SOURCES.with_borrow(|s| s.iter().filter_map(Weak::upgrade).collect())
}

/// Tell every source on this thread that `device` was lost.
pub fn device_lost(device: &wgpu::Device) {
    for source in sources() {
        source.device_lost(device);
    }
}

/// Tell every source on this thread that text is drawn another way.
// Used by teksilo-app (the text contrast and the glyph rendering).
#[doc(hidden)]
pub fn text_changed() {
    for source in sources() {
        source.text_changed();
    }
}

/// What the sources of `frame` have for the renderer to draw first.
pub(crate) fn take_sheets(frame: &RenderFrame) -> Vec<Sheet> {
    let payloads = frame
        .gpu_contents
        .iter()
        .filter_map(|quad| quad.content.downcast_ref::<Payload>());
    payloads.flat_map(|p| p.0.take_sheets()).collect()
}

/// The payload type the renderer looks for in a [`GpuContent`].
struct Payload(Rc<dyn GpuContentSource>);

/// Wrap `source` for [`Canvas::draw_gpu_content`](teksilo_canvas::Canvas::draw_gpu_content).
pub fn gpu_content(source: Rc<dyn GpuContentSource>) -> GpuContent {
    SOURCES.with_borrow_mut(|sources| {
        sources.retain(|s| s.strong_count() > 0);
        sources.push(Rc::downgrade(&source));
    });
    GpuContent::new(Rc::new(Payload(source)))
}

struct Shown {
    content: GpuContent,
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    opaque: bool,
}

/// The pictures the current frame draws.
#[derive(Default)]
pub(crate) struct GpuContentPass {
    sampler: Option<wgpu::Sampler>,
    shown: Vec<Shown>,
    /// Whether a picture shown before was let go of.
    released: bool,
}

impl GpuContentPass {
    /// Ask every content of `frame` for its picture. A content drawn several
    /// times gets one, at the largest size asked for.
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        health: &DeviceHealth,
        layout: &wgpu::BindGroupLayout,
        frame: &RenderFrame,
        scale_factor: f32,
    ) {
        let mut before = std::mem::take(&mut self.shown);
        if frame.gpu_contents.is_empty() {
            self.released |= !before.is_empty();
            return;
        }
        let max_dimension = device.limits().max_texture_dimension_2d;
        for (content, (w, h), scale) in sizes(frame, scale_factor) {
            let size = (w.min(max_dimension), h.min(max_dimension));
            let Some(Payload(source)) = content.downcast_ref::<Payload>() else {
                debug_assert!(false, "a GpuContent built without gpu_content()");
                continue;
            };
            if size.0 == 0 || size.1 == 0 {
                continue;
            }
            let Some(picture) = source.picture(&GpuPictureRequest {
                device,
                queue,
                health,
                size,
                scale,
            }) else {
                continue;
            };
            let kept = before
                .iter()
                .position(|s| s.content.ptr_eq(&content) && s.view == picture.view);
            let shown = match kept {
                Some(i) => Shown {
                    opaque: picture.opaque,
                    ..before.swap_remove(i)
                },
                None => {
                    let sampler = self.sampler.get_or_insert_with(|| {
                        device.create_sampler(&wgpu::SamplerDescriptor {
                            label: Some("gpu_content_sampler"),
                            mag_filter: wgpu::FilterMode::Linear,
                            min_filter: wgpu::FilterMode::Linear,
                            ..Default::default()
                        })
                    });
                    Shown {
                        bind_group: device.create_bind_group(&wgpu::BindGroupDescriptor {
                            label: Some("gpu_content_bind_group"),
                            layout,
                            entries: &[
                                wgpu::BindGroupEntry {
                                    binding: 0,
                                    resource: wgpu::BindingResource::TextureView(&picture.view),
                                },
                                wgpu::BindGroupEntry {
                                    binding: 1,
                                    resource: wgpu::BindingResource::Sampler(sampler),
                                },
                            ],
                        }),
                        content,
                        view: picture.view,
                        opaque: picture.opaque,
                    }
                }
            };
            self.shown.push(shown);
        }
        self.released |= !before.is_empty();
    }

    /// Whether a picture was let go of since the last call: its texture may
    /// wait for the GPU to be freed.
    pub(crate) fn take_released(&mut self) -> bool {
        std::mem::take(&mut self.released)
    }

    /// The bind group of `content`'s picture, and whether it is opaque.
    pub(crate) fn picture(&self, content: &GpuContent) -> Option<(&wgpu::BindGroup, bool)> {
        self.shown
            .iter()
            .find(|s| s.content.ptr_eq(content))
            .map(|s| (&s.bind_group, s.opaque))
    }
}

/// Each content of `frame` with the device pixels it covers and its scale,
/// transforms included: the same transform stack the draw keeps.
fn sizes(frame: &RenderFrame, scale_factor: f32) -> Vec<(GpuContent, (u32, u32), f32)> {
    let device = |t: &Transform2D| {
        let [a, b, c, d, x, y] = t.m;
        Transform2D {
            m: [a, b, c, d, x * scale_factor, y * scale_factor],
        }
    };
    let mut stack = vec![Transform2D::IDENTITY];
    let mut current = Transform2D::IDENTITY;
    let mut found: Vec<(GpuContent, (u32, u32), f32)> = Vec::new();
    for command in &frame.draw_order {
        let top = stack.last().copied().unwrap_or(Transform2D::IDENTITY);
        match command {
            DrawCommand::SetTransform(t) => current = device(t).then(&top),
            DrawCommand::PushTransform(t) => {
                current = device(t).then(&top);
                stack.push(current);
            }
            DrawCommand::PopTransform => {
                if stack.len() > 1 {
                    stack.pop();
                }
                current = stack.last().copied().unwrap_or(Transform2D::IDENTITY);
            }
            DrawCommand::GpuContent(i) => {
                let Some(quad) = frame.gpu_contents.get(*i) else {
                    continue;
                };
                let (_, size) = device_quad(quad.screen, scale_factor, &current);
                let scale = scale_factor * current.m[0].hypot(current.m[1]);
                match found.iter_mut().find(|f| f.0.ptr_eq(&quad.content)) {
                    Some((_, s, at)) => {
                        *s = (s.0.max(size.0), s.1.max(size.1));
                        *at = at.max(scale);
                    }
                    None => found.push((quad.content.clone(), size, scale)),
                }
            }
            _ => {}
        }
    }
    found
}

/// The corners of `screen` (logical) in device pixels under `transform`, from
/// the top-leading one clockwise, and the size of the picture that fills them
/// texel for pixel. Without rotation each edge is rounded to the pixel grid.
pub(crate) fn device_quad(
    screen: [f32; 4],
    scale_factor: f32,
    transform: &Transform2D,
) -> ([[f32; 2]; 4], (u32, u32)) {
    let [x, y, w, h] = screen.map(|v| v * scale_factor);
    let mut corners =
        [[x, y], [x + w, y], [x + w, y + h], [x, y + h]].map(|p| apply_affine(p, transform));
    let [a, b, c, d, _, _] = transform.m;
    if b.abs() < 1e-4 && c.abs() < 1e-4 {
        corners = corners.map(|p| p.map(f32::round));
    }
    let side = |scale: f32, length: f32| (scale * length).round().max(0.0) as u32;
    let size = if b.abs() < 1e-4 && c.abs() < 1e-4 {
        (
            (corners[1][0] - corners[0][0]).abs() as u32,
            (corners[3][1] - corners[0][1]).abs() as u32,
        )
    } else {
        (side(a.hypot(b), w), side(c.hypot(d), h))
    };
    (corners, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upright_quad_covers_whole_pixels() {
        let (corners, size) = device_quad([10.3, 5.0, 100.0, 50.5], 1.5, &Transform2D::IDENTITY);
        assert_eq!(corners[0], [15.0, 8.0]);
        assert_eq!(corners[2], [165.0, 83.0]);
        assert_eq!(size, (150, 75));
    }

    #[test]
    fn a_zoomed_or_turned_quad_asks_for_the_pixels_it_covers() {
        let zoom = Transform2D {
            m: [2.0, 0.0, 0.0, 2.0, 7.0, 0.0],
        };
        assert_eq!(device_quad([0.0, 0.0, 10.0, 20.0], 1.0, &zoom).1, (20, 40));
        let turned = Transform2D {
            m: [0.0, 2.0, -2.0, 0.0, 0.0, 0.0],
        };
        assert_eq!(
            device_quad([0.0, 0.0, 10.0, 20.0], 1.0, &turned).1,
            (20, 40)
        );
    }
}
