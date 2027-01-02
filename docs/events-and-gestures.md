<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Events and gestures

Attach handlers to respond to activation, keyboard input, scrolling, and pointer
gestures. Use `EventContext` for deferred tree changes. Custom pointer controls
must also follow the [pointer contract](porting-widgets-to-the-pointer-model.md).

## Minimal example

<!-- compile-check -->
```rust
use teksilo::prelude::*;
use teksilo::widgets::Button;

fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::light())
        .initial_window(
            WindowConfig::new()
                .title("Activation")
                .size(400, 200)
                .root(|tree, _| tree.add(
                    Button::new(lit!("Save"))
                        .on_activate_fn(|_ctx| println!("Save requested")),
                )),
        )
        .run();
}
```

Use activation for a button's semantic action. Use pointer handlers when the
application needs a particular physical interaction. Keyboard and accessibility
actions should reach the same application operation.

## 2. Preview and bubble: the two-pass model

Every event that targets a specific widget (via hit testing for pointer events, via the focused widget for keyboard events, via the target node for AccessKit actions) travels through the tree twice:

- **Preview pass:** root → target. Each ancestor gets a chance to consume the event before the target sees it. A `MenuList` overlay uses the preview pass to intercept Arrow keys before any menu item sees them; a modal scrim uses it to swallow pointer events that fall outside the modal. Preview handlers return `EventResponse::Handled` to stop the pass.
- **Bubble pass:** target → root. The target handles the event first; if it returns `Ignored`, the event walks up the parent chain until something handles it or the root is reached. This is how a `Button`'s `.on_key(Key::Space)` handler can be registered on the button itself, but Ctrl+S falls through to a root-level `Action`.

```text
     root
      │   preview: root first
      ↓
   ancestor
      │
      ↓
    parent
      │
      ↓
   target ← event fires here
      │   bubble: target first
      ↑
    parent
      │
      ↑
   ancestor
      │
      ↑
     root
```

Implementation is a single walk per pass in
[`pointer_router.rs`](../crates/teksilo-core/src/widget_tree/pointer_router.rs)'s
`dispatch_to_widget_returning_handled`: it collects ancestors, runs preview
top-down, then runs bubble target-up, returning on the first `Handled`.

The framework decides what "target" means per event type:

- **Pointer events** (`PointerDown`, `PointerMove`, `PointerUp`, `PointerEnter`,
  `PointerLeave`, `PointerCancel`), hit-tested, deepest hit first. "Hit-tested"
  is more than a rectangle check: first the exact pass, which consults
  `Widget::hit_shape`, a parent's `Widget::accepts_child_hit`, and, for a child
  declaring one, `Widget::hit_outset`; then
, only when the exact pass found nothing eligible, and only for a coarse
  pointer, the miss-only slop pass, which re-attributes the press to the nearest
  node still inside its earned outset. See
  [Density & targets](density-and-targets.md). A **captured** pointer skips all
  of that: its moves and its release are dispatched to the captor rather than to
  whatever is under it (the arbitration still advances, so an ancestor can take
  the press away, §4.2). `PointerCancel` never hit-tests at all: the funnel
  delivers it to the captor, or failing that to the last node that accepted an
  event from that pointer.
- **Scroll events**, routed by `window_position` when the producer supplies
  one (a synthesised touch pan always does, because a contact writes no hover and
  a positionless pan would route nowhere), and by the hovered, else focused,
  widget when it does not. The platform's wheel and trackpad samples carry no
  position, deliberately: hover is already under the cursor, so a hit test would
  find the same widget. A wheel or trackpad sample then **bubbles** to the nearest
  `on_scroll` that answers `Handled`. A pan a claimant won does **not** bubble:
  it walks that press's frozen claimant list and nothing else, which is what
  stops a boundary pan reaching a `SpinBox`'s wheel handler. See §4.3.
- **KeyDown / KeyUp / IME**, routed to the focused widget. Preview from root
  down, bubble focused-widget up. A key event's `key` is the key the chord
  names and `text` what the press typed: on macOS Option+A is `Key::A` with
  the text "å". A `KeyUp` is the exception: it goes to the widget that
  received the key's press, and bubbles from there (no preview pass), when
  focus moved while the key was down, so the Enter that ran a command never
  reaches the control focus moved to as a release; it is dropped when that
  widget is gone or now behind a modal, unless it captures the keyboard or
  asked for every release (a web view, whose page may answer a key with a
  dialog). The press and release are paired
  by the physical key the window manager reports, so a release whose
  character changed (Shift let go first) still pairs. An Enter or Space
  release with no press recorded is dropped; any other lone release goes to
  focus.
- **AccessKit actions**, routed to the target node directly. No pointer, no
  focus, the platform's AccessKit request carries a `NodeId`. No preview pass;
  handler runs on the target only, then bubbles.

There is no "capture phase" distinct from preview, no event replay, no explicit listener list. The tree structure is the listener list.

### An invisible layer still occludes

The exact pass takes the **topmost** node whose bounds contain the point,
whether or not that node has a handler or paints anything. That is ordinary
occlusion, and it is right: a card blocks the page behind it.

It catches out a helper widget, though. A `ZStack` offers every layer its full
size, so a layer that answers `proposal.resolve(0.0, 0.0)` (the stock answer of
a leaf with no content of its own, such as a frame-tick driver or a measuring
probe) is given the whole stack and becomes the topmost hit over all of it.
Every press over the panel then lands on the helper and bubbles from there,
even though the helper has no handler and nothing on screen marks it. The
controls under it receive nothing.

An invisible helper must therefore do one of two things:

- declare itself out of hit testing with `.hit_transparent(true)` (the node
  and its subtree are pruned from both passes), or
- answer `Size::ZERO` from `layout_response`, so it has no area to be hit in.

A node with no area is also never a candidate of the coarse-pointer slop pass
(see [Density & targets](density-and-targets.md)), so a zero-size helper that
does carry a handler cannot catch a near miss in the empty space around it.

### An ancestor that owns a second picking system

A widget that picks its own content over the same area, a `SceneView`'s
lightweight items, a chart's overlay marks, a terminal's link layer, has two
questions the ordinary preview/bubble split does not answer on its own.

**"Did a descendant win the walk?"** `on_pointer_event` fires on every strict
ancestor during preview and on the target during the bubble, so an ancestor
handler cannot otherwise tell the two apart.
[`EventContext::dispatch_target`](../crates/teksilo-core/src/widget/event_context.rs)
is the router's own verdict, the innermost node the arena accepted, with
`hit_transparent`, `hit_shape`, `accepts_child_hit` and `event_pass_through`
already applied. Comparing it against the handler's own id is how such a widget
decides whether to yield. Re-deriving the answer from a rectangle instead is the
trap: it disagrees with the arena for exactly the nodes that override
`hit_shape`, and both halves then stand aside on the same point and the press is
dropped.

**"Can I take this point from my own child?"**
[`Widget::accepts_child_hit`](../crates/teksilo-core/src/widget.rs) is a
defaulted per-point veto, consulted once per child in the reverse-sibling walk
and in the outset pre-pass. Returning `false` makes the walk fall through to the
next sibling exactly as a `hit_shape` rejection on that child would. It exists
because the *tap* is one of six things that resolve from the hit target, press
feedback, focus-on-release, the touch hold route, the cursor and drag are the
others, so a widget that can only answer in its own handler fixes one symptom
and leaves five. It is not a replacement for
`HandlerSet::hit_transparent`, which is the per-*node* declaration ("I never
absorb a press") and cannot say "reject this child here and accept it one pixel
over". Must be pure and cheap: it runs on every pointer sample.

The shipped consumer is `teksilo-scene`, see
[Cross-tier hit-testing](https://github.com/ferntech-eu/teksilo/blob/main/engineering/docs/teksilo-scene.md#cross-tier-hit-testing) for the
occlusion rule it chose and why.

## 3. Attached handlers

Widget builders register event handlers via blanket-implemented methods on the [`WidgetBuilder`](../crates/teksilo-core/src/widget_builder.rs) trait. Every widget gets them for free:

```rust
ctx.add(
    MinSize::new(48.0, 48.0).child(content)
        .on_tap(|event, ctx| {
            // event is &TapEvent { position, button, modifiers, pointer }
            ctx.send_intent(AppIntent::Clicked);
        })
        .on_hover(move |entered, _ctx| {
            interaction.set(if entered {
                InteractionState::Hovered
            } else {
                InteractionState::Idle
            });
        })
        .focusable(true)
        .cursor(CursorIcon::Pointer)
);
```

Under the hood, the builder wraps the widget in a `WidgetWithHandlers<W>` that carries a `HandlerSet`. On arena insertion the handlers are moved onto the `WidgetNode`; the wrapper evaporates. At dispatch time the framework looks up the relevant closure on the node and calls it with the event data and an `EventContext`. Absent handlers are `None` and cost nothing.

### 3.1 Handler catalogue

[`event_handlers.rs`](../crates/teksilo-core/src/event_handlers.rs) defines the full set. Summarized:

| Handler | Fires when | Signature (simplified) |
|---|---|---|
| `on_tap` | A single primary-button tap completes | `FnMut(&TapEvent, &mut EventContext)` |
| `on_double_tap` | Two taps inside the pointer's own `multi_tap_interval`, no further apart than its `multi_tap_slop` | same |
| `on_triple_tap` | Three, on the same terms | same |
| `on_long_press` | Pointer held past the pointer's `long_press` | same |
| `on_hover` | Pointer enters / leaves the widget's bounds | `FnMut(bool, &mut EventContext)` |
| `on_focus` | Widget gains or loses focus | `FnMut(bool, &mut EventContext)` |
| `on_key` | Focused widget receives a `KeyDown` / `KeyUp` | `FnMut(&WidgetEvent, &mut EventContext) -> EventResponse` |
| `on_key_preview` | A `KeyDown` / `KeyUp` / IME event whose focused target is a strict descendant, preview pass only | same |
| `on_scroll` | Scroll event hits the widget | same |
| `on_pointer_event` | Low-level pointer escape hatch (any `Pointer*` variant) | same |
| `on_drag` | Gesture-based drag, `Started`, `Moved*`, then `Ended` or `Cancelled`; nothing more after `start_drag` | `FnMut(DragPhase, &mut EventContext)` |
| `on_swipe` | One-shot swipe with direction + velocity | `FnMut(SwipeDirection, f32, &mut EventContext)` |
| `on_pinch` | Two contacts spreading or twisting, **or** the OS trackpad magnify / rotate stream, one ingress for both (§4). A touchscreen pinch works everywhere but macOS, which has no touch; a touchpad pinch on macOS and on Wayland where the compositor reports it, not on X11 nor Windows ([table](touch-and-pen.md#what-each-platform-reports)) | `FnMut(PinchPhase, &mut EventContext)` |
| `on_pointer_cancel` | The interaction was revoked rather than completed, terminal, no `PointerUp` follows | `FnMut(&PointerInfo, CancelReason, &mut EventContext)` |
| `on_drag_hover` | DnD payload hovers over the widget | `FnMut(&DragPayload, Point, &mut EventContext) -> DropFeedback` |
| `on_drag_leave` | Drag leaves the widget (target change, drop, cancel, or source destroyed) | `FnMut(&mut EventContext)` |
| `on_drag_tick` | Per-frame tick while the widget is the current drop target | `FnMut(Point, &mut EventContext)` |
| `on_drop` | DnD payload released on the widget | `FnMut(DragPayload, Point, &mut EventContext) -> bool` |
| `on_drag_ended` | Source side: the drag this widget started finished, in-app drop, OS copy / move, or cancel | `FnMut(DropOutcome, &mut EventContext)` |
| `on_access_action` | AccessKit action request targets the widget | `FnMut(accesskit::Action, &mut EventContext) -> EventResponse` |
| `on_access_action_request` | Full AccessKit action with payload (`SetTextSelection`, `SetValue`, `SetScrollOffset`) | see source |

The two AccessKit slots are **layered, not alternatives**. Every installed one
fires for a single dispatched action, both shapes, and within each shape both
the app-installed handler and the widget's own, and the action counts as
handled if any of them says so. They have different owners:
`on_access_action_request` is what a widget reaches for when it needs
`target_node` or the payload (`Slider`, `SpinBox`, `TextInputField`,
`CodeEditor`, `TabBar` all do), while `.on_access_action(..)` is the
application's hook. The dispatcher used to *prefer* the payload shape when it
was set, which did not choose between two handlers for one job, it silently
disabled the app's handler on exactly the widgets that had migrated.

### 3.1.1 `TapEvent`: button + modifiers in the callback

The four click-style handlers (`on_tap` / `on_double_tap` / `on_triple_tap` / `on_long_press`) all receive a borrowed [`TapEvent`](../crates/teksilo-core/src/gesture.rs):

```rust
#[non_exhaustive]
pub struct TapEvent {
    pub position: Point,         // widget-local coords
    pub button: PointerButton,   // which button finalised the gesture
    pub modifiers: Modifiers,    // held at the finalising event
    pub pointer: PointerInfo,    // which pointer, mouse, finger, stylus
}
```

This lets a single handler discriminate by mouse button and modifier without falling back to `on_pointer_event`:

```rust
.on_tap(|event, ctx| match (event.button, event.modifiers) {
    (PointerButton::Primary, Modifiers::SHIFT) => extend_selection(ctx),
    (PointerButton::Primary, Modifiers::CTRL)  => toggle_selection(ctx),
    (PointerButton::Primary, _)                => set_selection(ctx),
    (PointerButton::Secondary, _)              => show_quick_actions(ctx),
    _ => {}
})
```

Modifiers come from the finalising event, `Up` for `on_tap` / `on_double_tap` / `on_triple_tap`, the held `Down` for `on_long_press` (which recognises on a timer before any `Up`). The struct is `#[non_exhaustive]` so future fields don't break match patterns or constructors.

> **Coordinate space (framework invariant).** Every pointer / gesture position delivered to a handler, `on_tap` / `on_double_tap` / `on_triple_tap` / `on_long_press`, `on_drag` (`DragPhase`), and `on_pointer_event` (`PointerDown` / `Move` / `Up`), is in that handler's **widget-local** space (relative to the node's top-left, with any ancestor `Scale` / `Rotate` transform undone). The framework converts once at dispatch via `WidgetArena::local_pointer_position`; widgets must **not** subtract their own bounds origin. (A `content_transform` node such as `SceneView` is the one exception: it owns its view transform and receives positions in its parent-effective space.) The positions a handler is handed in window space, `Scroll::window_position`, `PointerCancel::window_position`, `ctx.coalesced()` and `ctx.pointer_position()`, convert into the same space with `ctx.to_local(p)`, the conversion the event's own position went through; outside a handler, `WidgetTree::window_to_local` does the same and `WidgetTree::local_to_window` is its inverse, which is how a test or a probe aims a press at a point inside a transformed widget. The drag-and-drop drop callbacks (`on_drop` / `on_drag_hover` / `on_drag_tick`) and the `context_menu` factory are dispatched on a separate path and likewise receive widget-local / window-local positions as documented at their own call sites.

### 3.1.2 Button-acceptance filter: default Primary, opt-in to more

Each of the four recognizers defaults to [`ButtonMask::PRIMARY`], left-click only. A right-click on a `Button`, `Checkbox`, `MenuItem`, etc. does **not** activate the widget; it can still open a context menu via `.context_menu(...)` or be handled directly via `on_pointer_event`. Multi-tap recognizers further require every tap in the sequence to use the same button, mixed-button sequences fail rather than spuriously firing.

To opt a handler into a wider button set, call the matching `accept_*_buttons(...)` knob:

```rust
Button::new(lit!("Action"))
    .accept_tap_buttons(ButtonMask::PRIMARY | ButtonMask::SECONDARY)
    .on_tap(|event, ctx| match event.button {
        PointerButton::Primary   => primary_action(ctx),
        PointerButton::Secondary => alt_action(ctx),
        _ => {}
    });
```

The mask belongs to the handler beside it. A node carries two handler sets, the widget's own (wired in its `build`) and the one a builder chain attaches, and they share one recognizer, which accepts the union of their masks; each set's handler then runs only for a button in its own mask. So in the example above a right click runs `alt_action` and does **not** also activate the button, and widening an application's `on_tap` on a `Slider` adds a secondary click without making the slider jump to it. A mask set where no handler of that gesture is attached beside it reaches the widget's own handler instead, unless that handler declared a mask of its own: `Button::new(..).accept_tap_buttons(ButtonMask::PRIMARY | ButtonMask::SECONDARY)`, with no `on_tap`, is how a right click activates the button itself.

`ButtonMask` exposes the obvious constants and bitwise operators; `ButtonMask::ALL` is the catch-everything shorthand and `accept_any_button()` on the recognizer types is the equivalent. The same family of knobs exists for double-tap (`accept_double_tap_buttons`), triple-tap (`accept_triple_tap_buttons`), and long-press (`accept_long_press_buttons`).

The `PointerButton` enum covers `Primary`, `Secondary`, `Middle`, plus `Back` and `Forward` (mouse 4 / 5). Platforms that don't surface the auxiliary buttons simply never emit them.

### 3.1.3 Other flag-like attachments

Plus a handful of flag-like attachments that don't take event-data closures:

| Flag | Purpose |
|---|---|
| `.focusable(true)` | Opt the node into tab order |
| `.focus_on_click(false)` | A click or tap that would focus the widget activates it without moving focus; a focusable widget inside it keeps its own setting; Tab, focus requests and assistive technology still focus it (see §6) |
| `.tab_index(n)` | Explicit tab index, **scoped to the nearest `FocusScope`** (see §6), `Some` sorts before unindexed, ascending |
| `.cursor(CursorIcon::Pointer)` | Cursor when pointer is over the widget |
| `.clips_children_on(true)` | Scissor clipping to bounds (ScrollArea, MaxSize). The `WidgetBuilder` trait spells it `clips_children_on` because `Widget::clips_children` is already the `&self` query; `HandlerSet` and `WidgetWithHandlers` also accept `.clips_children(true)` |
| `.context_menu(factory)` | Right-click overlay factory, see §3.1.4 |
| `.context_menu_contribution(f)` | A section added to the menu opened at or below the node, see §3.1.4 |
| `.context_menu_on_release()` | The menu waits for the secondary button to come up, so that it can also drag, see §3.1.4 |
| `.endless_drag()` | The edge of the screen does not stop a mouse drag on this node, see [below](#endless_drag-a-drag-past-the-edge-of-the-screen) |

`.cursor(..)` is a **declaration**, and the tree applies it on the
`PointerEnter` / `PointerLeave` pair alone, never on the moves in between. The
window's cursor otherwise moves only when a handler writes to it with
`ctx.set_cursor(..)`, which is an **override**: it outranks the declaration of
the node under the pointer, and it outlives its own dispatch. So a handler that
sets a cursor while the pointer is inside a node owns the cursor until the
pointer leaves that node.

That is the right default for a handler that decides once, and a trap for one
that re-decides on every move, a scene arbitrating a lightweight item's cursor
against the card underneath it, a chart's overlay marks, a terminal's link
layer. Such a handler reaches points where it has **no answer** while the
pointer is still inside the same node: no hover transition fires there, so
nothing re-applies the node's declaration, and going quiet leaves the handler's
last word standing. Saying `CursorIcon::Default` instead is worse, it silently
overwrites the node's declaration with a wrong answer, and from the preview pass
it does so *before* the node has even spoken.

`ctx.release_cursor()` is the third answer, and the one those handlers want: it
withdraws the override so the node's declaration applies again, the cursor
counterpart of returning `EventResponse::Ignored`. It restores exactly what the
`PointerEnter` walk resolved for the current hover chain (`Default` if that
chain declared none), so it cannot disagree with the mechanism it defers to, and
it is a no-op for a handler that never spoke. Call it unconditionally rather
than tracking whether you once set a cursor.

**Reading the cursor in a test.** Two accessors, and they answer different
questions:

| Reader | Answers | Moves when |
|---|---|---|
| `tree.current_cursor()` | The cursor the window would show now (what `teksilo-app` hands to the OS), including any handler override | The hover owner enters or leaves a node, or a handler calls `set_cursor` / `release_cursor`. Not on a move within one node, so it is stale if a node's `.cursor(..)` changes under a pointer that does not move. |
| `tree.declared_cursor(id)` | What node `id` itself declares, through `.cursor(..)` or `apply_self_handlers(HandlerSet::new().cursor(..))`, wherever the pointer is | The declaration changes (a rebuild). It never sees a handler override. |

`declared_cursor` is `None` for a node that declares nothing, which leaves the
cursor as it was on entry, and `Some(CursorIcon::Default)` for one that
declares the default cursor, which resets it. The automation `inspect_node` /
`layout_tree` tools report the declaration as `cursor`, and `query_pointers`
reports the current cursor (see [automation-mcp.md](automation-mcp.md)).

### 3.1.4 Context-menu factory: `Fn(Point, &mut EventContext) -> Option<Box<dyn Widget>>`

Context menus live at a different tier from the four tap-family hooks. Instead of a recognizer-driven callback, the framework wires a single **factory** that produces the menu widget on demand. Four things reach it, a secondary press, the `Shift+F10` / Menu chord, the AccessKit `ShowContextMenu` action, and a **hold** on a pointer that cannot hover (a finger has no secondary button; see [`touch_route`](../crates/teksilo-core/src/widget_tree/touch_route.rs)), and all four go through one `show_context_menu_for`, which walks up the parent chain looking for the nearest ancestor with a factory installed, calls it with the click position (window-local) plus a full `EventContext`, and:

- Mounts the returned widget as an `OverlayLayer::InTree` overlay anchored at the factory-owning widget, placed at the click position (for a coarse pointer, offset clear of the contact patch, `OverlayPlacement::at_pointer_for`).
- Dismisses pre-existing overlays first, except any overlay that *contains* the right-clicked widget, so a right-click inside a modal editor does not tear down the modal it lives in.
- Saves the previously-focused widget for restoration when the menu dismisses.
- Focuses the menu content so keyboard navigation works immediately.

```rust
.context_menu(|position, ctx| {
    // Use `position` to identify what was right-clicked (a row in a
    // list, a node in a tree, an item under a hit-test).
    let row = pick_row_at(position.y)?;
    // Use `ctx` to read window state, query app-state, send intents,
    // or update Signals before the menu mounts.
    ctx.send_intent(AppIntent::TelemetryRightClick { row_id: row.id });
    Some(Box::new(build_menu_for(row)))
})
```

**Only a pointer's `position` is a place the user chose.** The keyboard chord and the `ShowContextMenu` action carry no point, so the factory is handed an anchor at the centre of the widget the menu is about (for a data view, the row its `context_menu_key_target` nominates). `ctx.context_menu_trigger()` says which route asked: `ContextMenuTrigger::Pointer`, `Keyboard` or `Accessibility`. Act on the point (move a caret to it, pick what is under it) only for `Pointer`. The built-in text surfaces do exactly that, so Shift+F10 in a field leaves the caret and the selection where the user put them, and the menu's Paste writes there.

The factory is `Fn` (re-entrant) and called fresh on every right-click, the menu's enabled / disabled flags read live state at the moment it opens, so a "Paste" item correctly greys out when the clipboard becomes empty between two right-clicks.

**Returning `None` declines the click** and the framework continues walking up the parent chain to the next ancestor with a factory. This lets a widget conditionally suppress its own menu without uninstalling the factory:

```rust
.context_menu(|_, _| if disabled.get() { None } else { Some(build_menu()) })
```

**A menu and a drag on one button.** A secondary press opens the menu at once, before any drag. With `.context_menu_on_release()` the press goes its ordinary way instead, `on_drag` included, and the menu opens where the button comes up, if the press was a click: one that moved as far as a drag (even if it came back), that a gesture or a tap handler took, or that was cancelled opens none. Going up from the pressed widget, the first node with a menu or a section of one decides for the ones above it. The menu key, a held finger and a screen reader open the menu as they always do.

```rust
view.on_drag(orbit_or_pan)          // `DragPhase::Started` has the button
    .context_menu(menu)
    .context_menu_on_release()
```

**Contributions.** A node can add a *section* to the menu instead of a menu of its own, `.context_menu_contribution(|ctx| Some(section))`: a data view's row adds its Move rows this way. The walk up from the target asks each node's factory first; a node whose factory declines, or that has none, but carries a contribution claims the menu with that section alone (the closest claimer wins). Once a menu is claimed, the contributions on its owner and above it, up to and excluding the first focusable node above the owner (the data view, so a view nested in another view's row adds only its own section, and a contribution on the view itself is never merged into its rows' menus), are handed to the menu, innermost first, through `Widget::append_context_menu_section`. `MenuList` takes them: a section titled by its contributor becomes a submenu ("Move"), another goes in after a separator. A menu owned by a focusable control (a text field, a cell editor, a `ComboBox`, or a `SpinBox` / `DateEdit` / `TimeEdit` through the field its root stands for) gains no section: it is about that control, not about the row it sits in.

**Where the keyboard starts.** The Menu key and Shift+F10 start at the focused widget's `context_menu_key_target`, and the `ShowContextMenu` action at its target node's, followed transitively: a data view names its current row, the row names the delegate (or, in a table, the focused cell, whose wrapper names the cell delegate). So they reach the factory a right click on the row reaches, as long as it is on the widget the delegate returns: a factory on a deeper descendant (a label inside the row's stack) is reached by a right click and not by the keyboard.

If every factory on the chain returns `None`, no menu opens and the press falls through to normal dispatch (any intents or signal writes the factories queued are still applied; the intents start at the widget the menu was asked for, so every factory's widget is on their way to the root). The intents a factory sends when it returns a menu start at that factory's widget, and so do the menu's own rows': the menu is attached to that widget, and a walk from an overlay goes on from the widget it is attached to.

### 3.2 HandlerSet: handlers from inside `build()`

Attached handlers via `WidgetBuilder` methods only work on *child* widgets (`ctx.add(MinSize::new().on_tap(...))`). A composite widget that wants to install handlers on *itself* (typical for focusable containers that should swallow keyboard events) uses `HandlerSet` + `ctx.apply_self_handlers`:

```rust
fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
    let handlers = HandlerSet::new()
        .focusable(self.enabled)
        .cursor(CursorIcon::Pointer)
        .on_tap(move |_event, ctx| { /* ... */ })
        .on_key(move |event, ctx| {
            if let WidgetEvent::KeyDown { key: Key::Space, .. } = event {
                // handle activation
                return EventResponse::Handled;
            }
            EventResponse::Ignored
        });
    ctx.apply_self_handlers(handlers);
    // ... then add children ...
}
```

Multiple `apply_self_handlers` calls across a widget's `build()` chain merge onto the node via `EventHandlers::merge`; two `on_tap` closures both run. This lets a composite widget compose its own behavior with a base trait's contributed handlers.

### 3.3 Why attached handlers won

The `event()`-method vs attached-handlers tradeoff flipped once three things became clear:

- **Gesture auto-wiring.** When a widget attaches `on_tap`, the framework instantiates a `TapRecognizer` in the node's gesture arena on the fly. The widget author never touches the recognizer. Under the V1 model, every tappable widget had to declare the recognizer by hand.
- **Cheap composition.** Wrapping a widget inside a `MinSize` and also listening for taps on the outer wrapper used to require a second widget with a custom `event()` impl. Now it's `.child(content).on_tap(...)`, the `MinSize` doesn't need to know its parent wrote a tap handler, because the handler is on the *wrapper's* node, not inside `MinSize`.
- **Mutation without `RefCell<Option<State>>`.** V1's `event(&mut self, ...)` required `&mut` access to state built in `build(&self)`, forcing the `RefCell<Option<State<T>>>` pattern. Attached handlers close over `Signal<T>` clones, the signal itself is clone-friendly and internally cells its own storage, so the handler closure doesn't need `&mut self`.

## 4. Gesture recognizers: composition with backpressure

[`gesture.rs`](../crates/teksilo-core/src/gesture.rs) defines the recognizer state machines. Each is a pure, platform-free value type that consumes `RawPointerEvent::{Down, Move, Up, Cancel}` and emits `GestureResult::{Pending, Recognized(GestureEvent), Failed}`. Every raw event carries the [`PointerInfo`](../crates/teksilo-core/src/pointer.rs) that produced it and the [`EventTime`](../crates/teksilo-core/src/pointer.rs) the backend stamped it with.

Built-in recognizers (the four click-style ones default to `ButtonMask::PRIMARY`, call `.accept_buttons(...)` / `.accept_any_button()` to widen):

- `TapRecognizer`, fires on a down-up without movement past the tap-slop threshold. Down/Up button must match.
- `DoubleTapRecognizer`, two taps inside the profile's multi-tap window. Both taps must use the same button.
- `TripleTapRecognizer`, three. Same button across all three.
- `LongPressRecognizer`, pointer held past the profile's long-press hold. Modifiers are captured at `Down`.
- `DragRecognizer`, emits `DragStarted` once the pointer moves past the drag-start threshold, then `DragMoved` per move, then `DragEnded` on pointer-up.
- `SwipeRecognizer`, pointer moves fast enough to qualify as a swipe in one of four cardinal directions.

Three more recognizers exist and are **not** installed from a handler, because
none of them is one node's business:

- `PanRecognizer`, a scroll container's claim on a direct pointer's drag. The
  router installs it on the nodes whose [`PanClaim`](#43-touch-action-and-pan-claims)
  the frozen `TouchAction` permits; its product is a synthesised `Scroll` rather
  than a `GestureEvent`, so it never lives in an arena. §4.3.
- `TouchPinchRecognizer`, **one instance per window**, held by the router, fed
  every contact. A pinch is arbitrated by contact *count*, not by which widget
  each finger landed on, so it cannot be a per-node recognizer: an arena serves
  exactly one contact. It emits the same `PinchStarted` / `PinchChanged` /
  `PinchEnded` the OS trackpad path emits (`WidgetTree::dispatch_os_gesture`),
  to the same `on_pinch`, one ingress, so a widget that implements it gets a
  touchscreen for free. A trackpad pinch stays with the widget
  it began on, wherever its centre goes; one that widget can no longer take
  (hidden, disabled, behind a modal) is cancelled. Three or more contacts: the two **earliest** are used and the rest
  ignored, because rotation through three moving points is undefined; a contact
  leaving mid-pinch ends the gesture rather than promoting a spare, which would
  teleport the centre. One ingress carries one payload contract, stated on
  `GestureEvent::PinchChanged`: `scale` and `rotation` are **per-sample deltas**
  against the previous sample, and `rotation` is in **radians** (the platform
  layer converts the system's degrees at the seam). Fold each sample in,
  `zoom *= scale`, `rotation += rotation`, rather than assigning it; the
  gesture-start totals are separately available as
  `TouchPinchRecognizer::cumulative_scale` / `cumulative_rotation`.
- `PalmWatch`, the conservative fallback for a backend that cannot tell a palm
  from a finger, which is every one Teksilo ships (`BackendCaps::reports_palm` is
  false everywhere; a digitiser that *does* answer has its palms refused at the
  table, producing no event at all). It rejects a contact only when **both** hold
  for the contact's whole life: its reported patch is larger than
  `PALM_CONTACT_THRESHOLD` on either axis, and it never travelled past the
  profile's `tap_slop`. A palm that slides is not rejected, false-rejecting a
  deliberate drag from a large contact is worse than passing a stationary palm,
  and the verdict is read only on the release, so nothing is revoked while the
  user might still be using it.

### 4.1 GestureArena: cooperating and competing

When a widget attaches multiple gesture handlers (`on_tap` + `on_long_press`), both recognizers run in parallel on the same event stream via `GestureArena`. The arena's rules:

- Each recognizer sees every raw event until it returns `Recognized` or `Failed`.
- When one recognizes, competing recognizers are reset, `GestureRecognizer::resets_on_peer_recognition` defaults to `true`, winner-take-all (tap vs drag, long-press vs tap).
- Cooperative recognizers opt out by returning `false`: `DoubleTapRecognizer` and `TripleTapRecognizer` do, so a `DoubleTap` firing at click 2 does not wipe the triple-tap recognizer before click 3 arrives, and the two run to completion side-by-side.

Widget authors never touch the arena directly. Attaching handlers via `WidgetBuilder` or `HandlerSet` auto-wires the recognizers and the arena on the node.

### 4.1.1 `RecognizerContext`: where thresholds and time come from

A recognizer holds **no** thresholds and reads **no** clock. Both arrive per call, in a
[`RecognizerContext`](../crates/teksilo-core/src/gesture/config.rs):

```rust
pub struct RecognizerContext<'a> {
    pub now: EventTime,            // the tree's one input clock, never Instant::now()
    pub profile: GestureProfile,   // the tuning for *this* pointer's kind
    pub local_bounds: Rect,        // the owning node, origin at zero
    pub pointer: PointerInfo,      // who is pointing
    pub streak: &'a TapStreak,     // the node's tap count, see below
}
```

`profile` is `theme.input.profile(pointer.kind)`: the mouse column is byte-for-byte the
constants Teksilo shipped before the touch programme (5 dp tap and drag slop, 10 dp
multi-tap slop, 500 ms long press, 200 dp/s and 30 dp for a swipe), so a mouse behaves
as it did. The one exception is the multi-tap window, the double-click time: 400 ms on
a tree with no application layer, and the desktop's own double-click time in an
application window (see `WidgetTree::set_desktop_double_click_interval`). A finger reads the touch column instead,
18 dp of slop, 40 dp of multi-tap slop, without any recognizer knowing that a finger
exists. Retuning `Theme::input` retunes every recognizer live, because the context is
rebuilt per dispatch rather than captured.

The builder overrides (`TapRecognizer::max_distance`, `DragRecognizer::threshold`,
`LongPressRecognizer::min_duration`, `DoubleTapRecognizer::max_interval`, …) still work
and still win over the profile. They are the exception, not the road: a widget that pins
a threshold pins it for every pointer kind.

`now` is an [`EventTime`](../crates/teksilo-core/src/pointer.rs), a duration since the
tree epoch, produced by the tree's one `InputClock`. A test installs a `ManualClock` and
a long press, a double-tap window or a fling resolves exactly when the test says, with no
sleeping. `Instant::now()` is banned from the gesture layer outside its own test blocks,
and a source scan (`no_wall_clock_in_gestures`) fails the build if it reappears.

### 4.1.2 `GestureArenaSet`: one arena per contact

A `GestureArena` follows **one** press. That was enough while the only pointer was a
mouse; a touchscreen delivers two presses that overlap in time and each needs its own
recognizer state. So a node carries a
[`GestureArenaSet`](../crates/teksilo-core/src/gesture/arena_set.rs): the recognizer
*list* decided once when its handlers are read (as `GestureProto` factories), one arena
instantiated lazily per live `PointerId`, and the node's `TapStreak`.

A contact stops being followed the moment it lifts or is cancelled, touch ids are minted
per press, so a set that kept them would grow without bound.

### 4.1.3 `TapStreak`: the tap count lives on the node

Counting taps used to live inside `DoubleTapRecognizer` and `TripleTapRecognizer`. It
cannot stay there: on a touchscreen the second tap of a double tap is a **different**
`PointerId`, a different contact, a different arena, so tap one's count would be
destroyed before tap two arrived, and touch double-tap would be structurally impossible.

The count therefore lives on the node, in a `TapStreak` that outlives every contact. The
arena set advances it once per qualifying release, *before* the recognizers see the
event; the recognizers only read `cx.streak.count()` and fire at two and three.

**Continuation rule.** A tap continues the streak when **all** of these hold, and starts a
new streak (count 1) otherwise:

1. it landed on the same node, true by construction, the streak *is* the node's;
2. it used the same button as the previous tap;
3. `now - last_up <= profile.multi_tap_interval`;
4. `distance(press point, last_position) <= profile.multi_tap_slop`;
5. no other gesture completed on the node in between, a drag, a swipe or a long press
   finishing resets the streak.

Condition 4 measures press to press. (The pre-P06 recognizers measured release to
release; the two differ only by the within-tap travel, which is itself bounded by the tap
slop.) A release that strayed further than `multi_tap_slop` from its own press does not
count as a tap at all: it neither advances the streak nor breaks it, which is what lets
"tap, press-and-scrub-and-release, tap" still read as a double tap. A streak of three
restarts at one, so a long burst keeps producing alternating double and triple taps.

An explicit `max_interval` / `max_distance` on a multi-tap recognizer can only ever
**narrow** the window, the streak is shared by every recognizer on the node and uses the
profile.

**A rebuild of the node keeps the streak.** The arena set lives in the node's own handler
bucket, which a rebuild resets, but its streak is carried over and seeds the arena set the
next press installs. So a double or triple click is recognized even when the widget rebuilds
between the clicks, for example a data-view row that the first click selects. Two cases do
not carry it: a rebuild during which a contact is live (that contact's release finds no
arena, so carrying the earlier count could turn a later single tap into a double one), and a
new build that wires no gesture recognizer at all. The node's destruction drops it with the
node. A carried streak that has gone stale invalidates itself through the continuation rule
above.

### 4.1.4 The two cancels

`GestureArenaSet` revokes in two grains, and the distinction is load-bearing:

- **`cancel(pointer)`**, terminal for that contact. Every recognizer it was feeding is
  cancelled, the contact stops being followed, and the node's streak is broken. This is
  what the system-level revocations raise: the window lost focus, a modal opened over the
  interaction, the OS took the pointer (`CancelReason::{WindowDeactivated, ModalOpened,
  Platform, …}`). A drag that was running ends with `DragPhase::Cancelled`, and the
  widget's `.on_pointer_cancel(..)` follows, also for a press that had not become a
  drag. A widget disabled while it holds the pointer hears both too, in place of the
  `Ended` and the `PointerUp` it will not get (`CancelReason::Deactivated`).
- **`cancel_taps(pointer)`**, kills only the *tap family* (tap, double tap, triple tap,
  long press) and leaves everything else running. A drag the same press started keeps
  reporting.

The second is what WCAG 2.2 SC 2.5.2 ("Pointer Cancellation") needs: sliding a finger off
a control must abort its **activation** without aborting the **drag** the same press is
driving. Recognizers declare which family they are in via
`GestureRecognizer::tap_family`.

`Cancelled` stands in the place of `Ended`, at the last position the pointer reported:
a handler that waits for `Ended` to commit has nothing to undo, and one that commits as
it goes undoes it there. `PinchPhase` has the same arm. A drag whose handler called
`start_drag` is a drag and drop from then on: `on_drag` hears no further phase, and
`.on_drag_ended(..)` tells how it ends. Both enums are `#[non_exhaustive]`.

### 4.1.5 Multi-contact policy

```rust
pub enum MultiContact { First, All }   // default: First
```

Declared per node with `.multi_contact(..)` on `HandlerSet`, `WidgetWithHandlers` or the
`WidgetBuilder` trait. Under `First`, the default, and what every widget written before
the touch programme assumes, a node serves its first contact and an **extra** contact is
*terminated at that node*: not delivered to it, and not bubbled to an ancestor either.

That last half is the point, and its scope is exactly the arena. Two fingers landing on
one button fire **one** tap: the second contact never gets the button's press and never
reaches an ancestor's arena to complete a tap there instead
(`two_fingers_on_one_button_fire_one_tap`).

What it does **not** do is silence the second contact. Capture, arbitration and press
ownership are per pointer, so the refused contact still opens a `PointerSequence` of its
own, still enrols an enclosing pan claimant, and still wins it at `pan_slop`, a second
finger inside a scroll area scrolls it, while the first goes on holding the button
(`a_second_finger_on_a_button_in_a_scroller_pans_the_scroller`). That is what the
platforms do, and it is not what reading `First` as "the extra contact is ignored" would
predict. Both tests are in `crates/teksilo-core/tests/it/arbitration_matrix.rs`.

`All` opts a genuine multi-touch surface (a pinch-zoom canvas, a piano keyboard) into
per-contact arenas.

### 4.2 The pointer sequence: cross-widget arbitration

The `GestureArena` is **per-widget**; there is no cross-widget arena. That
leaves a gap: a descendant's `on_tap` installs a `TapRecognizer` that
**captures** the pointer on `PointerDown`, which would otherwise route every
following `PointerMove`/`PointerUp` to the descendant alone, so an *ancestor*
that wants to start a drag (a `SceneView` behind tappable cards, a draggable
container wrapping tappable rows) would never see the move and could never
begin its drag. A scroll container, a widget driving its whole interaction
from an explicit `capture_pointer()`, and a wrapper claiming a press from the
preview pass all have the same problem, and the same right to compete for it.

The framework closes all of that with **one arbitration object per live
pointer**: a [`PointerSequence`](../crates/teksilo-core/src/gesture/sequence.rs),
stored on that pointer's entry in the `PointerTable`, carrying the frozen hit
path, the frozen `TouchAction`, every enrolled competitor, and the winner once
one is decided.

```rust
pub struct PointerSequence {
    pointer: PointerInfo,
    path: Vec<WidgetId>,              // frozen at press, target -> root
    touch_action: TouchAction,        // frozen at press
    dead_zone_boundary: Option<WidgetId>,
    members: Vec<SequenceMember>,     // innermost first
    winner: Option<WidgetId>,
    capture: Option<WidgetId>,
    press_origin: Point,
    last_position: Point,
    started_at: EventTime,
    pressed_owner: Option<WidgetId>,
    // …plus per-press bookkeeping: `terminating`, `taps_cancelled`, and the
    // `drag_activation_overrides` `set_drag_activation` stashes.
}

pub struct SequenceMember {
    pub id: WidgetId,
    pub role: MemberRole,             // Gesture | Pan(PanClaim) | RawDrag | RawPreview
    pub eligible_at: Option<EventTime>,
    pub state: MemberState,           // Possible | Held | Rejected | Won
    // …plus the self-drag half of a dual-role node, see below.
}
```

Read it with `WidgetTree::sequence_members(PointerId)` and
`WidgetTree::sequence_winner(PointerId)`.

#### One node, one member: and the node that wants two roles

A node holds exactly **one** `SequenceMember`. `decide`, `reject` and `hold` are
all keyed on that, and `enrol` refuses a second.

Some nodes genuinely want two roles. A `SceneView` with selection or magnetism
on declares a `PanClaim` *and* carries `on_drag` on the same `HandlerSet`,
because its surface is both the camera and the marquee. Step 3 below enrols it
as the pan claimant **before any handler runs**, so when the enrolment walk later
reaches its drag, the slot is taken: `enrol` (for a node that took the press)
and `enrol_drag` (for one reached as an ancestor) both refuse, and its
`DragActivation` is never consulted. Its `DragRecognizer` then runs through the
ordinary capture dispatch, which *precedes* the arbitration walk, and latches at
`drag_slop`, half the travel the claim needs at `pan_slop`. A surface shaped
like that cannot pan under a finger at all.

`PointerSequence::defer_own_drag` is the second half's door. Rather than enrol
the node twice, it attaches the drag's activation to the member the node already
has:

```rust
pub(crate) has_own_drag: bool,                    // this member's node also owns on_drag
pub(crate) own_drag_eligible_at: Option<EventTime>,  // when its recognizers may run
pub(crate) own_drag_withdrawn: bool,                 // …or never again this press
```

The member goes on competing as a pan at `pan_slop`, while the node's own
recognizers are silenced until `resolve_activation` allows them, so `Auto` on a
direct pointer with an eligible pan means a hold, exactly as it does for any
other deferred drag. Whichever half ripens first takes the other out: a won pan
calls `withdraw_own_drag` (so a deferral ripening mid-pan cannot start a grab
under a scrolling finger) and a recognized self-drag calls `promote_own_drag`,
flipping the member's reported role to `Gesture` so `sequence_members` names the
half that actually won.

**The deferral is a hold, not a timer.** A press that has already travelled past
`long_press_slop` when the deadline arrives was never a hold, so
`tick_sequence_timers` withdraws its self-drag instead of arming it, the rule
`LongPressRecognizer` applies to itself, which fails on the first move past that
slop rather than waiting for its own timer. Without it a slow, deliberate pan
arms the grab simply by outlasting the clock: 18 dp at 400 ms and 30 dp at 600 ms
would start a marquee and kill the pan for the rest of the press, so the surface
would pan only for a *fast* finger. `TapBoundary` stays beside it as the second
positional rule and is not redundant, a radius bites on a surface the finger
never leaves, the node's own rect bites on a small node it slides off without
travelling far. Both apply only while the self-drag is still unripe: once the
hold has been served, travel is the grab doing its job.

**The hold it spends is spent on one node.** `has_deferred_grab_for(id)` is keyed
on a node, and `long_press_is_a_grab` reads it that way, so a deferred grab on a
container is *not* a declaration that everything inside it has given up its own
hold. Read sequence-wide it was: a `SceneView` with selection on took the touch
long press and the touch context menu away from every heavyweight widget placed
in it, and a drag-capable ancestor inside a scroller did the same to every
control beneath it. A finger has no secondary button, so the hold is the only
route those controls have to a context menu. `arm_touch_route` asks over the span
the route actually spends, the press target up to and including the node whose
affordance the hold would open, so the node arming a grab still cannot also open
its own menu, while a descendant's own menu is untouched. The subtree-wide claim
has one door and it is explicit: `LongPressRole::DragHandle`.

**Neither door is open to a mouse.** `defer_own_drag` refuses anything but a live
`Pan` member, and a mouse enrols none, so a dual-role node is enrolled by the
ordinary `Gesture` path and latches at the 5.0 dp it always did. The explicit
door is closed the same way, but by a gate rather than by construction:
`long_press_is_a_grab` walks the `DragHandle` ancestors only for a **direct**
pointer, because the declaration means *the hold is this node's drag-start
route* and a hold is that only where a drag waits for one. A mouse starts its
drag by moving while pressed, spends no hold, and therefore keeps it: a control
inside a `DragHandle` subtree still hears its own `on_long_press` under a mouse.
Without that gate, chaining `data_views::row_grab_surface`, which is what
`.reorderable(true)` and `.exportable(..)` do, deleted an application's
`on_long_press` on every data-view row under the mouse. The five `scene
view with its own claim` rows in the matrix below pin both halves;
`crates/teksilo-core/tests/it/dual_role_arbitration.rs` pins the timing and scoping
rules above.

One `on_drag` can also *mean* several things, a marquee, an item grab, a magnet
port, and which one a press is cannot be known until the press has been
hit-tested. `EventContext::set_drag_activation`, called from a press handler,
overrides the node's declared activation **for that press alone**. It is stashed
on the `PointerSequence`, not written back onto the node, because
`on_pointer_event` previews root-first over every strict ancestor of the target:
a node that answers there also answers for presses an interactive descendant
owns, and a node write would outlive the press that chose it.

#### The ordered decision procedure

**At press**, the router hit-tests to a target and then, in order:

1. Freezes the hit path (target → root) and the effective `TouchAction`
   (`effective_touch_action`, the root-to-target intersection). Both are frozen
   for the life of the press: a rebuild mid-gesture cannot change who was
   competing, and `EventContext::touch_action()` reports the frozen value from
   inside every handler.
2. Records the **innermost `gesture_dead_zone`** node on that path as the
   enrolment boundary. Nothing at or above it may be enrolled, for a mouse
   exactly as for a finger.
3. Enrols the **pan claimants** on the path (`pan_candidates`), innermost
   first. Only for a direct pointer, only where the claim's device mask admits
   it, and only on an axis the frozen `TouchAction` still permits.

**Then**, in this order:

4. **The raw-preview pass runs FIRST and keeps its ROOT-FIRST order.** The
   first ancestor whose `on_pointer_event` answers `Handled` claims the press
   as a `RawPreview` winner. This order is load-bearing, `rich_text/mouse.rs`
   relies on an outer wrapper seeing a press before an inner one, so
   previewers are deliberately *not* folded into the innermost-first member
   order.
5. **An explicit `capture_pointer()` from an undecided sequence is an
   arbitration act**, not plumbing: the caller is enrolled as a `RawDrag`
   member, and for a precise pointer with no eligible pan competitor the
   sequence is decided there and then. Three shipped widgets drive their whole
   interaction this way, the splitter handle, the dock resize handle and the
   table column grip all answer `Ignored` from `on_pointer_event`, capture, and
   work from `PointerMove` with no recognizer at all. The framework's own
   captures (the gesture arena's Down..Up window, the drag pipeline's) go
   through a private implicit door and stake no claim.
6. Direct pointers take an implicit capture on the bubble target; mouse capture
   stays explicit, exactly as before.
7. **On move while undecided: timers before positional thresholds**, then
   members innermost-first.
   - a `RawDrag` member wins past the sequence's latch slop;
   - a `Gesture` member wins when its own recognizer recognizes, for a mouse,
     at `drag_slop`;
   - a `Pan` member wins only on an axis the frozen `TouchAction` permits and
     only past `pan_slop`, and a diagonal tie resolves by dominant axis then
     innermost;
   - a member with `DragActivation::AfterLongPress` cannot win before its timer
     and **self-rejects** the instant the press leaves the tap boundary;
   - a **dual-role** `Pan` member, one whose node also owns `on_drag`, is
     evaluated here only as the pan it is enrolled as; its own recognizers are
     driven by the ordinary move bubble and gated there by the same deferral.
     While that self-drag is still unripe it withdraws on **either** positional
     rule, travel past `long_press_slop`, which is what makes the deferral a
     hold rather than a timer, or leaving the tap boundary, the way a deferred
     member self-rejects, and it withdraws for good once the pan wins;
   - `slop_precise` applies **only** to a direct pointer under a frozen
     `TouchAction::NONE`. A precise pointer always uses `profile.drag_slop`.
   A **`Gesture`** member that took the press (the `pressed_owner`) is driven
   by the ordinary capture route and **stops the walk**: nothing above the
   innermost drag may win, which is the pre-existing "the innermost drag owns
   the gesture" rule. A `RawDrag` and a `Pan` member of that same node are
   exempt, because this walk is the only place either is ever evaluated, so
   stopping there would leave a scroll container that also owns the press
   arena, which is every text surface, unable ever to pan itself. A
   `RawPreview` stops the walk with the `Gesture`, and never reaches it in
   practice: a preview claim decides the sequence as it is enrolled, and a
   decided sequence yields no candidates.
8. **On up**: the release sweep. Every member still following the press is fed
   the terminating `Up` so its recognizer clears the origin it recorded, which
   is what stops an ancestor `DragRecognizer` from staying armed and starting a
   phantom drag on the next *hover* move, and the pressed owner's own arena
   resolves its tap through the normal capture dispatch. The tap belongs to the
   pressed owner alone: each member's **tap family** is revoked before it is
   fed, or a member that also taps (an accordion header that is a dock's drag
   handle) would fire its tap beside the owner's.

A member that loses keeps its handlers and loses only its **recognizers**: the
router silences the arena of a rejected member, of every non-winner once a
winner exists, of a peer while another member is holding, and of a member whose
deferral timer has not yet elapsed. Losing an arbitration is not the same as
being removed from the tree.

#### Why the mouse is unchanged

`GestureProfile::pan_slop` is `None` for a mouse and `PanClaim::devices`
defaults to direct pointers, so **no pan member is ever eligible for a mouse**.
Every mouse sequence is therefore decided at press (an explicit capture, a
preview claim) or arbitrated exactly as the old drag-observer mechanism
arbitrated it: ancestors innermost-first, each latching at its own `drag_slop`,
which on the mouse profile is the 5.0 dp it has always been. On touch the same
widget defers by `drag_slop` (18) and still beats a scroller, because
`pan_slop` (36) is larger.

Two consequences worth knowing, unchanged from before:

- A widget with its **own** `on_drag` (a slider, a DnD row) is untouched, it
  is the innermost member and stops the walk, so only *pure-tap* descendants
  inside a draggable ancestor change behaviour.
- A quick press-release on a card is still a **tap**; only a press-and-drag
  escalates to the ancestor. That is what makes "drag from on top of a
  select-only scene card starts a marquee, click selects it" work (see
  [teksilo-scene.md](teksilo-scene.md) "Drag mode").

#### `TapBoundary`: one predicate, three consumers

Where a press stops being a tap is decided once, by
`TapBoundary::for_pointer(&pointer, &profile)`:

| Pointer | Boundary |
| --- | --- |
| Precise (mouse, pen) | `Radius(profile.tap_slop)`, 5 dp for a mouse, exactly as before. |
| Coarse (finger) | `Bounds`, the pressed node's own rect. |

A finger's reported centre wanders several device pixels while resting on the
control it is pressing, so `tap_slop` must **not** independently cancel a coarse
tap that never left its target. The same predicate is (a) what `TapRecognizer`
fails on, (b) what the router uses to fire `GestureArenaSet::cancel_taps`, once
per press, when the pointer slides off, and (c) what clears the framework's
press visual (`update_press`), restoring it if the pointer comes back inside. WCAG 2.2 SC 2.5.2's "slide off to abort" is exactly rule (b): the
activation is abandoned, and a drag the same press started is not.

There is a fourth trigger for `cancel_taps`, and it exists because `Bounds` has
no answer for a surface that fills the window. **A pan claimant that wins its
sequence has its own tap family revoked**, at the same `cancel_taps` grain. A pan
that won *is* the press; leaving its `TapRecognizer` armed fires the claimant's
`on_tap` on the release as well, and on a viewport-filling claimant the slide-off
rule above never revokes it, the finger never leaves the node's rect. The
winner is not cancelled: it lost nothing, so it receives no `PointerCancel`, and
a drag the same press is driving is untouched.

#### Handler-side arbitration API

| Call | Meaning |
| --- | --- |
| `ctx.claim_gesture()` | This node owns the press; every peer is cancelled. |
| `ctx.reject_gesture()` | This node withdraws; its peers carry on. |
| `ctx.hold_gesture()` | Defer this node's own answer, **no peer may win while it holds**, on the sample path and on the gesture timer alike. The silence is not a queue: a peer's gesture that ripens inside the hold is *dropped*, and the release does not deliver it late. Auto-releases at `profile.max_hold` (250 ms in every shipped profile). For an *application* recognizer awaiting an answer it does not have yet; the framework never holds. |
| `ctx.release_gesture()` | End the hold. |
| `ctx.owns_pointer()` | Whether this node still holds the pointer's capture. A widget driving an interaction from `PointerMove` should gate on it: capture is an arbitration act, so a widget that lost the press must stop driving even though its own state says it started one. |
| `ctx.set_drag_activation(a)` | From a **press** handler: choose when this node's own drag may begin, for this press alone, overriding the build-time `.drag_activation(..)`. For a node whose single `on_drag` means several things, a marquee, an item grab, a magnet port, because the answer depends on what the press landed on and the press handler has already hit-tested. Stashed on the sequence, so it dies with the press. Inert anywhere but a press handler. |

#### `endless_drag`: a drag past the edge of the screen

```rust
view.on_drag(orbit).endless_drag()
```

Once a mouse drag has started on such a node, the system pointer is hidden and held,
and the movements of the mouse go on reaching `on_drag`: a 3D view turns as many
times as the hand wants. The phases are those of any drag. Only the positions
differ: they go past the node, the window and the screen. Use the movement
(`delta`, or the distance from the first position), and do not look for what is under
the position: a handler that highlights what the pointer is on waits for the
buttons to be up (`pointer.buttons`), and one that zooms where the pointer is takes the
middle when that is outside. Nothing else in the window is hovered meanwhile, and no
other button is heard. A handler that starts a drag and drop gets the pointer
back, since the user aims with it.

Everything that ends the drag gives the pointer back where the button went down: the
release, a cancel, the window losing the focus, the node leaving the tree, a
menu or a dialog opening. Escape also cancels a drag on such a node, held or
not. As for any drag, `on_drag` is then told `DragPhase::Cancelled`.

It is an ordinary drag for a finger, a pen and a synthetic pointer, which have
nothing to hold, and where the system refuses. Each system holds the pointer its
own way (`teksilo-platform`'s `pointer_hold`):

- Wayland and Windows give the movement without the acceleration of the
  pointer, so a drag may go a little less far than the pointer would;
- a tablet, or the mouse of a virtual machine, that gives positions to Windows
  stops at the edge of its own range;
- on macOS, when the window lost the focus during the drag, the pointer comes
  back a few points from where it was pressed.

The event loop asks through `WindowOps::hold_pointer`, which answers `false` by default. A
headless test gives a tree its own `WindowOps` to say `true`.

#### `gesture_dead_zone` stays itself

`.gesture_dead_zone(true)` (and the [`DeadZone`](../crates/teksilo-widgets-base/src/primitives/dead_zone.rs)
wrapper) marks a subtree whose presses may not enrol any ancestor as a
`Gesture`, `Pan` or `RawDrag` member, kind-independently.

It is **not** sugar for `.touch_action(TouchAction::NONE)`. A mouse ignores
touch actions entirely, so the substitution would delete the mouse behaviour
the flag exists for; and on a direct pointer it would drop the latch to
`slop_precise` and turn the dead zone's own regression, "a jittery click on a
header button must not drag the panel", into a 2 px hair trigger.

`DeadZone` also installs a no-op `on_tap` / `on_drag` pair. That is **not**
redundant with the boundary and is deliberately kept: the flag governs
*enrolment*, and a press landing on the wrapper's own bare area (a gap between
the controls it wraps) needs something to take the press so it never reaches
the ancestor's recognizer at all. The absorbing `on_tap` is what gives the
wrapper an arena, which stops the bubble; the boundary is what stops the
ancestors from competing anyway.

#### `sequence_members` in tests

The observable form of the arbitration, and the successor to the deleted
`armed_drag_observers()`:

```rust
tree.pointer_down_button(button_center, PointerButton::Primary);
assert!(
    tree.sequence_members(PointerId::MOUSE).is_empty(),
    "a dead zone blocks the draggable ancestor from competing",
);
```

#### The arbitration matrix

`crates/teksilo-core/tests/it/arbitration_matrix.rs` is the whole decision
procedure written out as a table: pointer kind × frozen `TouchAction` × member
set × movement vector → the named winner and each loser's exact cancel. The
table below **is** that file's fixtures, `the_documented_table_matches_the_fixtures`
fails if the two drift, and prints the replacement.

<!-- BEGIN GENERATED ARBITRATION MATRIX -->
<!-- Generated by crates/teksilo-core/tests/it/arbitration_matrix.rs. Do not edit by hand: `the_documented_table_matches_the_fixtures` fails when the two drift, and `TEKSILO_BLESS=1 cargo test -p teksilo-core --test it arbitration_matrix::` rewrites this region. -->

Each row is a **core-only fixture** reproducing the named widget's arbitration shape — the handlers it installs, the claims it declares and the capture it takes — not the widget itself, which lives in a crate `teksilo-core` cannot depend on. A row's *claimant* is the enclosing scroller the real shape would sit in, written out, except where the named widget declares one itself. So read a row as *what the framework does with this shape*.

| Scenario | Pointer | Frozen | Members at press (innermost first) | Movement → winner | Losers cancelled | What it pins |
| --- | --- | --- | --- | --- | --- | --- |
| list row | mouse | `AUTO` | `row` Gesture/Possible | (+0, +4) → —; (+0, +5) → `row` | — | a mouse never enrols a pan claimant, so the row's own drag is the only competitor and it latches at 5 dp. Three redundant gates enforce the no-enrolment half — `begin_sequence`'s is_direct guard, PanClaim::devices' DIRECT default and the mouse profile's absent pan_slop — and no single deletion reddens it: removing the is_direct guard moves nothing in teksilo-core at all, and removing the DIRECT default moves only the pen rows. It covers the rule, not any one implementation of it; see the header for which of the three have been mutated |
| list row | touch | `AUTO` | `row` Gesture/Possible, `scroller` Pan/Possible | (+0, +17) → —; (+0, +19) → `row` | `scroller` PeerClaimed | the reorder wins at drag_slop (18) before the scroller's pan_slop (36) is reached, and the claimant is told |
| slider thumb | touch | `NONE` | `slider` Gesture/Possible | (+0, +17) → —; (+0, +19) → `slider` | — | TouchAction::NONE keeps the enclosing claimant out of the member list entirely — there is no loser to cancel. Two independent gates enforce it (`pan_candidates`' axis filter and `PointerSequence::pan_is_eligible`'s), so this row goes red only when *both* are removed: it covers the rule, not either implementation of it |
| text selection | mouse | `PAN_Y` | — | (+0, +20) → —; (+0, +60) → — | — | a mouse selection is owned by the capture, not by the arbitration: no competitor is ever enrolled. Redundant gates enforce that — `begin_sequence`'s is_direct guard, PanClaim::devices' DIRECT default and the mouse profile's absent pan_slop — so the row covers the *rule*. The row on which a device set and a profile's pan_slop are each singly observable is `text selection · pen`, on a pointer those two gates admit |
| text selection | touch | `PAN_Y` | `scroller` Pan/Possible | (+0, +20) → —; (+0, +40) → `scroller` | — | a frozen PAN_Y admits the claim it agrees with: the pan wins at 36 dp and the editor — the captor, but not a member — is never cancelled |
| text selection | pen | `PAN_Y` | `scroller` Pan/Possible | (+0, +6) → —; (+0, +9) → `scroller` | — | what this row alone asserts is the **enrolment** — that a pen puts the claimant in the member list at all, which PanClaim::devices' DIRECT default decides — and the threshold it then pans at, bracketed by the two steps: past 6 dp and by 9, i.e. GestureProfile::PEN's own pan_slop and not a finger's 36. Either gate reddens it, identically — it says a gate moved, not which — and it is not the sole witness to either: the `column grip · pen` row and `a_pen_loses_an_explicit_capture_to_a_drag_capable_ancestor` read the same two through the DragActivation they resolve on the capture-versus-ancestor path, and neither asserts this row's threshold |
| scene marquee | mouse | `AUTO` | `container` Gesture/Possible | (+4, +0) → —; (+5, +0) → `container` | — | the marquee reaches through the tapped card's capture and latches at 5 dp; the card is not a member, so it is not cancelled. Nothing above it claims a pan, so — unlike the other mouse rows — the empty pan half is the fixture's doing, not the mouse's |
| scene marquee | touch | `AUTO` | `container` Gesture/Possible | (+17, +0) → —; (+19, +0) → `container` | — | with no pan claimant above it, DragActivation::Auto resolves to Immediate and the marquee latches at drag_slop |
| scene marquee in a scroller | touch | `AUTO` | `container` Gesture/Possible, `scroller` Pan/Possible | (+0, +20) → —; (+0, +37) → `scroller` | `container` PeerClaimed | an eligible pan defers the marquee to AfterLongPress, so it cannot win at 19 dp the way the unscrolled marquee does; the pan takes the press at 36 and cancels it |
| scene marquee in a scroller, press at the edge | touch | `AUTO` | `container` Gesture/Possible, `scroller` Pan/Possible | (+0, +20) → —; (+0, +37) → `scroller` | — | a coarse pointer's tap boundary is the member's own bounds, not a slop radius: 20 dp off a press near the edge leaves them, the deferred marquee withdraws itself, and a member that withdrew is never cancelled |
| scene view with its own claim | mouse | `AUTO` | `view` Gesture/Possible | (+0, +4) → —; (+0, +6) → `view` | — | the mouse cannot reach the dual-role arm at all: it enrols no pan member, so the node's own drag takes the slot by the ordinary `enrol` and latches at 5 dp. `defer_own_drag` refuses anything but a live Pan member, which is what makes that a structural guarantee rather than an observation |
| scene view with its own claim | touch | `AUTO` | `view` Pan/Possible | (+0, +20) → —; (+0, +37) → `view` | — | one node, one member — enrolled as the Pan claim `begin_sequence` put there before any handler ran. Its own drag gets a say through `defer_own_drag`, which resolves Auto against that claim to AfterLongPress: so 20 dp latches nothing and the pan takes the press at 36. Before that arm existed the drag latched at 18 and this surface could not pan under a finger at all |
| scene view with its own claim | pen | `AUTO` | `view` Pan/Possible | (+0, +4) → —; (+0, +9) → `view` | — | a pen is precise but *direct*, so `resolve_activation` defers its drag too and it pans at PEN's own pan_slop (8) rather than marqueeing at its drag_slop (2). Consistent with `column grip · pen`, and the lever for a surface that wants otherwise is `EventContext::set_drag_activation` per press, not a pointer-kind clause in the resolution |
| scene view with its own claim, over a widget item | touch | `AUTO` | `view` Pan/Possible | (+0, +20) → —; (+0, +37) → `view` | — | the second door to the same refusal: the captor is the item, so the view is reached by the ancestor walk, whose `enrol_drag` opens with the same `enrol`. Same answer — the pan at 36 — but reached through the branch a heavyweight scene item's press goes through |
| scene view with its own claim, over a widget item | mouse | `AUTO` | `view` Gesture/Possible | (+0, +4) → —; (+0, +6) → `view` | — | and the mouse is unreachable at that door too: with no pan member the ancestor walk's `enrol_drag` succeeds, so the view is an ordinary Gesture ancestor latching at 5 dp — the `scene marquee` rows' behaviour, on a node that also declares a claim |
| drag region | mouse | `AUTO` | `region` Gesture/Possible | (+4, +0) → —; (+5, +0) → `region` | — | the window move starts from DragPhase::Started, never from the press: an implicit arena capture decides nothing |
| drag region | touch | `AUTO` | `region` Gesture/Possible | (+17, +0) → —; (+19, +0) → `region` | — | same rule for a finger, at the finger's slop |
| tab strip vs tab drag | mouse | `AUTO` | `tab` Gesture/Possible | (+4, +0) → —; (+5, +0) → `tab` | — | the horizontal twin of the list row: the tab's own drag is the only mouse competitor, and the same three redundant gates keep the strip's claim out — the rule, not one implementation of it |
| tab strip vs tab drag | touch | `AUTO` | `tab` Gesture/Possible, `strip` Pan/Possible | (+17, +0) → —; (+19, +0) → `tab` | `strip` PeerClaimed | dragging a tab beats scrolling the strip on the same axis, for the same reason a reorder beats a list scroll |
| column grip | mouse | `AUTO` | `grip` RawDrag/Won, `ancestor` Gesture/Rejected | (+4, +0) → `grip`; (+40, +0) → `grip` | — | an explicit capture by an *indirect* pointer decides at the press; the ancestor is enrolled already-rejected and so is never cancelled. The strip's claim is absent for the same three redundant gates the other mouse rows name |
| column grip | touch | `AUTO` | `grip` RawDrag/Possible, `strip` Pan/Possible, `ancestor` Gesture/Possible | (+17, +0) → —; (+19, +0) → `grip` | `strip` PeerClaimed, `ancestor` PeerClaimed | a contact's explicit capture does not decide at the press: the grip latches at latch_slop, which under AUTO is 18, and both live competitors are told |
| column grip declaring NONE | touch | `NONE` | `grip` RawDrag/Possible, `ancestor` Gesture/Possible | (+1, +0) → —; (+3, +0) → `grip` | `ancestor` PeerClaimed | under a frozen NONE a direct pointer's RawDrag drops to the jitter floor (2 dp) — the only production reader of PointerSequence::latch_slop's precise branch |
| column grip | pen | `AUTO` | `grip` RawDrag/Possible, `strip` Pan/Possible, `ancestor` Gesture/Possible | (+1, +0) → —; (+3, +0) → `grip` | `strip` PeerClaimed | a pen is precise but *direct*, so the press-time decision does not fire and the grip latches on travel instead; the eligible pan defers the ancestor, which both leaves the grip room to latch and withdraws the ancestor — unannounced — as the press leaves its 2 dp tap boundary |
| column grip declaring NONE | pen | `NONE` | `grip` RawDrag/Possible, `ancestor` Gesture/Possible | (+1, +0) → —; (+3, +0) → `ancestor` | `grip` PeerClaimed | **recorded defect, not a rule.** NONE removes the pan competitor and so re-resolves the ancestor from AfterLongPress to Immediate; the two slops that then compete are the grip's latch_slop — slop_precise, 2 dp, under a frozen NONE — and the ancestor's DragRecognizer threshold, PEN.drag_slop, also 2 dp, so the tie goes to dispatch order and the ordinary bubble reaches the ancestor first. See `a_pen_loses_an_explicit_capture_to_a_drag_capable_ancestor` |
| column grip declaring MANIPULATION | touch | `MANIPULATION` | `grip` RawDrag/Possible, `strip` Pan/Possible, `ancestor` Gesture/Possible | (+1, +0) → —; (+3, +0) → —; (+19, +0) → `grip` | `strip` PeerClaimed, `ancestor` PeerClaimed | latch_slop's precise branch keys on NONE **exactly**, not on any action narrower than AUTO: MANIPULATION forbids nothing the pan arbitration reads, so the grip stays at 18 dp and 3 dp of travel decides nothing. Widen that condition to `!= AUTO` and this row — alone — goes red at step 1 |
| two-axis scroller under PAN_X | touch | `PAN_X` | — | (+30, +0) → —; (+40, +0) → — | — | a claim is **excluded entirely, never narrowed**: a two-axis scroller inside a PAN_X region pans on neither axis, not on the permitted one. The only row that separates `pan_candidates`' axis filter from `PointerSequence::pan_is_eligible`'s — the latter asks whether *any* claimed axis survives and would admit this claim, so deleting the former alone reddens this row and no other |
| two-axis scroller under PAN | touch | `PAN` | `scroller` Pan/Possible | (+30, +0) → —; (+40, +0) → `scroller` | — | the control for the PAN_X row: the same claim, the same fixture, the same travel along the same axis — admitted, because PAN carries both pan bits, and the one thing that differs is the frozen action. Without it the row above would pass just as well if `pan_candidates` returned nothing at all |
| nested previewers | mouse | `AUTO` | `outer` RawPreview/Won | (+40, +0) → `outer` | — | the raw-preview pass is root-first and the first Handled claims the press, so the inner previewer never runs |
| nested previewers | touch | `AUTO` | `outer` RawPreview/Won | (+40, +0) → `outer` | — | a preview claim is unconditional: unlike an explicit capture it decides for a coarse pointer too |
<!-- END GENERATED ARBITRATION MATRIX -->

### 4.3 Touch action and pan claims

Two node properties declare what a **direct pointer** (touch, pen) may do to a
subtree, independently of whether the widget has attached any handler at all.
The types, the builders, and the two path folds that read them live in
[`crates/teksilo-core/src/pointer/touch_action.rs`](../crates/teksilo-core/src/pointer/touch_action.rs).
Both are read **at press**, folded once and frozen onto the press's
[`PointerSequence`](#42-the-pointer-sequence-cross-widget-arbitration),
`TouchAction` gates which axes a pan member may win on and is what
`EventContext::touch_action()` reports; `PanClaim` is what enrols a scroll
container as a competitor in the first place.

**`TouchAction`**, the CSS `touch-action` model. A node declares one; the
effective value for a target is the *intersection* of its own declaration
with every ancestor's, root to target (`WidgetTree::effective_touch_action`,
in `widget_tree/pointer_state.rs`), an ancestor can only narrow what a
descendant permits, never widen it.

| Constant | Permits |
| --- | --- |
| `TouchAction::AUTO` (default) | Everything, pan on both axes, pinch-zoom, and any other default touch behavior. |
| `TouchAction::NONE` | Nothing, the subtree reserves every contact for its own gesture handling. |
| `TouchAction::PAN_X` | Horizontal panning only. |
| `TouchAction::PAN_Y` | Vertical panning only. |
| `TouchAction::PAN` | Panning on either axis (`PAN_X \| PAN_Y`). |
| `TouchAction::PINCH_ZOOM` | Pinch-to-zoom only. |
| `TouchAction::MANIPULATION` | Panning and pinch-zoom, no other default gesture (`PAN \| PINCH_ZOOM`). |

Set it with `.touch_action(TouchAction::…)`, available on `WidgetBuilder`,
`HandlerSet`, and `WidgetWithHandlers`, the same three surfaces every other
node-level property (`gesture_dead_zone`, `event_pass_through`, …) is set
through.

**`PanClaim`**, a node's declaration that it is a **pan surface**: it wants
to consume a direct pointer's drag as content panning. Declared
*independently* of `TouchAction`, a scrollable states "I pan" via
`PanClaim` regardless of what its own `touch_action` permits; `TouchAction`
is what the arbitration consults to decide whether a claim further down the
chain is still reachable. `WidgetTree::pan_candidates` collects
every claim from a target up to the root, **innermost first**, the order a
boundary pan will chain along once nested scrollables hand off at their
edges.

A scroll container **declares itself**, `.scroll_container(PanAxes::…)`,
rather than being inferred from the presence of an `on_scroll` handler.
That inference would be wrong more often than not: `SpinBox` increments its
value on wheel, `TabBar` remaps wheel to horizontal tab scroll, and
`SceneView` zooms on Ctrl-wheel, every one of those has an `on_scroll`
handler and none of them is a pan. `.scroll_container(axes)` is sugar for a
`PanClaim` with `devices: PointerKindMask::DIRECT` and `kinetic: true`; reach
for the `.pan_claim(PanClaim { .. })` escape hatch directly for a claim that
isn't kinetic, or that widens/narrows the device mask.

**A mouse ignores `TouchAction` entirely.** It has no contact patch to
restrict, and it already scrolls with the wheel rather than by dragging
content, there is nothing for a mouse to read here. This is also why
`PanClaim::devices` defaults to `PointerKindMask::DIRECT` (touch + pen) and
never `PointerKindMask::MOUSE`: however a widget declares its pan claim, a
mouse drag is never read as a pan.

## 5. `EventContext`: the deferred-operations pattern

Handlers don't mutate the tree directly. They request mutations on their `EventContext` and the framework applies them after the dispatch finishes:

```rust
pub struct EventContext<'ops> {
    // tree structure
    tree_mutations: Vec<TreeMutation>,        // SetDormant / Activate / Destroy
    // focus
    focus_requests: Vec<WidgetId>,
    focus_into_requests: Vec<WidgetId>,
    clear_focus_requested: bool,
    // overlays
    overlay_requests: Vec<OverlayRequest>,
    overlay_dismissals: Vec<OverlayId>,
    delayed_overlay_requests: Vec<...>,
    timed_overlay_requests: Vec<...>,
    dismiss_scope: Option<DismissScope>,      // All / AllExceptHosts / the source's menu chain
    // modals
    modal_requests: Vec<ModalRequest>,
    dismiss_modal: bool,
    // repaint / layout
    repaint_requests: Vec<WidgetId>,
    // intents + shortcuts
    pending_intents: Vec<Intent>,
    pending_key_capture: Option<KeyCaptureSlot>,
    pending_shortcut_mutations: Vec<ShortcutMutation>,
    // window-level
    theme_request: Option<Theme>,
    locale_request: Option<String>,
    close_window_requested: bool,
    // cursor, Set(icon) or Release (hand it back to the hovered node's
    // own `.cursor(..)` declaration); see §3.1.3
    cursor_request: Option<CursorRequest>,
    declared_cursor_request: Option<CursorIcon>,
    // frame loop
    frame_requested: bool,
    // ...
}
```

This single-pass deferral matters for two reasons:

- **Safety.** A handler that destroys its own widget, then inspects state on that widget, would crash. Deferring the destroy until after the handler returns avoids use-after-free without runtime cost.
- **Ordering.** Multiple handlers along the bubble path can each queue mutations; the framework applies them in a well-defined order (intents first, then tree mutations, then repaints). A widget author doesn't have to reason about mid-handler tree shape changes.

### 5.1 Ambient ops available from any handler

Via `EventContext`, any handler can:

- `ctx.set_theme(theme)`, swap the app theme in every window; the trees are dirty-marked for relayout and repaint, not rebuilt, so focus and scroll offsets survive.
- `ctx.set_locale(id)`, switch i18n locale; dirty-marks locale-bound signals.
- `ctx.close_window()`, request the owning window close, through its close guard (which may refuse or answer later); a window a modal dialog blocks brings the dialog forward and closes nothing. `ctx.quit()` asks the whole application to quit, `ctx.quit_forced()` asks no guard; see [multi-window.md](multi-window.md).
- `ctx.request_focus(widget_id)`, programmatic focus transfer (overlay content on open, first error field on submit). A target on a page the same handler is showing is focused once the next layout has woken it (§6).
- `ctx.clear_focus()`, drop keyboard focus so that nothing is focused (§6).
- `ctx.dismiss_all_overlays()`, useful after menu item activation.
- `ctx.send_intent(AppIntent::X)`, fire a typed intent; framework walks source → root invoking any matching `Action`, going on from an overlay's content to the widget the overlay is attached to (a context menu's rows reach the right-clicked widget's actions). See [shortcut-intent-action.md](shortcut-intent-action.md).
- `ctx.request_frame()`, ask the event loop to pump one more frame (caret blink restart, drag auto-scroll, pending document events).
- `ctx.app_state::<T>()`, look up an app-scoped value registered on `TeksiloAppBuilder` by `TypeId`.
- `ctx.set_cursor(icon)` / `ctx.release_cursor()`, override the cursor, or hand it back to the hovered node's own declaration (§3.1.3).

And, for the pointer being dispatched:

- `ctx.pointer()` / `pointer_kind()` / `pointer_position()`, who is pointing, and where (window-logical).
- `ctx.capture_pointer()` / `capture_pointer_id(id)` / `release_pointer()` / `owns_pointer()`, per-pointer capture, which is also an arbitration act (§4.2).
- `ctx.claim_gesture()` / `reject_gesture()` / `hold_gesture()` / `release_gesture()`, the arbitration API.
- `ctx.cancel_pointer_sequence(reason)`, revoke this pointer's press from inside a handler; queued behind the current sample, never inline.
- `ctx.is_pressed()` / `press_is_inside()` / `press_pending()`, the framework's press state, for a handler that has to *branch* on the press rather than paint it.
- `ctx.touch_action()` / `scroll_phase()` / `scroll_source()`, the frozen action, and what kind of scroll this is.

These are the methods that make it possible to build app-level behavior (menu routing, theme switching, shortcut rebind UIs) without any global statics or hardcoded backchannels.

## 6. Focus management

Focus is a single `Option<WidgetId>` stored on the tree. Tab / Shift+Tab moves it across widgets whose node has `focusable = true`. The framework publishes three signals that widgets can observe:

- The currently focused node id (read via `tree.focused()`).
- **Focus origin**, `#[non_exhaustive] FocusOrigin { Keyboard, Pointer(PointerKind), Programmatic, Accessibility }`, so a consumer matches with a `_` arm and `Pointer(_)` where the device does not matter. `Keyboard` and `Accessibility` reveal the focus ring; `Pointer(_)` hides it (a direct-pointer focus assignment sets `focus_visible` *false*, one tree-level signal, so it has to be set rather than merely not set, or a keyboard focus followed by a tap would leave a ring behind); `Programmatic` carries no modality of its own and leaves the ring as the last real interaction left it, which is what `:focus-visible` does for `element.focus()`. `FocusOrigin::POINTER` is the constant for a site that knows the keyboard was not involved and cannot know which device was, it says `Pointer(PointerKind::Unknown)` rather than claiming a finger was a mouse.
- For a **direct** pointer, focus is assigned on the `PointerUp`, guarded by "the release landed on the same focusable as the press".
- A click or tap whose focusable widget (the one it lands on, or the nearest focusable ancestor) was built with `.focus_on_click(false)` moves no focus at all, from either pointer path (GTK's `focus-on-click`, Qt's `Qt::TabFocus`). The flag is read on that one node: a text field inside a container built with it still takes focus from a click, and a composite whose focusable node is a child of its own (`PopoverButton`, `PopoverIconButton`) passes the flag on to it. The widget is activated as usual and stays focusable from the keyboard, by request and by assistive technology. A menu bar's triggers and a toolbar's buttons are built this way, so clicking them leaves focus in the editor they act on. Such a click blurs nothing, so once it completes, before the release that activates the control is dispatched, the focused widget commits the edit it holds, as a blur would make it (a spin box's typed number, a date field's date, a field's validator): the command the click runs sees it. It is a commit and not a blur: focus stays, and that blur, when focus really leaves, does not commit again what was already committed. An app that saves a field's text when editing is finished hooks `on_commit_fn` (on `TextInput` and `TextInputField`), which runs on such a click and on a real blur, once per edit; `on_blur_fn` means focus left and runs only when it does, once. A press dragged off the control, or cancelled, commits nothing, since it runs no command. An assistive technology's Click on such a control does the same. A widget that asks for focus in its own press handler still gets it.
- A click inside an overlay looks for that focusable ancestor no further than the overlay's own content root, even when the content is built as a child of its anchor (a combo box's list, a `PopoverWidget`'s panel). A click on a plain row there takes focus from nobody: focus stays where it is (the search field of a searchable combo box), the overlay stays open, and the row's tap runs on the release. Taking the anchor instead would move focus out of the overlay on the press and close it before the release.
- **Focus-gained / focus-lost** events dispatched to widgets via `on_focus(gained: bool, ctx)`.
- **Focus lent to a widget's own context menu.** The menu a right-click, the menu key, Shift+F10 or an assistive technology opens takes focus. When it is about the focused widget or a part of it (a data view's row), focus is only lent: the widget still gets `FocusLost`, and `ctx.focus_lost_to_own_menu()` is `true` in its handler (and only there, not in work that handler queues). Escape, or a row that runs, gives focus back and the widget gets `FocusGained` (`Programmatic`). Tab and Shift+Tab from the menu go where they would from the widget, passing over the menu's own rows; when the widget is the window's only stop, that is the widget itself, and focus comes back to it as on Escape, with no arrival by Tab (a field does not select its text). If focus goes anywhere else from the menu (Tab to another stop, a click on another control, a request from the app, `clear_focus`), the framework first gives it back to the widget and then moves it on, so the widget gets `FocusGained` and then an ordinary `FocusLost`. A widget that cannot take focus back because it was disabled meanwhile, or whose menu closed giving focus to nobody, gets an ordinary `FocusLost` alone, at once. So a loan always ends with a gain or an ordinary loss, and a widget that ends an edit on a loss ends it there; a widget that is gone gets nothing. A context menu opened from a row of the lent menu is parented under it and is part of the same loan. A text field uses this to keep its edit through its own Cut, Copy and Paste: `on_commit_fn` and `on_blur_fn` do not run when the menu opens, and run once when focus really leaves, from the field or from the menu, as in a native line edit; a field that shows its text while it is typed (`EchoMode::RevealWhileTyping`) stays shown while its menu is open, so the menu's Copy copies. A menu about an ancestor of the focused widget (a row's menu opened while a field inside the row has focus) is about something else, and the loss it causes is ordinary. A click outside the menu on empty space hands focus back to the widget, as it always did, so an edit survives that too; a touch outside the menu only closes it.

Programmatic focus transfer goes through `ctx.request_focus(id)`. The framework also exposes `first_focusable_descendant(id)` for modal openers (dialogs that should land focus on the primary action button, it returns the widget Tab would land on *first*, respecting the scope rules below) and `ScrollIntoView` synthesized on focus change so that tab-focusing an offscreen widget scrolls the nearest clipping ancestor to reveal it.

Focus cleanup on destroy is automatic: destroying a focused widget clears focus. A rebuild that replaced it puts focus back into the rebuilt subtree, and an overlay dismissal gives it back where the overlay took it from (see "When the focused widget goes away" below). A focused widget parked dormant by a `Switcher` or `visible_when`, or destroyed outside a rebuild, leaves focus on nothing until something takes it.

**A request into a hidden page waits for the page.** A handler that shows a
`Switcher` page or a `visible_when` branch and asks for focus inside it makes
the request while its target is still **dormant**: the page wakes only during
the next layout pass. So a request whose target is dormant
(`ctx.request_focus`, `ctx.request_focus_into`, `BuildContext::focus` /
`focus_into`, `WidgetTree::focus`) does not move focus at once. It is kept, as
the exact node it names, and settled at the end of the next layout pass, once
activation has settled and the bounds are fresh: if the target is active by
then, focus moves to it (a `request_focus_into` / composite request picks the
first focusable descendant at that point); if it is still dormant, or has been
destroyed, the request is dropped rather than kept for later. There is one
pending request at a time, and anything that moves focus in the meantime (a
newer request, a click, Tab) or `clear_focus` cancels it. The request also
takes precedence over the rebuild's own focus restore, so a request for the
second control on a page lands there and not on the page's first.
`ctx.ensure_widget_visible(id)` waits for a target on a hidden page in the same
way and is settled in the same pass, after focus (see "Programmatic scrolling
and the reveal walk" in [scroll-area.md](scroll-area.md)). Either kind of
waiting request makes the window lay out right after the handler, before the
next event, so it is decided by that pass and not by a later one.

**A click on space with nothing focusable keeps focus where it was.** A press
moves focus only when the router finds a focusable node at or above the hit
target; a click on a label, on a panel's padding or on a toolbar's empty
stretch changes nothing, for a mouse and for a touch alike. This is deliberate
and matches Qt and AppKit: the caret stays in the field while the user clicks
around it. Browsers blur instead. An app that wants that behaviour opts in on
its background:

```rust
background.on_tap(|_, ctx| ctx.clear_focus())
```

**`clear_focus` is a move to nothing.** `ctx.clear_focus()` (deferred like the
other requests; calls made after it in the same handler still apply) and
`WidgetTree::clear_focus()` (immediate, for tests and code outside a handler)
leave nothing focused, with everything a focus move carries: `FocusLost` on the
node that had focus, every `focus_within` on its ancestors turned `false`, a
data view's selection shown as unfocused, the focus ring hidden, a non-modal
overlay that focus was in closed as on Tab-away, the accessibility tree
updated, and any pending request cancelled. Focus is set to `None` before
`FocusLost` is delivered, so a `FocusLost` handler that puts focus somewhere
else makes an ordinary move.

An assistive technology's `Action::Focus` takes the same walk, but only from a node that **advertises the action**. A composite publishes one AT node on a root that is not itself focusable (a `ComboBox` or a `DateEdit` keeps focus on an inner leaf), and each adds `Action::Focus` in its own `accessibility()`, so the walk lands where the keys go. A `SpinBox` publishes its node on the focusable field itself, through `Widget::accessibility_proxy`, so a `Focus` there needs no walk. An editor publishes its node on a text body that is not focusable, through the same hook, so a `Focus` there puts the keyboard on the editor that body stands for. Everything else (a `Panel`, a `GroupBox`, a landmark, a label) is not focusable and offers no `Focus`; walking in from *any* non-focusable node moved the keyboard onto the first control inside it, a node the technology could have named itself and did not, and then reported success. Such a node now reports the action unhandled instead.

An item a widget names as its `active_descendant` (a table cell, a list row, a menu row, a link a viewer's Tab stopped on, a chart's datum) is where the platform's focus is, and it advertises `Action::Focus` too, because `accesskit_consumer` reads a node as focusable (UIA `IsKeyboardFocusable`) from that action alone. Such an item takes no keys, so the router does not focus it: an assistive `Focus` on a widget node that is not focusable itself, advertises the action and has no Tab stop inside, or on a synthetic node that advertises it in the published tree (offered from the widget that owns it), is first offered to the item's own handlers, then to each ancestor's up to the first focusable one, and to no ancestor above that (a greyed widget item is offered from its parent; an item in a disabled container, a disabled owner of synthetic nodes or a disabled composite to no one). The widget that points at the item moves its cursor there, shows it as the key that reaches it would (the data views, menus, lists, segments, radio tiles, links and magnets in their own viewport and in any enclosing scroll area, since the framework's focus follow reveals the widget, not the item, and only when focus moves; a calendar, a chart and a scene's transform handles scroll for neither), and requests focus on itself; the move counts as an assistive one, and only if focus landed (moved, is on or inside the widget that answered, or the item answered for itself). What no handler takes falls back to the walk above, which focuses only a focusable node: an item its owner refused (a calendar day outside `min` and `max`) gets no focus, and the action is reported unhandled.

### 6.1 Traversal scopes (`FocusScope`)

Tab order is **not** one flat global ring, it is a tree of **traversal scopes**. Every focusable widget belongs to its nearest enclosing [`FocusScope`](../crates/teksilo-widgets-base/src/focus_scope.rs); the whole window (or, while a centered modal is open, that modal's content) is an implicit root scope. Within a scope, members, focusable leaves *and* nested scopes, each counted as one unit, are ordered by **scoped `tab_index`** (then document order). Because `tab_index` is compared only among siblings of the same scope, two sibling scopes that both number their children `1, 2, 3` never interleave. This is Teksilo's analogue of Flutter `FocusTraversalGroup` / WPF `KeyboardNavigation.TabNavigation`.

A scope is declared by wrapping a subtree in the layout-transparent `FocusScope` wrapper, which carries a `TraversalScopePolicy` governing what Tab does at the scope's ends:

| Policy | At the scope boundary |
|---|---|
| `Continue` | Tab flows **out** into the enclosing scope's next member. Groups + scopes `tab_index` numbering without trapping focus, e.g. dock panels in a continuous Tab order. |
| `Cycle` | Tab **wraps** within the scope and never leaves via keyboard, modal dialogs only. |

```rust
// teksu!: a modal dialog whose Tab order is confined to its own content
FocusScope(TraversalScopePolicy::Cycle) {
    Button::new(lit!("OK"))
    Button::new(lit!("Cancel"))
}
// builder form
FocusScope::new(TraversalScopePolicy::Cycle).child(dialog_body)
```

**Not for popovers or menus.** A non-modal overlay is dismissed when keyboard
focus leaves it (see *Overlays follow focus out*, below), the behaviour ARIA's
Disclosure and Menu patterns call for, and what stops an open panel from
covering the focus ring that just left it (WCAG 2.2 SC 2.4.11). `Cycle`-wrapping
one traps focus so that dismissal never fires.

The root scope is implicitly `Cycle` (whole-tree last↔first wrap, the historical behavior). A **centered modal overlay** folds into the same mechanism: its content subtree becomes the root `Cycle` scope, so Tab is confined to the modal with no special-case code. The `FocusScope` node itself is forced non-focusable (it is a boundary, never a Tab stop). A subtree with no `FocusScope` behaves exactly like the old flat wrapping ring.

A centered modal holds off a screen reader's own requests too. While it is up, an AccessKit action aimed at a node behind it (a click, a focus request, any other) is refused and reported unhandled, so the automation bridge answers it with its unhandled-action error; the modal's content and every overlay opened over it take requests as before. The page stays in the tree a reader walks.

> **Not to be confused with `view_focus_*`.** `BuildContext::begin_view_focus` / `view_focus_active` (formerly the `focus_scope` chrome API) is an unrelated build-time mechanism that tracks "does this data view's subtree hold focus" to drive selection chrome and focus rings. It has nothing to do with Tab traversal. Traversal scopes are the `FocusScope` widget + `set_traversal_scope`.

Implemented in [`cycle_focus`](../crates/teksilo-core/src/widget_tree/focus_impl.rs) (the recursive scope-tree walk) and [`set_traversal_scope`](../crates/teksilo-core/src/widget_tree.rs) (the node marker, directly usable from headless tests).

### Overlays follow focus out

A **non-modal overlay is dismissed when keyboard focus leaves it.** Menus, popovers, dropdown panels and suggestion lists do not contain focus; Tab is an exit gesture for all of them, and the panel goes when focus does. Widgets get this for free, there is nothing to wire, and nothing to wrap.

This is what the patterns those surfaces implement actually specify. ARIA APG's Menu pattern is unqualified: Tab "moves focus out of the `menu` or `menubar`, and closes all menus and submenus", only the arrows navigate within. A popover implements Disclosure, which mandates no containment. The alternative, trapping, is *legal* (WCAG 2.1.2 is satisfied by Escape alone) but unsupported by any of those patterns, and it leaves the real defect in place: an open panel sitting over the focus ring that just left it, which is WCAG 2.2 SC 2.4.11 Focus Not Obscured (Minimum), Level AA.

An overlay is eligible when it is **positioned at its anchor**, `Below`, `Above`, `TrailingEdge`, `AtPointer`, `NearAnchor`, `BelowPreferred`. Those hang off a control, so "focus left that control" means something. The viewport-placed variants are excluded, and deliberately: `Centered` is the modal (the one surface whose pattern *does* contain focus), `FullViewport` is its scrim, and `BottomCenter` / `ViewportCorner` are notifications. A snackbar is shown from a focused button and leaves it focused, an anchor-aware rule that did not exclude it would tear the snackbar down on the user's very next keystroke, overriding both its timer and `.persistent()`. A toast's lifetime belongs to its timer, never to where the keyboard happens to be.

Two further exclusions: an overlay already fading out (dismissing it again collapses the tween it is mid-way through), and tooltips, which `tooltip_focus_leave_outside` owns end-to-end with a deliberately wider test, it keeps a tip alive while focus rests on its *anchor*, the normal state of a focus-promoted tip.

`DismissBehavior` is **not** consulted. It selects which of Escape / click-outside / hover-out apply, an orthogonal axis: a popover that opted out of click-outside did not thereby ask to survive being tabbed away from.

An overlay's **anchor counts as part of it.** A non-searchable `ComboBox` keeps focus on its trigger the whole time its dropdown is open, and a `SearchField` keeps it in the text input while suggestions float below, focus is never inside the overlay, so a content-only test would conclude nothing was ever open. Arriving *on* the anchor still counts as leaving, though, so Shift+Tab off the front of a popover closes it and lands on the trigger, where Escape would have left you.

Nested overlays close as a cascade: the walk goes *up* `parent_overlay` and dismisses the outermost eligible level, which takes every level below it, APG's plural "all menus and submenus", while stopping at a host surface so a menu never drags its hosting dialog, composite tooltip or revealed menubar down with it.

Implemented in [`dismiss_overlays_left_by_focus`](../crates/teksilo-core/src/widget_tree/overlay_impl.rs), called from `focus_with_origin_ops`, the single funnel every focus change passes through, so Tab, click-to-focus, AccessKit and `ctx.request_focus` are all covered by one mechanism.

### 6.1.1 When the focused widget goes away

When an overlay is dismissed, focus goes back to the widget that had it when the overlay opened. When that widget can no longer take it (destroyed, parked, disabled), focus is not left on nothing; it goes to the first of:

1. where focus was before the overlay holding that widget opened, when that overlay has gone too: a dialog opened from a menu row returns to where the menu was opened from;
2. the overlay's anchor, or the nearest focusable above it;
3. inside the innermost surviving ancestor of the old target, its first Tab stop, else the nearest focusable above it;
4. the first Tab stop of the current scope: the dialog beneath, else the window.

The fallback runs only when the dismissal took focus away. Focus the user or a handler put elsewhere stays where it is, and an overlay opened while nothing was focused leaves nothing focused. A rebuild that replaces the node focus was on puts focus back inside the rebuilt subtree, and when nothing there can take it, on the nearest focusable above it, else the first Tab stop of the scope.

A focused widget that becomes disabled, itself or through an ancestor, hands focus to the next enabled Tab stop, or the previous one when there is none after it; a disabled ancestor is stepped over whole, to the stop after it. It is first sent `FocusLost`, although disabled, so a text field commits its edit and a button drops its focused look. The new focus is `Programmatic` (a text field it lands on keeps its caret). The search stays inside the overlay or modal holding it and inside its innermost `Cycle` traversal scope, and does not wrap (Qt wraps round its focus chain, and clears focus when an ancestor is disabled); with nowhere to go, focus stays. It runs at the end of every layout pass, so a handler that disables its own button is repaired before the next key press. Focus does not come back when the widget is enabled again.

### 6.2 Focus regions (F6)

A window's large parts, a side panel, the centre, a bottom panel, a status bar, are **focus regions**: F6 moves focus to the next one and Shift+F6 to the previous one, and the region's name is announced. A full Tab round of a busy window can take a hundred stops; F6 takes one per region. Mark a region with `.focus_region(name)` (on `WidgetBuilder` and `HandlerSet`). A region is not a [`FocusScope`](#61-traversal-scopes-focusscope): a traversal scope decides the Tab order inside a subtree, a region is a stop F6 moves to, and the two combine freely.

- **Which regions.** The active regions of the window's content, in the order Tab first reaches them (scoped `tab_index` and traversal scopes count, as for Tab), whatever the layout direction. While focus is in an in-window modal (a dialog, the command palette), only that modal's regions; one in a non-modal popup (a popover, a menu) is never a stop. A region hidden from assistive technology is still a stop while its controls are Tab stops, and its name is still announced.
- **A region's own focusables** are the Tab stops of its subtree, in Tab order, that are not inside a region nested in it. A region with none is skipped. A nested region is a stop of its own, right after the region around it (A, then A1 inside A, then B).
- **The current region** is the innermost region holding the focused widget. From a popover or an open menu, it is the region of the widget it is attached to; F6 there closes it as focus leaves it (overlays follow focus out), so an open menu does not keep F6 to itself as it does on Windows and GTK.
- **Next and previous** wrap. With focus in no region, F6 goes to the first region and Shift+F6 to the last. With one region, focus stays and its name is announced again.
- **Landing.** F6 goes to the focus the region had last, when that widget is still one of the region's own focusables; else to the first of them inside the subtree the region node names through the hidden `Widget::focus_region_landing` hook, when that subtree holds one (a docking side names its panel, so F6 lands in the panel and not on the activity rail drawn before it, and on the rail only when the panel shows nothing focusable); else to its first one. A divider (a node whose role is `Role::Splitter`, such as a side panel's resize handle) is passed over at every step while the region has anything else to focus, though Tab still stops on it: F6 lands in the region's content, and a docking side's handle, drawn on its inner edge, is the first Tab stop of the trailing and bottom sides. So a divider the user focused on purpose, to resize, is not where F6 brings them back. The landing changes neither Tab order nor a window's or a modal's first focus, which `initial_focus_hint` alone decides. It lands as a keyboard move does (focus ring shown, scrolled into view).
- **The commands** are the shortcuts `focus.next_region` (F6) and `focus.previous_region` (Shift+F6), which every tree registers, global and with no owner (so they apply in a modal), in the `navigation` category; a user can rebind them in `ShortcutSettings`. An `Action` for either on the route runs instead of the built-in cycling. The same commands work from a menu row (`MenuEntry::intent("focus.next_region")`), the native menu and the command palette, which lists them only while there is a region to go to.
- **Stepping aside.** In a window with no region, the two shortcuts are candidates only when an `Action` (in the window or the application tree) takes the command; otherwise F6 reaches the focused widget's `on_key` as before. An application shortcut of its own on F6 or Shift+F6 always wins over them, whatever its category; region cycling then stays reachable through a rebind or an `Action`. With regions and no such shortcut, F6 no longer reaches `on_key`.
- **Keyboard capture.** A focused `keyboard_capture` surface (a `Terminal`) receives F6 like every key; Ctrl+Tab leaves it, then F6 cycles.

Put the region on the node a screen reader lists as a landmark (`Role::Complementary`, `Role::Main`), with the same words, so the landmarks and the F6 stops are one set.

Known limits. A native `WebView` engine (wry: WKWebView, WebView2, WebKitGTK) holds the OS keyboard focus while focused, so F6 there goes to the page and never reaches Teksilo; the Servo backend forwards keys through the widget, so F6 cycles out of it. On an Apple keyboard F6 needs Fn unless "Use F1, F2, etc. keys as standard function keys" is on, which is one reason the chords are rebindable.

## 6.5 Drag-and-drop lifecycle

Target-side handlers fire in a strict order. A widget that accepts drops should assume this sequence and own the cleanup of any feedback state it sets:

1. **`on_drag_hover(payload, pos, ctx) -> DropFeedback`**, fires on every `PointerMove` while this widget is the drop target (pointer inside its bounds and the framework picked it via `find_drop_target_at_or_above`). The widget typically stashes its own feedback state (an insertion line y, a highlight rect) and returns the matching `DropFeedback` descriptor. `pos` is in **target-local** coordinates, origin at the target widget's top-left, so drop-index math can reuse the same coordinate system as the target's own `bounds` and `paint` layout.
2. **`on_drag_tick(local_pos, ctx)`**, fires once per layout pass while the widget is the current drop target. Use for per-frame behaviours that must keep progressing when the pointer is stationary: viewport-edge auto-scroll (linear ramp inside an edge zone), spring-loaded folder expansion after a dwell time. Receives the pointer position in widget-local coordinates.
3. **`on_drag_leave(ctx)`**, fires exactly once when this widget stops being the drop target. The framework emits it for **all four** leave scenarios: pointer moved to a different target, drop completed (on this or another target), Escape-cancelled, or the drag source was destroyed mid-drag. Widgets MUST clear any feedback state they set in `on_drag_hover` here, the framework does not touch widget-owned state.
4. **`on_drop(payload, pos, ctx) -> bool`**, fires on `PointerUp` only if this widget is the drop target at the release position. Already preceded by `on_drag_leave` (so feedback is cleared by the time the drop handler decides acceptance). Returns `true` if accepted.

Framework guarantees the ordering: `on_drag_leave` runs before `on_drop` on the same widget for a successful drop, and before `cleanup_drag_preview` for cancels. The `DragPreview` overlay (created via `EventContext::start_drag_with_preview`) follows the pointer throughout and is dismissed by the framework in all paths, widgets don't manage it.

## 7. Synthetic events

The framework dispatches a few synthetic events the widget code doesn't see from the platform:

- **`PointerEnter` / `PointerLeave`.** Derived from `PointerMove` by comparing the hit target frame-over-frame. A widget moving out from under a stationary pointer still gets `PointerLeave`, the hit target changed even if the pointer didn't. Both follow the **hover owner** (the most recent pointer that can hover: a mouse, or a pen in proximity), so a contact produces neither. When a pen in proximity takes hover from a live mouse, the mouse's node gets a `PointerLeave` and the pen's gets a `PointerEnter`.
- **`FocusGained` / `FocusLost`.** Issued when focus moves. A loss into the widget's own context menu says so through `ctx.focus_lost_to_own_menu()` (§6).
- **`ScrollIntoView { target_bounds, margin, align, motion, applied_scroll }`.** Issued by the focus system after a focus change to a widget outside the viewport. Each clipping ancestor, innermost first, handles it by adjusting its scroll offset and reports the shift it applied through `applied_scroll`, so the next container out is asked about where the target will land.
- **Synthetic clicks.** `ctx.synthetic_click(id)` dispatches a simulated `PointerDown` + `PointerUp` at the widget's center, used by menu item activation (Enter on a keyboard-focused item) and other keyboard activations that want to go through the full tap path. An AccessKit `Action::Click` does **not** go through it: it is delivered to the target node's `on_access_action*` handlers (§3.1).

## 8. Testing

Events are synthesizable from tests without a real platform. Build them with the
constructors rather than by struct literal, each one fills in
`PointerInfo::mouse` at the tree epoch, so a test that says nothing about
pointers keeps meaning what it meant before pointers were distinguishable:

```rust
let mut tree = WidgetTree::new();
let btn_id = tree.add(Button::new(lit!("OK")).on_activate_fn(|ctx| {
    ctx.send_intent(AppIntent::Confirm);
}));
tree.layout(SizeProposal::exact(200.0, 100.0));

// A mouse tap at the button's centre.
let at = tree.bounds(btn_id).center();
tree.dispatch_event(WidgetEvent::pointer_down(at, PointerButton::Primary, Modifiers::NONE));
tree.dispatch_event(WidgetEvent::pointer_up(at, PointerButton::Primary, Modifiers::NONE));
```

**A finger, a stylus, a pinch, a fling** come from `WidgetTree`'s simulated
input methods, which go through the *sample* door rather than the legacy event
door:

```rust
let finger = tree.new_contact();               // one identity per press
let below = Point::new(at.x, at.y + 40.0);
tree.touch_down(finger, at);
tree.touch_move(finger, below);
tree.touch_up(finger, below);
tree.assert_no_leaked_pointer_state();
```

Also there: `pen_down` / `pen_move` / `pen_up` / `pen_hover`, `touch_cancel`,
`tap_with(kind, point)`, `long_press_at`, `touch_drag`, `fling`, `pinch`,
`set_density`, and the arbitration queries `sequence_winner` /
`sequence_members` / `touch_action_for` / `live_pointers` / `is_pressed`.
`synthesise_tap(id)` still runs the preview-bubble walk with a fabricated event
where only the handler matters.

A press and a release built by hand as `PointerSample`s and handed to
`dispatch_pointer` form a tap as well, whatever timestamps the test gives them,
so `on_tap`, `Button::on_activate_fn` and a composing widget's own `on_tap` all
fire. For a tap in one call, `click(id)` taps the centre of a widget and
`tap_with(PointerKind::Mouse, point)` a point.

Timing-sensitive behaviour, a long press, a multi-tap window, a fling, a
press-feedback delay, an animation, runs on the tree's **one** simulated clock:
`advance_time(Duration)` moves all of them together. Nothing sleeps, and nothing
in the gesture layer may read `Instant::now()` (a source scan enforces it).

No Xvfb, no GPU, no display server required.

## 9. Design rules in one list

- Widget authors register typed closures per event type; no monolithic `event()` method.
- Events travel preview (root → target) then bubble (target → root); first `Handled` stops the pass.
- Attach handlers on children with `.on_foo(…)` via `WidgetBuilder`; attach on self with `HandlerSet` + `ctx.apply_self_handlers`.
- Gesture recognizers are auto-wired from attached handlers. Within one node a `GestureArena` arbitrates cooperation and reset, one arena per live contact, under a `GestureArenaSet`, with the tap count on the node itself. *Across* nodes there is one `PointerSequence` per live pointer, and the ordered decision procedure in §4.2 says who wins.
- A pointer has an identity, a kind, buttons, axes and a timestamp, and every `Pointer*` and `Scroll` event carries them. Read them through `ctx.pointer()` / `ctx.pointer_kind()`. There is no "touch mode": a mouse, a finger and a pen can be live at once, each with its own capture, its own arbitration and its own gesture profile.
- Every position a handler receives is widget-local except the two fields named `window_position` (`Scroll` and `PointerCancel`), which are routing and velocity coordinates by contract.
- A `PointerCancel` is terminal: no `PointerUp` follows, and nothing may activate.
- Handlers express mutations by calling methods on `EventContext`; the framework applies them after dispatch.
- `ctx.send_intent(X)` is the single way to request app-level behavior from a handler; `ctx.set_theme / set_locale / close_window / request_focus / dismiss_all_overlays` cover the framework-level ambient ops.
- Focus is a single optional WidgetId; transfers happen via `ctx.request_focus(id)`; Tab/Shift+Tab walks a tree of `FocusScope`s (scoped `tab_index`, per-scope `Continue`/`Cycle` policy), defaulting to a flat document-order ring when no scopes are present.
- Everything is headless-testable, dispatch synthetic events, advance the simulated clock, inspect the tree.

---

## See also

- [porting-widgets-to-the-pointer-model.md](porting-widgets-to-the-pointer-model.md), the numbered contract a widget satisfies to be correct under a finger and a pen.
- [touch-and-pen.md](touch-and-pen.md), the pointer model itself: identity, the one clock, the platform seam, the press, the performance budget.
- [density-and-targets.md](density-and-targets.md), the three density ladders, the three hit mechanisms, the gesture-profile tables §4.1.1 quotes.
- [kinetic-scrolling.md](kinetic-scrolling.md), where a won pan claim's deltas go, and the physics behind a fling.
- [animation.md](animation.md), `Signal<f32>::animate_to` and the scheduler. Handlers that kick off motion (toggle thumb, accordion height, snackbar slide-in) call `animate_to` on animation-capable signals; the docs here and there are two halves of the "handler runs → something moves" path.
- [shortcut-intent-action.md](shortcut-intent-action.md), how intents travel source → root and fire `Action`s; rebindable keystrokes via `ShortcutRegistry`.
- [architecture.md §22 Window Management](architecture.md), modal-vs-modeless, window focus routing.
- [architecture.md §13 Overlay System](architecture.md), overlay stack, click-outside, Escape cascade, focus-restore on dismiss.
- [crates/teksilo-core/src/event_handlers.rs](../crates/teksilo-core/src/event_handlers.rs), `EventHandlers` struct.
- [crates/teksilo-core/src/widget_builder.rs](../crates/teksilo-core/src/widget_builder.rs), blanket-impl builder methods.
- [crates/teksilo-core/src/gesture.rs](../crates/teksilo-core/src/gesture.rs), recognizer state machines.
- [crates/teksilo-core/src/pointer/touch_action.rs](../crates/teksilo-core/src/pointer/touch_action.rs), `TouchAction` / `PanAxes` / `PanClaim` (§4.3).
- [crates/teksilo-core/src/widget_tree/pointer_state.rs](../crates/teksilo-core/src/widget_tree/pointer_state.rs), `effective_touch_action` / `pan_candidates`, the two path folds (§4.3).
- [crates/teksilo-core/src/widget_tree/pointer_router.rs](../crates/teksilo-core/src/widget_tree/pointer_router.rs), the dispatch walk and the sample doors.
- [crates/teksilo-core/src/gesture/sequence.rs](../crates/teksilo-core/src/gesture/sequence.rs), `PointerSequence` and the decision procedure it documents (§4.2).
- [crates/teksilo-core/src/pointer.rs](../crates/teksilo-core/src/pointer.rs), `PointerInfo` / `PointerId` / `EventTime` / `CancelReason`.
- [crates/teksilo-core/src/widget.rs](../crates/teksilo-core/src/widget.rs), `EventContext`.
- [crates/teksilo-widgets-base/src/focus_scope.rs](../crates/teksilo-widgets-base/src/focus_scope.rs), the `FocusScope` traversal-scope wrapper (§6.1).
- [crates/teksilo-core/src/widget_tree/focus_impl.rs](../crates/teksilo-core/src/widget_tree/focus_impl.rs), `cycle_focus` scope-tree traversal and the `view_focus_*` chrome signals (`set_traversal_scope` itself is on `WidgetTree` in `widget_tree.rs`).
