<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Making `GpuView` versatile: the plan

- **Status: plan approved by Cyril; steps 1 to 8 are done.** What is left is the release gate (section 6). Written 2026-12-31 on `59de65dd2`
  (v0.33.1 and the unreleased `GpuView`). It follows [gpu-view.md](gpu-view.md), and corrects it where
  section 10 says so.
- **Question.** `cad-view` shows that a 3D part works. What is missing for a timeline, a 2D
  architecture plan, a 3D mind map, and what comes after them? Is `GpuView` based on a model, as
  `teksilo-scene` is?
- **Method.** Two independent opinions on a neutral brief, one from a Fable agent, one from Grok,
  neither told what the other or I thought. Their claims, and mine, were then checked in the source or
  run: [gpu-view-probes/versatile/](gpu-view-probes/versatile/). Section 8 says who was wrong where. Grok
  then reviewed this plan against the source; its remarks, 25 then 6, are answered in section 9.
- **Tags.** **[M]** measured or run here (Linux, RADV, release build). **[S]** read in the source.
  **[I]** inferred.
- **Scope.** Everything the three uses need is either a work item here, with its interface, its rules
  and its proof, or is refused in section 7 with the reason. Nothing is left "for later". The names
  and the choices in section 6 are approved.

## 1. Answer

**`GpuView` has no model, and must not get one.** It is a door: a texture, a device, a rule for when to
draw. `teksilo-scene` is the opposite, a retained 2D document with items, selection, magnetism and a
journal. Both opinions agree with this, for the same reason: clips on tracks, walls on layers, nodes in
space and map tiles share almost nothing. A model inside `GpuView` would also have to draw, and
that is a 3D engine.

What the uses do share is around the picture, not in it:

| Shared need | Today | Item |
|---|---|---|
| Say to a screen reader what the picture holds, and travel in it with the keyboard | Possible through an undocumented route [M] | A5 |
| Text and icons *inside* the picture, hidden by what is in front | Only over the picture | B4 |
| Real widgets that come and go with the content | Possible with about 30 lines of the application's [M] | A4 |
| Read a result back from the GPU while the window rests | The answer never comes [M] | B2 |
| An image at any size, for printing | Nothing | B3 |
| GPU features beyond the floor | Impossible | B1 |
| Drag with the right button, and past the edge of the screen | The menu opens on the press; the pointer stops | A6, C1 |
| Know which tool to start from | The guide does not say | D4 |

The interface is not released yet. So the order is: first what would break applications later, and
accessibility (lot A), then the services (lot B), then input (lot C). Three real examples (lot D) judge
the result, and the first of them, the timeline, is written *before* the release.

## 2. Which tool for which use

This table goes into the guide. It is the answer to "I want to draw a timeline".

| Use | Document and handles | Heavy drawing | Real widgets |
|---|---|---|---|
| **Timeline** | The application's tracks and clips, in its own `TimelineView` widget | One `GpuView`: waveforms, clip bodies | Track headers beside it; `AnchorLayer` for the clip being renamed; the playhead is a sibling |
| **2D plan, up to a few thousand objects** | `teksilo-scene` alone | None | `SceneCard` |
| **2D plan, beyond** | `teksilo-scene` for what is selected or edited, and for every click | A `GpuView` *under* a transparent `SceneView` sharing its camera | `SceneCard`, `AnchorLayer` |
| **3D mind map** | The application's graph | One `GpuView` with depth; labels by B4 | `AnchorLayer` for the node being edited; a `TreeView` outline |
| **Node graph (2D)** | `teksilo-scene`, with magnetism | None | `SceneCard` |
| **Map** | Markers in `teksilo-scene` or `AnchorLayer` | `GpuView` for the tiles | |
| **Large plot, spectrogram** | The application's samples | `GpuView`; axes drawn by a sibling's `paint` | |
| **Medical volume, molecule** | The application's | `GpuView`, with B1 for the formats and buffers | |
| **Pixels made elsewhere** (video, VM) | | `LiveImage`, not `GpuView` | |

**Why a timeline is not a scene.** `SceneView` has one zoom for both axes, an `f32`
(`teksilo-scene/src/state.rs:51`) [S]. A timeline zooms time alone, over 1.7e8 samples for one hour at
48 kHz, ten times what an `f32` counts exactly. Grok would put the clips in a scene and only the
waveforms in `GpuView`; that means two cameras kept in step, one of which cannot express the zoom. I
follow Fable here: its own widget. A second zoom in `SceneView` is refused in section 7.

**Why the 2D plan is.** Run here [M]: a `GpuView` under a transparent `SceneView` sharing its pan and
zoom signals.

| Check | Result |
|---|---|
| The drawing is seen through an empty scene | 8 000 of 8 000 pixels |
| A scene item at the same place covers it, at zoom 1, 1.37, 0.61, 2.9 and after a pan | 0 pixel of the drawing left visible |
| Dragging empty space pans both | 1 render per step |
| 100 000 rectangles, one pan frame, pixels read back included | 0.75 ms median |
| A click on empty scene | Reaches the `SceneView`'s own `on_tap`, with its position |

**The scene takes the pointer, always.** It lies on top, so the `GpuView` under it hears nothing and has no
handler. Picking in the drawing is done from the scene's `on_tap`, through the shared camera.

## 3. Lot A: before the release

After the release, each of these would break applications or leave a silent picture.

### A1. `setup` can refuse

```rust
fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Self::Resources, Box<dyn std::error::Error>>;
```

- Today the only way to fail is to panic, and this workspace's release profile aborts on a panic. A
  renderer that needs a feature of B1 the GPU lacks has nothing to say.
- `Err(e)` gives `GpuStatus::Failed(e.to_string())`. It is not retried at each frame, only at the next
  redraw request, as a failure in `render` today. `render` is not called.
- `render` keeps returning `Next`. What fails there is a validation error, already contained, and a
  renderer that cannot draw one picture draws its own "nothing to show".
- In the first release a renderer can refuse on a limit, a format or its own data. Refusing for a missing
  feature becomes useful with B1, since no feature is asked for before it.
- **Proof:** a refused `setup` gives `Failed` with the error's own text; 20 frames drawn for a blinking
  sibling, without a request, attempt nothing; each request attempts once.

### A2. Open types

- `#[non_exhaustive]` on `GpuStatus`, `Next`, `GpuTarget`, `GpuSetup`, `Anchor` and `SyntheticKind`.
  `AnchorPlacement` and `AnchorOutside` already have it.
- Applications build `Anchor` and `Next` values, which the attribute allows, and receive the others.
  `SyntheticKind` alone is already released: the changelog lists it as a breaking change, and it touches only
  code that matches on it without a wildcard.
- No new variant is added now. `Unavailable` is not needed: with A1 a refusal is `Failed` with its
  reason, and a machine with no GPU at all opens no window to say it in.
- `cad-view` and the tests only compare or use `if let`, and are checked to compile as they are.
- **Proof:** three `compile_fail` doctests: an exhaustive `match` on `GpuStatus`, one on `Next`, and a
  `GpuTarget` built by hand.

### A3. A target one can really use

```rust
pub enum GpuDepth { Depth32Float, Depth24PlusStencil8 }   // #[non_exhaustive], wgpu's own names
GpuView::depth(self, depth: GpuDepth) -> Self             // was wgpu::TextureFormat

GpuFrame::color_view(&self) -> &wgpu::TextureView         // the picture, one sample
GpuFrame::viewport(&self) -> [f32; 4]                     // x, y, width, height for a pass of one's own
```

- `.depth(Rgba8Unorm)` compiles today, and a stencil format gives no stencil (`stencil_ops: None`) [S].
  The enum removes both. Every device has these two formats; `Depth32FloatStencil8` is optional in wgpu, so
  it is out. `GpuTarget::depth` keeps the wgpu format, which pipelines need.
- `begin` clears the stencil to 0 and discards it, as depth. **Both live only in that pass**, which comes
  once per picture: a mask is drawn and used in the same pass.
- `color_view` serves a renderer with passes of its own, after `begin` or instead of it: an outline over the
  finished picture, tone mapping from its own `Rgba16Float` texture, a blit of a picture made elsewhere.
  Without it such a renderer pays one more target and one more full-screen pass. `COPY_DST` is added to the
  texture's usages, so `copy_texture_to_texture` into `color_view().texture()` works too.
- The color format stays `Rgba8UnormSrgb`. The window is 8 bits, so another format would gain nothing
  that tone mapping in the renderer does not give.
- `viewport` is `[0, 0, w, h]` except in an export (B3). `begin` sets it itself.
- **Proof:** pixel tests with a stencil mask drawn and used in one pass, a second pass that loads the
  picture, and a copy into it. `cad-view` moves to `GpuDepth::Depth32Float` in the same commit.

### A4. `AnchorLayer` follows a changing set

```rust
AnchorItem::new(widget, |view: Size| Anchor::At(..)).placement(..).outside(..)

AnchorLayer::new()
    .track(&camera)
    .item(AnchorItem::new(legend, place_legend))
    .items(&shown, move |key| AnchorItem::new(label_for(key), place(key)))   // &Signal<Vec<K>>
```

- `placement` and `outside` move from "the item just added" to the item. They compile today with no item
  before them, and only a debug assertion says so. This is the breaking half.
- `items` takes the keys in a signal (`K: Clone + Eq + Hash`). A new key builds its widget once, a key
  that stays keeps it, a key that goes destroys it. The closure looks the content up by key.
- **The order of the keys is the stacking, reading and Tab order.** Bringing a node to the front is
  putting its key last. The widgets keep their state and the focus [M: 4 widgets built for 4 keys over
  additions, removals and a reorder, focus kept]. An application that wants the nearest on top sorts its
  keys when the camera settles, not at each step, or the Tab order would move under the user.
- Implementation: a rebuild bound to the keys, with the kept widgets handed back by id. The layer already
  preserves its children on a rebuild.
- **A key that stays is not built again.** What changes inside its widget goes through the signals the
  widget reads, as in any widget. For another widget altogether, the application changes the key, for
  example `(node, version)`. The placement closure, on the other hand, runs at each camera step.
- Two equal keys are a mistake: a debug assertion, and the first one wins in release.
- A held widget (focus, press, drag) whose key goes is destroyed like any removed widget, and the
  focus goes where the tree sends it. Leaving the key in is how an application keeps an edit alive.
- The bound of "a few hundred" stays: 200 items cost 1.4 ms per camera frame, 1000 cost 19 ms [M].
- **Proof:** add, remove, reorder with a caret in one item: same widget, same text, same focus; 50 key
  changes do not grow the arena.

### A5. Objects a screen reader can hear and reach

This is the largest item, and the one no other toolkit surveyed offers. It is for every widget
that paints a picture, so it goes into `teksilo-core`, without wgpu.

```rust
let objects = AccessObjects::new(move |view: Size| {
        clips.visible(view).map(|c|
            AccessObject::new(c.key, Role::ListItem, c.name)
                .bounds(c.rect).value(c.duration).selected(c.selected)
                .action(Action::Click)).collect()
    })
    .follow(&camera)                 // only moves them: published when it settles
    .update_on(&clips_version)       // changes them: published at the next frame
    .on_action(|key, action, ctx| ..);

GpuView::new(renderer).label(tr!(timeline())).access_objects(&objects)
```

- **It rests on a route that works today** [M]: nodes emitted from `access_customize`, present in the
  filtered tree, with exact absolute bounds, and `Action::Click` routed back with the node's id. So the
  work is an interface, a policy and a keyboard, not a new mechanism.
- `.access_objects(&objects)` is a `WidgetBuilder` method, beside the `access_*` family. It has its own
  slot and does not use `access_customize`, whose second call replaces the first. It adds
  `SyntheticKind::PictureObject`, whose `u64` key is the application's: the node id is then stable. The scene's
  `push_scene_child` accepts a closed list of kinds, so the builder gets a push of its own for this one.
- **The widget becomes focusable** when objects are attached, unless the application said `focusable(false)`,
  whatever the order of the calls: an active descendant is only announced on the focused node.
- The view's role becomes `Role::Group` when objects are attached. An image with children is a contradiction for
  readers, and `Pane` is `AXUnknown` on macOS [S]. Without objects it stays `Role::Image`.
- `AccessObject` has: key, role, name, value, description, bounds in the widget's space, selected,
  expanded, disabled, actions, and `within(key)` for a parent. Position and size of set come from the
  order among siblings, when they all have one role: a reader takes the size of a set from the
  container, so a mix gets neither (found while building it). Without bounds, the object is listed and reached by Home, End and the
  reader's own navigation, not by the arrows: that is an object out of the view.
- An object that is current and no longer returned stops being current. An application that wants the camera
  to follow the current object observes `current()`, pans, and keeps returning it meanwhile.
- **When it publishes.** The walk happens in a frame of the window, so each publication asks for one:
  a window frame, never a render of the `GpuView`. Each one walks the accessibility tree of the whole
  window: with a 300-row sidebar, 2.4 ms for 100 objects, 3.6 ms for 1000, 19 ms for 5000 [M]. So `follow` waits for
  150 ms without a change, by one timer, and `update_on` publishes at the next frame. It cannot be the
  ordinary `AccessibilityOnly` binding, which would walk at each step. An orbit costs no walk at all. A hidden
  widget arms no timer and publishes when shown. Reduced motion changes nothing here.
- **What to publish** is what is visible, at most about a thousand objects. Beyond, the application groups
  them ("Track 3, 140 clips") with `within`. The guide says so, and a debug build warns once past 2000.
- **Built otherwise than planned.** The arrows alone cannot reach every object: in random pictures, about 1 in
  300 has one that no arrow leads to, even with an object further aside than ahead taken when there is nothing
  better [M]. So Page Up and Page Down go through the list, which also reaches an object without bounds
  and one that holds others. A new size needs no wait: a widget that changes size already walks the tree.
  Orca showed two more things [M]. No reader there says the textual value of an object, so on Linux and macOS it goes
  in front of the description. And Orca speaks a selection only inside a list of choices, whose own focus it takes for focus on the
  chosen option: so selectable objects go `within` a `ListBox`, on which no key stops, and the view stays a group.
  VoiceOver goes into nothing without a size, so a list with no bounds gets those of its contents. Of an option, a
  list item and a tree item, the option is the only one whose value it says, as a hint [M]. It selects an option by
  moving to it, and says nothing of a selection by Space nor of the way back to the view.
- **Keyboard.** `objects.current()` is a `Signal<Option<u64>>`, exposed as the active descendant of the
  focused view: moving it is announced at once. `objects.handle_key(&event, ctx) -> bool` implements the
  travel (arrows to the nearest object in that direction by bounds, Home, End, Enter and Space as
  `Click`, the menu key as `ShowContextMenu` on the current object), and the application calls it when it wants.
  The arrows are directions on the screen, so a right-to-left interface does not reverse them. It is not
  installed by itself, because in a 3D view the arrows already turn the camera.
- Convention for the guide and the examples: where the content is a list or a plane, the arrows travel
  in it directly. Where they drive a camera, Enter goes into the content and Escape comes back,
  announced.
- The highlight of the current object is the renderer's: `redraw_on(&objects.current())`.
- `cad-view` moves to it: its four features become objects of the picture. Its radio group stays, being
  useful to everyone.
- Two gaps to close on the way: `on_access_action_request` is missing from the `WidgetBuilder` trait
  (it exists only once another method was called), and `GpuView::label` is never bound, so a label
  that changes is not heard. `LiveImage` binds its own; `GpuView` does the same and gains the same
  `a11y_hidden()` for a decorative view, which also silences the check for a missing label.
- A finger exploring with a reader finds objects by their bounds, exactly, as it finds any other node: the hit
  slop of touch does not reach them. An object too small to be found that way is reached by travel.
- **Proof:** `accessibility::audit` on the update; an object activated through `dispatch_access_action`;
  0 walks over a 100-step orbit, exactly 1 after it settles, with no other event to cause a frame;
  hidden, 0 timers. Then Orca through `tools/reader`, NVDA on the Windows VM and VoiceOver on the Mac: each reads name, value, position and
  selection, follows the arrows, and activates.

### A6. A menu and a drag on the same button

```rust
view.on_drag(orbit).context_menu(menu).context_menu_on_release()
```

- A secondary press opens the menu at once (`pointer_router.rs:1263`) [S]. The drag itself needs nothing:
  without a menu, `on_drag` already reports a secondary drag with its button [M].
- **Who decides.** A menu's factory may decline, and the walk goes on to the parent. Asking the factories at
  the press would run them for nothing, so the first node from the target up that has a menu, or a menu
  section, decides: with the flag, everything waits for the release; without it, the menu opens at the press
  as today.
- When it waits, the press goes its ordinary way. At the release the whole walk runs, from the node that was
  pressed, at the release point, if no gesture won the pointer in between. A drag past the slop, a
  cancelled pointer, or a tap handler that accepts the secondary button means no menu.
- The default does not change: other widgets, the keyboard's menu key and the long press of a finger
  behave as before.
- **Proof:** `tests/it/context_menu_on_release.rs`, beside `arbitration_matrix.rs`, whose rows only press the
  primary button: click gives a menu at the release point, a drag
  gives none and moves the camera, a cancel gives none, on mouse and pen; a flagged child in an unflagged
  parent, and the reverse; a finger's hold is unchanged. `cad-view`'s drag handler then pans with the right
  button as well as the middle one.

### A7. Errors that no view catches

- An error raised outside a view's scopes (a pipeline compiled on a thread, a buffer written after the
  render) reaches wgpu's default handler, which panics, that is, aborts a release build.
- `teksilo-render` installs a handler on each device before it first asks a `GpuView` for its picture, so also
  on the one opened after a loss. It is there and not in `teksilo-gpu` because the device's latch, which every
  window on the device shares, knows that it was done: a handler the application sets afterwards stays. It writes the error and goes on.
- **The price, accepted:** all windows share one device, so from then on an error of Teksilo's own renderer is
  written too, instead of ending the program. In a debug build the handler panics after writing, so that
  neither kind goes unnoticed while developing. An application with no `GpuView` keeps wgpu's behaviour.
- **Proof:** in a release test, an invalid pipeline made on a thread after a render: the message is written and
  the window draws its next frame; the same after a lost device. With the default handler the test aborts.

### A8. Memory at rest

- An idle 1920x1080 view with depth and 4 samples keeps **72.5 MiB**, and four of them 290 MiB [M]. Only
  7.9 MiB each is the picture. The rest is cleared at each picture and never read after it.
- **Two textures move to a pool**: the one with several samples, and the depth. The picture itself stays the
  view's own. The pool is per device, size, format and samples. Views of one size share one set, in one window or in
  several: they draw one after the other on the UI thread and in one queue, and each clears it first. They
  stay `TRANSIENT_ATTACHMENT`, which only asks for clear and discard; the views already draw into one set again and
  again today.
- A set unused for two seconds is dropped. Idle, a view costs its picture. Four equal views in
  motion cost 96 MiB instead of 290. A lost device empties the pool with everything else, before the next one opens.
- **The two seconds are not a window timer.** A window's deadline asks for a frame of that window
  (`window_manager.rs`, `request_redraw_due`) [S]. They are counted by the *GPU turn*: the event loop already
  polls the device while dropped textures wait (`gpu_reclaim`), without drawing. B2 and B3 use it too.
- **Rules of the GPU turn**, in `teksilo-render`, which holds the pool:
  1. It runs in `about_to_wait` after `process_pending` and before the turn's own sweep (`post_event`), not where
     the reclaim poll is today, at the very end: a signal written there would wait for the next event. A closure
     that ran counts as a handler, so the sweep follows. `update_control_flow` only reads the next moment
     the turn is needed, `None` at rest.
  2. It polls the devices, takes what is ready out of its lists, **lets go of its lock and of every borrow**, and only
     then drops textures or calls the application. Today's poll holds a mutex that `flag_device` takes too:
     a closure that drops a view would wait for itself for ever.
  3. So a closure may read back, export, or drop the view. What it adds is seen at the next turn.
  4. A pool that drops a set flags its device with the last submission that used it. Otherwise nothing polls,
     and the memory is not given back. The poll then goes on until the GPU is done with it, as for any texture.
- The price: a few turns of the event loop, once, and one allocation at the next render.
- **Proof:** the allocator's report: under 9 MiB per view after rest, one set for four equal views in
  motion, none after a lost device; in a real window, the turn after two seconds, the polls that free the textures, 0 frames, then no
  wake at all. A closure of B2 that drops its own view, and one that exports, both return.

## 4. Lot B: services

These add to the interface without breaking it. They still come before the examples of lot D that use them.

### B1. Asking for more of the GPU

```rust
TeksiloAppBuilder::new()
    .gpu_request(GpuRequest::new()
        .features(wgpu::Features::POLYGON_MODE_LINE)
        .limits(wgpu::Limits { max_storage_buffers_per_shader_stage: 8, ..wgpu::Limits::downlevel_defaults() }))
```

- **Everything asked is a wish.** The device is opened with what the adapter has of it; the window
  always opens. A renderer that cannot do without looks at `gpu.device.features()` in `setup` and refuses
  with its own words (A1). So there is no "required" kind, and nothing to report twice.
- Several requests add up: the union of the features, the better of each limit
  (`Limits::or_better_values_from`), then cut to the adapter's (`or_worse_values_from`). A library can add its own.
- Experimental features are removed: wgpu wants an unsafe promise for them.
- `open_device` tries the request, then today's floor, then the adapter's own limits. A device
  reopened after a loss goes through the same steps, and so does the offscreen device of the tests and the
  previewer. The request is therefore kept in `teksilo-render`, which they all use; the builder's method
  is an extension trait in the umbrella, like the toast's.
- A request made after the first device was opened is a programming error: a debug assertion, and a
  message in release.
- **Proof:** a wireframe pipeline on RADV and lavapipe; a feature the adapter lacks opens the window and
  gives `Failed` with the renderer's sentence; after `TEKSILO_LOSE_GPU`, the same features. Every
  `request_device` outside the tests of the loss itself goes through the one function: today the window's
  (`window.rs`) and the test device's (`test_support.rs`).
- **Done.** The proof is `teksilo-gpu/tests/request`, a binary of its own since the request is the process's, and
  one more claim of the event loop's test for the loss.

### B2. An answer from the GPU while the window rests

```rust
frame.read_back(&ids, 0..4, move |bytes| hovered.set(id_from(bytes)));   // &wgpu::Buffer, a byte range
```

- Measured in a real window with a 17 ms job [M]: a renderer that returns `Idle` has no answer after 5 s.
  One that keeps drawing has it in 17.9 ms, for 6 useless renders.
- `read_back` records, at that point of the encoder, a copy of the range into a buffer of its own. The
  closure runs on the UI thread, so it may write signals. It is given bytes and nothing else: what needs an
  `EventContext` follows from the signal it wrote.
- **It reads a buffer.** For a texel, the renderer first copies it into its buffer with
  `copy_texture_to_buffer`; one row needs no alignment. The buffer needs `COPY_SRC`, and the range wgpu's
  alignment of 4. A mistake is a failure of the view, as any other in `render`.
- Pending answers join the GPU turn of A8, every 8 ms, without drawing; the loop sleeps again when none is
  left. The sweep that follows asks a frame of the windows whose signals changed, and of no other. The view renders again only if one of them is in its `redraw_on`.
- If the device is lost first, or the view is dropped, the closure is dropped without running. The guide says
  that an answer may never come: nothing should wait for one.
- **Proof**, in the probe's window: an answer in less than 30 ms for a 17 ms job, where today there is none in
  5 s; the renderer ran once; one window frame after the answer, and the loop asleep (`TEKSILO_IDLE_TRACE`).
  A test picks an object by reading one texel of an id texture.
- **Done.** In a real window the answer came 6 to 14 ms after the picture was recorded, 24 to 41 ms for a heavier
  compute pass; the renderer ran once per question, the window drew two frames, the picture's and the answer's,
  then the loop slept. That second frame needed a change this plan had not seen: the loop looked for the windows whose
  signals changed only after an event, or when it owed something else. `gpu_turn` now says that it gave an
  answer, and the loop looks then too.

### B3. An image at any size

```rust
handle.export(GpuExport::new(7016, 9933).scale(4.0), |image: Result<GpuImage, String>| ..);
```

- The same renderer, resources and code as the screen, into another size: a print, a thumbnail, a copy to
  the clipboard. The size is in pixels. `scale` is what `frame.scale()` answers, for line widths and text.
  `GpuImage` is `width`, `height` and 8-bit sRGB RGBA, premultiplied if the view is transparent.
- **It draws in tiles, without the renderer knowing.** An A0 sheet at 300 dpi with depth and 4 samples would
  take 5 GB of GPU memory in one piece. `begin` moves the viewport by the tile's origin: wgpu allows a
  viewport larger than the target. The assembled tiles were **identical to the whole picture, 0 of 700 000
  pixels apart**, with depth and 4 samples [M].
- **All tiles are drawn in one turn of the event loop, and read back in the next ones.** Between two turns the
  user may turn the camera or edit the model, and the tiles would not be of one picture. Within one turn
  nothing can change. Measured with 100 000 triangles, depth and 4 samples [M]:

  | Sheet at 300 dpi | Tiles of 2048 | The turn that draws | GPU done | Image ready | Longest later turn |
  |---|---|---|---|---|---|
  | A3, 3508x4961 | 6 | 38 ms | 47 ms | 71 ms | 7 ms |
  | A1, 7016x9933 | 20 | 53 ms | 78 ms | 184 ms | 14 ms |
  | A0, 9933x14043 | 35 | 101 ms | 123 ms | 337 ms | 10 ms |

  So an export is one hitch of a few frames. A renderer whose picture takes 100 ms holds the interface for that
  time per tile, and the guide says so.
- One set of targets serves all tiles, each with its own submission. The copies wait in memory the size
  of the image (265 MiB for A1), and each is freed as soon as it is copied out, one per GPU turn (A8).
- **The image is the `GpuView`'s picture, and nothing that lies over it**: neither widgets nor scene items.
  What must be on the paper is drawn by the renderer, its text through B4.
- `frame.size()` is the whole image. `render` runs once per tile; its `Next` is ignored, and it
  does not count in `renders()`.
- What a renderer must know, in the guide: a pass of its own on `color_view` uses `frame.viewport()`,
  `@builtin(position)` counts from the tile's corner, and `render` must not advance an animation by
  counting its calls.
- `export` draws before it returns, so it cannot be called from inside `setup` or `render`: that is an `Err` too, not a
  panic on a borrow.
- Answered as an `Err`: a side beyond the device's largest texture (16 384 here), no picture drawn yet, not
  enough memory, a lost device, a renderer that fails. The view's own picture is untouched in each case.
- It does not go through the window's frame: the view keeps its device and queue, so a hidden view exports
  too. They are let go with the rest when the device is lost. A headless test exports as it renders today, on
  the test device.
- **Proof:** an export at the screen's size equals the screen; 5000x3000 in tiles equals the same in one
  piece; a camera signal written right after `export` returns changes nothing in the image; an export during an
  orbit does not change the orbit's pictures.
- **Done.** With 100 000 triangles, depth and 4 samples, in a real window, the three sheets asked for together: drawn in
  19, 29 and 50 ms (A3, A1, A0), ready after 0.18, 0.50 and 0.99 s. That is later than in the table: at most one
  tile is read back per turn, and a turn is 8 ms. It was kept, since a turn that copies one tile is
  never long. The pixels of an opaque view are given an alpha of 255, whatever the renderer wrote. `GpuImage` is
  `width`, `height` and `rgba`, and `#[non_exhaustive]`. One more thing for the guide: a scissor counts from
  the tile's corner, as `@builtin(position)` does.

### B4. Teksilo's text, icons and shapes inside the picture

```rust
let labels = GpuCanvas::new(2048.0, 1024.0, move |canvas, ctx| {
        for (i, node) in graph.nodes().enumerate() {
            canvas.draw_text(&node.name, cell(i), &ctx.theme.typography.body, ink);
        }
    })
    .redraw_on(&graph_version)
    .mipmaps(true);

GpuView::new(MindMap { labels: labels.clone(), .. }).canvas(&labels)
// in render: a texture to sample, premultiplied
let sheet = frame.canvas(&self.labels);
```

- **When it is needed.** Labels *over* the picture need no such thing: a sibling widget that calls
  `Canvas::draw_text` costs 0.32 ms per camera frame for 1000 labels, 3.2 ms for 5000 [M]. `GpuCanvas` is
  for text that something hides, that leans with a surface, or that shrinks with the distance.
- The application draws many labels on one sheet, and its shader takes one rectangle of it per node. The
  sheet is drawn again when its signals, the theme, the text size or the window's scale change, never
  when the camera moves.
- **How.** The closure runs in the view's `paint`, with the window's typesetter: the application's
  fonts, its text size, its shaping. It only records. The window's renderer then draws the sheet before it
  asks for the picture, and the view renders once more, since its labels changed. Checked by hand with the
  public functions [M]: 500 labels cost 3.7 to 4.7 ms to shape the first time and 0.4 ms to draw, all are there, and the window's own pixels do not change. A label sampled in a
  depth-tested pass is hidden by what stands before it.
- **When the closure runs.** Only while the sheet is stale: one of its signals, the theme, the text size, the
  language or the window's scale changed, or the device was lost. An ordinary repaint does not run it. It
  stays stale until the renderer has drawn it, for a reason: when the glyph atlas evicts glyphs, the window paints
  everything a second time before drawing (`app.rs`, `sync_glyph_atlas`) [S], and what the first pass
  recorded points at glyphs that are gone. Once drawn, the pixels are the sheet's own, and later evictions do
  not matter.
- The size is in logical points; the texture is that times the window's scale, up to the largest texture.
  A view takes several sheets, by several calls to `canvas`. A sheet belongs to one view: giving it to a
  second one is a debug assertion.
- In an export (B3) the sheets are used as they are, at the window's scale: recording them again would change the
  scale of the typesetter that every window shares. An application that prints gives its sheet larger text and
  larger cells, and `mipmaps` shrinks them on the screen.
- The sheet's texture is the view's, dropped with the rest when the device is lost.
- The renderer needs a mode for a nested frame, since an ordinary one frees the live pictures it does not
  show [S]. A sheet holds text, shapes, paths and images; a `LiveImage` or a `GpuView` in one is not drawn,
  and a debug build says so.
- **Not to be done by hand:** `Renderer::new` on the application's device replaces the callback that
  hears of a lost GPU [S], and recovery stops working. The function's documentation will say it.
- **Proof:** a sheet redrawn 0 times over 100 camera steps and 20 caret blinks, and once after a theme change;
  a forced eviction in the frame that records it, every label inked; a `LiveImage` in the same window uploads
  nothing more; pixels of a label hidden by a nearer object.
- **Done.** Three things were not foreseen. What a widget reads in its `PaintContext` changes without a
  signal (the window left, the size of text, the contrast), so a paint compares it and runs the closure again
  when it differs. The application's contrast and fit to the pixels change the glyphs but not the context: the window
  manager tells every view. And a sheet that is drawn again leaves a texture that only the next poll of the
  device frees, so the picture that follows asks for one.

## 5. Lots C and D: input, then the proof by use

### C1. A drag without end

```rust
view.on_drag(orbit).endless_drag()
```

- During a drag on this node, the pointer is hidden and held, and the drag goes on past the edge of the
  screen. At the end it reappears where it was pressed.
- `DragPhase` does not change. A held pointer does not move, so the event loop adds the raw movements to the point
  of the press, and dispatches the sum as an ordinary move. Positions go
  on beyond the window, and every handler that reads the movement works as it is. While held, nothing else is
  hovered or entered, and no other button is heard.
- By system: winit locks the pointer on Wayland, Windows and macOS, and gives its raw movement; it refuses
  on X11 [S], where Teksilo puts the pointer back to the middle and subtracts it. `WindowOps` gains
  `hold_pointer(bool) -> bool`, which answers `false` by default, so other implementations still compile. The
  event loop listens to raw device movement only while a pointer is held.
- Refused by the system: an ordinary drag, silently. Finger, pen and automation: always an ordinary drag.
- Released by everything that ends a drag: release, cancel, Escape, loss of the window's focus, the widget
  removed, a menu or a dialog opening.
- winit gives raw movement in *unspecified units*, and without the pointer's acceleration on Wayland and
  Windows. Each platform therefore has one factor in `teksilo-platform` that turns a unit into a logical point. It is
  set by moving the same mouse over the same distance, held and not held, at the system's default speed. An
  orbit may still differ a little from the visible pointer's on a machine with another setting.
- **Proof:** headless with a scripted `WindowOps`; then by hand on the four systems, in the private session
  for Wayland and X11, with the `mac` and `win` workers for the others: turn through three screen widths,
  release, the pointer is where it was; Alt+Tab in the middle gives it back.
- **Done.** Driven with a virtual mouse on Wayland, on X11 and on a Mac: 516 steps of 20 points travel exactly
  that far, and the pointer is back where it was pressed after a release, Escape, and the loss of the focus. The factor
  is 1 on each system, in the unit it counts in: a point, or a pixel on Windows and X11.
  - macOS counted the way back to the press point in the next movement, and went dead for a quarter of a second
    when the pointer was put back after the focus was lost. It is put back at the end, and not at all without
    the focus: a few points off there.
  - Windows gives positions, not movements, for a tablet or a virtual machine's mouse. They are told apart.
  - Escape cancels a drag on such a node, which the pointer hidden makes necessary.
  - On Windows the code is built, linted and its tests run there, but no hand has tried it yet; nor a real mouse
    or trackpad on the Mac. Both belong to the release gate.

### C2. Two faults of `SceneView` found by the probes

- `DragMode::ScrollHandDrag` pans nothing until a selection mode is set: the drag handler is only
  registered for selection or magnetism (`build_impl.rs:801`) [S]. The condition gains the hand mode. A
  plan needs this at its first line.
- `docs/teksilo-scene.md` gets a section on a drawing under a scene: the shared signals, and who takes the click.
- **Proof:** a test that pans with the hand and the default selection mode. The existing ones all set `Multi`,
  which is why nobody saw it.

### D1. `cargo run -p timeline`, before the release

Written after lot A, on purpose before the interface is frozen: it uses everything `cad-view` does not.

- 24 tracks, 2000 clips, one hour at 48 kHz. The sound is computed, so the repository gets no file.
- One `GpuView`: clip bodies and waveforms from peaks at several levels, one draw call each. Time and
  vertical scroll are two axes in `f64`; the shader receives positions relative to the visible start.
- The playhead and the ruler are siblings with their own `paint`: playing renders the `GpuView` 0 times,
  except when the view follows the playhead.
- Wheel, pinch, two-finger pan, scroll bars; move, trim and snap a clip; marquee; rename in place through
  `AnchorItem`; right-drag pan with a menu on release.
- Clips are `AccessObjects` within their tracks, and the arrows travel through them. `Click` selects,
  `ShowContextMenu` opens the clip's menu, which holds what the pointer does by dragging: rename, move and
  trim by one grid step, to another track. The same steps are on the keyboard with Alt and the arrows, and
  announced.
- A click finds its clip in the application's own model, not on the GPU: B2 is not needed here.
- Budgets, release build: 2 ms of UI thread per pan or zoom frame at the median with all clips visible,
  0 render at rest, 0 accessibility walk during a pan.
- If something here needs a change of an interface of lot A, the change is made there before the release.
- **Done.** Measured in a release build on a Radeon 890M, 2000 clips: 0.3 ms of UI thread per pan or zoom
  frame at the median, 0.5 ms at the 95th percentile; 0 render at rest and while playing; 0 accessibility walk
  during a pan. Two points differ from the above. Past 500 clips in view a reader is given the tracks, and
  Enter on one zooms to its clips: nobody listens to 800 objects. And `on_double_tap` beside `on_tap` takes
  the single click away, so the view reads `TapEvent::count` in one `on_tap`. No interface of lot A had to
  change.

### D2. `cargo run -p floor-plan`

- 100 000 walls and hatches in a `GpuView`, with the dimensions and room names (B4), so that they are printed too.
  Over it, a `SceneView` holds the selection, its handles, the notes and the object being edited. The `SceneView`'s `on_tap` receives the click; if no scene item is there, it asks an
  id texture through B2. The object picked becomes a scene item while it is edited, and goes back to the drawing
  after.
- The label sheet is drawn at four times the size it has on the screen at rest, with mipmaps, so that it stays sharp
  on the paper.
- Hatches with the stencil (A3), wireframe on request (B1), export of a sheet at 300 dpi (B3).
- Budgets: 2 ms per pan frame; an A1 sheet in less than half a second, with one hitch below 100 ms.
- **Done.** Measured in a release build on a Radeon 890M, 111 720 walls: 0.25 ms of UI thread per pan frame at
  the median, 0.31 ms at the 95th percentile; the A1 sheet after 159 to 165 ms, in one hitch of 89 to 97 ms over
  four runs, close to its limit. Three points differ from the above. The text of the sheet is at least three times
  its size on the screen, not four, which is its full size on the paper. A drag in hand mode pans even from an
  item, so the press itself chooses the mode: a picked wall moves by its body. And a reader is not given 100 000
  walls: it travels in the streets, Enter goes into one and then into a house, Escape comes back. Writing it
  found three bugs, corrected apart: the hand took the drag of a handle, the Alt and arrow step of a scene was not
  announced, and the up and down arrows of `AccessObjects` could go to and fro within a row.

### D3. `cargo run -p mind-map-3d`

- 1000 nodes and their links, with depth. Names in a `GpuCanvas` (B4), hidden by nearer nodes. The node being
  edited is a real field from `AnchorLayer::items`. Nodes added and removed while the camera moves.
- An outline in a `TreeView` beside it, and `AccessObjects` in the picture: Enter goes into the graph, the
  arrows go to the nearest node, Escape gives the camera back. The application holds that mode, and calls
  `handle_key` only in it.
- Orbit without end (C1). Lighter picture while moving, by the recipe of D4.
- The camera is `cad-view`'s own file, included by path. If it does not fit both, it is changed until it
  does: that is the test that it can be copied.
- **Done.** Measured in a release build on a Radeon 890M, 1000 nodes: 0.15 ms of UI thread per step of the camera, 2 ms
  for a node added. The camera fits both: it gained `points_per_unit`, which `pan` uses too, and nothing
  else. Going to a node looks for a side where nothing is before it; a test does it for all the
  thousand. Two things were learned:
  - 1000 names do not fit on a sheet of 256. The renderer asks for those in view, and a name gives its cell up only
    when another one needs it.
  - Orca takes the selection of any tree that draws its rows again for the place where the user is, so after a
    renaming it says "Outline tree" on top of the node. What is heard is right, and the next key comes back to the map.

### D4. The guide

`docs/gpu-view.md` gains, with each lot and not after:

- the table of section 2, first: a 2D document starts with `teksilo-scene`;
- **a picture made elsewhere**: a thread draws on a clone of the device, publishes its texture and calls
  `GpuRedraw::request`; the renderer blits the newest into `color_view`. Run here [M]: 158 pictures published by
  a thread, about 90 different ones shown in 100 frames, none torn. The thread must let go of its device
  when `Resources` is dropped, and the recipe shows how;
- **a mesh shared by several views**: an `Rc` in each view's `Resources`, found again through a `Weak`
  kept by the application for each device;
- **a lighter picture while moving**: `Next::At(now + 150 ms)` while the camera moves, then the full one;
- a signal forgotten in `redraw_on` leaves an old picture, without a message;
- indirect draws are not checked by wgpu here, and a bad one is undefined behaviour;
- `handle.size()` is zero before the first picture; the handle is the only door to a mounted view.

The program of each recipe is compiled by `teksilo-doc-guard` where it stands alone, and the thread and
the shared mesh are tests of `teksilo-gpu`, through a lost device too.

**Done** with step 4 for all of the above. The three recipes are files of `teksilo-gpu`'s tests
(`tests/it/recipes/`), and a test compares the guide with them word for word. `teksilo-doc-guard` has the
`gpu-view` feature for the quick start. A `GpuRedraw` exists only once the view does, so the thread recipe
passes it to the renderer afterwards, through a `OnceCell`.

## 6. Order, gates and decisions

| Step | Items | Why there |
|---|---|---|
| 1 | A1, A2, A3, A7 | Small, all in `teksilo-gpu`; one change of `cad-view` for the four |
| 2 | A4, A8 | Independent of the others |
| 3 | A5, A6 | In `teksilo-core`; A5 needs the three readers |
| 4 | D1 timeline, C2 | Judges steps 1 to 3 |
| **Release gate** | Every proof of lot A, C2 and D1, on Linux, macOS and Windows; a Windows PC with a real GPU | The interface freezes here |
| 5 | B2, then B3 | Both use the GPU turn A8 made; B3 reads its tiles as B2 does |
| 6 | B1, B4 | Independent |
| 7 | D2 floor plan | Uses A3, B1, B2, B3, B4 |
| 8 | C1, then D3 mind map | D3 uses A4, A5, B4, C1 |

Steps 5 to 8 do not wait for a request: they are the plan, in a second release. If they fit before
the first, better; none of them can break it.

**Tests that hold for every item.** The existing idle contract stays the first gate, and gains two cases
that were in doubt and pass today [M]: a view scrolled out of a `ScrollArea` and asked 60 times wakes its window
once and renders 0 times; a view hidden with a `Next::At` pending renders 0 times and does not ask again. GPU
tests run on lavapipe, WARP and Metal in the existing CI jobs. `cad-view`, `timeline`, `floor-plan` and
`mind-map-3d` have a probe in the private session.

**Decisions**, all approved by Cyril on 2026-12-31

1. **The names**: `AccessObjects`, `AccessObject`, `access_objects`, `context_menu_on_release`,
   `endless_drag`, `hold_pointer`, `AnchorItem`, `AnchorLayer::items`, `GpuDepth`, `color_view`, `viewport`,
   `GpuRequest`, `gpu_request`, `read_back`, `GpuExport`, `GpuImage`, `export`, `GpuCanvas`,
   `GpuView::canvas`, `GpuFrame::canvas`, `SyntheticKind::PictureObject`.
2. **Accessible objects (A5) are a condition of the release**, although they are its longest item.
3. **Two releases**, with the gate after step 4.
4. **An error outside every view ends a debug build and is only written in a release one (A7)**, for
   Teksilo's own renderer too in an application that has a `GpuView`.
5. **Three examples**: timeline, floor plan, 3D mind map. Each is the only proof of something.

## 7. Refused, with the reason

These are decisions, not postponements.

| What | Why |
|---|---|
| A model, a scene graph or an engine in `GpuView` | Section 1 |
| `GpuTextureSource`, step 4 of the design | A3 and `GpuRedraw` do it in about 20 lines, at the price of one blit [M, with `begin`]. An engine that moves to wgpu 31 uses the same recipe |
| A camera in Teksilo's interface, 2D or 3D | It would put a math library, `glam`, and its versions in the interface. `cad-view`'s camera is 175 lines, reaches applications through `cargo teksilo show`, and D3 proves that it can be copied |
| A second zoom in `SceneView` | Items, text, cards, minimap and accessibility all assume one scale. A time axis is a mapping of the application's, not a zoom of a plane |
| A ready-made timeline widget | Its value is its model of tracks and clips, which differs in each application. D1 is there to be copied |
| `frame.quality()`, `frame.reason()` | The application already knows whether its camera moves. A recipe of three lines replaces them |
| A drawing order apart from the children's order | Sorting the keys of A4 when the camera settles gives it, and keeps what is seen and what is read in one order |
| Following signals automatically | A hidden subscription is how a view starts to draw at every caret blink |
| A list of shared resources per device | About 20 lines of the application's, in the guide |
| Required GPU features | A1 and B1 say the same better: the renderer refuses, the window opens |
| An export spread over several turns | The camera could move between two tiles. One turn is short enough [M] |
| Checking indirect draws | Its activation kills the process on some old Vulkan drivers (`instance.rs`) |
| Widgets as children of `GpuView`, drawing in Teksilo's pass, a second device, a continuous mode | As in the design, sections 4.5 and 6 |
| `HDR` output, `Rgba16Float` target | The window is 8 bits; tone mapping is the renderer's |

## 8. Where the opinions, and I, were wrong

| Claim | Whose | Checked |
|---|---|---|
| Objects in the picture need a change of the core, an application cannot add any | The design (section 10), Grok, me | False [M]. Fable had read it right, without running it |
| Anchored widgets cannot be added or removed | Me, Grok | False [M]: about 30 lines, state and focus kept. Still worth offering |
| Text is missing | Me | Overstated [M]: only text hidden by, or leaning with, the picture |
| The plan under a scene is unproven | Fable, Grok | It was. It works [M] |
| Many clips belong in a scene | Grok | One `f32` zoom for both axes [S] |
| A hidden view with `Next::At` leaks wakes | Grok | One timer turn, no wake, no render [M]. Nothing to fix |
| A view scrolled away is woken by its thread for ever | Fable | One wake in 60 requests [M]. Nothing to fix |
| Idle views keep their work textures | Fable | True, and measured: 72.5 MiB at 1080p |
| Kinetic picking, readback, features, menu, refusal of `setup` | Both | True [S], [M] |

## 9. What the review of this plan changed

Grok read the plan against the source and gave 25 remarks. I checked each before applying it.

**Applied, because the plan was wrong or silent:**

- the camera could move between two tiles of an export. B3 now draws them in one turn, measured (R12);
- who takes the click when a scene covers the drawing (R15);
- objects need a frame to be heard, and a focusable view (R5, R6), and a push of their own (R4);
- the handler of A7 also covers Teksilo's own renderer. The first draft claimed the contrary (R8);
- which textures are shared, and what a lost device does to them (R9);
- `read_back` reads a buffer, not a texture, and what counts as "one render" (R10, R11);
- when a sheet is recorded again, its size, how many per view (R13);
- how a held pointer still gives positions (R14); a key that stays while its content changes (R17);
- the stencil lives in one pass only (R3), wgpu's format names (R2), C2 in the release gate (R16);
- the smaller points: R7, R18 to R24.

**Found by me while Grok was reading:** the two seconds of A8 would have redrawn the window, hence the GPU turn; a
glyph eviction between recording and drawing a sheet; which node decides that a menu waits; what an export
leaves out, and how fine its labels are.

**A second pass, on what had changed**, found six more, all right and all applied: the GPU turn would have waited for
its own lock (a blocker), run after the sweep, and never been called for the pool (A8, B2); its proof asked for
silence one turn too soon; raw movement has no unit (C1); the floor plan's labels would have been coarse on
paper (D2). It found A3, A5, A6, A7, C2, D1, the order and the gate sound, and agreed with the three refusals below.

**Not applied, because the source says otherwise:**

- *"A view cannot be copied to, so A3 is blocked"* (R1): `TextureView::texture()` gives the texture (wgpu 31,
  `api/texture_view.rs:30`). Only `COPY_DST` was missing, and the plan had it. R25's reserve falls with it;
- *"Pooled textures cannot stay transient"* (R9): the flag asks for a clear and a discard. Views already draw to
  the same ones again and again;
- *"A texture copy needs a row pitch of 256 bytes"* (R10): not for a single row.

## 10. What this changes in the design document

- Its status line said that nothing existed. Corrected.
- Section 6.3 said "this should work". It does; the measures are here.
- Section 10, point 3: no core change was *required*. A5 makes one for the interface, not for the
  possibility.
- Section 11: accessible objects come before the release, not at step 6. `GpuTextureSource` is replaced
  by a recipe.

## 11. Not known

- **A Windows PC with a hardware GPU**: everything seen on Windows was a software renderer. It is a line
  of the release gate.
- How NVDA and VoiceOver read a group with several hundred objects and an active descendant. A5's proof
  answers it; if one of them fails, the role and the grouping change, not the interface.
- Memory on a tiling GPU (Apple), where the work textures may cost nothing already. A8 is harmless there.
- The feel of raw movement at high pointer acceleration (C1), which only a hand can judge.
