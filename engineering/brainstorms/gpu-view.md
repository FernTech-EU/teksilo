<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# A widget that gives the app wgpu: `GpuView`

- **Status: design, implemented on `dev` and not released yet.** Written 2026-12-31 at v0.33.0, before
  any implementation; section 13 says what the proof of concept confirmed and changed. What is still
  missing, and in which order it comes, is in [gpu-view-versatile.md](gpu-view-versatile.md), which
  replaces section 11 for everything not done.
- **Question.** `LiveImage` serves a producer that has pixels. Somebody who wants a 3D or CAD view
  has nothing. Can a similar widget give access to wgpu, stay idle-first, and take real widgets
  inside it (a context menu, a floating edit panel)?
- **Method.** Six research agents: three Opus (wgpu 30 as a host, Teksilo's frame and wake path,
  Teksilo's embedding, input and accessibility), three Sonnet (Rust frameworks, other toolkits, what
  CAD and 3D programs need). Three probes, whose sources are in
  [gpu-view-probes/](gpu-view-probes/). A fresh Opus agent then reviewed the draft against
  the source; section 12 says what it changed.
- **Confidence tags.** **[M]** measured or run here. **[S]** read in source code or official
  documentation. **[I]** inferred, my judgement. **[?]** unverified.
- Every API below is a proposal, there to make the discussion concrete. Names and shapes are
  Cyril's to decide.

## 1. Answer

**Yes, and it is worth doing.** LiveImage already solved the hard half: a picture that changes
without a layout or a paint, that wakes its window once, and that costs nothing when hidden. What is
missing is a door for pixels that are *already on the GPU*, a way to call the app at the right moment,
and a way to pin widgets to projected points.

The recommendation is **three separate pieces**, not one large widget:

| Piece | What it is | Who needs it |
|---|---|---|
| **A. `GpuTextureSource`** | LiveImage's twin: the app publishes a `wgpu::Texture` instead of bytes | Bevy, vello, a video decoder, a render thread |
| **B. `GpuView`** | A widget that calls the app's renderer when, and only when, a picture is needed | A 3D or CAD view, a shader canvas, a large plot |
| **C. `AnchorLayer`** | Real widgets held at points the app computes. Knows nothing of wgpu | B, and also LiveImage, charts, maps, WebView |

Four choices carry the design:

1. **The app renders into its own texture, which Teksilo composites.** Not inside Teksilo's render
   pass, not in a native surface, not on a second device.
2. **The app's picture and the interface have separate dirty states.** Hovering a button over the 3D
   view recomposites the last picture. It never runs the app's renderer. This saves work; it does not
   isolate the interface from a render already on the GPU, which it still has to wait for (section 7).
3. **The app returns what it wants next**: nothing, another frame, or a frame at a given time.
   "Nothing" is the default, so idle is what happens when the author does not think about it.
4. **The app's GPU work is contained**: own encoder, own submit, error scopes. A validation error in
   the app's code costs one view, not the window. Errors are contained, time is not (section 7).

I ran the host side of points 1 to 4 as a standalone program on wgpu 30 [M]: section 4.4.

What nobody else offers, and Teksilo can: **accessibility for the objects in the view**. None of the
custom-GPU interfaces surveyed in Rust has a hook for it.

## 2. What others do

### 2.1 Rust

| Framework | What the app gets | Lesson |
|---|---|---|
| **egui** | `CallbackTrait`: `prepare`, then `paint` inside egui's own pass | Depth and MSAA are global to the application. Runs again at every egui repaint. |
| **Rerun**, over egui | Renders its 3D view offscreen in `prepare`, with its own depth and MSAA; `paint` only composites | The heaviest user of the inline interface works around it. |
| **iced** 0.14 | `shader::Program` and `Primitive`; one pipeline object per type | No way to ask for GPU features ([#3585](https://github.com/iced-rs/iced/pull/3585), open). Its `RedrawRequest::{NextFrame, At, Wait}` is a good idea. |
| **Slint** 1.19 | `Image::try_from(wgpu::Texture)`, `require_wgpu_30`, a whole-window notifier | Texture import is small and serves engines. Installing the notifier disables partial rendering ([#13203](https://github.com/slint-ui/slint/issues/13203)). |
| **Dioxus / Blitz** | `Widget` trait: `can_create_surfaces`, `destroy_surfaces`, `requires_redraw`, `paint` | The closest to `GpuView`. Accessibility is a commented-out TODO. |
| **Bevy UI** | `ViewportNode` shows a camera's target | An engine hosting a UI, the reverse case. |
| **Xilem / Masonry** | Nothing public; an escape hatch was removed ([PR 1745](https://github.com/linebender/xilem/pull/1745)) | Do not publish a hatch you cannot keep. |
| **GPUI** | Nothing. An open proposal, for CAD viewports, asks for a texture compositor ([#60572](https://github.com/zed-industries/zed/discussions/60572)) | The demand exists. |
| **Floem, Freya** | No wgpu hook found | |

Recovery from a lost device is unmerged in both egui
([#8452](https://github.com/emilk/egui/pull/8452)) and iced
([#3602](https://github.com/iced-rs/iced/pull/3602)). Both are retrofitting it.

### 2.2 Other toolkits

- **Qt [`QRhiWidget`](https://doc.qt.io/qt-6/qrhiwidget.html)** is the nearest model: own texture,
  `initialize` / `render` / `releaseResources`, redraw through `update()`, depth and MSAA owned by the
  widget by default, a fixed size for supersampling, `grabFramebuffer()`.
- **Qt Quick 3D** offers Offscreen, Underlay, Overlay and Inline modes.
  [Offscreen is the default; Inline is "not recommended"](https://doc.qt.io/qt-6/qml-qtquick3d-view3d.html).
  `mapFrom3DScene` returns a depth that is negative behind the camera: exactly what an anchor needs.
- **GTK [`GLArea`](https://docs.gtk.org/gtk4/property.GLArea.auto-render.html)** renders again at
  *every widget draw* unless `auto-render` is turned off. **`MTKView`**, react-three-fiber and Win2D's
  animated control run continuously by default. Those are the defaults to avoid.
- **Win2D** has the best contract for a lost device: the control recreates it and calls
  [`CreateResources` again, saying why](https://microsoft.github.io/Win2D/WinUI3/html/HandlingDeviceLost.htm).
- **Flutter's `Texture`** repaints when any thread marks a frame available. That is piece A.
- **Native surfaces** (`createWindowContainer`, WPF `HwndHost`, a `wry` child) all have the same
  defect: a menu or a panel cannot be drawn over them properly. That rules them out here, since your
  second idea is precisely widgets over the view.

### 2.3 What CAD and 3D programs actually need

- **Draw on demand, with a cheap regime while moving.** VTK has two target rates, moving and still.
  ParaView halves the resolution while interacting. The host must say when an interaction starts and
  ends, and guarantee one clean picture after it.
- **Progressive rendering that stops.** Blender's EEVEE asks for another frame only until its samples
  have converged.
- **A real input field over the model.** FreeCAD's on-view dimensions are a true spin box, placed
  from the camera, clamped into the view, moved off the cursor, raised when focused
  (`src/Gui/EditableDatumLabel.cpp`). It is the best model for piece C.
- **GPU picking with a delayed answer.** The result arrives frames later, so its arrival must wake an
  otherwise idle window.
- **Export through the same path**: an image at any size, with no window.

## 3. What Teksilo already has, and what it lacks

**Already there** [S]:

- One wgpu device per application in the normal case, and `Renderer::device()` / `queue()` inside
  the framework.
- A place in the frame for it. `render_frame` prepares live textures before the interface's pass, and
  layout has already run by then. The app's work belongs there.
- LiveImage's rules to copy: one wake per window until the next frame, nothing when hidden, textures
  freed when no longer drawn, two windows on one source.
- The picture is a quad inside the ordinary frame. So menus, popovers, tooltips, dialogs and floating
  panels draw over it, and rectangular clipping, opacity and blur apply to it.
- Pointer capture, pinch with rotation, pen pressure, coalesced samples, `DeadZone`.

**Missing** [S]:

| Gap | Consequence |
|---|---|
| No way for an app to reach the device | The point of this document |
| No way to ask for GPU features or limits. Teksilo requests no feature and the low default limits | No wireframe, no GPU timing, 4 storage buffers per stage, and neither can be raised later |
| No handler for uncaptured GPU errors | wgpu panics by default, so an app's bad shader would panic the interface thread |
| Validation of indirect draws is turned off: Teksilo issues none, and on some old Vulkan drivers it kills the process at startup | An app's bad indirect draw would be undefined behaviour |
| Nothing polls the GPU in an idle app, except to release textures | A picking result, or a "work done" callback, would never arrive |
| A lost device is noticed and logged, never recovered | Today a rare event; an app's own shaders make it less rare |
| Images are blended as straight alpha | A 3D picture over transparency is premultiplied and would darken. Measured: `[225,187,187]` where `[255,187,187]` is right [M] |
| No container for children at computed points | Section 6 |
| No pointer lock or relative motion | Orbiting stops at the edge of the screen |
| A mouse context menu opens on the *press* of the secondary button | Conflicts with orbiting or panning by a right drag |

## 4. Piece B: `GpuView`

### 4.1 What the app writes

```rust
struct PartRenderer { camera: Signal<Camera>, part: Rc<Part>, gpu: Option<PartGpu> }

impl GpuRenderer for PartRenderer {
    /// Before the first picture, and again whenever the device or the target format changes.
    fn setup(&mut self, gpu: &Gpu, target: &GpuTarget) {
        self.gpu = Some(PartGpu::new(&gpu.device, &self.part, target));
    }

    /// Only when a picture is needed.
    fn render(&mut self, frame: &mut GpuFrame<'_>) -> Next {
        let camera = self.camera.get();
        let gpu = self.gpu.as_ref().unwrap();
        frame.gpu.queue.write_buffer(&gpu.uniforms, 0, camera.uniform(frame.size).as_bytes());
        let mut pass = frame.begin(wgpu::Color::BLACK); // colour, depth and MSAA already attached
        gpu.draw(&mut pass);
        Next::Idle
    }
}

GpuView::new(PartRenderer { camera: camera.clone(), part, gpu: None })
    .label(tr!(part_view()))
    .depth(GpuDepth::Float32)
    .samples(4)
    .redraw_on(&camera)
```

The author writes no wake, no resize handling, no resolve, no error handling. An app with its own
passes (shadows, picking, post-processing) uses `frame.encoder()` and creates its own targets.

### 4.2 When `render` runs

`render` runs in the next drawn frame of the view, only if at least one of these is true:

- a signal passed to `redraw_on` changed, or the app asked for a picture (a handle on the interface
  thread, and a small `Send` requester for other threads);
- the previous `render` returned `Next::NextFrame`, or the time given by `Next::At(instant)` came;
- the size in device pixels, the scale factor, the format or the device changed;
- the view becomes visible again after one of the above happened while it was hidden.

It never runs because the interface repainted. `frame.reason()` tells the app which case it is in.

`redraw_on` cannot be an ordinary binding: no binding level means "new picture, no paint" [S]. It
observes the signal and raises the same wake as a LiveImage commit, which draws without painting.

`Next::NextFrame` covers inertia, simulations and progressive rendering: return it until converged,
then `Next::Idle`. There is no "continuous" option, on purpose. A game loop is `NextFrame` returned
every time, and one reads it in the code. Its pace is the display's, as for a LiveImage that has more
to upload; the 60 Hz limit of Teksilo's own animations would be visible in an orbit on a 120 Hz screen.

Requests are kept while the view is hidden, but wake nothing. `At` needs care there: an ordinary timer
still wakes a hidden window's loop, so the deadline must be withheld until the view is shown again [S].

**A scene that is too slow makes the interface slow.** View and interface share one queue, so a render
that takes 40 ms on the GPU delays the interface by 40 ms [M]. At most two frames are in flight, so
late frames do not pile up [I], but that only bounds the delay, it does not remove it. The app has to
keep each `render` short: spread long work over several frames with `Next::NextFrame`, and draw a
lighter picture during an interaction (section 7).

### 4.3 What the view manages

- **Target**: a texture at the exact size in device pixels, `Rgba8UnormSrgb` by default,
  `Rgba16Float` on request (the app tone-maps).
- **Alpha**: `Opaque` by default (a 3D view nearly always is), `Premultiplied` or `Straight` declared.
- **Depth and MSAA**: optional, and *discarded* at the end of the pass. They can then be shared by all
  views of the same size on a device and freed at rest [I]. An app that needs its depth afterwards (picking,
  occlusion, several passes) creates its own. This matters: 4x MSAA with 32-bit depth is 36 bytes per
  pixel, so about 75 MB at 1080p and 299 MB at 4K, of which only a ninth is the picture kept.
- **Quality**: `frame.quality()` is `Interactive` while the app holds `handle.interaction()` (a guard),
  then `Still`. A still picture always follows the end of an interaction. An optional render scale
  applies in the interactive regime.
- **Failures**: `handle.status()` is a signal: `Preparing`, `Ready`, `Failed(message)`, `Unavailable`.
  On failure the last good picture stays; with none, a placeholder child is shown.
- **Same path without a window**: `render_to_image(size, quality)` for export, thumbnails, tests and the
  documentation images. Teksilo's offscreen renderer has *its own device* [S]: one more reason for
  `setup` to be per device, and the app's GPU request (section 7) must reach that device too.
- **Sharing**: resources used by several views (meshes, pipelines) live in a typed map kept per
  device, so four views of one part load it once.

### 4.4 Why the app has its own submit

Checked on wgpu 30.0.1, on RADV, lavapipe and OpenGL [M]:

- An invalid command says nothing when recorded. It fails at `finish()` and invalidates the *whole*
  encoder: with a shared encoder, the interface disappears with it.
- `submit([good, bad, good])` executes none of the three, and the first target then showed stale
  memory.
- With a separate encoder and a separate submit, the bad one fails and the next one draws correctly.
- Order is guaranteed by submission: no extra synchronisation is needed for the interface to sample
  the picture just submitted.

The [host probe](gpu-view-probes/host/src/main.rs) (about 150 lines) implements the design with an
opaque payload crossing a layer that does not know wgpu:

| Check | Result |
|---|---|
| Animation that returns `NextFrame` five times | 6 renders, then idle |
| 1000 interface-only frames | 0 render |
| Two crossing triangles | Depth test and MSAA resolve correct |
| CPU cost of one contained render, 2560x1440, 4x MSAA and depth | 19 µs median, 137 µs p99 |
| Shader replaced by an invalid one, inside `render` | Error reported, no panic, last picture kept |
| Repair, then resize | Draws again |

It shows that the interface holds together on wgpu 30 on this machine. It is not a test inside
Teksilo, nor on macOS or Windows.

**What the containment does not cover** [S]. Error scopes belong to a thread, so a pipeline compiled on
a worker reaches the global handler, with no view attached to the error. And catching a panic does
nothing in a build with `panic = "abort"`, which is this workspace's own release profile.

### 4.5 Why not the alternatives

| Alternative | Why not |
|---|---|
| **Inside Teksilo's pass** (egui, iced) | That pass has no depth and one sample. The app would have to restore scissor, viewport and pipelines. Its errors take the interface down. It would redraw the 3D scene at every caret blink. |
| **Native surface** | Nothing can be drawn over it; positioning differs per system. |
| **Second device** | Two wgpu devices cannot share a texture safely. About 200 MB more with default hints on RADV [M]. |
| **Read back, then `LiveImage`** | Works today and remains the workaround: GPU to CPU to GPU for every frame. Good for a separate process. |
| **A Teksilo 3D engine** | Another product. The app brings its own, or uses Bevy or vello. |
| **Inside `teksilo-scene`** | A scene is a 2D plane with one affine transform per view. Perspective does not fit, and each item move goes through a rebuild and an accessibility walk [S]. |

An expert inline mode can be added later without breaking anything. I would not promise it.

## 5. Piece A: `GpuTextureSource`

```rust
let source = GpuTextureSource::new(size, GpuAlpha::Opaque);
source.publish(texture, tag); // from any thread, after the producer's submit
```

- It serves the producers that already have a loop or a thread: Bevy, vello, video, a render thread.
- `publish` swaps the texture, increments a generation and wakes each window that shows it, once.
- **The device is the first constraint.** The texture must come from Teksilo's device, which is opened
  with the first window. So the app needs a "device is ready" callback, and the producer must accept
  a device given to it, which Bevy and vello can do. A window on another GPU has its own device: it
  cannot show the source and must say so.
- **A published texture must not be written again while it is shown**, or the picture changes under its
  tag. The producer turns between two or three textures; a notification says when one is free.
- **The format counts.** An engine that writes `Rgba8Unorm`, as vello does, stores values already
  encoded in sRGB. The source must declare it, otherwise the colours are wrong.
- Possible later: Servo's web view, which today goes GPU to CPU to GPU.

**The tag keeps widgets attached to the picture.** With a render thread, the picture shown is older than
the current camera. The tag carries the camera that was used, and the anchors are projected with that
one. LiveImage's present timing does not allow it: it takes the newest commit *after* layout [S]. Texture
and tag must be taken together *before* layout, and a tagged publish must wake a layout. An untagged one
keeps LiveImage's cheaper path.

A worker must never call `device.poll(Wait)`: it blocked the interface's texture release for 35 ms in
the probe [M]. The framework should give a completion callback, which needs a small "GPU work pending"
timer in the event loop, on the model of the one that already releases textures.

**Windows: settled by moving to wgpu 31.** On wgpu 30, creating pipelines from several threads with the
FXC compiler corrupts memory. Teksilo guards its own pipelines with a private lock, which Bevy or vello
cannot take. Measured on the Windows VM with the [fxc-threads probe](gpu-view-probes/fxc-threads/) [M]:

| Eight threads creating pipelines | Runs that crashed |
|---|---|
| wgpu 30, FXC, same shader everywhere | 6 of 12 |
| wgpu 30, FXC, only the vertex shader shared | 1 of 26 |
| wgpu 30, FXC, shaders all different | 0 of 12 |
| wgpu 30, DXC, same shader | 0 of 12 |
| wgpu 31.0.1, FXC, same shader | 0 of 12 |

The fix is in wgpu 31 (issue 10547, pull request 10805) [S].

## 6. Piece C: real widgets in the view

There are three different needs, and two of them nearly work already.

**Context menus, popovers, dialogs.** They draw above the picture with no new mechanism, and an
overlay can be placed at the pointer. Two things to add: opening the menu on *release without a drag*
(or a call to open it at a point), and correct anchoring under a transform (section 9).

**Floating panels.** This works today: a `ZStack` with the view and an aligned panel. They are
siblings, so pressing a button in the panel does not reach the view. The condition is to put the
orbit handlers *on the view*. On the `ZStack`, `on_pointer_event` would also hear the presses meant for
the panel. That is why I do not propose that `GpuView` host children: siblings are simpler and right.

**Widgets attached to a 3D point.** That is the new container:

```rust
AnchorLayer::new()
    .track(&camera)
    .item(dimension_editor, move |view| match camera.get().project(edge_middle, view) {
        Some(point) => Anchor::At(point),
        None => Anchor::Hidden,               // behind the camera
    })
    .placement(AnchorPlacement::Above { gap: 8.0 })
    .outside(AnchorOutside::Clamp)            // or Hide
```

The layer sits above the view in the same `ZStack` and lets through every press that is not on one of
its children (`event_pass_through` exists for that [S]). Its rules, most taken from FreeCAD and drei's
`<Html>`:

- **a widget that holds the focus or the pointer is never removed**, even when its point leaves the
  view: it is clamped to the edge, or stays at its last visible position if the point goes behind the
  camera. Otherwise a value being typed is lost. `SceneView` already keeps such a card alive;
- children are not rebuilt when the camera moves, only placed;
- occlusion by the model is the app's answer, since only the app can know its depth.

**Stacking by depth is not free.** "Nearest on top, focused first" is what one wants, but paint, clicks
and the Tab order all follow the order of the children, and layout cannot change it [S]. `SceneView`
sorts its cards by rebuilding itself, which keeps their state. At each camera move that is too much,
and it would shuffle the Tab order while the model turns. So the first version stacks in the order of
declaration; stacking by depth needs a small core addition, a drawing order separate from the order of
the children.

### 6.1 Do label and model stay together?

Yes whenever `render` runs in the frame: layout places the widgets, then `render` draws, and both read
the same camera. Two cases break it:

- **`render` fails** and the last good picture stays while the labels follow the new camera. A failure
  is already visible, so this can be accepted if it is documented.
- **A render thread** produces the picture. That is what the tag of section 5 is for: the `item` closure
  must then project with the tag, not with the current camera.

### 6.2 What it costs

Measured in Teksilo itself, release build, real text shaping, 1600x1000 window, each anchored item a
panel with a text and a button. Median layout time plus median
render-walk time over 300 camera frames [M]:

| Anchored widgets | Alone, placed by layout | Alone, by transform | With 600 other controls, by layout | With 600 other controls, by transform |
|---|---|---|---|---|
| 10 | 0.07 ms | 0.01 ms | 1.4 ms | 0.3 ms |
| 50 | 0.3 ms | 0.05 ms | 1.9 ms | 0.3 ms |
| 200 | 1.4 ms | 0.2 ms | 4.1 ms | 0.6 ms |
| 1000 | 19 ms | 3.0 ms | 24 ms | 4.1 ms |

- **Up to one or two hundred visible widgets, placing by layout is enough**, and it is correct for
  clicks, for menus and for screen readers.
- Transforms are about six times faster but give wrong positions to overlays and screen readers
  today. Do not start there.
- At a thousand, draw them on the GPU or in a `Canvas`. A real widget is for what has focus, text
  input or a menu.
- Relaying out the *whole window* costs about 1 ms here, before any anchor. The real improvement is
  a layout limited to one subtree. It would help `SceneView` too, and it is a separate subject.

### 6.3 And 2D CAD?

`GpuView` under a transparent `SceneView`, sharing pan and zoom: the drawing on the GPU, and
Teksilo's items, selection, magnetism and cards above. `SceneView` paints no background unless given
one, and accepts external camera signals [S]. **It works** [M]: the two stay aligned to the pixel at every
zoom tried, and 100 000 rectangles pan in 0.75 ms
([versatile/plan2d](gpu-view-probes/versatile/src/bin/plan2d.rs)). It answers the 2D plan without new code.
It does not answer the timeline, whose zoom is on one axis only.

## 7. The device

- **Request before the first window.** For example
  `TeksiloAppBuilder::gpu(GpuRequest::new().optional(Features::POLYGON_MODE_LINE).limits(..))`, with
  *required* and *optional* features, and what was granted readable afterwards. Several libraries in one
  app must be able to add to the request.
- **A refusal never prevents the app from opening.** The view goes to `Unavailable` and shows its
  placeholder. Low defaults stay, for small machines.
- **Indirect draws are a real choice.** Turning their validation back on for apps that opt in would,
  on some old Vulkan drivers, kill the process inside device creation, with no fallback possible
  (`teksilo-render/src/instance.rs`). I would leave it off, document that indirect draws are unchecked,
  and offer the validation as an explicit option.
- **The framework installs an uncaptured-error handler**, which logs instead of panicking.

**Lost device.** `setup` being repeatable makes recovery *possible*; the framework must still rebuild
its own atlases and pipelines. The proof of concept did without it; it was added before the release.
One thing changed the API: on Windows, Direct3D 12 opens no new device while one object of the lost one
is alive, so the view has to own what the app makes on the device (`GpuRenderer::Resources`).

**Limits to state in the documentation:**

- There is **one queue**. An app job of 40 ms delays the interface by 40 ms [M]. A render thread
  (piece A) does not change this: it frees the processor, not the queue. Long work must be cut into
  pieces spread over several frames; several submits within one frame gain nothing. The other way out
  is a separate device, in the same process or another, whose pixels come back through `LiveImage`.
  How much that helps depends on how the driver shares the GPU [?].
- A raw `wgpu::Device` cannot be made safe: any holder can destroy it. An endless shader can cost the
  device, hence every window. It is a door for trusted code, not a sandbox.

## 8. Crates, and wgpu's versions

- `teksilo-canvas` and `teksilo-core` stay free of wgpu: the frame carries an opaque payload that
  `teksilo-render` recognises. The probe does this with `Rc<dyn Any>`. `DrawCommand` is public and not
  `non_exhaustive` [S], so adding a variant is a breaking change to plan.
- The typed part is a new crate, say `teksilo-gpu`, beside `teksilo-webview` and `teksilo-terminal`:
  feature `gpu-view`, off by default. `AnchorLayer` goes into `teksilo-widgets-base`.
- **`teksilo-gpu` follows Teksilo's own wgpu**, and re-exports it, so an app never picks a version that
  does not match. wgpu's interface changes every three to five months (29 in March 2026, 30 in July,
  31 in December), and it appears in this crate's public interface: a move is a breaking change to
  announce in the changelog, as for any dependency Teksilo exposes.
- Teksilo moves to 31.0.1 before this work. bevy, vello, glyphon, re_renderer and egui-wgpu were still
  on 30 on that date: an app that wants one of them inside `GpuTextureSource` waits for its release on
  31. An app that writes its own renderer waits for nothing.

## 9. A defect found on the way, independent of this project

**In a panned or zoomed `SceneView`, a popup opens at the wrong place.** Reproduced on v0.33.0 [M]: a
`ComboBox` at (100, 100) in the scene, camera panned by 400. The box is drawn at (500, 100), its list
opens at (100, 136), 400 points to the left.

Cause: overlay placement reads the widget's raw bounds and ignores the transforms above it
(`teksilo-core/src/widget_tree/layout_impl.rs`, around lines 915 to 997). The context menu
opened by the keyboard is centred on the same raw bounds (`pointer_router.rs`, line 1842) [S]. The input
method's caret area probably has the same fault [I].

It deserves a fix whatever is decided here, and `AnchorLayer` would depend on it as soon as somebody
puts one under a transform. The [anchors probe](gpu-view-probes/anchors/src/main.rs) reproduces it.

## 10. Accessibility

A GPU picture is silent for a screen reader. The proposal:

1. **A name is mandatory**, as `LiveImage` asks for `alt`.
2. **Anchored widgets are ordinary widgets**: they are in the tree, focusable, with correct positions.
3. **The app may supply virtual objects** (name, role, projected bounds, selected, actions): "Edge 12,
   40 mm, selected". They are republished when the camera *settles*, because each publication walks the
   accessibility tree of the whole window [S].
4. **Keyboard camera commands** with an announced orientation ("front", "right"), as
   [model-viewer](https://modelviewer.dev/) does.

Point 3 already works without a change in `teksilo-core` [M]: an application can emit such nodes from
`access_customize` and hear their actions
([versatile/objects](gpu-view-probes/versatile/src/bin/objects.rs)). It has to borrow a node kind made for
scenes, so the plan gives it an interface of its own.

## 11. Suggested order, and decisions

| Step | Content | Done when |
|---|---|---|
| 0 | Overlay fix (section 9), uncaptured-error handler | Each is useful alone |
| 1 | `AnchorLayer` | A spin box follows a point over a `LiveImage`, keeps its focus and value when the point leaves; its list opens in the right place |
| 2 | GPU request, opaque payload, premultiplied images, GPU completion timer | An app reads back a value from the GPU while everything else is idle |
| 3 | `GpuView` | The tests below |
| 4 | `GpuTextureSource` | vello, or a render thread, displays without a copy through the CPU, on Windows too |
| 5 | Menu on release, relative drag, hidden cursor | Orbiting passes the edge of the screen on the three systems, with a fallback where it is refused |
| 6 | Virtual accessibility objects | Orca, NVDA and VoiceOver read and activate an object |
| 7 | Lost device recovery | **Done.** The windows and the view draw again after the device is lost |

Steps 0 and 1 are worth doing even if the rest is refused. A CAD-like example (a part, orbiting, one
dimension edited in place, a floating panel, a context menu) should exist from step 3: it will
criticise the interface better than a document.

**Idle contract, as tests** on a render counter:

- a caret blinks in a floating panel for 10 s: 0 render;
- the window is hidden, or the tab is not selected: 0 render, 0 wake, even with `NextFrame` pending;
- the camera changes three times before the frame: 1 render;
- an animation ends: the event loop goes back to sleep;
- a shader fails in `render`: the other views and the interface go on.

**Left to the app**, on purpose: scene graph, cameras and navigation styles, gizmos, view cube,
picking, level of detail, tone mapping, dense labels. A camera and gizmo kit may come later as a
separate crate, once two real apps have shown what they share.

**Decisions for Cyril**

1. Three pieces, or one widget only? *I recommend three; C alone is already useful.*
2. ~~Accept wgpu in a public interface?~~ **Answered: yes**, following Teksilo's own version.
3. Piece A: extend `LiveImage`, or a sibling widget? *Share the placement code (fit, orientation, snapping,
   pointer mapping), with a separate source type and renderer path: LiveImage's source is a buffer of
   bytes, with damage and uploads that have no meaning here. Whether one widget accepts both is a name
   to choose after a prototype.*
4. ~~Which wgpu?~~ **Answered: 31.0.1**, for all of Teksilo, before `GpuView`.
5. ~~Start without device recovery?~~ **Answered: for the proof of concept only.** The release has it.
6. Leave indirect validation off by default? *Yes, documented.*
7. Stacking by depth in the first version? *No, unless the core addition is wanted for other reasons.*
8. ~~Names?~~ **Approved**: `teksilo-gpu`, the `gpu-view` feature, `GpuView`, `AnchorLayer`,
   `GpuRenderer`, `GpuSetup`, `GpuFrame`, `GpuTarget`, `Next`, `GpuViewHandle`, `GpuStatus`,
   `GpuRedraw`. `GpuTextureSource` (step 4) is not written, so its name is still open.
9. ~~Names of the device recovery?~~ **Approved**: `GpuRenderer::Resources`,
   `PlatformWindow::{has_gpu, release_lost_gpu, reopen_gpu}`, `PlatformWindow::renderer()` returning
   an `Option`, and `TEKSILO_LOSE_GPU`.

## 12. What the review changed

The reviewer read the source and ran nothing. I checked its main points before applying them. Corrected:

- labels and picture were said to be always in step; the exceptions are now in 6.1, and the tag's timing in 5;
- stacking by depth was presented as free. It needs a core addition;
- the floating-panel trap was backwards. `GpuView` no longer hosts children;
- indirect validation cannot simply be turned back on;
- the completion timer, texture reuse, formats, and the Direct3D 12 risk for engines were missing;
- containment was overstated (workers, `panic = "abort"`);
- extending `LiveImage` became sharing its placement code. `GpuTextureSource` moved after `GpuView`.

Not reviewed: the survey in section 2 and the ecosystem versions in section 8. They come from the
research agents, who read published sources and documentation and ran none of those frameworks.

## 13. What the proof of concept says

`GpuView` on wgpu 31.0.1, with a CAD-like example: a flange, orbit, pan and zoom, picking, dimensions
edited in place, a floating panel, a context menu, light and dark themes. Run on Linux only, in a
private session with a real GPU adapter.

**Confirmed** [M]:

- 40 repaints of the interface cost no render of the view; 3 camera changes before a frame cost one.
- Hidden, the view neither renders nor wakes the window, and catches up when shown.
- At rest the example's window does not draw at all, except for the caret of a focused field.
- A failing shader or a panic in `render` keeps the last picture, and is not retried at every frame.
- Real `SpinBox` fields follow their dimension lines, and keep focus and value while the camera turns.

**Changed from the design above:**

- The view's size is known only by the renderer, transforms included, so the payload asks for a picture
  of a given size instead of carrying one.
- `GpuViewHandle::size()` was missing. Picking and projecting need it at every event.
- Premultiplied pictures are a flag of the existing quad pipeline, not one more pipeline.
- `release()` is gone: `Drop` does it.
- `status()` has three values: `Preparing`, `Ready`, `Failed(message)`.

**Not in the proof of concept:** the app's GPU request (features, limits), the
uncaptured-error handler, `render_to_image`, depth and MSAA targets shared between views, the GPU
completion timer, `frame.quality()`. **Not checked:** a real window on macOS and on Windows.
