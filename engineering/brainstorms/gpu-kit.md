<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2027 FernTech -->

# A library above `GpuView`: cameras, lines, meshes, picking

- **Status: approved by Cyril on 2027-01-01** (section 11 has the answers). The four steps of 8.4
  are done (section 14), and so is the batching fix of 5.3; the crate is published from the next release on. Written the same day on `0d864e5f1` (v0.33.1 and the
  unreleased `GpuView`). It follows [gpu-view.md](gpu-view.md) and
  [gpu-view-versatile.md](gpu-view-versatile.md), and section 2 says how it stands against what the
  second one refused.
- **Question.** Would a small library above `GpuView`, with ready-made 2D and 3D cameras, lines,
  meshes and picking, open `GpuView` to business applications written by people who are not graphics
  programmers? Or is something smaller, or different, the better answer?
- **Method.** The four examples read whole and compared; other frameworks read in their own
  documentation; four probes run here: [gpu-kit-probes/](gpu-kit-probes/README.md). One opinion, mine:
  no second reviewer was asked.
- **Tags.** **[M]** measured or run here (Linux, Radeon 890M integrated GPU, RADV, release build).
  **[S]** read in a source, linked, on 2027-01-01. **[O]** my opinion or an estimate.
- **Names.** The names of the crate, the feature, the types and the methods listed in section 11 are
  approved. Any other is a proposal.

## 1. Recommendation

**Build it, but as a set of independent units, not as a layer that owns the picture, and build it
by taking the code out of the four examples.**

1. **One new crate above `teksilo-gpu`** (proposed: `teksilo-gpu-kit`, feature `gpu-kit`, reached as
   `teksilo::gpu::kit`). It holds units that each do one thing and know nothing of each other:
   lines, points, meshes, rectangles, labels, a grid; an orbit camera, a 2D pan and zoom camera, an
   `f64` axis; the pointer, wheel, pinch and key wiring of those cameras; an animated camera move;
   picking helpers; a theme palette; a headless test window.
2. **A unit lives in the application's own `GpuRenderer::Resources` and draws into the application's
   own pass.** The application still writes `setup` and `render`. It writes no shader, no pipeline and
   no buffer code for what the units cover, and it adds its own shader next to them for what they do
   not. Going down a level is adding a draw call, not rewriting.
3. **No retained scene, no layer list, no object store, no renderer of its own.** This is a refusal,
   not a postponement. Section 6 gives the reasons and the one condition that would reopen it.
4. **No math crate in the interface and none in the dependencies.** Points go in as
   `impl Into<[f32; 3]>`, matrices come out as `[[f32; 4]; 4]`. The probe takes glam vectors this way
   without naming glam **[M]**.
5. **Say in the guide, with figures, when not to use it.** Most of the 2D business cases in the
   question (plans, network maps, supervision, Gantt charts) are served by `teksilo-scene` up to a few
   thousand visible items and by nothing ready-made above that. That limit is measured here
   (section 5.3), where a small change to the renderer moves it about thirty times further. It is a
   separate decision for Cyril (section 11, decision 9), and the one to take first.

**Main reasons.**

- The duplication is real and it is not mostly graphics. Of what the four examples repeat, the
  largest part is input wiring and camera code with no wgpu in it (section 3). A recipe cannot fix
  that: the recipe exists today, it is `camera.rs`, and the second example already includes it by
  `#[path]` because copying was the only way.
- The hard part for a newcomer is the 300 to 450 lines of pipeline, uniform, wide-line shader and
  upload code per example. With two units of the probe, a renderer that draws a lit box, its edges and
  a ground grid through a real `GpuView` is 75 lines with no WGSL, against 426 for `cad_view`'s
  `render.rs` and `view.wgsl` **[M]**.
- Units cost nothing in Teksilo's rules. They subscribe to nothing, so "nothing is drawn when nothing
  changes" stays the application's explicit `redraw_on` list: five repaints of the probe's window ran
  the renderer once, a camera move ran it once with no upload, a model change ran it once with one
  upload **[M]**.
- Every library read for this that owns the scene was either abandoned, or had to grow a way out
  (section 4). Those that stayed small and independent (ImGuizmo, three.js's addons, Qt Quick 3D
  Helpers, lyon) are alive and are the part people reuse.
- No existing Rust renderer can be adopted: on the day of reading, every candidate is on wgpu 30 or
  older and Teksilo is on 31 **[M]**.

**Strongest argument against** (section 9): `GpuView` is not released and has no user outside this
repository. A public interface of about 25 types, written before anyone asked for it, is a large
thing to get right, and by CONTRIBUTING.md rule 4 its design is a human's: this document proposes,
it does not settle. And the public the idea wants to reach mostly draws in
2D, where the better investment may be making `teksilo-scene` draw many items fast. The order of
steps in section 8 is built so that this argument can win at any step: each step removes code from an
example, and the library stays unpublished until the fourth step.

## 2. What was refused before, and how this stands against it

[gpu-view-versatile.md](gpu-view-versatile.md), section 7, approved on 2026-12-31, refused among
others:

| Refused | Reason given | This proposal |
| --- | --- | --- |
| A model, a scene graph or an engine in `GpuView` | "Clips on tracks, walls on layers, nodes in space and map tiles share almost nothing"; a model would also have to draw | Kept. Nothing goes into `GpuView`. The units are a crate above it and hold no model: the application lists segments and vertices from its own data each time its version changes |
| A camera in Teksilo's interface, 2D or 3D | "It would put a math library, glam, and its versions in the interface. cad-view's camera is 175 lines, reaches applications through `cargo teksilo show`, and D3 proves it can be copied" | **Contradicted, on purpose.** The glam objection is answered: the probe's orbit camera has no math crate in its interface or its dependencies, in 40 lines for the matrix, and agrees with the examples' glam camera to 1e-3 **[M]**. The "175 lines can be copied" argument is weaker than it looked: the camera is the small part. What is copied with it is the wiring in `main.rs` and `editor.rs`, about 330 lines per example (section 3.2), and the second example did not copy the camera, it included the first one's file |
| `frame.quality()`, automatic signal following | "A hidden subscription is how a view starts to draw at every caret blink" | Kept. A unit follows no signal. `sync(version, ..)` compares a value the application passes |
| A ready-made timeline widget, a second zoom in `SceneView` | Another product; one affine transform per view | Kept. The `f64` axis of the timeline becomes a type of the kit, the timeline stays an example |

So this document asks Cyril to reverse one line of an approved plan, the camera, and gives the
evidence for it. Everything else in that plan stands.

## 3. The duplication, measured

### 3.1 Identical lines

`gpu-kit-probes/shared_lines.py` counts lines that are identical after trimming (16 characters or
more, not comments, not `use`, not attributes). It is a lower bound: rustfmt lays similar code out
differently. **[M]**

| Sources without tests | Non-blank lines | Identical with cad_view | with mind_map_3d | with timeline |
| --- | --- | --- | --- | --- |
| cad_view | 1404 | | | |
| mind_map_3d (camera counted for cad_view) | 1423 | 97 | | |
| timeline | 1882 | 69 | 50 | |
| floor_plan | 1951 | 52 | 95 | 69 |

32 lines are in all four. On top of this, `camera.rs` (186 lines) is shared whole by `#[path]`.
In the three `tests.rs` files (723, 692 and 695 lines) the pairs share 66, 82 and 69 lines.

Identical lines understate the matter. The next table counts blocks that do the same job.

### 3.2 The same job, written two to four times

Line ranges are in the files of `examples/<name>/src/` at `0d864e5f1`. **[S]**

| Job | Where | Lines each | General or application |
| --- | --- | --- | --- |
| sRGB theme color to linear | cad `render.rs:130`, mind map `render.rs:206`, timeline `render.rs:~89`, floor `drawing.rs:110` | 10 | General. Four copies, two return types |
| View uniform: buffer, layout, bind group | all four `setup` | 30 to 40 | General |
| Pipeline for the view's target, reversed depth, samples | cad `render.rs:277-330`, mind map `render.rs:381-422`, floor `drawing.rs:161` and `:402`, timeline closure | 40 to 55 | General. This is also where every wgpu upgrade lands |
| Wide line shader (instanced quad, screen width, near-plane cut) | cad `view.wgsl:59-96`, mind map `map.wgsl:176-209` | 35 | General. Near copies; cad adds a depth lift and a kind index, mind map a fade with depth |
| Orbit camera (matrix, project, ray, orbit, pan, zoom, fit, lerp) | cad `camera.rs`, included by mind map | 146 + 40 of tests | General |
| 2D camera over pan, zoom, rotation | floor `editor.rs:28-122` | 95 | General |
| `f64` axis (position to pixel and back, zoom at a point, pan, reveal, graduation) | timeline `axes.rs:49-158` | 110 | General, except the clock format |
| Camera input: drag by button, wheel zoom at the pointer, pinch, keys, focus | cad `main.rs:259-431`, mind map `editor.rs:242-266`, `:310-364`, `:366-433`, timeline `view.rs:290-320` | 120 to 170 | General. No wgpu at all. The wheel handler is verbatim in two |
| Animated camera move with reduced motion | cad `Views` `main.rs:187-245`, mind map `Flight` `editor.rs:40-101` | 60 | General |
| Lighter picture while moving | mind map `render.rs:91-113`, a copy of the guide's recipe | 25 | General |
| Label atlas on a `GpuCanvas` | mind map `names.rs` (154), floor `labels.rs` (69) | 69 to 154 | General. The shorter one estimates widths, the longer measures them |
| Bind group cache for the sheet | mind map `render.rs:157-185`, floor `drawing.rs:197-223` | 28 | General, identical |
| Picking | cad ray against triangles `part.rs:340-361`; mind map screen circles with a reach for coarse pointers `document.rs:177-226`; timeline rectangles in the model; floor an id target read back `drawing.rs:225-301` | 20 to 80 | The tests are general, the choice is the application's |
| On-screen bounds for `AccessObjects` | cad `main.rs:165-179`, mind map `see` and `list` | 15 to 40 | The projection is general, the list is the application's |
| Ground grid | cad `render.rs:116` | 14 | General |
| Headless window and offscreen draw for tests | timeline `tests.rs:27-120` and `:622-687`, floor `:32-153` and `:478-580`, mind map `:33-132` and `:547-657` | 160 to 220 | General |
| Stencil even-odd fill, rounded clip with waveform, billboard discs with rings, stripes on the current face | one example each | | Application. Each is a shader of its own |

### 3.3 Versions that differ, and why

- **Uploads, four strategies.** cad re-uploads everything when `(Part, Feature)` changes; mind map
  when `(version, sheet drawn)` changes; timeline rebuilds the visible instances at every picture into
  a buffer that grows by doubling; floor plan writes only the instances that changed
  (`plan.take_changed()`). These are not accidents: they follow the size of the model (a part, 1000
  nodes, 2000 clips of which few are visible, 100 000 walls). A unit has to offer all three:
  replace on a new version, write every picture, write a range.
- **Picking, four ways**, for the same reason: a part has few triangles, a mind map has round targets
  and coarse pointers, a timeline has rectangles, a plan has too many walls for a CPU loop without an
  index.
- **The cue on the current object** is different in each (stripes, rings, dashes, a ring rectangle).
  This is a choice of the application's look, and a unit should offer one cue and leave the rest to
  the application's shader.
- **Labels**: the two atlases differ only in care. One is the other before it was finished.
- **Themes**: all four read `ctx.theme_signal()` only. None reads `high_contrast_signal` or
  `window_active_signal`, so none follows the inactive-window or high-contrast projection that every
  stock widget follows **[S]**. Four copies agree on a gap. A palette type in the kit closes it once.

### 3.4 What this adds up to

Per example, between 600 and 900 lines do a job another example also does, out of 1400 to 1950
**[O]**, counted from the table. The test harnesses add about 200 each. That is the size of what a
library could take: about a third of each example, and about a quarter of the 11 595 lines of the four
examples with their tests.

## 4. What others offer, and what went wrong

Versions and dates are those read on 2027-01-01.

### 4.1 Libraries that own the scene

| Library | What it is | What happened |
| --- | --- | --- |
| Qt 3D | A scene graph with a frame graph, cameras, picking | Deprecated in Qt 6.8 and removed from the release configuration, "superseded by Qt Quick 3D" ([what's new in 6.8](https://doc.qt.io/qt-6.10/whatsnew68.html), [mailing list](https://lists.qt-project.org/pipermail/development/2024-March/045127.html)) |
| Qt Data Visualization | 3D bars, scatter, surface, with its own camera and objects | Deprecated since 6.10, replaced by Qt Graphs built on Qt Quick 3D; `Q3DCamera`, `Q3DLight`, `Q3DObject` removed in the migration ([guide](https://doc.qt.io/qt-6.10/qtgraphs-migration-guide.html)) |
| SceneKit | Apple's retained 3D scene | Soft-deprecated at WWDC 2025, maintenance only ([session 288](https://developer.apple.com/videos/play/wwdc2025/288/)) |
| rend3 0.3.0 | A Rust wgpu renderer with a scene | Repository archived, last push 2024-07-08, last release on wgpu 0.12 **[M]** (crates.io and GitHub API). I found no stated reason |
| HelixToolkit v2 | Helpers and models above WPF's `Viewport3D`, and a second engine on SharpDX | Version 2 is in maintenance mode: "No more new feature will be added" ([README](https://github.com/helix-toolkit/helix-toolkit/blob/develop/README.md)). It had to ship its own engine beside the WPF one "for high performance usage" |
| WPF `Viewport3D` | A retained 3D scene in a GUI framework | No line primitive: lines are built from triangles by the application or by a helper ([write-up](https://ericsink.com/wpf3d/1_ScreenSpaceLines3D_Performance.html)) |
| kiss3d 0.47.0 | "Keep It Simple, Stupid 3d graphics engine", "not designed to be feature-complete or fast" ([docs](https://docs.rs/kiss3d)) | Alive, on wgpu 30, and it owns the window: it cannot be embedded |
| Qt Quick 3D `View3D` | The survivor at Qt | The picking interface grew in 6.2, 6.8 and 6.11: `pick`, `pickAll`, `pickSubset`, `pickInRect`, `rayPick`, `rayPickAll`, `closestPointPick` ([View3D](https://doc.qt.io/qt-6/qml-qtquick3d-view3d.html)). Each is a request the scene could not answer before |

What this teaches **[O]**: a scene that owns the objects has to answer every question about them
(what is under this point, in this rectangle, nearest this ray, in this subset), for every kind of
object, forever. One company with a team replaced its own scene libraries twice. One person should
not start one.

### 4.2 Libraries that let the application go down a level

| Library | How |
| --- | --- |
| deck.gl | Four rungs, documented as such: composite layers, subclassed layers, layer extensions, and primitive layers written from scratch with "full control of the layer lifecycle" ([custom layers](https://deck.gl/docs/developer-guide/custom-layers)). Picking by color in an offscreen buffer, with instance ids ([picking](https://deck.gl/docs/developer-guide/custom-layers/picking)). Large coordinates by an origin per layer ([coordinate systems](https://deck.gl/docs/developer-guide/coordinate-systems)); its 64-bit shader mode was deprecated in v6.3 and moved out to an extension in v8.1 ([Fp64Extension](https://deck.gl/docs/api-reference/extensions/fp64-extension)) |
| three-d | Four named levels: `context` ("requires a solid understanding"), `core` ("at least some knowledge"), `renderer` ("requires no knowledge of graphics concepts"), `window` ([README](https://github.com/asny/three-d)). On OpenGL, so not usable here, but the ladder is the lesson |
| three.js | `OrbitControls` "is an addon, and must be imported explicitly" ([docs](https://threejs.org/docs/pages/OrbitControls.html)). Wide lines are addons too (`Line2`, `LineMaterial`): the core's `linewidth` is always 1, the addon needs the resolution set, has round caps and joins only, and a `worldUnits` switch ([LineMaterial](https://threejs.org/docs/pages/LineMaterial.html)) |
| Qt Quick 3D Helpers | A separate module of 29 types: `AxisHelper`, `GridGeometry`, `InfiniteGrid`, `OrbitCameraController`, `WasdController`, a level of detail manager, geometry providers ([module](https://doc.qt.io/qt-6/qtquick3d-helpers-qmlmodule.html)) |
| ImGuizmo | "Each widget is a standalone .h/.cpp pair that can be used independently"; it takes 4x4 float matrices and has "no additional dependencies" ([README](https://github.com/CedricGuillemet/ImGuizmo)) |
| transform-gizmo 0.11.0 | `Gizmo::update` takes input, `Gizmo::draw` returns vertices; "can be easily used with any framework"; it takes `mint` types, not glam's ([docs](https://docs.rs/transform-gizmo)) |
| MapLibre | `CustomLayerInterface`: `onAdd`, `prerender`, `render`, `onRemove`, with `triggerRepaint` and context lost and restored events ([interface](https://maplibre.org/maplibre-gl-js/docs/API/interfaces/CustomLayerInterface/)). The way out is a hook into the owner's pass |
| OCCT 8.0.2 AIS | A presentation's `Compute` is separate from its `ComputeSelection`, which declares sensitive entities with owners; selection is an overlap search in three levels of BVH ([guide](https://occt3d.com/dev/doc/overview/html/occt_user_guides__visualization.html)). Drawing and picking are two descriptions of the same object, on purpose |
| re_renderer 0.47.0 | "A wgpu based renderer for all your visualization needs": `LineDrawableBuilder`, `PointCloudBuilder`, a picking layer with object and instance ids, outlines ([docs](https://docs.rs/re_renderer)). The nearest thing to what is asked. It owns the view builder, has 44 dependencies, glam in its interface and is on wgpu 30 **[M]** |
| Bevy 0.15 and later | Picking came into the engine from a plugin, with backends; the mesh backend is "a naive raycast against the full mesh" and "disabled by default" ([news](https://bevy.org/news/bevy-0-15/)). Gizmos are an "immediate mode drawing api ... for visual debugging" ([bevy_gizmos](https://docs.rs/bevy_gizmos)) |
| ImPlot | Immediate mode; "tens to hundreds of thousands of points without issue", "don't expect millions to be a buttery smooth experience"; 3D is a separate project ([README](https://github.com/epezent/implot/blob/master/README.md)) |
| PixiJS 8 | "Do not call `.clear()` and rebuild every frame": geometry is recorded once and shared through a `GraphicsContext` ([Graphics](https://pixijs.com/8.x/guides/components/scene-objects/graphics)) |
| iced 0.14.0 | A `shader` widget with `Program`, `Primitive` and `Pipeline` traits and a `Storage` for the application's types ([module](https://docs.rs/iced/latest/iced/widget/shader/index.html)): the door, like `GpuView`, and nothing above it |

What this teaches **[O]**:

1. The parts people reuse are the independent ones: a controller, a line unit, a gizmo, a grid. They
   are addons or helper modules even where the core is a scene.
2. The libraries that let you down a level do it because the upper level is built from the lower one
   in public. deck.gl's own layers are primitive layers. three-d's renderer is built on its core.
3. Picking has two honest forms, and good libraries keep both: tests on the CPU against a description
   of the object, and an id picture on the GPU. Neither replaces the other.
4. Wide lines are where everyone is surprised. The platform gives one pixel, and the helper that
   gives more has fewer options than people expect (three.js: round only).
5. Large coordinates are solved by an origin per batch, not by 64-bit shaders.
6. A math library in the interface is avoidable: ImGuizmo takes float arrays, transform-gizmo takes
   `mint`.

### 4.3 Versions, which decide adoption

Read from the crates.io API. **[M]**

| Crate | Version, date | wgpu | glam |
| --- | --- | --- | --- |
| wgpu | 31.0.1, 2026-12-05 | | |
| Teksilo workspace | | 31.0.1 | none (examples: 0.34) |
| re_renderer | 0.47.0, 2026-12-16 | ^30 | ^0.33.11 |
| bevy_render | 0.20.1, 2026-10-28 | ^30 | ^0.33.2 |
| kiss3d | 0.47.0, 2026-10-04 | ^30 | |
| vello | 0.12.1, 2026-12-07 | ^30 | |
| egui-wgpu | 0.38.1 | ^30 | |
| nannou | 0.20.0 | ^29 | |
| iced_wgpu | 0.14.0, 2025-12-07 | ^27 | ^0.25 |
| galileo (maps) | 0.2.1, 2025-07-11 | ^24 | |
| rend3 | 0.3.0, 2022-02-12 | ^0.12 | |
| three-d | 0.19.0, 2026-04-17 | none (OpenGL) | none (cgmath) |
| wgpu_text | 31.0.1, 2026-12-24 | ^31.0.1 | |
| truck-platform | 0.7.0, 2026-12-29 | ^31.0.1 | |
| dolly (camera rigs) | 0.6.0, 2024-07-22 | | >=0.21, <=0.28 |
| transform-gizmo | 0.11.0, 2026-08-17 | | ^0.32, with mint ^0.5 |
| lyon_tessellation | 1.0.23, 2026-10-20 | none | none |

Two facts follow. No renderer that could be adopted is on Teksilo's wgpu; adopting one would tie
every Teksilo wgpu upgrade to someone else's calendar. And glam's version differs in every row that
has one, from 0.25 to 0.34: a public interface that names glam breaks at each of its minor versions.
The crates with no wgpu and no glam in their interface (lyon, earcut) are the ones that can be used
as they are, inside a unit, without showing.

## 5. Probes

All in [gpu-kit-probes/](gpu-kit-probes/README.md), with the commands. The GPU is an integrated
Radeon 890M on RADV. No window was opened.

### 5.1 Units inside an ordinary renderer

`kit/src/lib.rs` (502 lines) and `kit/src/view.wgsl` (80) hold a view uniform, a pipeline helper, a
line unit, a mesh unit and an orbit camera matrix. `kit/tests/through_gpu_view.rs` draws a lit box,
its edges and a grid with them, through a real `GpuView` with depth and 4 samples in a headless
`WidgetTree`, and reads the pixels back. **[M]**

- It compiles and passes against `teksilo-gpu` as it is. Nothing had to change in it.
- The application part is 75 lines for the resources and the renderer, with no WGSL, no pipeline, no
  `bytemuck`. The only wgpu it touches is `frame.device()`, `frame.queue()` and the pass that
  `frame.begin` returns.
- glam's `Vec3` goes into `segment(impl Into<[f32; 3]>, ..)` directly. The probe's library does not
  depend on glam.
- The probe's camera matrix, written by hand in 40 lines, equals the examples' glam matrix to 1e-3.
- Five more frames with nothing changed: `renders()` stays 1, the geometry is listed once. A camera
  move: 2 renders, still 1 listing. A size change: 3 renders, 2 listings.
- **Found by the probe, one.** `GpuTarget` is `#[non_exhaustive]` and has no constructor, so nothing
  outside a `GpuView` can make one. A unit that takes a `GpuTarget` cannot be drawn in a test of its
  own, nor in an application's offscreen test. Either `teksilo-gpu` gains `GpuTarget::new`, or the
  kit has its own target type with `From<GpuTarget>` (what the probe does).
- **Found by the probe, two.** The probe bakes the theme color into each segment, and its version is
  the model's only. A theme change would therefore not reach the lines. I wrote that bug without
  seeing it, which is the argument for colors by style index into a small table in the uniform, as
  `cad_view` does with `line: array<vec4f, 3>`: a theme change is then one uniform write and no
  upload, and cannot be forgotten.

### 5.2 How much this GPU draws

`kit/src/bin/capacity.rs`: 1920x1080, depth, 4 samples, the probe's units, the time from submit until
the GPU is done, median of 15 pictures in which only the camera moves. **[M]**

| Wide lines, 1.5 points | Count | List, upload, first picture (ms) | Picture (ms) |
| --- | --- | --- | --- |
| Short (a hundredth of the scene) | 10 000 | 2.2 | 0.46 |
| Short | 100 000 | 6.1 | 3.5 |
| Short | 1 000 000 | 53 | 23 |
| Short | 4 000 000 | 213 | 63 |
| Long (across the scene) | 10 000 | 11 | 10 |
| Long | 100 000 | 61 | 53 |

| Lit triangles (a terrain) | List, upload, first picture (ms) | Picture (ms) |
| --- | --- | --- |
| 20 000 | 1.8 | 0.49 |
| 100 000 | 10.5 | 0.71 |
| 1 000 000 | 89 | 2.6 |
| 2 000 000 | 172 | 5.8 |
| 3 000 000 | 256 | 6.1 |

What follows:

- Triangles are not the limit on an integrated GPU: 3 million in 6 ms.
- Wide lines are limited by the pixels they cover, not by their number: 10 000 long lines cost as
  much as 400 000 short ones. A network map with long links is the hard case, and a million long lines
  was left out of the probe on purpose: several seconds of fill in one submission is how a driver
  decides a GPU hangs.
- Listing and uploading a million segments takes 53 ms on the UI thread. Above about 200 000
  segments, the list has to be built off the UI thread (the guide's thread recipe), so the list type
  must be plain data that is `Send`, separate from the device objects.
- The device's `max_buffer_size` is 256 MiB (Teksilo asks for the downlevel limits). At 36 bytes a
  segment that is 7.4 million segments in one buffer, at 28 bytes a vertex 3.1 million triangles
  without an index buffer. A unit must split or refuse with a clear error beyond that.

### 5.3 What many visible items cost a `SceneView`

`kit/src/bin/scene_items.rs`: N `RectItem`s all inside a 1920x1080 view, one pan step. **[M]**

| Visible items | Layout (ms) | Paint walk (ms) | Renderer, until the GPU is done (ms) | Draw commands in the frame |
| --- | --- | --- | --- | --- |
| 10 | 0.00 | 0.01 | 0.27 | 32 |
| 1 000 | 0.00 | 0.21 | 3.2 | 3 002 |
| 10 000 | 0.03 | 4.2 | 29 | 30 002 |
| 100 000 | 0.03 | 37 | 283 | 300 002 |
| 300 000 | 0.03 | 177 | 910 | 900 002 |

Each lightweight item is three commands in the frame (a transform, the rectangle, the transform
back), and the cost follows the commands: about 3 microseconds an item. So a scene is comfortable up
to a few thousand visible items and not at ten thousand, on this machine. The existing scene probe
(`pan_scaling_probe.rs`) shows that off-screen items are free; this one shows what the visible ones
cost, which the docs do not say. The same GPU draws a million short lines in 23 ms through one
instanced unit. That gap, about a hundred times, is why the 2D business cases with many marks cannot
be answered by "use the scene" today.

I did not try the item cache modes.

**Added the same day, after a second look: the cause, and most of the remedy.** The renderer applies
transforms on the CPU, to the vertices, and yet empties its batch at every `SetTransform`,
`PushTransform` and `PopTransform`, and before every rectangle and every shape
(`crates/teksilo-render/src/renderer.rs`, the draw loop). So each item is a draw call and a buffer
write of its own. `gpu-kit-probes/scene-batching.patch` stops that: a rectangle joins a batch of
rectangles already open, a shape a batch of shapes, and a transform empties nothing. Same machine, both
columns from one session (the first is slower than in the table above, the order of size is the same).
**[M]**

| Visible items | Renderer as it is (ms) | With the patch (ms) |
| --- | --- | --- |
| 1 000 | 8.2 | 0.27 |
| 10 000 | 52 | 1.6 |
| 100 000 | 339 | 11.5 |
| 300 000 | 981 | 48 |

The pictures are the same byte for byte in a scene of 600 overlapping translucent, rounded, stroked and
rotated items at three zooms and scales (`same_picture.rs`), and the tests of `teksilo-render` and
`teksilo-gpu` pass with it. What is left at 100 000 items is mostly the paint walk on the CPU, 39 ms.
Not covered: text and paths between the rectangles, which still split the batches, and Direct3D 12 and
Metal. The patch has since been applied to `teksilo-render`, with tests.

### 5.4 What glam weighs

`glam-weight/`: glam 0.34.4 alone builds in about 4 seconds, debug or release, and has no
dependency. **[M]** Weight is not the objection to glam. Its version in a public interface is
(section 4.3).

## 6. The designs weighed

Three applications to hold each design against:

- **P, a point cloud viewer with measures**: a scan of 5 million points, colored by height, with
  distances the user draws between picked points. 3D, large, simple shapes.
- **N, a plant or network overview**: 20 000 devices and 50 000 links on a 2D plan, colored by state,
  updated ten times a second for a few hundred of them, each device reachable by keyboard and screen
  reader. 2D, many marks, live.
- **X, a section view of an assembly**: a mesh cut by a plane the user drags, the cut faces hatched,
  the near half transparent. Beyond what any small library offers: clipping, order of transparent
  faces, a hatch.

### A. Documentation, recipes and a template only

The developer copies `camera.rs`, a line shader, a pipeline function and the input wiring from the
guide or from `cargo teksilo init`, and owns them.

- P: about 700 lines copied and adapted, of which two shaders. N: the same with a 2D camera, and the
  developer writes instanced rectangles. X: the same start, then their own shader. Nothing in the way.
- Cost to Teksilo: the smallest. A guide chapter and a template of about 800 lines that must compile
  in CI.
- Effect on the rules: none, but each application inherits the gaps of the copy it took. The four
  examples show it: all four miss high contrast and the inactive window, two of four estimate label
  widths or skip line joins, and a fix in one copy reaches nobody.
- Verdict **[O]**: this is the present state, and the second example answered it by including the
  first one's camera file. It keeps out exactly the public the question wants: someone who cannot
  read 35 lines of WGSL for a wide line cannot adapt them.

### B. Independent units, called from the application's own renderer (recommended)

The code below is a sketch of the proposed interface and was not compiled; the probe of 5.1 is the
part that was.

```rust
// P: the resources
struct Scan { view: View, points: Points, measures: Lines, labels: Labels }

fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Scan, Box<dyn Error>> {
    let view = View::new(gpu.device, gpu.target);
    Ok(Scan {
        points: Points::new(gpu.device, &view),
        measures: Lines::new(gpu.device, &view),
        labels: Labels::new(gpu.device, &view),
        view,
    })
}

fn render(&mut self, r: &mut Scan, frame: &mut GpuFrame<'_>) -> Next {
    let doc = &self.document;
    // The cloud was listed on a thread; it is uploaded when its version is new.
    r.points.sync(frame, doc.cloud_version(), || doc.cloud_list());
    r.measures.sync(frame, doc.measures_version(), |lines| {
        for m in doc.measures() {
            lines.segment(m.from, m.to, Style(1));
        }
    });
    let palette = Palette::of(&self.theme.get(), self.paint_state.get());
    let camera = doc.camera.get();                     // kit::Orbit, a plain value
    let mut pass = frame.begin(palette.background());
    r.view.set(frame, &mut pass, &camera, &palette);
    r.points.draw(&mut pass);
    r.measures.draw(&mut pass);
    r.labels.draw(&mut pass);
    Next::Idle
}

// P: the widget
let input = OrbitInput::new(&doc.camera);              // drag, wheel, pinch, keys
GpuView::new(ScanRenderer::new(doc.clone()))
    .depth(GpuDepth::Depth32Float)
    .redraw_on(&doc.camera)
    .redraw_on(&doc.changed)
    .with(input)                                       // attaches the handlers
    .on_tap(move |tap, ctx| {
        let ray = doc.camera.get().ray(ctx.to_local(tap.position), size.get());
        doc.pick(pick::nearest_point(&ray, doc.index()));   // the application's index
    })
```

- P is about 150 lines with its picking, and no shader.
- N: `Rects` for devices and `Lines` for links with a `PanZoom` camera; the few hundred live devices
  are `rects.write_range(..)`, the floor plan's strategy. The keyboard and the screen reader go
  through `AccessObjects` as today, with `camera.on_screen(bounds)` for each object's rectangle.
- X: `Lines`, the camera, the input and the palette are kept. The mesh unit cannot clip or hatch, so
  the developer writes one shader and one pipeline through `view.pipeline(..)`, with the kit's view
  struct as its group 0, and draws it in the same pass between two kit draws. What is thrown away is
  one unit, about 60 lines of theirs to write in its place.
- Cost to Teksilo **[O]**: about 3 000 lines of Rust, 450 of WGSL and 2 000 of tests, by the size of
  the probe (582 lines for two units and a camera matrix) and of what the examples hold. For scale,
  `teksilo-gpu` is 1 763 lines with 2 971 of tests, `teksilo-charts` 11 325, `teksilo-terminal`
  9 277. The examples lose about 2 500 lines and three test harnesses in exchange.
- Effect on the rules: section 7. In short, none is weakened and two are improved (themes and
  contrast, pointer kinds), because the wiring is written once and tested once.
- What it does not do: it does not make the `GpuRenderer` disappear. The developer still writes a
  `setup` and a `render` of about 15 fixed lines each.

### C. A retained set of layers or objects that owns its renderer

```rust
let picture = Picture::new();
let cloud = picture.add(PointLayer::new().data(points).color_by(|p| ramp(p.z)));
let measures = picture.add(LineLayer::new());
let view = PictureView::new(picture.clone()).camera(OrbitCamera::new());
picture.on_pick(|hit| ..);
measures.push(Segment::new(a, b));
```

- P is 30 lines. N is 40, and the layer would give the `AccessObjects` list itself. This is the
  design that reads best in a README.
- X does not fit. The developer needs a custom layer interface (deck.gl's fourth rung, MapLibre's
  `CustomLayerInterface`), which means the library must publish its pass, its uniforms, its picking
  protocol and its change tracking. That is design B, plus the owner.
- Cost to Teksilo **[O]**: B, and on top an object store with keys, change tracking per layer,
  picking for every layer kind, the bridge to `AccessObjects`, the custom layer interface and its
  compatibility. Two to three times B to write, and unlike B every part depends on every other, so it
  cannot be released or abandoned piece by piece.
- Effect on the rules: it has to solve "several views of the same data" and "nothing drawn when
  nothing changes" inside itself, with its own subscriptions. The approved plan refused hidden
  subscriptions for a stated reason.
- Verdict **[O]**: refused. This is "a Teksilo 3D engine: another product" of
  [gpu-view.md](gpu-view.md) section 4.5, by the front door. Section 4.1 is what happens to these.
  **What would reopen it**: two applications written by different people on design B that both wrap
  the units in the same owner. Then the owner is known, not guessed, and it can be written on top of
  the public units without touching them.

### D. Adopt or adapt an existing crate

- Whole renderers (re_renderer, bevy's, kiss3d, rend3): none on wgpu 31, all with glam in the
  interface where they have one, 44 to 55 dependencies for the first two **[M]**. re_renderer is the
  closest in purpose and is built for one application's needs; its interface changes with that
  application.
- Small crates, inside units, not showing: yes. `lyon_tessellation` for filled and stroked 2D paths
  if the kit ever offers them, `earcut` for polygons (already used by `cad_view`). Neither has wgpu
  or glam in its interface.
- Verdict: adopt nothing that draws. Use tessellators behind the units where needed.

### E. Extend `teksilo-scene`

- N is what the scene is for, and it already has what N needs most: items, selection, keyboard and
  screen reader per item, magnetism. At 20 000 devices and 50 000 links it is about a hundred times
  too slow on the default path (section 5.3).
- P and X are out: a scene is a 2D plane with one affine `f32` transform per view.
- Making the scene fast for many items is a renderer change (batching the lightweight tier, or an
  instanced item kind), inside a crate of 58 378 lines. It would serve every existing scene user. It
  is a different project from this one, and it is the honest alternative for the 2D half of the
  public. Section 11, decision 9.

## 7. Against Teksilo's rules

| Rule | Design B |
| --- | --- |
| Nothing is drawn when nothing changes | A unit holds no signal and asks for no frame. `redraw_on` stays the application's list. Measured in the probe (5.1). The camera input writes its signal only when the camera changes. No damping or inertia by default: three.js's damping needs an update at every frame, which is what this rule forbids. The animated move returns `Next::NextFrame` only while it runs, as `Flight` does today |
| Keyboard and screen reader reach what is drawn | `AccessObjects` stays the application's closure: only the application knows what an object is called. The kit gives what the four examples wrote by hand: `camera.on_screen(point or bounds) -> Option<Rect>`, and the Enter and Escape protocol between the camera and the objects in the input type. A unit cannot produce the list by itself, since it holds segments, not objects. This is the price of having no object store, and I think it is the right one |
| Touch, pen, trackpad | The input types wire `on_pinch`, `.touch_action`, `.endless_drag()`, `.context_menu_on_release()`, the wheel that reports no position, and a reach for coarse pointers in the pick helpers. Written once and tested with the tree's touch and pen test interface, instead of once per example |
| GPU loss | A unit is a field of `Resources`. Its version is stored in the unit, so a new unit after a loss holds nothing and uploads at the next `sync`. The list closure is called again, which is why the list must come from the model and not be kept by the unit. By construction; not run against a simulated loss here |
| Themes, inactive window, high contrast | A `Palette` made from the theme and the paint state, with colors by style index in the view uniform: a theme change is one uniform write. High contrast can widen lines in one place. Today none of the four examples follows the paint state |
| Several windows and views of the same data | A unit's pipeline belongs to a view; its buffer should be shareable. The guide's `Weak` recipe for a shared mesh applies if the buffer is a value of its own (`LineBuffer`, an `Rc`) that two units draw. The probe does not do this: its units own their buffer, and two views would upload twice. It has to be in the design from the first unit, and a test with two views and one upload has to prove it |
| UI thread | Lists are plain `Send` data, built on a thread when they are large (5.2), handed over with the guide's recipe. `sync` only uploads |
| wgpu coupling and semver | The kit's interface takes `&wgpu::Device` and `&mut wgpu::RenderPass`, through `teksilo::gpu::wgpu`, exactly as `teksilo-gpu` does. It adds no new coupling. It adds surface to port at each wgpu upgrade, but it is the surface every application ports today: the fields that changed between wgpu versions (`bind_group_layouts: &[Some(..)]`, `immediate_size`, `multiview_mask`, `depth_write_enabled: Some(..)`) are in the four examples' pipeline functions. An application that uses only units has nothing to port |
| Windows, macOS, Linux, integrated GPUs | The units need instancing, one uniform buffer and vertex buffers: inside the downlevel limits Teksilo asks for. No storage buffer, no compute. The id target is `R32Uint`, which the floor plan already uses. Measured on one integrated GPU on Vulkan only. Direct3D 12 and Metal have to be run on the `win` and `mac` workers before a release |

## 8. The recommended design in detail

### 8.1 Where it lives

A crate `teksilo-gpu-kit`, depending on `teksilo-gpu`, `teksilo-core` (signals and handlers, for the
input types), `teksilo-tokens` (colors) and `bytemuck`. No widget crate, no math crate. Umbrella
feature `gpu-kit`, implying `gpu-view`. Unpublished until step 4 below.

Not inside `teksilo-gpu`: that crate is the door, is small, and its tests are about when a picture is
drawn. Keeping the kit apart means the kit can be refused or removed without touching the door.

### 8.2 What is in the first version

| Unit | What it draws or does | Taken from |
| --- | --- | --- |
| `View` | The view uniform (matrix, size, scale, light, style table), group 0, and `pipeline(..)` for the view's target with reversed depth. Its WGSL struct is a public string the application's shader can start with | All four |
| `Palette` | Linear colors from the theme and the paint state, up to 16 styles (color, width) | All four, plus the gap |
| `Lines` | Segments and polylines, width in points or in model units, round caps and joins, a depth lift, a dash, style by index, an optional key | cad, mind map, floor plan |
| `Points` | Discs and squares of a size in points or model units, style or color each, an optional key | mind map's nodes |
| `Mesh` | Lit triangles with position, normal, style or color, an optional key; a highlight for the hovered, selected and current keys | cad |
| `Rects` | 2D rectangles with rounded corners and a border, in model units | timeline's clips, floor plan |
| `Labels` | A label atlas on a `GpuCanvas`, with measured widths, drawn at anchors with or without depth | mind map's `names.rs` |
| `Grid` | A ground or plane grid that follows the zoom | cad |
| `Orbit`, `PanZoom`, `Axis` | Cameras as plain values: matrix, project, ray, on-screen bounds, zoom at a point, fit, lerp. `f64` target and `f64` axes | `camera.rs`, floor plan, `axes.rs` |
| `OrbitInput`, `PanZoomInput`, `AxisInput` | The handlers: drag by button, wheel, pinch, keys, focus, the object protocol | cad `main.rs`, mind map `editor.rs`, timeline `view.rs` |
| `Flight`, `Motion` | An animated camera move with reduced motion; the lighter picture while moving | cad, mind map, the guide |
| `pick` | CPU tests: ray against triangles, nearest point, nearest segment, rectangles, with a reach by pointer kind | cad, mind map, timeline |
| `IdPick` | An id picture around a point, read back, nearest id | floor plan |
| `testing` | The headless window and the offscreen draw | Three `tests.rs` |

Three ways to give a unit its data, because the examples need all three (3.3): `sync(frame, version,
list)` replaces on a new version, `write(frame, list)` at every picture into a buffer that grows, and
`write_range(frame, at, items)`.

Large coordinates: a batch has an `f64` origin, its items are `f32` offsets from it, and the view
gives each batch the difference between its origin and the camera's, computed in `f64`. This is
deck.gl's origin per layer, and the timeline already does the same by hand.

### 8.3 What stays out, and why

| Out | Why |
| --- | --- |
| A scene, layers, an object store, a renderer | Section 6, design C |
| Materials, textures on meshes, shadows, environment light | An engine's work. A business picture needs shape and state, not appearance. Whoever needs more writes the shader, with the kit's view |
| Transparency with correct order | Needs sorting or an order-independent pass. Units draw opaque, plus blended lines and labels drawn last |
| Miter and bevel joins, arrow heads, line patterns beyond one dash | three.js stopped at round. Miter needs adjacency and a limit, and doubles the unit |
| Map tiles, projections, geodesy | A product of its own (MapLibre, galileo). An application can draw its own tiles as textured rectangles with its own shader |
| Model loading (glTF, STEP, IFC, LAS) | File formats are the application's, and each pulls a dependency tree |
| Level of detail, out-of-core data, spatial indexes | They follow the data. The kit documents the limits of 5.2 and leaves the index to the application; `IdPick` is the way to pick without one |
| Volume rendering, clipping planes, hatches, stencil fills | Application shaders. The floor plan's stencil fill stays in the floor plan |
| Transform gizmos (move, rotate, scale handles) | Useful, independent, and a unit of its own later if asked. Not needed by any of the four examples |
| Plots with axes, legends and ticks | `teksilo-charts`. A zoomable line plot for signals belongs there, not here |
| A 2D vector drawing interface (paths, fills, gradients) | That is `Canvas` and `GpuCanvas` |

**Applications it still would not serve**: a GIS with tiled maps; a CAD kernel's viewer with
sections and transparent parts (it keeps the cameras, the input and the lines, and writes its faces);
a point cloud above about 15 million points, which needs out-of-core levels of detail; medical or
seismic volumes; anything photorealistic; a game. And the business developer who will not write a
`GpuRenderer` at all: for that person the answer is the scene or the charts, and the limit measured
in 5.3.

### 8.4 Steps, each useful alone

Each step ends with code removed from an example and the example's own tests passing unchanged.
Those tests are the proof: they already check pictures, picking, the accessible list and the number
of renders.

1. **`View`, `Palette`, `Lines`, `Mesh`, `Grid`, `testing`, and `Orbit` with `OrbitInput` and
   `Flight`; port `cad_view`.** Proof: `cad_view`'s tests pass; `render.rs` and `view.wgsl` go from
   426 lines to about 120; `camera.rs` (186) leaves the example; `part_view` and `Views` in `main.rs`
   lose about 200. New tests in the kit: a picture of each unit read back; a theme change is no
   upload; two views draw one buffer with one upload; the input types driven with a mouse, a finger,
   a pen and a pinch, ending with `assert_no_leaked_pointer_state()`; five repaints are no render.
2. **`Points`, `Labels`, `Motion`; port `mind_map_3d`.** Proof: its tests pass; the `#[path]` camera
   is gone; `names.rs` (154) is about 30; `render.rs` and `map.wgsl` (631) about 250. This is the
   step that shows whether a second, different 3D application fits the same units. If it does not
   without new options on every unit, stop (8.6).
3. **`Axis`, `AxisInput`, `PanZoom`, `PanZoomInput`, `Rects`, `write` and `write_range`, `IdPick`;
   port `timeline` and `floor_plan`.** Proof: their tests pass, including the measure tests
   (`--ignored`), whose figures must not get worse. `axes.rs` keeps its clock and graduation labels;
   the waveform and the stencil hatch stay the examples' own shaders, drawn between kit draws, which
   is the test of going down a level.
4. **A fifth example written only with the kit, and the guide.** A point cloud with measures
   (application P), because none of the four covers it and it is the 3D case a business developer
   meets first. The guide gains a "which tool" page with the figures of section 5. The crate is
   published with this step and not before.

Run on the `win` and `mac` workers at steps 1 and 3 (Direct3D 12, Metal), and once on a software
adapter in CI.

### 8.5 Which example shrinks, and by how much

Estimates from the tables of section 3, not measured. **[O]**

| Example | Source lines today (with WGSL, without tests) | After | Mostly from |
| --- | --- | --- | --- |
| cad_view | 1 822 | about 1 150 | `camera.rs`, `render.rs`, `view.wgsl`, the wiring in `main.rs` |
| mind_map_3d | 2 156 (and the shared camera) | about 1 550 | `names.rs`, `render.rs`, `map.wgsl`, `Flight`, the wheel and key handlers |
| timeline | 2 917 | about 2 550 | `axes.rs`, the clip rectangles, the pipeline code |
| floor_plan | 2 405 | about 1 950 | The camera, the label atlas, the id picking, the pipeline code |
| The three `tests.rs` | 2 295 | about 1 650 | The headless window and the offscreen draw |

About 2 700 lines leave the examples, and about 3 450 of library and 2 000 of tests arrive. The kit
does not pay for itself in lines inside this repository. It pays if a fifth application is written,
and in the two gaps it closes for all of them (contrast and inactive window, one set of pointer
handling).

### 8.6 Risks, and what would make me abandon it

| Risk | How it shows | Answer |
| --- | --- | --- |
| Options multiply | Each port asks for a switch on `Lines` or `Mesh` | A unit has at most what two examples need. The rest is the application's shader. If step 2 cannot be done without adding switches that only the mind map uses, the units are the wrong cut |
| The interface is frozen too early | A public type that step 3 has to break | Nothing is published before step 4 |
| The units hide a cost | A `sync` that re-lists when it should not, a unit that allocates per picture | The examples' measure tests, and a render count test per unit |
| wgpu upgrades cost more | The kit's port is larger than the examples' was | Compare at the next wgpu major: the kit's diff against the four examples' pipeline diffs at the last one |
| Nobody uses it | No question, no issue, no application after a release | See below |

**Abandon** if any of these holds:

- After step 1, `cad_view` has not lost at least a third of its non-test lines with its tests
  unchanged.
- After step 2, `mind_map_3d` needed more new options on the units of step 1 than it used as they
  were.
- The fifth example (step 4) needs a shader of its own for anything in the table of 8.2.
- A full release cycle after `GpuView` itself is out, the only users of the kit are the examples.
  Then keep the units as the examples' shared module, unpublished, which is still better than
  `#[path]`.

## 9. The strongest argument against

`GpuView` is unreleased, and its release gate (a hardware Windows GPU, NVDA, real mice) is still
open. Its four examples were written by the same hand in the same weeks, so their agreement about
what is general is weaker evidence than four independent applications would be. A library cut from
them risks being the average of four demos.

The public the idea wants to reach is described as business developers who are not graphics
programmers. Of the cases named, plans, network maps, supervision and Gantt charts are 2D pictures of
objects with names, states and actions. That is what `teksilo-scene` is, with its per-item
accessibility, and the measurement in 5.3 says its limit is speed, not features. An instanced fast
path in the scene would give those developers what they ask for with no renderer to write at all,
and would serve the existing scene users too. The kit gives them a faster picture and leaves them
the object list, the selection and the accessible names to write themselves.

What I answer: both are true, and they are not the same project. The kit is for what the scene can
never do (3D, `f64` axes, a million marks) and for the developer who has already chosen `GpuView`.
The order of steps makes the kit earn its place by deleting example code before it is public. But if
Cyril has room for one of the two, the scene's fast path reaches more of the stated public, and I
would do that first. That is decision 9.

## 10. The interface on paper, against the four examples and one more

| Application | Fits | Where it breaks |
| --- | --- | --- |
| cad_view | Faces as `Mesh` with keys, edges and dimensions and grid as `Lines` with three styles, `Orbit`, `OrbitInput`, `Flight`, ray picking from `pick`, `on_screen` for the accessible list | The stripes on the current face are its own look. Either the `Mesh` highlight offers one cue for the current key (an outline or a tint) and the example changes its look, or the example keeps a face shader of 40 lines on the kit's view. I would change the look. The `AnchorLayer` fields stay as they are |
| mind_map_3d | Nodes as `Points`, links as `Lines`, names as `Labels` with depth, `Motion`, screen picking with a reach | Links fade with depth and nodes carry a ring for the current one. The fade is one more option on `Lines` that only this example uses: by the rule of 8.6 it stays the example's shader, or the example drops the fade. Names hidden by nearer nodes need `Labels` to test depth against discs drawn as quads, which works only if `Points` writes the depth of a disc and not of its quad's corners: to verify in step 2 |
| timeline | `Axis` twice, `AxisInput`, clips as `Rects` written at every picture | Two axes with different units are not a camera matrix: `View` needs a form made from two `Axis` values. The waveform inside a clip is its own shader and stays. The names painted by a sibling widget stay. The shrink is the smallest of the four |
| floor_plan | `PanZoom` over the scene's signals, walls as `Lines` in model units with `write_range`, names as `Labels`, `IdPick` | The camera lives in the `SceneView`'s signals, so `PanZoom` must be able to wrap signals it does not own. Walls 100 000 strong meet at corners: round joins are right for opaque walls and wrong for a translucent selection tint. The stencil hatch needs `Depth24PlusStencil8` and two pipelines of its own, and `View::pipeline` must let the application give a stencil state. Picking a wall that becomes a scene item stays the example's |
| A point cloud with measures (P, none of the four) | `Points` with a color each, `Lines` and `Labels` for measures, `Orbit`, nearest-point picking | 5 million points at 16 bytes are about 76 MiB: one buffer, inside the limit, but listed off the UI thread. Picking the nearest of 5 million points needs the application's index or `IdPick`; `pick::nearest_point` over a flat list is too slow and the docs must say so. Point size that follows distance, and hiding points behind others cheaply, are things a scan viewer asks for on its first day and the unit does not have |
| A section view (X) | Cameras, input, lines, palette | The faces are the application's from the first line, as section 6 says. The kit's part is about half of such a viewer, not most of it |

Three things come out of this that the probe did not show: `View` needs a 2D form from two axes,
`PanZoom` must wrap signals, and `View::pipeline` must take a stencil state. None changes the design.
The mind map's depth question is the one I cannot settle on paper.

## 11. Decisions that are Cyril's

Answered on 2027-01-01:

| Decision | Answer |
| --- | --- |
| 1. Do it | Yes: Skribisto will use it |
| 2. A camera in the interface | Yes, the refusal is reversed |
| 3. Design | B |
| 4. Crate and feature | `teksilo-gpu-kit`, `gpu-kit`, `teksilo::gpu::kit` |
| 5. Type and method names | As proposed |
| 6. Math | `impl Into<[f32; 3]>`, matrices as arrays, math written by hand inside |
| 7. `GpuTarget` | The constructor, `GpuTarget::new` in `teksilo-gpu` |
| 8. Colors | By style index, a color per item as the exception |
| 9. The scene's speed | The batching fix, done first and separately |
| 10. Fifth example | The point cloud with measures |
| 11. The examples' own cues | The look of `cad_view` and `mind_map_3d` may change |
| 12. Publishing | When all the steps are done |

The questions, as they were asked:

1. **Whether to do it at all**, against section 9, and whether before or after the first release of
   `GpuView`.
2. **Reversing the refusal of a camera in Teksilo's interface** (section 2), given that it is in a
   crate above `teksilo-gpu` and names no math crate.
3. **Design B and the refusal of C.** In particular: that no object store and no automatic
   `AccessObjects` list is the right price.
4. **The crate and feature names.** Proposed: `teksilo-gpu-kit`, feature `gpu-kit`, path
   `teksilo::gpu::kit`. Others: `teksilo-gpu-draw`, `teksilo-gpu-units`, `teksilo-view3d` (wrong: half
   of it is 2D).
5. **The type names.** Proposed: `View`, `Palette`, `Style`, `Lines`, `LineList`, `LineBuffer`,
   `Points`, `Mesh`, `Rects`, `Labels`, `Grid`, `Orbit`, `PanZoom`, `Axis`, `OrbitInput`,
   `PanZoomInput`, `AxisInput`, `Flight`, `Motion`, `pick`, `IdPick`. `View` may be confused with
   `GpuView`; `Sight` or `ViewUniform` are alternatives. Method names `sync`, `write`, `write_range`,
   `draw`.
6. **Points as `impl Into<[f32; 3]>` and matrices as arrays**, with hand-written math inside (about
   150 lines with tests), against a private glam dependency, against `mint`. I propose the first: no
   dependency, and glam's, nalgebra's and cgmath's vectors all convert.
7. **`GpuTarget::new` in `teksilo-gpu`**, or a target type of the kit's own. I propose the
   constructor: an application's offscreen test needs it too.
8. **Colors by style index in the uniform**, with a color per item as the exception, against a color
   per item everywhere. I propose the index, for the reason in 5.1.
9. **The scene's speed with many visible items** (5.3): a fast path in `teksilo-scene` for the 2D
   business cases. Most of it is the batching fix of 5.3, small enough to be done first whatever is
   decided for the kit; a faster paint walk is what would come after.
10. **The fifth example**: a point cloud with measures, or another.
11. **Changing the look of `cad_view` and `mind_map_3d`** where a cue is their own (stripes, fade),
    against keeping small shaders in them.
12. **When to publish**: I propose not before step 4.

## 12. What I did not check

- Direct3D 12 and Metal. Every figure is one integrated GPU on Vulkan.
- A simulated GPU loss with units in `Resources`. The argument is by construction.
- Whether depth-tested labels and discs agree (section 10, mind map).
- Whether an item cache mode changes 5.3, and what the batching patch gives with text and paths.
- The reason rend3 was archived. The archive and its date are measured; the cause is not stated
  where I looked.
- VTK's pickers and widgets, Slint's wgpu access, Coin3D's draggers, regl, Makepad, RealityKit and
  SwiftUI's 3D views: not read (two pages returned an error, the rest I judged less instructive than
  those in section 4). VTK's two update rates, moving and still, are from its interactor's
  documentation read earlier and are the model for `Motion`.
- The shrink figures of 8.5. Only the probe's 75 lines against 426 is measured, and the probe draws
  less than `cad_view` does (no hover, no selection, no dimensions).
- Demand. There is no user of `GpuView` outside this repository to ask.

## 13. Sources

Inside the repository: `docs/gpu-view.md`, [gpu-view.md](gpu-view.md),
[gpu-view-versatile.md](gpu-view-versatile.md), `crates/teksilo-gpu/`, `examples/cad_view`,
`examples/timeline`, `examples/floor_plan`, `examples/mind_map_3d`,
`crates/teksilo-scene/tests/perf/pan_scaling_probe.rs`.

Outside, all read on 2027-01-01: the links in section 4, the crates.io API for the versions of
section 4.3, and the GitHub API for repository states (archived flag, last push).

## 14. What the steps gave

### Step 1, 2027-01-01

- **`cad_view` lost 38 % of its source**, without its tests and with its shader: 1 541 lines to 951,
  and 1 283 to 785 without blank lines and comments. **[M]** More than the third of 8.6, so the work goes on.
  `render.rs` and `view.wgsl` went from 426 lines to 116. Its nine tests check what they checked;
  only the types they name changed.
- The camera left `cad_view`; `mind_map_3d` keeps its copy until step 2.
- The kit has 32 tests. Thirteen mechanisms were taken out in turn. Four went unnoticed: three have a
  test now, and the fourth was not needed and is gone.
- **A defect the port found.** Two fingers never zoomed in `cad_view` nor in `mind_map_3d`: both said
  `TouchAction::NONE`, which forbids the pinch. `OrbitInput` says `PINCH_ZOOM`, and the finger that was
  turning the camera stops when a second one comes.
- **What differs from the interface above**, approved by Cyril on 2027-01-01:
  - A unit is made from the `View` (`Lines::new(&view)`), which has the device and the target.
  - `sync` takes no frame. Two views share what they show with a `LineBuffer` or a `MeshBuffer`.
  - Positions of the world are `impl Into<[f64; 3]>`; those of the items are `impl Into<[f32; 3]>`, from
    the origin of their list.
  - New names: `Camera` and `Sight` (a camera of the application's own), `Pass`, `Shader`, `Look`,
    `Paint`, `Marks`, `List`, `Shared`, `MeshList`, `MeshBuffer`, `linear`, `STYLES`,
    `Palette::signal`, `pick::{Ray, Hit, nearest_triangle}`, `testing::{Window, Pixels}`.
- **It was not published before the four steps were done** (decision 12), and `teksilo`, which names
  the kit behind a feature, could not be either. Both can be now.

### Step 2, 2027-01-01

- **`mind_map_3d` lost 38 % of its source** too, without its tests and with its shader: 2 087 lines to
  1 316, and 1 708 to 1 051 without blank lines and comments. **[M]** `camera.rs`, `names.rs` and
  `map.wgsl` are gone, and `render.rs` went from 422 lines to 126. Its tests check what they checked,
  in the kit's window; the pinch has a new one.
- **The condition of 8.6 for giving up was not met**: the port asked for no new option on the units of
  step 1. It uses `View`, `Lines`, `Orbit`, `OrbitInput`, `Flight`, `Palette` and `testing` as they were.
- **The depth question of section 10 is settled.** A label under a ball has the depth of the near side
  of its ball, and a radius more: links that come to the node pass behind it, a nearer node hides it.
  One that is turned away leaves with its ball.
- **What the picture lost**: what is far no longer fades into the background. Nodes and names
  are where they were, at the size they were.
- A sheet has room for some hundreds of texts, and more names than that in the view leave the smallest
  out, without drawing again and again to have them.
- Twenty-one mechanisms of the three units were taken out in turn. Five went unnoticed, and have a
  test now.
- **New names**, approved by Cyril on 2027-01-01: `PointList`, `PointBuffer`, `LabelList`, `LabelSheet` (`canvas`,
  `drawn`, `want`, `under`), `Labels::{sizes, lighter}`, `Look::on`, `Palette::text_scale`,
  `Motion::moving`. `Labels::sync` takes the frame, which has the sheet.

### Step 3, 2027-01-01

- **`timeline` and `floor_plan` lost a tenth of their source**, without their tests and with their
  shaders: 2 926 lines to 2 637 and 2 414 to 2 157, or 11 % and 12 % without blank lines and comments. **[M]**
  That is less than 8.5 expected (2 550 and 1 950). What is left is their own: the sound, the scene, the
  doors and windows, the hatches. Their tests check what they checked, in the kit's window.
- **The measures.** `floor_plan` costs what it did: 0.41 to 0.51 ms a step of the whole plan (0.36 to
  0.42 before), 0.51 to 0.85 ms in one house (0.42 to 0.56), A1 in 0.20 to 0.24 s (0.19 to 0.22). Runs of
  the same program differ by as much. A step of `timeline` takes about 0.1 ms more than before, 0.30 to
  0.54 ms against 0.25 to 0.38 in turn, of which `render` is 0.06 ms. Both limits are 2 ms. **[M]**
- **One limit of `floor_plan`'s own was already passed before the port on this machine**: the longest turn of an
  A1 export is 110 to 144 ms, where the test wants less than 100; it was 110 and 124 ms with the old code.
  It is a measure, which the ordinary run ignores.
- **What `floor_plan` did not take**: `Lines` for its walls, and `Labels` for its names. A wall has a
  kind, drawn as a window or as a door with its swing. A length lies along its wall, beside it, and only
  where the wall is long enough: three options no other example would use. Both stay shaders of its
  own, which is the test of going down a level: they read the camera and the styles, and the view
  makes their pipelines, the stencil and the edges of the triangles included.
- **`PanZoom` does not wrap signals.** It is a value, and `floor_plan` makes one from the four
  signals of its scene at each picture.
- **What the pictures gained**: high contrast, and the colors of a window that is not the active one.
  The frame of what the keyboard is on is in the color of the text and over the waveforms, which hid
  part of it in `timeline`.
- **41 mechanisms of the new code broken one at a time**: the tests missed 13. 12 now have one, and the
  last is gone: it cut the far sides of a rectangle much larger than the picture, and without it two
  renderers (AMD and llvmpipe) draw one of 10^22 pixels to the pixel. Among the 12, every size
  in points on a screen of two pixels a point, which no test of the kit had shown: hence
  `Window::set_scale`.
- **What differs from the plan**, approved by Cyril on 2027-01-01: one `PanZoomInput` for both cameras, through
  the trait `Plane`, in the place of an `AxisInput`. No `write_range`: nothing uses it.
- **New names**, approved with them: `Plane`, `View::flat`, `Shader::{stencil, writes}`, `Shader::new` with the names of its
  two functions, `Paint::selected`, `Look::rounded`, `RectList`, the methods of `Axis`, `PanZoom` and
  `IdPick`, `kit_pixels_per_unit`, `testing::Window::{set_scale, turn, timed_frame}`.
- **On other machines**, at this step's commit: the four examples and the kit's tests pass on a Mac Mini M4
  (Metal) and on a Radeon 780M under Windows 11 (Direct3D 12), and no fault found there is the kit's. In
  `floor_plan` a length is written over the partition that ends at its wall, as before the port, and at
  one place the edge of a wall moved by a pixel more or less than the rest as the plan was panned: I take it
  for an edge that falls on a sample, where the last bit of an `f32` decides, and did not prove it.
  Pinch, a real mouse and a screen of two pixels a point were not tried.

### Step 4, 2027-01-01

- **`examples/point_cloud` is written with the kit alone**: five million points in 64 tiles, from a
  thread, and distances measured between them. It has no shader of its own, so the last condition of 8.6 for
  giving up that can be judged before a release is not met.
- **What it asked for, and the kit did not have**:
  - *Small points.* Each point was a disc of 32 corners: five million took 57 ms. A disc has now the
    corners its size needs, 4 up to three pixels wide, and the same picture takes 6.7 ms without
    samples. **[M]** With the 4 samples of the example it is 14 to 15 ms, and 4 ms while the camera moves, with
    a quarter of the points, a pixel wider. Balls keep their 32 corners: 58 ms for five million.
  - *An item in front of the rest*, `Look::in_front`. A measure through a roof was hidden, and only its ends
    showed. This is one option with one user, against the rule of 8.6: I took it because the alternative was
    a shader of the example's own, which is the other condition.
- **What it did not need**: a nearest point in `pick`. The application has its tiles, each with its box, and
  finds the nearest of five million in 0.8 to 1.2 ms on the thread of the window. **[M]** `Points` in units
  of the model, which section 10 thought a scan viewer wants first, exist and are too slow for this many.
- **The thread of the window** gives one tile a picture to the GPU: 1.4 to 2.4 ms, 18 ms at most, where the
  whole scan at once takes 200 ms. **[M]**
- **The guide** says which tool to take by how much there is to draw (`docs/gpu-view.md`, "By how much there
  is to draw").
- 23 mechanisms of the new code were broken one at a time. The tests missed six; five have a test now, and the
  sixth only says twice what the selection already says.
- **On other machines**: the tests pass on the Mac Mini M4 and the Radeon 780M of step 3. One fault found
  there was the kit's: the stripes of what the keyboard is on were in the color of the text, and did not show
  on a line of that color. They now take its opposite where the contrast is under 3. Six were the example's, and are corrected, with a test for the first five: no
  mark on the measure the keyboard is on; of two lengths over one another a click took the hidden one; the
  point shown stayed where it was after a flight; "Whole scan" cut a corner; a pan over few points made three
  in four blink; a window could be too narrow for its two sides. The lesson of the fifth is in the guide:
  a lighter picture is for items that are dense on the screen. Seen from near, the example draws all the
  points of the tiles that show, which takes 3 to 7 ms with the GPU. **[M]**
- **New name**, approved by Cyril on 2027-01-01: `Look::in_front`. `Points::draw` takes `&mut self`.

### The reviews of the whole, 2027-01-01

Fable, then Grok, read the four steps and what was changed in the framework meanwhile. Corrected, each with a
test that fails without the correction unless said otherwise:

- **What is in front** was hidden by what had more than half of the depth, which a camera of the application's
  own reaches easily. It has now the nearest eighth, not the nearest half. `Mesh` ignored `Look::in_front` and
  `Look::lifted`.
- **`IdPick`**: a pointer held far out of the view made the picture fail, and an item was found up to 9.9 pixels
  away where the documentation says 7.
- **The keys** `u32::MAX` and `u32::MAX - 1` showed as selected, hovered and current. They are no keys.
- **Cameras**: an `Orbit` of no distance showed nothing and sent its grid at each picture. A `PanZoom` at its
  limit could change in the last bit, and so draw again. Neither `Orbit` correction has a test of a picture.
- **The examples**: a click on a length missed it with larger text (`point_cloud`); a wave went a pixel out of
  the round corner of its clip (`timeline`, no test: one pixel, at the loudest).

Left as they are: the stripes may shift where two tiles of an export meet; a color one sees through is darker
where two segments of a polyline join in a flat view, which `Lines` says now; a name that the lighter picture
leaves out for 150 ms can still be clicked (`mind_map_3d`). One finding did not hold: that `IdPick` sees the
camera of the last export. What `View::begin` writes reaches the GPU before the whole picture, the ids
included.
