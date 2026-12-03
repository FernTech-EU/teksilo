<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# ColorSwatch

![ColorSwatch preview](img/swatch.png)

`ColorSwatch` — single clickable color cell with `Role::ColorWell`.

## Public functions

### `ColorSwatch`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new(color: impl Into<teksilo_core::signal::Prop<Color>>)`](#colorswatch-new) |
| | **Builder methods** |
| `Self` | [`selected(selected: bool)`](#colorswatch-selected) |
| `Self` | [`label(label: impl Into<LocalizedString>)`](#colorswatch-label) |
| `Self` | [`size(size: f32)`](#colorswatch-size) |
| `Self` | [`corner_radius(r: f32)`](#colorswatch-corner_radius) |
| `Self` | [`enabled(enabled: impl Into<teksilo_core::signal::Prop<bool>>)`](#colorswatch-enabled) |
| `Self` | [`on_activate_fn(f: impl Fn(&mut EventContext) + 'static)`](#colorswatch-on_activate_fn) |
| `Self` | [`tooltip(text: impl Into<LocalizedString>)`](#colorswatch-tooltip) |
| `Self` | [`rich_tooltip(key: impl Into<String>)`](#colorswatch-rich_tooltip) |
| `Self` | [`rich_tooltip_content(content: crate::tooltip::TooltipContent)`](#colorswatch-rich_tooltip_content) |
| `Self` | [`composite_tooltip(content: impl Widget + 'static)`](#colorswatch-composite_tooltip) |

## Detailed description

Public widget so apps can compose their own swatch rows or palettes
outside of the bundled `SwatchGrid`. Renders an optional checkerboard
underlay when `color.a() < 1.0` so transparent swatches read correctly.
The displayed color is a `Prop<Color>` — pass a static `Color` for a
fixed palette entry or a `Signal<Color>` for a live preview that
re-paints whenever the bound value changes (used by `ColorPicker`'s
current-color preview and `ColorEdit`'s trigger swatch).

#### Accessibility

Declares `Role::ColorWell`; `set_color_value` carries the RGBA value
and `set_value` carries the formatted hex string so braille and
voice output both have a human-readable form. Selected swatches
append a localized "selected" suffix to their announced name.

```rust
# extern crate teksilo_widgets_pickers as teksilo_widgets;
# use teksilo_widgets::color_picker::ColorSwatch;
# use teksilo_tokens::Color;
let _swatch = ColorSwatch::new(Color::new(0.21, 0.52, 0.89, 1.0))
    .size(24.0)
    .corner_radius(4.0);
```

## Density

The picture above is the widget at `TargetDensity::Compact`, the mouse-and-keyboard ladder. Below is the same subject on the same canvas with only the ladder changed, so what moves is the density and nothing else — where the subject no longer fits, that is what the denser targets cost it at that size. See `docs/density-and-targets.md`.

**Touch**

![ColorSwatch at Touch density](img/swatch-touch.png)

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/color_picker/swatch/index.html)

<a id="colorswatch"></a>

## `pub struct ColorSwatch`

**Import:** `use teksilo::widgets::ColorSwatch;`

Single-cell color swatch.

The displayed color is a `Prop<Color>` — pass a `Color` for a
static palette entry (the common case in `SwatchGrid`) or a
`Signal<Color>` for a live preview that re-paints when the bound
value changes (used by `ColorPicker`'s current-color preview and
`ColorEdit`'s trigger).

```rust
pub struct ColorSwatch { /* fields */ }
```

### Methods

<a id="colorswatch-new"></a>

#### `pub fn new(color: impl Into<teksilo_core::signal::Prop<Color>>) -> Self`

Create a swatch displaying `color`. Accepts a static `Color` or a
`Signal<Color>` (via `impl Into<Prop<Color>>`); a reactive value
re-paints the cell whenever the signal changes.

<a id="colorswatch-selected"></a>

#### `pub fn selected(mut self, selected: bool) -> Self` (default: `false`)

Mark the swatch as currently selected, which paints an accent
border and appends a localized "selected" suffix to the AT name.

<a id="colorswatch-label"></a>

#### `pub fn label(mut self, label: impl Into<LocalizedString>) -> Self`

Override the accessible label. Default is a localized "Color: #RRGGBB"
string derived from the displayed color's hex value.

<a id="colorswatch-size"></a>

#### `pub fn size(mut self, size: f32) -> Self`

Set the swatch cell size in logical pixels (square). Defaults to
the theme's `recipe_color_picker_style::SWATCH_SIZE`.

<a id="colorswatch-corner_radius"></a>

#### `pub fn corner_radius(mut self, r: f32) -> Self`

Set the corner radius of the swatch cell in logical pixels.
Defaults to `recipe_color_picker_style::SWATCH_CORNER_RADIUS`.

<a id="colorswatch-enabled"></a>

#### `pub fn enabled(mut self, enabled: impl Into<teksilo_core::signal::Prop<bool>>) -> Self`

Set the enabled state, statically or reactively. Forwarded to the
arena at build time.

<a id="colorswatch-on_activate_fn"></a>

#### `pub fn on_activate_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self`

Register an activation callback invoked on tap, Enter, Space, or
the `Action::Click` accessibility action.

<a id="colorswatch-tooltip"></a>

#### `pub fn tooltip(mut self, text: impl Into<LocalizedString>) -> Self`

Attach a plain single-line tooltip shown after a hover delay.

Mutually exclusive with `Self::rich_tooltip`, `Self::rich_tooltip_content`,
and `Self::composite_tooltip` — this call clears the other slots.

<a id="colorswatch-rich_tooltip"></a>

#### `pub fn rich_tooltip(mut self, key: impl Into<String>) -> Self`

Attach a rich tooltip looked up from the tooltip registry by key.

Mutually exclusive with `Self::tooltip`, `Self::rich_tooltip_content`,
and `Self::composite_tooltip` — this call clears the other slots.

<a id="colorswatch-rich_tooltip_content"></a>

#### `pub fn rich_tooltip_content(mut self, content: crate::tooltip::TooltipContent) -> Self`

Attach a rich tooltip with inline content (no registry lookup required).

Mutually exclusive with `Self::tooltip`, `Self::rich_tooltip`,
and `Self::composite_tooltip` — this call clears the other slots.

<a id="colorswatch-composite_tooltip"></a>

#### `pub fn composite_tooltip(mut self, content: impl Widget + 'static) -> Self`

Attach a composite tooltip whose body is an arbitrary widget tree.

Mutually exclusive with `Self::tooltip`, `Self::rich_tooltip`,
and `Self::rich_tooltip_content` — this call clears the other slots.
