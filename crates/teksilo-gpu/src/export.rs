// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The picture at another size, as an image: drawn in tiles within one turn of
//! the event loop, so that nothing changes between two of them, and read back
//! one tile per turn in the next ones.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use teksilo_render::gpu_answers::{Kind, answer, answer_soon};
use teksilo_render::gpu_reclaim::flag_device;
use teksilo_render::gpu_scratch::Scratch;

use crate::GpuFrame;
use crate::host::{Gpu, Host, Picture, contained};

/// The side of a tile. With depth and four samples, one takes 150 MiB.
const TILE: u32 = 2048;
const PIXEL: u32 = 4;

/// What [`GpuViewHandle::export`](crate::GpuViewHandle::export) draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuExport {
    size: (u32, u32),
    scale: f32,
}

impl GpuExport {
    /// An image of `width` by `height` pixels.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: (width, height),
            scale: 1.0,
        }
    }

    /// What [`GpuFrame::scale`] answers the renderer, for the width of its lines
    /// and the size of its text: image pixels per logical point (1 by default).
    /// At 300 dots per inch, a point of 1/96 inch is 3.125 pixels.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

/// An exported picture.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct GpuImage {
    /// In pixels.
    pub width: u32,
    /// In pixels.
    pub height: u32,
    /// Rows from the top, four bytes a pixel: red, green, blue, alpha, in sRGB.
    /// The color is premultiplied by alpha where the view is
    /// [transparent](crate::GpuView::transparent), and alpha is 255 where it is
    /// not.
    pub rgba: Vec<u8>,
}

impl fmt::Debug for GpuImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuImage")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

/// A part of the image.
#[derive(Clone, Copy)]
struct Tile {
    origin: (u32, u32),
    size: (u32, u32),
    /// Bytes from a row to the next in the buffer that brings it back.
    stride: u32,
}

/// What is drawn and not yet read.
struct Drawn {
    gpu: Gpu,
    tiles: Vec<(Tile, wgpu::Buffer)>,
    /// The bytes of the image, 0 until the tiles come.
    rgba: Vec<u8>,
}

type Answer = Box<dyn FnOnce(Result<GpuImage, String>)>;

/// An image as its tiles come, until it is given.
struct Assembly {
    image: GpuImage,
    left: usize,
    answer: Option<Answer>,
}

impl Host {
    pub(crate) fn export(&self, asked: GpuExport, answered: Answer) {
        let Drawn { gpu, tiles, rgba } = match self.draw_tiles(asked) {
            Ok(drawn) => drawn,
            Err(message) => return answer_soon(move || answered(Err(message))),
        };
        let (width, height) = asked.size;
        let assembly = Rc::new(RefCell::new(Assembly {
            image: GpuImage {
                width,
                height,
                rgba,
            },
            left: tiles.len(),
            answer: Some(answered),
        }));
        let opaque = self.opaque.get();
        for (tile, copy) in tiles {
            let assembly = assembly.clone();
            answer(&gpu.health, &gpu.device, copy, Kind::Tile, move |bytes| {
                // Given once it is no longer borrowed: the application may ask
                // for another export.
                let given = assembly.borrow_mut().receive(tile, bytes, opaque);
                if let Some((answered, image)) = given {
                    answered(image);
                }
            });
        }
    }

    fn draw_tiles(&self, asked: GpuExport) -> Result<Drawn, String> {
        let Ok(mut runner) = self.runner.try_borrow_mut() else {
            return Err("the renderer cannot export from inside itself".into());
        };
        let gpu = self.gpu.borrow().clone();
        let gpu = gpu.filter(|_| self.picture.borrow().is_some());
        let gpu = gpu.ok_or("the view has no picture yet")?;
        if gpu.health.is_lost() {
            return Err("the GPU was lost".into());
        }
        let Gpu {
            device,
            queue,
            health,
        } = &gpu;
        let (width, height) = asked.size;
        let most = device.limits().max_texture_dimension_2d;
        if width == 0 || height == 0 || width.max(height) > most {
            return Err(format!(
                "an image of {width} by {height} pixels: a side is 1 to {most} on this GPU"
            ));
        }
        // Before anything is drawn, and asked for: a plain `vec!` ends the program
        // where there is no room.
        let size = width as usize * height as usize * PIXEL as usize;
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(size).map_err(|e| e.to_string())?;
        rgba.resize(size, 0);

        // What it needs, before the renderer is run: not enough memory is no
        // failure of the renderer.
        let side = TILE.min(most);
        let target = self.target.get();
        let (picture, scratches, tiles) = contained(device, || {
            let picture = Picture::new(device, (width.min(side), height.min(side)), target);
            let scratches = picture
                .scratches()
                .map(|key| Some(Scratch::take(health, device, key?)));
            let tiles = (0..height)
                .step_by(side as usize)
                .flat_map(|y| (0..width).step_by(side as usize).map(move |x| (x, y)))
                .map(|(x, y)| {
                    Tile::new(device, (x, y), (side.min(width - x), side.min(height - y)))
                })
                .collect::<Vec<_>>();
            Ok((picture, scratches, tiles))
        })?;

        let mut submission = None;
        let drawn = contained(device, || {
            self.set_up(&mut **runner, device, queue)?;
            let [multisampled, depth] = scratches.each_ref();
            for (tile, copy) in &tiles {
                let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("gpu_view_export"),
                });
                runner.render(&mut GpuFrame {
                    device,
                    queue,
                    encoder: &mut encoder,
                    color: &picture.color,
                    multisampled: multisampled.as_ref().map(Scratch::view),
                    depth: depth.as_ref().map(Scratch::view),
                    size: asked.size,
                    origin: tile.origin,
                    scale: asked.scale,
                    read_backs: None,
                });
                tile.bring_back(&mut encoder, picture.color.texture(), copy);
                submission = queue.submit([encoder.finish()]);
            }
            Ok(())
        });
        if drawn.is_err() {
            // Whatever it built may be half there. The view keeps its picture, and
            // sets its renderer up again when it has to draw the next one.
            self.set_up.set(false);
            runner.release();
        } else {
            for scratch in scratches.into_iter().flatten() {
                scratch.keep(submission.clone());
            }
        }
        drop(picture);
        if let Some(submission) = submission {
            flag_device(health, device, submission);
        }
        drawn?;
        drop(runner);
        Ok(Drawn { gpu, tiles, rgba })
    }
}

impl Tile {
    /// The tile, and the buffer that will bring it back.
    fn new(device: &wgpu::Device, origin: (u32, u32), size: (u32, u32)) -> (Self, wgpu::Buffer) {
        let stride = (size.0 * PIXEL).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let copy = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gpu_view_export"),
            size: u64::from(stride) * u64::from(size.1),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tile = Self {
            origin,
            size,
            stride,
        };
        (tile, copy)
    }

    fn bring_back(
        self,
        encoder: &mut wgpu::CommandEncoder,
        picture: &wgpu::Texture,
        copy: &wgpu::Buffer,
    ) {
        encoder.copy_texture_to_buffer(
            picture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: copy,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: self.size.0,
                height: self.size.1,
                depth_or_array_layers: 1,
            },
        );
    }
}

impl Assembly {
    /// Put a tile in its place. Returns whom to tell, and what, once the image is
    /// whole or can no longer be.
    fn receive(
        &mut self,
        tile: Tile,
        bytes: Option<&[u8]>,
        opaque: bool,
    ) -> Option<(Answer, Result<GpuImage, String>)> {
        let Some(bytes) = bytes else {
            return Some((self.answer.take()?, Err("the GPU was lost".into())));
        };
        let image = &mut self.image;
        let row = (tile.size.0 * PIXEL) as usize;
        let rows = bytes.chunks(tile.stride as usize);
        for (y, from) in rows.enumerate() {
            let at = (tile.origin.1 as usize + y) * image.width as usize + tile.origin.0 as usize;
            let to = &mut image.rgba[at * PIXEL as usize..][..row];
            to.copy_from_slice(&from[..row]);
            if opaque {
                to.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
            }
        }
        self.left -= 1;
        if self.left > 0 {
            return None;
        }
        let image = GpuImage {
            width: image.width,
            height: image.height,
            rgba: std::mem::take(&mut image.rgba),
        };
        Some((self.answer.take()?, Ok(image)))
    }
}
