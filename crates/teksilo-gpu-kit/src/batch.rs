// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What the units have in common: items that go to the GPU when the
//! application's version of them is a new one.

use std::any::Any;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::{Rc, Weak};

use bytemuck::{Pod, Zeroable};
use teksilo_gpu::wgpu::util::{BufferInitDescriptor, DeviceExt};
use teksilo_gpu::{GpuFrame, wgpu};

use crate::math::V3;
use crate::palette::{NO_ITEM, key_or};
use crate::view::{Pass, View};

/// The items whose state shows, by the key their [`Paint`](crate::Paint) gives
/// them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    /// In the color of the selection, or with a ring of it around a point.
    pub selected: Option<u32>,
    /// Towards that color.
    pub hovered: Option<u32>,
    /// What the keyboard is on, where that is not the whole view: striped, with
    /// a ring around a point, or in a frame for a label.
    pub current: Option<u32>,
}

/// `Batch` of `units.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    offset: [f32; 3],
    marks: [u32; 3],
    sizes: [f32; 2],
}

/// What an application fills and a unit uploads.
pub trait List: Default {
    #[doc(hidden)]
    fn origin(&self) -> V3;
    #[doc(hidden)]
    fn bytes(&self) -> &[u8];
    #[doc(hidden)]
    fn count(&self) -> u32;
    /// The styles in it, a bit each, where the unit has to know them.
    #[doc(hidden)]
    fn styles(&self) -> u32 {
        0
    }
}

/// One version of the items, on one device.
pub(crate) struct Upload {
    version: Box<dyn Any>,
    device: wgpu::Device,
    origin: V3,
    /// `None` of no item.
    items: Option<wgpu::Buffer>,
    count: u32,
    styles: u32,
}

/// Where the views of one document find the items they all show, so that these
/// go to the GPU once. Keep it in the document and give it to a unit of each
/// view. `Clone` shares it.
///
/// It holds nothing on the GPU itself: the items go with the last view that
/// shows them.
pub struct Shared<L> {
    known: Rc<RefCell<Vec<Weak<Upload>>>>,
    of: PhantomData<fn(L)>,
}

impl<L> Clone for Shared<L> {
    fn clone(&self) -> Self {
        Self {
            known: self.known.clone(),
            of: PhantomData,
        }
    }
}

impl<L> Default for Shared<L> {
    fn default() -> Self {
        Self {
            known: Rc::default(),
            of: PhantomData,
        }
    }
}

impl<L> std::fmt::Debug for Shared<L> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shared").finish_non_exhaustive()
    }
}

impl<L: List> Shared<L> {
    fn get<V: PartialEq + 'static>(
        &self,
        device: &wgpu::Device,
        version: V,
        fill: impl FnOnce(&mut L),
    ) -> Rc<Upload> {
        let there = self
            .known
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .find(|upload| upload.device == *device && upload.is(&version));
        if let Some(upload) = there {
            return upload;
        }
        let mut list = L::default();
        fill(&mut list);
        let bytes = list.bytes();
        let upload = Rc::new(Upload {
            version: Box::new(version),
            origin: list.origin(),
            items: (!bytes.is_empty()).then(|| {
                device.create_buffer_init(&BufferInitDescriptor {
                    label: Some("teksilo_gpu_kit"),
                    contents: bytes,
                    usage: wgpu::BufferUsages::VERTEX,
                })
            }),
            count: list.count(),
            styles: list.styles(),
            device: device.clone(),
        });
        let mut known = self.known.borrow_mut();
        known.retain(|upload| upload.strong_count() > 0);
        known.push(Rc::downgrade(&upload));
        upload
    }
}

impl Upload {
    fn is<V: PartialEq + 'static>(&self, version: &V) -> bool {
        self.version.downcast_ref() == Some(version)
    }
}

/// A unit that draws the items of an `L`.
pub(crate) struct Batch<L> {
    device: wgpu::Device,
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    group: wgpu::BindGroup,
    shared: Shared<L>,
    upload: Option<Rc<Upload>>,
    pub(crate) marks: Marks,
    /// Of the text of labels, the smallest and the largest, in device pixels. Of
    /// points, how many corners they have.
    pub(crate) sizes: [f32; 2],
}

impl<L: List> Batch<L> {
    pub(crate) fn new(view: &View, pipeline: wgpu::RenderPipeline, shared: Shared<L>) -> Self {
        let (globals, group) = view.batch(size_of::<Globals>());
        Self {
            device: view.device().clone(),
            pipeline,
            globals,
            group,
            shared,
            upload: None,
            marks: Marks::default(),
            sizes: [0.0; 2],
        }
    }

    pub(crate) fn sync<V: PartialEq + 'static>(&mut self, version: V, fill: impl FnOnce(&mut L)) {
        self.upload = Some(self.shared.get(&self.device, version, fill));
    }

    /// Show `list` whatever is shown already, in the buffer of the last one if
    /// it has room.
    pub(crate) fn write(&mut self, frame: &GpuFrame<'_>, list: &L) {
        let bytes = list.bytes();
        let size = bytes.len() as u64;
        // `shared` knows the ones of `sync`, which are not to be written over.
        let last = self.upload.as_mut().and_then(Rc::get_mut);
        let room = last
            .and_then(|upload| upload.items.take())
            .filter(|items| items.size() >= size);
        let items = room.unwrap_or_else(|| {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("teksilo_gpu_kit"),
                size: size.next_power_of_two().max(1 << 10),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        frame.queue().write_buffer(&items, 0, bytes);
        self.upload = Some(Rc::new(Upload {
            version: Box::new(()),
            device: self.device.clone(),
            origin: list.origin(),
            items: Some(items),
            count: list.count(),
            styles: list.styles(),
        }));
    }

    /// [`List::styles`] of what is shown.
    pub(crate) fn styles(&self) -> u32 {
        self.upload.as_ref().map_or(0, |upload| upload.styles)
    }

    /// Set up `pass` and return how many items there are to draw.
    pub(crate) fn bind(&self, pass: &mut Pass<'_>) -> Option<u32> {
        let upload = self.upload.as_ref()?;
        let items = upload.items.as_ref()?;
        let Marks {
            selected,
            hovered,
            current,
        } = self.marks;
        let globals = Globals {
            offset: pass.offset(upload.origin),
            marks: [selected, hovered, current].map(|key| key_or(key, NO_ITEM)),
            sizes: self.sizes,
        };
        pass.queue()
            .write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, &self.group, &[]);
        pass.set_vertex_buffer(0, items.slice(..));
        Some(upload.count)
    }
}
