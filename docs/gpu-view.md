<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# GpuView

`GpuView` is a widget your application draws with wgpu: a 3D model, a CAD part,
a point cloud, a map. It hands your renderer the window's own device and a
target of the widget's size, and draws the result in the window's pass, so
other widgets go over it, under it, and into the same clips, opacities and
transforms as over any widget.

It is in the `teksilo-gpu` crate, behind the umbrella's `gpu-view` feature,
which is off by default:

```toml
teksilo = { version = "*", features = ["gpu-view"] }
```

Use the wgpu that comes with it, `teksilo::gpu::wgpu`, and no other: the device
is Teksilo's, and its types belong to that version. A Teksilo release that moves
to a new wgpu moves your renderer with it.

To show pixels something else produces (a video, a VM screen), use
[`LiveImage`](live-image.md). To draw shapes and text, a widget's own `paint`
is enough.

## A renderer

```rust
use teksilo::gpu::{GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};

struct Part {
    camera: Signal<Camera>,
}

impl GpuRenderer for Part {
    // Everything made on the device goes here: pipelines, buffers, textures.
    type Resources = wgpu::RenderPipeline;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<wgpu::RenderPipeline, Box<dyn Error>> {
        // Build for gpu.target: its color and depth formats, its samples.
        Ok(build_pipeline(gpu.device, gpu.target))
    }

    fn render(&mut self, pipeline: &mut wgpu::RenderPipeline, frame: &mut GpuFrame<'_>) -> Next {
        // Read signals directly: this runs on the UI thread.
        let camera = self.camera.get();
        let mut pass = frame.begin(wgpu::Color::BLACK);
        // ... draw ...
        Next::Idle
    }
}

let view = GpuView::new(Part { camera: camera.clone() })
    .label(tr!(part_view()))
    .depth(GpuDepth::Depth32Float)
    .samples(4)
    .redraw_on(&camera);
```

- The color target is sRGB: a shader writes linear color.
- Depth is cleared to 0, for a reversed depth: compare with `Greater`, and use a
  projection that puts the near plane at 1. It keeps its precision at the
  distances a CAD view needs.
- `setup` runs before the first `render`, and again after the GPU was lost or
  the renderer failed. The view keeps the `Resources` it returns and drops them
  when they are of no more use.
- `GpuDepth::Depth24PlusStencil8` adds a stencil, cleared to 0, to mask one
  shape with another: a section's cap, an outline, a clip that is not a
  rectangle.
- `setup` can refuse, where the GPU lacks something the renderer needs: return an
  error, and the view fails with its message. It is asked again at the next
  request, or after a lost GPU, not at every frame nor at every size.
- `.transparent()` blends the picture over what is behind the view. The color
  must then be premultiplied by its alpha.

### Passes of its own

`frame.begin` opens the pass most renderers need, once per picture. For
anything else, `frame.encoder()` takes passes of the renderer's own, before or
after it:

- `frame.color_view()` is the picture itself, with one sample per pixel. Load it
  to draw over what `begin` drew, without depth: a grid, labels, a selection.
  Its `texture()` can be copied to and from.
- `frame.viewport()` is what to give `set_viewport` in such a pass. `begin` has
  already set it in its own.

## When it draws

A `GpuView` is idle until asked. The renderer runs when the picture is first
shown, when its size or scale changes, and when something asks:

| What asks | How |
| --- | --- |
| A signal it reads: a camera, a selection | `.redraw_on(&signal)`, once per signal |
| Another thread | keep `view.handle().redraw()`, which any thread may hold, and call `request()` on it |
| An animation of its own | return `Next::NextFrame` until it ends |
| A moment in the future | return `Next::At(instant)` |

Several requests before a frame are one render. The interface repainting around
the view (a caret, a hover) draws the picture it already has. A hidden view
neither renders nor wakes the window, and catches up when it is shown.

The renderer shares the UI thread and the window's one GPU queue. A render that
takes 40 ms on the CPU holds the interface for 40 ms, and one that takes 40 ms on
the GPU delays the window's frame by as much. Prepare meshes on another thread,
upload them in pieces, and draw a lighter picture while the camera moves.

## The memory it takes

A view keeps its picture on the GPU: 8 MiB at 1920x1080. The depth and the 4
samples take eight times that, and are needed only while a picture is drawn. So
the views of one size share them, in every window, and they are dropped two
seconds after the last picture. A view at rest costs its picture, and four of them that move together
have one depth between them. What the renderer makes in `setup` is its own.

## Widgets over the view

The widgets that belong to a view are its siblings in a `ZStack`, not its
children. Put the stack in an `Expand`, since a `ZStack` is as large as its
content:

```rust
Expand::new().child(
    ZStack::new()
        .child(view.on_drag(orbit).on_scroll(zoom).focusable(true))
        .child(
            AnchorLayer::new()
                .track(&camera)
                .item(AnchorItem::new(height_field, move |size| project(&camera_for_items, size))),
        )
        .child(floating_panel),
)
```

Each handler of the view receives positions in the view's own space, but two
things come another way: a mouse wheel says no position, so zoom at
`ctx.tree_pointer_position()` passed through `ctx.to_local`, and the pointer
leaving is `.on_hover(|over, ctx| ..)`, not an `on_pointer_event`. A sibling
that covers the view, even one that draws nothing there, takes its pointer:
hide it with `ctx.visible_when` when it has nothing to show.

An [`AnchorLayer`](layout-primitives.md) holds real widgets on points of the
model: they follow the camera and keep their focus and their text. Where the set
of points changes, `.items(&keys, ..)` keeps one widget per key. A context
menu, a tooltip or a popover works as on any widget. For picking, divide the
position a handler receives by `handle.size()` and cast a ray.

`on_drag` says which button started the drag. To drag with the right one and
have a context menu too, add `.context_menu_on_release()`: the menu then waits
for the button to come up without having moved.

## Accessibility

A view is one `Role::Image` node named by `.label(..)`. A decorative one calls
`.a11y_hidden()` instead. Make it focusable and give it keys to orbit and zoom,
since dragging is not available to everyone, and buttons for the views and
fields for the dimensions.

What is in the picture is unknown to a screen reader until you list it, with
[`access_objects`](accessibility-overrides.md#the-objects-of-a-picture-access_objects).
It is for any widget that paints a picture:

```rust
let objects = AccessObjects::new(move |view: Size| {
        let list = AccessObject::new(LIST, Role::ListBox, "Parts");
        std::iter::once(list).chain(parts.iter().map(|part| {
            let object = AccessObject::new(part.key, Role::ListBoxOption, part.name.as_str())
                .within(LIST)
                .value(part.size_in_words())
                .selected(part.key == selected.get())
                .action(Action::Click);
            match part.on_screen(&camera.get(), view) {
                Some(bounds) => object.bounds(bounds),
                None => object,
            }
        })).collect()
    })
    .follow(&camera_signal)
    .update_on(&selected_signal)
    .on_action(move |key, _action, _ctx| select(key));

let current = objects.current();
GpuView::new(PartRenderer::new(current.clone()))
    .label(tr!(part_view()))
    .redraw_on(&current)
    .access_objects(&objects)
```

`current()` is the object the keyboard is on, and nothing but your renderer can
show it: draw it in a way that does not rest on color alone. Where the content is
a plane, a timeline or a map, give the arrows to `objects.handle_key(..)`
directly. Where they turn a camera, let Enter go into the content and Escape come
back, as `cad-view` does, and say so in `.access_description(..)`.

## When something fails

`handle.status()` is a signal: `Preparing`, `Ready` or `Failed(reason)`. A
shader that does not compile, a wgpu validation error or a panic in the
renderer is a failure of the view alone. It keeps the last good picture, and
runs again at the next request, not at every frame.

## When the GPU is lost

A driver that is updated or reset, or a GPU that is unplugged, takes the device
and all that was made on it. Teksilo opens the GPU again, or another one, and
every window draws again. The view drops its `Resources`, its status goes back to `Preparing`,
then `setup` and `render` run on the new device.

- **Make everything again in `setup`.** Keep what it needs, such as the mesh, in
  the renderer itself, and results computed on the GPU that must survive on the
  CPU.
- **Keep no wgpu object outside `Resources`**, in any thread: not a buffer, not
  the device, not the queue. On Windows a single one left behind prevents the
  GPU from being opened again, and every window of the application stays still.
- A view whose GPU is lost twice within a minute fails and waits for a request:
  a shader that never ends would lose each new device too. The windows wait a
  little longer before each new attempt.
  `GpuViewHandle::status` gives the reason, and `cad-view` shows it in place of
  the part, with a button that requests a redraw.
- When no hardware GPU answers within eight seconds, the system's software one
  is taken, if there is one, until the application is started again.

To see your application recover, run a debug build with `TEKSILO_LOSE_GPU=10`:
the GPU is lost ten seconds after it was opened, and again ten seconds after
each recovery.

## Limits

- Except with Direct3D 12, what Windows draws with by default, an application
  that is drawing nothing learns that the GPU is gone at its next frame.
- The device has the features and limits Teksilo asks for. An application cannot
  ask for more.
- An error raised outside `setup` and `render`, such as a pipeline made on
  another thread or a buffer written from an event, is not the view's failure.
  A debug build panics with it; a release build writes it to the error output and
  goes on, where wgpu alone would end the program. This covers the whole device
  once a `GpuView` was drawn on it. To do something else, give the device your
  own handler from `setup`, with `on_uncaptured_error`.

## Example

`cargo run -p cad-view`: a part to orbit, pick and edit, with dimensions that
are real fields standing on the part and features a screen reader reads.
