<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Breadcrumb

![Breadcrumb preview](img/breadcrumb.png)

Breadcrumb — a navigational trail with automatic overflow into a `…` menu.

## Public types

| Kind | Name |
| ---: | :--- |
| `const` | [`BREADCRUMB_ITEM_HEIGHT`](#breadcrumb_item_height) — Minimum height of a single breadcrumb segment in logical pixels |
| `const` | [`BREADCRUMB_ITEM_PADDING_HORIZONTAL`](#breadcrumb_item_padding_horizontal) — Horizontal inner padding of each segment pill in logical pixels |
| `fn` | [`breadcrumb_item_padding_horizontal`](#breadcrumb_item_padding_horizontal-2) — `BREADCRUMB_ITEM_PADDING_HORIZONTAL` scaled by the density's `spacing_factor` (1.00 / 1.15 / 1.30) |
| `const` | [`BREADCRUMB_SEPARATOR_GAP`](#breadcrumb_separator_gap) — Gap reserved for the chevron separator between adjacent segments |
| `fn` | [`breadcrumb_separator_gap`](#breadcrumb_separator_gap-2) — `BREADCRUMB_SEPARATOR_GAP` scaled by the density's `spacing_factor` (1.00 / 1.15 / 1.30) |
| `const` | [`BREADCRUMB_CORNER_RADIUS`](#breadcrumb_corner_radius) — Corner radius of the interactive segment hover/focus rectangle |
| `struct` | [`BreadcrumbItem`](#breadcrumbitem) — A single breadcrumb segment definition |
| `struct` | [`Breadcrumb`](#breadcrumb) — A breadcrumb navigation row with **automatic overflow**: when the trail is too wide, the middle crumbs collapse into a trailing-of-root `…` menu while the… |

## Public functions

### `Breadcrumb`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new()`](#breadcrumb-new) |
| | **Builder methods** |
| `Self` | [`label(text: impl Into<LocalizedString>)`](#breadcrumb-label) |
| `Self` | [`item(item: BreadcrumbItem)`](#breadcrumb-item) |
| `Self` | [`items(items: impl IntoIterator<Item = BreadcrumbItem>)`](#breadcrumb-items) |
| `Self` | [`item_id(id: WidgetId)`](#breadcrumb-item_id) |
| `Self` | [`item_ids(ids: impl IntoIterator<Item = WidgetId>)`](#breadcrumb-item_ids) |
| `Self` | [`trailing_slot(widget: impl teksilo_core::IntoTeksiChild)`](#breadcrumb-trailing_slot) |
| | **Methods** |
| `Signal<bool>` | [`is_overflowing()`](#breadcrumb-is_overflowing) |

### `BreadcrumbItem`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new(label: impl Into<LocalizedString>)`](#breadcrumbitem-new) |
| `Self` | [`current(label: impl Into<LocalizedString>)`](#breadcrumbitem-current) |
| | **Builder methods** |
| `Self` | [`on_activate_fn(f: impl Fn(&mut EventContext) + 'static)`](#breadcrumbitem-on_activate_fn) |
| `Self` | [`tooltip(text: impl Into<LocalizedString>)`](#breadcrumbitem-tooltip) |
| `Self` | [`rich_tooltip(key: impl Into<String>)`](#breadcrumbitem-rich_tooltip) |
| `Self` | [`rich_tooltip_content(content: crate::tooltip::TooltipContent)`](#breadcrumbitem-rich_tooltip_content) |
| `Self` | [`composite_tooltip(content: impl Widget + 'static)`](#breadcrumbitem-composite_tooltip) |

## Detailed description

`Breadcrumb` renders a horizontal row of labelled segments separated by
chevron glyphs, representing a hierarchical path (file system, settings
hierarchy, wizard steps, etc.). When the trail is too wide to fit its
container, middle segments are automatically collapsed into a `…` popover
menu — the root and the current (last) segment always stay visible,
matching Windows Explorer, macOS path bar, and web breadcrumb conventions.

#### Building a trail

```rust
# extern crate teksilo_widgets_controls as teksilo_widgets;
# use teksilo_widgets::breadcrumb::{Breadcrumb, BreadcrumbItem};
# use teksilo_core::Intent;
# use teksilo_i18n::lit;
let _bc = Breadcrumb::new()
    .item(BreadcrumbItem::new(lit!("Home"))
        .on_activate_fn(|ctx| ctx.send_intent(Intent::new("app.nav.home"))))
    .item(BreadcrumbItem::new(lit!("Projects"))
        .on_activate_fn(|ctx| ctx.send_intent(Intent::new("app.nav.projects"))))
    .item(BreadcrumbItem::current(lit!("Teksilo")));
```

#### Accessibility

The container uses `Role::Navigation`; each segment uses `Role::Link`.
The current crumb sets `aria-current="page"`. The decorative separator
chevrons are hidden from the AT tree. The `…` overflow button declares
`HasPopup::Menu`.

#### Touch and pen

A crumb navigates on the release. It is as wide as its label, so a short one
("A / B / C", a drive letter) can land under the 24 dp target floor; it
declares a `Widget::hit_outset` that makes the shortfall up between the
pointer and the arena, so the trail's own geometry never moves. The current
crumb and a trail with no navigation action declare none — a widened node
that then refuses the press is a hole in whatever is behind it.

## Density

The picture above is the widget at `TargetDensity::Compact`, the mouse-and-keyboard ladder. Below is the same subject on the same canvas with only the ladder changed, so what moves is the density and nothing else — where the subject no longer fits, that is what the denser targets cost it at that size. See `docs/density-and-targets.md`.

**Touch**

![Breadcrumb at Touch density](img/breadcrumb-touch.png)

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/breadcrumb/index.html)

<a id="breadcrumb_item_height"></a>

## `pub const BREADCRUMB_ITEM_HEIGHT`

**Import:** `use teksilo::widgets::breadcrumb::BREADCRUMB_ITEM_HEIGHT;`

Minimum height of a single breadcrumb segment in logical pixels.

```rust
pub const BREADCRUMB_ITEM_HEIGHT: f32 = 20.0;
```

<a id="breadcrumb_item_padding_horizontal"></a>

## `pub const BREADCRUMB_ITEM_PADDING_HORIZONTAL`

**Import:** `use teksilo::widgets::breadcrumb::BREADCRUMB_ITEM_PADDING_HORIZONTAL;`

Horizontal inner padding of each segment pill in logical pixels.

```rust
pub const BREADCRUMB_ITEM_PADDING_HORIZONTAL: f32 = 6.0;
```

<a id="breadcrumb_item_padding_horizontal-2"></a>

## `pub fn breadcrumb_item_padding_horizontal(...)`

**Import:** `use teksilo::widgets::breadcrumb::breadcrumb_item_padding_horizontal;`

`BREADCRUMB_ITEM_PADDING_HORIZONTAL` scaled by the density's `spacing_factor`
(1.00 / 1.15 / 1.30).

```rust
pub fn breadcrumb_item_padding_horizontal(tokens: &InputTokens) -> f32;
```

<a id="breadcrumb_separator_gap"></a>

## `pub const BREADCRUMB_SEPARATOR_GAP`

**Import:** `use teksilo::widgets::breadcrumb::BREADCRUMB_SEPARATOR_GAP;`

Gap reserved for the chevron separator between adjacent segments.

```rust
pub const BREADCRUMB_SEPARATOR_GAP: f32 = 4.0;
```

<a id="breadcrumb_separator_gap-2"></a>

## `pub fn breadcrumb_separator_gap(...)`

**Import:** `use teksilo::widgets::breadcrumb::breadcrumb_separator_gap;`

`BREADCRUMB_SEPARATOR_GAP` scaled by the density's `spacing_factor`
(1.00 / 1.15 / 1.30).

```rust
pub fn breadcrumb_separator_gap(tokens: &InputTokens) -> f32;
```

<a id="breadcrumb_corner_radius"></a>

## `pub const BREADCRUMB_CORNER_RADIUS`

**Import:** `use teksilo::widgets::breadcrumb::BREADCRUMB_CORNER_RADIUS;`

Corner radius of the interactive segment hover/focus rectangle.

```rust
pub const BREADCRUMB_CORNER_RADIUS: f32 = 4.0;
```

<a id="breadcrumbitem"></a>

## `pub struct BreadcrumbItem`

**Import:** `use teksilo::widgets::BreadcrumbItem;`

A single breadcrumb segment definition.

```rust
pub struct BreadcrumbItem { /* fields */ }
```

### Methods

<a id="breadcrumbitem-new"></a>

#### `pub fn new(label: impl Into<LocalizedString>) -> Self`

Construct a non-current (navigable) breadcrumb segment.

<a id="breadcrumbitem-current"></a>

#### `pub fn current(label: impl Into<LocalizedString>) -> Self`

Construct the current (last) breadcrumb segment, announced
with `aria-current="page"`. Current segments are never
collapsed into the overflow `…` menu.

<a id="breadcrumbitem-on_activate_fn"></a>

#### `pub fn on_activate_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self`

Closure invoked on activation.

<a id="breadcrumbitem-tooltip"></a>

#### `pub fn tooltip(mut self, text: impl Into<LocalizedString>) -> Self`

Attach a plain single-line tooltip to this breadcrumb segment, shown
after a hover delay. Clears any previously set rich or composite tooltip.

<a id="breadcrumbitem-rich_tooltip"></a>

#### `pub fn rich_tooltip(mut self, key: impl Into<String>) -> Self`

Attach a rich tooltip to this breadcrumb segment, looked up by registry
key. Clears any previously set plain or composite tooltip.

<a id="breadcrumbitem-rich_tooltip_content"></a>

#### `pub fn rich_tooltip_content(mut self, content: crate::tooltip::TooltipContent) -> Self`

Attach a rich tooltip to this breadcrumb segment from inline content.
Clears any previously set plain or composite tooltip.

<a id="breadcrumbitem-composite_tooltip"></a>

#### `pub fn composite_tooltip(mut self, content: impl Widget + 'static) -> Self`

Attach a composite tooltip (arbitrary widget tree) to this breadcrumb
segment. Clears any previously set plain or rich tooltip.

<a id="breadcrumb"></a>

## `pub struct Breadcrumb`

**Import:** `use teksilo::widgets::Breadcrumb;`

A breadcrumb navigation row with **automatic overflow**: when the trail is
too wide, the middle crumbs collapse into a trailing-of-root `…` menu while
the root and the current (last) crumb stay visible — the standard breadcrumb
collapse (Windows Explorer / web breadcrumbs / macOS path bar).

```rust
pub struct Breadcrumb { /* fields */ }
```

### Methods

<a id="breadcrumb-new"></a>

#### `pub fn new() -> Self`

Construct an empty breadcrumb trail. Add segments with
`item` and `item_id`.

<a id="breadcrumb-label"></a>

#### `pub fn label(mut self, text: impl Into<LocalizedString>) -> Self`

Accessible name for the `Navigation` landmark — distinguishes
this breadcrumb from other nav landmarks on the page
(e.g. "Files", "Settings"). Screen readers announce it as the
name of the landmark when it gains focus or is summoned.

<a id="breadcrumb-item"></a>

#### `pub fn item(mut self, item: BreadcrumbItem) -> Self`

Append a `BreadcrumbItem` segment to the trail. Items are rendered
in insertion order, separated by chevron glyphs. Middle items (neither
root nor current) may be collapsed into the `…` overflow menu.

<a id="breadcrumb-items"></a>

#### `pub fn items(self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self`

Append several `BreadcrumbItem` segments from an iterator, in order.

The loop form of `item`, and the usual one: a trail is
normally walked out of a path rather than written crumb by crumb.

<a id="breadcrumb-item_id"></a>

#### `pub fn item_id(mut self, id: WidgetId) -> Self`

Insert a pre-registered widget as a breadcrumb segment slot.
The caller is responsible for the segment's visual + interaction.
Note: a pre-registered crumb never collapses into the overflow menu
(the breadcrumb has no label/action to synthesize a menu row from) —
it is treated like the root/current crumbs as always-visible.

<a id="breadcrumb-item_ids"></a>

#### `pub fn item_ids(self, ids: impl IntoIterator<Item = WidgetId>) -> Self`

Insert several pre-registered widgets as breadcrumb segment slots.

The id-carrying twin of `items`. Like `item_id`, none of
these crumbs ever collapses into the overflow menu.

<a id="breadcrumb-trailing_slot"></a>

#### `pub fn trailing_slot(mut self, widget: impl teksilo_core::IntoTeksiChild) -> Self`

Append a trailing widget after all segments, pushed to the far edge
by an intervening `Spacer`. Common uses: a search icon, refresh button,
or current-path copy button. When a trailing slot is set, the breadcrumb
spans the full proposed width.

<a id="breadcrumb-is_overflowing"></a>

#### `pub fn is_overflowing(&self) -> Signal<bool>`

Reactive signal that is `true` whenever any crumb is collapsed into the
overflow `…` menu — for adaptive chrome.
