// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The GPU tests of `teksilo-render` that run on the process-wide shared device
//! (`teksilo_render::test_support`): `cargo test -p teksilo-render --test it`,
//! filtered by module (`it live_mips::`).
//!
//! Three binaries stay apart, each for a reason of its own: `live_private_device`
//! opens a device of its own (losing the shared one would fail every other GPU test,
//! and two D3D12 WARP devices rasterizing together fault on Windows), and
//! `live_image_cost` and `wet_stroke_cost` compare timings and counts inside one process,
//! which parallel GPU tests would disturb.

mod live_image;
mod live_mips;
