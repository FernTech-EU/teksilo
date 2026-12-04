<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# TitleBar Reference

Teksilo replaces the native OS title bar with a widget-level one when an application opts into custom chrome. The title bar is a single cross-platform widget ([`TitleBar`](../crates/teksilo-widgets-containers/src/title_bar.rs)); the window-manipulation plumbing (drag, zoom, close, inset measurements) lives behind a per-OS trait ([`PlatformTitleBarHost`](../crates/teksilo-core/src/window_chrome.rs)). The widget never touches `NSWindow`, `HWND`, or `xdg_toplevel` directly.

| Layer | Type | Crate | What it does |
|-------|------|-------|--------------|
| **Widget** | [`TitleBar`](../crates/teksilo-widgets-containers/src/title_bar.rs) | `teksilo-widgets` | Lays out the bar, dispatches gestures, renders controls |
| **Host trait** | [`PlatformTitleBarHost`](../crates/teksilo-core/src/window_chrome.rs) | `teksilo-core` | Seam between the widget and the OS |
| **Backends** | `WaylandHost` / `MacOsHost` / `WindowsHost` / `X11Host` | `teksilo-platform` | Concrete per-OS implementations |
| **Resize frame** | [`WindowFrame`](../crates/teksilo-widgets-containers/src/title_bar/window_frame.rs) | `teksilo-widgets` | Optional invisible edge-resize overlay for borderless windows |

The backend is constructed by `WindowManager` when the app opts into custom chrome, and handed to the widget tree. You retrieve it from the root-builder closure and pass it to `TitleBar::new`.

---

## Quick start

<!-- compile-check -->
```rust
use teksilo::prelude::*;
use teksilo::widgets::{Expand, RectWidget, TextWidget, TitleBar, VStack, ZStack};

fn main() {
    TeksiloAppBuilder::new()
        .theme(intui::dark())
        .initial_window(
            WindowConfig::new()
                .title("My App")
                .size(900, 600)
                .decorations(DecorationsMode::CustomChrome)   // opt in
                .root(|tree, _state| {
                    let theme = tree.theme().clone();

                    let title_bar: Box<dyn Widget> = match tree.title_bar_host() {
                        Some(host) => Box::new(
                            TitleBar::new(host)
                                .height(40.0)
                                .background(theme.colors.surface_pressed)
                                .leading(TextWidget::new(lit!("  My App")))
                                .center(TextWidget::new(lit!("drag · double-click to maximize"))),
                        ),
                        // Some configurations have no backend, e.g. X11 with a window manager
                        // that lacks `_NET_WM_MOVERESIZE`, where a borderless window could not
                        // be moved. Always handle the `None` arm.
                        None => Box::new(TextWidget::new(lit!(
                            "(custom chrome unsupported, native decorations)",
                        ))),
                    };

                    let body = Expand::new().child(
                        ZStack::new()
                            .child(RectWidget::new().background(theme.colors.surface_main))
                            .child(TextWidget::new(lit!("body content"))),
                    );

                    let title_bar_id = tree.add_boxed(title_bar);
                    let body_id = tree.add(body);
                    tree.add(VStack::new().spacing(0.0).child(title_bar_id).child(body_id))
                }),
        )
        .run();
}
```

Two entry points matter:

1. [`WindowConfig::decorations(DecorationsMode::CustomChrome)`](../crates/teksilo-core/src/window/config.rs), opts the window into custom chrome.
2. [`WidgetTree::title_bar_host()`](../crates/teksilo-core/src/widget_tree.rs), returns `Option<Rc<dyn PlatformTitleBarHost>>`. `None` means *either* the app didn't opt in *or* the platform has no backend for this window (X11 without a `_NET_WM_MOVERESIZE`-capable window manager). Always handle both arms; a fallback view keeps the app usable on the unsupported path.

Working demo: [`examples/title_bar_demo/src/main.rs`](../examples/title_bar_demo/src/main.rs), `cargo run -p title-bar-demo`.

---

## Layout model

`TitleBar` is a horizontal band with five slots:

```
┌──────────┬───────────┬──────────────────────┬────────────┬──────────────┐
│ leading  │ leading   │   drag region        │  trailing  │   window     │
│ inset    │ slot      │   (center / flex)    │  slot      │   controls   │
└──────────┴───────────┴──────────────────────┴────────────┴──────────────┘
  host-reserved                                                host-rendered
```

- **Leading inset**, `host.reserved_leading_inset()`. Blank. Reserved so the OS can draw over it; on macOS this is where the traffic lights land. Windows/Wayland return `Size::ZERO`.
- **Leading slot**, `.leading(widget)`. App icon, menu bar, title text.
- **Drag region**, the center slot is wrapped in a flex `DragRegion`: unconsumed presses call `host.begin_drag()`, double-clicks toggle maximize via `WindowState::placement`, right-clicks call `host.show_window_menu()`.
- **Trailing slot**, `.trailing(widget)`. Search field, action buttons.
- **Window controls**, min/max/close cluster. Rendered only when `host.renders_custom_controls()` is `true` (Windows + Wayland; never on macOS, the OS traffic lights already cover this).

```rust
TitleBar::new(host)
    .height(40.0)                                 // default: 40 logical px
    .background(theme.colors.surface_pressed)     // default: transparent
    .border(theme.colors.text_secondary, 2.0)     // 1px+ bottom rule
    .leading(leading_widget)                      // accepts a widget or a WidgetId
    .center(center_widget)                        // accepts a widget or a WidgetId
    .trailing(trailing_widget)                    // accepts a widget or a WidgetId
    .close_action(|ctx| ctx.close_window())       // optional override
```

Full builder surface in [title_bar.rs](../crates/teksilo-widgets-containers/src/title_bar.rs).

---

## Per-platform behavior

The widget is identical everywhere; the host decides what renders where. `TitleBar::build` reads `host.reserved_leading_inset()` + `host.renders_custom_controls()` on every rebuild.

| Capability | Wayland | macOS | Windows | X11 |
|---|---|---|---|---|
| `custom_chrome` supported | yes | yes | yes | yes, **if the WM implements `_NET_WM_MOVERESIZE`** |
| `reserved_leading_inset()` | `ZERO` | ~78×22 (traffic-light cluster) | `ZERO` | `ZERO` |
| `renders_custom_controls()` | `true` | **`false`** | `true` | `true` |
| `needs_custom_resize_handles()` | `true` | **`false`** | **`false`** (OS handles via `WM_NCHITTEST`) | `true` |
| `begin_drag()` | winit `drag_window` | winit `drag_window` | winit `drag_window` | winit `drag_window` (EWMH `_NET_WM_MOVERESIZE`) |
| `begin_resize(edge)` | winit `drag_resize_window` | `Unsupported` (NSWindow handles edges) | winit `drag_resize_window` | winit `drag_resize_window` |
| `has_window_menu()` | `true` | `true` | `true` | **`false`**, no OS menu exists; `TitleBar` builds its own |
| `show_window_menu(at)` | xdg-shell `show_window_menu` | no-op (`Ok(())`) | `SendMessage(WM_SYSCOMMAND, SC_KEYMENU)` | `Unsupported` (never called) |
| `update_hit_regions(&HitRegions)` | no-op | no-op | snapshot stored for `WM_NCHITTEST` (logical→physical converted via `GetDpiForWindow`) | no-op |
| Snap-layout flyout (Win11) | n/a | n/a | yes, proc returns `HTMAXBUTTON` for the maximize-button rect | n/a |

### X11: conditional support, and the window menu

X11 has no protocol for "the client draws its own frame". Decorations are
switched off with `_MOTIF_WM_HINTS`, after which `_NET_WM_MOVERESIZE` is the
**only** way the window can be moved or resized, so a window manager that does
not implement it would leave the window borderless *and* immovable. Teksilo
therefore probes before committing: it reads `_NET_SUPPORTED` (after validating
`_NET_SUPPORTING_WM_CHECK` with the spec's two-step self-pointing handshake) on
a short-lived connection of its own, once per process, *before* the window is
created, because the decoration flag has to be chosen at `WindowAttributes`
time. If the probe fails, or no EWMH window manager is running,
`title_bar_host()` returns `None` and the app keeps native decorations.

There is also no *system window menu* on X11: winit's `show_window_menu` is an
empty stub there and `_GTK_SHOW_WINDOW_MENU` is not implemented by KWin
([KDE bug 454756](https://bugs.kde.org/show_bug.cgi?id=454756)). Rather than
leave right-click dead, `has_window_menu()` reports `false` and `TitleBar`
builds an ordinary Teksilo menu (Restore / Maximize / Minimize / Close) driving
the same `WindowState::placement` signals its buttons use. Any future platform
without an OS menu gets the same fallback for free.

Going borderless does **not** cost keyboard window management: Alt+F7 / Alt+F8
and the WM's own window-menu shortcut are global window-manager bindings,
independent of who draws the frame.

On macOS, because `renders_custom_controls()` is `false`, `WindowControls` never enters the tree, the OS's native traffic lights are what you see.

The cluster offers the buttons the window was created with, read from its `WindowState` at build time: a modal dialog has no minimise button (it is minimised and restored with the window it blocks, see [multi-window.md](multi-window.md#modal-dialogs)) and, unless built with `maximizable(true)`, no maximise button, and a window built with `WindowConfig::minimizable(false)` or `maximizable(false)` has no such button. A button left out has no region in `HitRegions`, so Windows reports no `HTMINBUTTON` or `HTMAXBUTTON` there. The X11 fallback window menu leaves out its Minimize and Maximize rows the same way, and a double click on the title bar does not maximise a window with no maximise button. macOS's traffic lights follow the same flags through the OS.

Window minimize / maximize / close are **not** trait methods. They flow through [`WindowState::placement`](../crates/teksilo-core/src/window/state.rs) (a `Signal<WindowPlacement>`) and `WindowState::close`, `WindowControls` mutates these and the app-level [`apply_window_command`](../crates/teksilo-app/src/window_manager.rs) translates each `WindowCommand` into the matching winit call. OS-initiated changes flow back via `set_placement_from_os` (re-entrancy guarded).

---

## `PlatformTitleBarHost` trait

Full signature in [teksilo-core/src/window_chrome.rs](../crates/teksilo-core/src/window_chrome.rs). The trait is intentionally `!Send + !Sync` (it owns platform-handle `Rc`s) and is passed around as `Rc<dyn PlatformTitleBarHost>`.

| Method | Purpose |
|---|---|
| `reserved_leading_inset() -> Size` | Blank leading-edge area the OS draws over (macOS traffic lights); `ZERO` elsewhere |
| `reserved_trailing_inset() -> Size` | Reserved trailing-edge area (always `ZERO` today) |
| `renders_custom_controls() -> bool` | Whether the widget should draw min/max/close |
| `needs_custom_resize_handles() -> bool` | Whether the app should install a `WindowFrame` overlay |
| `begin_drag() -> Result<(), PlatformError>` | Start interactive window move |
| `begin_resize(ResizeEdge) -> Result<(), PlatformError>` | Start interactive resize from an edge/corner |
| `show_window_menu(Point) -> Result<(), PlatformError>` | Show the system window menu |
| `update_hit_regions(&HitRegions)` | Per-frame snapshot of drag + button rects; only the Windows backend uses it (`WM_NCHITTEST`) |
| `title_bar_widget_id(ControlTarget) -> Option<WidgetId>` | Resolve a button target to its widget id; Windows uses this to route synthetic taps from `WM_NCLBUTTONUP` |
| `set_button_hover(ControlTarget, bool)` | Inject non-client hover from `WM_NCMOUSEMOVE` (Windows) |
| `register_hover_signal(ControlTarget, Signal<bool>)` | `WindowControls` registers the per-button hover signal at build time so the host can drive it |

Window-state mutations (minimize, maximize, close) are **not** trait methods. The widget tree mutates `WindowState::placement` / `WindowState::close` directly; the app-level `apply_window_command` translates them into the matching winit calls. This means a custom `close_action` override on `TitleBar` is honoured on every backend including Windows, the `ControlButton`'s `on_tap` runs the override regardless of how the click arrived (widget tree or synthetic tap from the wndproc).

`PlatformError::Unsupported` vs `PlatformError::Os(String)`, `Unsupported` means the platform has no way to do it (`begin_resize` on macOS); `Os(String)` means the OS call failed at runtime. The string is for logs, not programmatic matching.

### `Widget::after_paint` aggregation

`TitleBar` overrides [`Widget::after_paint`](../crates/teksilo-core/src/widget.rs) (gated on `wants_after_paint() == true`) to publish a single complete `HitRegions` snapshot per frame. The hook receives a read-only [`WidgetTreeView`](../crates/teksilo-core/src/widget.rs) so the parent can read the resolved bounds of memoised descendants, the drag region and the three `ControlButton`s registered by `WindowControls` via a shared layout sink. Wayland and macOS hosts ignore the published payload (their `update_hit_regions` is a no-op); the Windows host converts logical→physical via `GetDpiForWindow(hwnd)` and stores the snapshot under a `Mutex` for `WM_NCHITTEST` to consume.

This is also why per-button publishing from `ControlButton::paint` would be wrong: `update_hit_regions` is replace-semantics, so concurrent publishes by sibling controls would each clobber the previous payload. Aggregation in the parent is the only correct approach.

---

## The close action

The close button on `WindowControls` has two paths:

1. **Default**, the button's `on_tap` calls [`EventContext::close_window`](../crates/teksilo-core/src/widget/event_context.rs), the guarded close: the window's close guard runs first and may refuse or answer later with a `CloseDecision`, and a window a modal dialog blocks brings the dialog forward and closes nothing (see [multi-window.md](multi-window.md), "Intercepting close / quit"). The app carries the request out after the handler returns.
2. **Override**, `TitleBar::close_action(|ctx| …)` replaces the default `on_tap` entirely. Useful when the app wants to confirm unsaved work first, or to send an `Intent` for a root-level `Action`:

```rust
TitleBar::new(host).close_action(|ctx| ctx.close_window())
// or:
TitleBar::new(host).close_action(|ctx| ctx.send_intent(AppIntent::RequestQuit))
```

The override fires on **every** backend including Windows: when the OS reports `WM_NCLBUTTONUP` over the close-button rect, teksilo-platform posts a `TitleBarSyntheticEvent` through `AppEvent::External`, the dispatcher resolves the button's `WidgetId` via `host.title_bar_widget_id(Close)`, and `WidgetTree::synthesise_tap` runs the same `on_tap` handler the override installed.

Neither path runs while an in-window modal is open: the button then closes the modal as Escape would, as `Alt+F4` and the OS close button do (see the next section).

---

## Under an in-window modal

A modal's scrim covers the whole window, title bar included, and dims it, but the title bar stays live, as the window system's frame does above a dialog: the window drags by the drag region, a double click maximises, the minimise and maximise buttons work, the close button closes the modal (above), and a `WindowFrame`'s resize edges still resize. What the app put in the bar (the leading and trailing slots, a control in a `DeadZone` in the centre) stays behind the modal with the rest of the app, and a press on passive app content in the drag region (a title) moves the window without reaching that content.

The title bar's own widgets mark themselves with `HandlerSet::window_chrome()` (`DragRegion`, each `ControlButton`, each `ResizeStrip`), and the hit test lets a point through a modal's scrim, or a modal shown without one, to the nearest such node above what it lands on, unless a gesture dead zone is on the way (`WidgetTree::window_chrome_under_modal`). On Windows the scrim is left out of the overlays `after_paint` carves out of the caption (`WidgetTreeView::overlay_rects_over_chrome`), so the OS keeps dragging and keeps answering the caption buttons; a dead zone is still a hole, and the scrim takes what lands there. The overlay rects count a pass-through overlay (a text field's touch layer, which covers the whole window) only by what in it is not pass-through, its visible handles.

libadwaita and WinUI make the same split: libadwaita's dialog dim is a window handle, so a window with a dialog open still drags, and WinUI keeps its caption buttons working above a `ContentDialog`. Both block the app's own content in the title bar.

---

## Reactive maximize

`TitleBar` derives the maximize signal from the hosting window's [`WindowState::placement`](../crates/teksilo-core/src/window/state.rs):

```rust
let is_maximized_signal = ctx
    .window()
    // Fullscreen offers Restore too.
    .map(|w| w.placement().map(|p| p.is_maximized() || p.is_fullscreen()))
    .unwrap_or_else(|| Signal::new(false));
```

End-to-end flow:

```
user clicks maximize ─► ControlButton on_tap fires:
                       w.placement().set(Maximized | Floating)
                                                    │
                                                    ▼
                  observer enqueues WindowCommand::SetPlacement(...)
                                                    │
                                                    ▼
              WindowManager::drain_window_commands → apply_window_command
                                                    │
                                                    ▼
                                    winit `set_maximized(true|false)`
                                                    │
                                                    ▼
                       OS zooms, fires WindowEvent::Resized
                                                    │
                                                    ▼
              TeksiloAppHandler::window_event → set_placement_from_os(...)
                                  (re-entrancy guarded, observers don't echo)
                                                    │
                                                    ▼
                       placement signal flips → Switcher swaps glyph
                                  (currently both children render □, see below)
```

OS-initiated maximizes (macOS green-light zoom, Windows drag-to-top snap, Wayland `xdg_toplevel.state` changes) all flow through the same `WindowEvent::Resized` arm, so the placement signal is always consistent with the OS. Applications can subscribe to drive their own iconography from the same signal.

> **macOS caveat.** `NSWindow.isZoomed` tracks traffic-light zoom only. Native fullscreen (green light + Option, or `-[NSWindow toggleFullScreen:]`) puts the window on its own Space and leaves `isZoomed` false; it reads as `WindowPlacement::Fullscreen`, which the maximize button treats as maximized (it offers Restore).

> **Glyph fallback.** Both Switcher children currently use `□` (U+25A1, Geometric Shapes). The semantically nicer "two stacked squares" glyphs (`❐` U+2750 Dingbats, `⧉` U+29C9 Math Symbols, `🗗` U+1F5D7 Symbols and Pictographs) and even neighbouring Geometric Shapes glyphs like `▭` U+25AD all render as missing on Windows because text-typeset's font fallback chain only reliably hits `□` from Segoe UI's basic geometric coverage (same root cause as the close button using U+00D7 instead of U+2715). State is still distinguished by the OS window itself, the action toggling correctly via `WindowState::placement`, and the reactive a11y name (`Maximize` / `Restore` via `tr_widget!`). A future pass can swap to custom rect-primitive icons to restore the visual delta.

---

## `WindowFrame`: edge resize for borderless windows

On Wayland and X11 (with custom chrome), a borderless window has no OS-drawn frame, so nothing catches clicks at the 1-pixel edge for a resize. [`WindowFrame`](../crates/teksilo-widgets-containers/src/title_bar/window_frame.rs) solves that with an invisible overlay of resize strips along the four edges and four corners.

```rust
match tree.title_bar_host() {
    Some(host) if host.needs_custom_resize_handles() =>
        tree.add(WindowFrame::new(host).thickness(6.0).content(inner)),
    _ => inner,                            // macOS, or no host
}
```

Gate on `needs_custom_resize_handles()`; on macOS `NSWindow` still services edge resize even with `titlebarAppearsTransparent + fullSizeContentView`, and installing the overlay would fight the OS.

Content fills the whole window, the strips sit *on top*. Hit-testing walks children in reverse insertion order so strips win clicks within `thickness` pixels of an edge; interior clicks fall through to the content. Default thickness 6 logical pixels, matching the common Windows 11 / GNOME convention.

Builder: `.new(host)` → `.thickness(f32)` → `.content(widget)` (accepts a widget or a `WidgetId`) / `.content_boxed(Box<dyn Widget>)`.

---

## Touch: grab sizes, the multi-contact guard, and the Wayland limitation

### The 6 dp visual is preserved exactly

Every grip in the window chrome, the `Splitter` gutter, the `DockResizeHandle`, the `WindowFrame`'s resize strips and corners, is painted **6 dp at every density**. None of them is routed through the density `dp` floor, because a strip is an overlay drawn over the window's own edge and a gutter is space taken from the panes either side: widening the paint would eat content rather than empty space. A Compact build renders byte for byte what it always did.

What a finger gets instead is `Widget::hit_outset`, consulted inside the exact hit-test pass. The arena offers an outset-declaring child the press against its *inflated* bounds **before** the ordinary reverse-sibling walk, which is why a widened gutter beats the panes painted on top of it rather than losing to whichever is last. Nothing about it touches layout: no rectangle moves, nothing repaints differently, and `place_children` is not consulted.

The band is `TargetRole::Target`'s floor. Two shapes, because the two situations differ:

| Grip | Painted | Band (Compact) | Band (Comfortable) | Band (Touch) | Inflation |
|---|---|---|---|---|---|
| `Splitter` gutter | 6 dp | 24 dp | 32 dp | 44 dp | **9 / 13 / 19 dp each side**, the gutter lies *between* two panes, so both halves are reachable and the shortfall is split |
| `DockResizeHandle` | 6 dp | 24 dp | 32 dp | 44 dp | as above, also an interior divider |
| `WindowFrame` edge strip | 6 dp | 24 dp | 32 dp | 44 dp | **18 / 26 / 38 dp** on both sides of the thickness axis; the outward half falls off the window and is discarded by the parent's clip, so the *reachable* band is `thickness + inward` = the target size, all of it inward |
| `WindowFrame` corner | 6 × 6 dp | 24 dp | 32 dp | 44 dp | as the edge, but on all four sides, both axes are the diagonal grab |

Three rules the numbers obey:

- **Zero for a precise pointer, at every density.** A mouse hot-spot is exact and occludes nothing; widening its targets would steal presses from the panes and the content. Every band above is `PointerKind::is_direct()`-only.
- **`dp` is a floor, so an already-generous grip earns nothing.** A theme that paints a 32 dp gutter gets no outset at Compact at all.
- **The outset is silenced wherever the grip would refuse the press**, a disabled splitter handle, a handle parked because a neighbouring pane is hidden. A widened node that then ignores the press is a hole punched in whatever is behind it.

An edge strip never inflates along its own length: that would reach past the window corner into the adjacent edge, which the corner cells already serve. Where two bands overlap the arena settles them by distance to each grip's own uninflated rectangle, not by sibling order, so the midpoint between two adjacent grips belongs to the nearer one.

### The multi-contact guard

`PlatformTitleBarHost::begin_resize` hands the window to the compositor for the rest of the gesture, and a splitter or dock drag captures an anti-jump offset measured from the pressing pointer's position. Both must therefore serve exactly one contact.

`MultiContact::First` governs the **gesture arena**, not raw pointer dispatch, so a second finger's `PointerDown` still reaches a widget's `on_pointer_event`. Each of the three grips gates that press on `ctx.pointer().primary`:

- a **`ResizeStrip`** refuses to ask for a second interactive resize against a live one;
- a **`SplitterHandle`** and a **`DockResizeHandle`** refuse to recapture the drag offset, without the gate the first finger's next move would be measured against the intruder's position and the divider would leap by the distance between them. (`owns_pointer` already stops the intruder's *moves*; it is the press that does the damage.)

A mouse is always primary, so none of these gates ever fires for one. Per W3C Pointer Events, a lifted primary does not hand the role on mid-sequence, so after a two-finger touch the surviving contact cannot start a resize, release and press again.

### Wayland: a finger cannot move the window, and that is not a to-do

`BackendCaps::touch_window_drag` is **`false` on every platform**, Wayland included. `xdg_toplevel::move` needs a serial from an input event on a toplevel the compositor agrees the client owns, and winit 0.30's `drag_window` harvests a *pointer* serial internally, a finger cannot reach it however the app asks. The request would not fail loudly; the compositor drops a request whose serial does not match, so calling it anyway would be a silent no-op.

`DragRegion` therefore does not call `begin_drag` for a direct pointer. The finger's route is a **long press**, which asks the platform for its system window menu (`xdg_toplevel.show_window_menu` on Wayland), and that menu's **Move** entry is how a finger moves the window. It is also the WCAG 2.5.7 single-pointer alternative to the dragging operation. A mouse reaches the same menu with the secondary button, unchanged.

Where the platform has no window menu of its own, X11, where winit's `show_window_menu` is an empty stub and `_GTK_SHOW_WINDOW_MENU` is unimplemented by KWin, the fallback menu is `DragRegion`'s own `.context_menu(..)` factory, opened through the framework's long-press context-menu route rather than through a second copy of the opening machinery. That fallback menu has no Move entry today; X11's window manager keyboard bindings (Alt+F7 / Alt+F8) remain available regardless of who draws the frame.

**Be honest about what the tests prove.** A headless test drives a fake `PlatformTitleBarHost`, which will happily record a `begin_drag` a compositor would have ignored, so no test in the suite can detect the real Wayland failure. What the suite pins is the *policy*: that `DragRegion` does not ask, and that the long press asks for the menu instead. Confirming that a finger really can move a window through the menu on a live compositor is a hardware-checklist line.

### Telling the OS the same number

Where the window manager answers the resize hit test itself, Windows, through `WM_NCHITTEST`, the frame's strips never see the press, so the two layers must agree about the band or a finger lands in the gap between them.

`WindowFrame` publishes its **coarse** band (the widened one, in logical pixels) as `HitRegions::resize_borders` from its own `after_paint`, every frame. `HitRegions` is a whole-snapshot channel with one aggregator per window, `TitleBar::after_paint` collects the drag region, the dead-zone holes and the three control buttons, so the two are told apart **by shape**: a payload carrying a non-zero `resize_borders` and nothing else is a *band update* and writes only that field; anything else replaces the snapshot whole. The aggregator never produces the first shape (it builds from `HitRegions::new()` and leaves the band zero), including for the deliberately empty snapshot it publishes to *clear* its regions when the control cluster is hidden. `after_paint` is post-order, so wrapping the title bar, the canonical `WindowFrame::content(VStack { TitleBar, body })`, puts the band update after the aggregate every frame.

The Windows proc then resolves the band per edge with `title_bar_host::resize_band`:

- **a precise pointer gets `SM_CXPADDEDBORDER + SM_CXFRAME` exactly**, so an 8 px border does not become 24 px for every window edge in the app;
- **a coarse one** (`GetCurrentInputMessageSource` reporting `IMDT_TOUCH` / `IMDT_PEN`) takes the published band where it is wider;
- **the band never shrinks**, a published value narrower than the OS metric is ignored, so a frame built with a 2 dp strip cannot take away resize area the window manager was already giving.

When the source cannot be read, `WM_NCHITTEST` sent by `DefWindowProc`'s own mouse tracking rather than by a real input packet, the answer is "precise", so the fallback is the metric the window has always used.

---

## Windows backend

The Windows host extends the DWM-drawn frame into the client area with a 1-pixel top inset (the magic value that preserves Win11's rounded corners, `0` gives square corners), then installs a `SetWindowSubclass` proc on the HWND to intercept the non-client messages that would otherwise hand control back to the OS frame. winit's own wndproc was registered at class-registration time via raw `SetWindowLongPtrW` and runs first; the comctl32 subclass chain fires after and falls through to `DefSubclassProc` for messages we don't intercept. AccessKit's `WM_GETOBJECT` subclass is a separate slot and they coexist.

**Messages the proc handles:**

- `WM_NCCALCSIZE`, zero non-client insets so the client area covers the full window. When `IsZoomed` is true, restore the system `SM_CXFRAME + SM_CXPADDEDBORDER` insets and clamp to the monitor work area so the maximized window doesn't cover the taskbar.
- `WM_NCHITTEST`, return `HTLEFT` / `HTTOP` / corner codes for the outer N pixels (so the OS handles the resize loop natively, with the right cursor and snap behavior), N being `resize_band(os_metric, published, coarse)`, which is the OS metric exactly for a mouse and the widget layer's published coarse band for a finger or a pen; `HTCAPTION` for the widget's drag region, and `HTMINBUTTON` / `HTMAXBUTTON` / `HTCLOSE` for the control-button rects. Returning `HTMAXBUTTON` is what makes Win11 show the snap-layout flyout on hover. `no_drag` holes are tested **before** the button and drag rects and return `HTCLIENT`, they carve out both the dead-zoned interactive controls the app placed inside the caption *and* any overlay floating over it (a revealed hamburger menu bar, a tall modal), which must win over every chrome rect beneath it.
- `WM_NCLBUTTONDOWN` over a button hit code, return 0 to prevent `DefSubclassProc` from entering its built-in press-tracking modal loop, which would otherwise consume the matching `WM_NCLBUTTONUP` itself (user-visible symptom: the button appears to need a double-click).
- `WM_NCLBUTTONUP` over a button hit code, post a [`TitleBarSyntheticEvent`](../crates/teksilo-core/src/window_chrome.rs) through `AppEventProxy::send_external_boxed`. The teksilo-app dispatcher resolves the matching `WidgetId` via `host.title_bar_widget_id(target)` and calls `WidgetTree::synthesise_tap` to run the button's `on_tap` handler. `close_action` overrides fire here.
- `WM_NCMOUSEMOVE` / `WM_NCMOUSELEAVE`, post `TitleBarHoverEvent` for the same reason. The host writes the matching `Signal<bool>` (registered by `WindowControls` via `host.register_hover_signal(...)` at build time); an effect inside `ControlButton` maps the bool to its visual `bg_signal`, so OS-driven hover renders identically to widget-tree hover.
- `WM_DPICHANGED`, re-call `DwmExtendFrameIntoClientArea` so rounded corners survive a DPI change (winit handles the resize but doesn't re-extend). Falls through to `DefSubclassProc` for the rest.
- `WM_NCPAINT` / `WM_NCACTIVATE`, return early (`0` and `TRUE` respectively) so DWM doesn't paint legacy caption-button artwork over our pixels and the frame doesn't flicker on focus changes.

**Hit-region snapshot.** `TitleBar::after_paint` publishes a single complete `HitRegions` per frame. Wayland and macOS backends ignore it; the Windows host converts the logical-pixel rects **and the resize band** to physical pixels via `GetDpiForWindow(hwnd)` and merges into a `Mutex<HitRegions>` shared with the proc (`merge_hit_regions`: a band-only payload updates only `resize_borders`, anything else replaces the snapshot whole, see "Telling the OS the same number" above). The proc takes the lock **once** per message, so the band that decides the edges and the rects that decide everything after them cannot disagree; if it's contended (re-entry via `SendMessage`) there is no snapshot and no band, so the OS metric stands and the message falls through to `HTCLIENT` rather than blocking the message pump.

```rust
pub struct HitRegions {
    pub minimize: Option<Rect>,
    pub maximize: Option<Rect>,
    pub close: Option<Rect>,
    pub minimize_id: Option<WidgetId>,
    pub maximize_id: Option<WidgetId>,
    pub close_id: Option<WidgetId>,
    pub drag: Vec<Rect>,                    // multiple → non-rectangular drag
    pub no_drag: Vec<Rect>,                 // holes: HTCLIENT wins over everything
    pub resize_borders: ResizeBorders,      // per-edge widths, the coarse grab band
}
```

The `Vec<Rect>` for drag lets apps split the drag band around a centered search field or title pill without losing draggability. `no_drag` collects the holes `after_paint` carves back out of the published chrome, from two sources: every [`DeadZone`](../crates/teksilo-widgets-base/src/primitives/dead_zone.rs)-marked control inside the drag region (clipped to the drag rect), and every interactive overlay's intersection with the title bar strip, an overlay floats above the chrome in widget land, so the wndproc tests these holes before the button rects as well as before `drag`. A modal's scrim makes no hole (the chrome stays live under it), and a pass-through overlay makes holes only where something in it takes a press: a text field's full-window touch layer counted whole made the whole strip a hole, so Windows got `HTCLIENT` everywhere and showed no Snap layouts. The overlay half is what makes a hamburger `MenuBar`'s revealed bar clickable on Windows: it is an overlay anchored outside the drag region, so no `DeadZone` walk can reach it, and without the hole its menu titles over the caption would return `HTCAPTION` and drag the window instead of opening. The `*_id` companions are the routing target for synthetic-tap forwarding. `maximize_id` specifically points to the **Switcher** wrapping the two glyph buttons (not to either glyph child): the inactive Switcher child is dormant and reports `Rect::ZERO`, but the Switcher container itself is always laid out by the parent HStack, so its bounds are stable across the floating ↔ maximized swap. `WidgetTree::synthesise_tap` dispatches the click at the Switcher's bounds-center, and the normal hit-test routing then delivers it to whichever child is currently visible.

---

## File reference

Widget layer:
- [crates/teksilo-widgets-containers/src/title_bar.rs](../crates/teksilo-widgets-containers/src/title_bar.rs), `TitleBar` builder + layout
- [crates/teksilo-widgets-containers/src/title_bar/controls.rs](../crates/teksilo-widgets-containers/src/title_bar/controls.rs), `WindowControls`, `ControlButton`
- [crates/teksilo-widgets-containers/src/title_bar/drag_region.rs](../crates/teksilo-widgets-containers/src/title_bar/drag_region.rs), `DragRegion`
- [crates/teksilo-widgets-containers/src/title_bar/window_frame.rs](../crates/teksilo-widgets-containers/src/title_bar/window_frame.rs), `WindowFrame`
- [crates/teksilo-widgets-containers/src/title_bar/resize_strip.rs](../crates/teksilo-widgets-containers/src/title_bar/resize_strip.rs), `ResizeStrip` and its grab band
- [crates/teksilo-widgets-containers/src/splitter/handle.rs](../crates/teksilo-widgets-containers/src/splitter/handle.rs), the `Splitter` gutter's grab band
- [crates/teksilo-widgets-containers/src/docking/resize_handle.rs](../crates/teksilo-widgets-containers/src/docking/resize_handle.rs), the dock divider's grab band

Core trait:
- [crates/teksilo-core/src/window_chrome.rs](../crates/teksilo-core/src/window_chrome.rs)

Backends:
- [crates/teksilo-platform/src/title_bar_host.rs](../crates/teksilo-platform/src/title_bar_host.rs), factory
- [crates/teksilo-platform/src/title_bar_host/macos.rs](../crates/teksilo-platform/src/title_bar_host/macos.rs)
- [crates/teksilo-platform/src/title_bar_host/wayland.rs](../crates/teksilo-platform/src/title_bar_host/wayland.rs)
- [crates/teksilo-platform/src/title_bar_host/windows.rs](../crates/teksilo-platform/src/title_bar_host/windows.rs)
- [crates/teksilo-platform/src/title_bar_host/x11.rs](../crates/teksilo-platform/src/title_bar_host/x11.rs)

App integration:
- [crates/teksilo-app/src/app.rs](../crates/teksilo-app/src/app.rs), `TeksiloAppBuilder`, `CloseWindowRequest`
- [crates/teksilo-app/src/window_manager.rs](../crates/teksilo-app/src/window_manager.rs), host construction + `WindowEvent::Resized` hook
- [crates/teksilo-core/src/widget_tree.rs](../crates/teksilo-core/src/widget_tree.rs), `WidgetTree::title_bar_host`

Demo:
- [examples/title_bar_demo/src/main.rs](../examples/title_bar_demo/src/main.rs)
