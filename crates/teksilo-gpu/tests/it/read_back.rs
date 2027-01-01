// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! What comes back from the GPU while the window rests: the bytes a renderer
//! asks for, and a picture exported at another size. What a lost GPU does to
//! them is in `memory_at_rest`, which has a device of its own to lose.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use teksilo_core::Signal;
use teksilo_gpu::{GpuExport, GpuFrame, GpuImage, GpuStatus, GpuTarget, Next, wgpu};
use teksilo_render::gpu_reclaim::gpu_turn;

use crate::gpu_view::{H, W, Window, pixel};

type Answer = Result<GpuImage, String>;

/// Turn the event loop, which draws nothing, until `done`.
fn turn_until(done: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    while !done() {
        assert!(Instant::now() < end, "no answer");
        gpu_turn(Instant::now());
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Turn the event loop long enough for what is there to come.
fn turn_for_all(w: &Window) {
    w.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU answers");
    for _ in 0..20 {
        gpu_turn(Instant::now());
    }
}

fn buffer(frame: &GpuFrame<'_>, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    frame.device().create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 256,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The object under each half of the picture, 7 on the left and 9 on the right,
/// drawn in a texture of ids as a picking renderer does. Returns the one at
/// `at`, in the first four bytes of a buffer.
fn id_at(frame: &mut GpuFrame<'_>, at: (u32, u32)) -> wgpu::Buffer {
    let (width, height) = frame.size();
    let ids = frame.device().create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R32Uint,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = ids.create_view(&Default::default());
    let pipeline = crate::gpu_view::pipeline(
        frame.device(),
        "@vertex fn v(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
            return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.5, 1.0);
        }
        @fragment fn f(@builtin(position) p: vec4f) -> @location(0) u32 {
            return select(9u, 7u, p.x < 40.0);
        }",
        wgpu::TextureFormat::R32Uint.into(),
        None,
        1,
    );
    let out = buffer(frame, wgpu::BufferUsages::COPY_SRC);
    let encoder = frame.encoder();
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &view,
            resolve_target: None,
            depth_slice: None,
            ops: Default::default(),
        })],
        ..Default::default()
    });
    pass.set_pipeline(&pipeline);
    pass.draw(0..3, 0..1);
    drop(pass);
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            origin: wgpu::Origin3d {
                x: at.0,
                y: at.1,
                z: 0,
            },
            ..ids.as_image_copy()
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &out,
            layout: Default::default(),
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    out
}

#[test]
fn a_renderer_hears_what_is_under_the_pointer_while_the_window_rests() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let pointer = Signal::new((10, 20));
    let hovered = Signal::new(0_u32);
    *w.script.then.borrow_mut() = Some(Box::new({
        let (pointer, hovered) = (pointer.clone(), hovered.clone());
        move |frame, _| {
            let ids = id_at(frame, pointer.get());
            let hovered = hovered.clone();
            frame.read_back(&ids, 0..4, move |bytes| {
                hovered.set(u32::from_ne_bytes(bytes.try_into().unwrap()));
            });
        }
    }));
    w.settle();
    let wakes = w.waker.count();
    turn_until(|| hovered.get() == 7);
    assert_eq!(w.view.renders(), 1, "no picture was drawn for it");
    assert_eq!(w.waker.count(), wakes, "and no frame was asked for");

    pointer.set((60, 20));
    w.view.redraw().request();
    w.settle();
    turn_until(|| hovered.get() == 9);
    assert_eq!(w.view.renders(), 2);
}

#[test]
fn answers_come_in_order_with_the_bytes_of_their_moment() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let heard: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
    *w.script.then.borrow_mut() = Some(Box::new({
        let heard = heard.clone();
        move |frame, _| {
            let values = buffer(frame, wgpu::BufferUsages::COPY_SRC);
            let ones = buffer(frame, wgpu::BufferUsages::COPY_SRC);
            frame.queue().write_buffer(&values, 0, &[2; 16]);
            frame.queue().write_buffer(&ones, 0, &[1; 16]);
            for range in [0..8, 4..8, 12..16] {
                let heard = heard.clone();
                frame.read_back(&values, range, move |bytes| {
                    heard.borrow_mut().push(bytes.to_vec());
                });
                frame
                    .encoder()
                    .copy_buffer_to_buffer(&ones, 0, &values, 0, 8);
            }
        }
    }));
    w.settle();
    turn_until(|| heard.borrow().len() == 3);
    assert_eq!(*heard.borrow(), [vec![2; 8], vec![1; 4], vec![2; 4]]);
}

/// An application that catches the panic, as the loop does not, loses the one
/// answer.
#[test]
fn an_answer_that_panics_leaves_the_others() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let heard: Rc<RefCell<Vec<u32>>> = Rc::default();
    *w.script.then.borrow_mut() = Some(Box::new({
        let heard = heard.clone();
        move |frame, _| {
            let values = buffer(frame, wgpu::BufferUsages::COPY_SRC);
            for i in 0..3 {
                let heard = heard.clone();
                frame.read_back(&values, 0..4, move |_| {
                    heard.borrow_mut().push(i);
                    assert!(i != 0, "the first one is broken");
                });
            }
        }
    }));
    w.settle();
    w.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU answers");
    let turn = || gpu_turn(Instant::now());
    assert!(std::panic::catch_unwind(turn).is_err());
    assert_eq!(*heard.borrow(), [0]);
    assert!(turn());
    assert_eq!(*heard.borrow(), [0, 1, 2]);
    assert!(!turn());
}

#[test]
fn an_answer_nobody_waits_for_is_dropped() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let heard = Rc::new(Cell::new(0));
    let fails = Rc::new(Cell::new(true));
    *w.script.then.borrow_mut() = Some(Box::new({
        let (heard, fails) = (heard.clone(), fails.clone());
        move |frame, _| {
            let values = buffer(frame, wgpu::BufferUsages::COPY_SRC);
            let heard = heard.clone();
            frame.read_back(&values, 0..4, move |_| heard.set(heard.get() + 1));
            assert!(!fails.get(), "after asking");
        }
    }));
    let waiting = Rc::strong_count(&heard);
    w.settle();
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    assert_eq!(Rc::strong_count(&heard), waiting, "the picture failed");

    fails.set(false);
    w.view.redraw().request();
    w.settle();
    assert_eq!(Rc::strong_count(&heard), waiting + 1);
    let device = w.device.clone();
    drop(w);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    gpu_turn(Instant::now());
    assert_eq!(Rc::strong_count(&heard), 1, "the view went away");
    assert_eq!(heard.get(), 0);
}

#[test]
fn a_mistaken_read_back_is_a_failure_of_the_view() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let usages = wgpu::BufferUsages::COPY_SRC;
    for (usage, range, why) in [
        (wgpu::BufferUsages::VERTEX, 0..4, "COPY_SRC"),
        (usages, 2..6, "lign"),
        (usages, 252..260, "overrun"),
        (usages, 4..4, "nothing to read back in 4..4"),
    ] {
        *w.script.then.borrow_mut() = Some(Box::new(move |frame, _| {
            let values = buffer(frame, usage);
            frame.read_back(&values, range.clone(), |_| unreachable!());
        }));
        w.view.redraw().request();
        w.settle();
        let GpuStatus::Failed(message) = w.view.status().get() else {
            panic!("{why}: {:?}", w.view.status().get());
        };
        assert!(message.contains(why), "{message}");
    }
    turn_for_all(&w);
}

// ── An image at any size ──

/// Export, and return where the answer will be.
fn export(w: &Window, export: GpuExport) -> Rc<RefCell<Option<Answer>>> {
    let answer = Rc::new(RefCell::new(None));
    w.view.export(export, {
        let answer = answer.clone();
        move |image| {
            assert!(
                answer.borrow_mut().replace(image).is_none(),
                "answered once"
            );
        }
    });
    assert!(answer.borrow().is_none(), "never before it returns");
    answer
}

fn exported(w: &Window, asked: GpuExport) -> Answer {
    let answer = export(w, asked);
    turn_until(|| answer.borrow().is_some());
    answer.take().unwrap()
}

#[test]
fn an_export_at_the_size_of_the_screen_is_the_screen() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let screen = w.frame();
    w.settle();
    let wakes = w.waker.count();
    let image = exported(&w, GpuExport::new(W, H)).unwrap();
    assert_eq!((image.width, image.height), (W, H));
    assert!(image.rgba == screen);
    assert_eq!(w.view.renders(), 1, "it is not a render of the view");
    assert_eq!(w.waker.count(), wakes, "nor a frame of the window");
    assert_eq!(w.script.setups.get(), 1, "with the resources it has");

    // Hidden, a view has no picture to make for the screen. It still exports.
    w.shown.set(false);
    w.frame();
    assert!(exported(&w, GpuExport::new(W, H)).unwrap().rgba == screen);
}

/// A pass of the renderer's own, as the guide says to write one.
fn own_pass(frame: &mut GpuFrame<'_>, _: GpuTarget) {
    let pipeline = crate::gpu_view::pipeline(
        frame.device(),
        "struct V { @builtin(position) p: vec4f, @location(0) q: vec2f }
        @vertex fn v(@builtin(vertex_index) i: u32) -> V {
            let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
            return V(vec4f(q, 0.5, 1.0), q);
        }
        @fragment fn f(v: V) -> @location(0) vec4f {
            if length(v.q) > 0.5 { discard; }
            return vec4f(1.0);
        }",
        wgpu::TextureFormat::Rgba8UnormSrgb.into(),
        None,
        1,
    );
    let (view, [x, y, width, height]) = (frame.color_view(), frame.viewport());
    let mut pass = frame
        .encoder()
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    pass.set_viewport(x, y, width, height, 0.0, 1.0);
    pass.set_pipeline(&pipeline);
    pass.draw(0..3, 0..1);
}

#[test]
fn a_large_export_is_drawn_in_tiles_that_make_one_picture() {
    const LARGE: (u32, u32) = (2100, 2060);
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    *w.script.then.borrow_mut() = Some(Box::new(own_pass));
    let whole = w.frame_at(LARGE.0, LARGE.1);
    w.script.sizes.borrow_mut().clear();
    let image = exported(&w, GpuExport::new(LARGE.0, LARGE.1)).unwrap();
    assert_eq!(*w.script.sizes.borrow(), [LARGE; 4], "one size, four tiles");
    // The window draws the picture through a filter, and a software GPU rounds
    // there by one level beside an edge. A pixel out of place is 255 away.
    assert_eq!(image.rgba.len(), whole.len());
    assert!(
        (image.rgba.iter().zip(&whole)).all(|(tile, screen)| tile.abs_diff(*screen) <= 1),
        "a tile differs from the screen"
    );

    // And the view goes on at its own size.
    let small = w.frame();
    assert_eq!(pixel(&small, 2, 30), [255, 0, 0, 255]);
}

#[test]
fn the_image_is_of_the_moment_it_was_asked_for() {
    let camera = Signal::new(0.0);
    let Some(mut w) = Window::open(|v| v.redraw_on(&camera)) else {
        return;
    };
    let seen = Rc::new(RefCell::new(Vec::new()));
    *w.script.then.borrow_mut() = Some(Box::new({
        let (camera, seen) = (camera.clone(), seen.clone());
        move |frame, _| {
            let blue = camera.get();
            frame.begin(wgpu::Color {
                b: blue,
                a: 0.25,
                ..wgpu::Color::BLACK
            });
            seen.borrow_mut().push((frame.scale(), frame.viewport()));
            let values = buffer(frame, wgpu::BufferUsages::COPY_SRC);
            frame.read_back(&values, 0..4, |_| ());
        }
    }));
    w.frame();
    seen.take();
    // It asks for the next frame, which is no business of an export.
    w.script.next.borrow_mut().push(Next::NextFrame);
    let wakes = w.waker.count();
    let answer = export(&w, GpuExport::new(2050, 3).scale(3.125));
    assert_eq!(w.waker.count(), wakes);
    camera.set(1.0);
    assert_eq!(pixel(&w.frame(), 2, 2)[2], 255, "the window goes on");
    turn_until(|| answer.borrow().is_some());
    let image = answer.take().unwrap().unwrap();
    assert!(
        image
            .rgba
            .as_chunks()
            .0
            .iter()
            .all(|p| *p == [0, 0, 0, 255])
    );
    let seen = seen.borrow();
    assert_eq!(seen[0], (3.125, [0.0, 0.0, 2050.0, 3.0]));
    assert_eq!(seen[1], (3.125, [-2048.0, 0.0, 2050.0, 3.0]));
    assert_eq!(seen[2], (1.0, [0.0, 0.0, W as f32, H as f32]));
}

#[test]
fn a_transparent_view_exports_its_alpha() {
    let Some(mut w) = Window::open(|v| v.transparent()) else {
        return;
    };
    *w.script.then.borrow_mut() = Some(Box::new(|frame, _| {
        frame.begin(wgpu::Color {
            r: 0.25,
            g: 0.0,
            b: 0.0,
            a: 0.25,
        });
    }));
    w.frame();
    let image = exported(&w, GpuExport::new(2, 2)).unwrap();
    assert!(
        image
            .rgba
            .as_chunks()
            .0
            .iter()
            .all(|p| *p == [137, 0, 0, 64])
    );
}

#[test]
fn a_turn_of_the_event_loop_takes_one_tile() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.frame();
    let answer = export(&w, GpuExport::new(2049, 2049));
    w.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU answers");
    for _ in 0..3 {
        gpu_turn(Instant::now());
        assert!(answer.borrow().is_none());
    }
    gpu_turn(Instant::now());
    assert!(answer.take().unwrap().is_ok());
}

#[test]
fn an_export_that_cannot_be_says_why_and_the_view_keeps_its_picture() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let why = |w: &Window, asked| exported(w, asked).unwrap_err();
    let small = GpuExport::new(W, H);
    assert!(why(&w, small).contains("no picture yet"));
    w.script.panic.set(true);
    w.settle();
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    assert!(
        why(&w, small).contains("no picture yet"),
        "the first failed"
    );
    w.script.panic.set(false);
    w.view.redraw().request();
    let (setups, renders) = (w.script.setups.get(), w.view.renders());
    let screen = w.frame();
    w.settle();

    let most = w.device.limits().max_texture_dimension_2d;
    for (width, height) in [(most + 1, 4), (4, most + 1), (0, 4), (4, 0)] {
        let why = why(&w, GpuExport::new(width, height));
        assert!(why.contains(&format!("{width} by {height}")), "{why}");
    }
    for (width, height) in [(most, 1), (1, most)] {
        let image = exported(&w, GpuExport::new(width, height)).unwrap();
        assert_eq!(image.rgba.len(), most as usize * 4, "the largest there is");
    }
    assert_eq!(w.script.setups.get(), setups + 1);

    w.script.panic.set(true);
    assert!(why(&w, small).contains("the model is broken"));
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
    w.blink.set(true);
    w.frame();
    w.blink.set(false);
    assert!(w.frame() == screen, "the picture it had");
    assert_eq!(w.view.renders(), renders + 1);

    // The next one sets the renderer up again, be it an export.
    w.script.panic.set(false);
    assert!(exported(&w, small).unwrap().rgba == screen);
    assert_eq!(w.script.setups.get(), setups + 2);
    w.view.redraw().request();
    assert!(w.frame() == screen);
    assert_eq!(w.script.setups.get(), setups + 2);
}

#[test]
fn a_setup_that_refuses_an_export_is_asked_again_for_the_screen() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.settle();
    // An export that fails takes the resources with it.
    w.script.panic.set(true);
    exported(&w, GpuExport::new(W, H)).unwrap_err();
    w.script.panic.set(false);
    w.script.refuse.set(true);
    let why = exported(&w, GpuExport::new(W, H)).unwrap_err();
    assert!(why.contains("draws no triangles"), "{why}");

    let setups = w.script.setups.get();
    w.frame_at(120, 90);
    assert_eq!(w.script.setups.get(), setups + 1);
    assert!(matches!(w.view.status().get(), GpuStatus::Failed(_)));
    w.script.refuse.set(false);
    w.view.redraw().request();
    w.settle();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
}

#[test]
fn a_renderer_that_exports_itself_is_refused() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    let answer: Rc<RefCell<Option<Answer>>> = Rc::default();
    *w.script.then.borrow_mut() = Some(Box::new({
        let (answer, view) = (answer.clone(), w.view.clone());
        move |_, _| {
            let answer = answer.clone();
            view.export(GpuExport::new(4, 4), move |image| {
                *answer.borrow_mut() = Some(image);
            });
        }
    }));
    w.settle();
    assert_eq!(w.view.status().get(), GpuStatus::Ready);
    turn_until(|| answer.borrow().is_some());
    let why = answer.take().unwrap().unwrap_err();
    assert!(why.contains("from inside"), "{why}");
}

/// An answer that asks for another image, as a print of several pages does.
#[test]
fn an_answer_may_export_again() {
    let Some(mut w) = Window::open(|v| v) else {
        return;
    };
    w.frame();
    let sizes: Rc<RefCell<Vec<u32>>> = Rc::default();
    let (again, heard) = (w.view.clone(), sizes.clone());
    w.view.export(GpuExport::new(8, 8), move |first| {
        heard.borrow_mut().push(first.unwrap().width);
        again.export(GpuExport::new(16, 16), move |second| {
            heard.borrow_mut().push(second.unwrap().width);
        });
    });
    turn_until(|| sizes.borrow().len() == 2);
    assert_eq!(*sizes.borrow(), [8, 16]);
}
