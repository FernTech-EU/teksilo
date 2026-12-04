// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Render pipelines are created one at a time, process-wide.
//!
//! On D3D12 without DXC, wgpu-hal compiles shaders with FXC
//! (`d3dcompiler_47.dll`) and keeps each compiled shader, an `ID3DBlob`, in a
//! cache shared by the device: a pipeline whose shader is already there gets
//! a clone of the cached blob (an `AddRef`), and drops it (a `Release`) once
//! the pipeline exists. FXC's `ID3DBlob` does not count its references
//! atomically: two threads cloning and dropping one blob 100,000 times each
//! leave it at a count of 116 instead of 1, and eight threads corrupt the
//! heap (`0xC0000374`). Two pipelines created at once on one device from the
//! same shader can therefore free the cached blob while the cache still
//! holds it; the next pipeline to clone it reads freed memory. That is the
//! `STATUS_ACCESS_VIOLATION` and heap corruption the GPU test binaries met
//! on Windows CI (WARP, FXC), where every test thread builds a `Renderer` on
//! the process's one device; a minidump showed
//! `wgpu_hal::dx12::Device::load_shader` cloning a cached blob whose
//! interface pointer had become the bytes of a pipeline label.
//!
//! The clone and the drop both happen inside `create_render_pipeline`, so
//! creating pipelines one at a time is enough, and it costs nothing that
//! matters: pipelines are built once per renderer. It is done on every
//! backend, which keeps the rule one rule.

use std::sync::{Mutex, PoisonError};

/// [`wgpu::Device::create_render_pipeline`], never at the same time as
/// another pipeline in this process (see the module documentation). Every
/// render pipeline teksilo-render creates goes through here.
pub(crate) fn create_render_pipeline(
    device: &wgpu::Device,
    descriptor: &wgpu::RenderPipelineDescriptor<'_>,
) -> wgpu::RenderPipeline {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    device.create_render_pipeline(descriptor)
}

#[cfg(test)]
mod tests {
    /// Every render pipeline in this crate is created through
    /// [`super::create_render_pipeline`]: one made directly can race a
    /// cached FXC blob's reference count on D3D12.
    #[test]
    fn every_render_pipeline_is_created_through_the_lock() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut offenders = Vec::new();
        let mut stack = vec![src];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("read src") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs")
                    && !path.ends_with("pipeline.rs")
                {
                    let text = std::fs::read_to_string(&path).expect("read source");
                    if text.contains(".create_render_pipeline(")
                        || text.contains(".create_compute_pipeline(")
                    {
                        offenders.push(path);
                    }
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "pipelines created outside `pipeline::create_render_pipeline`: {offenders:?}"
        );
    }
}
