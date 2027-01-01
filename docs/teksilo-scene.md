<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Scene viewport

Use `teksilo-scene` for content positioned in scene coordinates: diagrams,
corkboards, maps, and node editors. A `SceneView` adds pan and zoom to a `Scene`.
Add `teksilo-scene` alongside `teksilo` at the same framework version.

## Minimal example

```rust
use teksilo::prelude::*;
use teksilo::widgets::TextWidget;
use teksilo_scene::{Scene, SceneView};

fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::light())
        .initial_window(
            WindowConfig::new()
                .title("Scene")
                .size(800, 600)
                .root(|tree, _| {
                    let mut scene = Scene::new();
                    scene.add_widget(
                        TextWidget::new(lit!("Hello scene")),
                        Rect::new(40.0, 40.0, 200.0, 80.0),
                    );
                    tree.add(SceneView::new(scene))
                }),
        )
        .run();
}
```

## Common operations

| Task | API |
| --- | --- |
| Add an interactive widget | `Scene::add_widget(widget, rect)` |
| Add lightweight geometry | `Scene::add_item(item, position)` |
| Set the scene extent | `Scene::set_scene_rect(Some(rect))` |
| Configure selection | `SceneView::selection_mode` and `SceneSelection` |
| Build movable cards with embedded controls | `SceneCard` |
| Share content between views | `SceneModel` and per-view delegates |
| Keep the camera in application state | `SceneViewState` |
| Follow a data collection | `SceneListAdapter` |
| Add an overview | `SceneMinimap` |

Use widgets for controls that need layout, focus, and keyboard input. Use
`SceneItem` implementations such as `RectItem`, `PathItem`, or `TextItem` for
lightweight content. Give meaningful items accessible names and roles.

## Coordinates and interaction

Item geometry uses scene or parent coordinates. Pointer samples from
`EventContext` use window coordinates. Convert explicitly before applying a
pointer position to scene geometry.

Pan and zoom change the view transform. They do not change the model's item
positions. Each view of a shared model can have its own camera and selection.
For selection, item flags, drag modes, and magnet connections, use the
[scene API reference](scene/index.md).

## A drawing under the scene

A plan may have a hundred thousand walls to show and twenty objects to edit. Put
the objects in the scene, and the walls in a [`GpuView`](gpu-view.md) under it,
with the same camera:

```rust
// Animated, because the scene glides to what it brings into view.
let (pan_x, pan_y) = (ctx.animated_signal(0.0), ctx.animated_signal(0.0));
let (zoom, rotation) = (ctx.animated_signal(1.0), ctx.animated_signal(0.0));

let walls = GpuView::new(Walls {
    pan: (pan_x.clone(), pan_y.clone()),
    zoom: zoom.clone(),
    rotation: rotation.clone(),
})
.label(tr!(walls()))
.redraw_on(&pan_x)
.redraw_on(&pan_y)
.redraw_on(&zoom)
.redraw_on(&rotation);
let scene = SceneView::with_model(objects)
    .view_state(pan_x, pan_y, zoom, rotation)
    .drag_mode(DragMode::ScrollHandDrag)
    .on_tap(move |tap, _ctx| pick_wall(tap.position));

Expand::new().child(ZStack::new().child(walls).child(scene))
```

- A point of the scene is in the view, from its top left corner, at the point
  times `zoom`, turned by `rotation` (radians, clockwise), plus `pan`: the
  drawing applies the same to its own points. Two fingers turn a scene, so leave
  none of the three out.
- **The scene takes the pointer, always.** It lies on top, even where it shows
  nothing, so the view under it hears nothing and needs no handler. Pick in the
  drawing from the scene's `on_tap`, through the same camera.
- A scene without a background lets the drawing show through.
- In `DragMode::ScrollHandDrag` a drag pans even when it starts on an item. To
  move the item instead, give `drag_mode` a signal and set it when the button
  goes down, from what is under the pointer.

`cargo run -p floor-plan` is the whole of it: 100 000 walls in the drawing, and
in the scene the few that are being changed.

## Editing after mount

For a shared `SceneModel`, keep a cloned model handle in application state and
mutate that handle. Each view observes the shared model. Heavyweight content
uses data payloads and per-view delegates, so views create separate widgets.

For a view-owned `Scene`, access a mounted `SceneView` through
`EventContext::with_widget_mut` and edit its `scene_mut()` value. Select an
appropriate binding level for the mutation. The
[corkboard example](../examples/scene_corkboard/src/main.rs) demonstrates shared
models, delegates, selection, runtime edits, and separate cameras.

## Constraints

- Keep adapters and observer handles alive for as long as synchronization is needed.
- Do not share mounted widget instances between views. Share application data.
- Choose item visibility, hit testing, and accessibility behavior separately.
  A decorative item should not become an unexplained focus target.
- Test keyboard navigation and off-screen accessibility for the application's
  scene. See [scene accessibility](teksilo-scene-a11y.md).
- Ink tools must process batched pointer samples. See [ink](ink.md).

## Reference

- [Scene API](scene/index.md)
- [Scene source](../crates/teksilo-scene/src/lib.rs)
- [Scene accessibility](teksilo-scene-a11y.md)


## Engineering reference

[Implementation details and review history](https://github.com/ferntech-eu/teksilo/blob/main/engineering/docs/teksilo-scene.md)
are retained in the repository.
