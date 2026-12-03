<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# ProgressBar

![ProgressBar preview](img/progress_bar.png)

ProgressBar — a bar showing progress from 0.0 to 1.0.

## Public functions

### `ProgressBar`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new(value: f32)`](#progressbar-new) |
| `Self` | [`indeterminate()`](#progressbar-indeterminate) |
| | **Builder methods** |
| `Self` | [`value(state: impl Into<Prop<f32>>)`](#progressbar-value) |
| `Self` | [`orientation(orientation: Orientation)`](#progressbar-orientation) |
| `Self` | [`thickness(thickness: f32)`](#progressbar-thickness) |
| `Self` | [`track_color(color: impl Into<ColorProp>)`](#progressbar-track_color) |
| `Self` | [`fill_color(color: impl Into<ColorProp>)`](#progressbar-fill_color) |
| `Self` | [`style(style: impl teksilo_core::styles::ProgressBarStyle)`](#progressbar-style) |
| `Self` | [`label(text: impl Into<LocalizedString>)`](#progressbar-label) |

## Detailed description

Supports determinate (fixed or reactive value), indeterminate (animated
sweep), horizontal, and vertical orientations. The stationary chrome (track
and determinate fill) is delegated to `ProgressBarStyle`; the indeterminate
sweep is widget-owned (motion infrastructure is not chrome). Three paint
paths exist internally:

- **Horizontal indeterminate** uses the shader-driven animated-quad
  pipeline. `ProgressBar::build` registers an `AnimatedQuadHandle`
  and mounts a single `IndeterminateSweepLeaf` whose `paint()`
  issues one `draw_animated_quad` per frame; the shader composes
  the track + moving fill in a procedural draw. The recipe frame
  is NOT mounted in this case (the shader self-paints both).
- **Vertical indeterminate** keeps the signal-based path. The
  recipe frame paints the track; an `IndeterminateSweepLeaf` in
  signal mode paints a moving fill rect on top driven by a
  `Signal<f32>::animate_looping`.
- **Determinate** mounts the recipe frame only; the frame paints
  the track plus a proportional fill rect.

```rust
# extern crate teksilo_widgets_controls as teksilo_widgets;
# use teksilo_widgets::progress_bar::ProgressBar;
# use teksilo_core::signal::Signal;
// Static determinate bar at 70 %:
let _bar = ProgressBar::new(0.7).thickness(6.0);

// Reactive determinate bar:
let progress = Signal::new(0.0_f32);
let _bar = ProgressBar::new(0.0).value(progress);

// Indeterminate (animated sweep):
let _spinner_bar = ProgressBar::indeterminate();
```

## Density

The picture above is the widget at `TargetDensity::Compact`, the mouse-and-keyboard ladder. Below is the same subject on the same canvas with only the ladder changed, so what moves is the density and nothing else — where the subject no longer fits, that is what the denser targets cost it at that size. See `docs/density-and-targets.md`.

**Touch**

![ProgressBar at Touch density](img/progress_bar-touch.png)

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/progress_bar/index.html)

<a id="progressbar"></a>

## `pub struct ProgressBar`

**Import:** `use teksilo::widgets::ProgressBar;`

A progress bar — determinate or indeterminate, horizontal or vertical.

```rust
pub struct ProgressBar { /* fields */ }
```

### Methods

<a id="progressbar-new"></a>

#### `pub fn new(value: f32) -> Self`

Create a determinate progress bar with a static value (0.0–1.0).

<a id="progressbar-indeterminate"></a>

#### `pub fn indeterminate() -> Self`

Create an indeterminate progress bar (animated sweep).

<a id="progressbar-value"></a>

#### `pub fn value(mut self, state: impl Into<Prop<f32>>) -> Self`

Bind the progress value to a reactive state.

<a id="progressbar-orientation"></a>

#### `pub fn orientation(mut self, orientation: Orientation) -> Self`

Set the bar's orientation. Default is `Orientation::Horizontal`.
Vertical bars use the shader-driven animation path only for horizontal;
vertical indeterminate bars use the signal-driven path instead.

<a id="progressbar-thickness"></a>

#### `pub fn thickness(mut self, thickness: f32) -> Self`

Set the bar's narrow dimension in logical pixels. For horizontal bars
this is the height; for vertical bars this is the width. Default is the
active style's thickness, 4.0 for the shipped style.

<a id="progressbar-track_color"></a>

#### `pub fn track_color(mut self, color: impl Into<ColorProp>) -> Self`

Override the track background. Default (unset) is `SurfaceRole::Sunken`.
Accepts `Color`, roles, or `Signal<Color>`.

<a id="progressbar-fill_color"></a>

#### `pub fn fill_color(mut self, color: impl Into<ColorProp>) -> Self`

Override the fill / sweep color. Default (unset) is `SurfaceRole::Accent`.
Accepts `Color`, roles, or `Signal<Color>`.

<a id="progressbar-style"></a>

#### `pub fn style(mut self, style: impl teksilo_core::styles::ProgressBarStyle) -> Self`

Per-call style override for the stationary chrome (track +
determinate fill). The indeterminate sweep is widget-owned and
always uses the shader-quad / signal-driven path described in
the module doc; the style supplies the sweep's *colour*
recipe via `fill_color_override` / `track_color_override`.

<a id="progressbar-label"></a>

#### `pub fn label(mut self, text: impl Into<LocalizedString>) -> Self`

Accessible name for the progress bar.
