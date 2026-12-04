<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# ZStack

![ZStack preview](img/zstack.png)

ZStack — a layout container that layers children on top of each other.

## Public functions

### `ZStack`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new()`](#zstack-new) |
| | **Builder methods** |
| `Self` | [`alignment(alignment: Alignment)`](#zstack-alignment) |
| `Self` | [`child(widget: impl teksilo_core::IntoTeksiChild)`](#zstack-child) |
| `Self` | [`children(iter: impl IntoIterator<Item = impl teksilo_core::IntoTeksiChild>)`](#zstack-children) |
| `Self` | [`child_opt(widget: Option<impl teksilo_core::IntoTeksiChild>)`](#zstack-child_opt) |

## Detailed description

The container sizes itself to the maximum width and maximum height across
all children, measured at an unspecified proposal so background rects do not
inflate the size. **Height additionally takes a width-bounded query** when the
parent bound the width, so a wrapping child reports the height it will really
occupy rather than a single line; see `layout_response` for why that query is
width-only. Each child is then offered the full container bounds and
positioned according to the container-level `Alignment` (default: `CENTER`);
individual children can override alignment via `WidgetTree::set_alignment`.

The primary use-cases are layered UIs — a background `RectWidget` beneath
a `TextWidget`, a floating badge over a button icon — and card-like
compositions where a paint layer and a content layer share the same bounds.
Children that expand to fill their proposal (e.g. `RectWidget`) fill the
full ZStack area; children with fixed intrinsic sizes are positioned by
alignment.

Every layer is offered the stack's full size, so a widget that answers
`proposal.resolve(0.0, 0.0)` fills the whole stack. Being on top, it takes
every press over the stack even with no handler, which is correct
occlusion. An invisible helper layer (a frame-tick driver, say) should be
`.hit_transparent(true)` or answer `Size::ZERO`.

Propagates shrink weight and minimum size when any child opts in, so
wrapping a shrinkable single-line label in a `ZStack` stays shrinkable.

```rust
# extern crate teksilo_widgets_base as teksilo_widgets;
# use teksilo_widgets::primitives::{ZStack, TextWidget};
# use teksilo_widgets::primitives::RectWidget;
# use teksilo_i18n::lit;
# use teksilo_tokens::SurfaceRole;
let _card = ZStack::new()
    .child(RectWidget::new().background(SurfaceRole::Raised))
    .child(TextWidget::new(lit!("Hello")));
```

## Density

The picture above is the widget at `TargetDensity::Compact`, the mouse-and-keyboard ladder. Below is the same subject on the same canvas with only the ladder changed, so what moves is the density and nothing else — where the subject no longer fits, that is what the denser targets cost it at that size. See `docs/density-and-targets.md`.

**Touch**

![ZStack at Touch density](img/zstack-touch.png)

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/primitives/zstack/index.html)

<a id="zstack"></a>

## `pub struct ZStack`

**Import:** `use teksilo::widgets::ZStack;`

A layout container that stacks children on top of each other.
Size = max of children sizes. Children are positioned according to
the container's `Alignment` (default: center), with per-child overrides.

```rust
pub struct ZStack { /* fields */ }
```

### Methods

<a id="zstack-new"></a>

#### `pub fn new() -> Self`

Create an empty `ZStack` with center alignment.

<a id="zstack-alignment"></a>

#### `pub fn alignment(mut self, alignment: Alignment) -> Self` (default: `Alignment::CENTER`)

Set the alignment applied to every child that does not have a
per-child override set via `WidgetTree::set_alignment`.

<a id="zstack-child"></a>

#### `pub fn child(mut self, widget: impl teksilo_core::IntoTeksiChild) -> Self`

Add an inline child widget (deferred insertion).

<a id="zstack-children"></a>

#### `pub fn children( mut self, iter: impl IntoIterator<Item = impl teksilo_core::IntoTeksiChild>, ) -> Self`

Add multiple inline children from an iterator.

<a id="zstack-child_opt"></a>

#### `pub fn child_opt(mut self, widget: Option<impl teksilo_core::IntoTeksiChild>) -> Self`

Conditionally add a child. No-op if None.
