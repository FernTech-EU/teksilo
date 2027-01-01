// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::OnceCell;
use std::error::Error;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use teksilo::core::Signal;
use teksilo::gpu::{GpuFrame, GpuRedraw, GpuRenderer, GpuSetup, Next, wgpu};

/// What the thread is asked to draw.
#[derive(Clone, Copy, PartialEq)]
pub struct Job {
    pub size: (u32, u32),
    pub camera: f32,
}

/// Runs on the thread, for as long as it takes. It submits its own commands.
pub type Draw = Arc<dyn Fn(&wgpu::Device, &wgpu::Queue, Job) -> wgpu::TextureView + Send + Sync>;

/// Shows the newest picture a thread has drawn.
pub struct OnAThread {
    pub camera: Signal<f32>,
    pub draw: Draw,
    /// The view's own, set once the view is made.
    pub redraw: Rc<OnceCell<GpuRedraw>>,
}

/// The newest picture, or that it could not be drawn.
type Newest = Arc<Mutex<Option<std::thread::Result<wgpu::TextureView>>>>;

/// The thread and what it has on the GPU.
pub struct Work {
    jobs: Option<Sender<Job>>,
    asked: Option<Job>,
    newest: Newest,
    blit: wgpu::util::TextureBlitter,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Work {
    fn drop(&mut self) {
        // No more jobs: the thread ends. Wait for it, because the GPU cannot be
        // opened again while it holds the device.
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl GpuRenderer for OnAThread {
    type Resources = Work;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Work, Box<dyn Error>> {
        let (jobs, to_do) = channel();
        let newest = Newest::default();
        let (device, queue) = (gpu.device.clone(), gpu.queue.clone());
        let redraw = self.redraw.get().ok_or("the view is not made yet")?.clone();
        let (draw, done) = (self.draw.clone(), newest.clone());
        let thread = std::thread::Builder::new()
            .name("picture".into())
            .spawn(move || work(&device, &queue, &to_do, &draw, &done, &redraw))?;
        Ok(Work {
            jobs: Some(jobs),
            asked: None,
            newest,
            blit: wgpu::util::TextureBlitter::new(gpu.device, gpu.target.color),
            thread: Some(thread),
        })
    }

    fn render(&mut self, work: &mut Work, frame: &mut GpuFrame<'_>) -> Next {
        let job = Job {
            size: frame.size(),
            camera: self.camera.get(),
        };
        if work.asked != Some(job)
            && let Some(jobs) = &work.jobs
        {
            jobs.send(job).expect("the thread lasts as long as this");
            work.asked = Some(job);
        }
        // Until the new one is there, the last one, stretched to the new size.
        match &*work.newest.lock().unwrap() {
            Some(Ok(picture)) => {
                let (device, to) = (frame.device(), frame.color_view());
                work.blit.copy(device, frame.encoder(), picture, to);
            }
            // The view says it failed, and the next request makes a new thread.
            Some(Err(_)) => panic!("the thread could not draw the picture"),
            None => drop(frame.begin(wgpu::Color::BLACK)),
        }
        Next::Idle
    }
}

fn work(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    jobs: &Receiver<Job>,
    draw: &Draw,
    newest: &Newest,
    redraw: &GpuRedraw,
) {
    while let Ok(mut job) = jobs.recv() {
        // The camera has moved on since: only the last job is worth drawing.
        while let Ok(later) = jobs.try_recv() {
            job = later;
        }
        let picture = catch_unwind(AssertUnwindSafe(|| draw(device, queue, job)));
        *newest.lock().unwrap() = Some(picture);
        redraw.request();
    }
}
