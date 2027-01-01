// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

// The recipes are written as an application writes them, with `teksilo::gpu`.
extern crate self as teksilo;
pub use teksilo_core as core;
pub use teksilo_gpu as gpu;

mod canvas;
mod gpu_view;
mod read_back;
mod recipes;
