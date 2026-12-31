// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Runs a [`GpuRenderer`] for the window's renderer: when to draw, the
//! textures it draws to, keeping its failures to itself, and letting go of
//! everything on a device that was lost.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::time::{Duration, Instant};

use teksilo_canvas::Size;
use teksilo_core::Signal;
use teksilo_render::gpu_reclaim::flag_device;
use teksilo_render::gpu_scratch::{Scratch, ScratchKey};
use teksilo_render::{DeviceHealth, GpuContentSource, GpuPicture, GpuPictureRequest};

use crate::redraw::GpuRedraw;
use crate::{GpuFrame, GpuRenderer, GpuSetup, GpuStatus, GpuTarget, Next};

pub(crate) const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Two losses this close may be the renderer's doing: a shader that never ends
/// loses the device again as soon as it runs on the next one.
const SUSPECT_WITHIN: Duration = Duration::from_secs(60);

/// A renderer with what it made on the device, its type erased.
trait Runner {
    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<(), String>;
    fn render(&mut self, frame: &mut GpuFrame<'_>) -> Next;
    fn release(&mut self);
}

struct Mounted<R: GpuRenderer> {
    renderer: R,
    resources: Option<R::Resources>,
}

impl<R: GpuRenderer> Runner for Mounted<R> {
    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<(), String> {
        // First: the old ones are freed before the new ones are made.
        self.resources = None;
        self.resources = Some(self.renderer.setup(gpu).map_err(|e| e.to_string())?);
        Ok(())
    }

    fn render(&mut self, frame: &mut GpuFrame<'_>) -> Next {
        match &mut self.resources {
            Some(resources) => self.renderer.render(resources, frame),
            None => Next::Idle,
        }
    }

    fn release(&mut self) {
        self.resources = None;
    }
}

pub(crate) struct Host {
    runner: RefCell<Box<dyn Runner>>,
    pub(crate) name: RefCell<String>,
    pub(crate) target: Cell<GpuTarget>,
    pub(crate) opaque: Cell<bool>,
    pub(crate) redraw: GpuRedraw,
    pub(crate) status: Signal<GpuStatus>,
    pub(crate) renders: Cell<u64>,
    /// The view's size in logical points, as last painted.
    pub(crate) size: Cell<Size>,
    /// When [`Next::At`] asked to run again, and the window's timer.
    pub(crate) due: Cell<Option<Instant>>,
    pub(crate) wake_at: RefCell<Option<Rc<Cell<Option<Instant>>>>>,
    /// The device the resources and the picture are on.
    device: RefCell<Option<wgpu::Device>>,
    /// Whether the renderer is set up on it.
    set_up: Cell<bool>,
    /// Whether it refused to be: another size would change nothing to that.
    refused: Cell<bool>,
    /// The size and scale last drawn or tried: a renderer that fails is not
    /// run again until something changes.
    tried: Cell<Option<((u32, u32), f32)>>,
    picture: RefCell<Option<Picture>>,
    /// When the last device was lost under the renderer.
    lost_at: Cell<Option<Instant>>,
}

/// The picture, and what it was drawn for. The other textures it needs are
/// taken for the time of its drawing only.
struct Picture {
    size: (u32, u32),
    target: GpuTarget,
    color: wgpu::TextureView,
}

impl Picture {
    fn new(device: &wgpu::Device, size: (u32, u32), target: GpuTarget) -> Self {
        use wgpu::TextureUsages as Usage;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gpu_view_color"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: target.color,
            usage: Usage::RENDER_ATTACHMENT
                | Usage::TEXTURE_BINDING
                | Usage::COPY_SRC
                | Usage::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Self {
            size,
            target,
            color: texture.create_view(&Default::default()),
        }
    }

    /// The multisampled and the depth textures it is drawn with.
    fn scratches(&self) -> [Option<ScratchKey>; 2] {
        let GpuTarget {
            color,
            depth,
            samples,
        } = self.target;
        let key = |format| ScratchKey {
            size: self.size,
            format,
            samples,
        };
        [(samples > 1).then(|| key(color)), depth.map(key)]
    }

    fn forget_scratches(&self, health: &DeviceHealth) {
        for key in self.scratches().into_iter().flatten() {
            Scratch::forget(health, key);
        }
    }
}

impl Host {
    pub(crate) fn new(renderer: impl GpuRenderer) -> Self {
        Self {
            runner: RefCell::new(Box::new(Mounted {
                renderer,
                resources: None,
            })),
            name: RefCell::default(),
            target: Cell::new(GpuTarget {
                color: COLOR,
                depth: None,
                samples: 1,
            }),
            opaque: Cell::new(true),
            redraw: GpuRedraw::new(),
            status: Signal::new(GpuStatus::Preparing),
            renders: Cell::new(0),
            size: Cell::new(Size::ZERO),
            due: Cell::new(None),
            wake_at: RefCell::new(None),
            device: RefCell::new(None),
            set_up: Cell::new(false),
            refused: Cell::new(false),
            tried: Cell::new(None),
            picture: RefCell::new(None),
            lost_at: Cell::new(None),
        }
    }

    /// Ask again for a moment that came, wait more for one that did not.
    pub(crate) fn tick(&self, now: Instant) {
        match self.due.get() {
            Some(due) if due <= now => {
                self.due.set(None);
                self.redraw.request();
            }
            Some(due) => self.wake(due),
            None => {}
        }
    }

    fn wake(&self, at: Instant) {
        if let Some(slot) = &*self.wake_at.borrow() {
            teksilo_core::wake::request_wake_at(slot, at);
        }
    }

    fn render(&self, request: &GpuPictureRequest<'_>) {
        let GpuPictureRequest {
            device,
            queue,
            health,
            size,
            scale,
        } = *request;
        let target = self.target.get();
        if self.device.borrow().as_ref() != Some(device) {
            *self.picture.borrow_mut() = None;
            *self.device.borrow_mut() = Some(device.clone());
            self.set_up.set(false);
        }
        self.tried.set(Some((size, scale)));
        self.due.set(None);
        self.refused.set(false);

        let submission = Cell::new(None);
        let drawn = contained(device, || {
            let mut runner = self.runner.borrow_mut();
            if !self.set_up.get() {
                let set_up = runner.setup(&GpuSetup {
                    device,
                    queue,
                    target,
                });
                self.refused.set(set_up.is_err());
                set_up?;
                self.set_up.set(true);
            }
            // Kept aside until the picture is drawn: when it fails, the last
            // good one stays.
            let held = self.picture.borrow();
            let fresh = match &*held {
                Some(p) if p.size == size && p.target == target => None,
                last => {
                    if let Some(last) = last {
                        last.forget_scratches(health);
                    }
                    Some(Picture::new(device, size, target))
                }
            };
            let picture = fresh.as_ref().or(held.as_ref());
            let picture = picture.expect("made above when none is held");
            let scratches = picture
                .scratches()
                .map(|key| Some(Scratch::take(health, device, key?)));
            let [multisampled, depth] = scratches.each_ref();
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("gpu_view"),
            });
            self.renders.set(self.renders.get() + 1);
            let next = runner.render(&mut GpuFrame {
                device,
                queue,
                encoder: &mut encoder,
                color: &picture.color,
                multisampled: multisampled.as_ref().map(Scratch::view),
                depth: depth.as_ref().map(Scratch::view),
                size,
                scale,
            });
            // Its own submission: an invalid one never reaches the window's.
            submission.set(queue.submit([encoder.finish()]));
            drop(held);
            Ok((fresh, scratches, next))
        });

        match drawn {
            Ok((fresh, scratches, next)) => {
                let submission = submission.take();
                for scratch in scratches.into_iter().flatten() {
                    scratch.keep(submission.clone());
                }
                if let Some(fresh) = fresh {
                    *self.picture.borrow_mut() = Some(fresh);
                }
                self.set_status(GpuStatus::Ready);
                match next {
                    Next::Idle => {}
                    Next::NextFrame => self.redraw.request(),
                    Next::At(at) => {
                        self.due.set(Some(at));
                        self.wake(at);
                    }
                }
            }
            Err(message) => {
                // Whatever it built may be half there.
                self.set_up.set(false);
                self.runner.borrow_mut().release();
                // The textures it drew in went with the failure.
                if let Some(submission) = submission.take() {
                    flag_device(health, device, submission);
                }
                eprintln!(
                    "teksilo-gpu: the renderer of GpuView {:?} failed: {message}",
                    self.name.borrow()
                );
                self.set_status(GpuStatus::Failed(message));
            }
        }
    }

    /// Publish `status`, and wake the window for the widgets that show it.
    fn set_status(&self, status: GpuStatus) {
        if self.status.get() != status {
            self.status.set(status);
            self.redraw.trigger().request_repaint();
        }
    }
}

impl GpuContentSource for Host {
    fn picture(&self, request: &GpuPictureRequest<'_>) -> Option<GpuPicture> {
        let asked = self.redraw.take();
        let moved = !self.refused.get() && self.tried.get() != Some((request.size, request.scale));
        let elsewhere = matches!(&*self.device.borrow(), Some(d) if d != request.device);
        if asked || moved || elsewhere {
            self.render(request);
        }
        self.picture.borrow().as_ref().map(|p| GpuPicture {
            view: p.color.clone(),
            opaque: self.opaque.get(),
        })
    }

    fn device_lost(&self, device: &wgpu::Device) {
        if self.device.borrow().as_ref() != Some(device) {
            return;
        }
        *self.device.borrow_mut() = None;
        *self.picture.borrow_mut() = None;
        self.set_up.set(false);
        self.runner.borrow_mut().release();
        self.due.set(None);

        let now = Instant::now();
        let before = self.lost_at.replace(Some(now));
        if before.is_some_and(|at| now.duration_since(at) < SUSPECT_WITHIN) {
            // Not run again by itself, or a renderer that loses every device
            // would leave the application without a window to draw.
            self.redraw.take();
            let reason = "the GPU was lost twice within a minute";
            eprintln!(
                "teksilo-gpu: GpuView {:?} waits for a redraw request: {reason}",
                self.name.borrow()
            );
            self.set_status(GpuStatus::Failed(reason.into()));
        } else {
            self.set_status(GpuStatus::Preparing);
            self.redraw.request();
        }
    }
}

/// Run `f` so that what it does wrong stays here: a validation, memory or
/// internal error on the device, or a panic, comes back as a message, as the
/// one it returns does. A program built with `panic = "abort"` still ends on a
/// panic.
fn contained<R>(device: &wgpu::Device, f: impl FnOnce() -> Result<R, String>) -> Result<R, String> {
    let scopes = [
        wgpu::ErrorFilter::Validation,
        wgpu::ErrorFilter::OutOfMemory,
        wgpu::ErrorFilter::Internal,
    ]
    .map(|filter| device.push_error_scope(filter));
    let result = catch_unwind(AssertUnwindSafe(f));
    let mut error = None;
    for scope in scopes.into_iter().rev() {
        // Resolved at once on a native device.
        if let Some(e) = pollster::block_on(scope.pop()) {
            error.get_or_insert(e.to_string());
        }
    }
    match (result, error) {
        (Err(panic), _) => Err(panic
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "it panicked".into())),
        (Ok(Ok(_)), Some(error)) => Err(error),
        (Ok(result), _) => result,
    }
}
