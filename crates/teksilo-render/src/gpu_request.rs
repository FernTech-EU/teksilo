// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Opening the GPU: what Teksilo asks of a device, and what the application
//! adds to it. Every device of the process is opened here, a window's first
//! one, the one that replaces a lost one, and the offscreen one.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// What an application would like the GPU to have, beyond what Teksilo needs:
/// wgpu features and higher limits for the renderer of a `GpuView`.
///
/// Everything here is a wish. The GPU is opened with what it has of it, so that
/// the window opens on any machine. A renderer that cannot do without looks at
/// `device.features()` or `device.limits()` in its `setup`, and refuses with
/// its own words.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuRequest {
    features: wgpu::Features,
    limits: Option<wgpu::Limits>,
}

impl GpuRequest {
    /// A request for nothing more.
    pub fn new() -> Self {
        Self::default()
    }

    /// Ask for `features`, added to those asked for before. Experimental ones
    /// are left out: wgpu only gives them to code that promises, in `unsafe`,
    /// to live with their faults.
    pub fn features(mut self, features: wgpu::Features) -> Self {
        self.features |= features - wgpu::Features::all_experimental_mask();
        self
    }

    /// Ask for `limits`. Where others were asked for, and for what Teksilo
    /// itself needs, the better of each counts.
    pub fn limits(mut self, limits: wgpu::Limits) -> Self {
        self.limits = Some(match self.limits {
            Some(asked) => asked.or_better_values_from(&limits),
            None => limits,
        });
        self
    }

    /// Add this to what the process asks of every GPU it opens from now on.
    // Used by teksilo (the builder's `gpu_request`).
    #[doc(hidden)]
    pub fn ask(self) {
        let mut process = process();
        let mut asked = process.asked.clone().features(self.features);
        if let Some(limits) = self.limits {
            asked = asked.limits(limits);
        }
        if process.opened && asked != process.asked {
            let late = "a GpuRequest made once the GPU is open: make it before the first window";
            drop(process);
            debug_assert!(false, "{late}");
            eprintln!("teksilo-render: {late}");
            return;
        }
        process.asked = asked;
    }

    /// The part of it a GPU has, with what Teksilo needs.
    fn on(
        &self,
        features: wgpu::Features,
        limits: &wgpu::Limits,
    ) -> (wgpu::Features, wgpu::Limits) {
        let mut asked = floor(limits.clone());
        if let Some(wished) = &self.limits {
            asked = asked
                .or_better_values_from(wished)
                .or_worse_values_from(limits);
        }
        (self.features & features, asked)
    }
}

struct Process {
    asked: GpuRequest,
    /// Whether a GPU was opened: what is asked later would not be heard.
    opened: bool,
}

fn process() -> MutexGuard<'static, Process> {
    static PROCESS: Mutex<Process> = Mutex::new(Process {
        asked: GpuRequest {
            features: wgpu::Features::empty(),
            limits: None,
        },
        opened: false,
    });
    PROCESS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The limits Teksilo asks a device for.
///
/// Deliberately **not** [`wgpu::Limits::default`]. That set demands eight
/// colour attachments, 64 KiB uniform bindings and 8192-pixel textures. This
/// renderer draws every pass into a *single* colour attachment, binds at most
/// 8 KiB of uniforms (128 animation slots of 64 bytes) and caps its path atlas
/// at 4096 pixels. The headroom was inherited from the default, never needed.
///
/// On GLES-3.1 class hardware that headroom is not merely unused, it is
/// refused: a Raspberry Pi 4's V3D driver allows four colour attachments, so
/// `default()` failed device creation outright and the app could not open a
/// window at all.
///
/// `downlevel_defaults` is wgpu's GLES-3.1 floor, which is exactly that class
/// of hardware. `using_resolution` lifts the three texture-dimension limits
/// back to whatever this adapter really supports, because the path atlas grows
/// past the 2048-pixel downlevel cap.
fn floor(adapter_limits: wgpu::Limits) -> wgpu::Limits {
    wgpu::Limits::downlevel_defaults().using_resolution(adapter_limits)
}

/// Open a device on `adapter` with what the application asked for, as far as
/// the adapter has it; else with what Teksilo needs ([`floor`]); else with
/// whatever the adapter itself reports.
///
/// The last one is not redundant. `downlevel_defaults` is a floor for a *class*
/// of hardware, not a promise about any given adapter. Anything below GLES 3.1
/// (an old GL driver, a constrained software rasterizer) can sit under it on a
/// field `using_resolution` does not lift, and then the principled ask fails
/// for the same reason `default()` did on the Pi. `adapter.limits()` is by
/// construction the most that adapter can give, so it cannot be refused on
/// limit grounds; a request that still fails has a real problem rather than a
/// mis-sized ask, and that is the error worth propagating.
// Used by teksilo-platform (a window's GPU).
#[doc(hidden)]
pub async fn open_device(
    adapter: &wgpu::Adapter,
    label: &'static str,
) -> Result<(wgpu::Device, wgpu::Queue), wgpu::RequestDeviceError> {
    let asked = {
        let mut process = process();
        process.opened = true;
        process.asked.clone()
    };
    let open = |required_features, required_limits| {
        adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some(label),
            required_features,
            required_limits,
            ..Default::default()
        })
    };
    let most = adapter.limits();
    let needed = floor(most.clone());
    let (features, limits) = asked.on(adapter.features(), &most);
    if !features.is_empty() || limits != needed {
        match open(features, limits).await {
            Ok(opened) => return Ok(opened),
            Err(error) => eprintln!(
                "teksilo-render: the GPU refused what the application asked for ({error}); \
                 opening it with what Teksilo needs"
            ),
        }
    }
    match open(wgpu::Features::empty(), needed).await {
        Ok(opened) => Ok(opened),
        Err(error) => {
            // Say why we dropped to the adapter's own limits: a silent
            // fallback turns "this GPU is below the GLES-3.1 floor" into an
            // unexplained difference in behaviour between two machines.
            eprintln!(
                "teksilo-render: downlevel device limits refused ({error}); \
                 retrying with the adapter's own limits"
            );
            open(wgpu::Features::empty(), most).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_add_up_and_are_cut_to_what_the_gpu_has() {
        use wgpu::Features as F;
        let storage = |n| wgpu::Limits {
            max_storage_buffers_per_shader_stage: n,
            ..wgpu::Limits::downlevel_defaults()
        };
        let uniforms = wgpu::Limits {
            max_uniform_buffer_binding_size: 1 << 16,
            min_uniform_buffer_offset_alignment: 64,
            ..wgpu::Limits::downlevel_defaults()
        };
        let request = GpuRequest::new()
            .features(F::POLYGON_MODE_LINE | F::EXPERIMENTAL_RAY_QUERY)
            .features(F::TIMESTAMP_QUERY)
            .limits(storage(12))
            .limits(uniforms);
        let adapter = wgpu::Limits {
            max_storage_buffers_per_shader_stage: 8,
            ..wgpu::Limits::default()
        };
        let (features, limits) = request.on(F::POLYGON_MODE_LINE | F::SHADER_F64, &adapter);
        assert_eq!(features, F::POLYGON_MODE_LINE);
        assert_eq!(limits.max_storage_buffers_per_shader_stage, 8);
        assert_eq!(limits.max_uniform_buffer_binding_size, 1 << 16);
        assert_eq!(limits.min_uniform_buffer_offset_alignment, 256);
        assert!(limits.check_limits(&adapter), "nothing it has not");

        let (features, _) = request.on(F::all(), &adapter);
        assert_eq!(features, F::POLYGON_MODE_LINE | F::TIMESTAMP_QUERY);
    }

    #[test]
    fn a_request_takes_nothing_from_what_teksilo_needs() {
        let adapter = wgpu::Limits::default();
        let none = GpuRequest::new();
        assert_eq!(
            none.on(wgpu::Features::all(), &adapter).1,
            floor(adapter.clone())
        );
        let little = GpuRequest::new().limits(wgpu::Limits::downlevel_webgl2_defaults());
        let (_, limits) = little.on(wgpu::Features::empty(), &adapter);
        assert!(floor(adapter).check_limits(&limits));
    }

    /// A Raspberry Pi 4's V3D driver in the fields that matter here: four
    /// colour attachments and 4096-pixel textures. This is the adapter the
    /// crash report came from.
    fn pi4_class_limits() -> wgpu::Limits {
        wgpu::Limits {
            max_texture_dimension_1d: 4096,
            max_texture_dimension_2d: 4096,
            max_texture_dimension_3d: 256,
            max_color_attachments: 4,
            ..wgpu::Limits::downlevel_defaults()
        }
    }

    #[test]
    fn the_default_limits_are_refused_by_gles_class_hardware() {
        // The bug, stated as a test: this is what the window used to ask for,
        // and `check_limits` is the same comparison wgpu makes inside
        // `request_device`. If this ever starts passing, wgpu changed its
        // defaults and the fallback below is what keeps us honest.
        assert!(
            !wgpu::Limits::default().check_limits(&pi4_class_limits()),
            "the wgpu default limits are supposed to over-ask for a Pi-4 class \
             adapter; that refusal is the crash this module exists to prevent"
        );
    }

    #[test]
    fn the_window_ask_is_satisfiable_on_gles_class_hardware() {
        let adapter = pi4_class_limits();
        assert!(
            floor(adapter.clone()).check_limits(&adapter),
            "a Pi-4 class adapter must be able to grant what a window asks for"
        );
    }

    #[test]
    fn the_window_never_asks_past_the_downlevel_floor() {
        // The regression pin: whatever the adapter offers, every limit that is
        // not a texture dimension stays at the GLES-3.1 floor. Re-introducing
        // `Limits::default()` fails here on a developer's desktop rather than
        // only on a reviewer's Raspberry Pi.
        let generous = wgpu::Limits::default();
        let asked = floor(generous.clone());
        let least = wgpu::Limits::downlevel_defaults();

        assert_eq!(asked.max_color_attachments, least.max_color_attachments);
        assert_eq!(
            asked.max_uniform_buffer_binding_size,
            least.max_uniform_buffer_binding_size
        );
        assert_eq!(
            asked.max_inter_stage_shader_variables,
            least.max_inter_stage_shader_variables
        );
        assert_eq!(
            asked.max_storage_buffers_per_shader_stage,
            least.max_storage_buffers_per_shader_stage
        );
        assert_ne!(
            asked, generous,
            "asking for the full default set is exactly the regression"
        );
    }

    #[test]
    fn texture_dimensions_follow_the_adapter() {
        // `downlevel_defaults` caps 2D textures at 2048 and the path atlas
        // grows to 4096, so the resolution limits, and only those, are lifted
        // to whatever the adapter really offers.
        const PATH_ATLAS_MAX: u32 = 4096;

        for adapter in [pi4_class_limits(), wgpu::Limits::default()] {
            let asked = floor(adapter.clone());
            assert_eq!(
                asked.max_texture_dimension_1d,
                adapter.max_texture_dimension_1d
            );
            assert_eq!(
                asked.max_texture_dimension_2d,
                adapter.max_texture_dimension_2d
            );
            assert_eq!(
                asked.max_texture_dimension_3d,
                adapter.max_texture_dimension_3d
            );
            assert!(
                asked.max_texture_dimension_2d >= PATH_ATLAS_MAX,
                "the path atlas grows to {PATH_ATLAS_MAX}; a device that cannot \
                 hold it would fail on a path-heavy frame instead of at startup"
            );
        }
    }

    #[test]
    fn the_floor_still_covers_what_the_renderer_binds() {
        // What the renderer actually needs, so that lowering the ask further
        // fails here rather than in a frame. 128 animation slots of 64 bytes
        // is the largest uniform binding; every render pass has exactly one
        // colour attachment.
        const ANIM_UNIFORM_BYTES: u64 = 128 * 64;
        let asked = floor(pi4_class_limits());

        assert!(asked.max_color_attachments >= 1);
        assert!(asked.max_uniform_buffer_binding_size >= ANIM_UNIFORM_BYTES);
    }
}
