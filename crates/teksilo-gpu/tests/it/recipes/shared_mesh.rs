// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use teksilo::gpu::GpuSetup;
use teksilo::gpu::wgpu::{self, util::DeviceExt};

/// A mesh on the GPU, with the device it is on.
pub struct Mesh {
    pub vertices: wgpu::Buffer,
    device: wgpu::Device,
}

/// Where the views of one document find its mesh. It holds nothing on the GPU
/// itself: the mesh goes with the last view that has it. `Clone` shares it.
#[derive(Clone, Default)]
pub struct Meshes(Rc<RefCell<Vec<Weak<Mesh>>>>);

impl Meshes {
    /// Call it in `setup`, and keep what it returns in the `Resources`.
    pub fn get(&self, gpu: &GpuSetup<'_>, vertices: impl FnOnce() -> Vec<u8>) -> Rc<Mesh> {
        let mut known = self.0.borrow_mut();
        known.retain(|mesh| mesh.strong_count() > 0);
        let mut there = known.iter().filter_map(Weak::upgrade);
        if let Some(mesh) = there.find(|mesh| mesh.device == *gpu.device) {
            return mesh;
        }
        drop(there);
        let vertices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("mesh"),
                contents: &vertices(),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let mesh = Rc::new(Mesh {
            vertices,
            device: gpu.device.clone(),
        });
        known.push(Rc::downgrade(&mesh));
        mesh
    }
}
