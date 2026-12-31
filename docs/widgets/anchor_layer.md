<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# AnchorLayer

![AnchorLayer preview](img/anchor_layer.png)

`AnchorLayer`: real widgets held at points the application computes.

## Public types

| Kind | Name |
| ---: | :--- |
| `enum` | [`Anchor`](#anchor) — Where an item's point is now: the answer of the function given to `AnchorLayer::item` |
| `enum` | [`AnchorPlacement`](#anchorplacement) — Which side of its point an item stands on |
| `enum` | [`AnchorOutside`](#anchoroutside) — What happens to an item whose place is outside the layer |
| `struct` | [`AnchorLayer`](#anchorlayer) — Holds widgets at points the application computes, over another widget |

## Public functions

### `AnchorLayer`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new()`](#anchorlayer-new) |
| | **Builder methods** |
| `Self` | [`track<T: Clone + 'static>(signal: &Signal<T>)`](#anchorlayer-track) |
| `Self` | [`item(widget: impl teksilo_core::IntoTeksiChild, project: impl Fn(Size) -> Anchor + 'static)`](#anchorlayer-item) |
| `Self` | [`placement(placement: AnchorPlacement)`](#anchorlayer-placement) |
| `Self` | [`outside(outside: AnchorOutside)`](#anchorlayer-outside) |

## Detailed description

Put it over a widget that draws a picture of its own, as the next child of
the same `ZStack`: a
`LiveImage`, a chart, a map, a 3D view.
Each item is an ordinary widget with a function that says where its point is
now. The items are focusable, take text, open menus and reach screen
readers like any other widget, and they follow the picture.

```rust
# extern crate teksilo_widgets_base as teksilo_widgets;
# use teksilo_canvas::{Point, Size};
# use teksilo_core::signal::Signal;
# use teksilo_i18n::lit;
# use teksilo_tokens::SurfaceRole;
# use teksilo_widgets::primitives::{RectWidget, TextWidget, ZStack};
use teksilo_widgets::primitives::anchor_layer::{Anchor, AnchorLayer, AnchorOutside, AnchorPlacement};

// The horizontal scroll of a map 4000 dp wide.
let scroll = Signal::new(0.0_f32);
let camera = scroll.clone();

let _map = ZStack::new()
    .child(RectWidget::new().background(SurfaceRole::Sunken)) // the picture
    .child(
        AnchorLayer::new()
            .track(&scroll)
            .item(TextWidget::new(lit!("Harbour")), move |view: Size| {
                let x = 1200.0 - camera.get();
                if x < -4000.0 { Anchor::Hidden } else { Anchor::At(Point::new(x, view.height * 0.5)) }
            })
            .placement(AnchorPlacement::Above { gap: 6.0 })
            .outside(AnchorOutside::Hide),
    );
```

### When to use something else

* A panel that stays in a corner is a second child of the `ZStack` with an
  alignment. It needs no layer.
* Notes, cards and nodes that live *in* a plane the user pans and zooms are
  items of a `SceneView`, which scales them too.
* Something shown for a moment beside a widget is a popover or a tooltip.
* Past a few hundred visible items, draw the labels and keep real widgets
  for those that need focus, text or a menu. Every visible item is laid out
  again each time a tracked signal changes.

### Points

A point is in the layer's own coordinates: `(0, 0)` is its top left corner
and the function receives its size. `x` runs to the right in every language,
as in the picture below; only `AnchorPlacement::Leading` and
`AnchorPlacement::Trailing` change side in a right-to-left layout. A point
that is not finite counts as `Anchor::Hidden`.

The functions run during layout. Name each signal they read with
`track`: a change moves the items and never rebuilds
them, so their state, their focus and their text survive.

### Items that are not shown

An item whose point is `Anchor::Hidden`, or that has left a layer it was
told to `Hide` outside of, is parked: not painted,
not clickable, out of the Tab order and unknown to screen readers. It keeps
its state and comes back with its point.

An item the user is working in is never parked, because that would take away
the text being typed. While an item holds the keyboard focus, a pressed
pointer or a drag, or a menu or popover opened on it holds the focus, it is
held inside the layer instead, or at the last place its point was known when
the point is hidden.

### Size, presses and stacking

The layer fills what it is given and clips its items to it. It asks for
nothing on an axis left open, so in a `ZStack` the picture decides the size;
give it one with `FixedSize` where it stands
alone. A press or a wheel turn that is not on an item goes to what is
underneath. Items are stacked in the order they were added, which is also
their Tab order.

### Accessibility

The layer adds no node of its own: screen readers find the shown items, in
order, where the layer is.

## Density

The picture above is the widget at `TargetDensity::Compact`, the mouse-and-keyboard ladder. Below is the same subject on the same canvas with only the ladder changed, so what moves is the density and nothing else — where the subject no longer fits, that is what the denser targets cost it at that size. See `docs/density-and-targets.md`.

**Touch**

![AnchorLayer at Touch density](img/anchor_layer-touch.png)

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/primitives/anchor_layer/index.html)

<a id="anchor"></a>

## `pub enum Anchor`

**Import:** `use teksilo::widgets::Anchor;`

Where an item's point is now: the answer of the function given to
`AnchorLayer::item`.

```rust
pub enum Anchor { /* variants */ }
```

### Variants

- **`At`** `(Point)` — At this point, in the layer's own coordinates. It may lie outside the layer; `AnchorOutside` says what happens then.
- **`Hidden`** — Nowhere: behind the camera, on another page, filtered out. The item is parked until a point comes back.

<a id="anchorplacement"></a>

## `pub enum AnchorPlacement`

**Import:** `use teksilo::widgets::AnchorPlacement;`

Which side of its point an item stands on. `gap` is the distance between the
two, in logical pixels.

```rust
pub enum AnchorPlacement { /* variants */ }
```

### Variants

- **`Center`** — Centred on the point.
- **`Above`** `{ gap: f32 }` — Above the point, centred horizontally.
- **`Below`** `{ gap: f32 }` — Below the point, centred horizontally.
- **`Leading`** `{ gap: f32 }` — On the leading side, centred vertically: left of the point, or right of it in a right-to-left layout.
- **`Trailing`** `{ gap: f32 }` — On the trailing side, centred vertically: right of the point, or left of it in a right-to-left layout.

<a id="anchoroutside"></a>

## `pub enum AnchorOutside`

**Import:** `use teksilo::widgets::AnchorOutside;`

What happens to an item whose place is outside the layer.

```rust
pub enum AnchorOutside { /* variants */ }
```

### Variants

- **`Clamp`** — Moved back inside, so it waits at the edge nearest its point. An item larger than the layer shows its top and its leading edge.
- **`Hide`** — Left where it is: the edge of the layer cuts it, and it is parked once nothing of it shows.

<a id="anchorlayer"></a>

## `pub struct AnchorLayer`

**Import:** `use teksilo::widgets::AnchorLayer;`

Holds widgets at points the application computes, over another widget.

See the `module documentation` for an example and the rules.

```rust
pub struct AnchorLayer { /* fields */ }
```

### Methods

<a id="anchorlayer-new"></a>

#### `pub fn new() -> Self`

A layer with no item.

<a id="anchorlayer-track"></a>

#### `pub fn track<T: Clone + 'static>(mut self, signal: &Signal<T>) -> Self`

Place the items again whenever `signal` changes: a camera, a scroll
offset, the axis range of a chart. Call it once per signal the items'
functions read.

<a id="anchorlayer-item"></a>

#### `pub fn item( mut self, widget: impl teksilo_core::IntoTeksiChild, project: impl Fn(Size) -> Anchor + 'static, ) -> Self`

Add `widget`, held at the point `project` answers for the layer's
current size. `placement` and
`outside`, called next, say how it stands there.

The item takes its natural size, and is never offered more than the
layer's width. `project` runs in every layout of the layer: keep it to
arithmetic, and write to no signal from it. Do not also hide the item
with `visible_when`: the layer decides which items are shown, so answer
`Anchor::Hidden`.

<a id="anchorlayer-placement"></a>

#### `pub fn placement(mut self, placement: AnchorPlacement) -> Self`

Which side of its point the item just added stands on. Default:
`AnchorPlacement::Center`.

<a id="anchorlayer-outside"></a>

#### `pub fn outside(mut self, outside: AnchorOutside) -> Self`

What happens to the item just added outside the layer. Default:
`AnchorOutside::Clamp`.
