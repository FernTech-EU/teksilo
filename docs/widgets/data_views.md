<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# ActivateOn

Shared substrate for the data views' source-owned drag-and-drop + lazy
loading.

## Public types

| Kind | Name |
| ---: | :--- |
| `enum` | [`ActivateOn`](#activateon) — How a data-view row/tile is *activated* (opened/committed) by pointer — distinct from *selection*, which also moves on arrow-key navigation |
| `enum` | [`Activation`](#activation) — What activated a data-view row, handed to `ListView::on_activate_with` and `TreeView::on_activate_with` |
| `enum` | [`RowKeyboard`](#rowkeyboard) — How the keyboard reaches the controls inside a data-view row |
| `struct` | [`ViewId`](#viewid) — Opaque, kind-tagged, process-unique identity of a drag-capable data-view instance |
| `enum` | [`DragTransferMode`](#dragtransfermode) — What the *origin* view does to its own rows once a drag is accepted by a **foreign** target (a different `DropTarget` / view / the OS) |
| `struct` | [`RowDragData`](#rowdragdata) — The public, generic drag payload every data-view row (or selected set) emits |
| `struct` | [`RowAnchor`](#rowanchor) — Active drag-drop feedback a tree data view paints itself: a between-rows insertion line (Before/After) or a highlighted row (an into-container drop) |

## Public functions

### `Activation`

| Returns | Function |
| ---: | :--- |
| | **Methods** |
| `Option<u8>` | [`click_count()`](#activation-click_count) |

### `RowDragData`

| Returns | Function |
| ---: | :--- |
| | **Methods** |
| `Option<&[T]>` | [`items()`](#rowdragdata-items) |
| `Option<Vec<T>>` | [`into_items()`](#rowdragdata-into_items) |
| `bool` | [`is_export()`](#rowdragdata-is_export) |
| `usize` | [`len()`](#rowdragdata-len) |
| `bool` | [`is_empty()`](#rowdragdata-is_empty) |

### `RowAnchor`

| Returns | Function |
| ---: | :--- |
| | **Methods** |
| `Option<usize>` | [`index()`](#rowanchor-index) |
| `bool` | [`is_live()`](#rowanchor-is_live) |

## Detailed description

Centralizes the vocabulary the four data views (`ListView` / `TreeView` /
`TableView` / `TreeTableView`) share, so DnD validation (`can_accept`) and
the lazy placeholder are wired one way everywhere:

- `RowDragData` — the **public, generic** intra-app drag payload a row (or
  a whole selected set) emits. The receiving source distinguishes its OWN
  reorder (matching `ViewId`) from a foreign drop, and translates the
  origin's `rows` → its own key via `key_at`, so the source's `Key` type
  never leaks into the view. When the origin opted into export it also
  carries `items` (clones of the dragged `T`), so a foreign `DropTarget`,
  a different data view, or the OS can consume the drag.
- `DropIndicator` — what `paint` renders; `allowed == false` is the
  pre-commit forbidden affordance.
- `flat_insertion_target` — maps a flat insertion index to the
  `(target, position)` pair `can_accept` / `accept_drop` expect.
- `default_placeholder` — the skeleton for a `Loading` row.

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/index.html)

<a id="activateon"></a>

## `pub enum ActivateOn`

**Import:** `use teksilo::widgets::ActivateOn;`

How a data-view row/tile is *activated* (opened/committed) by pointer —
distinct from *selection*, which also moves on arrow-key navigation. Mirrors
the platform split other toolkits expose (Qt
`SH_ItemView_ActivateItemOnSingleClick`, GTK `activate-on-single-click`).
Enter/Space always activates regardless of this mode.

Pass to `ListView::activate_on`, `TreeView::activate_on`, etc.

```rust
pub enum ActivateOn { /* variants */ }
```

### Variants

- **`SingleClick`** — One primary click activates the row (KDE / web / Scrivener convention). Selection and activation happen on the same click.
- **`DoubleClick`** — A double primary click activates the row; the first click only selects it (Finder / Explorer / Qt and GTK default). This is the `Default`.

<a id="activation"></a>

## `pub enum Activation`

**Import:** `use teksilo::widgets::Activation;`

What activated a data-view row, handed to `ListView::on_activate_with` and
`TreeView::on_activate_with`.

`on_activate` says only *which* row. This says *how*, for a view where the
answer changes what the activation does: under
`ActivateOn::SingleClick` a double click activates the row twice, and
`click_count` tells the second from the first.

```rust
pub enum Activation { /* variants */ }
```

### Variants

- **`Pointer`** `(teksilo_core::gesture::TapEvent)` — A click or a tap on the row. The tap carries the pointer, the modifiers and `count`, its place in a run of taps on that row.
- **`Keyboard`** — Enter (or Space, where it activates) on the cursor's row.
- **`Assistive`** — An assistive technology's activate action, or the automation bridge's.

### Methods

<a id="activation-click_count"></a>

#### `pub fn click_count(&self) -> Option<u8>`

Which click of a run on the row this activation is: `1` for a click on
its own, `2` for the second click of a double click. `None` when no
pointer activated the row.

The run is counted by the pointer's own double-click rules and survives
the row rebuilding between its clicks (a row whose selection changes
rebuilds). See `TapEvent::count`.

<a id="rowkeyboard"></a>

## `pub enum RowKeyboard`

**Import:** `use teksilo::widgets::RowKeyboard;`

How the keyboard reaches the controls inside a data-view row.

A list is one Tab stop with a cursor moving inside it, so a control the
row delegate puts in a row is out of the Tab order. `Toggle` (the default)
leaves it there and gives a checkbox its `Space`; `Actions` lets the user
step into the cursor's row and work its controls, for a list whose rows
are small forms.

Pass to `ListView::row_keyboard`.

```rust
pub enum RowKeyboard { /* variants */ }
```

### Variants

- **`Toggle`** — Rows are out of the Tab order. `Space` runs the row's published keyboard toggle (a checkbox), `Enter` activates the row.
- **`Actions`** — Action mode. `F2` moves focus into the cursor row's first control, and so does `Enter` when the view has no `on_activate` (with one, `Enter` keeps activating the row). A click into a control enters too. `Tab` and `Shift+Tab` cycle among that row's controls, and `Escape` returns focus to the list with the cursor on that row. Each row with a control says in its accessible description which key enters it.

<a id="viewid"></a>

## `pub struct ViewId`

**Import:** `use teksilo::widgets::ViewId;`

Opaque, kind-tagged, process-unique identity of a drag-capable data-view
instance. Used to tell a view's OWN reorder (`SameView`) from a foreign drop
on the receive side. Apps only ever compare two `ViewId`s for equality (e.g.
out of a received `RowDragData`); there is no public constructor, and the
value is stable for a view instance's lifetime, so it is safe to compare
even across windows (each mint is globally unique).

```rust
pub struct ViewId(ViewKind, usize);
```

<a id="dragtransfermode"></a>

## `pub enum DragTransferMode`

**Import:** `use teksilo::widgets::DragTransferMode;`

What the *origin* view does to its own rows once a drag is accepted by a
**foreign** target (a different `DropTarget` / view / the OS). Purely an
origin-side cleanup choice — the receiver is unaffected. A same-view reorder
is never a transfer, so this never applies to it.

```rust
pub enum DragTransferMode { /* variants */ }
```

### Variants

- **`Copy`** — Leave the origin rows in place (the dragged data is duplicated).
- **`Move`** — Remove the dragged rows from the origin once accepted elsewhere (or exported as an OS move). This is the `Default`.

<a id="rowdragdata"></a>

## `pub struct RowDragData`

**Import:** `use teksilo::widgets::RowDragData;`

The public, generic drag payload every data-view row (or selected set)
emits. It occupies the single typed slot of a
`teksilo_core::drag_payload::DragPayload` and serves both audiences:

- the origin view's own erased classifier reads `source` +
  `rows` to recognise a same-view reorder;
- a **foreign** consumer (another view's custom `ListDataSource`, a
  `DropTarget::accept_typed::<RowDragData<T>>()`, or `on_rows_received`)
  reads `items`.

`items` is `Some` only when the origin view opted into export via
`.exportable(..)` (which requires `T: Clone`); a plain `.reorderable(true)`
drag carries `items == None` (nothing outside the origin could use it
anyway), so a reorder-only view is never accidentally droppable elsewhere.

```rust
pub struct RowDragData<T: 'static> { /* fields */ }
```

### Fields

- **`source`**: `ViewId` — Identity of the view that started the drag.
- **`rows`**: `Vec<usize>` — The dragged rows as the origin view's flat visible indices at drag-start, ascending. Informational (row count, app callbacks): the origin's accept path resolves the dragged rows' **stable keys** at drag-start and never re-reads these indices at hover/drop time — they go stale the moment the source reflows mid-drag (a spring-load auto-expand, a peer write). A foreign consumer should read `items` instead.
- **`items`**: `Option<Vec<T>>` — Clones of the dragged items, `rows`-ordered. `None` for a reorder-only (non-exportable) drag.

### Methods

<a id="rowdragdata-items"></a>

#### `pub fn items(&self) -> Option<&[T]>`

The dragged items, if this is an export drag (`.exportable(..)` was set
on the origin). `None` for a reorder-only drag.

<a id="rowdragdata-into_items"></a>

#### `pub fn into_items(self) -> Option<Vec<T>>`

Consume the payload for its items (avoids cloning on the receive side).

<a id="rowdragdata-is_export"></a>

#### `pub fn is_export(&self) -> bool`

Whether this drag carries exportable items — i.e. the origin opted into
`.exportable(..)`. A foreign receiver should gate on this (a reorder-only
payload has the same Rust type but carries nothing usable).

<a id="rowdragdata-len"></a>

#### `pub fn len(&self) -> usize`

Number of dragged rows.

<a id="rowdragdata-is_empty"></a>

#### `pub fn is_empty(&self) -> bool`

Whether no rows are carried (never true for a real drag).

<a id="rowanchor"></a>

## `pub struct RowAnchor`

**Import:** none — `RowAnchor` is public in a private module of `teksilo-widgets` and nothing re-exports it.

Active drag-drop feedback a tree data view paints itself: a between-rows
insertion line (Before/After) or a highlighted row (an into-container drop).

Shared by `TreeView` and `TreeTableView` so both render the same affordance
for the same source verdict.
A stable handle to a row in a data view.

Per-row event handlers (a chevron toggle, a click, an activation) are built
once and then live as long as the row widget does, so capturing the flat
index they were built at is fragile: expanding a branch above, applying a
filter, or sorting shifts every index below, and the stale handler would act
on whatever row moved into that slot.

A `RowAnchor` closes over the row's **source-owned identity** instead and
resolves the row's *current* position on demand. The key never surfaces in
the anchor's type — it is captured inside the resolver, so views stay
key-agnostic (`TreeSource` and
`ListSource` both erase it).

Sources without identity (a bare `ListModel`, or any source that leaves
`key_at` at its `None` default) get a fixed anchor that always reports the
index it was built with — no worse than capturing the index directly.

A bare `ListModel` has no identity to offer (a `Vec` row *is* its position),
so anchors over one are fixed. `SortFilterListModel` gives each source row a
key of its own, which neither a sort/filter reprojection nor an upstream
insert, remove or move changes, so anchors over a projection track their
row through both. The tree sources all carry real identity.

**Precondition: keys must be unique.** Resolution falls back to a lookup by
key, which returns the *first* match, so a source handing out duplicate keys
would silently redirect an anchor onto a different row — the very failure
this type exists to prevent.

```rust
pub struct RowAnchor { /* fields */ }
```

### Methods

<a id="rowanchor-index"></a>

#### `pub fn index(&self) -> Option<usize>`

The row's current flat index, or `None` if it no longer exists in the
source (it was deleted, or filtered away).

<a id="rowanchor-is_live"></a>

#### `pub fn is_live(&self) -> bool`

Whether the row still exists.
