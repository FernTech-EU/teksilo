// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! [`gpu_request`](TeksiloAppBuilderGpuExt::gpu_request) on a
//! [`TeksiloAppBuilder`].

use teksilo_app::TeksiloAppBuilder;
use teksilo_gpu::GpuRequest;

/// What the builder of an application with a [`GpuView`](teksilo_gpu::GpuView)
/// has besides.
pub trait TeksiloAppBuilderGpuExt {
    /// Ask the GPU for wgpu features and limits Teksilo does not need itself.
    /// Several requests add up, so that a library can make its own. The window
    /// opens even where the GPU has none of it.
    ///
    /// ```no_run
    /// use teksilo::gpu::{GpuRequest, wgpu};
    /// use teksilo::prelude::*;
    ///
    /// TeksiloAppBuilder::new()
    ///     .theme(intui::light())
    ///     .gpu_request(GpuRequest::new().features(wgpu::Features::POLYGON_MODE_LINE))
    /// # ;
    /// ```
    fn gpu_request(self, request: GpuRequest) -> Self;
}

impl TeksiloAppBuilderGpuExt for TeksiloAppBuilder {
    fn gpu_request(self, request: GpuRequest) -> Self {
        request.ask();
        self
    }
}
