// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The integration tests of `teksilo-app`, one binary: `cargo test -p teksilo-app --test it`,
//! filtered by module (`it settings_pipeline::`).
//!
//! `os_window_position` and `os_taskkill` stay beside this directory as `harness = false`
//! programs: each runs winit's event loop or creates windows on the process main thread, which
//! libtest does not give a test, and a process can create the event loop once.

mod framework_bundle;
mod headless_capture_text;
mod headless_event_source;
mod i18n_headless;
mod live_image_offscreen;
mod privacy_settings_pipeline;
mod settings_pipeline;
mod telemetry_pipeline;
