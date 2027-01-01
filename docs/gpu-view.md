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

## Is it what you need?

`GpuView` has no model, no camera and no objects: it is a target and a moment to
draw. Cameras for 3D and 2D, lines, rectangles and lit meshes are in
[the kit](#the-kit), and your model stays yours with it. What the picture shows, where a click lands and what can be edited stay in
your application, or in another widget beside it or over it. A 2D document
starts with [`teksilo-scene`](teksilo-scene.md), not here.

| You are making | The document and its handles | The heavy drawing | The real widgets |
| --- | --- | --- | --- |
| A few shapes, an axis, a text | A widget of your own | Its `paint` | |
| A 2D plan, up to a few thousand objects | `teksilo-scene` alone | | `SceneCard` |
| A 2D plan, beyond | `teksilo-scene` for what is edited, and for every click | A `GpuView` [under a transparent scene](teksilo-scene.md#a-drawing-under-the-scene) | `SceneCard`, `AnchorLayer` |
| A node graph in 2D | `teksilo-scene` and its magnets | | `SceneCard` |
| A timeline, a Gantt chart | Your tracks and clips | One `GpuView`: the clips and their sound, on two `Axis` of [the kit](#in-two-dimensions) | The names of the tracks beside it, an `AnchorLayer` for the clip being renamed, the playhead and the ruler as siblings |
| A 3D model, a CAD part | Your model | One `GpuView` with depth | `AnchorLayer` for the dimensions |
| A scan, millions of points | Your points, in tiles | One `GpuView` with depth, a `Points` of [the kit](#the-kit) for each tile | A list of what is measured beside it |
| A graph or a mind map in 3D | Your graph | One `GpuView` with depth, the names as `Labels` of [the kit](#the-kit) | `AnchorLayer` for the node being renamed, a `TreeView` beside it as the outline |
| A map | Its markers, in `teksilo-scene` or an `AnchorLayer` | A `GpuView` for the tiles | |
| A large plot, a spectrogram | Your samples | A `GpuView`, its axes painted by a sibling | |
| A picture made elsewhere: a video, a VM | | [`LiveImage`](live-image.md), not `GpuView` | |

A timeline is not a scene because a scene has one zoom for both axes, in 32-bit
floats. A timeline zooms time alone, and an hour of sound has ten times more
samples than an `f32` can count. Keep such an axis in `f64`, or in integers, and give the
shader positions relative to what is in view: the kit's `Axis` and `Rects` do.

### By how much there is to draw

Start with the tool that gives the most and go down when a measure says so. A
scene gives each object its selection, its drag, its handles and its place in
front of a screen reader. Under it, you write those for your objects, and below
the kit, the shaders too.

| Tool | You write | What one picture takes, once the camera moves |
| --- | --- | --- |
| `teksilo-scene` | The items | 1 000 visible items: 0.5 ms. 10 000: 6 ms. 100 000: 50 ms, too many |
| The kit in a `GpuView` | What is listed, what a click does, what is read | 100 000 short lines: 3.5 ms. 1 000 000 lit triangles: 2.6 ms. 5 000 000 points of two pixels: 15 ms |
| Shaders of your own on the kit's `View` | The above, and WGSL | 100 000 walls with doors, windows, hatches and lengths: under 1 ms of the window's thread |
| `GpuView` alone | All of it | What your passes take |

These are for the integrated GPU of a laptop (Radeon 890M), in a release build,
with 4 samples. A picture at rest takes nothing with any of them. What they teach
holds elsewhere:

- **Lines cost by the pixels they cover.** 10 000 lines across the whole view take
  10 ms, as much as 400 000 short ones.
- **Points cost by their corners.** Up to three pixels wide they have four. A
  wide one, one with a ring and a ball have 32, and take about eight times more.
- **Giving the items to the GPU costs more than drawing them**: a million of
  them takes the thread of the window 40 to 90 ms. Above about 200 000, cut them
  in tiles and give one a picture, as `point-cloud` does, or fill the list on a
  thread: `LineList`, `MeshList` and `PointList` are plain data.

## A renderer

A whole program: a triangle that a drag or the arrow keys turn.

<!-- compile-check -->
```rust
use std::error::Error;

use teksilo::core::event::{EventResponse, WidgetEvent};
use teksilo::core::gesture::DragPhase;
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next, wgpu};
use teksilo::prelude::*;

const SHADER: &str = "
@group(0) @binding(0) var<uniform> turn: vec4f; // The angle and the aspect.
struct V { @builtin(position) at: vec4f, @location(0) color: vec3f }
@vertex fn vertex(@builtin(vertex_index) n: u32) -> V {
    let a = turn.x + f32(n) * 2.0944;
    let at = vec2f(sin(a) / turn.y, cos(a)) * 0.8;
    return V(vec4f(at, 0.0, 1.0), vec3f(f32(n == 0u), f32(n == 1u), f32(n == 2u)));
}
@fragment fn fragment(v: V) -> @location(0) vec4f { return vec4f(v.color, 1.0); }";

struct Triangle {
    angle: Signal<f32>,
}

/// Everything made on the device: pipelines, buffers, textures.
struct OnTheGpu {
    pipeline: wgpu::RenderPipeline,
    turn: wgpu::Buffer,
    bindings: wgpu::BindGroup,
}

impl GpuRenderer for Triangle {
    type Resources = OnTheGpu;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<OnTheGpu, Box<dyn Error>> {
        let module = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        // Build for gpu.target: its color and depth formats, its samples.
        let pipeline = gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("triangle"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(gpu.target.color.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: gpu.target.samples,
                ..Default::default()
            },
            multiview_mask: None,
            cache: None,
        });
        let turn = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("turn"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: turn.as_entire_binding(),
            }],
        });
        Ok(OnTheGpu { pipeline, turn, bindings })
    }

    fn render(&mut self, gpu: &mut OnTheGpu, frame: &mut GpuFrame<'_>) -> Next {
        // Read signals directly: this runs on the UI thread.
        let turn = [self.angle.get(), frame.aspect(), 0.0, 0.0];
        let turn: Vec<u8> = turn.iter().flat_map(|f| f.to_ne_bytes()).collect();
        frame.queue().write_buffer(&gpu.turn, 0, &turn);
        let mut pass = frame.begin(wgpu::Color::BLACK);
        pass.set_pipeline(&gpu.pipeline);
        pass.set_bind_group(0, &gpu.bindings, &[]);
        pass.draw(0..3, 0..1);
        Next::Idle
    }
}

fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::dark())
        .initial_window(WindowConfig::new().title("Triangle").size(600, 400).root(|tree, _| {
            let angle = Signal::new(0.0_f32);
            let (dragged, turned) = (angle.clone(), angle.clone());
            let view = GpuView::new(Triangle { angle: angle.clone() })
                .label(lit!("Triangle"))
                .samples(4)
                // Each signal the renderer reads.
                .redraw_on(&angle);
            tree.add(
                view.on_drag(move |phase, _| {
                    if let DragPhase::Moved { delta, .. } = phase {
                        dragged.set(dragged.get() + delta.x * 0.01);
                    }
                })
                .on_key(move |event, _| {
                    let by = match event {
                        WidgetEvent::KeyDown { key: Key::ArrowLeft, .. } => -0.1,
                        WidgetEvent::KeyDown { key: Key::ArrowRight, .. } => 0.1,
                        _ => return EventResponse::Ignored,
                    };
                    turned.set(turned.get() + by);
                    EventResponse::Handled
                })
                .focusable(true),
            )
        }))
        .run();
}
```

- Ask for a depth with `.depth(GpuDepth::Depth32Float)`, and give the same
  format to the pipelines: `gpu.target.depth`.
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
  request, or on the next GPU if this one [is lost](#when-the-gpu-is-lost), not at
  every frame, nor for another size or a sheet drawn again.
- `.transparent()` blends the picture over what is behind the view. The color
  must then be premultiplied by its alpha.

### Passes of its own

`frame.begin` opens the pass most renderers need, once per picture. For
anything else, `frame.encoder()` takes passes of the renderer's own. Before it,
they draw to textures of the renderer's, since `begin` clears the picture; after
it, or without it, to the picture too:

- `frame.color_view()` is the picture itself, with one sample per pixel. Load it
  to draw over what `begin` drew, without depth: a grid, labels, a selection.
  Its `texture()` can be copied to and from.
- `frame.viewport()` is what to give `set_viewport` in such a pass. `begin` has
  already set it in its own. On the screen a pass without it draws the same; in
  an [exported image](#an-image-of-the-picture) it does not.

### What the GPU can do

Teksilo opens the GPU with what it needs itself: no optional feature, and the
limits of a small GPU, except for the size of a texture, which is the largest
there is. Ask for more when you build the application:

```rust
use teksilo::gpu::{GpuRequest, wgpu};

TeksiloAppBuilder::new()
    .gpu_request(
        GpuRequest::new()
            .features(wgpu::Features::POLYGON_MODE_LINE)
            .limits(wgpu::Limits {
                max_storage_buffers_per_shader_stage: 8,
                ..wgpu::Limits::downlevel_defaults()
            }),
    )
```

Each of it is a wish. The window opens on any GPU, with what that GPU has of it,
and again after the GPU was lost. So look before you use it: a renderer that
can do without takes another way, and one that cannot refuses in `setup`. The
view then [fails](#when-something-fails) with your sentence.

```rust
fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Self::Resources, Box<dyn Error>> {
    if !gpu.device.features().contains(wgpu::Features::POLYGON_MODE_LINE) {
        return Err("This graphics card cannot draw wireframes.".into());
    }
    ..
}
```

Several requests add up, so a library can make its own. They have to come before the
first window: a later one is not heard, and a debug build panics. Experimental
features cannot be asked for.

### Text in the picture

Text that stays upright and in front of the picture is not the renderer's: paint it
in a widget over the view, or hold it with an `AnchorLayer`. A `GpuCanvas` is for
what the model hides, what leans with a surface and what shrinks with the
distance. It is a sheet that Teksilo's own `Canvas` draws on, with the
application's fonts, and that your shader samples:

```rust
let labels = GpuCanvas::new(1024.0, 2048.0, move |canvas, ctx| {
    for (i, name) in names.get().iter().enumerate() {
        canvas.draw_text(name, cell(i), &ctx.theme.typography.body, ink);
    }
})
.redraw_on(&names_for_the_sheet)
.mipmaps(true);

GpuView::new(MindMap { labels: labels.clone(), .. }).canvas(&labels)

// In `render`:
let sheet: wgpu::TextureView = frame.canvas(&self.labels);
```

- **Put many labels on one sheet**, each in a cell of its own, and give the shader the
  cell of each: divided by the size of the sheet, it is the texture coordinates. One
  sheet per label costs a texture and a bind group each.
- The size is in logical points. The texture is that times the window's scale, and
  smaller where the GPU has none that large. Text is sharp when a point of the
  sheet covers about a point of the screen; draw it larger for what comes closer.
- **The color is premultiplied**: in the pass of `begin`, blend with
  `wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING`, or discard what has little alpha and
  write depth.
- The closure runs when a signal given to `redraw_on` changes, and when the theme, the
  language, the size of text or the window's scale do, never because the camera
  moved. `frame.canvas` then returns another texture: keep in `Resources` the bind group
  with the view it was made for, and make it again when they differ.
- `mipmaps(true)` keeps small text smooth, with a sampler that has a `mipmap_filter`. Leave
  some room between two cells.
- A sheet shows text, icons, shapes and images. A `LiveImage`, a `GpuView` and a shader
  animation are left out of it.
- A sheet belongs to one view. [An export](#an-image-of-the-picture) samples it as it
  is on the screen: for paper, draw larger text on a larger sheet, and let `mipmaps`
  shrink it on the screen.
- A screen reader reads nothing of it: see [Accessibility](#accessibility).

## The kit

Most views need the same things: a camera that follows the pointer, the fingers
and the keys, edges wider than one pixel, lit faces, the theme's colors.
`teksilo::gpu::kit` has them, behind the feature `gpu-kit`:

```toml
teksilo = { version = "*", features = ["gpu-kit"] }
```

It is not an engine: there is no scene and no object to give it. Your renderer
keeps the units it uses in its `Resources` and draws them in its own pass.

<!-- compile-check -->
```rust
use std::error::Error;

use teksilo::gpu::kit::{
    Grid, LineList, Lines, Look, Mesh, MeshList, Orbit, OrbitInput, Palette, Style, View,
};
use teksilo::gpu::{GpuDepth, GpuFrame, GpuRenderer, GpuSetup, GpuView, Next};
use teksilo::prelude::*;

const FACE: Style = Style(0);
const EDGE: Style = Style(1);
const GROUND: Style = Style(2);

const CORNERS: [[f32; 3]; 4] = [
    [0.0, 0.0, 60.0],
    [-40.0, -40.0, 0.0],
    [40.0, -40.0, 0.0],
    [0.0, 40.0, 0.0],
];
/// Counterclockwise, seen from outside.
const FACES: [[usize; 3]; 4] = [[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]];

struct Pyramid {
    camera: Signal<Orbit>,
    palette: Signal<Palette>,
}

struct Resources {
    view: View,
    faces: Mesh,
    edges: Lines,
    grid: Grid,
}

impl GpuRenderer for Pyramid {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn Error>> {
        let view = View::new(gpu.device, gpu.target);
        Ok(Resources {
            faces: Mesh::new(&view),
            edges: Lines::new(&view),
            grid: Grid::new(&view),
            view,
        })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        // The first argument is the version of what is listed: the closure runs
        // again when it changes, and never here.
        resources.faces.sync((), |list: &mut MeshList| {
            for face in FACES {
                list.triangle(face.map(|corner| CORNERS[corner]), FACE);
            }
        });
        resources.edges.sync((), |list: &mut LineList| {
            for [a, b, c] in FACES {
                list.polyline([a, b, c, a].map(|corner| CORNERS[corner]), EDGE);
            }
        });
        let camera = self.camera.get();
        resources.grid.sync(&camera, GROUND);

        let mut pass = resources.view.begin(frame, &camera, &self.palette.get());
        resources.faces.draw(&mut pass);
        resources.grid.draw(&mut pass);
        resources.edges.draw(&mut pass);
        Next::Idle
    }
}

#[derive(Debug)]
struct Root;

impl Widget for Root {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let camera = ctx.signal(Orbit::new([0.0, 0.0, 20.0], 300.0));
        let palette = Palette::signal(ctx).map(|palette| {
            palette
                .clone()
                .style(FACE, Look::new(SurfaceRole::Accent))
                .style(EDGE, Look::new(TextRole::Primary).width(1.5).lifted())
                .style(GROUND, Look::new(BorderRole::Divider))
        });
        let view = GpuView::new(Pyramid {
            camera: camera.clone(),
            palette: palette.clone(),
        })
        .label(lit!("Pyramid"))
        .depth(GpuDepth::Depth32Float)
        .samples(4)
        .redraw_on(&camera)
        .redraw_on(&palette);
        let input = OrbitInput::new(&camera, &view.handle());
        vec![ctx.add(input.attach(view))]
    }

    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(600.0, 400.0).into()
    }
}

fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::dark())
        .initial_window(
            WindowConfig::new()
                .title("Pyramid")
                .size(600, 400)
                .root(|tree, _state| tree.add(Root)),
        )
        .run();
}
```

- **A style, not a color.** An item names one of 16 styles; the `Palette` says
  what each looks like. A change of theme, the system's high contrast and a
  window that loses the focus then change the picture and send no item again.
  `Style(0).color(color)` gives one item a color of its own, and
  `Style(0).key(7)` a key, which `mark` shows as selected, hovered or current.
- **The camera is a value in a signal.** Use the same one to draw, to pick
  (`Orbit::ray` and `kit::pick`), to place an `AnchorLayer` (`Orbit::project`)
  and to list what a screen reader reads (`Orbit::on_screen`). `Flight` moves it
  smoothly, or at once where the user asked for less motion.
- **The input is yours to change.** `OrbitInput::attach` sets the view's drag,
  wheel, pinch, key and focus handlers. `zoom_to` brings the eye to the face
  under the pointer and never through it, and `objects` lets the keyboard go
  from one `AccessObject` to the next.
- **Points and text.** `Points` are discs, or lit balls where their size is in
  the units of the model (`Look::in_model_units`). `Labels` are text that a
  nearer object hides, on a plate if you want one (`Look::on`), in a size that
  follows the user's text scale or the zoom. Their text is on a `LabelSheet`,
  whose canvas you give to the view; `LabelSheet::under` says where a label is,
  for the picking and the screen reader:

  ```rust,ignore
  let sheet = LabelSheet::new();
  // In `setup`. Nothing is drawn smaller than 8, nor grows past 13.
  let names = Labels::new(&view, &sheet).sizes(8.0..=13.0);
  // In `render`.
  names.sync(frame, version, |list| {
      for node in &nodes {
          list.under(node.at, node.radius, &node.name, NAME);
      }
  });
  // In `build`.
  GpuView::new(renderer).canvas(sheet.canvas())
  ```
- **In front of the rest.** `Look::in_front` shows an item through what hides it,
  such as a measure through a wall; `Look::lifted` only puts an edge before the
  face it is on.
- **Picking.** `pick::nearest_triangle` takes a list of faces, and
  `Orbit::ray` is the ray for anything else. Keep your points in tiles with a
  box each: the nearest of five millions is then found in a millisecond.
- **A lighter picture while the camera moves.** `Motion::moving(camera)` says
  whether it does, and gives the `Next` that brings the full picture 150 ms
  after; `Labels::lighter` then leaves the smallest texts out. Do it only where
  the items are close to one another on the screen: where they are apart, those
  left out are seen to go and come back at each step. What saves time there is
  not to draw the units that are out of the view.
- **Large coordinates.** The world and the camera are in `f64`, and what the GPU
  gets is an `f32` from the origin of its list. Give a list an origin near what
  it holds, and a survey in meters from the equator does not tremble.
- **A shader of your own** goes between two units: `View::pipeline` makes it
  with the view's target, and `View::WGSL` gives it the camera and the light.
- **The same items in two views** are sent once, with a `LineBuffer`, a
  `MeshBuffer` or a `PointBuffer`.
- **In your tests**, the feature `testing` of the crate `teksilo-gpu-kit` opens a
  window without a screen, reads its pixels and times its frames.

### In two dimensions

`View::flat` draws without depth: what comes later covers what came before. Two
cameras look straight at a plane, `x` to the right and `y` down:

- `PanZoom` has one zoom for both directions, and can turn: a plan, a map, a
  drawing. Over a [`SceneView`](teksilo-scene.md#a-drawing-under-the-scene), make
  one from the scene's four signals at each picture, and `PanZoom::framed` shows
  the same on a sheet of paper.
- `[Axis; 2]` has a unit for each direction: time and tracks, dates and rows. An
  `Axis` has limits, and zooms only if you say how near with `closest`.

`PanZoomInput` moves either of them, or a camera of your own that is a `Plane`.
This one is a Gantt chart of 2000 tasks:

<!-- compile-check -->
```rust
use std::error::Error;

use teksilo::gpu::kit::{
    Axis, Look, Palette, PanZoomInput, RectList, Rects, Style, View,
};
use teksilo::gpu::{GpuFrame, GpuRenderer, GpuSetup, GpuView, Next};
use teksilo::prelude::*;

const TASK: Style = Style(0);
/// In days and in rows.
const DAYS: f64 = 3650.0;
const ROWS: u32 = 2000;

struct Gantt {
    camera: Signal<[Axis; 2]>,
    palette: Signal<Palette>,
}

struct Resources {
    view: View,
    tasks: Rects,
}

impl GpuRenderer for Gantt {
    type Resources = Resources;

    fn setup(&mut self, gpu: &GpuSetup<'_>) -> Result<Resources, Box<dyn Error>> {
        let view = View::flat(gpu.device, gpu.target);
        let tasks = Rects::new(&view);
        Ok(Resources { view, tasks })
    }

    fn render(&mut self, resources: &mut Resources, frame: &mut GpuFrame<'_>) -> Next {
        let Resources { view, tasks } = resources;
        tasks.sync((), |list: &mut RectList| {
            for row in 0..ROWS {
                let (start, top) = ((row * 7 % 3600) as f32, row as f32);
                list.rect([start, top + 0.1], [start + 40.0, top + 0.9], TASK);
            }
        });
        let mut pass = view.begin(frame, &self.camera.get(), &self.palette.get());
        tasks.draw(&mut pass);
        Next::Idle
    }
}

#[derive(Debug)]
struct Root;

impl Widget for Root {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        // Half a day in a logical point, down to a hundredth; rows of 24 points.
        let days = Axis::new(0.0..=DAYS, 0.5).closest(0.01);
        let rows = Axis::new(0.0..=f64::from(ROWS), 1.0 / 24.0);
        let camera = ctx.signal([days, rows]);
        let palette = Palette::signal(ctx).map(|palette| {
            let task = Look::new(SurfaceRole::Accent).rounded(4.0);
            palette.clone().style(TASK, task)
        });
        let view = GpuView::new(Gantt {
            camera: camera.clone(),
            palette: palette.clone(),
        })
        .label(lit!("Tasks"))
        .redraw_on(&camera)
        .redraw_on(&palette);
        let input = PanZoomInput::new(&camera, &view.handle());
        vec![ctx.add(input.attach(view))]
    }

    fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        proposal.resolve(600.0, 400.0).into()
    }
}

fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::light())
        .initial_window(
            WindowConfig::new()
                .title("Tasks")
                .size(600, 400)
                .root(|tree, _state| tree.add(Root)),
        )
        .run();
}
```

- **`Rects`** have round corners, get lighter where they are thinner than a
  pixel, and show what is selected and what the keyboard is on with a frame.
  `Rects::write` lists them again at each picture, for a list that depends on
  the camera; `sync` is for the others.
- **`IdPick`** asks the GPU what is under the pointer, for shapes that only your
  shader knows. That shader gives the number of each object in the place of its
  color, and the answer comes some frames later.
- **A hatch, or any shape with holes**: `Shader::stencil` and `Shader::writes`
  give a pipeline of your own what it needs, in a view whose depth has a stencil.
  `floor-plan` fills its rooms so.

## When it draws

A `GpuView` is idle until asked. The renderer runs when the picture is first
shown, when its size or scale changes, and when something asks. After `setup`
refused, or the GPU was lost twice within a minute, only a request runs it:

| What asks | How |
| --- | --- |
| A signal it reads: a camera, a selection | `.redraw_on(&signal)`, once per signal |
| Another thread | keep `view.handle().redraw()`, which any thread may hold, and call `request()` on it |
| An animation of its own | return `Next::NextFrame` until it ends |
| A moment in the future | return `Next::At(instant)` |

**A signal you forget in `redraw_on` leaves an old picture**, and nothing says so:
the view cannot know what `render` reads. When a picture comes late, look there
first.

Several requests before a frame are one render. The interface repainting around
the view (a caret, a hover) draws the picture it already has. A hidden view
neither renders nor wakes the window, and catches up when it is shown.

The renderer shares the UI thread and the window's one GPU queue. A render that
takes 40 ms on the CPU holds the interface for 40 ms, and one that takes 40 ms on
the GPU delays the window's frame by as much. Prepare meshes on another thread,
upload them in pieces, and see the [recipes](#recipes).

## An answer from the GPU

A compute pass counts, a texture of ids knows which object is under the pointer,
and the processor needs the result. wgpu tells when a buffer can be read only
while something looks at its device, which a window at rest does not do.
`frame.read_back` takes care of it: the event loop looks, without drawing, and
the answer comes a few milliseconds after the GPU has done its work.

<!-- compile-check -->
```rust
use teksilo::core::Signal;
use teksilo::gpu::{GpuFrame, wgpu};

/// Ask which object is at `at`, in pixels of the picture. `ids` is a texture of
/// `R32Uint` the renderer has just drawn, 0 where there is nothing, with the
/// `COPY_SRC` usage. `texel` is a buffer of 4 bytes, `COPY_DST | COPY_SRC`.
fn pick(
    frame: &mut GpuFrame<'_>,
    ids: &wgpu::Texture,
    texel: &wgpu::Buffer,
    at: (u32, u32),
    picked: &Signal<Option<u32>>,
) {
    frame.encoder().copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            origin: wgpu::Origin3d { x: at.0, y: at.1, z: 0 },
            ..ids.as_image_copy()
        },
        wgpu::TexelCopyBufferInfo {
            buffer: texel,
            layout: Default::default(),
        },
        wgpu::Extent3d::default(),
    );
    let picked = picked.clone();
    frame.read_back(texel, 0..4, move |bytes| {
        let id = u32::from_ne_bytes(bytes.try_into().expect("four bytes"));
        picked.set((id != 0).then_some(id));
    });
}
```

- The answer runs on the UI thread and is given the bytes, nothing else. Write a
  signal: every widget that shows it is drawn again. The view itself is too, if
  the signal is in its `redraw_on`.
- The bytes are those of the moment `read_back` is called, in the order of the
  encoder. Each call has a copy of its own, so the next picture may write the
  same buffer. Answers come in the order they were asked for.
- **An answer may never come**: the view went away, the GPU was lost, the picture
  failed. Do not make anything wait for one.
- A pick is a picture: put the position in a signal the view has in `redraw_on`,
  ask from `render`, and draw the ids only then. Where the application can find the
  object in its own model, as `cad-view` and `timeline` do, that is simpler and
  the answer is there at once. `floor-plan` asks the GPU, with `IdPick` of
  [the kit](#in-two-dimensions).

## An image of the picture

`handle.export` draws the picture at another size, for a printer, a thumbnail or
the clipboard:

```rust
// A sheet of A3 at 300 dots per inch.
handle.export(GpuExport::new(3508, 4961).scale(3.125), |image| match image {
    Ok(image) => save(image.width, image.height, image.rgba),
    Err(reason) => say(reason),
});
```

The renderer is the one of the screen, with the same resources. The size is in
pixels; `scale` is what `frame.scale()` answers, for the width of lines, and 3.125
makes a point 1/96 inch at 300 dpi. The bytes are sRGB, red first, premultiplied by
alpha when the view is transparent.

- **It is the view's picture and nothing that lies over it**: no sibling, no
  widget of an `AnchorLayer`, no scene. What has to be on the paper is drawn by the
  renderer.
- **It is the picture of the moment.** All of it is drawn before `export`
  returns, and the image is given later, so what the user does next is not in it.
  To leave something out, such as the selection, set a flag the renderer reads
  before the call and take it back after.
- **It takes one hitch.** An A0 sheet with depth, 4 samples and 100 000
  triangles held the interface for 50 ms on an integrated GPU, and was ready after
  one second. A renderer whose picture takes 100 ms holds it for that time for
  each tile of 2048 by 2048 pixels.
- It fails, with the reason, for a side larger than a texture of the GPU (16 384
  pixels on most), where memory is short, before the first picture, and when the
  renderer does. The view keeps its picture.

**A large image is drawn in tiles**, and `render` runs once for each. A renderer that
only uses `frame.begin` and `frame.size()` has nothing to do. For the others:

- A pass of its own sets `frame.viewport()`, which is then larger than
  `color_view` and begins before it.
- In a shader `@builtin(position)` counts from the corner of the tile, as do
  `set_scissor_rect` and a copy to or from `color_view().texture()`. The tile's
  corner in the picture is `(-viewport[0], -viewport[1])`.
- An intermediate texture of the size of the picture, for a glow or a shadow on the
  screen, is as large as the image. A filter that reads beyond its pixel
  has no neighbor past the edge of a tile.
- `render` must not move an animation by counting its calls: read the time.
- `read_back` asks nothing in an export.
- A renderer that only copies what a thread has drawn
  ([below](#a-picture-made-on-a-thread)) copies the same picture into every tile.
  Draw it at the size of the sheet in the thread, and read it back there.

## The memory it takes

A view keeps its picture on the GPU: 8 MiB at 1920x1080. The depth and the 4
samples take eight times that, and are needed only while a picture is drawn. So
the views of one size share them, in every window, and they are dropped two
seconds after the last picture. A view at rest costs its picture and its `GpuCanvas`
sheets, and four of them that move together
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
position a handler receives by `handle.size()` and cast a ray. That size is zero
until the first picture. Keep the handle, `view.handle()`, when you build the
view: once the view is in the tree, it is the only way to its size, its status
and its redraws.

`on_drag` says which button started the drag. To drag with the right one and
have a context menu too, add `.context_menu_on_release()`: the menu then waits
for the button to come up without having moved.

`.endless_drag()` lets a drag that orbits or pans go on past the edge of the screen:
the pointer is hidden and held, and comes back where it was pressed
([how it works](events-and-gestures.md#endless_drag-a-drag-past-the-edge-of-the-screen)).
The positions of such a drag go out of the view: do not pick with them.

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
back, as `cad-view` and `mind-map-3d` do, and say so in `.access_description(..)`.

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

## Recipes

### A picture made on a thread

A picture that takes 200 ms would hold the interface for 200 ms. Let a thread
draw it into a texture of its own, and the view only copies the newest one. The
camera never waits: it moves the last picture until the next one is there.

```rust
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
```

Once the view is made, give the renderer the means to ask for a picture:
`redraw.set(view.handle().redraw())`. The texture needs the usages
`RENDER_ATTACHMENT` and `TEXTURE_BINDING`.

The thread and the window share one queue: a picture that takes the GPU 200 ms
holds the window's next frame too. Cut it into several submissions.

### One mesh for several views

A mesh made in `setup` is made once for each view. Four views of one part, in
one window or several, can have it together:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

use teksilo::gpu::GpuSetup;
use teksilo::gpu::wgpu::{self, util::DeviceExt};

/// A mesh on the GPU, with the device it is on.
pub struct Mesh {
    pub vertices: wgpu::Buffer,
    device: wgpu::Device,
}

/// Where the views of one document find its mesh. It holds nothing on the GPU
/// itself: the mesh goes with the last view that has it. `Clone` shares it.
#[derive(Clone, Default)]
pub struct Meshes(Rc<RefCell<Vec<Weak<Mesh>>>>);

impl Meshes {
    /// Call it in `setup`, and keep what it returns in the `Resources`.
    pub fn get(&self, gpu: &GpuSetup<'_>, vertices: impl FnOnce() -> Vec<u8>) -> Rc<Mesh> {
        let mut known = self.0.borrow_mut();
        known.retain(|mesh| mesh.strong_count() > 0);
        let mut there = known.iter().filter_map(Weak::upgrade);
        if let Some(mesh) = there.find(|mesh| mesh.device == *gpu.device) {
            return mesh;
        }
        drop(there);
        let vertices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("mesh"),
                contents: &vertices(),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let mesh = Rc::new(Mesh {
            vertices,
            device: gpu.device.clone(),
        });
        known.push(Rc::downgrade(&mesh));
        mesh
    }
}
```

Keep the `Meshes` in your document, and the `Rc<Mesh>` in each view's
`Resources`. After a GPU loss every view drops its own, so the mesh goes with
them, and the first `setup` on the next GPU makes it again. A plain `Rc<Mesh>`
in the document would keep the lost GPU, and on Windows no other could be
opened.

### A lighter picture while the camera moves

Draw fewer details while the camera moves, and all of them 150 ms after it
stops. The view wakes once for that and is idle again. Leave out only what
nobody sees go: the smallest texts, or a part of points that cover one another.

```rust
use std::time::{Duration, Instant};

use teksilo::gpu::Next;

/// How long the camera has to be still before the full picture.
const STILL: Duration = Duration::from_millis(150);

/// Kept by the renderer, which asks it at each picture.
#[derive(Default)]
pub struct Motion {
    camera: Option<f32>,
    moved: Option<Instant>,
}

impl Motion {
    /// Whether to draw a lighter picture of `camera`, and what `render` returns
    /// then.
    pub fn of(&mut self, camera: f32) -> (bool, Next) {
        if self
            .camera
            .replace(camera)
            .is_some_and(|last| last != camera)
        {
            self.moved = Some(Instant::now());
        }
        match self.moved {
            Some(at) if at.elapsed() < STILL => (true, Next::At(at + STILL)),
            _ => (false, Next::Idle),
        }
    }
}
```

In `render`: `let (lighter, next) = self.motion.of(self.camera.get());`, and
return `next`.

## Limits

- Do not build a `teksilo_render::Renderer` on the view's device: it takes the place of
  the window's when the GPU is lost, and the application no longer recovers. For
  Teksilo's text, use a [`GpuCanvas`](#text-in-the-picture).
- Indirect draws (`draw_indirect` and the like) are not checked: Teksilo opens
  the GPU without that check, which makes some drivers fail. Arguments out of
  bounds are undefined behavior, not an error.

- Except with Direct3D 12, what Windows draws with by default, an application
  that is drawing nothing learns that the GPU is gone at its next frame.
- An error raised outside `setup` and `render`, such as a pipeline made on
  another thread or a buffer written from an event, is not the view's failure.
  A debug build panics with it; a release build writes it to the error output and
  goes on, where wgpu alone would end the program. This covers the whole device
  once a `GpuView` was drawn on it, in place of a handler it had before. To do
  something else, give the device your own from `setup`, with
  `on_uncaptured_error`.

## Examples

- `cargo run -p cad-view`: a part to orbit, pick and edit, with dimensions that
  are real fields standing on the part and features a screen reader reads. Drawn
  with [the kit](#the-kit).
- `cargo run -p timeline`: an hour of sound on 24 tracks. Time and tracks are
  two `Axis` of the kit, and the waveforms a shader of its own; the clips are dragged, trimmed, renamed
  and read one by one; the playhead moves without drawing the picture
  again, until the view has to follow it.
- `cargo run -p floor-plan`: over 100 000 walls with their hatches, names and
  lengths, under a scene. A wall that is clicked leaves the drawing for the
  scene, where it is moved and resized, and goes back after; notes are real
  editors; the plan is exported in A1 at 300 dots per inch. Its own shaders, on
  the kit's view.
- `cargo run -p mind-map-3d`: a thousand nodes in depth, beside their outline.
  The names are in the picture, where a nearer node hides them. A node is
  renamed in a real field that follows it, nodes come and go while the camera
  moves, and a screen reader goes from one to the next. Drawn with the kit.
- `cargo run -p point-cloud --release`: a scan of five million points that comes
  in tiles from a thread, in the meters of a national grid. Distances are
  measured between its points with the pointer or the keyboard, and listed beside
  it. Drawn with the kit alone.
