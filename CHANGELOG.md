<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Changelog

All notable changes to Teksilo are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/) —
though pre-1.0, so breaking changes can land in a minor bump. `release.toml`
keeps every workspace crate on one shared version; entries below are grouped
by crate for clarity, not because crates version independently.

## [Unreleased]

### Added

#### Platform

- **A two-finger pinch on a touchpad works on Wayland**, where the compositor
  reports it: it zooms and turns what a pinch already zoomed and turned on macOS
  and on a touchscreen, in every widget with an `on_pinch`, with nothing to
  change in the application. X11 and Windows still send none. See
  `docs/touch-and-pen.md` for what each platform reports.

### Changed

#### Core

- **A touchpad pinch stays with the widget it began on**, also on macOS: when
  its centre leaves that widget, the widget still hears the rest and the end. If
  the widget is hidden, disabled or covered by a modal meanwhile, it hears
  `PinchPhase::Cancelled`.

## [0.34.0] - 2027-01-01

### Added

#### Widgets

- **`AnchorLayer` holds real widgets at points you compute**, over a
  `LiveImage`, a chart, a map or a 3D view. An `AnchorItem` is a widget and a
  function from the layer's size to its point (`Anchor::At` or
  `Anchor::Hidden`). Name the signals it reads with `track`: the widgets follow
  without being rebuilt, so a field keeps its focus and its text. `items`
  follows a list of keys, one widget per key. `AnchorPlacement` puts a widget on
  its point, above, below or beside it; `AnchorOutside` holds it at the edge
  or lets it go when its point leaves, unless the user is working in it.
  Presses beside the widgets reach what is underneath.
  See `docs/layout-primitives.md`, section 5.7.
- **`GpuView`, a widget an application draws with wgpu**: a 3D or CAD view, a
  map, a point cloud. New crate `teksilo-gpu`, behind the `gpu-view` feature,
  which is off by default. The renderer gets the window's device and a target
  of the widget's size, with depth, stencil and 4 samples on request, and runs
  only when something it shows has changed. At rest a view keeps its picture on
  the GPU, without the depth and the samples. Menus, panels and `AnchorLayer` widgets
  go over it as over any widget, and an error in the renderer is the view's
  alone; a renderer can also refuse a GPU that lacks what it needs.
  `GpuFrame::read_back` gives the UI thread bytes from the GPU, such as the object
  under the pointer, while the window rests. `GpuViewHandle::export` draws the
  picture at any size into an image, in tiles, for a printer or a thumbnail. A
  `GpuCanvas` is a sheet of Teksilo's text, icons and shapes that the renderer samples as
  a texture, for labels that the model hides or that lean with it.
  `TeksiloAppBuilder::gpu_request` asks for optional GPU features and larger limits,
  given where the GPU has them. See `docs/gpu-view.md`.
- **A kit for `GpuView`**, `teksilo::gpu::kit`, behind the `gpu-kit` feature: new
  crate `teksilo-gpu-kit`. `Orbit` is a camera that turns around a point, and
  `OrbitInput` gives it the mouse, the fingers, the pen and the keys. `Lines`
  have any width and round ends, `Mesh` is lit, `Grid` follows the camera. A
  `Palette` names 16 looks in the theme's colors, so that a theme, high contrast
  and an unfocused window change the picture without sending the model again.
  `Points` are discs or lit balls, and `Labels` are text that a nearer object
  hides; `Look::in_front` shows any of them through what hides it. `Motion` says
  when the camera moves, for a lighter picture meanwhile.
  In two dimensions, `PanZoom` is the camera of a plan, two `Axis` are the one of
  a timeline, with a unit for each direction, and `PanZoomInput` moves both.
  `Rects` are rectangles with round corners, and `IdPick` asks the GPU what is
  under the pointer.
  The units are drawn in the application's own renderer, between its own
  shaders. See `docs/gpu-view.md`, "The kit".
- `GpuTarget::new`, for a renderer drawn without a view, as in a test.

#### Core

- **A screen reader and the keyboard reach what a picture shows.**
  `AccessObjects` lists the objects of a widget that paints a whole scene, a
  `GpuView` or any other, each an `AccessObject` with a name, a place, a value
  and actions; `.access_objects(&objects)` attaches it. A moving camera costs
  nothing: the objects are published once it is still. `handle_key` travels
  among them with the arrows, Page Up and Page Down. See
  `docs/accessibility-overrides.md`.
- `.context_menu_on_release()`: the context menu waits for the right button to
  come up, so that the same button can also drag.
- `.endless_drag()`: the edge of the screen does not stop a mouse drag that
  turns or pans a view. The pointer is hidden meanwhile, and comes back where it
  was pressed. See `docs/events-and-gestures.md`.
- `WidgetBuilder` has `on_access_action_request`, which was only there after
  another builder method.

#### Examples

- `cargo run -p cad-view`: a part drawn with wgpu, to orbit, pick and edit
  through fields that stand on it, by pointer, keyboard or screen reader.
- `cargo run -p timeline`: an hour of sound on 24 tracks, drawn with one
  `GpuView`. Clips are moved, trimmed, renamed and read one by one.
- `cargo run -p floor-plan`: over 100 000 walls drawn by a `GpuView` under a
  `SceneView` that holds the walls being changed and the notes. The plan is
  exported in A1 at 300 dots per inch.
- `cargo run -p mind-map-3d`: a thousand nodes in depth beside their outline,
  with their names in the picture. Nodes are added, renamed where they are,
  removed and read one by one while the camera turns.
- `cargo run -p point-cloud --release`: a scan of five million points, which
  comes in tiles from a thread, and distances measured between them by pointer or
  keyboard.

### Changed

#### Core

- **Breaking.** `SyntheticKind` is `#[non_exhaustive]`: a `match` on it needs a
  wildcard arm.

#### Workspace

- **Teksilo renders with wgpu 31.0.1.** An application that uses the device or
  the types of Teksilo's renderer has to move to it too.

#### Platform

- `PlatformWindow::renderer()` and `renderer_mut()` return an `Option`: a window
  has no renderer between letting go of a lost GPU and opening another.

### Fixed

#### Platform

- **An application goes on after the GPU is lost**: a driver update or reset, a
  GPU unplugged. Every window opens it again and draws as before. They used to
  stay frozen and keep a processor core busy. In a debug build,
  `TEKSILO_LOSE_GPU=<seconds>` loses it on purpose.
- **On Windows, text typed by another program reaches the focused field**: a text
  expander, an on-screen keyboard, a remote desktop, anything that types with
  `SendInput` and `KEYEVENTF_UNICODE`, emoji included. It was ignored.

#### Rendering

- **A `SceneView` full of rectangles and shapes is drawn many times faster**: 10 000
  items take the renderer 1.6 ms a frame instead of 52 ms on a laptop's integrated
  GPU. So is anything painted under many transforms.

#### Core

- **Menus, lists, popovers and tooltips open beside their widget in a panned
  or zoomed `SceneView`**, and under any other transform (`Scale`, `Rotate`).
  They opened where the widget would have been without it. One that is open
  now follows its widget when the view is panned or zoomed.
- Under such a transform, the keyboard context menu, drops and clicks outside a
  menu also go by where the widget is drawn, and screen readers are given the
  right place for the rows of an open menu.
- A tooltip no longer covers the list, popover or menu its own control has
  open, and a click that gives a control focus no longer brings its rich
  tooltip up.
- **A drag that is interrupted reports `DragPhase::Cancelled` to `on_drag`**, as
  documented: when a dialog opens, the window loses the focus or the system
  takes the touch. It reported nothing, and what was dragged stayed as it
  was. A drag that `start_drag` turned into a drag and drop reports nothing more
  to `on_drag`, even when Escape ends it with the button still down.
- In the same cases, a pinch of two fingers reports `PinchPhase::Cancelled` to
  `on_pinch`.

#### Widgets

- In a panned or zoomed `SceneView`, the input method and the system's text
  services find the caret of `TextInput`, `RichTextEditor`, `CodeEditor` and
  `Terminal` where it is drawn, touch selection acts on the text under the
  finger, the value a `Slider` shows sits over its thumb, and the page of a
  `WebView` follows the view and hides under a menu that covers it.
- Selection handles, the selection toolbar and the input method's window follow
  the text when a scroll area, a panned `SceneView` or the editor's own scroll
  moves it, in every text widget; `Terminal`'s handles follow a pan. They stayed
  where the text had been. Scrolled out of view, the handles and the toolbar
  are hidden, and they come back with the text.
- In a `CodeEditor`, `PlainTextEditor` or `LogView` scrolled down, the
  selection handles, the input method's window and the completion list are
  beside their text. They were higher by as much as the view was scrolled.
- Holding a finger on the text of a `TextInput` or the number of a `SpinBox`
  selects the word and shows its handles. It did nothing in either.
- **A `PasswordField` with `RevealMode::Hold` always hides the password again**
  when the press ends. It stayed readable when the mouse or the finger was
  released outside the eye, when the system took the touch away, or when the
  field was disabled meanwhile. A second finger on the eye no longer hides it.
- **The character that opens a cell's editor is typed in it**, in place of the
  cell's text, in a `TableView` and a `TreeTableView` column with
  `EditTriggers::ANY_KEY`. It was lost, with those typed right after it.
- **When the editor of a cell closes, a `TableView` and a `TreeTableView` have the
  keyboard again.** With a filterable column, it went to the filter button in the
  header, and F2 and the arrows did nothing.
- `TextWidget::on_link_hover` reports the end of the hover when the pointer goes
  from a link straight out of the text, and the cursor is an arrow again.
- When a drag is interrupted, a `SceneCard` goes back to its place, the selection
  rectangle of a `GridView` disappears, and the thumb of a `ScrollBar` and the
  cursors of a `ColorPicker` are let go.
- A card of a `SceneView` stays while a menu or a popover opened on it has the
  focus, even when the view is panned away from it.
- **A press that is interrupted ends what it was doing.** When a dialog opens,
  the window loses the focus or the system takes the pointer, the text fields,
  the editors, `LogView` and `Terminal` no longer go on selecting with no button
  down, nor the editors and `LogView` scrolling; a picture being resized in a
  `RichTextEditor` keeps its size; a column being resized in a `TableView` or
  `TreeTableView` loses its guide, and a column pressed on is not picked up; the
  handle of a `Splitter` or of a `DockingLayout` no longer looks pressed, and
  its next drag starts from where it is. `Terminal` also reports the release to
  a program that follows the mouse, and reports it too when the button is let go
  of outside the terminal.
- **A widget disabled while it is pressed is told that the press is over**, with
  `DragPhase::Cancelled` and a `PointerCancel` in place of the release: a field
  disabled during a selection no longer goes on selecting once it is enabled
  again, and a `Slider` no longer looks dragged.

#### Scene

- `DragMode::ScrollHandDrag` pans a `SceneView` that selects nothing. It did
  nothing until a selection mode was set.
- In that mode the handles and the frame of `SceneView::transform_controller`
  can be dragged. They were painted, with their cursor, and a press on them
  panned the view.
- A screen reader hears that Alt with an arrow moved the selected items. It was
  silent.

#### Charts

- The tooltip and the highlighted mark of a `BarChart`, `LineChart` or
  `PieChart` go away when the mouse leaves the chart. They stayed until it came
  back.
- **The title of the y axis of a `BarChart` or a `LineChart` is drawn on its side**,
  whole, beside the tick labels. It was drawn across them and cut at the edge of
  the chart.
- The title of the x axis is under the category labels when they are tilted, and
  when `show_axis_line(false)` hides the line. It was drawn over them.

#### Automation

- A screenshot of one node, and the inspector's outlines, follow the widget to
  where it is drawn.

#### Examples

- The shortcuts of `multi-window` and `shortcuts-demo`, and Ctrl+Q in
  `widget-catalog`, work before anything has the focus.
- A stroke of `scene-ink` keeps its width where it turns sharply, while it is
  being drawn and once it is dry. Released outside the page or the window, it ends
  there.

## [0.33.1] - 2026-12-31

### Fixed

#### Workspace

- 0.33.0 was tagged but never published to crates.io: its checks failed on
  two lints new in Rust 1.101. This release is 0.33.0 with those fixed, so
  everything listed under 0.33.0 arrives with it.
- The lockfile moves past the security advisories against zbus, serde_json,
  curve25519-dalek and p521.

## [0.33.0] - 2026-12-31

### Added

#### Platform

- **The primary selection, on X11 and Wayland.** `ClipboardHandle` and
  `ClipboardBackend` gain `supports_primary_selection`, `get_primary_text`
  and `set_primary_text`. The system clipboard answers them on X11 and, on
  Wayland, with a compositor that has the primary selection protocol; they
  report no support on macOS and Windows. `MemoryClipboard::new()` has no
  primary selection and `MemoryClipboard::with_primary_selection()` has one.
- **The desktop's middle-click paste setting.**
  `middle_click_paste::query_desktop_middle_click_paste` reads GNOME's
  `gtk-enable-primary-paste` (through the settings portal, else `gsettings`),
  and answers `None` on a desktop with no such setting.
  `ClipboardHandle::pastes_on_middle_click` says whether a middle click
  pastes (a primary selection exists and the desktop allows the paste), and
  `ClipboardHandle::set_middle_click_paste` records the desktop's answer.

#### Widgets

- **Selecting text copies it to the primary selection, and a middle click
  pastes it** (X11 and Wayland). `TextInput` and every field built on it,
  `RichTextEditor`, `CodeEditor`, `PlainTextEditor`, `LogView` and `Terminal`
  give the text selected with the mouse or the keyboard to the primary
  selection once the selection is finished, and leave the clipboard alone. A
  middle click in an editable one puts the caret under the pointer and pastes
  the primary selection there as plain text; in a `Terminal` it sends it to
  the child. A masked `PasswordField` never gives its text away, and a
  read-only widget pastes nothing. Where the desktop switched the
  middle-click paste off (GNOME 50 ships it off; Settings, or
  `gtk-enable-primary-paste`), a middle click pastes nothing, as in the
  desktop's own applications, and a selection still reaches the primary
  selection. The setting is followed while the application runs.

### Changed

#### Workspace

- Teksilo depends on text-document 1.16.3 and text-typeset 3.5.1. A
  justified paragraph now exports to DOCX as justified (`w:jc="both"`), and
  both take dependency updates that clear security advisories.

### Fixed

#### Core

- **`ctx.ensure_widget_visible` reveals a widget on a page the same handler
  shows.** A handler that selected a `Switcher` page (or showed a
  `visible_when` branch) and asked to reveal a widget on it was answered at
  once, from the bounds the parked page had, so the page came up without
  scrolling. A request whose target is on a hidden page now waits, with its
  margin, for the end of the next layout pass, as a focus request does, and
  that pass runs right after the handler: the widget is revealed then if the pass woke
  it, against the bounds the pass gave it, and the request is dropped
  otherwise. A later request for the same widget replaces a waiting one. An
  active target is revealed at once, as before, and so is a child a
  `culls_children` parent parked (a `SceneView` card off screen), whose
  position its parent keeps current; either one waits behind a held request,
  so that reveals land in the order they were asked.

#### Widgets

- **`EditorHandle::to_plain_text` returns the text its offsets index, after a
  table too.** Its documentation promised the addressable text, but it
  returned the document's export, which leaves out a table's `U+FFFC` anchor.
  A caller pairing the string with a caret, a selection or a search hit read
  two characters early for each table before the position. It now returns
  `TextDocument::to_addressable_text`. A document with no table reads as
  before; one with a table gains the anchor and its line break, so a caller
  that showed or exported this string should take the document's own
  `to_plain_text` instead.

## [0.32.1] - 2026-12-05

### Added

#### Core

- **A tree can be given the desktop's double-click time.**
  `WidgetTree::set_desktop_double_click_interval` makes it the mouse's
  multi-tap interval, kept between `GestureProfile::DESKTOP_DOUBLE_CLICK_MIN`
  (100 ms) and `GestureProfile::DESKTOP_DOUBLE_CLICK_MAX` (5 s), whatever the
  theme says; touch and pen keep their own.

#### Platform

- **`double_click::query_desktop_double_click_interval` reads the desktop's
  double-click time**: KDE's `DoubleClickInterval`, GNOME's
  `org.gnome.desktop.peripherals.mouse double-click` (through the settings
  portal, else `gsettings`), Windows' `GetDoubleClickTime` and macOS's
  `NSEvent.doubleClickInterval`.

### Changed

#### Core

- **The mouse's default double-click time is 400 ms**, the default of KDE
  Plasma and GNOME, instead of 300 ms (`GestureProfile::MOUSE`). It is what a
  tree with no application layer uses, and what an application falls back
  on when the desktop's setting cannot be read.

### Fixed

#### App

- **A double-click follows the desktop's double-click time.** Teksilo read
  two clicks more than 300 ms apart as two single clicks, whatever the
  desktop was set to, so a double-click the rest of the desktop accepted was
  sometimes lost. Every window now takes the desktop's time at startup and
  again when a window takes focus or the desktop's settings change, so a
  list row, a text editor and a terminal agree with the desktop and with
  each other.

## [0.32.0] - 2026-12-05

### Added

#### Core

- **A tap says which tap of its run it is.** `TapEvent` has a new field,
  `count`: `1` for a tap on its own, `2` for the second tap of a double tap,
  `3` for the third, counted by the node's tap streak (the pointer's own
  interval and slop, kept across a rebuild of the node). An `on_tap` handler
  that does one thing on a click and another on the second click of a double
  click reads it, and keeps no count of its own. `TapEvent::with_count` sets
  it on an event built by hand.

#### Widgets

- **The data views say what activated a row.** `ListView::on_activate_with`,
  `TreeView::on_activate_with`, `TableView::on_row_activate_with`,
  `TreeTableView::on_row_activate_with` and `GridView::on_tile_activate_with`
  are the existing activation handlers with one more argument, an
  `Activation`: the tap of a click, the keyboard, or an assistive action.
  `Activation::click_count()` is the click's place in a run of clicks on the
  row. Under `ActivateOn::SingleClick` a double click activates a row twice,
  and this is how a view tells the second from the first, for instance to
  open a row on a click and rename it on a double click.

### Fixed

#### Core

- **A double click is no longer lost to the work its first click starts.**
  winit gives an event no time, so a pointer event is stamped when it is
  dispatched. When the first click made the application busy (it opened a
  document, and the frame showing it took a while), the second click waited
  unread and was stamped at the end of the wait: past `multi_tap_interval`,
  the pair read as two slow clicks. The event loop now tells every tree since
  when a turn's input may have been waiting
  (`WidgetTree::set_input_pending_since`), and the tap streak measures its
  interval from there (`TapStreak::advance_between`,
  `RecognizerContext::earliest`). Input the loop slept before reading is
  stamped as before, and so is every other deadline. The reverse mistake is
  possible in one case: two clicks more than the interval apart count as a
  double click when the application was busy without a pause from within the
  interval of the first click until it read the second.

## [0.31.0] - 2026-12-04

### Added

#### Widgets

- **`teksilo-widgets-testkit` is published.** It holds the test helpers the
  widget crates' unit tests share, and `teksilo-widgets` names it in its
  `[dev-dependencies]`, so `cargo test` on the crate as downloaded from
  crates.io builds again. It is test support with no stability promise, not
  an API for applications.
- **`teksilo-widgets` is split into nine crates, and is now a facade over
  them.** It re-exports every widget at the path it had, so an application
  changes nothing: `teksilo_widgets::button::Button`,
  `teksilo_widgets::primitives::HStack`, `teksilo_widgets::styles::RecipeButtonStyle`
  and `teksilo::widgets::*` resolve to the same items as before, and its
  `preview`, `telemetry` and `debug-traces` features are unchanged. An edit to
  one widget now rebuilds only its crate and the crates above it. The crates,
  from the bottom:
  - `teksilo-widgets-base`: what every widget is built from: the layout and
    rendering primitives, scrolling, the animation wrappers, panel, card,
    popover surface and modal scrim, the tooltip system, popup menus and the
    application menu model.
  - `teksilo-widgets-text`: the text field every text-entry widget is built on
    (`TextInputField`, with its validation strip, input masks and validators),
    `EditSource`, the text input and text selection styles, and what the rich
    text and code editors share with the field.
  - `teksilo-widgets-editors`: `RichTextEditor` and its read-only viewer,
    `CodeEditor`, `PlainTextEditor`, `LogView` and the editors' shortcuts.
  - `teksilo-widgets-controls`: the buttons, `Checkbox`, the radio buttons and
    tiles, `Toggle`, `Slider`, `SegmentedControl`, `Link`, `Badge`, `Avatar`,
    `ProgressBar`, `Spinner`, `Breadcrumb`, `Banner`, `DropZone` and
    `DropTarget`.
  - `teksilo-widgets-fields`: `TextInput`, `PasswordField`, `SearchField`,
    `SpinBox`, `FilePickerField` and `TextScaleControl`.
  - `teksilo-widgets-pickers`: `Calendar`, the date and time edits,
    `ColorPicker`, `ColorEdit`, `HexColorInput` and `common::datetime`.
  - `teksilo-widgets-collections`: `ListView`, `TreeView`, `TableView`,
    `TreeTableView`, `GridView`, `Repeater`, the standard rows, `ComboBox` and
    `FontPicker`.
  - `teksilo-widgets-containers`: `TabWidget`, `DockingLayout`, `Splitter`,
    `ToolBox`, `Toolbar`, `MenuBar`, `TitleBar`, `StatusBar`, `GroupBox` and
    `GroupHeader`.
  - `teksilo-widgets-dialogs`: `Dialog`, `MessageBox`, `InputDialog`,
    `Stepper` and `Wizard`, `Snackbar`, toasts and the notification log,
    `CommandPalette`, `ShortcutSettings`, `PrivacySettings`, `ThemeSwitcher`
    and `LanguageSwitcher`.

  Each widget's styles and translated messages are in its crate.
  `teksilo_widgets::framework_locales()` still returns the whole bundle.
  Items of these crates marked `#[doc(hidden)]` are shared between the widget
  crates and are not an API.

### Changed

#### App

- **`teksilo-app` and `teksilo-scene` depend on `teksilo-widgets-base`
  instead of `teksilo-widgets`**, the only widgets they use, so an edit to a
  widget outside the base no longer rebuilds them. With it, `teksilo-app`'s
  `telemetry` feature no longer turns on `teksilo-widgets/telemetry`: an
  application that names the two crates itself and shows `PrivacySettings`
  enables `teksilo-widgets`' `telemetry` feature as well. The umbrella's
  `teksilo/telemetry` turns on both, as before.

#### Themes

- **`teksilo-theme-material3` depends on `teksilo-widgets-base` and
  `teksilo-widgets-controls` instead of `teksilo-widgets`**: the card and
  button styles it builds on are theirs, so an edit to another widget no
  longer rebuilds it.

#### Automation

- **The type name of a widget names the crate that defines it** where the
  inspector and the automation tools (`layout_tree`, `inspect_node`) show it,
  since it is the Rust type name: a `Button` is
  `teksilo_widgets_controls::button::Button`, a `TextWidget`
  `teksilo_widgets_base::primitives::text_widget::TextWidget`, a `ListView`
  `teksilo_widgets_collections::list_view::ListView`. A probe that matched
  those names on `teksilo_widgets::` needs the new prefix, or the last
  segment; the paths an application writes are unchanged.

#### Internationalization

- **A crate with many `tr!` calls compiles to far smaller artifacts.** Each
  `tr!`, `tr_widget!`, `tr_signal!` and `tr_signal_widget!` call used to store
  a copy of every source `.ftl` file in the crate's metadata, so the rlib grew
  with calls times source size: an application with about 5,000 calls over
  372 KB of `.ftl` had 1.8 GB of metadata. Each file is now registered as a
  build dependency once per crate and its contents are stored nowhere.
  teksilo-widgets' metadata goes from 30.8 MB to 19.5 MB and an incremental
  rebuild of it is about a second faster. Editing an `.ftl` file still
  rebuilds the crates that read it.

### Fixed

#### `cargo teksilo`

- **`cargo teksilo symbol` on Windows with its output redirected.** A pipe or a
  file made it stop with a `UnicodeEncodeError` at the first arrow or ellipsis
  in a widget's documentation; it now writes UTF-8 everywhere. The `Source:`
  link of an answer uses forward slashes on Windows too.

#### Umbrella crate

- **`teksilo` builds again with `--no-default-features`.** The prelude named
  `ApplicationMenuExt` without the `widgets` feature, so the crate did not
  compile when that feature was off.

#### Previewer

- **The previewer starts on the first widget its navigator lists.** With no
  `--widget`, it selected the first entry in the order the registry happened
  to iterate, which follows link order and so changed with the crates the
  catalog is linked from. It now selects the first row of the navigator, and
  `teksilo-widgets-previewer --list` prints the entries in the navigator's
  order. Two entries with the same group and display name are ordered by id.

#### Windows and dialogs

- **On X11, a dialog opens centred on its owner.** Its position was computed
  from the frame winit reports, which, until winit's event loop catches up
  with the window manager, can be the frame it measured while the window
  manager was still framing, moving or resizing a window. A dialog could then
  open off-centre by up to a hundred pixels, or, when the owner read as about
  2^32 pixels tall, near y = 2^31, off the screen. The frame is now read from
  the window manager's `_NET_FRAME_EXTENTS`.

#### Rendering

- **Renderers created on several threads at once no longer crash on
  Direct3D 12.** wgpu compiles shaders there with FXC by default and shares
  each compiled shader between pipelines, and FXC does not count references
  to it atomically, so two threads building pipelines from the same shader
  could free it while it was still in use (an access violation or heap
  corruption on Windows). teksilo-render now creates its pipelines one at a
  time.

#### Settings

- **A settings file changed by another process is always picked up when it is
  reloaded.** A reload decided from the file's modification time and length
  whether anything had changed, so a peer's change of the same length made
  within one tick of the file system's clock (a few milliseconds on ext4,
  about 16 on NTFS, a second on HFS+, two on FAT, or a network share's own
  resolution) was missed until the next change. Reloads now compare the file's
  contents. Separately, `PersistedListModel::flush_now` and every write of
  `WindowStateService` marked the file as already known even though the write
  had merged in a peer's entries, so those entries never reached the model;
  the next reload now brings them in. A `WindowStateService` reload also
  writes the geometry still queued first, so it can no longer take a window
  back to an older place.

## [0.30.3] - 2026-12-03

### Added

#### Core

- **`teksilo_core::wake::request_wake_at` and `BuildContext::request_wake_at`.**
  The window's one wake deadline (`wake_at_handle()`) is shared by every timer
  in it, and the rule that keeps them from starving each other, earlier wins,
  was only written down inside `WidgetTree`. A frame-tick effect holds the
  bare cell, so widgets and applications each merged by hand, or wrote
  `set(Some(at))` and dropped a sooner wake another timer was waiting for.
  The function is that merge, callable with the cell alone;
  `docs/idle-and-animation.md` has the pattern.

### Fixed

#### Widgets

- **A spin box's repeat no longer pushes back a sooner wake.** Holding a step
  button wrote its next repeat straight into the window's wake deadline. A
  caret blink, a toast's timer or an application timer due before that repeat
  was then served late. The caret, the toast host and the step button now all
  go through `request_wake_at`.

- **A click into a `TreeView` no longer scrolls it back to the old cursor.**
  With keyboard focus in another widget and the tree wheeled away from its
  current row, a click on a row gave the tree focus, and taking focus showed
  the current row again: the tree jumped back to it, the release landed on
  another row and nothing was activated. Focus that arrives from a pointer no
  longer reveals the cursor's row, nor does focus restored after a rebuild, or
  given back by a closing menu while the row is unchanged. `TableView` and
  `TreeTableView` already behaved this way. `ListView` still has the fault.

## [0.30.2] - 2026-12-02

### Added

#### Core

- **`EventContext::focus_lost_to_own_menu`.** A widget's `on_focus(false, …)`
  handler can tell that focus went into a context menu opened for it, or for
  a part of it, from a right-click, the menu key, Shift+F10 or an assistive
  technology. That focus is only lent: Escape or a row of the menu gives it
  back, Tab from the menu goes where Tab from the widget goes, and a move
  from the menu to another widget (Tab, a click on another control, a request
  from the app) goes through the widget first. A widget disabled meanwhile, or
  whose menu closed giving focus to nobody, gets an ordinary loss alone. So
  the loan always ends with a focus gain or an ordinary loss.
- **`AnnouncerHandle`, to speak to a screen reader away from any context.**
  `BuildContext::announcer_handle()` (and `WidgetTree::announcer_handle()`)
  hands out a cloneable handle whose `announce` and `announce_with` queue a
  message for the tree's next accessibility update, where it joins the
  framework's announcer exactly as one queued through `ctx.announce` does. For
  a widget that learns what to say in a frame tick, a paint pass or a handle
  method an application calls.

#### Text

- **`RichTextEngine::place_inline_run` and `inline_run_glyphs`.** Lay out a
  run of text that is not in the document in a flow of its own, in the format
  of the text before the caret and at the editor's font scale, and place its
  glyphs after the caret on the caret's baseline. Refused, with an
  `InlineRunRefusal` saying why, where text follows the caret on its line,
  where the run does not fit, in right-to-left text and outside the document's
  own column.

#### Widgets

- **An inline suggestion in `RichTextEditor`.** `EditorHandle::set_inline_suggestion`
  shows an `InlineSuggestion` after the caret: text that is not in the
  document (the rest of a name the writer is typing, say), drawn in the
  secondary text colour, in italics when asked. Tab accepts it and Escape
  dismisses it, through `on_inline_suggestion_accepted` and
  `on_inline_suggestion_dismissed`; the application inserts the text itself,
  with its own formatting and undo grouping. It is never saved, found,
  exported, copied, undone or read out as the paragraph's text, and the editor
  clears it on its own when the caret moves, a selection opens, the text
  changes, focus leaves, the editor turns read-only or an input method starts
  composing. Set again after each letter from `on_change`, it never leaves the
  screen, and its announcement, which the application provides, is spoken once.
  It is drawn over the line rather than laid out into it, so it is only shown
  where nothing but whitespace follows the caret on its line and it fits, in
  left-to-right text outside tables and block quotations; elsewhere
  `set_inline_suggestion` returns `false` and Tab and Escape do what they
  always did.

### Fixed

#### Widgets

- **An edit in a text field outlives the field's own context menu.** Opening
  the menu of a `TextInput` or `TextInputField` (and of the fields inside
  `SpinBox`, `DateEdit`, `TimeEdit` and the other editors built on it) ran
  `on_commit_fn` and `on_blur_fn` as a blur, so an application that renames
  a row in place ended the edit before Cut, Copy or Paste could be chosen.
  Neither runs when the menu opens now, whether a right-click, the menu key
  or Shift+F10 opened it. Escape or a row of the menu gives the field back
  with the edit alive, and leaving the menu for another control, by a click
  or by Tab, still ends the edit once, as a click elsewhere always has. In a
  window whose only Tab stop is the field, Tab from its menu gives the field
  back like Escape. A commit already made for a toolbar click is not made
  again on the way out, and a reveal-while-typing password field's Copy still
  copies.

## [0.30.1] - 2026-12-01

### Fixed

#### App

- **Asking to follow the system theme again resolves it again.**
  `EventContext::follow_system_theme` did nothing while the desktop read as
  it had the last time, so an app in Native mode whose
  `native_theme` factory would now answer differently (its user edited the
  palette the factory builds from) could not bring the new theme to its open
  windows. An explicit request now always asks the factory. A change of the
  desktop itself still sets a theme only where the answer differs.

#### Tokens

- **`Color::from_hex` no longer panics on text that is not ASCII.** A string
  six or eight bytes long holding a multi-byte character was sliced through
  the middle of it. It now reads as black, like any other string that is not
  a colour.

#### Widgets

- **A window that holds a `TextInput` no longer opens with the caret in
  it.** A plain window opens with nothing focused unless a widget in its
  tree names a focus through `initial_focus_hint`, and `TextInput` (so
  `SearchField` and the date and time edits too) named its own field. To
  start in a field, name it from your own hint with `TextInput::field_id()`.
  A modal still focuses its first focusable widget, which is the field only
  when nothing focusable comes before it: pass a focus target otherwise.

## [0.30.0] - 2026-11-26

### Removed

- **`RepaintWindowRequest`** (teksilo-core), deprecated since 0.16.0, and its
  routing in teksilo-app. Attach a `RepaintTrigger` with
  `BuildContext::attach_repaint_trigger`: it repaints only the widgets it is
  attached to and wakes only their window.
- **`TableView::reorderable_rows`**, deprecated since 0.6.3: use
  `TableView::reorderable`.
- **`teksilo_canvas::Orientation`** (`exif::Orientation`), deprecated since
  0.16.0: use `ImageOrientation`.

### Fixed

#### Widgets

- **A dock activity opened after `DockingModel::import_state` no longer
  shares its id with a restored one.** Restored activities keep their saved
  ids and every id minted afterwards differs from them. Two activities with
  one id selected and showed as one: clicking the new activity's rail item
  highlighted it and showed the panel of the restored activity. A saved
  layout that already holds a repeated id restores every activity, the
  later ones under new ids, with their docks, sizes, selection and hidden
  flags.
- **A dock or dock activity dragged from one `DockingLayout` and dropped on
  another no longer moves one of the receiving layout's own activities.** Two
  layouts restored from the same saved file share activity ids; such a drop
  is now ignored.

#### Core

- **`Signal::flat_map` can be observed.** Passing one to `Fade`, `Scale`,
  `Slide` or any widget that watches its property panicked at build; the
  observer now follows whichever inner signal is selected.
- **Destroying or rebuilding a large subtree no longer slows down with the
  number of reactive bindings in the whole window.**

#### Data models

- **Over a `SortFilterListModel`, a keyed selection or row anchor stays on its
  row when rows are inserted, removed or moved in the model underneath.** It
  used to land on the neighbouring row, so a following Delete removed the
  wrong one.
- **Shift+arrow keeps extending the selection after a sort, a filter or the
  removal of the anchor row**, instead of selecting one row per key press.
- **A `TreeDataSlice` over a very deep tree, or with a key repeated in its
  rows, no longer crashes or hangs**, and checking the root of a very deep
  `TreeCheckedModel` / `KeyedTreeCheckedModel` no longer crashes.
- **A parent's checkbox in `TreeCheckedModel` follows its children when they
  are added, removed or moved in the tree.**

#### Terminal

- **The terminal no longer cuts its input in the middle of an escape sequence,
  a bracketed-paste end marker or a character** when the child is not reading.
  A bracketed paste larger than 4 MiB, or larger than the room left behind
  input the child has not read yet, is shortened and still closed properly,
  and a pasted end marker hidden inside another one is removed too.

#### Settings and windows

- **A settings file holding a plain value where the app stores nested
  settings (`editor = "x"` next to `editor.font_size`) no longer stops every
  later settings write in the process.**
- **A settings or window-state file that cannot be parsed no longer keeps the
  app's settings from opening on every launch.** It is moved aside as
  `<name>.broken-<timestamp>` and the app starts with defaults.
- **A recent-items or other persisted list that cannot be read, or was written
  by a newer version, is no longer renamed away**; it is left as it is and the
  session starts with an empty list.
- **A window closed while maximized or full screen keeps its normal size and
  position**: un-maximizing it after a relaunch gives back the size it had.
  One minimized from maximized or full screen and closed comes back at its
  normal size, as it was before it was minimized, instead of screen-sized.

#### Async

- **A `spawn_local_with` started from the application tree runs its callback
  there** instead of never running it, and a completion whose window closed
  before its task finished is dropped instead of staying in memory.

#### Telemetry

- **No event is recorded or sent while the anonymous usage metrics scope is
  off**, including after the user granted consent and then turned every scope
  off, or turned on only crash reports or feature flags.
- **Turning the anonymous usage metrics scope off, "Reject all" and "Withdraw
  consent" drop the events already queued**, including those saved for a
  later launch and those recorded just before, and a launch after the app
  ended without dropping them drops them then.
- **The teksilo-collector adapter no longer freezes the app while the collector
  is unreachable.**
- **The OTLP adapter sends every queued event when the app exits**, not only
  the first batch.
- **During an outage, the analytics adapters wait for their retry delay**
  instead of sending a request for every new event.
- **A second instance of an app with a persistent analytics queue no longer
  crashes**; it queues its events in memory.

#### Automation

- **A `pinch` with a huge `steps` or a `fling` with a huge `over_ms` no longer
  crashes or freezes the app being driven**: they are refused with
  `BAD_ARGUMENT` (at most 1000 steps and 60000 ms).
- **An empty `TEKSILO_AUTOMATION_TOKEN` no longer lets an empty handshake in**:
  the bridge makes a random token instead.

#### cargo-teksilo

- **`cargo teksilo probe install` no longer deletes or writes files outside
  `scripts/teksilo_probe/`** when its manifest lists an absolute or `..` path,
  or a path through a symbolic link. A generated file replaced by a symbolic
  link stops the install with an error instead of being written through.
- **`cargo teksilo` no longer deletes text in `AGENTS.md` or
  `.github/copilot-instructions.md` when the teksilo markers there are
  unbalanced**: it reports the file as blocked and leaves it untouched.
- **An interrupted `cargo teksilo` run no longer leaves `AGENTS.md`,
  `Cargo.toml` or the probe manifest empty.**

### Security

- **`Cargo.lock` moves rmcp, tokio, cookie, url, pulldown-cmark, libz-sys
  and rustix past their RustSec advisories**, which matters to the binaries
  installed with `cargo install --locked` (`cargo-teksilo`,
  `teksilo-automation-mcp`). The `zip` advisories remain: `zip` 6 and 8 come
  from text-document's EPUB and DOCX exporters. So do two that reach only
  the `servo-backend` feature of teksilo-webview: `cookie` 0.16 and the
  SQLite bundled by `libsqlite3-sys` 0.36, both through Servo.

## [0.29.1] - 2026-11-24

### Added

#### Widgets

- **`EditorHandle::layout_width()` names the width a rich text editor's lines
  were broken at**, beside `content_height()`, which measures the same layout.
  A caller that keeps geometry derived from the layout (where each paragraph
  sits, as a fraction of the text) needs both: two layouts of one document at
  one height can still break their lines in different places when they were
  laid out at different widths. It is the width the layout was computed at, not
  the width the editor was last placed at, so between a resize and the re-wrap
  that follows it, it still names the old one. `None` before the first layout.

## [0.29.0] - 2026-11-24

### Added

#### Widgets

- **A rich text editor can fade everything but the sentence or paragraph the
  caret is in (`RichTextEditor::set_caret_dim`, `EditorHandle::set_caret_dim`).**
  The writing-comfort "focus" effect of iA Writer and Ulysses: a
  `caret_dim::CaretDim` names the unit kept at full strength (the same
  `CaretHighlightScope` the caret band uses, so the two combine), how much of
  the rest remains, and the text's language for the sentence scope. The rest
  of the text is mixed toward the page it sits on (the editor's background,
  else the theme's `Content` surface) in sRGB, so one strength looks the same
  on a light and a dark theme, and the writer's own colours stay recognisable;
  inline images and colour emoji fade by opacity, and list markers,
  underlines and spell-check squiggles fade with their text, while
  backgrounds (the caret band among them), the caret and the selection keep
  their strength. Like the band it shows only while the editor has focus and
  no selection is up; editors that share a `CaretDimPage` (a manuscript shown
  as a stream of scenes, a synopsis above its text) fade whole while another
  of them is being written in. Unlike
  the band it never touches the document: it is drawn by the editor's own
  typesetter (text-typeset's `DimOutside`), so two views of one document each
  fade around their own caret, and a caret move redraws only the block the
  bright range moved in, with no relayout. In an empty paragraph everything
  else fades.

### Fixed

#### Widgets

- **The caret band steps aside for a cell selection made from the caret.**
  Shift+Right at the end of a table cell selects cells without moving the
  caret, so the editor saw no selection and the band stayed on under the
  selected cells. It now goes away for a cell selection as it does for a text
  selection.

## [0.28.1] - 2026-11-21

### Fixed

#### Widgets

- **An inline image no longer runs past its line.** In a rich text editor or
  a text view, a picture wider than its paragraph's measure is laid out and
  drawn at that measure, its height in proportion, so the line, the
  selection, the caret, the hit test and the resize grip all use the size
  that is drawn. The measure is the paragraph's own: a list item, a
  quotation or a table cell is narrower. The size the document stores is
  unchanged, so a wider window shows the picture larger again
  (text-typeset 3.4.1).

## [0.28.0] - 2026-11-19

### Added

#### App and platform

- **Crisp text (`TeksiloAppBuilder::glyph_rendering`).** Text can be drawn
  crisp: glyphs on whole pixels, fitted to the pixel grid on both axes and
  laid out with whole-pixel widths, as Windows' classic rendering and
  FreeType's full hinting draw them, with sharper stems at 100 % and lines
  1 to 5 % wider. By default (`GlyphRenderingPreference::FollowDesktop`)
  text is crisp where the user chose medium or full hinting in KDE Plasma's
  font settings or GNOME Tweaks, natural elsewhere, and a change on the
  desktop is followed while the application runs; a
  `Signal` lets an application's own preference decide. Zoomed text stays
  natural. `EffectiveGlyphRendering`, in app state, says which rendering is
  in effect.
- **Settings keys for how text is drawn.** With a settings bundle, and no
  value given to the builder, `TEXT_CONTRAST_KEY` (`Standard`, `Stronger`,
  `Strongest`: `TextContrastLevel`) and `GLYPH_RENDERING_KEY` decide the
  text contrast and the glyph rendering, followed live: a control bound to
  `ctx.settings().signal_for(&KEY)` changes every window. `TextContrast`
  gains the `STRONGER` and `STRONGEST` presets, and both enums an `all()`
  listing their options for a picker.
- **Single instance (feature `single-instance`).**
  `teksilo::app::single_instance::acquire` elects one running instance per
  user, and `TeksiloAppBuilder::single_instance` hands it to the application.
  A second launch sends its arguments, working directory and activation token
  to the running instance and exits; the application receives them in
  `on_external_with_ctx` as an `InstanceMessage`. The election is a socket in
  the runtime directory on Linux and macOS and a named pipe private to the
  user on Windows; either way only the same user's processes can take part.
- **`TerminationWatch`** keeps `SIGTERM` and `SIGHUP` from ending the process
  outside the event loop. Installed at the top of `main` and given to the
  builder with `TeksiloAppBuilder::termination_watch`, it makes a signal that
  arrives before the loop quit the application as the loop starts
  (`QuitSource::Signal`), and only remembers one that arrives after it
  (`signalled()`, `signals_received()`), so a backend's shutdown can finish.
  On Windows it is inert.
- **`ctx.open_uri(uri)` and `ctx.open_path(path)`** open a link or a file with
  the desktop's handler (`xdg-open`, `open`, `ShellExecuteW`), never through a
  shell. `javascript:`, `vbscript:`, `data:` and `file:` URIs are refused. An
  `OpenUriHandle` registered in app-state replaces the desktop's handler, for
  tests and for applications with a route of their own.
- **Icons from the desktop's icon theme.**
  `IconWidget::themed("document-send-symbolic")` draws an icon by its
  freedesktop name on Linux and BSD desktops: symbolic icons are tinted,
  full-colour ones keep their colours, and `.fallback(icon)` is drawn where
  the theme lacks the name or there is no icon theme.
  `teksilo_platform::icon_theme` is the lookup itself.

#### Widgets

- **`TextWidget::text_align(TextAlign)`** places each line of a label
  (`Leading`, `Center`, `Trailing`, following the layout direction), so the
  lines of a wrapped sentence can be centred. `TextAlign` now lives in
  `teksilo_canvas` and the prelude; `teksilo_scene::TextAlign` is the same
  type.
- **`RichTextEditor::fit_width(true)`** makes an editor or a read-only viewer
  as wide as its text, for chat bubbles and captions.
- **`RichTextEditor::text_style(..)`** gives the editor's unformatted text the
  size and family of a theme text style, following theme changes. Sizes a
  document names are kept.
- **`ListView::keep_position_on_insert(true)`** keeps the row at the top of
  the viewport in place when rows are inserted or removed above it, such as a
  chat history loading older messages at index 0.
- **`StandardListItem::label_fills_width` and
  `StandardTreeItem::label_fills_width`** let the label column take the row's
  free width, so a `label_slot` and the subtitle row end at the row's end.

#### Settings and i18n

- **`AppPaths::state_dir()` and `cache_dir()`** (with `create_state_dir()` and
  `create_cache_dir()`), for log files and files that can be rebuilt. On
  Windows and macOS the state directory is the data directory.
- **`DateFields::Weekday` and `DateFields::MonthDay`** for
  `TeksiloDateTimeFormatter`, rendered by ICU in the locale's own form
  ("Monday", "lundi", "August 31", "31 août").

### Changed

#### Widgets

- **A `Banner` title wraps** instead of being cut at one line, and the banner
  grows taller with it. `Banner::title_single_line(true)` keeps the single
  line.
- **In a right-to-left layout a label's lines sit against its right edge**
  when the label is wider than they are; they were flush left.

#### Rendering

- **Text is as dark as in other applications.** Glyph edges were blended in
  linear light, which drew dark text on a light page about a quarter lighter
  than a browser draws it, and light text on a dark page heavier. They are now
  blended as Chromium blends them. `TeksiloAppBuilder::text_contrast` adjusts
  it for every window, with a `TextContrast` or a `Signal` of one that a
  preference can change while the application runs; `TextContrast::OFF`
  restores the previous rendering.
- **Letters are evenly spaced.** Each glyph was drawn at the nearest whole
  pixel, so the gap between two letters could be off by a pixel and words ran
  together at text sizes. Glyphs are now drawn at their position to a quarter
  of a pixel, as browsers draw them (text-typeset 3.3.0).

### Fixed

#### Core

- **Dropping an `ObserverHandle`, or replacing a `Signal`'s value, no longer
  panics with `BorrowMutError`** when the removed callback or the old value
  held the last reference to something that observes the same signal. The
  same holds for the observers of `ListModel`, `TreeModel`, `ChartModel` and
  the sort and chart projections.
- **A click on a part of an overlay that takes no focus no longer moves
  focus to the widget the overlay is attached to**, which closed an overlay
  that dismisses when focus leaves it.
- **`EventContext::dismiss_modal` called from outside any modal** (an async
  completion, a `run_after_mount` action) closes the window's topmost in-tree
  modal. It closed nothing, silently.

#### App and platform

- **`build_headless` gives the window tree and the application tree the
  builder's `event_source`**, so widgets that call `subscribe_event` build
  headless. A headless app delivers no events: what is posted is discarded.
- **Native mode on KDE Plasma follows the desktop portal's light or dark
  choice** when it states one. Where the `kdeglobals` colours disagree with
  it, stock Breeze of the portal's preference is used, with the user's accent,
  fonts and animation speed.
- **A debug build with the automation bridge removes its endpoint descriptor**
  (and, on Unix, its socket) when the application quits, instead of leaving
  one behind after every run.
- **The `system-emoji` feature finds Fedora's colour emoji font**, and the
  older Fedora and openSUSE paths.

#### Widgets

- **A click selects an item of a searchable `ComboBox`'s list, and so a font
  in a `FontPicker`.** The list closed on the press and nothing was selected;
  only the keyboard and a touch tap worked.
- **A `MenuBar` follows a live locale change** or a reload of the
  translations: its titles, their accessible names and mnemonics (Alt+letter
  included), and its menus' rows, inline or collapsed to a hamburger. A menu
  open at the switch closes.
- **A long run with no break opportunity stays inside its label.** A line of
  asterisks or dashes wider than a monospaced `TextWidget` was cut one glyph
  late, so the label was laid out and drawn wider than its box, and a
  `ScrollArea` around it grew a horizontal scroll bar (text-typeset 3.2.1).
- **A key in the same frame as typed characters acts after them.** In
  `TextInputField` (and `TextInput`, `PasswordField`, `SearchField`),
  `CodeEditor` and `RichTextEditor`, a key, an edit command or an assistive
  technology's action that arrived in the frame the characters were typed in
  ran before they were inserted: Enter could submit a truncated value (a
  password manager's auto-type, a bar-code reader), Backspace removed the
  wrong character. `on_submit`, the validator, `on_commit` and `on_blur` now
  find the bound signal holding everything typed before them, and
  `max_length` counts the characters of the current frame.
- **Text callbacks can use their editor.** `RichTextEditor`'s
  `on_text_inserted` and `on_change`, `TextInputField::on_text_inserted` and
  `CodeEditor::on_change` can read and edit the editor through its handle, for
  example to replace an emoticon as it is typed. They panicked with "already
  mutably borrowed".

## [0.27.0] - 2026-11-16

### Fixed

#### Widgets

- **Right-to-left text in a text field is visible.** Arabic or Hebrew typed
  into a `TextInput`, `SearchField` or `PasswordField` was laid out at an
  infinite x: nothing was drawn, and every caret, click and selection
  position was infinite. It now sits in the field (text-typeset 3.2).

### Added

#### Core

- **`content_language`: the language a widget's content is written in, for
  its whole subtree**, the equivalent of HTML's `lang`. It is a builder method
  on every widget (`.content_language(tag)`, also on `HandlerSet` and in
  `teksu!`), takes a `LanguageTag`, an `Option<LanguageTag>` or a signal of
  either, and is inherited by the subtree; an overlay's content inherits it
  from the widget the overlay is attached to. The accessibility tree carries
  it as AccessKit's `language` wherever it differs from what a node inherits,
  so a screen reader can read a field holding a translation, or a language's
  own name, in that language; declaring nothing leaves the tree as it was.
  A list row or a table cell named from its content is read in that
  content's language.
  Widgets read it with `content_language()` on `LayoutContext`, `PaintContext`
  (a new public field) and `EventContext`, and tests with
  `WidgetTree::content_language(id)`.
- **`LanguageTag`**, a BCP 47 language tag checked and written in canonical
  case (`en-us` becomes `en-US`, `en_US` is accepted), with
  `likely_direction()`. In the prelude.
- **A text run can state its own language**: `TextRunSource::with_language`,
  and a `language` field on `TextRunSpec`.

#### Canvas

- **`TextBackend::layout_in_language`** lays a `TextLayoutRequest` (one of
  the four layout calls) out for text in a given language; its default
  ignores the language, so other backends keep working. `Canvas` gained
  `draw_text_in_language` and `draw_paragraph_in_language`.

#### Widgets

- **Text inputs read in their own direction.** `TextInputField`,
  `TextInput`, `SearchField` and `RichTextEditor` take a `base_direction`
  (`TextBaseDirection::{Auto, LeftToRight, RightToLeft}`, or a signal of
  one). `Auto`, the default, follows the text's first strongly directional
  character, then the declared `content_language`, then the window: an empty
  field declared Arabic opens with its caret on the right. The editing engine
  is told the direction and the language; nothing is written to the text.
- **`ComboBox::item_language`** declares the language of each item, on its
  dropdown row and on the closed combo's value. `LanguageSwitcher` uses it:
  each language's own name is read in that language, while the control keeps
  the interface's.

#### Automation

- **The language a node is read in.** `SemanticNode::language` where a
  declaration took effect, `TextRangeInfo::language` for the language a text
  is read in, a `language` filter on `find_node`, and a `language_equals`
  assertion on `assert_node`. `accessibility::audit` gained
  `effective_languages`, and `NodeTextInfo` a `language` field.

### Changed

#### Widgets

- **Every text input now follows the direction of its text** (the new
  `base_direction`, `Auto` by default). Arabic or Hebrew typed into a field in
  a left-to-right window starts at the right edge and is announced right to
  left; `text_alignment(Leading)` and `Trailing` follow the text's direction
  rather than the window's, so Latin text aligned to its leading edge in a
  right-to-left window sits on the left. The arrow keys move the caret the
  way they point through right-to-left text, as the rich text editor already
  did. A field that must stay left to right sets
  `.base_direction(TextBaseDirection::LeftToRight)`; see "Text that reads in
  its own direction" in `docs/i18n.md`.
- **Text is shaped in its language.** Labels (`TextWidget`, and every
  control drawing its text with one), the text inputs and the rich text editor
  pass the declared `content_language` to the shaper, which uses a font's
  language-specific forms (OpenType `locl`) and draws Han in the language's
  forms: the endonym 日本語 in a French list is drawn with Japanese glyphs.
  A rich text paragraph with a language of its own (or the document's
  default) is read in it by a screen reader. Requires text-typeset 3.2.

#### Internationalization

- **Kurdish (`ku`) with no script subtag is laid out left to right.**
  Kurmanji, what `ku` usually means, is written in Latin script; Sorani
  (`ckb`) stays right to left. A script subtag now decides the direction both
  ways, so `ar-Latn` and `sd-Deva` are left to right as well. The table is
  `LanguageTag::likely_direction`'s, which `rtl_from_locale` now calls.

## [0.26.0] - 2026-11-11

### Fixed

#### Platform

- **The system clipboard works on every Wayland compositor, GNOME's
  included, and in a Flatpak with no X server.** On Wayland the clipboard is
  now the core protocol (`wl_data_device`) on the application's own
  connection, which every compositor implements. Before, it needed a
  data-control protocol, which GNOME does not offer, then an X server: with
  neither (GNOME under Flatpak's `--socket=wayland`), copy and paste worked
  only inside the application, without a word. Text and HTML are exchanged as
  before, under all the usual type names, and a copy stays available after
  the window that made it closes. X11, macOS and Windows keep `arboard`.
  On Wayland, copying now needs one of the application's windows to have
  keyboard focus, on every compositor: on KDE and wlroots compositors a copy
  made with no window focused used to work and now returns an error, leaving
  the clipboard as it was.
- **An application with no reachable system clipboard says so on stderr**
  (`teksilo-platform: the system clipboard is unavailable (…)`) instead of
  falling back to an in-process clipboard silently.
- **External drag-and-drop on GNOME no longer depends on window order.** The
  backend bound a `wl_data_device` per window, and Mutter keeps only one per
  application: a drag could reach a window's device that no longer heard
  anything. The application now binds one device, shared with the clipboard.
- **A paste or a drop from an application that never sends its data gives up
  after a few seconds** instead of freezing the window.

#### Input

- **Dragging and selecting with a fast mouse no longer lag.** With a 1000 Hz
  mouse on GNOME, dragging a tree row or a tab and selecting text fell to one
  or two frames a second, and hundreds of moves were still being handled
  after the button was released. A pointer move no longer lays out every
  window, and on X11 and Wayland the mouse moves of one event-loop turn are
  handled together.
- **Spring-loaded folders open and drop targets scroll at their edge with
  the pointer held still.** A drop target's `on_drag_tick` now runs on every
  frame of a drag, also while the pointer rests or moves inside one row, and
  during a drag from another application. It used to run only when
  something else redrew the window.

### Changed

#### Input

- **Behaviour change:** on X11 and Wayland, the mouse moves of one
  event-loop turn reach widgets as one `PointerMove` at the latest position,
  with the earlier positions in `PointerSample::coalesced`, as pen moves
  already do. A widget the pointer crosses entirely within one turn gets no
  hover enter or leave, as on macOS and Windows, which are unchanged.
- **Behaviour change:** a `Slider`'s or `ScrollBar`'s value signal, a drop
  indicator, and the rich-text editor's cursor and selection signals notify
  only when their value changes.
- teksilo no longer asks winit for device events, where each raw motion woke
  the event loop: on Windows at once, and on X11 from the first time one of
  the application's windows gains or loses focus.

#### Core

- A theme override (`WidgetTree::set_theme_override`) no longer copies the
  theme for every widget under it on each layout and paint: once per layout,
  and in a paint only when something under it repaints or uses
  `after_paint`.

### Added

#### Platform

- `teksilo_platform::clipboard::system_clipboard`, the system clipboard for
  the display winit connected to (what `TeksiloAppBuilder` installs).

#### Diagnostics

- `TEKSILO_IDLE_TRACE` reports the mouse moves received, dropped, folded and
  dispatched (`move_buffer={offered,dropped,folded,dispatched}`).

## [0.25.0] - 2026-11-10

### Added

#### Core

- **`EventContext::set_window_string_id` gives an open window a new string id**,
  for a document window whose file moved (Save As, a restored backup, a project
  switched in place). `find_window` then finds it under the new id, and its
  saved size and position move to the new id, so it comes back at its size
  after a restart. When another open window was opened with the same old id,
  the old id stays with that window, along with its saved size and position.
  It refuses an id another open window holds
  (`WindowStringIdError`). `WindowOps` has a matching method, which answers
  `Unsupported` unless an implementor provides it.

### Changed

#### Core

- **`WindowState::string_id()` returns `Option<String>` instead of
  `Option<&str>`**, because a window's string id can now change while it is
  open. Compare with `.as_deref() == Some("...")`.

#### Widgets

- **A text caret stops blinking, and stays shown, after ten seconds with nothing
  moving it**, as GTK's does by default. An idle window with a focused text field
  no longer redraws twice a second. Typing, a caret move, a click or coming back
  to the window starts the blink again.

### Fixed

#### Core

- **Pressing a braille routing key on the cell the braille cursor is already on
  no longer moves the caret.** NVDA then clicks at the top-left of the
  character, rounded down to whole pixels, which was the last pixel row of the
  line above. The caret moved one line up, or from the end of a wrapped line to
  the start of that line. A text's character boxes now start on a whole device
  pixel inside their line.
- **A screen reader hears a line break made with Shift+Enter as a line break.**
  The position just before it is announced, and an empty line between two of
  them reads as blank instead of saying nothing. Paragraph navigation in a
  screen reader now also stops at such a break.
- **An overlay narrowed to fit the window, or widened to its anchor, is as tall
  as its content at that width.** Its height was measured as if nothing
  wrapped, so a modal clamped to a small window cut off its wrapped text.

#### Widgets

- **A screen reader no longer finds an `Accordion`'s content or its header
  actions inside its header button.** The content and the trailing controls
  were children of the button, which made a screen reader repeat the header's
  name on entering them, and a button may not contain other controls. They are
  now its siblings, and the button covers the header row only.
- **Space or Enter in a shown `Accordion` section, or a screen reader's
  activate command on its text (such as a message box's details), no longer
  collapses the section.** The accordion took every Space, Enter and assistive
  click its content left unhandled.
- **Enter on a message box's "Show details" toggle shows or hides the
  details**, as Space does. It answered the question with the default button
  and closed the box.
- **A message box's "Show details" text can be reached with Tab once shown**,
  read and reviewed by a screen reader, selected and copied. It was a plain
  label that only a screen reader's object navigation reached. The details
  pane is now as tall as its text, up to a dozen lines past which it scrolls,
  instead of a fixed height that left most of it blank under a short error.
- **Down from the line above a table goes into its first row, Down from its
  last row goes to the text after it, and Up into a cell that wraps onto
  several lines lands on its last line**, in `RichTextEditor`, also when the
  text has line or paragraph spacing. The caret stayed where it was, so a
  screen reader repeated the line as if the text ended there, and going up
  skipped the lower lines of a wrapped cell.
- **Shift with an arrow key inside a table cell of several paragraphs selects
  text in the cell** in `RichTextEditor`. At the start or end of a paragraph
  in the middle of the cell it selected a range of cells instead. Only the
  cell's own edges start a cell selection.
- **After Undo or Redo at a soft wrap, the caret is shown and read on the line
  its text is on**, not at the end of the line above, in `RichTextEditor`,
  `PlainTextEditor` and `CodeEditor`.
- **On Windows and Linux, Ctrl+Right moves to the start of the next word**, and
  Ctrl+Shift+Right and Ctrl+Delete reach it, as in other Windows and Linux
  editors. It stopped at the end of the current word. Option+Right on macOS
  still stops at the end of the word.
- **On Windows and Linux, Ctrl+Up and Ctrl+Down move by paragraph in
  `RichTextEditor`**, to the start of the current or previous paragraph and to
  the start of the next one, with Shift extending the selection, as in Word.
  A line break made with Shift+Enter also starts a paragraph for this step, as
  it does for a screen reader, so the lines after it are read. They moved one
  line, so a screen reader read the whole paragraph on every
  press. Inside a table cell the step stops at the cell's edges.
- **After Backspace at a list item's start, or Ctrl+Z / Ctrl+Y of a change that
  adds or removes a list marker, a braille display shows the changed line at
  once.** It kept the old line until the next key.
- **A `MessageBox` whose text wraps is as tall as its text, so its buttons sit
  inside it.** They could hang below the box, where a mouse click closed it as
  Cancel instead of choosing the button. Its text now wraps at the same width
  over the window as in a window of its own.
- **In a masked password field, Ctrl+Left, Ctrl+Right, Ctrl+Backspace and
  Ctrl+Delete treat the hidden text as one word**, so they no longer give away
  where it has spaces.

- **A screen reader on Windows reads the line the caret is on when it is at the
  start of a wrapped line, in `RichTextEditor` and `PlainTextEditor`.** After
  Down or Home brought the caret there, NVDA read the line above, so a wrapped
  paragraph's first line was read twice and its last line never. The fix in
  0.24.2 moved only one end of the selection, and UIA reads the other.
- **It also reads the right line for a selection starting at a soft wrap and for
  a caret just after a line break**, where it read the line above. Braille routed
  to the cell after a wrapped line's last character keeps the caret on that line
  instead of moving it to the next.
- **Left, Right and Backspace stop at the first character of a wrapped line** in
  `RichTextEditor`, `PlainTextEditor` and a wrapping `CodeEditor`. Left went from
  the second character straight to the end of the line above, so the first was
  never reached, and Backspace and Delete left the caret on the line above.
  Right from the end of a wrapped line now goes to the start of the next line.
- **Left and Right with a selection go to its start and its end** in those editors
  and in every text field. They moved one character from the caret, which could
  leave it inside the selected text.
- **Undoing or redoing a format in `RichTextEditor` shows on screen and counts as
  a change.** Taking back bold left the word painted bold and the format state
  stale, and did not fire `on_change`, so an app saving on change wrote nothing.
  Undoing a change to a list was the same: the screen and a screen reader kept
  the old structure until the next typed letter. Teksilo now needs text-document
  1.16.1.
- **A picture in `RichTextEditor` no longer stays blank.** When the first frame
  to paint it never reached the renderer, its pixels were lost, and it took up
  its space and painted nothing for as long as the editor lived.

## [0.24.2] - 2026-11-04

### Fixed

#### Core

- **Escape in a list row being edited inside a dialog returns to the list
  instead of closing the dialog.** A `RowKeyboard::Actions` row says Escape
  returns to the list, but inside an in-window modal (a Settings dialog)
  Escape closed the whole dialog. Now an `on_key_preview` handler between the
  focus and the dialog takes Escape first, and the next Escape closes the
  dialog. The same holds for a `SceneCard` being edited and for a pending
  question in `ShortcutSettings`, when either is inside a dialog.

- **A field's placeholder is no longer read when it repeats the field's
  name.** A search field named "Filter the outline" with the placeholder
  "Filter the outline…" was read twice. A placeholder that says the same as
  the name, apart from case and a trailing ellipsis, is now left out of the
  accessibility tree; one that adds something (an example, a format) stays.

#### Widgets

- **A closed `Accordion` section, and anything else in a `Collapse`, is no
  longer in the Tab order.** Its controls left the screen but Tab still
  reached them. They now leave the Tab order as the section starts to close,
  and are dormant (out of the accessibility tree too) once it has closed.
- **A control with a composite tooltip is no longer described as
  "Tooltip".** A composite tooltip with no `access_label` gave its control
  that generic word as a description, which a screen reader read on every
  row of a list with one per row. Its control is now described by the
  tooltip's content while it is shown, and by nothing while it is hidden.
- **An `InputDialog`'s field has a name.** It is named by the dialog's
  prompt, or by its title when there is no prompt; a screen reader read it
  as an unnamed edit.
- **A screen reader reads every line of a wrapped list item in a
  `RichTextEditor`.** Down from the start of an item that wraps put the caret
  at the start of its second line, but the editor reported it at the end of
  the first, so the first line was read again and the next Down left the
  item: the rest of it could not be reached by arrows. The caret shown at the
  start of a wrapped line is now reported on that line.
- **`ShortcutSettings` and the `CommandPalette` no longer list the debug
  inspector's own shortcuts** (F12, Ctrl+P, Ctrl+B and the others a debug
  build registers). They are a developer's tool, and their names were
  English in every language.

## [0.24.1] - 2026-11-04

### Fixed

#### Widgets

- **A `RichTextEditor` no longer panics with its caret in a table at the
  start of the document.** Toggling a format, pressing Enter or typing there
  overflowed in 0.24.0 (a panic in a debug build).

## [0.24.0] - 2026-11-04

### Added

#### Platform

- **`MemoryExternalDndBackend::defer_starts`, `pending_drags` and
  `cancelled_drags`** let a test drive a start that the platform confirms
  later.
- **The rows AppKit adds to a Mac app's Edit menu work in Teksilo text
  fields.** Emoji & Symbols, Start Dictation, the press-and-hold accent popup
  and Writing Tools (in its panel) insert into the focused `TextInput`,
  `SearchField`, `PasswordField` (Writing Tools excepted), `RichTextEditor`
  and `CodeEditor`, and read the field's selection and text. AutoFill is not
  supported. The accent popup's character and the key it replaces are one
  undo step, as in TextEdit. See [docs/text-input-system.md](docs/text-input-system.md) and
  [docs/native-menu.md](docs/native-menu.md).
- **`TeksiloAppBuilder::windows_text_store(bool)`** chooses whether text input
  on Windows goes through Teksilo's TSF text store (on by default, see
  Changed) or IMM32. The environment variable `TEKSILO_TSF` overrides it
  (`0` off, `1` on).
- **`TEKSILO_TEXT_INPUT_TRACE=1`** logs what the platform's text input system
  sends a window, on macOS and Windows.

#### Core

- **An application can follow whether the operating system reports a screen
  reader.** `BuildContext::screen_reader_state()` reads it,
  `BuildContext::screen_reader_signal()` and `WidgetTree::screen_reader_signal()`
  follow it, and `EventContext::screen_reader_state()` gives a handler the state
  at dispatch. It is read again when a window takes the focus,
  and a detaching accessibility client sets it to inactive. See
  [docs/a11y/explore-by-touch.md](docs/a11y/explore-by-touch.md).
- **`OsHandoff`** (`AtWindowEdge`, the default, and `Eager`;
  `#[non_exhaustive]`) and **`DragPayload::with_os_handoff`** choose when an
  OS-exportable drag is handed to the platform. `Eager` hands it over on the
  first pointer move, so a file dragged out of a window reaches a destination
  window lying wholly inside it (a file manager in front of a virtual
  machine's screen). An existing payload keeps the window-edge handoff.
- **`OsDragStart`** (`Declined`, `Started`, `Pending(OsDragId)`),
  **`OsDragId`**, **`WidgetTree::confirm_os_drag`** and
  **`WidgetTree::handle_os_drag_ended_for`**: a platform that starts a native
  drag on its own loop keeps the in-app drag alive until it confirms that
  drag's start, and an event naming another drag changes nothing.
- **`AccessNodeBuilder::push_link_child_under(parent, element_id, label, url)`**
  pushes a `Role::Link` under another synthetic node, and
  **`text_runs::push_text_runs_with_links`** (with `LinkSpan`,
  `EmittedLink` and `LinkedTextRunEmission`) emits a text's runs with each
  link a `Role::Link` node in reading order, its runs in one character space
  with the rest of the text. Neither adds an action: a widget that follows
  links adds Click to the link nodes and routes it.
- **`BuildContext::focused_signal()`** and
  **`BuildContext::is_descendant_of(id, ancestor)`**: the focused widget as a
  signal, and the subtree test, for a container that puts focus back where it
  was inside it.
- **`context_menu_contribution`** (on `WidgetBuilder` and `HandlerSet`) adds
  a section to the context menu opened at or below a node, and
  **`Widget::append_context_menu_section`** is how a menu takes it
  (`MenuList` does). `Widget::context_menu_key_target` is now followed from
  hop to hop.
- **F6 and Shift+F6 move focus between the regions of a window and announce
  the region's name.** Mark a region with `.focus_region(name)` (on
  `WidgetBuilder` and `HandlerSet`). The two commands (`focus.next_region`,
  `focus.previous_region`) are listed in `ShortcutSettings` under Navigation,
  where they can be rebound, and in the command palette while the window has
  a region to go to. Regions are visited in the order Tab reaches them.
  Focus lands on the region's last focus, else its first control (a
  `DockingLayout` side's panel before its activity rail); a divider
  (`Role::Splitter`, such as a docking side's resize handle) only when the
  region has nothing else to focus, even after the user focused it.
- **`ImeOrigin`** (`Composition`, `Dictation`, `WritingTools`, `Insertion`;
  `#[non_exhaustive]`) says which part of the input system committed a text.
- **`WidgetEvent::ime_commit(text)`** and
  **`WidgetEvent::ime_composition(text, cursor)`** build a plain commit and a
  composition update that takes the place of no text.
- **`EventContext::finish_ime_composition`** (and
  `WindowOps::finish_ime_composition`) tells the platform's input method that
  the focused field's composition is over, and returns the text the input
  method committed for it, which the field keeps in place of what the
  composition showed (`None` keeps what it showed).
- **A custom text widget can take part in the platform's text input
  system.** `TextInputDocument`, reached through
  `TextSurface::input_document` and `TextSurfaces::with_focused_input_document`,
  tells the platform where the widget's selection is, what its text is and
  where a range is drawn (`flush_pending_input`, `revisions`,
  `text_changed_since` with `InputRevisions`, `TextChanged` and `ChangeCause`,
  and `is_available`, `true` by default, for whether it can answer without
  any change). `TextInputEditor`, handed out by `TextSurface::input_editor`
  and `TextSurfaces::with_focused_input_editor`, is the half the input system
  writes through: `replace_text` with `WriteOptions` (a dry run, a
  correction, the origin the text is reported under) answering `Landed` or
  `WriteRefused`, `set_selection`, a composition marked as a range of text
  (`mark_composition` with `CompositionSegment`s and their `SegmentStyle`)
  and ended as one undo step (`end_composition`), and a batch
  (`begin_input_batch`, `end_input_batch`) that holds back what the
  application sees until it ends. Every method has a default that refuses or
  does nothing. `RichTextEditor`, `TextInputField` and `CodeEditor` implement
  both. `TextSurfaces::surface(owner)` finds a text widget by its widget id,
  focused or not.

#### Text

- **`SharedTypesetter::set_default_language`** sets the language, as a BCP
  47 tag, that Chinese characters with nothing around them to say which
  language they are in are drawn for. `teksilo-app` keeps it on the active
  locale; an application without `teksilo-app`, or with a typesetter of its
  own, calls it.

#### Widgets

- **`export_os_handoff(OsHandoff)`** on `ListView`, `TreeView`, `TableView`,
  `TreeTableView` and `GridView`: when a drag carrying the `export_external`
  MIME data is handed to the platform.
- **`ListView::row_keyboard(RowKeyboard::Actions)`**, an action mode for a
  list whose rows are small forms. `F2` moves focus into the cursor row's
  first control (`Enter` too, when the list has no `on_activate`), and so does
  a click into a control; `Tab` and `Shift+Tab` then cycle among that row's
  controls, and `Escape` returns to the list on the same row. Each row holding
  a control names the key that enters it in its accessible description. The
  default, `RowKeyboard::Toggle`, keeps the list as it was. See
  [docs/data-view-keyboard.md](docs/data-view-keyboard.md).
- **`DockingLayout::side_label(side, label)`** names a docking side for
  screen readers; its activity bar, its actions and the "Move to" menus use
  the name too.
- **`DockingModel::focus_dock(id)`** reveals a dock and moves keyboard
  focus into it: to the control that last had focus there (the one at the
  same place when the panel was hidden and rebuilt since), else its first
  control, else its header, tab or rail item. It shows a hidden activity and
  expands a collapsed pane as needed, and a screen reader hears the dock's
  title. It acts within the layout's own window; while a modal is open there
  it still reveals the dock, but moves no focus and announces nothing.
  `reveal_dock` is unchanged and still leaves focus where it is.
- **`EditSource::Dictation` and `EditSource::WritingTools`.** A
  `RichTextEditor` and a `TextInputField` report dictation, Writing Tools and
  emoji insertions under `Dictation`, `WritingTools` and `Ime`.
- **`TextInputField::on_text_inserted`**, forwarded by `TextInput`,
  `PasswordField` and `SearchField`, reports each insertion's `EditSource`
  and character count.
- **`.writing_tools(impl Into<Prop<bool>>)`** on `TextInputField`,
  `TextInput`, `SearchField` and `RichTextEditor` turns Writing Tools off for
  a field (on by default; a password field is always off).
- **`show_transient_edits(bool)`** on `RichTextEditor`, `CodeEditor` and
  `PlainTextEditor` makes a view show every transient edit of its document,
  for those the host makes itself through `text-document` (a suggestion shown
  before it is accepted). Off by default: a view shows only its own input
  method composition. The engine's side is
  `RichTextEngine::set_shows_transient_edits`.
- The `rich_text_editor` example has an Edit menu, a Title field, a line per
  source counting arrivals and a Writing Tools checkbox.
- **`TabKey`** and **`.tab_key(TabKey)`** on `RichTextEditor`, `CodeEditor`
  and `PlainTextEditor`, with `EditorHandle::set_tab_key` and
  `CodeEditorHandle::set_tab_key` for a mounted editor. `TabKey::Edit` (the
  default) keeps Tab for indenting, table cells and tabs; `TabKey::MoveFocus`
  makes Tab and Shift+Tab move focus, for a title, a synopsis or a comment
  box.

#### Automation

- **`type_ime` takes an `origin`** (`composition`, `dictation`,
  `writing_tools`, `insertion`), so a headless test can commit text as the
  input system would.

#### App

- **`TEKSILO_IDLE_TRACE` says what woke the loop**: timer wakes by the timer
  that set them (`woken_by`, for example `wake_at` for a caret blink),
  window events by kind (`window_events`) and every posted event
  (`user_events`). See [docs/idle-and-animation.md](docs/idle-and-animation.md).

### Changed

#### Platform

- **Breaking.** `ExternalDndGuard::begin_drag` and
  `ExternalDndHandle::begin_drag` return an `OsDragStart` where they returned
  a `bool`; `run_pending_outbound_drag` takes an `on_start` callback, given the
  drag's id and run right before a blocking drag loop; `ExternalDragEvent` has
  a `DragStarted { drag }` variant, posted by a backend that starts its drag
  later, and `DragEnded` carries the drag's id (`drag: Option<OsDragId>`). A
  backend answering `Pending` must honour `cancel_drag` before its start (the
  start must then not happen), and must answer `Declined` for a failure it can
  see at once.
- **On Wayland, `cancel_drag` ends a running outbound drag** (an Escape the
  window still receives) by destroying its data source; it did nothing there.
- **On Windows, input methods, the emoji panel, voice typing and the touch
  keyboard write into text fields through Teksilo's TSF text store**, as in
  a native edit control, where they went through IMM32. They read the
  focused field's text, selection and character positions and are told of
  its changes; a composition is one undo step with its clauses underlined,
  and a press or a focus change ends it with the input method's last text.
  Voice typing shows its text as you speak, reports it as dictated
  (`EditSource::Dictation`) and no longer shows the "some features may not
  work" notice; its "delete that" removes the phrase. A password field
  refuses input methods and voice typing (the touch keyboard shows its
  password layout), a read-only field is presented as one, and the touch
  keyboard's suggestion strip follows the user's system setting. A field
  keeps IMM32 when the application calls `windows_text_store(false)`, under
  `TEKSILO_TSF=0`, in a widget that describes no document (the terminal),
  in a window whose store could not start, and while an IMM32-only input
  method is active. On that path a text field now answers the input
  method's questions about its text: the candidate window follows the
  character being converted, and the input method reads the text around the
  composition; reconversion of committed text is not answered there.

#### Core

- **An assistive `Focus` on a widget node that is not focusable itself, or
  on a synthetic node, that advertises `Focus`, now reaches handlers**
  (for a synthetic node, starting at the widget that owns it): the node's
  own `on_access_action`, `on_access_action_request` and
  `.access_action(Action::Focus, ..)`, then
  those of each ancestor up to the first focusable one. A handler that
  answers `Handled` replaces the framework's own focus move; the widget then
  moves its cursor and asks for focus itself. Before, the framework moved
  focus on its own and no handler ever saw a `Focus`. A node with a Tab stop
  inside and a node that advertises no `Focus` still go the framework's way.
  A `Focus` that lands nowhere (a handler that left focus elsewhere, or no
  enabled focusable node to land on) is reported unhandled instead of
  focusing the node itself.
- **Breaking.** `WindowOps::begin_os_drag` returns an `OsDragStart` where it
  returned a `bool`. `WidgetTree::confirm_os_drag` takes the drag's id.
- **A drag that went out through the platform and was dropped back on the
  window that started it reports `DropOutcome::InApp { accepted }`** to its
  source, where it reported `OsCopy`. A data view exporting with
  `DragTransferMode::Move` therefore removes the rows a sibling view of that
  window accepted. A drop on another window of the application still reports
  `OsCopy`.
- **A drag handed to the platform on Wayland, X11 and Windows stays an in-app
  drag until the platform has started it.** A release before that ends the
  drag as `Cancelled`, with no drop.
- **`Widget::accessibility_children` may name any active descendant**, not
  only a child, to place it elsewhere in the accessibility tree; each id is
  emitted once, and a second claim is skipped. New
  `SyntheticKind::TreeAncestor`, accepted by `push_scene_child` and
  `push_scene_child_under` (an exhaustive `match` on `SyntheticKind` needs
  a new arm).
- **Breaking.** `SyntheticKind` has two new variants, `TreeAncestor` and
  `TreeChildRows`, accepted by `push_scene_child` and
  `push_scene_child_under`; an exhaustive `match` on it needs the two arms.
- **`Widget::accessibility_children` may name any active widget other than
  an ancestor**, not only a child, to place it elsewhere in the
  accessibility tree; each id is emitted once, and a second claim is
  skipped.
- In a window that has focus regions, F6 and Shift+F6 no longer reach the
  focused widget's `on_key`; a keyboard capture surface such as `Terminal`
  still receives them. An application shortcut bound to F6 or Shift+F6 keeps
  working everywhere and wins over the region commands.
- `ShortcutRegistry::unregister_all_for_owner` no longer removes a standard
  edit shortcut (`edit.*`) the tree registered itself when its last owner
  goes: it puts back the tree's own registration, with its localized name.
  `ShortcutRegistry::unregister` still removes it.
- **`BuildContext::access_labelled_by` sees through layout wrappers.** On
  either end it links the one control, or the one named label, inside a
  wrapper no screen reader keeps, and the label it links replaces a
  widget's built-in default name (never a name the application gave).
- **Breaking.** `WidgetEvent::ImeCommit` is `{ text, origin, replacement }`
  where it was `{ text }`: `origin` is an `ImeOrigin` and `replacement` an
  optional character range of the field's text to replace. A `match` on it
  needs `..` or the two fields; a literal needs `WidgetEvent::ime_commit`.
- **Breaking.** `WidgetEvent::ImeComposition` has a third field,
  `replacement`: the range of the field's text, in characters, that the
  composition takes the place of (Korean Hanja conversion). A `match` on it
  needs `..`; a literal needs `WidgetEvent::ime_composition`.
- A click or a screen reader's Click on a control that is not focusable at
  all (a `focusable(false)` icon, a plain `on_tap` node) has the focused
  field commit its edit first (`on_commit_fn`, `on_commit_edit`), as one on
  a control built with `focus_on_click(false)` does, so its command sees
  what was typed. A click on a part of the field itself (its scroll bar, a
  row of its completion popup), on scroll chrome (another view's scroll bar,
  a tab strip's scroll arrows), on empty background, a drag and a scroll
  commit nothing.
- **Focusing a widget that cannot take focus focuses the first Tab stop
  inside it.** `WidgetTree::focus`, `BuildContext::focus`, an
  `initial_focus_hint`, a modal's focus target and the focus target of
  `EventContext::show_overlay_after_with_focus` and
  `show_overlay_after_replacing_siblings` land on the field of a
  composite such as a `SearchField` or a `TextInput`, where they used to
  leave keyboard focus on its outer node, which takes no keys. A focusable
  widget is still focused itself, and a widget with no Tab stop inside it is
  still focused as named. A delayed overlay whose focus target is not a live
  node (`WidgetId::default()`) opens without moving focus.

#### Widgets

- **A `Toolbar` with no `.label(..)` has no accessible name.** It used to be
  named "Toolbar", which a screen reader read twice after the role and which
  Accessibility Insights fails. `.label(..)` still names it.
- **A `WebView`'s mirrored page nodes (Servo) no longer offer `Focus` to
  assistive technology.** The mirror is read-only and nothing could focus the
  element in the engine; a `Focus` on one entered the page, whose own focused
  element then drew the reader's cursor away from the node asked for.
- **In a window with a `DockingLayout`, F6 and Shift+F6 move focus between its
  sides and its centre** and a screen reader hears the region's name: the
  side's name ("Left panel", or the one given with `side_label`) and "Main
  area" for the centre, in every language. F6 into a side lands on the
  first control of its panel, and on its activity rail only when the panel
  shows nothing focusable, as when the side is collapsed. F6 therefore no
  longer reaches the focused widget's `on_key` in such a window.
- **After Next, Back, Skip or Enter, a `Stepper` moves focus into the new step
  and announces it** ("Step 2 of 3, Details"). Focus lands on the step's first
  control, or on Next (Finish on the last step) when the step has no enabled
  control, and moves once. Step markers and their numbers count only visible
  steps.
- **A `Splitter` pane's `min_size` is a preference when the splitter is
  smaller than the sum of its panes' minimums.** The panes then shrink below
  their minimums together, in proportion to them, and the divider cannot be
  moved until the splitter is large enough again; a drag or arrow key on it
  meanwhile leaves the stored sizes as they were. Asked with a bounded width
  (or height), a `Splitter` now reports that size rather than the sum of its
  minimums, and it clips its children.
- **Single-key commands ignore a press with Alt (Option on macOS) held**: the
  `Calendar`'s `T` (today) and the `SceneView` zoom keys (`+`, `-`, `0`) and
  magnet connect key (`M`). Alt+T and Alt+0 no longer act there on Windows and
  Linux; AltGr still does. An Option press now names the key it was pressed on
  (see App), and these keys must not take an Option character for a command.
- **On macOS, Control with Option no longer runs the type-ahead of a
  `ComboBox` or a `MenuList`**: macOS has no AltGr, and that chord is a
  command there.
- **In a `TreeView`, a selection change re-runs the row delegate only for
  the rows whose selected state changed**, and every row keeps its node. It
  rebuilt every realized row.
- **In a `TreeView` and a `TableView`, a selection change re-runs the row or
  cell delegate only for the rows or cells whose selected or focused state
  changed**, and every row and cell keeps its node. It rebuilt every realized
  row, and in a `TableView` the header and the scroll bars as well.
- **In a `TreeView`, a `TableView` and a `TreeTableView`, a selection change
  re-runs the row or cell delegate only for the rows or cells whose selected
  or focused state changed**, and every row and cell keeps its node. It
  rebuilt every realized row, in a `TableView` the header and the scroll bars
  as well, and in a `TreeTableView` every row on each move of the cell
  cursor.
- **Docking sides are named for where they are on screen**: "Left panel",
  "Right panel", "Top panel", "Bottom panel" (the leading side is the right
  one in right-to-left), and the "Move to" menus offer "Left", "Right",
  "Top" and "Bottom". They were "Leading panel", "Trailing", and so on.
- **Charts carry no English name any more**: a `BarChart`, `LineChart` or
  `PieChart` is named by the application (`.access_label`), and its
  description says the kind of chart and what it shows ("Bar chart, 3
  series, 4 categories", "Line chart, 2 series", "Pie chart, 5 slices"). Hidden series are not counted, and a live line chart no
  longer re-announces itself on every new point.
- **Tab moves through a `DockingLayout` in reading order**: the top
  panel, the leading side, the centre, the trailing side, the bottom panel
  (the leading side is on the right in right-to-left), and within a side its
  activity bar, panel and resize handle in the order they are drawn. A screen reader's browse
  mode and landmark list meet the sides in the same order. A `tab_index` set
  inside a dock orders only within its region. Focus that falls back to a
  dock's first control (a modal window with no focus hint, a request to
  focus the dock itself) now lands in the top or leading panel; give the
  editor an `initial_focus_hint` to start there.
- **The calendar of `DateEdit`, `DateRangeEdit` and `DateTimeEdit` is a
  small dialog.** Tab and Shift+Tab stay inside it, it has Cancel and OK
  buttons, a screen reader hears its name and how to use it as it opens, and
  the date it sets is said in words ("Date set to Sunday, May 3, 2026").
  Enter or a click on a day still picks it; Escape, Cancel and a click
  outside leave the value as it was. After a range is picked, focus returns
  to its start field. The field now announces a dialog popup
  (`HasPopup::Dialog`) and names the dialog while it is open.
- On a reorderable data view or `GridView`, an application's row, cell or
  tile menu now ends with a "Move" submenu instead of hiding the Move rows. A
  menu on the view itself no longer hides a row's Move rows either.
- **Breaking.** `EditSource` moved from `teksilo_widgets::rich_text` to
  `teksilo_widgets::EditSource` (also `teksilo::widgets::EditSource`) and has
  two new variants, so an exhaustive `match` over it needs the two arms.
- **Enter in a `RichTextEditor` heading works as in LibreOffice Writer.** At
  the end of a heading it starts a body paragraph, which keeps the heading's
  alignment, indentation and list, where it started another heading; in the
  middle it splits the heading in two, and at the start it puts an empty
  heading above. One undo takes the break back with the level change.
- **`CodeEditor` describes its document to the platform's text input
  system** and takes its writes, as the text fields and `RichTextEditor` do.
  A composition the input system writes ends, its text kept, before a key it
  passes on, a press, an edit command or a focus change. Its composition is
  underlined, clause by clause, as in the other text widgets.
- **The segment an input method is converting is underlined thick.** In a
  `TextInput`, `SearchField`, `PasswordField`, `RichTextEditor` and the other
  text fields, the part of a composition the input method is working on (a
  Mozc clause, Pinyin's highlighted run, a macOS conversion segment) has a
  thick underline and the rest of the composition a thin one, so with several
  segments you can see which one a key will convert. A caret the input method
  puts inside its composition is where the caret shows.
- **A password field takes no input method on Windows and X11**: a
  `PasswordField`, or any field with `ImePurpose::Password`, takes its text
  there from the keys alone, as native password fields do. Compositions, the
  emoji panel and Windows voice typing no longer reach it. On Wayland and
  macOS the input method stays, told that the field is a password (on
  Wayland the on-screen keyboard and the input method's direct mode follow
  it); macOS secure event input is not done yet.

#### App

- **On macOS, a key pressed with Option (and neither Control nor Command)
  reports the key the chord names** in `KeyDown.key` and `KeyUp.key`
  (`Key::A` for Option+A); `text` still carries the character Option composed
  ("å"). A shortcut recorded on macOS by an earlier release with Option held
  (stored as Alt+å) no longer matches and has to be recorded again.

#### Workspace

- Teksilo depends on text-document 1.16 and text-typeset 3.1. text-typeset
  3.0 takes ICU4X 2.4, so Teksilo moves to ICU4X 2.4 too (`icu_experimental`
  0.7): an application that pins an ICU4X crate at 2.3 needs to move it.
  With text-document 1.16 a numbered list keeps the delimiter its markdown
  source wrote, and a list made in the editor or imported from HTML is
  numbered "1.", so a screen reader hears "1. first" where it heard "1 first".

### Removed

#### Widgets

- **Breaking.** **`ClipboardPolicy` and `PolicyBundle::clipboard_policy`.**
  The command filter alone decides which clipboard commands an editor
  offers. Drop `clipboard_policy` from a `PolicyBundle` struct literal.

### Fixed

#### Platform

- **On Wayland, a drag released before its native start ends as cancelled**,
  where the compositor ignored the start and the drag never ended.
- **The documentation of `WindowOps::begin_os_drag`** said a refused start
  cancels the drag; the in-app drag continues, as it always did.
- **On X11, our own drag dropped back on the window that started it lands
  once, from the XDND drop**, and the source hears the in-app outcome. winit
  keeps the press's implicit grab through the drag, and the window's own
  release was taken as the drop.
- **On macOS, a key the input method swallows no longer types.** With the
  press-and-hold accent popup open, the held letter's repeats and the key
  that picked an accent typed their text as well ("eeê" for "ê").
- **On macOS, Space with 2-Set Korean and nothing composed types one
  space**, where it typed two. The input method commits a space of its own
  for the key, and the key's own space was typed after it.
- **On macOS, text the input method inserts while a composition it left
  behind is still marked is no longer lost.** After a switch away from an
  input method that did not commit its composition, the next input method's
  insertion (Kotoeri's full-width space) went nowhere and the composition
  stayed marked; the insertion now takes its place.
- **On macOS, switching to another input source in the middle of a
  composition keeps the composition where it was, once.** 2-Set Korean,
  Kotoeri and Pinyin could leave it uncommitted, then committed it at a
  later turn of their input source into whichever field had the focus then,
  so the text could end up in two fields. It is now committed as the switch
  happens, as the input method commits it (Pinyin's `ni hao` as `nihao`),
  as one undo step, and the input method's later copy is dropped. Choosing
  another mode of the same input method (Kotoeri's Katakana after its
  Hiragana) is not such a switch: the composition goes on, as in TextEdit.
- **On macOS, a character the input method types in place of a key's own
  is the one typed.** With nothing composed, Kotoeri's Space typed a
  half-width space instead of its full-width U+3000, and Pinyin's "；" and
  "，" came out as ";" and ",".
- **On macOS, Korean Hanja conversion replaces the syllable it converts.**
  The Hanja went in after the Hangul ("한韓"), and in a `TextInput` the
  whole Hangul run came out twice. A `RichTextEditor` and a `TextInputField`
  put the syllable back if the conversion is cancelled.
- **On Windows, a click or a focus change during a composition keeps the
  text the input method commits for it, as Notepad does**, not the text it
  showed. Microsoft Pinyin shows `nihao` as "ni'hao" and commits "nihao";
  an apostrophe the writer typed, as in "xi'an", stays.

#### Core

- **On Windows and Linux, a table cell, grid cell or row or column header
  that has no name of its own is named by the text it shows**, as ARIA names
  it from its content. On Windows such a cell was an unnamed UIA data item, so
  NVDA read the rows of a `TableView` or a `TreeTableView` as "data item, 2 of
  5" and never their text. On macOS cells are left unnamed, as VoiceOver
  already reads them from the text they hold. A cell holding a control, and a
  table inside a rich-text editor or viewer, are left as they were.
- **A double or triple click is recognized even when the widget rebuilds
  between the clicks.** The tap count now survives a rebuild of the node, so a
  widget whose first click makes it rebuild (a data-view row that the first
  click selects) still sees the second click as the second.
- **Screen readers hear the keyboard shortcut of a menu row, a command
  palette row and any control given a shortcut**, read after its
  description, on Windows, Linux and macOS. AccessKit does not pass
  shortcuts to screen readers yet; Teksilo will stop adding them to the
  description once it does.
- **The keyboard shortcut of a menu row, a command palette row and any
  control given a shortcut is written at the end of its accessible
  description**, on every platform, so a screen reader that reads
  descriptions says it. AccessKit does not pass shortcuts to screen readers
  yet; Teksilo will stop adding them to the description once it does.
- **Cut, copy, paste, undo, redo and select all work in a text field inside
  a dialog shown in the window when the application re-registered their
  shortcuts to rename them.** Before, the chords did nothing there.
- **A standard edit shortcut stays bound when the widget that re-registered
  it goes away.** Before, Ctrl+V and the others stopped working everywhere
  once that widget was destroyed.
- **Closing a dialog or menu whose return target is gone puts focus on the
  nearest control instead of on nothing**: where focus was before the menu
  the dialog was opened from, the overlay's anchor, a control near the old
  target, or the first control of the window or of the dialog beneath.
- **Activating a tree row from a screen reader no longer leaves focus on
  nothing** when the rebuild that follows replaces the row focus was on.
- **A focused control that becomes disabled hands focus to the next
  control**, or the previous one when it was the last, so Tab goes on from
  where the user was. It is told it lost focus first, so a text field
  disabled while focused commits its edit. Focus does not come back when it
  is enabled again.
- **A command a menu or popup row sends from focus after closing it with
  `dismiss_overlay` or `dismiss_all_overlays` starts at the widget focus
  went back to**, as rows closing their own menu already did.
- **Content built for an in-window modal dialog (`ModalRequest::deferred`)
  and the dialog's backdrop are destroyed when the dialog closes**, so their
  `Drop` runs and repeated dialogs no longer accumulate. Content presented
  with `ModalRequest::in_tree` is still kept.
- **Context menus are destroyed after they close** instead of accumulating
  in the widget tree with every right-click.
- **A rich tooltip shown because keyboard focus rested on its control no
  longer takes a Tab stop**: only a pointer resting on the control, or a
  hold, makes it stay open as a panel; its Focus action still enters it.
- **A key released after focus moved no longer reaches the newly focused
  control**: the release goes to the control that received the press, so an
  Enter that closed a tab or a dialog no longer also toggles the accordion,
  tool box section or button focus landed on.

#### Text

- **An emoji after CJK text is drawn, and CJK text after an emoji.** In
  "Showcase日本にほん😁😁" neither emoji showed, in a `RichTextEditor` or a
  `TextInput`, and after a 🇯🇵 the Chinese and Korean that followed drew as
  blank space. The characters the default font lacks were set in the font
  found for the first of them, and what that font lacked was looked for
  nowhere else.
- **A CJK character the first CJK font lacks is drawn.** On Windows 你 was
  blank in "中你好" and "我你好你好" (a Heading 1, the Title field) and drew
  in "exer你好cises": the first system font with 中 or 我 has no 你. A word
  that one installed font draws whole is now set in that font. Needs
  text-typeset 3.0.
- **An emoji is drawn in colour when a monochrome font has it too.** ❤️
  (U+2764 U+FE0F) was a black text heart, because Inter, the default font,
  has a U+2764 of its own. A character followed by U+FE0F, or one that
  defaults to emoji presentation, now comes from a colour emoji font when
  one is installed. On Linux an emoji came from the first system font that
  had it, often a monochrome one such as VL Gothic. ❤ with no U+FE0F after
  it stays a text heart.
- **A COLRv1 emoji is drawn in colour.** Noto Color Emoji as Fedora ships it
  is COLRv1, which the glyph rasterizer did not paint, and an emoji set in it
  was blank space. COLRv1 glyphs are now painted, with their gradients,
  transforms, clips and composite modes. A COLRv1 glyph that cannot be
  painted (a cycle in its paint) is drawn as the font's missing-glyph box.
  **Behaviour change:** on Windows 11 every emoji looks different. Segoe UI
  Emoji carries both formats, and its emoji are now drawn from their COLRv1
  design, with the gradients Windows itself shows, where its flat COLRv0
  design was drawn before.
- **CJK text the default font lacks keeps the weight of the text around
  it.** On Windows regular 中你好 came out in BIZ UDGothic Bold, and on Linux
  in Noto Sans CJK Bold: fallback took the first font file with the
  character, and a family's Bold file can sort before its Regular one. It
  now takes the face of that family whose weight, style and width match the
  text.
- **Bold text in a font with no bold is drawn bold.** On the Mac every CJK
  character comes from Arial Unicode MS, which has one weight, so Cmd+B
  made the Latin text bold and left the CJK regular. A face lighter than a
  bold weight, with no weight axis to reach it, is now emboldened as
  FreeType does it, its advances widened by as much, so the caret and
  selection stay with the glyphs.
- **Italic text in a font with no italic is drawn slanted.** No CJK font has
  an italic, so Ctrl+I (Cmd+I on the Mac) left CJK text upright. A face
  with no italic, oblique or slant axis is now slanted about the baseline
  by fontconfig's synthetic oblique angle; the advances do not change, so
  the caret and selection stay where they were.
- **Chinese, Japanese and Korean text a fallback font draws comes from the
  font the system uses for that language.** On Windows 中你好 was drawn in BIZ
  UDGothic, a Japanese font, and 日本 next to 한글 in Batang, a thin Korean
  serif: fallback took the first installed font that had the characters.
  It now prefers Yu Gothic UI, Microsoft YaHei UI, Microsoft JhengHei UI or
  Malgun Gothic on Windows, Hiragino Sans, PingFang or Apple SD Gothic Neo
  on the Mac, and Noto Sans CJK (or Source Han Sans, IPA, VL Gothic,
  WenQuanYi, Nanum) on Linux, matched to the weight of the text. Chinese
  characters are drawn for Japanese next to kana and for Korean next to
  hangul, and otherwise for the UI language when it is Chinese, Japanese
  or Korean (Simplified Chinese when it is none of them): the application
  passes its active locale to the shared typesetter at startup and on every
  locale switch, and text already laid out is laid out again in the fonts
  of the new language.
- **Headings keep their proportion to the body text.** A heading in a
  `RichTextEditor` or `RichTextViewer` was sized from a fixed 16 px (32 px
  for a Heading 1) whatever the text size, so with Teksilo's 14 px body
  headings were too large, and under the font-size scale they kept their
  excess. A heading is now twice, 1.5, 1.25 and 1.1 times the body size
  for levels 1 to 4. **Behaviour change:** with a 14 px body a Heading 1
  is 28 px where it was 32.

#### Widgets

- **A custom overlay trigger shows the focus ring when it has keyboard
  focus.** An `OverlayTrigger` around a widget that takes no focus (a
  table header's "Filter" glyph, a custom `Popover`, `Dialog`, `Snackbar` or
  `Wizard` trigger) is a Tab stop, but drew no ring, so a keyboard user saw
  nothing focused. It now draws the theme's focus ring, after keyboard input
  only, as the stock controls do.
- **Ctrl+Tab out of a `TableView` or `TreeTableView` onto a column's
  "Filter" trigger gives that trigger the keys.** The trigger took the
  screen reader's focus, but the focus ring stayed on the cell and Tab,
  Shift+Tab and the arrows still moved the grid's cursor and selection, with
  nothing announced. Ctrl+Tab lands on the trigger, a tab stop after the
  grid: keys pressed there are its own, Tab goes on past the table, and the
  grid shows no ring and its selection in the inactive colour until focus
  comes back. A control in the table's empty view gets the same treatment,
  and an Edit menu's Select All greys while a trigger has focus. Each
  trigger is named for its column ("Filter by Name", translated) instead of
  a bare, untranslated "Filter", and the header's column titles and trigger
  names follow a change of language while the application runs.
- **Ctrl+Space and Space in a multiple-selection `TableView` or
  `TreeTableView` add the focused row to the selection, or take it out, and
  keep the other rows.** They used to leave the focused row selected alone,
  so a selection could not be assembled one row at a time after Ctrl+arrow
  moves. Space in a `MultiCell` table does the same for the focused cell.
  Ctrl+Space on a checkbox cell toggles the row's selection rather than the
  checkbox, as in a `ListView`. **Behaviour change:** in a `SingleRow` table
  a second Space keeps the row selected instead of clearing the selection,
  as in a single-selection `ListView`, and Enter with no `on_row_activate`
  selects the focused row (or cell) alone and no longer takes a selected one
  out.
- **A multiple-selection `TableView` tells screen readers it takes more
  than one row or cell**, as a `TreeTableView` already did. On Windows its
  grid reported `CanSelectMultiple` as false in the `MultiRow` and
  `MultiCell` modes.
- **A `TableView` row tells screen readers its place among the rows ("2 of
  50")**, as a `TreeTableView` row does. NVDA used to read a row change in a
  table as "data item" with no position.
- **A selected `TableView` or `TreeTableView` row is heard as selected on
  Windows.** The cells of a table or tree table that has a selection are grid
  cells, which carry their row's selected state to UI Automation; a row and a
  plain cell carry none there.
- **`T` in a `Calendar` jumps to today when typed on a keyboard.** It only
  answered a synthesised `Key::Character('t')`, never the `Key::T` a key
  press arrives as.

- **Up and Down move a segmented control's selection**, as Left and Right
  do, in list order and not mirrored in right-to-left layouts. They no longer
  reach the enclosing widget while the control has focus.
- **A `Splitter` too small for its panes' minimum sizes no longer draws a
  pane outside itself.** The panes shrink to fit and stay in the Tab order
  and the accessibility tree, and the `DockingLayout` centre no longer
  paints over a side.
- **A `Splitter` pane that expands, collapses or hides animates all the way
  without a jump.** A pane with a stretch factor used to animate to its
  stored size and then snap to its share of the room, and a hiding pane
  started from its stored size instead of where it was. This includes every
  `DockingLayout` accordion pane.
- **A `Splitter` sized to its content no longer counts hidden panes, nor a
  collapsed pane's content.**
- **The links of a read-only `RichTextEditor` that follows links
  (`on_link_activated`) can be reached and followed from the keyboard and by
  screen readers.** Tab and Shift+Tab move from link to link, selecting
  each and scrolling all of it into view when it fits (the caret's line
  when it does not), and leave
  the editor after the last one (or before the first); Enter follows the
  link under the caret, in any editor whose command filter takes no new
  paragraph. Every link, in every rich text editor, is a link to a
  screen reader, in its place in the text; its Click follows it when the
  editor follows links. The context menu of every rich text editor offers
  "Open Link" on a link when `on_link_activated` is installed.
- **A link that Tab selects in a `RichTextEditor` viewer is heard as a
  link.** Screen reader focus moves onto the link while it stays selected,
  and back to the text on any other key, a click or leaving the editor.
  NVDA used to read it as selected text in the document and never said
  "link".
- **An editable `RichTextEditor` tells screen readers how to leave it.** Its
  description says what Tab does there and that Ctrl+Tab and Ctrl+Shift+Tab
  move to the next and the previous control, as the `CodeEditor`'s already
  did.
- **A `RichTextEditor`'s command filter decides its clipboard everywhere.**
  An editor whose filter a host widened with `set_command_filter` (a
  `read_only()` viewer set to `CommandFilter::All`) offers Cut and Paste in
  its context menu and touch toolbar and takes dropped text and files, as
  its keys already did; one narrowed to `ReadOnly` hides them, refuses
  drops, and its menu has no separator before Select All. A forward-only
  editor no longer shows a drop caret for a drag of its own text, which it
  then refused.
- **Screen readers read a tree row's level and its place among its
  siblings ("3 of 5")** in `TreeView` and `TreeTableView`. On Windows and
  Linux the rows are now nested under their parent row in the accessibility
  tree, so NVDA no longer reads every row as level 1, and the rows whose
  parent is scrolled out of view hang from a node that stands in for it.
  Positions and counts are those of the visible siblings in the order shown,
  so a filter or a sort no longer puts them off. macOS keeps the flat shape
  of its outline views; there a root row's "N of M" is published too, and
  each open row publishes its number of children. Known limitation: on Windows and Linux,
  the selection a screen reader asks a tree for (UIA `SelectionPattern`,
  AT-SPI `Selection`) lists only selected root rows until AccessKit looks
  into nested tree items.
- **A double click on a row that the first click selects activates it**, in
  `ListView`, `GridView`, `TreeView`, `TableView` and `TreeTableView`, where
  only a row that was already selected could be opened by a double click. The
  same holds for a cell's double-click-to-edit in `TableView` and
  `TreeTableView`. A tree branch row whose click expands it
  (`row_click_expands`, the default) still toggles twice.
- **In a `TableView`, `CellContext::is_focused` follows the cell cursor.** It
  was refreshed only when something else happened to rebuild the table.
- **A docked split pane collapsed from its divider (a double click, a drag
  past its minimum, Enter) shows its accordion collapsed**, so one click on
  the header opens it again; it used to keep the open chevron and need two.
- **Docking, split button, tab bar and chart names and tooltips are
  translated** and follow a locale switch, including a dock's actions
  toolbar and options button, whose names carry the dock's title. A dock's
  options button is now announced with that title ("More actions:
  Explorer"); the name sat on a node no reader stops on.
- **A field in a `FormLayout` row is read by the row's label.** A bare
  `TextInput`, `PasswordField`, `DateEdit` or `TimeEdit` was read with no
  name or by its built-in "Date" or "Time", and a field or label inside a
  `FixedSize`, `VStack` or `Padding` was not linked at all. The row label now
  names the one control in the cell and replaces a built-in name, including
  the "Language", "Theme" and "Font" of `LanguageSwitcher`, `ThemeSwitcher`
  and `FontPicker`. A name the application gave (`.label()`,
  `access_label`) still wins, and a control that names itself from its own
  text (a checkbox, a button, a link) keeps it. `DateTimeEdit`,
  `DateRangeEdit`, `Calendar`, `ColorPicker` and `TextScaleControl` give
  their built-in names the same way, and `TextScaleControl`'s is now
  translated. `LanguageSwitcher`'s built-in name is now translated.
- **What an application attaches to a `TextInput` or `PasswordField`
  (`access_label`, `access_labelled_by`, `access_described_by`, a tooltip)
  reaches the field a screen reader lands on**, as it already did for
  `SpinBox` and `DateEdit`.
- **Resting the pointer on a menu row that opens a submenu no longer takes
  keyboard focus out of the menu.** The submenu opens and the keys stay in
  the menu the row belongs to; Right, Enter or Space on the row enters the
  submenu. Before, focus went to a part of the submenu that took no keys and
  that a screen reader could not report, and Right no longer entered it.
- **A `SearchField` is one named field to screen readers.** Its editing
  field is the `SearchInput`, named by `.label`, and with suggestions it
  carries the popup state itself: it opens a list box, says whether the list
  is open (`expanded` is now `false` once it closes) and announces the
  highlighted suggestion as the arrows move. Before, an unnamed object
  carrying the popup sat around the field, and focusing the `SearchField`
  (as an initial-focus hint does) left focus on it. A `SearchField` without
  suggestions no longer claims a popup. `access_label`, a `FormLayout` row
  label and `access_described_by` on a `SearchField` now name its field. A
  `CommandPalette`'s query field is a `SearchInput` too, so a screen reader
  calls it a search field.
- **Menus opened from the keyboard start on their first row**, so a screen
  reader hears a row and Enter has one to run; a menu opened again no
  longer starts on the row chosen last time, and one opened by a click
  highlights nothing.
- **Shift+F10, the Menu key and a screen reader's "show menu" on a
  `ListView`, `TreeView`, `TableView` or `TreeTableView` row open the
  application's own row menu, as a right click does** (in a table, the
  focused cell's, else the row's first cell's). Before, they opened the
  view's menu, or nothing.
- **The Move menu rows of data views and tab strips, and what a move
  announces ("moved to 3 of 5", "moved to level 2"), are translated**, in
  every language Teksilo ships.
- **In a `CodeEditor`, the completion list follows text the input system
  commits.** After the accent popup replaced a typed `e` with `é`, or an
  emoji or dictated text was inserted, the list stayed open on the old word;
  it now re-filters against the new text or closes, as after a typed
  character.
- **On macOS, Ctrl+letter no longer types the letter in a text field.**
  Ctrl+D in a `CodeEditor` typed a "d". A Control chord (or a Super one)
  carries no text to any widget now; Control with Alt, which is how Windows
  reports AltGr, still types.
- **A shortcut declared on a punctuation key still fires on a layout that
  types it with Shift.** Ctrl+/ (⌘/ on macOS) toggled a `CodeEditor`'s
  comment only where `/` is a key of its own; on French-PC, where it is
  Shift+`:`, nothing happened. A chord that matches nothing as pressed is now
  tried again without Shift when its key is punctuation. Letters and digits
  keep their Shift, so Ctrl+Shift+D is not Ctrl+D.
- **In a `CodeEditor`, Up, Down, Page Up and Page Down keep the column.**
  They went to column 0 of the line they reached. The caret now holds its
  horizontal place through a run of vertical moves, across shorter lines and
  soft-wrapped lines, until a horizontal move or an edit; with Shift it
  extends the selection the same way, and each of several carets keeps its
  own place.
- **In a `CodeEditor`, End and Home work on the line as it is drawn.** End
  pressed at the end of a line jumped to the end of the next one, and on a
  soft-wrapped line Home went to the start of the whole line. End and Home
  now stop at the end and the start of the visual line the caret is on.
- **A tooltip no longer opens after a click on its control, or once the pointer
  has left the window, and a plain tooltip no longer takes a click meant for
  what lies under it.** After a click that rebuilt a toolbar button, or a jump
  of the pointer out of the window, the button's tooltip opened under a pointer
  that was not there and stayed, covering the button, which did nothing when
  clicked until the pointer moved inside the window again. A tooltip now waits
  for the pointer to leave the control and come back, and a click on a plain
  tooltip reaches the control it covers.
- **Search highlights stay on the words they match while the text is
  edited.** A `FindSession`'s boxes after an edit (an input method's commit,
  a burst of typing) were drawn one edit behind, cut short ("Headin" of
  "Heading"), until the host's next `refresh_if_stale` and the frame after
  it. They now move with the text as it is edited; the refresh still finds
  the matches the edit made or broke.
- **A press in a read-only preview while the editor beside it composes lands
  where it was aimed.** The press ends the editor's composition, keeping its
  text, and the preview hit-tested its layout from before that text: a drag
  from the first word of a wrapped line selected from the space where the
  line above wraps, or earlier.
- **Bold, Italic, Underline and Strikethrough toggled with nothing selected
  format the text typed next**, in a `RichTextEditor`, as in a word
  processor: Ctrl+B (or `toggle_bold`, `set_bold` and their siblings) on a
  collapsed caret did nothing, and the text typed there came out plain. The
  text typed or committed by an input method at that caret now takes the
  format, as one undo step with it, until the caret moves, and an input
  method's composition is shown in it while it is typed. On a collapsed
  caret `caret_char_format` and `is_bold` (and its siblings) report the
  format the next typed character will have: the text before the caret's
  (at the start of a paragraph, its first character's), with those toggles
  over it, so a toolbar's Bold button reads On after the toggle and at the
  end of a bold word. Enter (and Ctrl+Enter, and Enter in a list) carries
  the format the caret had into the new, empty paragraph: bold typing goes
  on bold after Enter, until the caret moves. A link is not carried.
- **Text typed at the start of a paragraph takes the format of its first
  character**, in a `RichTextEditor` as in Word and TextEdit: at the start
  of a bold paragraph it is bold, where it came out plain. An empty
  paragraph still types plain.
- **A click in the padding of a text field places the caret.** A press in
  the few pixels above or below the text line of a `TextInput`, `SearchField`,
  `PasswordField`, `SpinBox`, the date and time editors, `HexColorInput` or
  `FilePickerField` did nothing: no caret, no focus, no selection. It now
  acts as a press on the line at the same horizontal position, for a mouse,
  a finger and a pen, and a drag that starts or leaves there selects as one
  from the line would.
- **Undo no longer replays an input method's composition.** In a
  `RichTextEditor`, a `TextInputField` (with `TextInput`, `SearchField` and
  `PasswordField`) and a `CodeEditor`, an undo after a commit walked back
  through every state the composition went through ("nihao", "niha", ...).
  One undo now takes the committed text out, and a cancelled composition
  leaves the undo history as it was. Each committed composition is an undo
  step of its own.
- **A `RichTextEditor`'s IME composition, commit and Writing Tools
  replacement reach the end of a paragraph after the first.** The range was
  cut one character short per earlier paragraph break, leaving a stray
  character behind.
- **A `RichTextEditor` and a `TextInputField` (with `TextInput`,
  `SearchField` and `PasswordField`) tell the input method where their
  composition is.** The candidate window of an input method that lists
  candidates from the first key, such as Microsoft Pinyin, opened at the
  editor's left edge on the next line when composing at the end of a
  paragraph, and beside the wrong character in the middle of a field or a
  paragraph.
- **In a `TextInputField`, keys typed in the frame a composition starts go
  before the composition**, not after it.
- **A click or a focus change during a composition keeps its text where it
  stands and ends it**, in a `RichTextEditor` and a `TextInputField` (with
  `TextInput`, `SearchField` and `PasswordField`). The input method went on
  composing at the old place and committed there later, or carried the
  composition into the next field. An undo, redo, cut, paste or format
  command, and a click on a control that takes no focus (a toolbar button,
  built with `focus_on_click(false)` or not focusable at all), end it the
  same way before they run.
- **A `CodeEditor` (and `PlainTextEditor`) ends a composition the same
  way**: a click, a tap or a hold in it, a focus change, an undo, redo, cut,
  paste, comment toggle or duplicate, and a click on a control that takes no
  focus keep the composition's text where it stands as one undo step and tell
  the input method it is over. A focus change threw the composition away,
  and the other cases left the input method composing at the old place. With
  several carets, the composition stays at the primary one.
- **Text typed or committed just before a click goes in where it was
  typed**, not at the click. The Microsoft Korean IME commits its syllable on
  the mouse press, so the syllable landed inside the word clicked on.
- **A `RichTextEditor` scrolled by its scroll bar draws a composition's
  underline under the composition**, not under an earlier line.
- **A paste into a `TextInputField` (with `TextInput`, `SearchField` and
  `PasswordField`) is an undo step of its own.** Pasted within a couple of
  seconds of typing, it joined the word typed before it, so one undo took
  both away.
- **A view of a shared document no longer shows a composition made in another
  view of it.** A `RichTextEditor`, editable or read-only, and a `CodeEditor`
  showed the input method's candidates as the writer chose among them in
  another editor of the same document. A view now shows only its own
  composition; every other view shows the text as recorded, with its own
  selection where it was, and changes once the composition is committed or
  cancelled. Its screen reader text and its selection are the recorded ones
  too.
- **A redo leaves the caret where the edit it redoes left it**, in a
  `RichTextEditor`, a `CodeEditor` and a `TextInputField` (with `TextInput`,
  `SearchField` and `PasswordField`): after redone typing, what is typed
  next goes after it, as in TextEdit and Word. Typing `abc def`, undoing,
  redoing and typing `Y` gave `abc Ydef`. An undo of a deletion now leaves
  the caret after the text it brings back, where it landed in front of it.
- **Ctrl+A in a table cell no longer acts on a table the application
  removed between two presses.** The `RichTextEditor` selects the document
  instead of a cell of a table that is gone.
- **The `password-field` example's Username field has an accessible name.**
  A screen reader announced it as an unnamed edit field.
- **The terminal sends ESC and the key's own character for Option+key on
  macOS** with `alt_sends_escape`, where it sent ESC and the composed
  character.
- **The item a widget points a screen reader at is focusable**: the current
  row of a `ListView` or `TreeView`, the focused cell of a `TableView` or
  `TreeTableView`, the cursor's tile in a `GridView`, the cursor's day,
  month or year in a `Calendar`, the selected segment of a
  `SegmentedControl` and tile of a `RadioTileGroup`, the highlighted row of
  a `MenuList`, of a `ComboBox`, `SearchField` or `CommandPalette` list, of a
  `CodeEditor` completion list and of the terminal's context menu, the link
  Tab stopped on in a read-only `RichTextEditor`, a chart's focused datum,
  and a `SceneView`'s roved transform handle or connect-flow magnet. On
  Windows each had the keyboard focus but reported `IsKeyboardFocusable`
  false, and Accessibility Insights labelled it "Not Focusable". A screen
  reader's or an automation client's focus request on such an item now
  moves the widget's cursor to it, as the arrow keys do, with the keyboard
  on the widget, and shows it as those keys do: a row, cell, tile, link
  (whole when it fits), menu row, list option, segment, radio tile or
  magnet is scrolled into view, in the widget and in an enclosing scroll
  area. A calendar's cell, a chart's datum and a transform handle are not,
  since their keys do not scroll either. Before, it left the cursor where it
  was.
- **A `ScrollArea` or a `GridView` asked to reveal two things in one turn
  shows the second.** Focus moving to a list out of the page's view, which
  then revealed its current row, scrolled past the row, or, for a list taller
  than the page, left it out of view. A reveal after a scroll not laid out
  yet, of a target that scroll left out of view, no longer overshoots it, and
  an instant reveal made during a smooth one lands where it was aimed instead
  of being carried on by the glide. A target that a scroll not laid out yet
  (a wheel notch, an offset the application wrote, a glide, an earlier
  reveal) took out of a `ScrollArea` or `GridView` is revealed
  again; it looked visible from the last layout and was skipped. A
  third-party scroll container is asked as before.
- **A `ScrollArea`'s smooth reveal follows the reduced-motion preference**:
  it jumps where the wheel's own tween already did.

#### Automation

- **A settle runs the post-mount actions**, as the app loop does each
  iteration, so a focus move a widget makes there (`DockingModel::focus_dock`)
  has happened when a settled reply is read, in a headless tree and through
  the live bridge.

#### App

- **On macOS, `Alt+<letter>`, `Alt+<digit>` and `Alt+<punctuation>`
  shortcuts and key handlers fire on Option chords**, which named the
  composed character and so matched nothing. Not covered: a letter Option
  makes a dead key (Option+E on a US layout) while a text field has focus,
  and Option with Shift and a key that is not an ASCII letter.
- **Only Alt pressed and released on its own opens the menu bar.** An input
  method's on/off key pressed with Alt (Alt+`, the Japanese IME toggle on a
  US layout) and chords such as Ctrl+Alt+Shift+U moved the focus to the
  in-window menu bar as a bare Alt tap does.
- **On Linux (Wayland), the input method's first candidate window after a
  field takes focus opens at the field's caret.** It opened at the screen's
  top-left corner (GNOME with IBus, after F10 and Escape) and moved into
  place only at the composition's second key.
- **On Linux, a composition the input method sends again after the field
  ended it is dropped.** On KDE Plasma (Wayland) with fcitx5, after a click
  or F10 during a composition, the input method sent its old composition
  again, which showed up in the field or in the next field focused.
- **An idle window costs less while an assistive technology is attached.**
  A frame that changed nothing a screen reader is shown (a caret blink)
  copied the whole accessibility tree twice and gave the platform's adapter
  one copy to compare node by node; it now copies nothing and gives it
  nothing to compare. A blinking caret in the `rich-text-editor` example
  cost about 30 % less CPU on Linux.
- **While an assistive technology is attached, a scrolling list or table
  hands it new positions at most ten times a second**, as it was meant to:
  the limit held nothing back, and every frame of a scroll sent them. A
  fling through the `data-grid` table now raises about 2.6 times fewer
  `bounds-changed` events on Linux. Content, focus and a change of the
  window's focus still reach the screen reader at once.

## [0.23.0] - 2026-10-27

### Added

#### Core

- **`AccessNodeBuilder::push_list_child`, `push_list_item_child` and
  `push_heading_child`** push a `Role::List`, a `Role::ListItem` (with its
  level and position) and a `Role::Heading` under a parent of the caller's
  choosing, keyed by the new `SyntheticKind::RichTextList` and
  `SyntheticKind::RichTextListItem`. A `match` over `SyntheticKind` needs
  the two new arms.
- **`TextSurface::accepts(StandardEdit)`** says whether the focused text
  widget takes Cut, Copy, Paste, Undo or the others at all in its current
  mode: a forward-only editor takes a paste and refuses a cut, which
  `is_read_only` cannot say. A host routing Edit commands to the focused
  surface greys its rows by it. It has a default, so an implementor written
  before it keeps compiling.

#### Widgets

- **`RichTextEditor::can_insert_line_break` and
  `EditorHandle::can_insert_line_break`** say whether `insert_line_break`
  would insert now: not where the break would go into a table cell or a code
  block. A menu
  row for it can grey itself out where it would do nothing. Like the call,
  they leave the command filter to the host.

### Changed

#### Core

- **`TextRunSource` has a new public field, `spoken_as`**, set with
  `TextRunSource::speak_as`: a character a reader hears as other text, such
  as an inline image's U+FFFC heard as its description, still one character.
  Code that builds a `TextRunSource` with a struct literal needs the field.

### Fixed

#### Widgets

- **A `RichTextEditor`'s context menu and touch selection toolbar offer no
  Paste when its command filter refuses one.** An editor built editable and
  switched to `CommandFilter::ReadOnly` kept its Paste and Paste Unformatted
  rows, and they wrote into it.
- **A Cut, Paste or Undo a host routes to a `RichTextEditor` obeys its
  command filter.** Routed through `TextSurface` (`ctx.text_surfaces()`),
  Ctrl+X under `CommandFilter::ForwardOnly` took the selected text away, and
  Ctrl+X and Ctrl+V wrote into a read-only editor. The surface's commands now
  do what the editor's keys do; the handle's own `cut` and `paste` still
  write, for a host acting on its own account.
- **Under a forward-only filter, a line break over a selection reaching into a
  code block or a table cell no longer lands there.** Shift+Enter and
  `insert_line_break` judged the place by the caret, and the break goes in
  after the selection.
- **A screen reader gets a `RichTextEditor`'s paragraphs apart.** The text
  it reads had no character between two paragraphs, so the end of one and
  the start of the next were one offset: End at the end of a paragraph read
  the next one's first letter, Right across the break was silent, a word or a
  paragraph ran on into the next one, and Enter added nothing a reader heard.
  Each paragraph now ends with its line break, as AccessKit reads a
  paragraph's end. The same holds in the read-only viewer and in table cells.
- **An inline image or footnote marker in a `RichTextEditor` is read in its
  place, once,** as its description. It was read after its paragraph, and
  counted as a character the document does not have.
- **A screen reader that moves the caret in a `RichTextEditor` puts it where
  it asked** after an accented letter or any other character longer than a
  byte. It landed one place further for each such character before it.
- **A caret on a table's own positions is reported to a screen reader.**
  Right from the paragraph before a table stops twice before the first cell,
  and a reader was told of no caret there; it is told the caret is at the
  first cell.
- **A screen reader gets a `RichTextEditor`'s lists as lists.** Each item's
  line starts with its marker as it is painted, its bullet, its number or
  its task box, which a reader steps over in one move and the caret never
  stops inside. Each list is a list node and each item an item node with its
  level, its position and the list's size, and a nested list is inside the
  item it follows. Items were read as plain paragraphs, with no marker and
  no depth. In a table cell an item reads its marker and has no node of its
  own, as a heading there has none.
- **A heading that opens a blockquote in a `RichTextEditor` is read in its
  place**, inside the quote. It was read after the quote's other text.

## [0.22.0] - 2026-10-27

### Added

#### cargo-teksilo

- **`cargo teksilo init` says when an app does not ask Windows for a larger
  main-thread stack**, and prints the `build.rs` that does. Windows gives the
  main thread 1 MiB, against 8 MiB on Linux and macOS, and a large app's debug
  build can overflow it while building its first window. The app guide's
  *Adding Teksilo* has the same snippet.

#### Settings

- **`AppPaths::runtime_dir()` and `AppPaths::create_runtime_dir()`: a short,
  per-user directory for an application's sockets and lock files.** It is
  `$XDG_RUNTIME_DIR/<app>` on Linux and the macOS per-user temporary
  directory (under `/var/folders/`) with the bundle id on macOS; Windows has
  none. A Unix socket's path holds 104 bytes on macOS, which the data
  directory under Application Support can leave too little of.
  `create_runtime_dir` makes it private to the user and refuses a symbolic
  link, a file, or a directory another user owns.

#### Widgets

- **Shift+Enter in `RichTextEditor` breaks the line inside a paragraph**,
  list item or quotation, for verse, a letter or song lyrics, as in
  LibreOffice, Word and Qt. It used to start a new paragraph, as Enter does.
  `RichTextEditor::insert_line_break` and `EditorHandle::insert_line_break`
  insert one from a menu row. In a table cell and a code block Shift+Enter
  still does what Enter does. Copied or dragged to another program, the break
  is a new line. A host that claims Enter in `on_key_preview`, such as a chat
  composer, now gets a line break from Shift+Enter instead of a paragraph.
  Needs text-document 1.14 and text-typeset 2.1.

### Changed

#### Widgets

- **`EditCommandKind` has a new variant, `InsertLineBreak`**, so a `match`
  over it needs an arm for it.

#### Settings

- **On macOS, settings and data now live in `~/Library/Application Support`,
  and are moved there.** `AppPaths::new` gave the Linux directories on macOS
  (`~/.config/<app>` and `~/.local/share/<app>`), where its documentation
  promised Application Support. They are now
  `~/Library/Application Support/<bundle id>/config` and `.../data`, the
  bundle id being `<qualifier>.<organization in lower case>.<Application>`.
  The first start moves an application's existing settings and data there,
  once; from another volume it copies them and leaves the originals. Linux
  and Windows are unchanged.

### Fixed

#### Core

- **A click outside an in-window modal reaches the control beneath again.**
  Since 0.21.0 a click outside a modal presented from the page (from the
  window's root, for instance) closed the modal and went nowhere, so the user
  had to click twice. It closes the modal and reaches the control under the
  pointer, as in 0.20.0; a click on the control that opened the modal still
  only closes it.

#### App

- **Releasing Alt no longer puts a window into menu-bar mode when the Alt
  press happened elsewhere.** After Alt+F4 closed a window, or Alt+Tab
  brought one forward, the window that took the focus read the release of
  Alt as a bare Alt tap and moved the keyboard focus to its menu bar, so the
  next key typed went nowhere. On Windows, Alt+Tab away from a window did the
  same to the window left behind. A tap now counts only when the window saw
  both the press and the release of Alt, with no other key between.
- **Alt+F4, or a window's close button, with an in-window modal open closes
  the modal, not the window.** The window's close guard ran over the open
  modal ("Save changes before closing?" over a settings dialog). A close the
  user asks for now does what Escape would in the modal, as Alt+F4 closes a
  dialog window and not the window behind it; a modal Escape cannot close
  stays, and nothing closes. The next request reaches the window, and the
  Alt of that Alt+F4 does not put its menu bar in keyboard mode.
  `ctx.close_window()` and a quit still ask the window's guard.
- **A restored window comes back on its own monitor, and inside the
  screen.** A window saved on a second monitor came back centred on the
  primary one, and a restored window could hang under the taskbar or past
  the edge of a smaller screen: its saved size was checked against the
  primary monitor's whole area, title bar not counted. It now comes back on
  the monitor it was on, moved into that monitor's work area (the screen
  less the taskbar, the Dock and the menu bar, the panels) and shrunk to fit
  if it must be, title bar included. Wayland still places windows itself.

#### Widgets

- **A custom title bar stays live under an in-window modal.** The modal's
  scrim covered it: while a dialog was open in the window, the window could
  not be moved, minimised or maximised, and its close button did nothing.
  It now drags by its title bar, a double click maximises it, its buttons
  and `WindowFrame` edges work, and the close button closes the modal as
  Escape would, whatever `TitleBar::close_action` it was given. What the app
  put in the title bar stays behind the modal.
- **Typing in a text field no longer takes the Snap layouts from a custom
  title bar on Windows.** A key, an edit command or an accessibility request
  in a `TextInputField`, `RichTextEditor` or `CodeEditor` mounted the
  window-wide layer that holds the touch selection handles, with no handle
  to show, and it stayed for the editor's life. A custom title bar counted
  it as covering its caption, so on Windows the whole bar answered as client
  area: no Snap layouts, and the caption buttons and drag worked only through
  the app. An embedded `WebView` hid under it too. The layer now mounts only
  once a finger raises a handle, and the title bar and a `WebView` count it,
  and any overlay that lets presses through, only where its handles are: the
  empty layer a finger leaves behind no longer hides a `WebView` either.

- **In `RichTextEditor`, a key pressed in the same frame as typing comes
  after the typing.** Typed characters wait for the next frame, and Enter,
  Backspace, the arrows, an edit command such as Ctrl+Z, a paste (by key,
  from the context menu or from the application) and a format command acted
  before them: typing "ab" and pressing Enter quickly
  gave a new paragraph holding "ab". Fast typing, automation and remote
  desktops could hit it.
- **Text from another program keeps its paragraphs and line breaks in
  `RichTextEditor`.** Text dropped from another program, and text an
  assistive technology writes (dictation, a braille display), went into one
  paragraph with its newlines inside it. Each paragraph break (`\n`, `\r\n`,
  U+2029) now starts a paragraph, as in a paste, and a line break (U+2028, or
  the vertical tab Word writes for one) is a line break inside the
  paragraph, in a paste too. A typed U+2029 starts a paragraph.
- **A single-line field keeps out a line or paragraph separator** (U+2028,
  U+2029) typed or pasted from another program, as it keeps out a `\n`.
  text-typeset 2.1 breaks the line at either, so the field showed two lines.
  Applies to `TextInput`, `PasswordField`, `SpinBox` and everything else
  built on `TextInputField`.

#### Platform

- **A window with a menu of its own keeps the Window and Help menus on
  macOS.** Its bar showed only its own menus, so a window minimised while it
  was in front came back only from the Dock. A window's menu that declares
  no Window or Help menu now shows the application menu's.
- **macOS no longer merges an application's windows into tabs by default.**
  The Window menu loses the tab rows (Show Previous Tab, Merge All Windows
  and the rest). `TeksiloAppBuilder::window_tabbing(true)` turns tabbing back
  on.
- **A menu titled like the standard Window or Help menu shows once in the
  macOS menu bar.** A model with its own Window menu, for the in-window bar,
  and `StandardMenu::window()` showed two Window menus on macOS. The own
  menu's rows now go into the standard one, below Zoom; the in-window bar is
  unchanged.
- **A custom-chrome window has the size it asks for on Windows, and no longer
  grows on every launch.** A window with `DecorationsMode::CustomChrome`
  opened larger than its configured size by the Windows frame (16 x 39 px at
  100 %), and its minimum and maximum sizes and a size set through
  `WindowState::size()` were off by the same amount. With saved window
  state, the larger size was saved and grew again at each launch. A size
  already saved that way is kept, not shrunk back.

### Security

- **`Cargo.lock` moves rustls, rustls-webpki, webpki-roots,
  webpki-root-certs, ctutils, crypto-bigint, zstd, zstd-safe and zstd-sys
  past their RustSec advisories**, which matters to the binaries installed
  with `cargo install --locked` (`cargo-teksilo`,
  `teksilo-automation-mcp`). The `zip` advisories remain: `zip` 6 and 8 come
  from text-document's EPUB and DOCX exporters.

## [0.21.0] - 2026-10-26

### Added

#### Widgets

- **`TextInput::on_commit_fn` and `TextInputField::on_commit_fn`**:
  "editing is finished, commit". It runs once per edit, before the command
  of a click on a control that takes no focus (`focus_on_click(false)`) and
  on a real blur, whichever comes first; `on_blur_fn` keeps meaning that
  focus left. An app that saved a field's text from `on_blur_fn` moves that
  code here.
- **The application menu.** The application tree declares one menu for the
  whole application with `ctx.set_application_menu(model)` (the
  `ApplicationMenuExt` trait, in the prelude), and a window shows it with
  `MenuBar::application()`, or shows a menu of its own instead with
  `MenuBar::from_model`. A row's intent is sent from the window's focus, so
  an action of the window takes it and the application tree's actions take
  what the window leaves; a row's `on_activate` closure runs in the
  application tree. A shortcut a row names, registered in the application
  tree, works in every window; a window that registers the same id itself,
  owned or shared (as its editors share their commands), keeps its own. A
  user's rebind of such a shortcut in a window's `ShortcutSettings` applies
  to the application: the application tree's registry holds it, and every
  window and the macOS menu bar show and take the new chord.
  On macOS, where the application menu is the menu bar once the app calls
  `install_native_menu`, `MenuBar::application()` defaults to
  `NativeMenuMode::Suppress` and renders only its leading and trailing slots
  in the window; `.native_on_macos(NativeMenuMode::Coexist)` keeps the strip.
  Declaring the menu from a window's tree does nothing, and panics in a
  debug build. Declaring the same model again changes nothing; build it
  once and declare a clone of it, since another model declared at every
  build of the root rebuilds every bar each time, which a debug build
  points out. On macOS, with `install_native_menu`, the application menu
  is the menu bar whenever the key window has no menu of its own (no
  `MenuBar::from_model` mirrored into the global bar), nor belongs to a
  window that has one (a modal dialog shows its owner's), and
  while no window is open; its rows' closures run in the application tree
  and their intents go from the focused window's focus, or to the
  application tree with no window focused. A window's own menu that
  declares no App menu shows the application menu's, and follows it when
  the application menu is declared again or changes.
- **Services, Hide Others and Show All in the macOS App menu.** The App
  menu has AppKit's rows in AppKit's order: About, Settings, the Services
  submenu, Hide (⌘H), Hide Others (⌥⌘H), Show All and Quit.
  `StandardMenu::services`, `hide_others` and `show_all` set their labels,
  in English by default.
- **Reflect-only radio menu items.** `MenuItem::reflect_radio` and
  `MenuEntry::reflect_radio` make a radio item whose dot follows a
  `Signal<usize>` but which does not write it when chosen: its `on_activate`
  or intent asks whatever owns the selection to change it. The radio
  counterpart of `MenuItem::reflect_checked` and `MenuEntry::checked`, for a
  selection that a two-way radio would write first, leaving its owner nothing
  to do.

#### App

- **`SIGTERM` and `SIGHUP` quit the application through its guards on
  Unix.** While the event loop runs, either signal asks the application's
  quit guard and every window's close guard once, with
  `QuitSource::Signal`, so a guard can save without asking; a refusal or a
  deferred answer is overruled (a box the guard asked for answers Cancel,
  shown or not yet), the settings are written, and the application ends
  normally instead of dying with nothing saved. Arriving while a quit waits
  on a guard's answer, it asks that guard again with the new source;
  answers already given stand. Both
  signals at once (systemd ends a login session with both) quit once. A
  signal the process was started with ignored (`SIGHUP` under `nohup`)
  stays ignored. `SIGINT` (Ctrl+C) keeps its default. The process exits
  with status 0. `TeksiloAppBuilder::handle_termination_signals(false)`
  leaves both signals to an application that handles them itself.
- **Commands report whether they have anything to act on.**
  `ActionBuilder::available_when` says whether an action can act now (a
  Copy with nothing selected), and `ActionBuilder::passes_on_when` whether
  its handler would pass the intent on; a menu row for the intent greys
  out from them, and dispatch ignores both.
  `BuildContext::command_available(name)` is the same answer as a
  `Signal<bool>`, for a toolbar button or any control bound to a command.
- **`Intent::origin_window()`** names the window an intent was sent in, so an
  action of the application tree knows which window a command came from.
- **`teksilo_settings::flush_every_writer()`** writes every settings writer
  of the process, for a program that runs without `teksilo-app`.
- **On macOS the Dock menu's Quit, AppleScript's `quit`, `terminate:` and a
  logout ask the application to quit.** AppKit ended the process at once,
  past every close guard and with nothing written. It now waits while the
  application runs a guarded quit, with `QuitSource::UserQuit`, or
  `QuitSource::SessionEnd` for a logout, restart or shutdown: a guard can
  ask the user, and a refusal keeps the application running (and cancels a
  logout); a second request while the first waits (a logout during a
  quit) joins it and is answered with it. Once the quit completes the
  settings are written and AppKit ends the process. Should the hook find
  the application delegate already answering the question itself, the
  application says so on standard error, in release builds too.
- **On Windows the end of the session quits the application through its
  guards.** Signing out, restarting or shutting down ended the process with
  nothing asked or written. When Windows says the session ends, every guard
  is asked once with `QuitSource::SessionEnd` and can save, nothing can
  refuse, and the settings are written before Windows ends the process;
  the session is never held up. An application with no window open hears
  it too.
- **The settings are written on every way out**: also when a quit with no
  time to ask ends the application, and when the event loop ends, before the
  operating system ends the process. The settings files the application
  opened itself (a `SettingsFile`, `PersistedListModel`, `MruList` or
  `SettingsStore`) are written too, with or without a `SettingsBundle`.
- **`WindowManager::most_recent_window`**, the window opened or focused last.
- **`QuitPolicy`, set with `TeksiloAppBuilder::quit_policy`.** The default,
  `LastWindowClosed`, quits when the last window closes, as before.
  `Explicit` keeps the application running with no window open.
  `initial_window` is optional under either policy: under the default one,
  the application tree may open the first window from `run_after_mount`,
  and `run` panics on its first turn only when no window is open once
  startup has run and no quit closed them. On macOS the menu bar then shows the
  application menu (see "The application menu" under Widgets), with a
  working ⌘Q.
- **Quitting the application from a handler.** `EventContext::quit`
  asks every open window's close guard in turn, as closing each window
  would, and ends the application once no window is left, under either
  quit policy. A guard that vetoes abandons the quit; one that defers
  holds it at its window, brought to the front, until its `CloseDecision`
  is answered, and a window whose own close is already waiting on an
  answer is not asked again. `EventContext::quit_forced` skips the guards
  (the pair named like `close_window` and `close_window_forced`),
  `quit_in_progress` lets a guard word its question for the application,
  and `cancel_quit` abandons a guarded quit (a forced quit, and one for a
  source that leaves no time to ask, go on).
  `TeksiloAppBuilder::on_quit_requested` installs the application's own
  guard, asked in the application tree before any window, which can refuse
  the quit or defer its answer the same way. `WindowOps` has matching
  defaulted methods, and `WidgetTree::has_modal_overlay` tells whether a
  dialog is up in a tree.
- **The application tree, for code that runs with no window open.**
  `TeksiloAppBuilder::app_root` builds the root of a widget tree that belongs
  to no window: never drawn, ticked by the event loop, sharing the
  application's theme, locale, text scale and app state. Its handlers can open
  windows and quit; its mount actions run at startup, so an application with
  no initial window can open its first one there. With no window open,
  `on_external_with_ctx` runs there, and so does a `subscribe_event_with_ctx`
  subscription registered there. Its dialogs are presented in the window used
  last of those not minimised (else in the window used last), or in a window
  of their own when none is open. Asked in answer to the user's input, or
  with an activation token, that window is restored and brought to the
  front; asked otherwise (a timer, another thread), it asks for the user's
  attention (the Dock icon bounces, the taskbar button flashes, until the
  user comes to the application) and takes the focus from no other
  application. A dialog that would open a window of its own (macOS,
  Windows) over a window that is minimised waits instead: it is shown,
  in front, on the first turn a window of the application takes the focus,
  and a quit answers a dialog still waiting as dismissed (a `MessageBox`
  reports its Escape button, Cancel). An
  intent a window leaves unclaimed is offered to it once, and one it leaves
  goes to the window used last (of those not minimised, when there is one),
  so a window's menu can fire a command only the application tree implements. A
  shortcut's intent nothing in the window takes goes to it too when one of
  its enabled actions takes it, so Ctrl+N bound in a window can run the
  application tree's `app.new` (not with focus in a dialog presented in the
  window, where the page's shortcuts do not apply); otherwise the key still
  goes to the focused widget. A chain of intents that actions on the two
  sides send in answer to each other stops after 64 crossings, and says so
  on standard error, in release builds too.
- **`WindowConfig::minimizable` and `maximizable`**, whether the title bar
  offers those buttons, on Windows and macOS and in a Teksilo `TitleBar`.
  **Behaviour change:** a modal window, and a native dialog the framework
  opens, now has only a close button. A modal window may ask for a maximise
  button with `maximizable(true)`, never for a minimise button: a dialog is
  minimised and restored with the window it blocks. Windows and macOS do that
  themselves; on X11 Teksilo does it where the window manager does not, as
  soon as the window manager changes the owner's state, and counts a dialog
  minimised once the window manager says it is. On Wayland a dialog does not
  follow its owner (no protocol reports a minimise or a restore).
- **`WithActivationToken`, an external payload with the activation token that
  came with it.** `on_external_with_ctx`, `on_app_event` and the app-event
  observers see the payload, and the first window the handler raises or
  opens is activated with the token, so a single-instance application's
  second launch brings its window forward on Wayland instead of only asking
  for attention. An intent the handler sends that the application tree (or
  a window) takes carries the token there, so the window that action opens
  is activated too. The `HeadlessApp::app_tree` field holds the
  application tree of a headless app, so an app root can be tested. See "The application tree" in the multi-window guide.

#### Core

- **A close guard can answer later.** `CloseResponse::Defer(CloseDecision)`
  keeps the window open until the decision is answered: `proceed()` closes
  it without asking the guard again, `cancel()` leaves it open, and
  dropping every clone unanswered cancels (a debug build says so). The
  decision is `Clone + Send`, so a dialog's result callback, an async task
  or another thread can answer it, and it knows its window, so a
  `MessageBox` answer that runs in a native dialog window of its own
  closes the right one. While the answer is pending, another close of the
  window asks nothing and brings it forward. A quit waits on it.
- **`focus_on_click(false)`, a control a click activates without taking
  focus.** On `WidgetBuilder`, `HandlerSet` and `WidgetWithHandlers`, as
  GTK's `focus-on-click` and Qt's `Qt::TabFocus`: a click or tap that
  would focus the widget activates it and leaves focus where it was, while
  Tab, a focus request and assistive technology still focus it. It belongs
  to the one widget: a text field inside a container built with it still
  takes focus from a click, and `PopoverButton` and `PopoverIconButton` pass
  it on to their inner button. Since such a click blurs nothing, the
  focused field first commits what was typed in it, as a blur would, once
  the click completes (a press dragged off the control or cancelled commits
  nothing), and for a screen reader's Click on such a control too (a
  `SpinBox`, `DateEdit`, `TimeEdit`, `DateTimeEdit`, `DateRangeEdit` or
  `HexColorInput` parses its text, a field's validator runs), so the
  command the click runs reads the new value. The field keeps focus: an
  `on_blur_fn` runs only when focus really leaves, once, and that blur does
  not commit again what the click committed. For controls that act on
  another widget's content, such as menu bar triggers and toolbar
  buttons.
- **`WidgetTree::next_unpainted_deadline`**, the timers of a tree that is never
  painted, and `TreeAppContext::ctx_subscription_target`, which tells a
  context-bearing subscription registered with no window from none at all.
- **`EventContext::quit_source()` and `QuitSource`**: a close guard or the
  `on_quit_requested` guard reads where the quit under way came from
  (`Application`, `UserQuit`, `SessionEnd`, `Signal`), `None` when no quit
  is under way. A guard can skip its dialog and save directly for
  `SessionEnd` and `Signal`. `WindowOps` has a matching defaulted
  `quit_source`.

#### Platform

- **The application menu for a native menu backend.**
  `NativeMenuBackend::set_app_menu`, defaulted, receives the application
  menu, with a `declared` flag that is `false` for the default App menu
  `teksilo-app` supplies when the app declared none; the backend posts a
  `NativeAppMenuEventPayload` for an item chosen in it.
  `NativeMenuHandle::set_app_menu` installs it with its activations, and
  `NativeMenuHandle::app_activation` answers for its items.
  `MemoryNativeMenuBackend::app_menu` returns the one last set.
- **`taskbar`**, the per-OS half of `WindowConfig::skip_taskbar`, and on X11
  `x11::ewmh::mark_skip_taskbar`, `x11::ewmh::net_wm_state` and
  `x11::ewmh::is_dialog_type`.

### Changed

#### Core

- **An intent sent from a menu or a popover reaches the actions of the
  widget it is attached to.** Its walk to the root used to stop at the
  overlay's content, so only window-global actions could take it; it now goes
  on from the widget the overlay is attached to, up to the window's root: a
  context menu's rows reach the right-clicked widget and its ancestors, a
  popover's buttons the button that opened it. This holds when the handler
  closes the overlay as it sends the intent. Scoped shortcuts do not cross:
  a key pressed in a popover goes to the popover's field, never to a scoped
  shortcut of the widget it is attached to. **Behaviour change:**
  an action registered with `register_action` on such a widget or an
  ancestor now takes these intents before a window-global one does.
- **A dialog presented in the window goes first, as a dialog in a native
  window of its own does** on macOS and Windows. While it is open, an intent
  sent inside it (or inside the command palette) reaches its own actions,
  then the window-global actions registered by widgets inside it; what they
  leave walks on to the page, from the widget the dialog was opened from,
  then reaches the page's other window-global actions, and then the
  application tree. A dialog opened over another leaves its intents to that
  one first. Keys stop at the dialog: with focus in it, or with nothing
  focused while it is up, only the global shortcuts registered by widgets
  inside it apply, none of the page's, scoped or global, and a shortcut's
  intent reaches nothing of the page. A row chosen in the macOS menu bar is
  input as a key is: its intent stops at the dialog too, and the row is
  greyed out when only the page would take it. So the page's Ctrl+N bound to an
  application-tree action does not fire inside the dialog, while a button
  of the dialog that sends the same command reaches it. The standard edit
  shortcuts and the application menu's shortcuts work everywhere. An intent
  sent as the dialog closes (its button closes it, then sends; a palette
  row) walks on from the same widget, or, sent from focus, starts at the
  focus the dialog gave back, or at the window's root when nothing was
  focused. An intent sent from the page while a dialog is up (only a
  programmatic send can be) reaches every window-global action.
  **Behaviour change:** an action the page registers with `register_action`
  on the widget a dialog was opened from or an ancestor now takes the
  dialog's intents, after the dialog's own actions, and a
  `register_shortcut_global` shortcut of the page no longer fires inside an
  in-window dialog or the command palette: register the shortcut in the
  dialog. The command palette answers the chord of the command that
  presented it, so the key that opened it still closes it from inside.
- **`EventContext::send_intent_from_focus` reads the focus after every
  overlay the handler closes has given it back.** A menu row that closed its
  menu and sent from focus started at the row, inside the closing menu.
- **`EventContext::dismiss_all_except_hosts` gives back the focus it takes
  away.** Focus held in one of the overlays it closes goes back where it was
  when the lowest of them opened, as Escape gives it back. It was left with
  nothing focused.
- **A context-menu factory that declines sends its intents from the widget
  the menu was asked for**, so every factory's widget is on their way to the
  root. They started at the window's root.
- **Breaking.** `CloseResponse` has a third variant, `Defer(CloseDecision)`,
  and is no longer `Copy`, `PartialEq` or `Eq`. A `match` on it needs the
  new arm.
- **Breaking.** `WindowConfig::on_close_blocked` receives a `CloseDecision`:
  the callback is `Fn(&mut EventContext, CloseDecision)`, where it was
  `Fn(&mut EventContext)`. With `can_close` false and the callback set, a
  close defers on that decision, so its confirmation can `proceed()` (the
  window closes, and a quit waiting on it goes on) or `cancel()`. Without
  the callback a blocked close is still a final veto.

#### App

- **An intent a native dialog window leaves unclaimed goes to the window it
  blocks** (from that window's focus, then up its owners), and then to the
  application tree, as an in-window dialog's leftover intent walks on to the
  page. It was dropped, so a `MessageBox` answer on macOS and Windows that
  sent the document a command instead of closing it by id reached no action
  of the document. A key's intent, and a macOS menu bar row's, is the
  dialog's input: what the dialog leaves of it goes to the application tree
  only, as an in-window dialog keeps it from the page.
- **Breaking.** `WindowManager::refocus_modal_child` takes `&mut self`, since
  it may restore the window it raises.

#### Widgets

- **A `TitleBar` offers only the window's own buttons.** Its minimise and
  maximise buttons, the Minimize and Maximize rows of the window menu it
  builds on X11, and maximising by double click follow the window's
  `WindowConfig::minimizable` and `maximizable`, so a modal dialog's bar has
  no minimise button.
- **Breaking.** `WindowControlsLayout::minimize_id` and `maximize_id` are
  `Option<WidgetId>`, `None` for a button the window does not offer.
- **Breaking.** `MenuItemState` has a new variant, so an exhaustive `match`
  on it needs a `ReflectRadio` arm.
- **A `MenuModel` row whose only effect is its intent greys out while
  choosing it would do nothing**: no enabled action on its route from the
  window's focus, no global action of the window, none of the application
  tree's, or the action the intent would stop at has nothing to act on. The in-window row follows that while its menu is open; the macOS
  menu bar is brought up to date after every turn of the event loop, from
  the key window's focused widget as it is, where its rows send their
  intent (a field in an open popover included), so a row there greys out
  exactly when choosing it would do nothing; while a dialog presented in the
  key window is open, its intent stops at the dialog, so a row only the page
  behind it takes greys out, as AppKit disables a document's items under a
  modal panel. A row
  with an `on_activate` closure stays enabled (its `enabled` alone decides),
  and so does a two-way `checkable`, `tri_checkable` or `radio` row, which
  writes its state when chosen, in the window as in the macOS menu bar. An
  action that may decline when it runs counts as taking the intent.
  After F10, a menu's rows answer for the widget focused before the bar,
  where a chosen command goes, not for the bar's title.
- **The macOS App menu's Quit asks the application to quit.** It goes
  through every window's close guard, as `EventContext::quit` does,
  instead of sending AppKit's `terminate:`. With `StandardMenu::quit_intent`
  it sends that intent, and still asks the application to quit when nothing
  takes it, so ⌘Q works with no window open in an app that handles its quit
  command in its windows only.
- **A `MenuModel` entry chosen in the window sends its intent from the
  focused widget,** as its shortcut and the macOS menu bar do: Edit ▸ Copy
  copies in the focused field, and `register_action` on the window's root is
  enough for a menu command. Its intent started at the menu row and reached
  only window-global actions.
- **A click on a toolbar command leaves focus where it was.** A
  `Toolbar`'s buttons, dropdown buttons and overflow chevron, and a tab
  bar's scroll arrows, take no focus from a click, so a command sent from
  focus acts on the editor the user was working in, and a toolbar dropdown
  or overflow menu gives focus back to it. The keyboard still reaches them.
- **A click on a menu bar leaves focus where it was.** Its titles, and a
  collapsed bar's hamburger, take no focus from a click, so a menu opened
  with the mouse or a finger gives focus back to the widget the user was
  working in, however it closes. After F10, a bare Alt tap or Alt+letter,
  Escape closes the open menu and leaves focus on its title, and Escape on a
  title gives focus back to the widget focused before; choosing a command,
  or clicking the menu away, gives it back too, before the command is sent.
  A press on a title used to focus it, the menu gave focus back to the
  title, and Escape on a title did nothing.

#### Platform

- **Breaking.** `StandardLabels` has `services`, `hide_others` and
  `show_all` fields, for the App menu's new rows.
- **Breaking.** `NativeMenuNode::Item` and `MenuItemDelta` have a `visible`
  field: a native menu item is installed hidden rather than left out, and
  shown or hidden in place. Code that builds an item, or a delta without
  `..Default::default()`, has to set it.
- **A key window with no menu of its own shows its owner's menu or the
  application menu on macOS.** A modal dialog shows the menu of the window
  it blocks (up the chain of owners), as AppKit keeps the bar for a sheet or
  a panel; another window shows the application menu, or, when the app
  declared none, keeps the bar shown before; an application menu declared
  meanwhile shows at once. Such a window kept the bar of the window key
  before it. While no window is open the bar shows the application menu,
  where it was empty, and closing the key window no longer hands the bar to
  an arbitrary remaining window. `MemoryNativeMenuBackend` follows the same
  rule (`shows_app_menu`).
- **Breaking.** `NativeMenuActivation` has a `quits` field: the activation
  of the App menu's Quit row says it is one. Code that builds an activation
  has to set it.
- **Breaking.** `PlatformWindow::new_with_a11y` takes an `activate` flag:
  `false` shows the window without making it the key or focused window
  (macOS, and on Windows for a window built with `with_active(false)`).
  Pass `true` for the previous behaviour.

#### Settings

- **`OpenedSettings::flush_all` also writes what the application's own
  settings files hold** (a `SettingsFile`, `PersistedListModel` or `MruList`
  the app opened itself), not only the bundle's store and window state.
  One that cannot be written no longer keeps the others from being
  written: every one is tried, and the first error is returned.

#### cargo-teksilo

- The agent instructions `cargo teksilo init` installs, and the application
  guide on docs.rs, have a section on windows, menus and quitting: the
  application tree and its menu, controls that take no focus from a click
  and `on_commit_fn`, dialogs, close and quit guards answered with a
  `CloseDecision`, `quit_source`, and `QuitPolicy`. `cargo teksilo update`
  installs them.

### Fixed

#### Widgets

- **Check and radio items in the macOS menu bar change when chosen.** A
  `MenuModel` entry made with `checkable`, `tri_checkable` or `radio` changed
  its signal when chosen in the window, but from the native menu bar only its
  intent and action ran. **Behaviour change:** an action that changed the
  signal itself to make up for this now changes it a second time: remove that
  write, or keep it and make the entry reflect-only (`checked`,
  `reflect_radio`).
- **Picking a segment from a `SegmentedControl`'s overflow menu calls
  `on_change`,** by click, keyboard or assistive technology, as the
  documentation says. The selection changed but the callback never ran.
- **A `Toolbar` toggle action in the overflow menu toggles.** Activating it
  left the state unchanged, and in a debug build opening the menu panicked.
  Its row shows the checkmark and no icon.
- **A widget built disabled works once its `enabled` signal turns it on.**
  `Snackbar` with a custom trigger, `Calendar`, `ColorPicker`, `SpinBox` and
  `DateEdit` bound to a `Signal<bool>` that started `false` stayed partly
  disabled after it became `true`: the snackbar never opened, the calendar
  was no Tab stop and ignored clicks and keys, the picker's strips, spinners
  and buttons stayed disabled, the spin box's field and step buttons took no
  input, and the date edit's field, calendar button and arrow keys did
  nothing.
- **A tab follows its `TabInfo::enabled` signal.** A tab kept the state its
  signal had when the `TabWidget` was built: one built disabled could never
  be selected, and one built enabled could not be disabled.
- **A `ToolBox` item follows its `ToolBoxItem::enabled` signal.** An item
  kept the state its signal had when the `ToolBox` was built, for clicks,
  arrow keys and the actions offered to assistive technology.
- **The macOS menu bar's menu titles and App menu labels follow a locale
  change.** Only the rows' titles did; File, Edit and the App menu's About,
  Hide and Quit kept the language the menu was installed in until the menu
  itself changed.
- **A `MenuModel` entry hidden with `visible` reappears in the macOS menu
  bar when its signal turns true.** It was left out of the native menu, and
  came back only when something rebuilt the menu.
- **Edit menu rows for cut, copy, paste, paste unformatted, select all, undo
  and redo, in a window's `MenuBar` and in the macOS menu bar, are greyed out
  when the focused text widget has nothing for them to act on**: Copy with
  nothing selected or in a masked password field, Cut also in a read-only
  widget, Paste in a read-only widget, Select All in an empty one, Undo and
  Redo with nothing to undo or redo. This covers `TextInputField` (and
  `TextInput`, `PasswordField`, `SpinBox`, `SearchField`), `RichTextEditor`,
  `CodeEditor` and `LogView`; a code editor and a log view copy the caret's
  line, so their Copy needs text, not a selection. A row asks the action its
  command would stop at: a field with nothing selected greys Copy even under
  the application's own Copy, which choosing it would never reach, and a
  widget that passes a command on (Cut in a read-only field, Undo with no
  history under `set_empty_history_passes_on(true)`) leaves the row to the
  action it passes it to. The shortcuts behave as before.

#### Core

- **A click on a control fires only that control, even under an ancestor
  that both taps and drags.** Such an ancestor follows every press inside it,
  so that a drag from the control can still move it, and on the release it
  fired its own tap as well. A button in a split `DockingLayout` pane
  collapsed the pane's accordion, and a button or checkbox in the header of a
  `ToolBox` with `on_header_drag` selected its section.

#### App

- **With several windows open, application-level work runs in the window
  used last.** An `on_external_with_ctx` handler, and the automation bridge
  when no window is named, ran in whichever window claiming focus came first
  in an unordered map, and every new window claims focus until the OS says
  otherwise. They now run in the window opened or focused last. A window that
  never received the focus also stops claiming it once another window takes
  it, so it no longer keeps its caret and animations running as if active.
- **The close-confirmation recipe closes the right window on macOS and
  Windows.** There a `MessageBox` is a native window of its own and its
  answer runs in it, so the documented `ctx.close_window_forced()` closed
  the dialog and left the document window open. The guide and the
  `close-confirmation` example now defer the close and answer it through
  its `CloseDecision`, which knows its window.
- **A dialog window opened with no input from the user no longer takes the
  focus from another application.** A modal window comes to the front when
  it opens in answer to the user's input or over a window that has the
  focus, itself or through one of its dialogs; otherwise (a timer's,
  another thread's) it opens where it is, without taking the keyboard from
  the window the user is typing in (on macOS and Windows; on X11 and
  Wayland the window manager decides). On macOS a dialog opened over a
  minimised window is no longer drawn with that window still in the Dock.
  A window's `MessageBox` or `present_modal` asked that way is presented as
  the application tree's is, in a window of its own (macOS, Windows) or in
  the window alike. While its window is not focused, itself or through one
  of its dialogs, the application asks for attention once for it (the Dock
  icon bounces, only while the application is in the background; the
  window's taskbar button flashes until it comes to the front; on X11 an
  urgency hint, withdrawn when the window or a dialog of it takes the
  focus); a second dialog from a window whose first dialog has the focus
  opens in front and asks for nothing. One
  that would open a window of its own over its window minimised waits: the
  dialog is shown, in front, when its window takes the focus; its window
  closing, or a quit, answers it as dismissed (Cancel). One asked in answer
  to the user's input, or a quit's question, does not wait: its window is
  restored and the dialog shown over it in front, ahead of any the window
  owes.
- **A restored window opens where it was on macOS.** It opened a title
  bar higher each time: macOS placed the content's corner at the saved
  position, which is the frame's. A `WindowConfig::position` is now the
  frame's corner there too, as on Windows and X11 (Wayland ignores a
  position), and a dialog opens centred over its owner rather than half a
  title bar above.
- **The application's services are dropped as the event loop ends**, on
  every platform, so a service's `Drop` runs (the analytics adapters'
  final send): on macOS, AppKit ends the process after a Dock Quit, a
  logout or an Apple-event quit without `run()` returning, and nothing was
  dropped then. Code after `run()` in `main` still does not run in that
  case on macOS; the guides say where to put it.
- **A `MessageBox` in a window of its own (macOS, Windows) has room for its
  padding.** Its window was the requested width, the panel's padding left
  out, so the box was centred past the window's sides and its buttons
  touched the edges. A native dialog window now grows to its content on
  both axes, never below the requested size, and its frame is centred on
  its window's frame on the size it grows to (computed from the content's
  size, it sat half a title bar low). The user cannot shrink it below its
  content. Once the window system gives it another size than the one
  asked for (a screen too small), a later change of its content keeps its
  corner.
- **A small window comes back at its own size.** A window configured
  smaller than 320 x 240 with no `min_size` (a tool palette) was restored
  at least 320 x 240, so it grew on its first restore. The floor is now the
  smaller of 320 x 240 and the window's configured size on each axis.
- **A window that was never moved saves where it was.** A window opened
  with no position and left where the window system put it (macOS centres
  it, Windows cascades it) saved its position as (0, 0), and reopened in the
  corner of the screen. Its `WindowState::position` now holds the position
  the window system gave it as it opened, on macOS and Windows; on X11 the
  window manager may place it after that, which the state follows once the
  move is reported, and Wayland reports no position at all.
- **`ctx.focus_window(id)` raises the window its handler runs in.** That
  window is out of the window list during its own dispatch, so raising it
  did nothing, which is the common case in a single-instance handler.
- **`ctx.focus_window(id)` brings back a minimised window.** It stayed in
  the Dock or the taskbar, and on macOS the application was not activated.
- **A window minimised when the application quit comes back where it was,
  at its size** (Windows). Its saved geometry held the minimised window's
  position (-32000, -32000) and zero size, so it came back 320 x 240 in the
  middle of the screen. A minimised window's `WindowState` keeps the size
  and position it has when shown.
- **Linux builds compile one copy of x11rb again.** Since 0.17.0 teksilo
  depended on x11rb 0.14 while winit uses 0.13, so every build compiled
  both. Teksilo is back on winit's 0.13 line, and CI's check for a single
  x11rb, which passed despite the two, now catches a fork.
- **The menu bar title that holds the keyboard focus is drawn highlighted.**
  After F10 or Alt the focus was on a title drawn like the others.
- **Signing out of Windows no longer kills the application after five
  seconds.** wgpu's OpenGL backend keeps a hidden window on Windows that
  never answers, and Windows waited on it, then ended the process without
  telling the application. The OpenGL backend is now left out on Windows
  when Direct3D 12 or Vulkan works (an explicit `WGPU_BACKEND` still
  decides), and the application saves and quits as soon as Windows asks
  whether the session may end.
- **`taskkill` without `/F` quits an application with no window open**
  (Windows), as `SIGTERM` does on Unix: its guards are asked once with
  `QuitSource::Signal` and the application ends. It destroyed winit's hidden
  event-loop window, and the application kept running but heard nothing
  more, not even the end of the session. A `taskkill` that reaches that
  window while windows are open asks the guards, as the Dock's Quit does
  (`QuitSource::UserQuit`).
- **Closing the console an application runs in quits it through its
  guards** (Windows; an application built as a console program and run from
  a console, as `cargo run` does). Windows ended it at once, the guards
  never asked and nothing saved, and a sign-out did the same, as it closes
  the console first. A closing console reads as `QuitSource::Signal`, a
  logoff or shutdown heard there as `QuitSource::SessionEnd`.
- **A minimised dialog comes back when the window it blocks is clicked,**
  when that window takes the focus some other way (its title bar, Alt+Tab,
  its taskbar button), and when a quit stops at its window. Raising it left it
  minimised, with the window it blocks refusing input, and a click on the
  title bar did not raise it at all.
- **Closing a window closes its dialogs.** A modal dialog stayed open,
  blocking nothing, when the window it blocks was closed by id, and the
  application did not quit when its last window closed. A window the OS
  destroyed on its own
  (Windows destroys an owned window with its owner) stayed counted too.
  A dialog closed with its window, by a forced close or a quit, is answered
  through its own Cancel path first: a `MessageBox` reports its escape
  button, dismissed programmatically, in the window's tree and as a native
  modal window alike, where its result callback did not run at all. A
  native modal window closed by any route runs its request's `on_dismiss`
  too, as an in-tree one always did.
  **Behaviour change:** the close button of a window a dialog blocks (and
  Alt+F4, Cmd+W, `ctx.close_window()` on it) brings the dialog forward and
  closes nothing, as on macOS and Windows natively; close the window by id
  from the dialog's answer instead.
- **On macOS a dialog is key again once the window it blocks comes back
  from the Dock.** Minimised alone, then restored, the window took the focus
  while AppKit still hid its dialog, so raising the dialog did nothing: the
  window stayed key and swallowed the first click or key. The dialog is now
  raised when AppKit shows it again, unless the user went to another
  application meanwhile.
- **A dialog opened from its parent window's own handler belongs to the
  parent.** It was opened as a window of its own: not kept above the parent,
  not centred over it, and with a taskbar button of its own on Windows.
- **A dialog on X11 is a window of its own, transient for its parent,** and
  a modal dialog (`_NET_WM_WINDOW_TYPE_DIALOG`, `_NET_WM_STATE_MODAL`) to the
  window manager. It was created inside the parent window, clipped to it.
- **Two windows opened with one `WindowConfig::id` no longer lose it.**
  Closing either left `find_window` finding neither; the one still open now
  keeps the id. A debug build warns when a window opens with an id another
  open window has.
- **`WindowConfig::skip_taskbar` keeps the window out of the taskbar** on
  Windows and X11. It had no effect anywhere. Wayland and macOS have nothing
  per window to apply it to, as its documentation now says.
- **A command from the macOS menu bar acts in the window you are working
  in.** A native menu item's intent started at the first root of the window
  whose menu it was: the debug inspector's wrapper once the inspector is
  installed, so an action registered with `register_action` on the app's
  root never ran, and that window even while a dialog or a window with no
  menu of its own was in front. The intent now starts at the focused widget
  of the window with the OS focus, as the item's shortcut does (Edit ▸ Copy
  copies in the focused field of the dialog in front), and at that window's
  root when nothing is focused. An intent nothing in that window takes goes
  on to the application tree, not to the window whose menu it is. The
  item's `on_activate`, and the state write of a check or radio entry, run
  first, in the window whose menu it is, anchored at its root (the app's
  root, inside any wrapper).
- **Intents sent from app callbacks start at the app's root, inside any
  wrapper around it.** Close guards, file dialog results, external payloads,
  a global shortcut with nothing focused, and an intent another tree left
  unclaimed with nothing focused started at the debug inspector's or the
  toast host's wrapper, and missed actions registered on the app's root.

#### Platform

- **The App menu is first in the macOS menu bar wherever the model declares
  it.** Declared after File, File's rows showed under the application's name
  and About, Hide and Quit in a second, ordinary menu. A second App menu in
  one model is left out, and a debug build now says so, on every platform.
- **The macOS Window menu and the Dock icon's menu list the application's
  windows.** A window's row went into the Window menu of the bar shown when
  it opened, not of the one shown afterwards, and the window opened at
  startup was in neither, so documents were missing from both lists. A bar
  with no Window menu now registers a hidden one, so the Dock icon's menu
  lists the windows too. A modal dialog and a window opened with
  `WindowConfig::skip_taskbar` are not listed, as AppKit's sheets and panels
  are not, and neither is a window the app hid (one minimised to the Dock
  is).

## [0.20.0] - 2026-10-19

### Added

#### KDE Plasma

- **New crate `teksilo-theme-kde`, the KDE Plasma preset.** `light()` and
  `dark()` are Breeze Light and Breeze Dark (ids `kde.light`, `kde.dark`);
  `light_with_accent` and `dark_with_accent` apply an accent as Plasma's
  colour settings do, `PlasmaAccent` lists Plasma's ten accent swatches with
  stable names for saving a choice, and `from_scheme` themes any KDE colour
  scheme. Breeze's colours, radius, focus ring, text sizes and motion, the
  scheme's muted colours in an inactive window, and the preset's own colours
  under the OS increase contrast preference (7:1 text, 4.5:1 outlines).
  `KdePalette` carries the whole resolved scheme.
- **Breeze chrome for the stock controls.** Buttons (`Filled` as the default
  button, `Ghost` and `Link` flat), tool and split buttons, check boxes,
  radio buttons, switches, line edits (`TextInput`, an editable
  `RichTextEditor`), combo and spin boxes, sliders, menus, popups, tooltips,
  list and tree rows, tables, tabs, scroll bars and progress bars are drawn
  and sized as Breeze's, growing to the density's target size; other widgets
  keep Teksilo's chrome in Breeze's colours and shapes.
- **Breeze made readable.** Where stock Breeze or the user's scheme falls
  short of WCAG (secondary text, links, status and focus colours, outlines,
  the scroll-bar thumb, text on the accent, an inactive window's shading, a
  translucent colour), the preset lifts the colour, keeping its hue, and
  check box, radio and table rows are 24 px to stay target sizes. The crate
  documentation lists every deviation from Breeze and the known limitations.
- **The theme of the live KDE desktop.** `from_desktop` builds it from a
  `KdeDesktop`: the colour scheme with the user's accent, the desktop's
  fonts as the text styles (the controls grow with them), its animation
  speed (0 means reduced motion) and its `breezerc` settings. `native_theme`
  gives that theme on a desktop using the Breeze widget style, `None` on any
  other.
- **Plasma's fonts, optionally.** The themes write in the bundled Inter and
  JetBrains Mono at the sizes of Plasma's Noto Sans and Hack. The
  `bundled-fonts` feature embeds Noto Sans and Hack (about 5.6 MB; pass
  `font_registrar()` to `TeksiloAppBuilder::register_fonts`), and
  `system-fonts` uses the desktop's installed copies. Neither changes a size.
- **New crate `teksilo-kde-scheme`.** Reads a KDE desktop from contents the
  caller supplies, touching no file or environment and running no command:
  the configuration cascade (`KConfig`), colour schemes (`KdeColorScheme`,
  resolved into KDE's palette, accented as Plasma does), fonts and the whole
  desktop (`KdeDesktop`), with KDE's colour arithmetic in `math`.
- **The `theme-kde` feature of `teksilo`**, the preset in
  `teksilo::prelude::kde`. Its font features are not forwarded.
- **`native_theme_kde()` on `TeksiloAppBuilder`** (`TeksiloAppBuilderKdeExt`,
  in the prelude). A window built in `ThemeMode::Native` on a KDE desktop
  with the Breeze style shows Breeze's chrome in the desktop's live colours,
  fonts and animation speed, at the window's density; elsewhere it keeps
  IntUI in the desktop's colours. `ThemeMode::FollowSystem` is unaffected,
  and switching to Native at runtime re-tints but keeps the shapes the
  windows were built with.

#### Theming

- **`PaintProjection`.** A theme registered with `with_paint_projection`
  paints its own colours in an inactive window and under the OS increase
  contrast preference; `BuildContext::prefers_high_contrast` reads the
  preference at build time.
- **A negative `ShapeTokens::focus_ring_offset`** draws the focus ring
  partly or wholly inside the control; every stock ring follows it.
- **Style hooks for sizes and states.** `StandardItemStyle`, `TableStyle`,
  `TabStyle`, `ScrollBarStyle` and `ProgressBarStyle` declare their row,
  header, tab, thumb and bar sizes at the active density;
  `StandardItemStyle::selection_emphasis` says whether a selection mutes
  with view focus or only with the window, and
  `MenuItemStyle::pressed_label_role` colours a pressed row's label.
  `StandardItemStyle::min_height_decorated` sets the height of a row with a
  check box or leading slot, and `ProgressBarStyle::paints_busy_indicator`
  lets a style draw an indeterminate bar's motion in place of the sweep.
  Every default keeps an existing style as it was.
- **`ComponentStyleSlots::NAMES`**, the name of every theme-wide style slot.
- **More desktop colours in the native theme.** `ColorTokens::from_os_colors`
  uses a report's view, link, status and focus colours, made readable where
  they fall short.
- **`teksilo_tokens::contrast`** and **`MotionTokens::scaled`** (durations
  times a desktop's animation-speed factor).

#### Platform and app

- **`os_theme::query_native_desktop`** gives the desktop's colour report
  and, on KDE Plasma, the KDE desktop itself; **`OsThemeWatch`** reports each
  appearance change on Linux, reconnecting when the session bus goes away.
- **Native and follow-system themes update live.** Under `ThemeMode::Native`
  or `ThemeMode::FollowSystem`, every window takes the desktop's new accent,
  colour scheme or light or dark setting without a restart, and reduced
  motion follows the desktop's animation speed. On a KDE session with no
  bus, changed KDE files are read when a window takes focus.
- **`TeksiloAppBuilder::native_theme`** answers each `NativeThemeRequest`
  with the app's own Native-mode theme, or `None` for IntUI in the desktop's
  colours; `resolve_native_theme` gives the theme a request resolves to,
  `configured_native_theme()` returns the installed factory, and
  `presets::intui::from_os` is the IntUI default on its own.

#### Demos and documentation

- **The widget catalog offers KDE**: KDE Light and KDE Dark in the theme
  switcher, `--theme kde-light` and `--theme kde-dark` for Breeze's chrome,
  and `--theme system` for Native mode, which is Breeze on a Breeze desktop.
- **A guide to Native mode**, and the KDE preset in the README, the styling
  guide and the application guide.

#### cargo-teksilo

- `cargo teksilo update` brings what is already installed to the tool's
  release: the probe harness, the project's agent instructions, and the
  `teksilo-automation-mcp` and `cargo-teksilo-fmt` binaries on PATH. It lists
  the changes and asks first; `-y` skips the question, `-i` asks per action
  and shows the equivalent command, `--dry-run` only lists. `--agent` limits
  it to the project's agent instructions, `--user` updates the ones under the
  home directory instead. It ends by saying to restart the agent session or
  the MCP server when it replaced what they run.
- `cargo teksilo status` reports `cargo-teksilo-fmt` on a `Fmt` line, and the
  tool's own version on a `Tool` line; `--json` adds `formatter`,
  `tool_outdated` and `tool_update_command`.

### Changed

#### Theming

- **Breaking.** **`OsThemeColors` is `#[non_exhaustive]` and has ten new
  fields** (`view_bg`, `view_fg`, `alternate_bg`, `inactive_fg`, `link`,
  `link_visited`, `error`, `warning`, `success`, `focus`). Outside
  `teksilo-tokens`, build it with the new `OsThemeColors::new(scheme)` or
  `OsThemeColors::default()` and assign fields, not a struct literal. It
  now implements `PartialEq`.
- **Breaking.** **`MacOsMenuItemStyle` and `FluentMenuItemStyle` are no
  longer unit structs**; they hold their `MenuItemRecipe` in `recipe`. Use
  `::default()` for the compact sizes, `::for_tokens` for a density's or
  `::new` with a recipe.
- **The native theme takes more of a GTK theme's colours.**
  **Behaviour change:** with a GTK theme that ships its CSS (Breeze GTK, for
  example), `ThemeMode::Native` also follows its content surface, editor
  text, link, error, warning and success colours, and Breeze GTK's focus
  colour.

#### Platform

- **Linux desktop settings are read without `busctl`.** The portal and the
  screen reader flag are read over the session bus directly; a silent bus
  delays startup by at most a second, where each read waited up to 25 seconds.
  They are now also read without `busctl` installed and from portals older
  than version 2 of the settings interface.
- **A Linux session is KDE only when it says so.** **Behaviour change:**
  `XDG_CURRENT_DESKTOP` must list `KDE` or `KDE_FULL_SESSION` be `true`,
  checked before GNOME. A name merely containing KDE no longer counts.
- **Native mode on KDE reads all of KDE's configuration.**
  **Behaviour change:** every `kdeglobals` KDE reads, `kdedefaults` and
  `XDG_CONFIG_DIRS` included, with administrator locks honoured; without
  colours of its own, the look-and-feel package's or named scheme's, as in
  KDE. Before, only the user's own `kdeglobals` was read.
- **Native mode on KDE takes the user's accent.** **Behaviour change:** the
  accent is KDE's selection colour, as KDE applications show it, and a
  chosen `AccentColor` applies to a scheme the profile never wrote. The
  portal's accent is used only when no `kdeglobals` can be read. The view,
  link, error, warning, success and focus colours are read from the scheme
  too, so a desktop with another widget style shows them in IntUI.
- **Light or dark on KDE follows the colours.** **Behaviour change:** a
  scheme is dark when its window background is, not when its name says
  "dark", so Breeze Twilight is no longer taken for light.
- **Reduced motion follows KDE's animation speed.** **Behaviour change:** an
  instant speed (`AnimationDurationFactor=0`) turns on
  `AccessibilityPreferences::reduced_motion`.

#### App

- **A theme that follows the OS keeps the app's density.**
  **Behaviour change:** under Native and FollowSystem, a window's theme and
  each OS change keep the app's density instead of resetting to compact.
- **A Native window opens in the window system's light or dark state when
  the desktop states neither.** **Behaviour change:** before, it always
  opened light.
- **A FollowSystem window opens in the desktop's light or dark preference.**
  **Behaviour change:** before, it went by the window system alone, which Linux
  never gives, so it opened light on a dark desktop.
- **A Native theme keeps the desktop's colours without a light or dark
  preference.** **Behaviour change:** on GNOME's default style, an OS change
  and `follow_system_theme` keep its accent and GTK colours, not plain IntUI.
- **An OS theme event that changes nothing no longer relays out and
  repaints every window.**

#### cargo-teksilo

- `cargo teksilo status` prints the `cargo install` command for a tool, an
  automation server or a formatter that is older than the app's Teksilo,
  including a patch-level difference, which it previously reported as
  matching. The server's JSON `state` can now be `older`.
- `cargo teksilo update --user` replaces `agent install --user --force` as the
  remedy `status` gives for a differing user-scope copy.
- `cargo teksilo init` and `update` no longer ask when `$CI` or `$CLAUDECODE`
  is set, even on a terminal: they print the listing and exit with an error
  naming `-y`, which now tells an agent to show the list to the user first.

### Removed

- **Breaking.** **`TabRecipe::tool_window_height` and
  `recipe_tab_style::TAB_TOOL_WINDOW_HEIGHT`.** Nothing read them. Drop
  `tool_window_height` from a `TabRecipe` struct literal.

### Fixed

- **Builds without link-time optimisation embed each bundled font once,**
  4.8 MB less in a debug build of an app with text input.

#### Theming

- **List and tree rows are as tall as the active style says.**
  **Behaviour change:** a self-measuring row is 24 px under macOS and 40 px
  under Fluent at the compact density, rising to the density's target size
  above it. Before, every row was at least 28 px (44 px with a subtitle).
- **Table rows and headers are as tall as the active style says.**
  **Behaviour change:** 24 px under macOS and 40 px under Fluent at the
  compact density, rising to the target size above it (Int UI rows to 32 px
  at comfortable, 44 px at touch), where every table had 28 px rows under a
  32 px header. A height the app sets still wins, here and for rows.
- **Tabs are as tall and as padded as the active style says.**
  **Behaviour change:** without a `tab_bar_height`, 26 px under macOS and
  32 px under Fluent (8 px padding) at the compact density and 44 px at
  touch, where every tab was 50 px with 12 px padding. Int UI tabs stay
  50 px, their padding growing with the density.
- **Scroll-bar thumbs are as long as the active style says.**
  **Behaviour change:** at least 28 px under macOS and 30 px under Fluent at
  the compact density, where every thumb was held at 24 px.
- **Accent chrome a recipe builds follows high contrast.**
  **Behaviour change:** a `Filled` button's fill and a button's focus border
  take the high-contrast palette, as the other accent controls did.
- **High contrast keeps each theme's own colours and reaches its targets.**
  **Behaviour change:** Int UI, macOS, Fluent and Material 3 lift their own
  accent, focus ring, secondary text and selection until text reaches 7:1
  and the ring 4.5:1. Before, every dark theme took Int UI's teal, and macOS
  and Fluent kept black text on their accent below 4:1.
- **macOS and Fluent sliders under right-to-left layout.**
  **Behaviour change:** a horizontal slider runs from the right, so the knob
  stays under the pointer and moves the way the arrow keys point.
- **macOS and Fluent vertical sliders.** **Behaviour change:** the minimum
  is at the bottom and `ArrowUp` moves the knob up; the knob used to sit
  opposite to the value.
- **macOS and Fluent menus at touch densities.** **Behaviour change:** the
  separators, the shortcut column and a `max_visible_items` cap follow the
  density, as the rows did. macOS rows stay 22 px.
- **A menu row shows its pressed state while a pointer holds it.**
  **Behaviour change:** before, only Enter or Space showed it.
- **A breadcrumb crumb shows its hover, focus and link colours.**
  **Behaviour change:** before, every crumb painted in the secondary text
  colour, and assistive technology could neither click nor focus it.

## [0.19.0] - 2026-10-16

### Added

#### WebView

- **`WebView` shows a surface engine's page inside the window.** With a
  backend whose `rendering()` is `Surface`, the widget paints the picture the
  engine draws into, one frame pixel per device pixel, so the page clips, sits
  under popovers and dialogs, and scrolls inside a `ScrollArea` like any other
  content. The engine is told the page is hidden while it is dormant or
  scrolled out of view. Pointer, touch, wheel and keyboard input over the page
  is forwarded to the engine at the page pixel it landed on; keys only while
  the page holds the keyboard, and never Ctrl+Tab, which stays the way out.
- **`WebViewHandle::send_input` and `WebViewInputEvent`.** The input the
  widget forwards to a surface engine (pointer, touch, scroll, key, input
  method, clipboard command), in the page's pixels; a native view ignores it.
- **`WebViewRegistry::pump` and `WebViewPumpPayload`.** A surface engine that
  needs to run on the UI thread posts the payload, and the registry passes the
  pump on to `WebViewBackend::pump`. `teksilo-app` answers the payload on the
  UI thread without redrawing any window.
- **The Servo backend renders pages.** `ServoBackend` is now a surface
  backend: each page renders offscreen into an OpenGL context of its own, on
  the hardware adapter, or on the software one where there is none, with a
  console warning. It needs no window of its own, so it works under Wayland.
  A frame identical to the previous one costs no upload, a dormant or
  scrolled-out page is throttled in Servo, and animated pages run at most 60
  frames a second, only while they animate. The page is in automation
  screenshots, with no `webview_hole_possible` warning. Inline HTML
  (`.html(...)`, `load_html`) loads as a `data:` URL, and the widget reports
  its URL as `about:blank`.
- **Servo pages take input.** Mouse buttons and moves, touch and pen
  contacts, the wheel (lines and trackpad pixels), keys and input-method text
  while the page holds the keyboard, and clipboard commands reach the page. A
  page sees no physical key code (`KeyboardEvent.code` is `"Unidentified"`):
  Teksilo's key events carry none.
- **A surface page and the application share the keyboard.** Application
  shortcuts resolve first: the standard Copy, Cut and Paste act on the page's
  selection while it holds the keyboard. Focus leaving the frame takes the
  keyboard from the page (`WebViewHandle::blur`). The page's cursor shows over
  it and the input method's candidate window opens at its caret
  (`WebViewEvent::CursorChanged`, `WebViewEvent::InputMethodArea`).
- **Servo pages report their events.** Navigations (`on_navigation`), URL
  changes with no load behind them (`url_signal`) and the page taking or
  giving up the keyboard (`page_focused_signal`) now reach the widget, beside
  the load and title events it already had, and its console messages reach
  `on_console_message`.
- **`window.ipc` on Servo.** `window.ipc.postMessage(m)` in a Servo page now
  reaches `on_message`, as on wry. Two messages posted back to back may arrive
  out of order.
- **A Servo page's dialogs are shown.** `alert()`, `confirm()`, `prompt()` and
  `<select>` lists reach a `WebViewControlPresenter` in app state
  (`teksilo_webview::controls`, `WebViewEvent::ControlRequested`,
  `WebViewHandle::answer_control`). `install_web_view_default` installs
  `teksilo::webview_install::WidgetsControlPresenter`, built on `MessageBox`,
  `InputDialog` and `MenuList`; with no presenter each gets its default answer.
  File and colour pickers and the page's context menu are cancelled.
- **A Servo page's accessibility tree is in the application's.** The page's
  headings, paragraphs, links and text are mirrored under the `WebView`'s
  `Role::WebView` node (`WebViewEvent::PageAccessibility`,
  `PageAccessibilityUpdate`), for a screen reader to read. Servo takes no
  accessibility actions back, so the page is still operated through the frame
  and forwarded input.
- **`WebView::on_console_message`.** Receives each console message with its
  level and text: a Servo page's own console output, and the reports a backend
  posts about itself (an operation it cannot perform, Servo falling back to its
  software renderer). They were dropped before.
- **`MemoryWebViewBackend::surface` and `memory_surface_registry`.** A surface
  test backend that commits one frame of the bounds' device-pixel size on every
  `set_bounds` and records forwarded input (`WebViewOp::Input`,
  `MemoryWebViewRecords::input_log`).

### Changed

#### cargo-teksilo

- **The agent instructions say where to start and what exists.** The skill
  and the brief written into `AGENTS.md` and the other agents' rules files
  open with four guides to read first (features, first application, widgets
  overview, guide index) and a rule to search before adding a dependency or
  building infrastructure. The brief gains a table of the optional
  subsystems: the umbrella feature that enables each (`async`, `tokio`,
  `async-std`, `web-view`, `terminal`, `automation`, `telemetry`, the theme
  presets), where to start, and the two crates added as direct dependencies
  (`teksilo-charts`, `teksilo-scene`).
- The skill no longer carries hand-written "verified against" version stamps
  or counts that go stale; the release-written "ships with" stamp is its only
  version claim.

#### Documentation

- The features page covers `DockingLayout` and the `Terminal` widget.

#### WebView

- **A backend says how its engine shows a page.** `WebViewBackend::rendering`
  returns `WebViewRendering::NativeSubview` (a native view over the window, as
  wry does) or `WebViewRendering::Surface { orientation }` (offscreen, into a
  `LiveImageWriter` the widget passes to `open`, its rows laid out as
  `orientation` says).
- **Breaking.** For a custom backend, `WebViewBackend::rendering` is required,
  and `WebViewBackend::open` and `WebViewRegistry::open` take the writer as a
  new `surface` argument (`None` for a native view). `WebViewEvent` has four
  new variants (`CursorChanged`, `InputMethodArea`, `ControlRequested`,
  `PageAccessibility`) and `WebViewOp` three (`Blur`, `AnswerControl`,
  `Input`), so an exhaustive `match` on either needs their arms;
  `WebViewOp::Open` has a new `surface` field. `SyntheticKind` (in
  `teksilo-core`) has a new `WebPageNode` variant.
- **On wry, `load_html` loads a new page.** It used to rewrite the current
  document in place; it now navigates to the HTML, with the load and
  navigation events a navigation brings. Back and forward call the engine's
  own history instead of running `history.back()` and `history.forward()` in
  the page.

### Fixed

#### Widgets

- **A `RichTextEditor` sized to its content (`min_lines` / `max_lines`) kept
  its old height after a single change of width,** such as a window leaving
  fullscreen. The text re-wrapped, but the editor, and anything laid out
  against it, stayed at the height of the old wrap until some unrelated input
  caused another layout. The new height now reaches the layout on the next
  frame.

#### WebView

- **`servo-backend` builds in this repository again.** Its lockfile now holds
  `pkcs1` at 0.8.0-rc.4: the `rsa` release in Servo's dependencies does not
  compile against 0.8.0-rc.5, which its requirement allows. An application
  that enables `web-view-servo` needs the same pin in its own lockfile:
  `cargo update -p pkcs1 --precise 0.8.0-rc.4`.
- **A second Servo `WebView` no longer panics.** Every web view a
  `ServoBackend` opens now shares one engine; Servo allows only one per
  process. A second `ServoBackend` in the same process shows the error state
  instead of panicking.

## [0.18.0] - 2026-10-15

### Added

#### Core

- **`ModalPlacement` and `ModalRequest::placement`.** An in-tree modal can be
  anchored by its top edge (`ModalPlacement::Top { offset }`) instead of
  centred, for a surface whose height changes while it is open. Backed by the
  new `OverlayPlacement::TopCenter`. `OverlayPlacement::is_modal` says which
  placements the tree treats as modal: `Centered` and `TopCenter`.
- **`EventContext::send_intent_from_focus`.** Sends an intent from whichever
  widget holds focus once the handler's other effects have been applied, a
  modal dismissal included, the way a keyboard shortcut is sent. A surface
  that closes and then runs a command reaches the actions registered around
  what the user was working in.

### Changed

#### Core

- **`ModalRequest` has a `placement` field.** Code building a `ModalRequest`
  with a struct literal must add `placement: ModalPlacement::Centered`; the
  constructors set it.

#### Widgets

- **A text field selects all of its text only when focus arrives by Tab.**
  `TextInputField`, and `TextInput`, `SearchField`, `PasswordField` and
  `SpinBox` built on it, used to select all on any focus that was not a
  click: a dialog opening, a modal or popover closing, an application's
  `request_focus`, a screen reader's focus. Those now leave the text and
  the caret as they were. A focus the tree restores after a rebuild puts
  the caret at the end. `InputDialog` selects its default text when it
  opens; an application that wants the text selected on a focus of its own
  calls `TextFieldHandle::select_all`.
- **`CommandPalette` has a new look.** It opens near the top of the window
  and is as tall as its list, up to ten rows. Each row is one line,
  `Category: Name`, with the letters the query matched in bold, the
  command's description after it, and the shortcut drawn as a key. Rows grow
  with the global text scale. The arrow keys wrap
  at either end; Home and End move the search field's caret.
- **A presented `CommandPalette` lists cut, copy, paste, undo, redo, select
  all and the editors' own commands,** and runs them in the editor it was
  opened over. An embedded palette still leaves them out.
- **New message `command-palette-category`** in every widget locale, the
  category prefix of a palette row (`File:`).

### Fixed

#### Core

- **A rebuild that destroyed the focused widget put focus on the first
  focusable widget of the rebuilt subtree,** whichever one the user was in,
  so typing after a form rebuilt went on in its first field. Focus now
  comes back to the widget at the same position.

#### Widgets

- **Closing a dialog, popover or menu over a text field selected the
  field's text,** so the next key replaced it.

- **A `CommandPalette` with no match rebuilt itself every frame** for as long
  as nothing matched, and drew its "No matching command" text outside the
  panel.
- **Clicking a palette row ran nothing.** It now runs the command.
- **Typing in the palette moved the caret to the end after every key,** and
  each key or arrow press also lost an input method's composition. The
  search field is no longer rebuilt as the query changes.
- **A palette command reached only window-global actions.** It now reaches
  an action registered on, or around, the widget the palette was opened
  over.
- **The palette's keyboard scrolling assumed seven visible rows,** and left
  the highlight out of view at other densities, at other text scales and
  after a scroll with the wheel.
- **The highlighted palette row had no outline,** so the highlight was
  colour only.
- **A presented palette given its own `on_dismiss` stayed open** after
  running a command. It now closes, and the hook still runs once.

## [0.17.2] - 2026-10-14

### Added

#### Core

- **`FocusOrigin::Restored` and `EventContext::focus_origin`.** When a
  rebuild destroys the focused widget, the tree now puts focus back on its
  successor with the `Restored` origin rather than `Programmatic`. Like
  `Programmatic`, it leaves the focus ring as it was. An `on_focus(true, …)`
  handler can read the origin from `EventContext::focus_origin`, which is
  `None` outside a focus gain. `FocusOrigin` is `#[non_exhaustive]`, so a
  match with a wildcard arm keeps compiling.

#### Widgets

- **List buttons for a rich-text toolbar: `current_list_style`,
  `set_list_style` and `toggle_list`.** `RichTextEditor` and `EditorHandle`
  could make a list (`insert_list`) but could not say whether the caret was
  in one, so a toolbar's "Bullets" and "Numbering" buttons could neither show
  as pressed nor take the list away. `current_list_style` returns the style
  of the caret's list, or `None` outside one. `toggle_list(ordered)` is a
  word processor's button press, as one undo step: in a list of that kind
  the paragraph leaves it (with a selection, every selected paragraph does);
  in a list of the other kind the whole list changes kind and keeps its
  depth (with a selection, the selected paragraphs become a new list); and
  outside a list it makes one. `set_list_style` restyles the caret's whole
  list. `rich_text::list_style_is_ordered` sorts a `ListStyle` into the two
  kinds: disc, circle and square are bullets, and the rest are numbered.

### Fixed

#### Widgets

- **A search field that rebuilt itself as the user typed kept only the last
  character.** In a `CommandPalette`, or any field whose own value rebuilds
  an ancestor, each keystroke recreated the field. The tree put focus back
  on the new field, the field took that for a keyboard focus and selected all
  of its text, and the next keystroke replaced it. A `TextInputField`
  (`TextInput`, `SearchField` and `SpinBox` are built on it) now puts the
  caret at the end of its text on a restored focus instead. The previous
  caret position is lost with the destroyed field, so editing in the middle
  of a field that rebuilds this way still moves the caret to the end.

## [0.17.1] - 2026-10-13

### Added

#### Core

- **`TextSurfaces::set_empty_history_passes_on`.** With it on, a text
  widget with nothing to undo declines Undo, and one with nothing to redo
  declines Redo, so the `edit.undo` / `edit.redo` intent reaches the
  application's own action from the keyboard: an application whose Undo
  falls back to a wider history once the caret's own is exhausted gets
  that fallback from Ctrl+Z again, as it had before 0.17.0 made the focused
  widget answer first. `RichTextEditor`, `TextInputField` (and the fields
  built on it) and `CodeEditor` honour it, asking their document when the
  command runs rather than the debounced `can_undo` signal. Off by default.

## [0.17.0] - 2026-10-13

### Added

#### Core

- **Rebindable edit shortcuts.** Every widget tree registers `edit.undo`,
  `edit.redo`, `edit.cut`, `edit.copy`, `edit.paste`, `edit.paste_plain` and
  `edit.select_all` (`StandardEdit`) on their usual chords, in an `edit`
  category. `ShortcutSettings` lists them under Edit, named in the
  application's language, so a user can rebind them or give them a second
  chord. `StandardEdit` is in the prelude.
- `BuildContext::register_shortcut_shared` and
  `ShortcutRegistry::register_shared` register a global shortcut that several
  widgets declare together. It stays registered while any of them lives.

- **`clear_focus`.** `EventContext::clear_focus` and
  `WidgetTree::clear_focus` drop the keyboard focus, so nothing is focused.
  A click on space that takes no focus still keeps it, as in Qt and AppKit;
  `on_tap(|_, ctx| ctx.clear_focus())` on a background gives the browser
  behaviour.
- `AccessibilityInfo`, from `WidgetTree::accessibility_node`, carries a
  node's value, numeric value and range, and custom-action labels, after the
  application's `access_*` overrides.
- `OverlayPlacement::BelowSelection`, the mirror of `AboveSelection`: below
  a rectangle, flipping above when there is no room.

- **`AsyncCompletionHandle::drain_into`** runs the completions of
  `spawn_local_with` against a headless tree, each with an `EventContext`, so
  a handler that shows a toast or a modal after an `await` can be tested.
  `spawn_local_with` no longer panics in a context without a window.
- **`WidgetTree::try_accessibility_node`** answers `None` for a destroyed
  widget, and `AccessibilityInfo::published` says whether assistive
  technology can reach the node: a dormant page, an excluded or merged
  subtree and a hidden node are not published.
- `BuildContext::attached_tap_buttons` reads the buttons an `on_tap`
  attached to a node from outside answers to.

- `WidgetTree::declared_cursor(id)` reads the cursor a widget declares, and
  tells a declared `Default` from none, so a test can check a `.cursor(..)`
  without hovering it. `current_cursor` is documented: the cursor shown now,
  which changes as the pointer enters or leaves a node.

#### Widgets

- **Rebindable editor shortcuts.** `RichTextEditor` declares `format.bold`,
  `format.italic`, `format.underline` and `format.insert_paragraph`
  (`FormatShortcut`), and `CodeEditor` declares `code.toggle_comment` and
  `code.duplicate` (`CodeShortcut`), on their usual chords. They are listed in
  `ShortcutSettings` under Format and Code while an editable editor exists. A
  read-only viewer declares none. Toggle comment also answers `Ctrl+Shift+/`,
  for the layouts that type `/` with Shift.

- `localize_standard_shortcuts` names the standard edit shortcuts of a
  registry in the active language. `teksilo-app` calls it for every window.
- `ShortcutSettings` has a toolbar: a search field, "Find by keys" (press a
  chord to list the commands that use it), "Modified only" and "Reset all…".
  `ShortcutSettings::toolbar(false)` hides it; `modified_only(signal)` binds
  the "Modified only" state.
- `keystroke_parts` returns the label of each key of a chord, one per key cap.
- `BuiltInIcons` has `reset` and `keyboard` icons.
- **`GridView::detail_row_when`** says which tiles have a detail band, from
  the same `TileContext` `detail_row` receives. A tile it refuses is no longer
  offered to a screen reader as expandable, and activating it opens nothing.
  Without it, every tile is still offered as one.

- **`TextInput` appearance.** `TextInput` and `TextInputField` take a
  `text_style` (a typography role that follows the theme, or a fixed style),
  shaped at its size and in its family, with the placeholder matching and the
  field's height following the line; a `text_alignment` that places a text
  narrower than the field at its start, centre or end, the caret, clicks,
  selection and IME window following; and a `text_color` from a colour, a
  role or a signal, for instance one colour at rest and another while
  focused. `TextInput::min_height` replaces the field's minimum height, under
  the default, Fluent and macOS styles alike.
- **`Slider::jump_on_press`** moves the value when a mouse button goes down
  on the slider, not when a drag starts or the button is released; touch and
  pen are unchanged. `value_tooltip_placement` puts the value readout above
  or below the thumb, or at the pointer while dragging
  (`SliderValueTooltipPlacement`), and `value_tooltip_style` gives it a
  tooltip style of its own.
- **`GridView::min_columns` and `max_columns`** bound the column count of
  fixed-width and adaptive tiles; a minimum the width cannot afford narrows
  the tiles rather than overflowing. `column_alignment` places a block of
  columns narrower than the viewport at the leading edge, the centre or the
  trailing edge.
- **`ScrollArea` scrolls sideways on Shift+wheel** when it can scroll
  horizontally, like `TabBar` and the table views;
  `shift_wheel_scrolls_horizontally(false)` turns it off.
  `reveal_bars_on_hover(true)` shows overlay scroll bars while the pointer is
  over the area.
- `SplitterModel::set_pane_visible_immediate` hides or shows a pane without
  sliding it.
- `MenuList::inset` sets the gap between a menu's surface and its rows
  (4 dp by default), and `MenuList::surface_style` gives one menu its own
  popover style, ahead of the theme's, without touching combo-box dropdowns.
- A `ButtonStyle` can pick the label colour per interaction state with
  `label_text_role_for`, for example to brighten it on hover. Existing
  styles and the presets are unchanged.
- `MessageBox::title_alignment` and `button_alignment` place the title and
  the buttons, for instance centred as in a macOS alert.
- `Checkbox` and `RadioButton` take `label_style`, `label_color`,
  `caption_style` and `caption_color`.

- **Scroll handles on the data views.** `handle()` on `ListView`,
  `TreeView`, `TableView`, `TreeTableView` and `GridView` returns a
  cloneable handle that scrolls the mounted view to an item
  (`scroll_to_index` / `ensure_index_visible`, `scroll_to_row` /
  `ensure_row_visible`, and `GridViewHandle::reveal_band`). It can be taken
  before mount, survives rebuilds, and is applied at the next layout, so it
  lands on the right item after a same-turn insert, expand or opened detail
  band, also with auto-measured row heights.
- **`GridView::detail_visible_span_signal`** reports which part of the open
  detail band is on screen, so a band holding hundreds of rows can build
  only the rows in view.
- `PopoverWidget::on_close_with` tells the callback why the popover closed
  (`DismissReason`).

- **The keyboard cursor of a data view.** `GridViewHandle`, `ListViewHandle`
  and `TreeViewHandle` gain `cursor()`, `set_cursor(..)` and a read-only
  `cursor_signal()`. In a multiple selection the cursor moves apart from the
  selection; setting it moves the focus ring and the announced item without
  moving keyboard focus, the selection or the scroll position.

#### cargo-teksilo

- **`symbol` lists a struct's public fields**, with their types and docs,
  and says when the struct also has fields that are not public. The theme
  token structs (`ColorTokens`, `TypographyTokens`, `TextStyle`, …), whose
  whole API is their fields, can now be read from the tool. `-f json` gains
  `fields` and `restricted_fields` on each struct.
- **`symbol` shows what each enum variant carries**: `KeyDown { key: Key,
  modifiers: Modifiers, text: Option<String> }`, `Fraction (f32)`. The JSON
  variants gain the same `shape`.
- **`symbol` finds methods and free functions.** A name that is not a type
  answers with its owner instead of "unknown type": `symbol
  subscribe_frame_tick` shows the method on `BuildContext` and says to look
  up `BuildContext` for the rest; `symbol spawn_blocking` shows the free
  function in teksilo-async. A trait's method comes first (`on_tap` is
  `WidgetBuilder`'s). `Type::method` narrows to one owner, and a name with
  many owners (`new`) lists the `Type::name` forms to pick from.
- **`symbol` finds macros**: the procedural macros (`res!`, `tr!`,
  `teksu!`, `#[derive(IntentKind)]`) with their crate's usage doc, and every
  `#[macro_export]` macro (`compile_in_locales!`, `lit!`) with the forms it
  accepts. They answered "unknown type" before.
- **`symbol` says where to import each item from**: an **Import:** line
  under every type, function, constant and macro gives the shortest `use`
  path through `teksilo` (`teksilo::core::ObserverHandle`,
  `teksilo::prelude::Theme`), the umbrella feature it needs when a default
  build lacks it (`WebView`: `web-view-headless` or `web-view`), the crate to
  add when `teksilo` does not re-export it (`teksilo_scene::SceneView`), or
  that nothing outside its crate can reach it. `-f json` gains `imports`,
  every path, best first. rustc suggests none of these paths.
- **`symbol` prints methods under the doc of the `impl` block they are
  written in**: `WidgetTree`'s test API now reads as "Simulated input" and
  "Test inspection", each introduced by what it is for.

- **`status` reports the `teksilo-automation-mcp` on `PATH`**, and whether
  its version matches the app's teksilo; when it does not, it prints the
  `cargo install teksilo-automation-mcp --version <x>` line. `--json` gains
  `automation_server`.
- **`symbol` prints a setter's default** when the type's constructor sets
  the field to a literal: `HStack::spacing` defaults to `0.0`.
- **`symbol` resolves an enum variant** to its enum: `symbol
  FixedColumnCount` shows `GridSizing`.

#### Automation

- `inspect_node` and `layout_tree` report each widget's declared `cursor`,
  and `query_pointers` gives the hovering pointer the cursor the window
  shows.

#### Documentation

- The generated catalog pages list the same fields and variant payloads,
  and each item's import path.
- The layout guide and the skill say that a widget added as a tree's root
  is laid out at the whole viewport, and how to test one at its own size.

### Changed

#### Core

- **Behaviour change:** a shortcut whose intent no `Action` handles no longer
  consumes its key: the focused widget receives it as a plain `KeyDown`. An
  intent every action passed on with `Propagated` counts as not handled.
- **Behaviour change:** an application shortcut on `Ctrl+Z`, `Ctrl+Y`,
  `Ctrl+X`, `Ctrl+C`, `Ctrl+V`, `Ctrl+A`, `Ctrl+Shift+Z` or `Ctrl+Shift+V`
  now shares its chord with a standard edit shortcut. Handle the `edit.*`
  intent with an `Action` instead. The same holds for `Ctrl+B`, `Ctrl+I`,
  `Ctrl+U` and `Ctrl+Enter` while a `RichTextEditor` exists, and `Ctrl+/` and
  `Ctrl+D` while a `CodeEditor` does.
- **Behaviour change:** under a touch or a pen, a widget with no width or
  height no longer catches a press that misses near it.
- **Breaking.** `OverlayPlacement` has a new variant, so an exhaustive
  `match` on it needs a `BelowSelection` arm. `TextInputStyleConfig` has a
  new `min_height` field.

- The `Debug` text of a mounted widget built with handler methods says the
  handlers moved to the tree, instead of showing an empty set with
  `cursor: None`.

#### Widgets

- **Behaviour change:** undo, redo, the clipboard and select-all in
  `TextInput` and the fields built on it, `RichTextEditor`, `CodeEditor` and
  `LogView`, and select-all in `ListView`, `TreeView`, `TableView`,
  `TreeTableView` and `GridView`, follow the `edit.*` bindings instead of
  fixed chords. A command a widget declines (Cut or Paste in a read-only
  field, a command its filter refuses) reaches an application's `Action` for
  the same intent.
- **Behaviour change:** bold, italic, underline and the forced paragraph
  insert in `RichTextEditor`, and comment and duplicate in `CodeEditor`,
  follow the `format.*` and `code.*` bindings instead of fixed chords.
- The context menus of those editors show the bound chord.
- A `TableView` or `TreeTableView` without a multi selection mode no longer
  takes `Ctrl+A`.
- `CommandPalette` does not list the standard edit commands, nor the
  `format.*` and `code.*` ones.
- **Behaviour change:** `ShortcutSettings` is redesigned. Chords are drawn as
  key caps and are the controls: clicking one, or Enter on it, records a new
  chord in place, and the `+` beside it adds an alternative. The Rebind,
  Rebind 2nd and Reset buttons are gone; a changed row is marked with a dot
  and gets its own reset button.
- **Behaviour change:** `ShortcutSettings` asks before it takes a chord from
  another command (`confirm_conflicts` is on by default).
- `ShortcutSettings` refuses a chord without Ctrl, Alt or ⌘ (except function
  keys), and the chords the system or the framework keeps (Ctrl+Tab, Alt+F4,
  Alt+Tab, ⌘Tab, ⌘Space and others), and says why.
- `ShortcutSettings` is one Tab stop; the arrow keys, Home and End move
  between its rows and columns. Each control's accessible name says the
  command and its chord, and the group titles are headings.
- `ShortcutSettings` sorts commands by name and groups by title, in the
  interface language, translates all its text, and searches the text of the
  chords instead of the internal ids. A shortcut that is currently disabled
  can still be rebound.
- **Behaviour change:** Shift+wheel scrolls a `ScrollArea` that can scroll
  sideways horizontally (see Added).
- **Behaviour change:** in a right-to-left layout, a `GridView` of
  fixed-width tiles that leaves width over now puts its columns at the right
  edge, its leading edge.
- `child_opt` on `VStack`, `HStack`, `ZStack`, `Grid`, `ColumnFlow`,
  `MasonryLayout` and `Wrap` takes a widget id, as `child` does.
- `GridView::ensure_index_visible` leaves a tile that is already fully
  visible alone, whatever the anchor.

### Fixed

#### Core

- **A focus request into a control that the same handler reveals was
  lost.** Showing a `Switcher` page or a `visible_when` branch and asking for
  focus on a control in it moved the focus, at the next layout, to the page's
  first control, or dropped it. The request now waits for that layout and
  focuses the control it named.
- **`accept_tap_buttons` retargeted a widget's own click.** Widening an
  application's `on_tap` on a `Slider` to the secondary button made a right
  click jump the value and a left click do nothing. A tap mask (and the
  double-tap, triple-tap and long-press masks) now applies to the handlers
  set beside it; a widget's own keep their buttons.

- **A popover that opens on a right click closed and reopened** on a second
  right click on its trigger. A press on the trigger now toggles it whenever
  the trigger accepts that button.

#### Widgets

- **`set_column_pinning(id, PinnedSide::None)` could not unpin a column
  declared pinned** on a `TableView` or a `TreeTableView`: it put the column
  back on its declared side. It now unpins it, as dragging the column out of
  its pane does. Giving the column's declared side removes its override.
- **Removing a row from a large keyed selection in a `ListView` or a
  `TableView` cost the row count times the selection.** The selection now
  drops the removed keys after reading each of the view's keys once, as a
  `GridView`'s does.

- **An `OverlayTrigger` around a composite control did not open on a pointer
  click** when the control's focus stop handled taps itself: only Enter,
  Space and a screen reader's click opened it. It now opens on the click,
  with the button mask the application set.
- **`ComboBox` announced a value its trigger did not show** when the bound
  selection was not among the items. It now announces the placeholder it
  shows.

- **A cursor-only move in a `ListView` or `TreeView` was not announced.**
  With a multiple selection, Ctrl+arrows moved the cursor but a screen
  reader kept hearing the old row as current.

#### cargo-teksilo

- **`symbol` dropped the enum variant after each plain `//` comment** inside
  an enum: the comment and the variant were read as one unnamed variant.
  `Key` lost `A`, `F1` and `CapsLock` this way, and `AutomationOp`,
  `CodeCommand` and `EditCommandKind` lost variants too. A comment after the
  last variant showed as an unnamed variant (`AnimatedQuadKind`).
- **`status` reported an older release's Claude skill as missing** once
  every one of its files differed from this release's, which is the usual
  case two releases on. It now lists the copy as differing and prints the
  `agent install claude --force` line, at project and at user scope.

- **`symbol Widget` described the code editor's `widget.rs`**, and `symbol
  Paint` the rich text editor's `paint.rs`: a module of the same name in the
  searched crate hid the type the umbrella re-exports. Both, and `Path`,
  `Rect`, `Theme` and `Color` under `--crate`, now resolve to that type.
- **`symbol` and the catalog pages left out the methods a type defines in
  other files.** `WidgetTree` showed 134 of its 322: none of the test API
  (`click`, `tap_with`, `touch_down`, `advance_time`, `tab_stops_within`)
  or of `dispatch_pointer`. `TreeView` showed 1 of 37, `SceneView` 2 of 93
  and `OverlayManager` 48 of 49. A type now lists every inherent method its
  crate writes for it.

#### Documentation

- **The icons guide said no image texture is ever freed**, and advised
  `ImageWidget::new(&icon)` for runtime images such as album covers. Since
  0.16.0 an `ImageWidget::from_raw` texture goes with the first frame that
  does not draw the widget. The guide now separates the shared textures a
  window keeps (`res!()`, `ImageWidget::new`, `IconWidget::from_raster`)
  from the ones that follow what is on screen, and recommends `from_raw`
  for images that come and go.
- The documented change order of `ListModel::reconcile_by_key` is what it
  emits: the removals, then one pass in target order in which moves, updates
  and inserts interleave, each index valid after the previous change.
- About thirty doc comments that an old edit had duplicated, or spliced into
  the neighbouring item (`RadioButton::on_change`, `MenuItem::for_shortcut`,
  `TreeView::scroll_bar_style` and others), document their own item again.
- The `Below`, `Above` and `BelowPreferred` placements say that they widen
  an overlay to at least its anchor's width, and the overlay guide shows how
  to open a popover on a right click.
- `Shrinkable`, `LayoutResponse::shrink` and the layout guide say that a
  child at its floor hands the rest of its share on, so a much larger weight
  shrinks one child fully before another starts.
- The scroll-to methods of the data views' builders say that they act at
  call time against the last layout; `ListView::scroll_to_index` claimed a
  call before the first layout was applied later.
- The testing notes say how to read what a screen reader is told
  (`announcements_since` after one `sync_accessibility`), how to deliver
  `subscribe_event` callbacks in a headless tree (a poster that records,
  replayed through `dispatch_subscription_event`), and that a press and a
  release sent through `dispatch_pointer` form a tap, as `click` and
  `tap_with` do in one call.
- `WidgetTree`'s documentation sets apart its simulated input (taps, keys,
  touch, pen, gestures and the simulated clock, for headless tests and the
  automation bridge) and its test inspection methods from the rest, under a
  heading each on docs.rs.
- `sync_accessibility` says that it returns the whole tree on every call,
  that adapters receive `deliver_accessibility`'s update, and that
  `at_version` tells a test that something changed.

## [0.16.0] - 2026-10-09

### Added

#### Tokens

- `ColorTokens::disabled_content_opacity`, the opacity at which full-colour
  content shows in a disabled subtree: the one that turns the theme's
  primary text into its disabled text over `surface_content`, in linear
  light, clamped to 0.25..=0.75 (0.38 for Material 3, 0.581 for IntUI
  light, 0.25 for IntUI dark).

#### Canvas

- `teksilo_canvas::wake`, for code that changes what a window shows from
  another thread. `RedrawWaker` wakes one window. `WakeKind` says whether only
  what the window draws changed (`Draw`, which a window nobody can see may skip
  until it is shown) or state its layout reads changed (`Layout`, which always
  reaches it). `CountingWaker` counts the wakes it receives and lets a test
  wait for one.
- `teksilo_canvas::image_geometry`, where a picture lands in its box and
  which source pixel a point shows. `ImageGeometry` places a source raster in
  a widget's box through an `ImageFit` and an `Alignment`, turned by an
  `ImageOrientation`; it snaps the picture's edges to the device-pixel grid,
  also under an ancestor's scale (`snaps_under` says whether a transform
  allows it), and maps widget-local points to source
  pixels and source pixels back to widget rects. `oriented_crop` gives the
  visible part of a picture and the texture coordinates of its corners, from
  the same tables the mapping uses. `PixelRect` is a rectangle of source
  pixels. `ImageFit` moved here from teksilo-widgets, which re-exports it,
  and gained `ImageFit::fitted_rect`.
- `ImageOrientation::from_exif`, which names one of the eight EXIF values or
  returns `None`, and `ImageOrientation::displayed_size`.
- `teksilo_canvas::live_image`, for a picture another thread rewrites many
  times a second: a VM screen, a video frame, a camera preview. A
  `LiveImageSource` holds the latest frame and any number of windows show it;
  a producer writes it from any thread through a `LiveImageWriter`, in
  transactions (`lock`, then `write_rect`, `copy_within`, `fill_rect`,
  `rows_mut`, `pixels_mut` with `mark_dirty`, `resize`, and `commit`) or with
  the one-shot `write_frame`, `swap_frame` (which installs the producer's own
  buffer without a copy and hands the previous one back), `write_rect`,
  `resize` and `clear`. One commit is one generation; a transaction dropped
  without `commit()` publishes nothing. Changes coalesce: each window is
  woken once until it has read them, and uploads the union of what changed
  since its last upload. `writer_exclusive` starts a new writer session and
  revokes the old one's writers, for a stream that restarts; the source is
  `Disconnected`, `Waiting` or `Live` (`LiveImageStatus`) and frees its
  pixels when a session's last writer drops. `LivePixelFormat` takes RGBA,
  BGRA and the alpha-less RGBX and BGRX, so no producer converts pixels.
  `generation`, `displayed_generation` and `is_displayed` let a producer
  throttle, and `LiveImageSourceStats` counts commits, wakes and writers.
  `ScalingFilter` names how a live picture is sampled when drawn at another
  size. A transaction (`LiveImageWriteGuard`) holds the source's lock: it is
  `!Send`, and the workspace's `clippy.toml` shows how to make clippy refuse
  one held across an `.await`.
- `LiveImageDiffWriter`, for a producer that hands over whole frames whether
  or not anything moved: a VM's framebuffer copied at each vsync, a remote
  desktop. `write_frame` compares the frame with the last one it wrote and
  commits only the rows that changed, each cut to the span that changed; an
  identical frame commits nothing, takes no lock and wakes no window, so a
  still picture fed at 60 Hz costs the window nothing. It keeps a copy of
  the last frame (one frame of memory) and writes the next frame whole when
  something else changed the source meanwhile.
- `resample::downsample_half_opaque`, `downsample_half` for pixels whose
  fourth byte is not alpha, and `resample::downsample_half_texel`, one
  texel of either, for rebuilding part of a halved image.
- `Canvas::draw_live_image`, which draws a live picture: `LiveImageDraw`
  says where (the whole picture and the part that shows, cropped by texture
  coordinates), how it is sampled and turned, whether it is paused, and
  whether the renderer may snap a one-to-one picture to the pixel grid; the
  frame carries a `LiveImageQuad` in `RenderFrame::live_images`, with a
  `DrawCommand::LiveImage`, and no pixels. `LiveTextureStats` reports what a
  renderer holds and uploads for live pictures, and
  `live_image::testing::LiveImageMirror` runs the renderer's live pass with
  textures in memory, for headless tests (`MirrorReport` says what one frame
  did, `LiveImageMirror::mip_level` reads a level of a texture's mip
  chain).
- `ImagePixels`, `Canvas::ensure_shared_image_registered(name, width, height,
  Arc<[u8]>)` and `RasterIcon::shared_pixels()`: queue an image for upload
  without copying its pixels.

#### Widgets

- `LiveImage`, which shows a `LiveImageSource`: a picture another thread
  rewrites many times a second. A commit that changes only pixels repaints
  nothing and lays nothing out: the window uploads what changed and draws it
  where the widget last painted. `LiveImageSizing` sizes the box: `Aspect`,
  the largest box of the picture's aspect ratio, rounded to whole device
  pixels; `Fill`; or `Natural`, with `device_pixels` for one source pixel per
  device pixel. `width`, `height` and `size` pin it. Inside the box the
  picture is placed by `fit` and `alignment`, turned by `orientation` and
  sampled by `scaling`, and its edges snap to the device-pixel grid
  (`pixel_snap`), through any scale an ancestor applies. `background` fills
  the letterbox, and the whole box, with the `placeholder` text centred on
  it, while the source is not live. It is one `Role::Image` node named by
  `alt` (or hidden with `a11y_hidden`), whose description is the placeholder
  while that shows; a commit never changes it.
- `LiveImage::pause_when_inactive`, which stops a picture uploading while
  its window is inactive: it keeps the last frame it uploaded, a commit no
  longer wakes the window, and the window shows the latest commit, in one
  upload, once it is active again. Screenshots still show the latest
  commit, and a `Signal<bool>` turns the pause on and off.
- `LiveImage::dim_when_disabled`, which dims a live picture in a disabled
  subtree by the theme's disabled-content opacity, over the widget's
  background. By default a picture keeps its full strength there.
- `LiveImageHandle`, from `LiveImage::handle`, or made first with
  `LiveImageHandle::new` and given with `LiveImage::with_handle`, the form a
  `teksu!` tree can use. It holds the source's size and status as `Signal`s,
  kept across a switch of source, the placement of the last layout, and the
  mapping between widget-local points and source pixels (`map_to_source`,
  `map_to_source_clamped`, `map_to_source_f32`, `map_from_source`), from the
  placement paint drew.
- teksilo-widgets re-exports the live-image types a `LiveImage` takes and
  returns, and `teksilo::prelude` brings a producer's: `LiveImageSource`,
  `LiveImageWriter`, `LiveImageDiffWriter`, `LivePixelFormat` and
  `PixelRect`.
- `CommandPalette` and `ShortcutSettings` show and match a shortcut's
  category by its label (`PaletteCommand::category_text`), so a French reader
  sees and types "Fichier", not the key. The header of the group holding
  uncategorized shortcuts, "General", is now translated in every catalogue
  (`shortcut-settings-uncategorized`) instead of being English everywhere.
- `GridView::from_source_keyed(source, keyed, delegate)`: a selection held by
  item key, kept on the same tiles when the grid is sorted or filtered, or a
  lazy source loads another window. Clicks, Ctrl/⌘- and Shift-clicks, the
  keyboard and the rubber band all select keys.
- `GridView::detail_row(|tile| …)`, `.expanded_index(signal)` and
  `.detail_row_height(|i| …)`: a full-width detail band that opens under the
  activated tile's row and pushes the following rows down, staying under its
  tile when the column count changes. Enter or Space closes it, ↓ enters it
  and ↑ returns to the tile; the tile reports its expanded state to assistive
  technology and the band is a named group read after its row.
- `ListView::sections(provider)`, `.section_header_delegate(..)`,
  `.section_header_height(h)` and `.pinned_section_headers(true)`: group a list
  under full-width header rows, with the same `SectionProvider` /
  `grouping_sections` as `GridView`, and optionally keep the current group's
  header pinned at the top. Headers scroll with the list in every row-height
  mode, the keyboard steps over them, a control in a header is reached with
  Tab, and every index the view takes or reports is still an item index.
- `SectionProvider`: the section trait of `GridView` and `ListView` under a
  name that is not the grid's. `GridSectionProvider` names the same trait.
- `TreeTableView::full_width_row(|item| …)` and
  `.full_width_row_delegate(|item, cx| …)`: draw chosen rows, such as group
  rows, as one cell across every column. They still select, expand, drag and
  answer type-ahead, and are one cell to the keyboard and to assistive
  technology.
- `TreeTableView::pinned_ancestors(depth)`: keep the ancestor rows of the first
  visible row pinned under the header, pushed up as the next group arrives. A
  click on one returns to its row.
- `TableView` and `TreeTableView` `bind_sort`, `bind_column_widths`,
  `bind_column_order` and `bind_filters`: use signals the application owns for
  the sort, column widths, column order and filters, shared between views
  without mirroring and never overwritten when a view is built.
- `TableHeader` over `ColumnSpec`s: the table column header (resize, sort,
  reorder, pinning, filter popover, column-header accessibility) as a widget of
  its own, for rows an application lays out itself. `resolved_widths_signal()`
  gives the width each column was laid out at. `TableView` and `TreeTableView`
  are built on it.
- `Slider::value_tooltip(|v| …)`: a value readout by the thumb, shown at once
  while the slider is hovered, dragged or focused from the keyboard, following
  the value and the thumb. It takes no input, and its text is also the slider's
  accessible value.
- `Slider::default_value(v)`: a double-click, or a "Reset to default"
  accessibility action, resets the value to `v` and reports it through
  `on_change`.

#### App

- `HeadlessApp::render_for_capture`, which renders a headless app for an
  offscreen capture with the glyph atlas its text needs uploaded into the
  renderer first.
- **The live pass's timings in an application, release builds included.**
  With the `live-image-timings` feature (on `teksilo`, or `teksilo-app`) and
  `TEKSILO_IDLE_TRACE=1`, each trace line is followed by a
  `teksilo_idle_trace_live` line per window drawing a live picture: its
  textures and their bytes, the uploads, copies of another window's texture
  and contended frames since the previous line, and the percentiles of its
  live pass, lock holds and commit-to-upload delays.
  `PlatformWindow::live_texture_timings` reads them with teksilo-platform's
  feature of the same name.

#### Platform

- `PlatformWindow::redraw_waker`, a waker any thread can call to have the
  window run a frame. While the window is hidden (`set_hidden`), a wake that
  only changes what it draws is dropped and one redraw is requested when it is
  shown again; `is_hidden` and `live_wake_stats` (with `LiveWakeStats`) report
  it. `disconnect_redraw_waker` turns every such waker into a no-op, and
  dropping the window does the same, as does teksilo-app for every window
  when its event loop ends. On macOS a wake made off the main thread never
  waits for it: it posts to the event loop through the route
  `set_off_main_wake_route` installs, or without one hands the redraw to the
  main queue.
- `PlatformWindow::live_texture_stats`, what the window's renderer holds and
  uploads for live pictures, and `PlatformWindow::track_display_refresh`,
  which reads the refresh rate of the display the window is on: a presented
  frame waits about one refresh of it for a producer holding a live
  picture's lock. Windows read it when created, and teksilo-app again when
  one moves or changes scale.

#### Terminal

- `TerminalEngine::synchronized_update_deadline` and
  `TerminalEngine::end_synchronized_update`, defaulted, for an engine that
  holds output back during a synchronized update: the view ends one the
  child never ends at its deadline.
- `MemoryOutput`, the child output of a `MemoryEngine`.
  `MemoryEngineFactory::output()` returns the one the next spawned engine
  reads; a test writes to it from any thread, or closes it to end the child.

#### Core

- `RepaintTrigger`, for a widget whose content changes on another thread: it
  marks the widgets it is attached to and wakes only their windows.
  `request_repaint` repaints them, `request_relayout` lays them and their
  ancestors out again, and `request_pull` runs the pull hook a widget set
  with `BuildContext::on_trigger_pull`, which takes the content in whether
  or not the widget is shown and returns a `PullOutcome`: a widget nobody
  sees takes its content in without its window drawing a frame. Requests
  coalesce to one wake per window until the widget has taken them, and
  survive its rebuilds; a widget that is clipped out or dormant costs one
  wake until it is painted again. Attach it in `build()` with
  `BuildContext::attach_repaint_trigger`.
  `RepaintTriggerStats` counts requests, wakes and what consumed them, and
  `WidgetTree::repaint_trigger_count` counts the widgets with one attached.
- `BuildContext::attach_live_image`, which attaches a `LiveImageSource` to
  the widget being built, in its window. The source's size and status reach
  layout through `LiveImageSignals`, which the widget binds; its pixels reach
  the renderer without passing through the widget, which draws the
  attachment's consumer with `Canvas::draw_live_image`. A commit that changes
  only pixels marks no widget: the window replays its cached frame and the
  renderer uploads what changed. A size or status change relayouts the
  widget, also while it is dormant, and draws a frame only if it was shown.
  `LiveImageAttachment` records the widget's placement for automation, and
  the transform it snapped under: when an ancestor's transform changes that
  snap, the widget is laid out again, which a transform scope alone does
  not do.
  `WidgetTree::live_image_attachment_count`, `live_image_consumer`,
  `live_image_stats`, `live_image_geometry` and `live_image_attachments`
  look attachments up by widget, through a `WidgetBuilder` wrapper too.
- `LiveImageSignals` implements `Default`: no size and `Disconnected`, for
  a widget made before its source is known.
- `WidgetTree::device_scale_signal` and `BuildContext::device_scale_signal`:
  the window's device scale as a `Signal`, for widgets whose layout depends on
  it. Bound at `Relayout`, it relayouts that widget when the window moves to a
  display with another scale.
- `WidgetTree::set_redraw_waker`, the waker content updated off the UI thread
  uses to wake the tree's window. teksilo-app installs each window's before its
  root widget is built.
- `WidgetTree::is_behind_modal`, whether an in-tree modal is up and a widget
  is behind it, public so code outside the tree can apply the rule the
  pointer, the Tab cycle and assistive technology already follow.
- `ShortcutBuilder::category_label` and `Shortcut::category_text`: a
  localized display text for a shortcut's category, beside the `category` key
  that keeps ordering and grouping stable across languages.
- `WidgetTree::type_text_with_ops`: `type_text` over the caller's window
  operations, the one door the automation bridge and `WidgetTree::type_text`
  both type through.
- `WidgetTree::window_to_local` and `WidgetTree::local_to_window`: the point a
  widget's handlers receive for a window point, the conversion the dispatcher
  applies, and its inverse, which aims input at a point inside a widget under a
  `Scale`, a `Rotate` or a `SceneView`. `EventContext::to_local` is the same
  conversion inside a handler, for the positions it is handed in window space:
  `Scroll` and `PointerCancel`'s `window_position`, `coalesced()` samples.
- `EventContext::track_overlay_placement_by_content(content_id, f)`: an
  overlay re-placed from its anchor's current bounds on every layout pass while
  it is up, so it follows the anchor through scrolling, resizing and reflow.
- `OverlayRequest::new(content_id, anchor, placement, dismiss)` and the
  builders `.layer(..)`, `.parent_overlay(..)`, `.on_dismiss(..)`,
  `.with_fade(..)` and `.inert()`. An inert overlay takes no input: pointer
  input reaches what is under it, Escape closes it without being consumed, and
  it never moves focus or closes when focus leaves its anchor.

#### Automation

- `inject_key` takes `text`, what the press types, and `phase` (`press`,
  `down` or `up`), so a key can be held across calls. It also names `Insert`,
  `F13` to `F24` and the context-menu key (`insert` / `Ins`, `f13`..`f24`,
  `contextmenu` / `Menu`), which it refused before.
- `inject_pointer`, `long_press` and each `inject_touch_sequence` step take
  `node`, which makes `x` and `y` local to that node: the position its own
  handlers receive, exact under any transform above it.
- `scroll` takes `at`, the node-local point the wheel turns at, and `lines`,
  which scrolls by lines as a wheel notch does (`ScrollSource::Wheel`) rather
  than by pixels.
- `live_image_stats {node}`, a live picture's counters: its source's
  (generation, displayed generation, commits, wakes, writers, attachments),
  its attachment's in the window (window generation, frames drawn, captures,
  uploads, deferred and paused frames, paints), and the window's: what its
  renderer holds and uploads for live pictures, and its wakes. The headless
  server has no textures to report before its first screenshot, and no
  wakes.
- `live_image_map {node}`, where a live picture lies in the window (all of
  it, the part that shows, its size as stored and as displayed, its
  orientation, the scale) and, on request, where a source pixel's centre
  and a source rect are shown (`source`, `source_rect`) and which source
  pixel a window point shows (`window`; `null` on the letterbox). It answers
  `NO_GEOMETRY` before the picture's first layout and while its source has
  no size.
- `inject_pointer`, `long_press` and each `inject_touch_sequence` step take
  `source`, a pixel of the live picture `node` names, in place of `x` and
  `y`: the press lands at the centre of where that pixel is drawn, under any
  fit, orientation and transform. A pixel outside the source is refused, and
  so is one the press would not reach: cropped out of view by the fit, past
  an ancestor's box or clip, or under another widget.
- A screenshot's metadata lists the live pictures the image shows in
  `live_images`: each one's node, the generation the image holds, whether it
  drew an older picture (`deferred`) and its rect in the image's pixels.
- The headless server's demo has a live picture: 96 × 64 pixels that each
  encode their position and generation, whose description is the last event
  it received, with a button that commits one frame and one that starts a
  60 Hz producer.
- `teksilo_probe.live_image` in the probe harness: `click_source`,
  `point_of`, `rect_of`, `source_of`, `capture`, and `crop_visible`, which
  cuts a saved screenshot to a live picture by its metadata, with a PNG
  reader and writer that need only the standard library. `tools.py` wraps
  the two new tools.
- `example_live_image.py` among the probe harness's worked examples, run in
  CI against `live-image-demo`: frames flowing between two screenshots, no
  repaint while they do, a press landing on its source pixel at the four
  corners and the centre in both orientations, two fingers and their
  cancels, keys reaching the picture and Ctrl+Tab leaving it, a rotation
  reshaping the box, whole frames through a `LiveImageDiffWriter` committing
  only what moved and nothing at all once the guest holds still, and a
  window silent while its producer is paused.

#### Render

- `test_support::create_offscreen_renderer`, the name shipped code now uses
  for the offscreen renderer (`create_test_renderer` remains as an alias),
  and `test_support::require_test_renderer` for GPU tests: with
  `TEKSILO_TEST_REQUIRE_ADAPTER` set to `any` or `lavapipe` it fails the
  test, naming the adapter found, instead of letting it return early on a
  host without the adapter. `test_support::adapter_required` tells a test
  that goes through the panic-free entry whether that variable is set, and
  `test_support::is_lavapipe` identifies Mesa's lavapipe.
- `Renderer` draws the live pictures a frame carries. A window holds one
  texture per live source it shows and uploads only what changed since its
  last frame; while a producer holds a source's lock, it keeps showing the
  previous frame rather than wait. A picture larger than one frame's upload
  budget fills over several frames while the previous one still shows, so
  no torn frame is ever drawn. A texture is dropped at the first frame
  without its picture (a small one, a few MiB at most, is kept for a while
  in case it comes back), and one the device cannot hold shows the widget's
  background instead. Windows on one device upload each commit once: a
  window whose texture lacks a commit another window already holds copies
  that window's texture on the GPU, without taking the source's lock
  (`LiveTextureStats::sibling_copies`). An upload is copied into staging the
  renderer keeps mapped and reuses from frame to frame, not into a buffer
  allocated for it. `Renderer::live_texture_stats` reports what a renderer
  holds and uploads.
- `Renderer::render_capture`, `render` for a screenshot: each live picture
  shows its latest commit, even while a producer holds its lock or the
  picture is paused, and the render counts as a capture, not as a frame a
  producer's picture was displayed in.
- `DeviceHealth`, the lost-device latch of one GPU device, and
  `Renderer::with_device_health`, which builds a renderer on a device whose
  latch is already installed. Once the device is lost, live pictures stop
  counting frames, so a producer sees its stream stall.
- `poll_gpu_reclaim`, which frees the textures renderers dropped without
  waiting for another frame, for an event loop to call before it sleeps.
- A live picture drawn with `ScalingFilter::Trilinear` samples a mip chain
  the window builds on the GPU, with the 2×2 box static images get on the
  CPU, in linear light, premultiplied, and opaque for RGBX and BGRX. A
  frame that draws the source so rebuilds only what its uploads changed,
  and one texture serves a `Trilinear` thumbnail and a full-size `Linear`
  view of the same source. `LiveTextureStats::mip_updates` counts the
  chains rebuilt.
- `Renderer::live_texture_timings`, how long live pictures take: one
  render's live pass for a frame that draws one, each hold of a source's
  lock (how long a producer can be kept waiting), and each upload's delay
  from its commit, as the 50th, 90th and 99th percentiles and the largest of
  the latest 1,024 samples (`LiveImageTimings`, `Percentiles`). Debug builds
  always keep them; a release build does with teksilo-render's
  `live-image-timings` feature.

#### WebView

- `MemoryWebViewRecords::scale_log`: the scale factor each `set_bounds` of a
  web view was given, for a test of what an engine that positions in device
  pixels receives.

#### Demos

- **`cargo run -p live-image-demo`** — a phone-shaped guest screen that a
  60 Hz producer thread redraws by dirty rects: rotate it, pause the producer
  and watch the window go idle, hand over whole frames through a
  `LiveImageDiffWriter` and hold the guest still to watch it go idle again
  while frames keep coming, switch to `Nearest`, open a second window on the
  same source, and press, drag, touch or type into it, mapped to the guest's
  pixels.
- **`cargo run -p live-image-bench`** — one live picture and a producer
  whose workload the command line chooses (rects, whole frames or copies
  only, any size, rotations, a second window opened and closed on a
  schedule, the picture mounted and unmounted), for measuring what a live
  picture costs in a real window. `tools/live_image_measure.py` runs the
  acceptance scenarios with it on Linux and reports the UI thread's CPU,
  the live pass's timings and the process's GPU memory.

#### cargo-teksilo

- `cargo teksilo status` reports the agent instructions installed under the
  home directory (a `User` line, `user_agents` in `--json`), and names the
  command that refreshes a copy that differs from the installed tool's.
- `cargo teksilo symbol` ends with a "See also" section naming the lookups its
  listing leaves out: `WidgetBuilder` for a widget, and the style protocol a
  `.style(…)` builder takes.
- `cargo teksilo search` and `show` say when the teksilo checkout an
  application builds against has a different copy of a document they print.

#### Documentation

- The application guide has a "Timers and periodic work" section and a
  "Fonts" section on registering font files.

### Changed

#### Widgets

- `ImageWidget::from_raw`, a masked image and `Avatar`'s picture show their
  pixels through a live source written once. Their texture goes with the
  first frame that does not draw them and comes back when one does, so GPU
  memory follows what is on screen; each image keeps one copy of its
  pixels instead of three; a thumbnail drawn small samples a mip chain
  built on the GPU. They appear in `RenderFrame::live_images` rather than
  `images`. Pixels the source refuses (a zero side, a short buffer, a side
  over 16384) draw nothing, where a short buffer used to panic. An unmasked
  `ImageWidget::new(&icon)` keeps the one texture every widget showing the
  icon shares.
- An `Avatar` whose image is refused shows its initials, and is announced
  as them.
- `ImageWidget`, raster and animated `IconWidget`s and rich-text inline images
  no longer copy their pixels on every repaint or frame assembly, and a
  `RasterIcon` clone shares its pixels.

#### Terminal

- Output from the child repaints only the terminal and redraws only its own
  window. Before, each burst repainted every widget of the window and redrew
  every window of the app.
- A terminal that is not shown (in a background tab, a hidden window, or
  scrolled out of view) keeps taking its child's output in: its screen,
  title, working directory, exit status and what a screen reader reads stay
  current, and its window draws no frame for it. Before, its output waited,
  without limit, for the next time it was painted.
- Output not yet taken in is bounded at 4 MiB: past it the child waits on its
  write until the terminal catches up. A frame spends at most 8 ms parsing
  it, and the rest follows in the next frames, so a flood of output never
  holds up the application's other windows and widgets.
- A focused terminal no longer draws 60 frames a second to blink its cursor:
  it wakes twice a second, not at all while no cursor is in view (hidden by
  the child, or scrolled out), and draws continuously only while the visual
  bell fades.
- A terminal in a headless tree that runs mount actions reads its child's
  output and shows it at the next render.
- `MemoryEngine`'s child runs until `MemoryOutput::close`, `kill` or the
  engine's drop, where it used to end at once in a windowed tree; every
  mounted terminal now runs a reader thread for it, headless included, which
  a test that leaks its tree leaks too.
- A `TerminalEngineFactory`'s reader is now read on a thread in every tree,
  headless included, to the end of its output: once the terminal is gone the
  thread reads on and discards what it reads, so a reader should return the
  end once its engine is killed or dropped.

#### Core

- **Breaking.** `AppEvent` is `#[non_exhaustive]`: a `match` on it outside
  teksilo-core needs a wildcard arm.
- **Breaking.** `OverlayRequest` is `#[non_exhaustive]`. Build it with
  `OverlayRequest::new(..)` and its builders; a struct literal no longer
  compiles outside `teksilo-core`. Its fields stay public.

#### Canvas

- **Breaking.** `RenderFrame` is `#[non_exhaustive]`: build one with
  `RenderFrame::new()` or `Default`, then set its fields. `DrawCommand` gains
  `LiveImage`, which an exhaustive `match` on it must handle.
- `teksilo-canvas` depends on `parking_lot` 0.12, which wgpu and winit
  already bring into every windowed application; it is new to the
  dependency graph of an app that uses only teksilo-core, teksilo-data or
  teksilo-automation.
- `teksilo-canvas` lists `loom` as a dependency for the `teksilo_loom` cfg,
  which only its concurrency models set. It adds eight packages to an
  application's `Cargo.lock` (`loom`, `generator`, `tracing-subscriber`,
  `tracing-log`, `matchers`, `nu-ansi-term`, `sharded-slab`, `valuable`),
  which an audit of the lockfile sees; no ordinary build fetches or
  compiles them.
- **Breaking.** `PendingImage::pixels` is an `ImagePixels`
  (`Static(&'static [u8])` or `Shared(Arc<[u8]>)`), which dereferences to the
  bytes, instead of a `Cow<'static, [u8]>`.

#### App

- **A window nobody can see stops drawing.** A minimised window, or one
  fully covered (reported on macOS and X11), renders one last frame and then
  nothing until it is shown again, instead of rendering on every redraw. On
  macOS so does every window while the displays sleep, the screen is locked
  or another user's session has the console. On Wayland, frames are paced by
  the compositor's frame callbacks, which it stops sending to a window it
  does not show: minimised, covered or on another workspace. Such a window
  still runs its idle callbacks, lays out and keeps its accessibility tree
  delivered, at most ten times a second, and still answers a screen reader's
  actions, so app state, animations that must finish and what a screen
  reader hears stay current.
- A window woken to bring its state up to date, rather than its pixels (an
  accessibility client attaching or acting, content a widget takes in from
  another thread), lays out and delivers it without drawing, at most ten
  times a second, and redraws only if something visible changed.
- Debug builds report on standard error a focused window that has waited
  more than a second for a redraw it asked for.
- `TEKSILO_IDLE_TRACE` lines now carry the time since start (`t=`) and
  count redraws answered by a hidden window (`hidden_redraws`), the
  non-visual frames run without drawing (`ticks`), app
  events (`app_events`), wakes windows posted to the event loop
  (`posted_wakes`), and window wakes routed and dropped while a window drew
  nothing (`waker_wakes`, `waker_wakes_dropped`).
- Textures a closed window or a removed live picture held are freed while
  the app is idle: the event loop polls the GPU, waking every 8 ms until it
  has freed them, and draws nothing for it. `TEKSILO_IDLE_TRACE` counts the
  turns that kept such a wake (`control_flow.gpu_reclaim`).
- Automation screenshots, those of the headless automation server and the
  widget previewer's captures render with `Renderer::render_capture`: a live
  picture shows its latest commit, and the capture is not counted as a frame
  its producer's picture was displayed in.

#### Platform

- **Breaking.** `PlatformWindow::capture_offscreen` returns
  `Result<OffscreenCapture, ReadbackError>`: the pixels, their size, and
  where they sit in the window's surface (`region`). A device that cannot
  read the capture back fails it instead of panicking.

#### Render

- `Renderer::new` sets its device's lost-device callback, replacing one the
  caller set. A device shared by several renderers installs one
  `DeviceHealth` and builds each with `Renderer::with_device_health`; the
  windows of a teksilo-app share one this way.
- The offscreen renderer honours wgpu's environment variables, as windows
  already do: `WGPU_BACKEND=vulkan` makes it open a Vulkan adapter or none,
  instead of falling back to another backend, and `WGPU_POWER_PREF` picks
  the GPU on a machine with two.
- Debug builds warn once when a window holds more than 256 image textures. The
  documentation of `ImageWidget`, `RasterIcon` and the renderer states which
  image textures are kept until their window closes.

#### Automation

- **`type_text` types as a keyboard does**, through the automation bridge and
  `WidgetTree::type_text` alike. Each character is a key pressed and released,
  where it used to be a press with no release: an ASCII letter is its named
  key (`Key::A`..`Key::Z`), with Shift for a capital, a space is Space, a line
  break is Enter and a tab is Tab, each press carrying the character as its
  text. A letter shortcut now fires on typed text as it would for a user, and
  a Tab typed into a field that does not take one moves focus; text that must
  arrive without keys goes through `type_ime`.
- `scroll` without `at` turns the wheel at the centre of the node as drawn.
  It took the centre of the node's untransformed box, which under a `Scale`,
  a `Rotate` or inside a `SceneView` is somewhere else.
- **The probe harness's `tools.inject_pointer` and `tools.long_press` take
  `x` and `y` by keyword**, now that `source` can stand in for them: a call
  passing them by position names them. The tools' wire arguments are
  unchanged.

#### Documentation

- **The online catalogs' pages open with a table of contents**, as Qt's
  class reference does: after the page's first paragraph, its public types,
  then each type's functions in one table, constructors first, then builder
  methods, methods, and associated constants and types, each with its return
  type and linking to its entry. The rest of the module documentation follows
  under "Detailed description", its headings nested under it rather than
  shown as top-level titles. In the book, function names are FernTech teal,
  at a shade each theme keeps readable as text; the pages stay plain
  Markdown. It replaces the "Builder methods at a glance" line, which listed
  getters among the builders.

#### Scene

- `SceneCard`'s Edit accessibility action has id 1000 instead of 0.

#### cargo-teksilo

- The skill `cargo teksilo` installs says which release it ships with, and
  tells the agent how to refresh a copy installed for another release.
- **Behaviour change:** `cargo teksilo --quiet` keeps the line that says which
  release answered: the `Teksilo <version> · <mode>` line above search results,
  and the note that the application resolves a different patch release.
- `cargo teksilo status` says why it shows no teksilo version: no `Cargo.lock`
  yet, teksilo not a dependency, or a pointer to `--verbose`.

### Deprecated

#### Canvas

- `teksilo_canvas::Orientation` is renamed `ImageOrientation`, the one
  orientation every image path uses. The old name stays as a deprecated
  alias.

#### Core

- `RepaintWindowRequest`: attach a `RepaintTrigger` instead. It repaints only
  the widgets it is attached to and redraws only their window, where
  `RepaintWindowRequest` repaints every widget of its window and redraws every
  window. It still works as before, and will be removed in the next breaking
  release.

### Removed

**Breaking.**

- **The `text` feature, on `teksilo` and on `teksilo-app`.** The text stack
  (shaping, the glyph atlas, rich text) was already built into every app:
  the widgets need it. On `teksilo`, turning the feature off only dropped
  the `teksilo::text` and `teksilo::text_document` re-exports; on
  `teksilo-app`, it gave the windows no text backend, so every label was
  blank. A dependency that names `features = ["text"]` must drop it.

### Fixed

#### Terminal

- **The cursor blinked, and the visual bell faded, only when something else
  repainted the terminal.** Both now repaint it.
- **A child that stopped reading its input could freeze the application.**
  Keys, pastes and the terminal's replies to the child's queries waited on
  the UI thread for the child to take them. They are now written from a
  thread of their own; what a child that never reads would have queued past
  4 MiB is dropped.
- **Output a child printed inside a synchronized update it never ended (it
  crashed or was killed mid-frame) stayed hidden** until more output came.
  It is shown once the update's 150 ms deadline passes.
- **A child left running (`TerminalClosePolicy::LeaveRunning`) was hung up
  only the next time it wrote after its terminal went, and a background
  process the child had started kept the terminal's reader thread alive
  after a kill.** The PTY now closes when the engine goes, whatever still
  holds the child's side of it.

#### WebView

- **A web view on a window moved to a display with another scale kept the old
  scale** until its own bounds changed, which on X11 with WebKitGTK left the
  page offset or mis-sized. It now repositions its native page at the new
  scale.

#### Platform

- **An assistive technology acting on a window as the application exited
  could panic it on X11.** It no longer can.
- **On Wayland, every wake of the event loop cost a second one 4 ms later**,
  under any compositor offering tablet support, tablet attached or not: the
  loop looked again for pen packets, which cannot arrive before a tablet
  tool is announced. It looks again only once one is.

#### Render

- **A clip starting before the window edge reached too far.** A clipping
  widget scrolled partly off the leading or top edge of the window (or of a
  blur's offscreen drawing) clipped its content as far past its trailing
  edge as it reached before the leading one. It now ends where it should.

#### App

- **A window that could not draw asked for frames without pause.** When a
  window's surface refused a frame, the window asked for another at once,
  every time: on macOS, a window AppKit never showed (one opened while the
  display slept or the screen was locked) asked about 120,000 times a
  second, drew nothing and held a core until it was shown, and every new
  window did so briefly while it first appeared. The first refusal is still
  retried at once, later ones after a wait that doubles up to a quarter of a
  second, and on macOS a window AppKit reports not visible is treated as
  hidden until it is shown.
- **With a screen reader on, a window drew each change twice.** A frame
  drawn within a tenth of a second of the last accessibility update asked
  for another frame at the end of that tenth, even when nothing the reader
  could hear had changed, and that frame handed the screen reader a copy of
  the tree it already held. A frame now sends the tree, or holds it back for
  later, only when something in it changed.
- **`default-features = false` on `teksilo` still bundled the Arabic and
  Hebrew fallback fonts.** teksilo-app turned them on through its own
  dependency on the text backend, as did `teksilo-theme-material3`'s
  `bundled-fonts` and `teksilo-preview-ui`. Those builds now bundle neither;
  the `fonts-*` features add them back. An app that depends on `teksilo-app`
  or `teksilo-preview-ui` directly, without the umbrella, no longer gets
  them either: it enables `fonts-arabic` / `fonts-hebrew` on its own
  `teksilo-text` dependency.
- **Automation screenshots could show text as blank.** A screenshot renders
  the window again through its own renderer, but skipped the glyph-atlas
  upload a real frame does, so any text first drawn by that render came out
  blank. The headless automation server never uploaded the atlas at all, so
  its screenshots had no text. Both now upload it.

#### Automation

- **An injected mouse held no button.** A handler reading
  `ctx.pointer().buttons` during an `inject_pointer` drag saw none, and
  `query_pointers` showed the dragging mouse as up. The mouse now holds what
  the previous ops pressed, as a real one reports it.
- **An injected finger or stylus was never the primary pointer**, so a probe's
  finger could not drag a splitter or a dock resize handle, which serve only
  the primary contact. A finger is now primary when no other
  finger is down and a stylus when no finger is, as the platform reports them,
  and the second finger of a gesture stays secondary after the first lifts.

#### Widgets

- **An `Avatar` whose image changed leaked a texture at every change**, as
  did every avatar row a list re-created, and every `ImageWidget::from_raw`
  ever shown: nothing freed them. A rebuild that keeps an avatar's image (a
  new name, presence or locale) now keeps its texture too.
- **Behaviour change:** `MinSize` forwards an unbounded axis unbounded and
  applies its minimum to the child's answer. A `Checkbox` or `RadioButton` in
  an `HStack` showed its label as "…".
- A slider whose drag was cancelled no longer stays in its dragged state, and
  a vertical slider reports its knob's target region where the knob is painted.
- Dragging a `TableView` or `TreeTableView` column declared `.pinned(..)` into
  the scrolling area unpins it.
- `TreeTableView` rebuilds its header when its filters change, so the filter
  glyph and the popover's text show a filter written from outside.
- A `ListView`'s drop insertion line and its focus ring are drawn over the
  rows, and the line is kept whole at the top and bottom of the viewport.

#### Core

- **A widget destroyed at run time stayed on screen** until something else
  repainted its parent. `EventContext::destroy` took it out of the tree but
  not out of the frame the window replayed, and its parent did not lay out
  again without it. Both happen now.
- **A child a culling container parked could stay on screen**, and a live
  picture's texture with it, when nothing else in the pass needed a repaint:
  a scroll the child handled itself, for one. The window replayed the frame
  it had, parked child included, until something else repainted.

#### Menus

- **Alt+letter on a menu bar collapsed to its hamburger opened no menu.** The
  bar unrolled a few pixels, rolled back, and the menu stayed shut. The menu
  was opened by a press at its trigger's centre, but the floating bar unrolls
  from no width, so the press landed outside the bar and closed it as an
  outside click. Alt+letter now asks the trigger to open its menu, which
  needs no position (reader finding chrome-16).
- **Alt+letter could close a menu instead of opening it.** After an item
  chosen in a submenu closed every menu, the bar still counted its menu as
  open, so the next Alt+letter toggled it shut and only a second one opened
  it. Alt+letter now always opens (reader finding chrome-v02).
- **A menu bar could report a menu open when none was, or closed while it
  was open.** The bar's record of its open menu, which a trigger reports as
  expanded and highlights, was cleared only when focus left the menu. Closed
  by choosing an item in a submenu, a menu stayed recorded as open, so the
  next click on its trigger only "closed" it. Reopened while open (ArrowRight
  in a bar with a single menu), it showed while recorded as closed. The
  record now follows the menu itself and is cleared when the menu closes,
  whatever closed it.
- **F10 and Alt+letter acted on a menu bar behind a modal.** They moved focus
  out of the box onto the bar behind it, and a bar collapsed to its hamburger
  floated over the box with focus on it, in front of the modal. Both keys now
  do nothing while an in-tree modal is up.

#### Documentation

- **The online widget, data, settings and scene catalogs lost a line of a
  type's documentation, or showed raw rustdoc brackets,** wherever a wrapped
  doc line began with a link followed by a colon. `LiveImage::with_handle`'s
  page lost half a sentence; seventeen pages showed `[`X`]:` as written. The
  pages are regenerated: four get their line back, seventeen show the name
  as code like every other link.
- **Seventy of the catalog indexes' two hundred entries stopped
  mid-sentence**, where the first sentence of a page's documentation was
  wrapped across lines: the brief read only its first line. It now reads the
  sentence whole.
- The title-bar guide's quick start compiles again (it called a removed
  `VStack::add_child`), and the guides' complete programs are now compiled by
  the test suite.
- The application guide pinned `teksilo = "=0.14.3"` inside the 0.15 crates.
  It names the current release, each release rewrites the pin, and the docs.rs
  copy of the guide matches the skill's again.
- The tooltips guide imported `teksilo_widgets::tooltip`, a path an
  application cannot name; it imports `teksilo::widgets::tooltip`.

#### Accessibility

- `.access_custom_action(..)` adds to a widget's own custom actions instead of
  replacing them, so an application's action no longer hides a widget's own
  (a `SceneCard`'s Edit action).

#### cargo-teksilo

- `cargo teksilo` finds a teksilo kept behind a Cargo feature. Every command
  reported that teksilo was not a dependency of an application that declares
  it optional. `status` names the feature that turns it on (`teksilo_enabled_by`
  in `--json`).

## [0.15.1] - 2026-10-04

### Added

#### Widgets

- Esperanto (`eo`) translations for all 313 framework messages, available
  through `teksilo_widgets::framework_locales()`.
- `NotificationArchiveModel::push_update`, which archives an in-place update
  of a notice still on screen, beside `push`, which archives a notice raised.
  `UPDATE_HISTORY_LIMIT` is how many update records a row keeps.

### Changed

#### Widgets

- `NotificationArchiveModel::push` with the `dedup_id` of an archived row now
  takes the entry as that notice raised again: the row moves to the top,
  takes the entry's time and read state, and records the occurrence even
  when nothing it says has changed. An app that pushed to the archive itself
  to update a notice still on screen calls `push_update` instead, which
  updates the row where it is.

### Fixed

#### Core

- **A drag preview's resources outlived the drag.** When a drag ended, the
  preview widget was removed from the tree without the teardown every other
  removal goes through, so whatever it had registered (animations, animated
  indicators, bindings, subscriptions, shortcuts) stayed registered until
  the window closed. The preview is now torn down like any other widget.
- **A widget changed while out of view could come back showing its old
  content.** A widget marked for repaint while it was clipped out of a
  scroll area or under a fully transparent ancestor lost the mark without
  repainting, and if it came back into view without moving it replayed the
  paint it had before the change. Such a widget now drops its stale paint
  and repaints when it is next visible; a widget that did not change keeps
  its cached paint as before.
- **An accordion opened in a window without focus stayed closed.** The
  animation scheduler paused every animation of a window that was unfocused
  or occluded, one-shot tweens included, so a `Collapse` opened there (by an
  assistive technology, an automation client, or the app itself in a window
  behind another) held its body at no height while its header already said
  it was expanded, in a scrolling dialog as anywhere else. Only looping
  animations are paused now; a tween runs to its end, as it already did for
  a widget off screen. A loop started while its window had no focus also
  starts when the window gets it, rather than later by however long the
  window had been without focus before the loop existed.

#### Render

- **Clipping was misplaced on scaled displays and lost around blurs.** A
  clip inside a translated scope (a panned scene, a moved transform
  wrapper) landed at the wrong place whenever the display scale was not 1,
  because the translation was scaled twice. Content drawn after a blur
  inside a clipped region (a scroll area, for instance) was not clipped at
  all, since the blur restarted drawing without restoring the clip. Both
  now clip where the content is, and a clip opened outside a blur no
  longer reaches the blur's own offscreen drawing.
- **Blur used the wrong kernel width.** Every pass of every blur in a frame
  read the kernel offset written for the frame's last blur pass, because
  the per-pass parameters were rewritten into one buffer that the GPU reads
  only once the whole frame runs. A blur therefore came out softer or
  sharper than its radius asked for, and changed when another blur of a
  different size appeared on screen. Each pass now reads its own
  parameters.

#### Widgets

- **An image or raster icon could show another image's pixels.**
  `ImageWidget::new` and `IconWidget::from_raster` / `from_animated` named
  their texture after the icon's memory address, so an icon created where a
  dropped one had lived reused the old texture. They now name it after the
  icon's identity, which a clone shares. An `IconWidget` shown in both
  `Tintable` and `FullColor` mode also shared one texture between the two
  and drew both from whichever registered first; each mode now has its own.
  As before, these textures last as long as the window: an icon decoded
  afresh for every widget gets a new texture each time.
- **The notification log kept the first notice's actions for a notice
  updated in place.** An archived row merged from a later notice with the
  same id took only its title and body, so a progress notice offering Cancel
  that became a result offering Open now and See report stayed a Cancel row,
  under its first severity, and the log never offered the report. The row
  now takes the latest notice's actions, replay names included, its
  severity, priority and audience; an update offering no actions leaves the
  row with none, as it leaves the live notice. The row keeps its id, its
  place in the log and the time the notice was raised, and its group and
  source unless the update names them. Updating a row nobody had read no
  longer adds to the unread count, which grew by one per update and stayed
  up under a bell scoped to a window or an audience.
- **A notice raised again was filed under the first one.** A toast raised
  with the id of an archived notice that had already left the screen merged
  into that row like an update of a live toast: the row stayed where it
  was, dated when the first notice was raised, below every notice raised
  since. An import run on Friday under the same id as Monday's showed its
  result in the log under Monday. The row now comes back to the top, unread,
  dated when the notice came back, with a record of the occurrence even when
  it says the same as before.
- **A progress notice grew its archive row without bound.** Every in-place
  update appended a record to the row, written to the archive file, so a
  notice reporting each step of a long import gathered thousands, and an id
  reused for every run of an operation gathered them from every run. An
  update that repeats the row exactly now records nothing, and a row keeps
  only its 20 most recent records.

## [0.15.0] - 2026-10-04

### Added

- `ChartSource` and direct `ChartWindow` support in line, bar and pie charts
  and their legends, borrowing visible points and tracking window changes.
- `cargo teksilo search --path PREFIX` to restrict documentation search before
  lexical and semantic results are combined.
- The application guide in the bundled documentation search index.
- A runnable live dashboard example with a worker event source, bounded history
  and tests of visible bindings.

### Changed

- Chart constructors (`LineChart::new`, `BarChart::new`, `PieChart::new` and
  `ChartLegend::new`) now accept `impl Into<ChartSource<T>>` instead of
  `ChartModel<T>`. Explicit `ChartModel` arguments continue to work. Calls that
  rely on the constructor to infer the argument type may need an explicit type:

  ```rust
  // Before
  LineChart::<String>::new(Default::default());
  // After
  LineChart::<String>::new(ChartModel::<String>::default());
  ```

### Fixed

- Stop dispatching the key presses winit makes up for keys held as a window
  gains focus on Windows and X11. Enter that answered a native modal on its
  press reached the parent window a second time once it took focus back, so a
  list behind a confirmation opened the row the cursor had moved to.

- Resolve public unsafe traits by name in `cargo teksilo symbol`, including
  cross-crate lookup when the module name differs from the trait name.

- Limit named-type heading boosts in documentation search so results relevant
  to the full query can outrank basic examples that only name the type.

- Accept the application guide's source path in corpus validation while retaining
  checks for relative paths and existing source files.

- Update the app guide and bundled skill reference for the 0.14 API, including
  AccessKit re-exports and derived sample signals. Document categorical chart
  axes, history retention and scrolling limits. Refresh corpus vectors and
  cover common chart and scrolling queries.

- Include public trait contracts, associated types and constants, and required
  and default methods in `cargo teksilo symbol` output.

- Dispatch intents emitted by app callbacks, including window close guards,
  before returning to the event loop. A vetoed close that requests a confirmation
  dialog no longer waits for another key or pointer event to show that dialog.

- Restored the generated gesture arbitration table and refreshed the search
  corpus after documentation edits changed its no-winner markers.
- Removed an unnecessary borrow flagged by Clippy on Rust 1.99.
- Restored crates.io sources and checksums in the release lockfile so clean
  checkouts can resolve dependencies with `--locked`.

## [0.14.3] - 2026-10-02

### Changed

- Updated the `text-document` dependency to 1.12.5.
- **Breaking: cargo-teksilo CLI.** Removed `setup`, bare `probe`, and `version`.
  Use `init`, `probe install`, and `--version` (tool version) or `status`
  (resolved app version). User installation is now
  `agent install <agents...> --user`, which installs instructions only.
- **Explicit agent selection.** `agent install <agents...>` and repeated
  `init --agent` options create the selected agents' configuration even when
  no detection marker exists. Without explicit targets, `init` uses detection.
  `agent list` reports supported targets and installation state.
- **Explicit model download.** `model fetch` replaces automatic downloads and
  the `--no-model` flag. Initialization never downloads weights; search loads
  complete local model files or falls back to BM25.
- **Concise CLI output.** Short summaries and actionable errors replace lengthy
  explanations. `--verbose` adds diagnostics; `--quiet` suppresses informational
  messages without truncating API or document contents. Search, status, and
  agent listings support `--json`.
- Updated command examples, migration documentation, the repository skill,
  and the embedded skill and agent instructions installed by cargo-teksilo.

- Expanded onboarding and shortened user guides.
- Moved engineering records out of the published docs and search corpus.
- Removed obsolete chapters and corrected documentation claims.
- Added README synchronization and documentation checks.

### Fixed

#### cargo-teksilo

- Resolve the selected app's dependency graph instead of selecting another
  workspace member's Teksilo version. Reject ambiguous framework dependencies.
- Store probe provenance in workspace metadata for virtual workspaces, avoiding
  an invalid, incomplete `[package]` table.
- Preserve conflicting probe files on first installation, even without a
  checksum manifest. Replacing modified generated instructions or harness
  files requires `--force`; shared-file text outside managed regions is retained.
- Allow symbol lookup in applications depending only on non-widget crates,
  including the extractor's cross-crate lookup without `teksilo-widgets`.
- Refresh the bundled documentation corpus and its semantic embeddings.

## [0.14.2] - 2026-09-28

### Changed

- `text-document` 1.12.4.

### Fixed

#### Widgets

- **Dragging a rich text selection that held a table dropped it a character
  early.** A selection from inside a paragraph to the start of the paragraph
  after a table holds the table whole and leaves the two paragraphs apart, so
  its removal takes one position fewer than the selection spans. The editor
  moved the drop point back by the whole span, and the passage landed one
  character before it: inside the word there, or in front of a paragraph's
  full stop, which was left in a paragraph of its own after the table. The
  drop point is now held by a cursor of its own, which the document moves
  across the removal, and the move is one edit, so one undo takes it back
  where it took two.
- **Dragging a selection of table cells moved a copy of the table and left
  the emptied grid behind.** A selection from one cell to another copies as a
  table of those cells, but its removal only empties them. Dropped back into
  the editor it came from, such a drag now does nothing: no caret shows a
  landing place while it is over that editor, and the cells stay selected.
  The editor has no modifier that makes a drag a copy. Dropped into another
  editor, the cells are copied as before.
- **Shift and an arrow over a selection holding a whole table turned it into
  a range of the table's cells.** The text before and after the table left
  the selection at the first press. Shift with an arrow now moves the
  selection's end as text, so the table stays whole or is given back, also
  when the table's last cell is empty.
- **Shift with Up, Page Up or Home could not give back a table the selection
  had taken.** A selection that runs into a table holds it whole, its moving
  end at the table's far edge. A step back into the table with Shift and Up,
  Down, Page Up, Page Down or Home landed on that same edge again, so the
  selection could only grow. The step now gives the table back and takes the
  end to the table's other side, as Shift with Left or Right does since
  text-document 1.12.4.
- **Ctrl+A in a table cell selected the cell, then the table, and showed
  neither.** The second and third presses make cell selections, which the
  editor never handed to the paint, so both looked like the first press, which
  selects the cell's paragraph. Cell selections, from Ctrl+A, from Shift and an
  arrow at a cell's edge, or from a drag from one cell to another, are now
  painted cell by cell, and a selection running across tables paints the cells
  of every one of them whole instead of drawing each row's highlight on over
  the next column. A table inside a quotation is still painted as before: the
  typesetter draws the cells of the main text's tables only.
- **Shift and an arrow over a rectangle of a large table's cells took a
  moment per press.** Each press looked every selected cell up among all of the
  table's cells: once Ctrl+A had selected a whole table, a press took about 80
  milliseconds over a table of a thousand cells and two seconds over one of
  five thousand. The editor now reads the table's size once.
- **Tab, Shift+Tab and Enter did nothing in a table inside a quotation.** The
  editor looked the table up among the main text's own paragraphs and tables,
  where a table in a quotation is not. It now reads into quotations however
  deeply they nest, so Tab and Shift+Tab move between the cells, Tab in the
  last cell adds a row and enters it, and Enter moves down a column or, on the
  last row, to the paragraph that follows the table, in the quotation or
  after it.
- **An input method composing over a selection made from left to right left
  its first candidate in the text.** The caret stood at the selection's end,
  and the composition's range was measured from there although the candidate
  replaced the selection at its start. The next candidate and the commit then
  took away the wrong characters, or none: composing 你 over a selected word
  left `n你` behind. The range is now measured back from where the candidate
  ends.

## [0.14.1] - 2026-09-28

### Changed

- `text-document` 1.12.3.

#### Accessibility

- **AccessKit 0.25.1.** `accesskit` 0.25.1 and `accesskit_consumer` 0.39.1,
  and through `accesskit_winit` 0.34.1 the platform adapters
  `accesskit_windows` 0.35.1, `accesskit_macos` 0.27.1 and, on Linux,
  `accesskit_unix` 0.24.0 with `accesskit_atspi_common` 0.21.0. On Linux a
  disabled control is no longer reported enabled and sensitive, so Orca
  announces it as unavailable rather than as a control that should respond,
  and an image (`Role::Image`, and `Canvas`, `GraphicsSymbol`, `SvgRoot`)
  answers AT-SPI's Image interface. The re-exported `teksilo::accesskit` stays
  on 0.25, so nothing changes for code that uses it.

### Fixed

#### Widgets

- **Holding Tab in a rich text quote or list nested it without end.** Each
  press wrapped the block in one more blockquote, or moved the list item one
  level deeper, for as long as the key repeated: about a hundred presses
  built a quote that a Djot loader bounding its parser's recursion refuses to
  open again. Tab now stops at 64 blockquote levels and 16 list levels and
  then does nothing, rather than typing a tab character over the text. The
  ways back out (Shift+Tab, `outdent`, `decrease_blockquote_depth`, and
  Backspace at the start of a quote or a list item) are not limited by
  depth. A document already deeper than the limits opens and edits as it
  is. The deepest structure the gestures can now build, a level-16 list item
  inside 64 quotes, costs a Djot parser at most 80 levels of recursion.
  `indent`, `increase_blockquote_depth` and `toggle_blockquote` stop at the
  same place, and a toggle or a Tab over a selection is judged by the deepest
  quote the selection holds, since the wrap takes all of it one level down.
  The default context menu greys out its blockquote row where the toggle
  would do nothing.
- **Tab or Shift+Tab on a list item inside a quote took the item out of its
  list.** Moving an item to another level rebuilds its list, and up to
  text-document 1.12.2 `create_list` only reached blocks in the document's
  root frame, so inside a quote or a table cell the item left its list and
  joined none; every later Tab then nested the quote instead. With
  text-document 1.12.3, Tab and Shift+Tab in a quote, and `indent` and
  `outdent` there or in a table cell, move the item one level as they do in
  the main text, stop at the same list ceiling, and undo in one step.
- **Tab at the end of a list's last item typed a tab character.** The editor
  asked whether the caret was in a list by reading the block at its
  character index, which at the end of an item's text is the paragraph after
  it. Tab there typed a tab into the item, or, where a quoted paragraph
  followed a quoted list, nested that paragraph's quote one level deeper for
  every press. The check now reads the caret's own block, as the list
  commands do.
- **`increase_blockquote_depth` quoted a paragraph that was not in a quote.**
  It is documented as the command behind Tab in a quote and as doing nothing
  outside one, and now does nothing outside one.

#### Automation

- **The curated dialogs probe reported a popover's focus as lost.**
  `example_dialogs.py`, which `cargo teksilo probe` writes into a project,
  expected focus back where it was before a popover opened. Since 0.14.0 a
  custom popover trigger can take focus, so a mouse press on it does, and
  closing the popover rightly hands focus back to the trigger. The probe now
  expects the trigger, or, where the press gave the trigger no focus, the
  control that had it before.

#### Workspace

- **`Cargo.lock` recorded text-document and text-typeset with no source or
  checksum.** A developer's local `[patch.crates-io]` overlay strips both,
  and 0.13.1 and 0.14.0 were tagged with such a lockfile: `cargo metadata
  --locked` failed on a fresh clone, and `cargo audit` skipped those eleven
  crates. The lockfile resolves from crates.io again, a new CI job fails one
  that does not, and `tools/relock-crates-io.sh` repairs it. The script keeps
  every crate at the version the lockfile was tested with, and leaves the
  lockfile untouched with an error naming each crate when crates.io cannot
  supply that version, rather than taking the newest release.

## [0.14.0] - 2026-09-26

### Added

#### Accessibility

- **`teksilo_platform::key_report`: each key reported to the AT-SPI registry.**
  `KeyReportGate` reports every key press and release to
  `org.a11y.atspi.DeviceEventController.NotifyListenersSync` while an
  assistive technology is attached, and says which keys the screen reader
  took, so they are not dispatched. `teksilo-app` runs every `KeyboardInput`
  through it; Linux only, it does nothing on Windows and macOS.
- **`tools/reader/`: what a screen reader gets from an example, recorded.**
  `tools/reader/reader.py` runs an example in a private, invisible desktop
  session (its own D-Bus, AT-SPI bus, KWin and runtime directory, no
  `DISPLAY`, no sound) and records the AT-SPI events it emits, the tree a
  reader walks, and what Orca 46.1 says, speaking to nothing. Acts are real
  key presses through the private compositor, AT-SPI actions, or the
  automation bridge. Scenarios state what a reader should get; `tabwalk` and
  `tree` need no scenario. Linux only. See
  `docs/a11y/reader-harness.md`.
- **`Widget::accessibility_proxy`: a composite can publish itself through the
  field that holds focus.** Where a composite keeps its focus, text and value
  on one inner widget, that widget is the node a screen reader lands on and has
  to carry the composite's name, while an application can only reach the
  composite's id. Returning the inner widget from the hook makes the tree apply
  everything attached to the composite (its overrides, a `FormLayout`'s
  `labelled_by`, `access_described_by`, the tooltip it owns) to that widget's
  node, after the widget's own, and point relations naming the composite at
  it. The overrides guide has a section on it.
- **`accessibility::audit::focusable_nodes_hidden`: a control that takes
  focus inside a hidden subtree.** A hidden node hides everything under it
  from every platform adapter, and only the focused node is let back through,
  alone, so a reader lands on the control and finds nothing around it. The
  audit lists every node that offers `Action::Focus` while hidden, itself or
  through an ancestor, and is not disabled. The widget previewer's catalog
  census now runs it over every widget and documentation snippet. Beside it,
  `audit::nodes_in_filtered_tree` lists the nodes `accesskit_consumer`'s
  filter keeps, which are the ones a platform adapter walks and can
  announce.
- **`RichTextEditor`, `CodeEditor`, `PlainTextEditor` and `LogView` take a
  `.label(..)`.** It names the text itself, which is what a screen reader
  lands on and announces ("Notes, entry", "Build output, document"), and stays
  locale-reactive. Before, nothing could name that text: a name given to the
  widget went to its outer node, not to the text a reader reads.

- **`HandlerSet::access_customize`: a widget can finish the accessibility
  of a node it reaches by id.** The twin of
  `WidgetWithHandlers::access_customize`, for the nodes a widget writes to
  through `BuildContext::apply_handlers`, and chained after any customization
  the node already carries.
- **`BuildContext::first_focus_capable_descendant`: the control a wrapper
  stands for, even while it is disabled.** Beside
  `first_focusable_descendant`, which finds only what can take focus now,
  this finds the first widget in a subtree that is declared focusable, so a
  control disabled as it mounts is still recognised as the control.

#### Internationalization

- **A formatted date can name its weekday, or stop at the month.**
  `TeksiloDateTimeFormatter::date_fields(DateFields)` picks which fields the
  date part names: `YearMonthDay`, the default and what every date style
  rendered before; `YearMonthDayWeekday`, CLDR's full date at `DateStyle::Long`
  ("lundi 31 août 2026", "Monday, August 31, 2026"); or `YearMonth`, a month
  with its year ("août 2026"). ICU picks the pattern for the whole combination,
  so the order and the grammar are the locale's: a Russian month is genitive
  after a day and nominative beside its year alone. `format_in_locale(value,
  &lang)` renders one value once, as a plain `String`, in a locale the caller
  names, for a string computed on demand, such as an accessibility name.
  `calendar_system(CalendarSystem::Gregorian)` keeps the date on the Gregorian
  calendar where CLDR gives the locale another one: by default `fa-IR` writes
  24 September 2026 as the 2nd of Mehr 1405, and `th-TH` counts its year 2569.

#### Core

- **`EventContext::context_menu_trigger`: what asked for a context menu.** A
  `context_menu` factory is handed a point whatever opened the menu, and only
  a pointer's is one the user chose. Inside the factory,
  `ctx.context_menu_trigger()` now says `ContextMenuTrigger::Pointer` (a
  secondary click, or a hold), `Keyboard` (the Menu key, Shift+F10, Ctrl+Shift+M
  on macOS) or `Accessibility` (an assistive technology's `ShowContextMenu`),
  so a factory can act on the point, moving a caret to it or picking the item
  under it, only when the user pointed there.

### Changed

#### Data views

- **A single-selection `TreeView` over an index `SelectionModel` keeps the
  selected row selected through a structural change.** An insert, a removal or
  a collapse above it used to leave the selection at its old position, on
  whichever row moved there. The selection now moves with its row, as a keyed
  selection does. Multiple selections are unchanged. **Behaviour change.**

### Fixed

#### Core

- **Tabbing away from a control whose tooltip was showing sent focus back to
  it.** Once focus had brought up a control's rich or composite tooltip, Tab
  moved on to the next control and then, about 120 ms later as the tooltip
  faded out, focus returned to the control just left: a screen reader's
  reading of the next control was cut, the old control was read again, and
  only a second Tab got away. Tabbing out of a tooltip that had turned sticky
  did the same. Focus now stays where Tab put it. A `Snackbar` that times out
  no longer sends focus back to its trigger after the user has moved on
  either.
- **Orca heard no key typed into a Teksilo window in a Wayland session.**
  Orca 46 reads no keyboard there: it learns of a key only when the
  application reports it to the AT-SPI registry, as GTK and Qt do, and Teksilo
  did not. So Orca said nothing when an arrow key moved the caret, echoed no
  typing, and none of its own commands ran (Orca+T, which says the time): the
  keys went to the application instead. On Linux, while an assistive
  technology is attached, each key press and release is now reported to the
  registry before the application sees it, and a key the screen reader takes
  for one of its commands no longer reaches the application, nor does its
  release. A key typed into a secure field (a `PasswordField`) is reported
  without its character: its physical key and modifiers only, which the screen
  reader's own commands need, so a program listening to the registry can still
  tell which keys were pressed there. GTK and Qt report the character too. A
  press waits at most 200 ms for the registry's answer. A registry that stops
  answering costs one such pause, however many keys follow; one that answers
  every key more than 200 ms late costs up to 200 ms on each key typed after
  it has caught up. What a reader hears on an X11 session, where Orca reads
  the keyboard itself, on Windows and on macOS is unchanged.
- **An empty text measured by text-typeset had no text run.**
  `TextRunSource::from_geometry` built no line from the geometry text-typeset
  returns for an empty string, so an empty label or field laid out by it
  offered no Text interface on AT-SPI and none of the text ranges the other
  platforms read. It now emits the one empty run `TextRunSource::flat` always
  did, so the first text such a node gains, and the edit that empties it, are
  reported like any other change.
- **A composite that takes focus itself was announced by its structural
  node.** Where a focusable widget hands its accessibility node to a
  descendant (`Widget::accessibility_proxy`), a screen reader now lands on
  that descendant when the widget takes focus, hears its name and content, and
  is told of the caret and selection moves AT-SPI reports only for the focused
  node. A screen reader's own request to focus that descendant puts the
  keyboard on the composite, where its caret, input method and focus ring
  live, and a context menu the composite owns is offered on it.
- **Focus that a rebuild took away came back in the wrong place.** When a
  widget rebuilt itself and the control that had focus went with it, focus
  went to the first control of the whole rebuilt widget. For a widget that
  keeps its parts across a rebuild (a toast stack, a tab widget, a docking
  layout) that was the first part, whichever one the user was in. Focus now
  comes back in the innermost part that is still there.

- **A screen reader could act on the page behind a modal.** While an in-tree
  modal was up (a `MessageBox`, a `Dialog`, any `Centered` overlay), its scrim
  kept the pointer off the page and Tab stayed inside it, but a screen
  reader's own requests still reached the controls behind it: an AT-SPI click
  behind "Save changes?" opened a second box over it, a click behind "Close
  window?" toggled the document's checkbox so that the next close quit with no
  question, and a focus request put the keyboard on a control the box covers.
  An assistive-technology action aimed behind the modal is now refused and
  reported unhandled, so the reader's click does nothing and focus stays in
  the modal. The modal's own controls, and a menu or drop-down opened over it,
  take every request as before. The page stays in the tree, readable, and is
  as alive to the reader once the modal closes as before it opened. The
  automation bridge answers such a request (`invoke_action`, `focus_node`,
  `set_value`, `expand`, `collapse`) with its unhandled-action error.
- **Every window was an unnamed "frame" to Orca.** The accessibility tree's
  root, which AT-SPI presents as the window, carried no name, so Orca 46.1
  announced each window as it came up with the bare word "frame". The root now
  takes the window's title, and follows it when the title changes. Windows and
  macOS read the title from the native window and are unchanged.
- **Orca heard only the first message the framework's announcer said.** Every
  `announce` in every Teksilo application, after the first of a session, was
  dropped by Orca 46.1, and even a first one was lost whenever Orca handled the
  event after its node had gone. Each message is now spoken from a node the
  tree has never had, which stays in the tree for five seconds
  (`teksilo_core::announcer::LINGER`) and then leaves for good. A burst keeps
  at most eight in the tree at once. The tree no longer carries two hidden
  announcer nodes while nothing is being said, so a `TreeUpdate` of an idle
  tree has two nodes fewer.
- **A control a reader had met went silent on Orca once it left and came
  back.** A tab page shown again, a reopened menu, combo list or date picker
  calendar, a snackbar, tooltip or Caps Lock warning shown a second time, a
  page of the widget catalog visited twice, a chart or combo box scrolled back
  into view, an editor focus came back to: each returned to the platform under
  the id it had left with, which the AT-SPI adapter had announced defunct as
  it left, and Orca 46.1 dropped every event from it, focus included, so the
  reader heard nothing from the second visit on. Anything that leaves the tree
  a reader sees and comes back now reaches the platform under an id it has
  never had, and is heard as it was the first time. The ids
  `sync_accessibility` returns, which the automation bridge and tests read,
  are unchanged. An integration that feeds an AccessKit adapter itself hands
  it `WidgetTree::deliver_accessibility` and routes the adapter's action
  requests through `WidgetTree::resolve_adapter_action`. Windows and macOS
  keep no defunct state, and nothing changes there that a reader can tell.
- **An announcement made as focus moved was cut before it was heard.** A
  keyboard move of a row or a tab ("Moved to 2 of 3", "Doc 1 moved to 5 of 6",
  "Moved to level 2") puts focus on the moved item and says where it went, and
  Orca 46.1 stopped the message to read the item: no move in a `ListView`,
  `TreeView`, `GridView` or tab bar was ever heard whole. A message the
  announcer is asked for as focus moves, including to a list's new current
  row, now reaches the screen reader after the focus change, one frame later,
  so the reader hears the item and then the message. A field focused as the
  message is announced leaves the message out of its description while focus
  stays, as it already did where the reader keeps the announcement.
- **The announcement ring recorded text no platform announces.**
  `WidgetTree::announcements_since`, and the automation bridge's
  `pull_announcements` that reads it, recorded a live node's `value` before
  its label, from every live node the walk emitted, whenever that text changed.
  Every AccessKit adapter announces a node's *name* instead, which is its value
  only for a `Role::Label`, and only for a node in the filtered tree. So a
  hidden live region, one inside a hidden subtree, and a `Status` or `Alert`
  carrying its text as a value were all recorded while every platform stayed
  silent, and a probe reading the ring passed over the silence. A tree that
  records announcements now replays every update `sync_accessibility`
  returns, including the re-placed copy a scroll hands out, through
  `accesskit_consumer`, and the ring records what all three adapters
  announce: a live node's name as it enters the filtered tree, and again
  when it changes while the node stays there, at the
  politeness the node has or inherits from a live ancestor. A node inside a
  live region is recorded, as the adapters announce it. A change of politeness
  alone, which Windows and macOS announce and AT-SPI does not, is not, and
  neither is a blank name. Several in one update are kept in reading order,
  so a message the framework's announcer says comes after a change of the
  application's own live region in the same frame. The replay is a second
  pass over every node of every update, making a full sync of 3,000 nodes
  1.4 to 2 times as long, so only a tree that has a reader records: one
  built with `WidgetTree::new()`, as every headless tree and every test is,
  and the tree of a window `teksilo-app` opens only when
  `install_automation_bridge_in_debug()` installed the bridge, which it does
  in a debug build with the `automation` feature. The new
  `WidgetTree::set_records_announcements` switches it. **Behaviour change**
  for anything that read the ring, and for anything that read it from a
  window without the automation bridge, where it is now empty.
- **`announce_unless_widget_speaks` kept quiet beside a live region nobody
  could hear.** It took a widget to be speaking when any node in its subtree
  carried a politeness and a value or a label, so a hidden live region, or a
  `Status` holding its text as a value, silenced the framework's own message,
  and the user heard nothing at all. It now reads the last update through
  `accesskit_consumer`, whether or not the tree records announcements, and
  counts only a live node the platform adapters walk, with a name to speak,
  whose politeness is set inside the widget. A button that is live only
  because it sits in a toast or another live region is not the one speaking,
  and does not keep the framework quiet about its own menu. The long-press
  context-menu announcement goes through it.
- **`accessibility::announced_text` and the label audits took a value for a
  name.** For any role but `Role::Label`, `announced_text` fell back to the
  node's `value` when it had no label, and `audit::duplicate_label_leaks`
  and `labels_without_text_ranges` read names the same way, while no
  platform adapter takes a value as the name of anything but a label. A
  `Status` holding its text as a value was reported as announcing it, and a
  label repeating such a value was reported as repeating a name nobody
  hears. Both now read a `Role::Label`'s value and any other node's label,
  and nothing else. **Behaviour change** for a test that found a node by a
  value through `announced_text`.
- **A merged name took the text from under a hidden descendant.**
  `access_merge_subtree` skipped a hidden descendant's own name but went on
  merging its children, so text an application hid with `access_hidden(true)`
  on a wrapper was read aloud on the merged node. A hidden descendant and its
  whole subtree now contribute nothing, as the adapters treat them. The
  rustdoc of `AccessNodeBuilder::set_hidden`, `clear_hidden` and
  `access_hidden` said the flag was local to its node; it now says that it
  hides the subtree and that a wrapper which is only chrome is a
  `Role::GenericContainer` instead.
- **A field's validation message was never read on arriving at the field.**
  `access_described_by`, and the four stock inputs that wire their
  `ValidationStrip` with it (`TextInput`, `PasswordField`, `DateTimeEdit`,
  `DateRangeEdit`), promised WCAG 3.3.1: the message read as the field's
  description when it gains focus. AccessKit 0.25 passes the relation to no
  screen reader, on any platform: the consumer never derives a description from
  it, and no adapter exports it. So coming back to a refused field said its name
  and value and not why. The tree now writes each `described_by` target's text
  into the node's `description`, after its own, which Orca, NVDA and VoiceOver
  read. Around focus it holds new text back, because Orca speaks a change to
  the description of the node it holds as focus: a message appearing while the
  user is in the field is said once, by its live region, is not begun again as
  the user leaves, and is read with the field on the next visit. A shown tooltip
  no longer takes away its anchor's description either. **Behaviour change**: a
  node carrying `described_by` now carries a description. An application that
  announces a message itself as it sends focus to the field showing it is heard
  once on each platform, by a different voice: on Windows the arrival leaves
  the announced text out, since NVDA says the announcement; on Linux and macOS
  the arrival reads it, since Orca cuts an announcement to read the new focus
  (VoiceOver is unverified and treated the same way).
- **A throttled frame-tick subscriber held back every frame requested while it
  was on screen.** A widget on `subscribe_frame_tick_throttled` set the pace not
  only of its own tick but of every `request_frame`: with a once-a-minute clock
  painted, the announcer's follow-up syncs, a caret or a drag auto-scroll each
  waited up to a minute. An announcement queue drained one step per wait, so
  its later messages reached the screen reader at the user's next key press,
  spoken ahead of whatever that key said. The interval now delays the
  subscriber's own tick and nothing else; a requested frame is due at 60 Hz
  whatever is subscribed.

#### Widgets

- **A check box, a switch, a radio button or a slider changed without a
  screen reader being told.** On Space, an arrow key, a click or a screen
  reader's own activation, `Checkbox`, `Toggle`, `RadioButton` and `Slider`
  changed their state and no platform heard of it: the new state reached the
  accessibility tree only with the next unrelated update, most often the focus
  move that followed, where Orca's "checked" or "52" was cut by the new focus.
  Each change now reaches every platform in the frame that makes it, whether
  the user, a screen reader or the application made it, and so does a
  `Checkbox` in a `ListView` or `TreeView` row checked with Space on the row.
  A `Slider` also gives the platform its figures as they are written: an
  `f32` 0.3 was published as 0.30000001192092896, which Orca spoke digit by
  digit, and is now 0.3, as are its minimum, maximum and steps. A value the
  arrow keys reach reads as the step it reached: three steps of 0.01 up from
  0.3 are read as 0.33, not as the 0.32999998 the `f32` sums come to.
- **A screen reader heard nothing as the highlight moved through a menu.** In
  every `MenuList`, which is every menu-bar menu, context menu, popover menu
  and submenu, the arrow keys, Home, End, PageUp, PageDown and type-ahead
  moved a highlight no platform could see: Orca said "menu." as a menu
  opened and nothing after it, and Enter ran a command the reader had never
  heard. Each move of the highlight is now a focus change to the highlighted
  item on Linux, Windows and macOS, so a reader hears "Open", or "Word Wrap,
  check menu item, checked", as it goes. A menu is named after what opened
  it, so opening one says "File menu", "Recent menu" or "Add menu" (a
  context menu stays unnamed), and each item carries its place among the
  menu's items for a reader that announces it ("3 of 5").
- **A submenu opened from the keyboard closed itself.** Right, Enter or
  Space on a submenu row, or its mnemonic, opened the submenu as a mouse
  click would, and it closed about 165 ms later whenever the mouse rested
  anywhere but on the row or the submenu, so a keyboard user could not
  reach File > Recent in the example, or a docking layout's "Move to"
  sides. It now stays open until Escape, Left, a choice or a click outside,
  as one an assistive technology opens always did.
- **Text fields told a screen reader nothing of the caret, of an empty
  field, or of a password.** In every field built on `TextInputField`
  (`TextInput`, `SearchField`, `SpinBox`, `PasswordField`, the date and time
  editors), an arrow, Home, End, a Shift selection or Ctrl+A reached no
  platform: Orca 46.1 said nothing, and a reader was told the caret and
  selection of the last edit. Each move and selection is now published as it
  happens, and Orca speaks the character or the selection. An empty field now
  offers the Text interface on AT-SPI, so the first character typed or pasted
  into it, and the deletion that empties it, are reported. A masked password
  field now exposes its mask as its text, one echo character per character and
  never the plaintext, so Orca echoes each keystroke and deletion; a `NoEcho`
  field exposes an empty text and reports nothing typed.
- **A `PrivacySettings` with telemetry configured crashed every debug build.**
  Its consent switches are named by their row's label, which the switch's own
  check for a missing name could not see, so the application panicked as its
  accessibility tree was built, and the widget catalog's Settings tab exited
  as it opened. The panel now stays up, and a screen reader reaches each
  switch by Tab, named by its row ("Anonymous usage metrics", "Crash
  reports", "Feature flags") and read with its state. Release builds did not
  crash.
- **A date field's calendar wrote a date over the field that the user had not
  chosen.** The calendar of a `DateEdit`, a `DateTimeEdit` or a
  `DateRangeEdit` opened on the date the field held when it was built, or
  wherever the last opening had left its cursor, or on the months view it was
  closed on, and Enter wrote that day over the field's value without a word.
  It now opens on the date the field holds (for a `DateRangeEdit`, the start;
  for a `DateEdit`, the text typed in it counts), in the day view, and the
  reader hears that day. A `DateRangeEdit`'s calendar closed with one end of
  a range picked kept that end, and one Enter in the next opening wrote a
  range from it to the cursor over the field's and closed the calendar; each
  opening now begins a new range.
- **A calendar's months and years views could not be used from the keyboard
  or by a screen reader.** There the arrows moved the cursor of a day grid no
  one could see, in silence, and Enter or Space selected that hidden day.
  Now the arrows move over the months (the years), each heard with its year
  ("May 2026"), PageUp and PageDown move a year (a decade), Enter or Space
  opens the one under the cursor, and Escape goes back to the days; nothing
  is selected on the way. Activating the title takes the keyboard into the
  grid, on the month shown. A month or a year offers a screen reader's click,
  and they are one Tab stop, the grid's, where each month was a stop of its
  own. The years view follows the cursor, or a header arrow, into the next
  decade. **Behaviour change**: a month cell is named with its year.
- **The fields of the date and time editors were read without a name, or
  without their date.** The field focus lands on in a `DateEdit` or a
  `TimeEdit` had no name, so Orca said "entry 05/02/2026"; it now carries the
  editor's `.label()`, or "Date" and "Time", and an `access_label` or
  `access_described_by` given to the editor reaches it. A `DateTimeEdit`'s
  parts and a `DateRangeEdit`'s halves reached Orca as date editors, read
  without their text ("End date date editor."); they are now entries, read
  with their date or time. **Behaviour change**: those parts are
  `Role::TextInput`, no longer `Role::DateInput` or `Role::TimeInput`; the
  editor around them keeps its date role.
- **A custom overlay trigger could not be reached from the keyboard, or was
  reached as an unnamed panel.** The widget handed to `Dialog::trigger`,
  `Snackbar::trigger`, `Wizard::trigger` or a `PopoverCustom` carried its
  button role and name on one node and took focus on another. A popover over
  a custom trigger was no Tab stop at all, and a screen reader could not
  focus it either; a dialog's custom trigger took focus as the unnamed panel
  it wrapped, which Orca 46.1 read as "panel.". The node that takes focus is
  now the trigger's button: Tab lands on it, the reader hears its name, and
  Enter, Space and the reader's own activation open the overlay. A trigger
  that is already a control, such as a `Button`, stays the one Tab stop under
  its own name, carries the popup state, and now opens the overlay when a
  screen reader activates it, where before nothing happened; the wrapper
  around it is no longer a second button, which for a `Snackbar` had been
  named with the snackbar's message. **Behaviour change**: a custom trigger
  around a widget that takes no focus is now a Tab stop, including the filter
  glyph of a filterable `TableView` column.
- **Opening a popover with nothing to focus in it put the reader on a node
  with no name and no role.** Orca 46.1 said nothing, and Tab from there went
  to the first control of the window. Focus now lands on the popover's
  dialog, so the reader hears its name and the text it holds; Tab goes on to
  the control after the trigger and Shift+Tab back to the trigger, and either
  closes the popover. A popover's dialog given no `surface_name` is now named
  by its trigger, where before it had no name. A `bare()` popover with
  nothing to focus leaves focus on its trigger.
- **Focus in a `RichTextEditor`, `CodeEditor`, `PlainTextEditor` or `LogView`
  reached no screen reader.** Tabbing or clicking into one put focus on an
  unnamed node with no text, which Orca 46.1 announced as "section." or not at
  all, and no caret move that followed was ever reported, so every arrow key
  was silent. A reader now lands on the text itself, an editable text or a
  document, hears its name and the line at the caret, and hears each caret
  move. Coming back to a rich text editor or viewer is heard too, where the
  return used to be silent. An `.access_label(..)`, `.access_labelled_by(..)`,
  `.access_description(..)` or tooltip attached to one of these widgets now
  names or describes the text. The `rich-text-editor`, `rich-text-viewer`,
  `code_editor` and `log_view` examples name their surfaces.
- **A keyboard user could not leave a `CodeEditor` or a `PlainTextEditor`.**
  Tab indents in them, and so did Ctrl+Tab, while Ctrl+Shift+Tab dedented, so
  every key meant to move focus out wrote into the document instead, and a
  screen reader heard nothing of it. Ctrl+Tab and Ctrl+Shift+Tab now move
  focus to the next and the previous control and leave the text alone, as
  they already do out of a terminal and a table; Tab and Shift+Tab still
  indent and dedent. The editor's text node now says so in its description
  ("Tab indents. Ctrl+Tab moves to the next control, Ctrl+Shift+Tab to the
  previous one."), in the user's language, and Orca reads it as focus
  arrives there. A read-only viewer does not take Tab, so Tab leaves it and
  it carries no such description.
- **Arrowing through an open `ComboBox` list was silent, and changed the value
  at every step.** Focus stayed on the combo box (or on its search field)
  while the arrows moved its value, and nothing told a screen reader which
  option they had reached, so Orca heard nothing as a reader moved through a
  long list, the font list or the list of languages. The keys now move a
  highlight that the focused node names as its active descendant, so a
  screen reader on Linux, Windows or macOS hears each option as it is reached,
  and the option the list opens on. The value changes only on a commit: Enter
  or Space in the open list, or a click on a row; Escape, Tab and closing the
  list keep it. `on_select` therefore fires once, on that commit, and a
  `LanguageSwitcher` no longer switches the application's language (nor a
  `ThemeSwitcher` its theme) at each arrow while a reader listens to the
  choices. Down from an empty combo box reaches the first item, where it
  skipped to the second. A long list is one list box of named options: each
  option used to sit inside an unnamed, unselected option of a second list
  box, and on Linux the list box reported no selected option. A searchable
  list's search field is named after the combo box ("Search" when it has no
  label), and its placeholder is translated. **Behaviour change**: the arrows,
  `Home` / `End`, the page keys and type-ahead no longer write the bound
  `selected` signal or fire `on_select`; code that read the value after an
  arrow press presses Enter first.
- **Every change to the toast stack read every toast again and moved
  keyboard focus.** Showing, updating or dismissing any toast announced each
  toast still on screen again, in no set order: with an Error toast shown
  after three others, Orca spoke all four titles. A progress toast updated in
  place announced its unchanged title at every step, twenty times over for
  `toast-demo`'s background job. Each change also replaced the control a
  keyboard user was on and put focus on the oldest toast, so the Cancel of a
  progress toast could not be pressed from the keyboard. A toast is now
  announced when it appears and when its title changes, and nothing else is
  read again. Focus stays where the reader put it, on a toast or on one of its
  actions, and an action kept across an update runs the update's callback.
  When an update removes the focused action, focus stays in that toast.
- **A toast expired under keyboard focus.** A reader who Tabbed to a toast's
  action had the rest of its ten seconds to decide, then the toast went and
  Orca said "frame". A toast now stays while keyboard or screen-reader focus
  is on it or inside it, as it does under a resting pointer.
- **A toast shown while another was up left with it.** A second toast was
  charged for the time before it appeared and expired at the first one's
  deadline: shown 5 s after another it lasted 4.8 s instead of 10, and an
  Error toast shown last lasted 2 s. Each toast now gets its own time.
- **The notification bell and log were rebuilt on every notification.**
  Every toast is archived, and a background job archives each of its steps.
  Focus on the bell was fired again on a new button, which cut the toast being
  announced and said "Notifications push button" instead; an open bell
  popover closed under the reader and marked the new notification read unseen;
  and the log dialog threw focus back to Mark all read at every step of a job,
  so Clear all could not be pressed. The bell, its popover and the log's
  buttons now stay put and keep focus; only the unread badge and the rows whose
  notification changed follow the archive. Clear all now says "No
  notifications".

- **The chosen segment of a `SegmentedControl` was read as "not selected".**
  Each segment is a radio button, and a screen reader tells a radio button's
  state from whether it is checked, which no segment ever was. Orca read the
  segment the user had just chosen as "not selected radio button", and by the
  Windows and macOS adapters' own code NVDA was given no state for it at all
  and VoiceOver no checked value. The chosen segment is now checked, as a
  `RadioButton` is, so Orca says "selected radio button". A segment also
  stopped claiming to be selected in the list sense, which had Orca speak the
  chosen segment of a control whenever the control came into view or its
  choice changed, wherever the reader was: five cut "not selected radio
  button" at the launch of chart-demo, and a Tab onto a field that scrolled a
  control into view was cut short by that control's segment. **Behaviour
  change**: a test or a probe that asserted a segment's `selected` asserts its
  `toggled` now.
- **A dialog's content was hidden from assistive technology.** The panel
  `RecipeDialogStyle` draws around a `ModalContainer`'s content called
  `set_hidden()` to say it was only chrome, and the consumer every platform
  adapter reads through treats a hidden node as hiding everything under it.
  So on Linux, Windows and macOS a screen reader reached the focused control
  of a dialog and nothing else: not the title or the message as text, not the
  other fields and buttons, and not even the focused control when walking the
  dialog, whose children it no longer listed. Orca's flat review gathers
  what it reviews from those children (`getOnScreenObjects` in its
  `script_utilities.py`), so it had nothing to review, and a walk of the UIA
  tree met the same empty dialog, since the Windows adapter lists children
  through the same filter; what NVDA's object navigation made of it was not
  observed. The panel is now a bare `Role::GenericContainer`, which the
  adapters drop while keeping its children. Every `ModalContainer` is
  affected, on the default style and on the macOS and Fluent presets, which
  reuse it. A custom `DialogStyle` should do the same, as
  `DialogStyle::make_panel` now says. What that lets through is presented
  once: a `ModalContainer` whose content is itself a `Role::Dialog` or
  `Role::AlertDialog`, as a `MessageBox`'s and a `CommandPalette`'s is, now
  publishes a bare `Role::GenericContainer` instead of a second dialog of the
  same name, which Orca would speak as focus entered each; and the
  `CommandPalette`'s content is `Live::Off`, so the polite palette is
  announced by its name alone, and not row by row. **Behaviour
  change**: the container of a presented `MessageBox` is no longer a
  `Role::Dialog` named by the title. A test or a probe that found the box's
  buttons under that node finds them under the box's `Role::AlertDialog`,
  which holds them on this version and the last.
- **The content of a `Card`, a `Panel`, a `Toolbar`, a `StatusBar`, a
  snackbar and a `RadioTile` body was hidden from assistive technology.** The
  frames `RecipeCardStyle`, `RecipePanelStyle`, `RecipeSnackbarStyle` and
  `RecipeRadioTileStyle` draw, and a `Panel` marked `a11y_presentational`,
  called `set_hidden()` the way the dialog panel did. A screen reader found a
  card, a panel, a toolbar, a status bar or a snackbar empty except for
  whichever of its controls held focus, and never reached a tile's `body`.
  Each is now a bare `Role::GenericContainer`, and the snackbar's frame is
  also `Live::Off`, so a snackbar that announces its message says it once.
  The macOS and Fluent presets
  build their cards, panels and snackbars from these frames, and Material 3
  its cards, so they are fixed with them. The `make_body` of `CardStyle`,
  `PanelStyle`, `SnackbarStyle` and `RadioTileStyle` now says what a custom
  frame has to do.
- **An open menu listed none of its items to assistive technology.** The
  panel `RecipePopoverStyle` draws for its `Menu` variant, under every
  `MenuList`, `ComboBox` drop-down and search suggestion list, called
  `set_hidden()`. Whatever held focus could still be heard, since the filter
  lets a focused node and an active descendant through, but the menu listed
  no children, so a screen reader could not review the items around it. The
  surface is now a bare `Role::GenericContainer`, and
  `PopoverStyle::make_body` says what a custom one has to do.
- **Toasts were never announced and could not be reached.** The `ToastHost`
  every toast is mounted under called `set_hidden()`, so no toast ever
  entered the tree a platform adapter reads. The AT-SPI, UIA and macOS
  adapters all announce a live region as it enters that tree and pass over
  one that is filtered out, so a toast's `Role::Status` or `Role::Alert` said
  nothing on any platform, and its text and actions could not be reviewed or
  used from a screen reader. The host is now a bare `Role::GenericContainer`,
  and the toast's content is `Live::Off`, so a toast is announced by its
  title, once; its body is its description, read on reaching it, and its
  actions and close button stay reachable. `ToastStyle::make_body` says a
  custom style has to do the same.
- **A `TabWidget`'s panel, a `Stepper`'s step and anything inside a
  `Switcher`, `MaxSize` or `AspectRatio` was hidden from assistive
  technology.** The three layout primitives called `set_hidden()` to publish
  no node of their own, and a hidden node takes its whole subtree out of
  every platform's tree. `TabWidget` and `Stepper` show their pages through a
  `Switcher`, so the selected `Role::TabPanel` and everything in it could not
  be reached, and neither could a `Calendar`'s day grid, the title bar's
  maximize button or the debug inspector's panel, while a menu capped by
  `max_visible_items` lost its rows to the `MaxSize` around them. A screen
  reader met a control inside them only once focus reached it. All three are
  now a bare `Role::GenericContainer`, pruned from the tree, and the page a
  `Switcher` shows takes its place; its other pages stay out of the tree as
  before, because they are dormant. **Behaviour change**: none of the three
  publishes a node of its own any more, so what one wraps is a child of the
  node around it, in the update `sync_accessibility` returns and in an
  automation snapshot alike. The snapshot, which ignores the hidden flag,
  held the same pages before, under the hidden node.
- **A `Snackbar`'s button, the notification bell, a `TitleBar`'s centre
  content, an unlabelled `Splitter` pane and every `TreeTableView` cell were
  hidden from assistive technology.** Each sits inside a shell that called
  `set_hidden()` to keep itself out of the tree: the `Snackbar` around its
  trigger, `NotificationCenterButton` around its `IconButton`, the title
  bar's drag region around `TitleBar::center`, a splitter pane that has no
  `pane_label` (or a labelled one while collapsed, sliver and all), and the
  row inside each `TreeTableView` row. A screen reader could reach any of
  them only while it held focus, and a tree table's cells not at all. Each
  shell is now a bare `Role::GenericContainer`. **Behaviour change** for a
  test that read the drag region's hidden flag: it is no longer hidden, and
  still no stop.
- **A `Banner` was followed by its description, its action and its dismiss
  button.** The banner is a polite live region named by its title, and every
  node inside it that sets no politeness of its own inherits it, so the
  AT-SPI, UIA and macOS adapters announced each of them as a message of its
  own as the banner appeared, in the order of the consumer's hash set. Orca
  speaks each announcement with interrupt set, so what was left to hear was
  whichever came last. The banner's content
  is now `Live::Off`: its title is what it announces, once, and the rest
  stays reachable. A `StatusBar` with `announce_changes(true)` keeps the
  inheritance, which is what it is for.
- **Opening a `MessageBox` announced its default button, and not its
  question.** The box is an assertive live region so that its question is
  announced as it appears, and every node inside inherited the setting. The
  hidden dialog panel let only the focused default button through, and it
  was announced, assertively, as a message of its own, while the box's name
  never was: a confirmation opening on its default button announced "No",
  and its question reached a reader only as the name of the dialog
  presenting the box, around the focus. With the dialog's content reachable,
  everything inside the box is now `Live::Off`: the question, the box's own
  name, is what it announces, once, and its text and buttons stay reachable.
- **A focused `SpinBox` reported a nameless text field.** Focus lands on the
  spin box's editing field, while its name, value and range sat on a node
  around it, so a screen reader named the field once or not at all, and could
  not hear a step move the number. The editing field is now the spin button:
  `Role::SpinButton`, the `label` as its name, the value, range and step,
  `Increment` and `Decrement`, and its own text runs. A focus change says the
  name and value once, and a step changes the node the reader is on. What an
  application gives the spin box's id (`access_label`, a `FormLayout` label,
  `access_described_by`, a tooltip) reaches that node through the new
  `Widget::accessibility_proxy`. The accessible value is now exactly the text a
  reader can review, so a painted `suffix` is no longer in it.
  **Behaviour change**: a test that read the spin button off the `SpinBox`'s
  own id finds a `GenericContainer` there; the spin button is the field,
  `first_focusable_descendant` of that id.
- **A `SpinBox` with a custom `value_from_text` could not be typed in words.**
  The numeric input filter ran whatever the parser, so a month field that reads
  `"march"` as 3 dropped the letters as they were typed, and the commit put the
  old month back. A custom parser now receives every character and alone
  decides, at commit, what it can read; the default parser keeps its filter.
- **A `SpinBox` step threw away what had just been typed.** Up, Down, the
  wheel, the step buttons and an assistive `Increment` stepped from the value
  last committed, so 35 typed over 10 in a field stepping by 5 became 15 on
  `Up`. A step now reads the typed text first, as `Enter` would, and moves on
  from it: 40, with one `on_value_changed`. Text that cannot be read steps
  nothing and the held value is shown again, as in Qt. `Enter` and focus loss
  now commit keystrokes delivered in the same batch as the key that commits
  them, which they used to miss by a frame. **Behaviour change.**
- **After a live change of language, a `SpinBox` wrote wrong values.** Switched
  to French, every spin box showed `440,00`, and then went on reading, stepping
  and filtering in the language it was built in: focus turned the text back to
  `440.00`, a step said `-0.5`, a grouped `1 234 567` was read "1,234,567",
  which is a decimal to a French reader, and the comma typed into a decimal
  field was dropped, so `12,5` wrote 125. The field now shows, reads, steps,
  commits and accepts the number in the language switched to: `12,5` writes
  12.5, shown and spoken `12,50`.
- **A `SpinBox` at its `special_value_text` told a screen reader "0".** Focus
  replaced "Auto" with the minimum as it arrived, so a reader moving to a
  timeout heard "Timeout 0 spin button" and never what 0 means there, while a
  step back down to the minimum said "Auto". The special text now stays while
  the field has focus, as Qt's `specialValueText` does: arriving says "Timeout
  Auto spin button", keyboard focus selects it so a number typed replaces it,
  and leaving the field no longer rewrites its text, which Orca spoke as "Text
  unselected.". **Behaviour change**: a click into the field puts the caret in
  the special text, not in the number; select it, or step, to replace it.
- **The calendar spoke English and ISO dates to a user in any language.**
  In French the grid was "Calendar, septembre 2026", a day was "lundi août 31,
  2026", and the value read "2026-09-24 (selected: 2027-03-12)". Every string
  `Calendar` gives assistive technology is now in the user's language: the
  words from the framework bundle, and every date written by ICU for the tree's
  locale, in the locale's order and grammar, and on the Gregorian calendar the
  grid is laid out in even where the locale prefers another. French says the
  first of the month as "premier" ("1er" on screen), where ICU's bare "1" is
  read "un" by a speech engine, and Italian and Romanian say it "primo" and
  "întâi", where the digit is read "uno" and "unu" (Serianni, cited by the
  Accademia della Crusca; DOOM2): "lunedì primo marzo 2027", "luni, întâi
  martie 2027". The Italian date drawn under a range calendar writes "1º mar
  2027", and the Romanian one keeps the digit, which is how Romanian writes
  it. No other shipped language is rewritten: Spanish and Portuguese read the
  digit right as it stands, and the languages that read every day as an
  ordinal are a question for every day, not the first. The same grid now
  reads "Calendrier, septembre 2026", "lundi 31 août 2026" and "jeudi 24
  septembre 2026 (sélection : vendredi 12 mars 2027)", and a range is joined
  by words ("du … au …"). With the cursor on the one selected day, which is
  where a date field's popover opens, the day is said once, marked selected,
  where the value used to say it twice: "vendredi 12 mars 2027
  (sélectionné)". The title is ICU's month with its year, so Japanese reads
  "2027年3月"; the decade title reads "2020 to 2029" instead of joining the
  years with an em-dash; the line under a range calendar uses the locale's
  medium date and now follows a range committed from the keyboard or by the
  application, not only by a click. `DateEdit`, `DateRangeEdit` and
  `DateTimeEdit` open this calendar, so their popovers are fixed with it.
  `calendar-name-with-month` now takes the month with its year as its one
  `$month`, the unused `calendar-cell-name` is gone, and
  `calendar-value-with-selection`, `calendar-value-on-selection`,
  `calendar-date-range` and `calendar-decade` are new, in all 23 locales.
  **Behaviour change** for anything that read the grid's value as an ISO
  date.
- **`DateEdit`, `DateRangeEdit` and `DateTimeEdit` gave assistive technology an
  ISO value.** The value on the node standing for the whole field was
  "2026-05-02", "2026-05-01/2026-05-10" or "2026-05-02T14:35:07", which UIA
  and macOS hand to a screen reader as it stands. It is now the day in full in
  the tree's locale, "samedi 2 mai 2026", the range joined by words, "du
  vendredi premier mai 2026 au dimanche 10 mai 2026", and the day with its time,
  "samedi 2 mai 2026 à 14:35", with the seconds only when the field shows
  them. The editable text inside keeps its pattern. **Behaviour change** for
  anything that parsed those values.
- **A `Calendar`'s days and header buttons could not be reached, and
  arrowing through its days said nothing on Linux.** The day grid's body and
  the header row called `set_hidden()` so as not to be announced beside the
  `Role::Grid`, and hid what they hold with them: the 42 cells, each naming
  its date in full with its selected and today states, and the arrows and
  the title button. A screen reader found nothing inside the grid to review,
  and reached a header button only once it held focus. The day under the
  keyboard cursor lived only in the grid's value, which UIA and macOS report
  as a value change and AT-SPI carries on no interface, so Orca heard nothing
  while the cursor moved. Both are now a bare `Role::GenericContainer`, so
  the days are in the platform's tree, six rows of seven cells under the
  grid, and so are the header's five buttons. While it holds focus in the day
  view, the grid names the cell under the cursor as its active descendant,
  and AccessKit reports that cell as the focus on all three platforms: each
  arrow press, and each change of month from the keyboard, is a focus change
  to the new day ("samedi 13 mars 2027"). The value still says the cursor
  and the selection, for a client that reads the grid. A day offers
  `Action::Click` and, like a grouped `RadioTile`, no longer
  `Action::Focus`: the dispatcher moved keyboard focus onto a day an
  assistive technology focused, off the grid, and every arrow press after
  that moved the cursor in silence. `DateEdit`, `DateRangeEdit` and
  `DateTimeEdit` open this calendar and are fixed with it. **Behaviour
  change** for an automation client that focused a day, which is now
  reported unhandled.
- **A calendar said things twice.** The grid was a polite live region, and a
  live node speaks its name as it enters the tree and on every rename, with
  every descendant inheriting the setting. Opening a date field's calendar
  announced the grid's name, then each of the seven weekday headers, and then
  focus said the name again; PageUp or PageDown in the grid announced the new
  month while Orca spoke the rename of its focus as well; and each header
  button Tab reached was announced as it appeared and again as it took focus.
  The grid is no longer live, and the calendar's content is `Live::Off`, so
  one placed inside an application's own live region lends it the grid's
  name and no day, weekday or button. A change of month made from a header
  arrow, where focus stays on the arrow, is announced once through the
  tree's announcer, as the title now reads; the Today button announces the
  day it moved to, in full. Neither announces while the grid itself holds focus.
  **Behaviour change** for anything that listened to the grid's live region.
- **The context menu opened from the keyboard acted somewhere else.** Shift+F10
  or the Menu key in a `RichTextEditor`, a `CodeEditor` or a single-line field
  (`TextInput`, `PasswordField`, `SpinBox`, `SearchField`) moved the caret to
  the middle of the surface before the menu opened, as a right-click there
  would have. The reader heard nothing of it, or "Text unselected." when a
  selection collapsed, and the menu's Paste then wrote into the middle of the
  text while Cut and Copy found no selection. The caret and the selection now
  stay where they were, and the menu acts there. A right-click still moves the
  caret to the click.
- **Closing a field's context menu selected the whole field.** When focus came
  back to a single-line field from its own menu (Escape, one of its commands,
  a click outside it), the field treated it as a keyboard arrival and selected
  everything: Orca said the field's text followed by "selected", and the next
  key replaced it all, even right after the menu's Paste. Focus now comes back
  to the caret and selection the menu found. Arriving by Tab still selects the
  field.

#### Data views

- **A single-selection data view could move its cursor off the selection.**
  `Ctrl`+arrow and `Ctrl` (⌘ on macOS) + `Home` / `End` / `Page` moved the
  cursor and left the selection behind, so a screen reader announced one row
  while actions used another. They now move the selection with the cursor in
  any of the five data views whose selection holds one entry: a
  `SelectionMode::Single` model — including one handed to a table in the
  default `MultiRow` mode — or a `TableSelectionMode::SingleRow` / `SingleCell`
  table. Multi-selection views are unchanged. **Behaviour change.**
- **A selection set by the application left the cursor behind.** In a
  single-selection data view the keyboard cursor stayed on the row the user
  last reached, so a screen reader went on announcing it and the next arrow
  key started from it. The cursor now moves with the selection when the
  application or a model change moves the selection. Multi-selection views are
  unchanged. **Behaviour change.**
- **A `GridView` never said how many tiles were selected, and announced each
  tile it realized.** The count was an English value on a grid marked as a
  live region. A grid takes its name from its label, so no platform announced
  the value, while every tile inherited the live setting and was announced as
  it scrolled into the realized window. The grid is no longer live. A click, a
  key, an assistive click or a marquee that changes how many tiles are
  selected now says the new count once, through the tree's announcer, in the
  user's language ("3 éléments sélectionnés"), Space on a tile the grid has
  not realized included. Moving a single selection says no count, since the
  tile the reader lands on says it is selected. The grid's value
  carries the same words. `grid-view-selection-count` is new, in all 23
  locales. **Behaviour change** for anything that read the value in English.
- **A screen reader's focus on a `GridView` tile made Enter open another
  tile.** A tile offered a focus of its own, so UIA's `SetFocus`, AT-SPI's
  `grab_focus` or VoiceOver's keyboard focus following its cursor put
  keyboard focus on that tile while the grid's cursor stayed where it was.
  Enter and Space then acted on the cursor's tile, not the one the reader had
  just heard, and the next key that changed the selection dropped focus onto
  the window, where the keys did nothing. A tile no longer offers focus: the
  request moves nothing, the reader's focus and the grid's cursor stay
  together, and a click on a tile, which a reader's activation sends, chooses
  it. **Behaviour change** for anything that focused a tile through
  `Action::Focus`.
- **Every change of a `GridView`'s selection was heard as a move of focus.**
  The tile under the cursor came back as a tile the reader had never met, so
  every platform reported a focus change to it, and Orca stopped reading the
  selection count it had just been given to read the tile's name again. A
  toggle was never heard as a change of the tile's selected state. The tile
  under the cursor now stays the same tile through a change of selection,
  its selected state changes where the reader is, and the count is heard in
  full.
- **A double click on a selected `GridView` tile opened nothing.** Its
  first click set the selection again, which replaced every tile in view, so
  the second click reached a tile that had not seen the first. A double click
  on a tile that is already selected now opens it.

#### Internationalization

- **A message with a plural or a selector was said as its message id when
  no translations were installed.** Without an `I18nManager`, `tr!`,
  `tr_widget!` and `tr_signal!` gave a message in the source language only
  when it was plain text and `{ $var }`; any other came back as its key. A
  screen reader said "grid-view-selection-count" where "1 item selected" was
  meant, and a `CommandPalette` gave its result count the same way. Such a
  message is now formatted in the source language, plurals, functions and
  the messages and terms it refers to included.

#### Terminal

- **A `Terminal` never announced its new output.** Each completed line went to
  a polite `Role::Status` live region as its value. A `Status` is named by its
  label, and every platform adapter announces a live node's name, so no
  platform said the line; only the automation ring, which read the value,
  recorded it. The line is now the region's name.

#### Automation

- **`type_text` and `type_ime` on a text editor's own node blurred the editor.**
  A `RichTextEditor`, `CodeEditor` or `LogView` is found as focused, and by
  its name, on the node that holds its text. Typing into that node still
  reached the document, but left the editor without its caret, input method
  and focus ring. The keyboard now stays on the editor.
- **`list_live_regions` listed live regions no screen reader can reach.** It
  listed every node that declared a politeness: a hidden one, one inside a
  hidden subtree, and the framework's two announcer nodes, which are hidden
  while they have nothing to say. It now lists only the ones
  `accesskit_consumer`'s filter keeps, which are the ones a platform adapter
  walks and can announce. The set comes from
  `teksilo_core::accessibility::audit::nodes_in_filtered_tree`.
  **Behaviour change.**

## [0.13.1] - 2026-09-22

### Fixed

- **`cargo teksilo build-vectors` now runs on a Windows checkout.** Git for
  Windows checks the tree out with CRLF, and `corpus/index.json` holds exactly
  one raw newline — so the round-trip guard saw a one-byte difference and
  refused to run, reporting that the Rust schema and `tools/build_corpus.py`
  had diverged. They had not: the checkout had rewritten the file. The guard
  now compares what the generator wrote rather than what Git handed the
  platform. `cargo-teksilo`'s two corpus tests failed on Windows only for the
  same reason and pass there now.
- **Line endings are pinned to LF for everyone.** A new `.gitattributes`
  normalises the working tree on every platform, so a Windows clone means the
  same bytes as a Linux one. This is what the corpus depends on: `index.json`
  is compared byte for byte, and every file the corpus quotes is reconstructed
  line for line by `cargo teksilo show`. Existing Windows working trees keep
  their CRLF files until refreshed — `git rm --cached -r . && git reset --hard`,
  or a fresh clone.

## [0.13.0] - 2026-09-19

### Added

- **`cargo teksilo` — agent tooling for apps that depend on Teksilo.** An agent
  working inside this repository has the guides, the worked examples, the skill
  and the automation harness. An agent working in someone's Teksilo *app* had
  none of them: `docs/` ships in no crate, every example crate is
  `publish = false`, and the only probe harness lived in one app's repository.
  `cargo install cargo-teksilo` closes that gap, and every answer is matched to
  the Teksilo the app actually resolved.

  - `cargo teksilo symbol <Name>` — the exact public API of a type, read from
    the resolved sources. Works with a crates.io, git or path dependency and
    needs no checkout: where one is reachable it runs that checkout's own
    extractor, otherwise it stages a throwaway repository shaped like this one
    around the registry sources. A bare name resolves against **every** teksilo
    crate, so `cargo teksilo symbol ListModel` answers with teksilo-data's
    without `--crate data`; the note on stderr says which crate answered, and
    names the others when more than one defines that name. Types declared
    directly in a crate's `lib.rs` are included — teksilo-webview's `WebView`
    among them. This is the one subcommand that needs `python3` on PATH.
  - `cargo teksilo search "<question>"` — retrieval over the 70 hand-written
    guides and 56 worked example crates, which reach no consumer today. Hits are
    ranked and carry no score: neither ranker produces a confidence, and the
    lexical and hybrid numbers are not in the same unit.
  - `cargo teksilo show <path>` — the document behind a search hit, in full,
    offline: `cargo teksilo show docs/scroll-area.md`, or just the lines the hit
    cited (`--lines 166-172`, 1-based and inclusive, as `search` prints them).
    Nothing is re-fetched — a chunk already carries its own text and the line
    range it occupied, so the document is *reassembled* from the corpus, byte
    for byte. It closes the last version-binding hole in the tool: the path a
    hit cites exists in no consumer's project, and fetching it from `blob/main/`
    or the published book serves `main` rather than the version the app pinned.
    `search` now says so in a footer line, and `--list` prints every path.
  - `cargo teksilo probe` — writes the automation probe harness into
    `scripts/teksilo_probe/`, so an agent can drive the running app and assert
    on it. Generated files are checksummed: a local edit is reported rather
    than silently overwritten, and your own probes live outside the generated
    tree and are never touched.
  - `cargo teksilo setup` — the above, plus the Teksilo briefing for **every
    coding agent this project already configures, each in that agent's own
    format**: the full four-file skill into `.claude/skills/teksilo/` where it
    is native, and a self-contained ~40-line brief into
    `.cursor/rules/teksilo.mdc` (MDC frontmatter), `.windsurf/rules/teksilo.md`
    (`trigger:` frontmatter), `.github/copilot-instructions.md` and `AGENTS.md`
    (each a `<!-- BEGIN teksilo -->` region) where it is not. These tools share no
    format, so copying the skill directory into `.cursor/` would accomplish
    nothing; the brief never refers to the skill, which on those machines is
    not installed. It also pre-fetches the search encoder (~129 MB, into the
    per-user cache, `--no-model` to skip), so the first `search` does not stall
    on a download — and a failed fetch is a warning, because `search` degrades
    to BM25 by design.

    Three things it now refuses to do. It **never writes `$HOME` from project
    scope** — the previous version silently installed into `~/.claude/skills/`
    when the project had no `.claude/` of its own, a machine-wide change from a
    project-scoped command; `--user` is now the only path that reaches the home
    directory. It **never prompts where nobody can answer**: with no terminal on
    stdin the question is an error naming the flag that would have skipped it
    (`-y`, or `--user` when there is no `Cargo.toml` anywhere above the working
    directory), because CI and agents run this and a hang is worse than a
    failure. And it **never writes before showing the plan** — every path, every
    detected vendor, and the download with its size, then a confirmation. Runs
    are idempotent: a second run reports `unchanged` and leaves the shared files
    byte for byte, including whatever the project wrote outside the markers.

    **Cline** is served too, and is the one vendor whose path is read off the
    disk rather than fixed: `.clinerules/teksilo.md` where that directory
    exists, a marker region where `.clinerules` is a plain file — which it may
    be, and which has nowhere to put a file of our own — and
    `.cline/rules/teksilo.md` where that is the only layout present.

    The order is deliberately **not** newest-first. Cline's source calls
    `.cline` `CLINE_CONFIG_DIR` and `.clinerules` `DEPRECATED_CONFIG_DIR`, so
    the newer path looks like the obvious target; but the VS Code extension was
    hardcoded to `.clinerules` and ignored `.cline/rules/` outright
    (cline/cline#14186), the cross-surface fix reached `main` only in September
    2026 and is in no released build, and Cline's own docs still say its Rules
    panel creates new workspace rules in `.clinerules/`. Preferring the modern
    name would install, in the most-used Cline surface, a file nothing reads —
    which this tool holds to be worse than installing nothing, because it
    reports success. Reachability beats recency, and a test says so, so that a
    later tidy-up does not quietly invert it.

    No frontmatter in any layout: Cline's docs say a rule without one is always
    active, so its absence is what keeps the brief unconditional.

    Two things it refuses to do, both found by adversarially reviewing the
    command against itself and reproduced before being fixed. It **will not
    rewrite a shared file it cannot read whole**: `AGENTS.md` and
    `copilot-instructions.md` belong to the project, and reading them with
    `read_to_string(..).unwrap_or_default()` turned "cannot decode" into "the
    file is empty" — one Latin-1 byte was enough for `setup -y` to replace a
    project's rules with nothing but its own region, silently, reporting
    success. It now stops and names the file. And its stray-pruning compares
    filenames **case-insensitively**: the skill is written through
    `fs::write` but audited through `read_dir`, and on APFS or NTFS those
    disagree about case, so an exact comparison classified a file it had just
    written as a leftover and deleted it — leaving a skill with no `SKILL.md`
    while reporting `updated`. Folding can only err towards keeping a stale
    file, which is recoverable; deleting a live one is not.

    In user scope it reaches three agents — Claude Code (`~/.claude/skills/`),
    Mistral Vibe (`~/.vibe/AGENTS.md`, or `$VIBE_HOME`) and opencode
    (`~/.config/opencode/AGENTS.md`, or `$XDG_CONFIG_HOME`) — each **gated on
    its directory already existing**, so a home directory gains no config
    directory for a tool that was never run. Both environment overrides are
    honoured: Vibe relocates its entire state directory through `VIBE_HOME`, so
    writing the default path for a user who moved theirs would leave a file
    nothing reads. What was not found is reported with the path that was
    checked, not with a label that would send a relocated install looking in
    the wrong place. The rest have nowhere to go, which is likewise reported
    rather than silently narrowed: Cursor's user rules are edited in its
    settings UI, Copilot's personal instructions live on github.com, Windsurf's
    global rules are one file at
    `~/.codeium/windsurf/memories/global_rules.md`, and a repository-root
    `AGENTS.md` is per-repository by definition.

  **`cargo teksilo status`** reports what is actually installed — every agent, in
    both the project and the user scope, plus the search model, the Python 3
    interpreter `symbol` needs, and where each sits on disk. It reads only, and
    its exit code never depends on what it finds.

    It is the **dry run of `setup`**, not a second opinion: every agent row comes
    from `setup::inspect`, the read-only twin of the function that decides
    whether a write is needed, and the two share their content computation. A
    test pins the equivalence for every form — *`inspect` reports current exactly
    when `setup` would report `unchanged`* — because a status that computed
    "installed" its own way would eventually disagree with the command it claims
    to predict, and the disagreement would surface as a user following advice
    that does nothing.

    Three words (`here` / `not here` / `n/a`) and a reason beside each, because
    three words cannot carry the difference between *Cursor is not used in this
    project* and *Cursor is used here and has no brief*, and that difference is
    the whole of what to do next. An install from an older release reads `here`,
    since it is being read right now, with "from another release" in the detail —
    calling it anything else would be false. And `n/a` always says why: a bare
    one beside Windsurf would read as "Windsurf has nothing", when in fact it
    keeps a global file this tool declines to write.

    Its own command rather than `setup --status`: it reports on both scopes while
    `setup` is scope-selected, so the flag would have to mean something the
    unflagged command does not. Keeping the read-only thing out of a writing
    command's flag space also leaves no `--status -y` to reason about.

    "Reads only" is enforced rather than asserted. It asks cargo for the
    resolved version through `--locked`, because plain `cargo metadata`
    *resolves* — it creates a missing `Cargo.lock` and rewrites a stale one,
    which a command whose headline claim is that it touches nothing must not
    do. A project without an up-to-date lockfile therefore gets an honest
    "unknown" rather than a lockfile it never asked for. Paths reaching the
    report from `$VIBE_HOME`, `$XDG_CONFIG_HOME` or the working directory have
    their control characters escaped, so a newline in one cannot split a row
    and let its tail pose as another agent's line.

  Version binding is the design constraint, not a detail. The tool reads the
  app's `Cargo.lock`, and a minor or major mismatch **refuses** instead of
  answering — serving 0.12 answers to an app on 0.9 is worse than serving
  nothing, because `SplitView` was deleted outright in favour of `Splitter`
  between them and the wrong answer reads exactly like the right one. A
  patch-level difference warns and proceeds.

  **What a refusal can tell a model to run depends on which side of this
  release the app sits on**, because `cargo-teksilo` is the first crate in this
  workspace without version parity across the framework's history: it did not
  exist before 0.13.0, and no tag before that carries a
  `crates/cargo-teksilo` directory. `cargo-teksilo-fmt` is the contrast — it
  has been published at every teksilo version since 0.9.0, which is exactly why
  a `--version <app>` line can be emitted there unconditionally and cannot be
  emitted here. So there are three regimes. **Below 0.13.0 no install command
  exists at all**, and the refusal says so and says to move the app forward;
  printing routes that cannot work is worse than printing none, because the
  model spends its turn on them and then falls back on its own memory of the
  API anyway, which is the single failure this tool exists to prevent. **At
  0.13.0 or above both routes print unconditionally** — `--version <v>
  --locked` from the registry, or `cargo install --path
  <checkout>/crates/cargo-teksilo --locked` from the framework tree — because
  whether a given version reached crates.io is not observable offline, and an
  app pinning teksilo by `path` or `git` resolved a version that was never
  published at all. **An unparseable version gets the checkout routes**, which
  are the ones that do not depend on the registry. Where routes print, the
  refusal also names the two ways to keep apps on different minors working at
  once — installing the second with `--root <dir>` and putting that
  `<dir>/bin` first on PATH for that tree, or running the tool straight out of
  a checkout with `cargo run -p cargo-teksilo`.

- **`teksilo-corpus`** — the guides and the worked examples, chunked into a
  retrieval index and published per release so `cargo` resolves the corpus
  matching an app's Teksilo. It is one file: a chunk carries its own text, and
  its `path` names the original in this repository (`docs/scroll-area.md`,
  `examples/simple_button/src/main.rs`), so a search result cites something that
  opens. Data only; it carries no ML dependency. A guide's closing navigation
  footer — "See also", "Reference", "Code references" — is carried under its own
  `kind` and excluded from retrieval rather than from the corpus: `show`
  reassembles a document from its chunks, so dropping one truncates the file,
  while indexing one lets a short list of links outrank the prose it points at.

- **The automation probe harness**, written into a consumer's project by
  `cargo teksilo probe`. Python, stdlib only, embedded in the binary rather than
  published to an index — so it is version-matched by construction, lands in the
  repository where an agent reading that repository can see it, and needs no pip
  or virtualenv. It supplies the JSON-RPC client every probe previously
  hand-rolled, a tool surface generated from `TOOL_CATALOG` (so it cannot drift
  from the bridge), and the virtualized-view navigation rules that are otherwise
  rediscovered one misdiagnosis at a time: an off-screen row has no AT node, a
  row scrolled back into view is a new widget with a new id, and clicking a row's
  reported bounds below the viewport hits empty chrome. Three worked examples
  ship with it and run against this repository's own example apps in CI.

- **Three new guides**: [Agent tooling](docs/agent-tooling.md) documents the
  above; [Scroll areas](docs/scroll-area.md) is the reference the docs did not
  have — scrolling was covered only by an architecture chapter and the
  kinetic-scroll physics, so an ordinary "how do I make this scrollable?" had
  nothing to land on; and [Docking layout](docs/docking.md) is the consumer
  guide for `DockingLayout`, which had only a generated catalog page and a
  design note written for reviewers rather than for users. Those gaps were found by
  running retrieval tests over the corpus, not by reading the table of contents.
  The design note is gone; its unstarted work is now
  [Horizontal activity rail (backlog)](docs/docking-horizontal-rail.md), which
  the retrieval index leaves out — a proposal written in the instruction voice
  reads as shipped API to whatever retrieves it, and this one outranked the
  guide's own activity-rail section.

- **`tools/extract_widget_api.py` now covers every crate with a public API**
  (30, up from 4), including the types a crate declares in its own `lib.rs`.
  mdBook catalog generation stays scoped to the four cataloged crates, so
  `docs/` is unchanged; the rest are queryable through `--crate`, `--list`,
  `--all` and by name.

- **`cargo-teksilo` ships a README**, so a crates.io reader learns what the
  `semantic` default feature pulls in, that `--no-default-features` is a fully
  working tool, where the model cache lives, and that `symbol` needs
  `python3` — none of which was readable outside this repository.

### Changed

#### Breaking changes

- **`OverlayDismissCallback` is `Rc<dyn Fn(DismissReason, &mut EventContext)>`**,
  where it was `Rc<dyn Fn()>`. A closure that wants neither gains two ignored
  parameters — `Rc::new(move |_, _| …)`. The new `#[non_exhaustive]`
  `teksilo_core::overlay::DismissReason` names the route that closed the
  overlay: `Escape`, `OutsidePress`, `PointerLeave`, `Cascade` or
  `Programmatic`. Both `OverlayRequest::on_dismiss` and
  `ModalRequest::on_dismiss` carry the new type. The five `OverlayManager`
  dismissal methods that do not name a reason — `dismiss`, `dismiss_top`,
  `dismiss_all`, `dismiss_except` and `dismiss_with_focus_restore` — keep the
  signatures they had and report `Programmatic`; their `dismiss_because`,
  `dismiss_top_because`, `dismiss_all_because`, `dismiss_except_because` and
  `dismiss_with_focus_restore_because` twins take the reason instead.
- **Dismissing an overlay straight through `OverlayManager` no longer runs its
  `on_dismiss`.** Code reaching through `WidgetTree::overlay_manager_mut()` to
  dismiss calls `WidgetTree::dismiss_overlay` instead. The ordering is
  unchanged — the callback still runs during dismissal, before focus returns to
  the trigger.
- **`MessageBoxResult::dismissed_by_escape` is replaced by `dismissal`.**
  `MessageBoxDismissal` is `#[non_exhaustive]` and names the route — `Button`,
  `Escape`, `ClickOutside` or `Programmatic` — where the boolean could only say
  Escape or not, while its own rustdoc claimed to cover a click outside that no
  code path could produce. `result.dismissed_by_escape` becomes
  `result.dismissal == MessageBoxDismissal::Escape`; where the flag was read as
  "the user did not choose a button", read `result.was_dismissed()`. `button`
  is unchanged, and still carries the escape-button resolution on every route.

### Fixed

- **A screen reader can open a `Dialog` that has a custom trigger.** The
  trigger published a named `Role::Button` node that advertised no actions at
  all and answered none, so assistive technology could see the control and not
  press it — while a mouse worked. This reached the ordinary
  `Dialog::new(label)`, not only an explicitly hand-built trigger, and the same
  shape affected `Snackbar` and a `PopoverWidget` over a custom trigger. The
  node now advertises `Action::Click` and acts on it.
- **A modal presented as a native OS window honours its `ModalCloseBehavior`.**
  Escape did nothing to it on macOS and Windows — including in the default
  configuration, where `Dialog` asks for `EscapeOrClickOutside` and the
  presentation resolves to a real window. The click-outside half stays
  unavailable there, deliberately: the OS blocks the parent window while the
  modal is up, so there is no outside to click, and `ClickOutside` now means
  the same as `Manual` for that presentation. Linux and the BSDs were never
  affected — they present modals in-tree, where Escape already worked.
- **A `MessageBox` dismissed with Escape or a press outside reports its
  answer.** The dialog closed and the application was told nothing —
  `on_result` ran only when a button was pressed, so a "Save changes?" prompt
  could be waved away and leave the caller with no idea whether to save. This
  is the in-tree presentation, which is what `ModalPresentation::Auto` resolves
  to on Linux and the BSDs — every unix but macOS — and so was the default
  behaviour there; `ModalPresentation::InTree` reaches it on any platform. Both
  routes now resolve the escape button and report it, with
  `MessageBoxResult::dismissal` naming which one closed the dialog, and a
  button that has already answered is not reported over. Distinct from the
  native-window fix above, which made Escape close such a window; this makes
  the closing report.
- **An `InputDialog` dismissed without a button press reports the
  cancellation.** `None` is this dialog's cancellation payload, so a dismissal
  that reported nothing was indistinguishable from a dialog still sitting open
  — against the type's own contract, which promises the callback runs exactly
  once when the user accepts or cancels. Escape, a press outside and an
  application-driven dismissal now all deliver `None`. The in-tree presentation
  only: a natively presented `InputDialog` — macOS and Windows — still reports
  nothing when Escape closes it, and `MessageBox` reported correctly on that
  presentation already.
- **A `CommandPalette` runs its `on_dismiss` when the palette is dismissed.**
  The hook fired only when a command was actually invoked, so a caller that
  installed it to release whatever opening the palette reserved was never told
  about the two commonest ways of closing the palette. `CommandPalette`
  presents in-tree on every platform, so every platform was affected. It now
  runs on every route, and once only.

## [0.12.1] - 2026-09-18

Five assistive-technology fixes and a Windows start-up fix. In a rich-text
document, tables and blockquotes reached the accessibility tree as nothing at
all, and text typed inside a cell, a heading or a blockquote was never
announced; a `TreeTableView` row reported neither its outline level nor whether
its branch was open; a `TreeView` row that was still loading claimed to be at
the top level. On Windows, an app whose Vulkan driver cannot build wgpu's
device now starts, and Direct3D 12 is tried before Vulkan.

### Changed

- **Behaviour change.** On Windows, Direct3D 12 is tried before Vulkan and
  OpenGL. Other platforms keep the order they already had: Metal first on macOS
  and iOS, Vulkan first elsewhere. `WGPU_BACKEND` still overrides all of it.

### Fixed

- **A screen reader can read the tables and blockquotes in a rich-text
  document.** Neither reached the accessibility tree at all: the walk over the
  document flow handled only ordinary blocks, so a table's cells and a
  blockquote's paragraphs contributed no text — the characters were simply
  absent from what a screen reader could read, with or without structure
  around them. A table is now exposed as `Role::Table` / `Role::Row` /
  `Role::Cell` carrying its dimensions, each cell's coordinates and any spans,
  and a box per cell — over every row and column track a merged cell covers. A
  blockquote is announced as `Role::Blockquote`.
- **Typing inside a table cell, a heading or a blockquote is announced.** A
  text run's text-change event is routed by the platform adapters to its
  filtered parent, and dropped unless that node supports text ranges — which
  none of `Role::Cell`, `Role::Heading` and `Role::Blockquote` does. Runs
  beneath all three now sit under a text container that does, so edits there
  reach the platform instead of going silent. Each keeps its own node, so
  heading navigation and quote announcement are unaffected. The same fix
  applies to `CodeEditor` and `PlainTextEditor`, whose headings had it too.
- **A screen reader announces which level of the outline a `TreeTableView` row
  is on.** The depth was published on the row — but the row is an ancestor of
  the cell the view puts the accessibility cursor on, and an ancestor is the
  one place NVDA will not read a level from, so the number reached nobody. The
  tree column's cell now carries the level too. Windows only, because it is the
  only platform whose AccessKit adapter exposes a level at all; elsewhere the
  indent is what carries depth, as before.
- **Opening or closing a `TreeTableView` branch is announced.** The expand
  state was published on the row, and a row is not the node the view puts the
  accessibility cursor on. Toggling a branch moves that cursor nowhere, so
  there was no focus change to carry the news and the property change was
  raised on an element the screen reader was not on: opening and closing a
  branch was silent. The tree column's cell now carries the state, so the
  change lands on the node the user is actually on. Expand and collapse from
  assistive software keep working as before, on the cell as well as the row.
- **A `TreeView` row that is still loading no longer claims to be at the top
  of the outline.** A row whose data had not arrived published "level 1,
  item 1" as fact, so a placeholder four levels down announced itself as a
  root. It now publishes neither until its metadata resolves, and then
  announces the truth.
- **An app starts on a machine whose Vulkan driver cannot build wgpu's
  indirect-call validation pipelines.** It died inside `request_device` with
  "buckets are not empty, at least one BGL has not been unregistered" —
  before the adapter search could reach another backend — and no window ever
  appeared. That validation is now off unless `WGPU_VALIDATION_INDIRECT_CALL`
  asks for it; this renderer issues no indirect draws for it to check.

## [0.12.0] - 2026-09-17

`teksilo-scene` becomes an editor. A selection can be moved, resized and
rotated — with a pointer, from the keyboard and through a screen reader — where
a heavyweight item could not be dragged with a pointer at all. `SceneCard` is
the container a note lives in, and a card can hand its height to its own words.
One picker now answers every "what did the pointer hit?", over one geometry
descriptor that also brings Qt's four selection modes and a lasso. A pan over
fifty thousand *lightweight* items costs what a pan over an empty scene costs,
and the cards nobody can see cost no accessibility node and no Tab stop. Around
that: a third
paint band and a surface for ink that is still wet, every position the OS
batched, a seam a data layer can reverse a scene edit through, and a finger that
can pan a `SceneView` with selection or magnetism switched on.

Breaking, pre-1.0: `PathItem::new` takes one argument, `SceneItem` loses two
methods and gains one, `Path::commands` is a method, `item_change_signal`
carries an envelope, and several types the crate hands *to* consumer code are
now `#[non_exhaustive]`. Each one is listed under **Breaking changes** below
with what to do about it.

### Added

#### Moving, resizing and rotating a selection

- **A selection transform controller**, opted into per view with
  `SceneView::transform_controller(TransformConfig)`: a frame around the
  selection, eight resize handles, a rotate handle and a body drag. Knobs for
  aspect lock, centred scaling, rotation snaps and their tolerance, a minimum
  size, handle and padding sizes, edge auto-pan distance and speed, and a
  `chrome` closure for painting the whole thing yourself. `on_start` /
  `on_change` / `on_end` report the gesture; `LivePreview` decides whether the
  content moves under the frame or only the frame does.
- The model is written **once, when the gesture ends**, through
  `Scene::apply_transform_delta`. One gesture is one step to reverse, `Esc`
  cancels with nothing to roll back, and a sample costs a relayout rather than
  one model write per selected item.
- **Keyboard**: the transform key (`t` by default) enters the controller, `Tab`
  cycles the handles, the arrows move or resize by a step, `Esc` cancels.
- `SceneView::transform_session_signal()` publishes the live gesture, for an
  app-owned inspector, status bar or size readout.
- **Assistive technology**: every handle is published with a role, a name and —
  where it drives a single number — a value. `Increment` and `Decrement` move
  the coordinates that handle actually drives, and each two-dimensional handle
  also advertises a named action per direction (`TransformStep`), so a width can
  be changed without a height. `TransformLabels` takes `tr!` like every other
  label.
- **Both tiers move.** A heavyweight card is draggable with a pointer at last;
  the lightweight drag, the `Alt`+arrow nudge and the controller all go through
  one door.
- `SceneView::transform_enabled_signal()` and `magnetism_enabled_signal()` for a
  toolbar to bind. Turning either off takes its chrome off the screen *and* out
  of the published accessibility tree.

#### `SceneCard`, and a card that sizes itself to its content

- **`SceneCard`** — the container a heavyweight item usually wants: a surface, a
  header that is the grab handle, a selection ring, three `CardMode`s
  (`Idle` / `Selected` / `Editing`) and one named `Role::Group`, with no opinion
  about what is inside it. Dragging the title strip moves the card; dragging the
  prose inside it selects text; a trailing header slot holds buttons that can be
  clicked — even with the jitter a real click carries — without starting the
  drag. Slots take a widget, a boxed widget or an id, and `surface(..)` replaces
  the chrome entirely.
- **`SizePolicy`** on a heavyweight entry — `Fixed` (today's behaviour and the
  default), `HeightForWidth` (the width is authored, the height follows the
  words) and `Intrinsic` (the entry shrink-wraps its widget). Set it with
  `Scene::set_size_policy` / `SceneModel::set_size_policy`, or with
  `SceneCard::height_for_width()`. Only the cards a pass lays out are measured,
  so an off-screen card keeps the estimate it was created with and a pan still
  costs the viewport. `Scene::set_measured_size` is there for an app measuring
  something the framework cannot.
- **A `SceneView` answers `ScrollIntoView`.** A caret moving inside an embedded
  editor pans the camera to follow it, with no app wiring, and an outer
  `ScrollArea` is re-targeted to where the card will land. It honours reduced
  motion, which the public `SceneView::ensure_visible` cannot.
- Double-clicking a card puts the caret in its body even when that body is a
  `Switcher` that swaps the editor in on the next pass.

#### One geometry, one picker

- **`SceneItem::shape() -> ItemShape`** is how an item describes its geometry: a
  rectangle, a rounded rectangle, an ellipse or a path, with a fill rule and an
  optional stroke band in local or screen units. It replaces `shape_contains`
  *and* `clone_shape_test`, which had to be kept in agreement by hand.
- **Qt's four `ItemSelectionMode`s** — `IntersectsItemShape` (the default),
  `ContainsItemShape`, `IntersectsItemBoundingRect` and
  `ContainsItemBoundingRect` — chosen per view with
  `SceneView::marquee_selection_mode`, or per call on `Scene::items_in_region`
  and `colliding_items_with`.
- **`SceneRegion` is a rectangle *or* a path**, so a lasso is expressible:
  `SceneRegion::lasso(path)`, `::stroke(path, width)`, `::from_screen_rect(..)`.
  A rotated marquee stops over-selecting.
- **One resolver decides every pick.** `PaintKey` — band, then `z`, then
  insertion order — is the order the tap, the drag, the hover, the cursor, the
  tooltip, the hold and `Scene::item_at` all read. `claims_press` and
  `hit_testable` are public for a consumer running its own pass.
- `PathItem` carries a real `fill_rule`, used by painting and hit-testing alike,
  and `hit_stroke_width` for a hairline that should still be clickable.
- **On `Path`**: `flatten(tolerance)` (a polyline per subpath),
  `exact_bounds(tolerance)` (a tight box, where `bounds()` returns the
  control-point hull and so over-reports every curve),
  `contains_point(p, rule, tolerance)`, the `Subpath` type, and `arc_to_cubics`
  shared rather than duplicated inside the path atlas.

#### Ink

- **A third paint band.** `SceneLayer::Interleaved` orders a lightweight item
  against the heavyweight cards by `z`, so a dried stroke can sit above note A
  and below note B — which two bands could not express. The pointer still
  resolves through the lightweight hit snapshot, the item keeps its own
  accessibility node, and the Tab ring does not move.
- **`WetLayer`** — a surface for content being authored right now, installed
  with `SceneView::wet_layer(..)`. It repaints on its own without re-running the
  band beneath it, and always sits above every card and interleaved item and
  below the `Over` band. `WetLayer::request_repaint(ctx)` from a pointer
  handler; `WetNode` names the nodes it owns.
- **`EventContext::coalesced()`** — the positions the OS batched into the packet
  being dispatched, oldest first, each with its own timestamp *and* its own
  pressure and tilt. A drawing surface fans out over it and then over
  `pointer_position()`. Opt the producer in with
  `TeksiloAppBuilder::pen_batching(PenBatching::Coalesce)`, which emits one
  dispatch per pen drain instead of one per packet and never folds a transition.
  Not `on_drag` — the drag recogniser swallows every move inside its slop and
  reports the press position, so the start of a stroke never arrives there.
- **[docs/ink.md](docs/ink.md)** — the shape of a drawing tool on a scene page:
  what to read a stroke from, what to put on which band, and what a wet stroke
  costs.

#### A seam a data layer can reverse a scene edit through

Undo itself stays in the data layer; this crate ships no stack and no `undo()`.
What it ships is a record complete enough to invert.

- Every notification carries a transaction id, a `ChangeSource`
  (`User` / `Programmatic` / `Remote`), a `HistoryMode`
  (`Record` / `RecordPreserveRedo` / `Ignore`) and an `ephemeral` flag. The
  framework stamps its own gesture commits `User`, so an app can tell a finished
  drag from a programmatic move.
- **One write scope is one transaction**, so removing a subtree is one change to
  reverse rather than N. Group several calls with `SceneModel::transaction` /
  `user_edit`; nesting joins rather than splits. `SceneTransaction::abandon`
  tags a cancelled interaction, and `squash` (off by default) folds a
  transaction's repeated writes to one quantity into its endpoints.
- **`Scene::take` / `Scene::restore`** — an owning salvage door. `take` hands
  back the item box, its magnets (ids included) and its whole slice of the
  logical accessibility tree; `restore` puts it back at the **same** `ItemId`
  and the same place in the reading order, which is what selection, magnets,
  relations and every app side-map are keyed on. `Scene::remove` is the same
  call with the salvage routed to the edit sink, and `RemovedItem::detach()`
  forgets the recorded parent so a salvage restores at root level — or into a
  different scene.
- **`SceneModel::set_edit_sink`** receives one owning `SceneTransactionRecord`
  per committed transaction, with the scene unborrowed so the sink may read and
  write it; the sink's own writes are journaled in turn. `transaction_signal`
  fires once per transaction, after the sink.
- `Scene::replace_item` swaps a lightweight item's box while keeping the entry,
  the id and everything keyed on it. `Placement { parent, z, local_pos,
  transform }` is written as one property with `set_placement`, plus
  `reparent_keeping_scene_pos` for a drag into a group that must not move the
  item, and `z_between`, which reports when `f32` precision has run out at a
  locus.
- `ItemChange::is_edit()` separates the scene's edits from the derived
  notifications emitted beside them, so an app counting the changes in an edit
  gets the number the transaction record has.
- Accessibility readers to match the writers: `Scene::a11y_live_of` /
  `a11y_landmark_of`, and `a11y_relations` / `a11y_live_of` /
  `a11y_landmark_of` / `a11y_categories_of` on `SceneModel`.

#### Saying what a change should become before it is applied

- **A geometry constraint on `SceneModel`** — one closure that rewrites a
  gesture's proposed geometry *before* anything is applied, so snap-to-grid,
  axis lock and page clamping reach the drag ghost instead of correcting it a
  frame late. Install it with `SceneModel::set_geometry_constraint`; it is handed
  a `ProposedChange` (the scene read-only, the roots the gesture moves, and the
  gesture's start and proposed frames in scene coordinates) and returns a
  `ChangeVerdict` — `Accept`, `Adjust(frame)` or `Reject`.
- It governs the transform controller on both tiers, the lightweight item drag
  and the `Alt`+arrow nudge, for pointer, keyboard and assistive technology
  alike. An app driving its own drag calls `SceneModel::constrain_move` /
  `constrain_frame`. Programmatic mutators are never constrained.
- **`SceneModel::downgrade()` and `WeakSceneModel`** — a non-owning handle. A
  constraint normally needs no handle at all (`ProposedChange::scene` is the
  whole read surface); this is for a policy object that holds one for its other
  work, and it is what keeps such a closure from leaking the scene that owns it.

#### Core, platform and canvas

- **`Widget::accepts_child_hit(child, point)`** — a parent can veto one child for
  one point, which is the per-point question `hit_transparent` (a per-node
  declaration) cannot ask.
- **`EventContext::dispatch_target()`** — the arena's own answer to who the press
  landed on, so a container need not guess it from a rectangle.
- **`EventContext::release_cursor()`** — withdraws a handler's cursor override so
  the node-declared one resolves again.
- **A pan claimant may carry its own drag.** A node that declares a `PanClaim`
  and also installs `on_drag` now competes as both: the pan wins at `pan_slop`,
  and a hold arms the node's own drag. `LongPressRole::DragHandle` declares that
  the hold inside a subtree belongs to that drag, and applies to a direct
  pointer only — a mouse enrols no pan member at all, so nothing about it
  changes.
- **Every pen sample carries the device's own time.** `PenPacket::device_time_ms`
  plus a shared `back_date` rule that places a drained batch on the tree's
  timeline, wrapped 32-bit counters and missing clocks included. Windows now
  drains `GetPointerPenInfoHistory`, so a digitizer running above the message
  rate delivers every sample with its own pressure and tilt rather than one per
  message.
- `AccessNodeBuilder::set_custom_actions` advertises `Action::CustomAction`
  itself, so a node's custom actions are reachable rather than decorative.
- A stroke carrying a `StrokeStyle` — dashed, dotted, or a custom cap or join —
  reaches the screen from every canvas stroke primitive, not only `stroke_path`.

#### Accessibility

- **`SceneMinimap` is operable.** Given an `on_click` it is focusable, publishes
  a `Role::Group` node, advertises `Click` and the four scroll actions, pans with
  the arrow keys and recentres on `Home` / `Enter` / `Space`. `access_readout`
  supplies the phrasing for where the viewport sits, as a `MinimapReadout`, so it
  can be localised.

#### Demos

- **`cargo run -p scene-ink`** — every pen sample through `ctx.coalesced()`, a
  `WetLayer` that repaints alone, and a dried stroke interleaved between two
  notes.
- **`cargo run -p scene-corkboard`** — beats are `SceneCard`s with real editors:
  drag the title strip to move one, drag its prose to select text, pan a beat
  off-screen and keep typing (the camera follows the caret), and "Fit to text"
  hands every beat's height to its words. Both panes carry a transform
  controller, and one "Snap to grid" toggle drives a single geometry constraint
  shared by both.

### Changed

#### Breaking changes

- **`PathItem::new(path)`** takes one argument and derives its own bounds. Drop
  the `local_bounds` you were passing; if you were widening it to make a hairline
  clickable, use `hit_stroke_width` instead.
- **`ItemFlags::NEGATIVE_Z_BEHIND_PARENT` is removed.** It was declared and
  documented but read by nothing, and `PaintKey` is flat, so it could not have
  been honoured without making the key hierarchical. Nothing observable changes;
  delete the reference.
- **`PointerSequence::has_deferred_grab()` is now `has_deferred_grab_for(id)`.**
  A deferred grab is a statement about the node it arms, not about the press:
  read sequence-wide it suppressed every descendant's touch long-press and
  context menu. Pass the node you are asking about.
- **`SceneItem::shape_contains` and `clone_shape_test` are gone**, replaced by
  `shape() -> ItemShape`. An item that overrode either overrides `shape()` now;
  the default returns the item's `local_bounds`, which is what an item that
  overrode neither already got.
- **`SceneItem::set_fill` / `set_stroke` return `AppearanceWrite<T>`** instead of
  `bool`, carrying the value they overwrote — the only place a journal can get it
  from. `AppearanceWrite::Refused` is the default, and is what an item with no
  such slot should keep returning.
- **`SceneItemA11yContext` publishes scene coordinates.** `screen_bounds`,
  `local_to_screen`, `advertised_bounds` and `bounds_space` are replaced by
  `scene_bounds` and `local_to_scene`; the camera is declared once as an
  AccessKit transform above the whole subtree. An item emitting its own
  sub-element geometry stops projecting through the view transform and publishes
  in scene space. `A11yBoundsSpace` is removed with them.
- **`item_change_signal` carries a `SceneChange`** — the change plus its
  transaction envelope — rather than a bare `ItemChange`. Observers read
  `notification.change`.
- **`ItemChange` is no longer `Copy` or `PartialEq`** (it carries owned values
  now) and gains `PlacementChanged`, `ItemReplaced`, `HandlersChanged`,
  `MeasuredSizeChanged` and `SizePolicyChanged`. `TransformChanged`,
  `PayloadChanged` and `AppearanceChanged` carry both sides of the value they
  replaced.
- **`Path::commands` is a method.** Read with `commands()`, append with `push`,
  build from a vector with `Path::from_commands`. The field backs a rolling
  content stamp that a public `Vec` could not be kept in step with.
- **`PointerSample::coalesced` is a `Vec<CoalescedSample>`**, not a tuple — each
  batched position keeps its own axes, which the tuple dropped.
- **`PenPacket::time: EventTime` is replaced by `device_time_ms: Option<u32>`**,
  the device's own counter rather than a stamp with an unknown epoch, and
  `ToolEvent::Frame` carries `time_ms`. A backend reports what the device said;
  `back_date` places the batch on the tree's timeline.
- **`#[non_exhaustive]` on the types the crate hands *to* consumer code**, so a
  new field is not a source break next time: `ItemChange`, `SceneLayer`,
  `MagnetVisualState`, `MagnetRef`, `MagnetConnection`, `MagnetSnap`,
  `MagnetMarker`, `MagnetFeedback`, `SceneItemPaintContext` and
  `SceneItemA11yContext`. A `match` gains a `_` arm; a struct literal becomes the
  type's `new` constructor, which every one of them now has, with its fields
  still public.
- **`WidgetPlacement` gained a `dormant` field and is now `#[non_exhaustive]`.**
  A `place_children` implementation reads and writes the slice it is handed and
  is unaffected. What breaks is a struct literal — `WidgetPlacement { id, origin,
  size }` — which becomes `WidgetPlacement::new(id, origin, size)`. The field
  arrives pre-set to the child's current state, so a parent that ignores it
  changes nothing; it is read only for a parent whose `culls_children` returns
  `true`.
- **`SceneCard` has one method per slot.** `header_id`, `header_boxed`,
  `header_trailing_id`, `header_trailing_boxed`, `body_id` and `body_boxed` are
  gone; `header`, `header_trailing` and `body` each take a widget, a
  `Box<dyn Widget>` or a `WidgetId`. Drop the suffix — `.body_id(id)` becomes
  `.body(id)`. This follows the slot-twin purge the widget catalog went through
  in 0.11.0, so a card addresses its slots the way every other container does,
  and last call wins where before an id set after a widget left both stored.

#### Performance

- **A pan costs the viewport, not the model.** One pan sample over a scene with a
  50 000-item **lightweight** off-screen tail went from **16 ms to 1.8 µs** —
  what a pan over an *empty* scene costs. The two hit snapshots are pure
  functions of the model, so they are built once and patched per item from the
  change stream instead of being rebuilt on every sample.
  (`crates/teksilo-scene/tests/pan_scaling_probe.rs`.)
  A pan over off-screen **heavyweight cards** is cheaper than it was but is not
  flat: the cards are parked rather than laid out, and what remains is the
  framework's own walk over their arena nodes.
  (`crates/teksilo-scene/tests/heavyweight_retention_probe.rs` prints both.)
- **Off-screen cards park.** At 50 000 of them the published accessibility node
  count and the Tab-stop count equal the on-screen counts exactly, and the
  accessibility walk no longer grows with the tail. A card carrying focus or a
  live pointer is pinned wherever the camera goes.
  (`crates/teksilo-scene/tests/heavyweight_retention_probe.rs`.)
- **Moving one item costs the moved subtree, not the scene.**
  `Scene::set_local_pos` walks a kept adjacency list instead of rebuilding a
  scene-wide parent map on every move.
  (`crates/teksilo-scene/tests/mutation_scaling_probe.rs`.)
- **A hover no longer costs the selection.** `Scene::selection_roots` is linear
  rather than quadratic in the number of selected items, and the transform
  controller resolves it once per hover instead of thirteen times per pointer
  move. With the whole of a 5 000-item scene selected, one `selection_roots`
  call went from 177 ms to a figure that no longer grows with the selection, and
  a drag sample in a scene with no constraint installed no longer pays for the
  selection at all.
  (`crates/teksilo-scene/tests/selection_roots_scaling_probe.rs`,
  `transform_scaling_probe.rs` print the tables.)
- **A growing wet stroke is no longer quadratic.** The renderer's path-mask cache
  keys on a rolling content stamp, so a cache hit does not scale with the path's
  length. (`crates/teksilo-render/tests/wet_stroke_cost.rs`.)

#### Scene

- **An `item_change_signal` observer may read and write the scene.** Changes are
  queued and drained after the mutation's borrow drops — the `teksilo-data`
  mutate-then-notify discipline — so the snap-to-grid pattern the docs describe
  is implementable at last. An observer that panics mid-flush costs that
  observer's delivery and nothing else. A `CascadeBudget` bounds one drain's
  observer-generated deliveries (100 000 by default, flat, a knob on
  `SceneModel::set_cascade_budget`), and its diagnostic names the subject that
  piled up.
- **`SceneListAdapter` keeps each row's `ItemId`.** A row whose content changed,
  and every row an insert or a removal shifted, keeps the id it had — so
  selection, magnets and accessibility parenting survive a data change instead of
  being retired with it. Each source change is one transaction.
- `ItemChange::VisibilityChanged` is emitted by **every** door that flips
  `IS_VISIBLE`, not only `set_flag`, and is a derived notification rather than an
  edit. Hiding a card is one recorded edit and two notifications whichever door
  it went through; it used to be two edits through one and one through the other.
- `Scene::set_z` ignores a write only when the entry already holds that exact
  value. Its old `f32::EPSILON` test never fired at 1e6 and swallowed millions of
  distinct floats near zero — including the midpoints `z_between` hands out, so a
  caller was told there was room and then got a silent no-op.
- A rotation applied by `apply_transform_delta` that also moves the item now
  emits `TransformChanged` as well as `LocalPosChanged`; `set_transform` ignores
  a write that changes nothing.
- `ItemChange::HandlersChanged` carries the handler sets it replaced.
  `handlers_mut` cannot know what the caller does with the `&mut` it hands out,
  so it announces without recording.
- A geometry constraint returning `Adjust` with a frame that cannot be applied —
  non-finite, or a negative extent — is refused rather than stored, and a debug
  build panics naming the frame. A `NaN` frame used to be kept verbatim, which
  removed the item from hit-testing, from the marquee and from every spatial
  query for good, with nothing raised to say so.
- `SceneModel::constrain_move` / `constrain_frame` called inside an open write
  scope panic naming the rule instead of reporting `RefCell already mutably
  borrowed`.
- **An `Over` item occludes a card only if it would act on a press.** A
  decorative halo over an embedded note takes nothing and focus stays in the
  note; a hover affordance is not a press claim, and neither is accepting a drop.
- **A marquee no longer takes screen-pinned items.** `commit_marquee` runs
  through `Scene::items_in_region`, which answers in scene coordinates, and a
  pinned item does not live there — it holds a fixed place in the viewport, so
  the scene rectangle a rubber band describes says nothing about whether the
  pointer crossed it. Dragging a band across the page therefore leaves a pinned
  badge alone where it used to select it. Selecting one deliberately still works
  by click. There is no screen-space region query yet; the deferral is recorded
  at the query's own site.
- **`SceneView::retention_margin(px)`** sets how far outside the viewport a
  heavyweight card stays mounted — the band that keeps a fling from mounting and
  unmounting cards under the finger. Default 96 screen px; read it back with
  `current_retention_margin`.

#### Platform

- `PlatformWindow::reconfigure_surface` answers `bool` rather than `()`:
  `false` means the display server is gone and the caller should wind down
  instead of asking for another frame, which would return to the same place.
- `FrameOutcome` gains `DisplayLost`, distinct from `Error` and
  `NeedsReconfigure` because it is terminal: reconfiguring or redrawing after
  it spins the loop.


### Fixed

#### Scene

- **A `SceneView` with selection or magnetism switched on can be panned with a
  finger.** The view's own drag was enrolled in a way that was never resolved, so
  its recogniser latched at the mouse slop and the pan was never evaluated.
- **A won pan no longer fires the claimant's own `on_tap`** — panning a list with
  a finger used to tap a row on the way past.
- **A revoked drag no longer leaves the item displaced.** The scene had no
  `PointerCancel` arm at all, so a cancelled touch or a lost capture left the
  item wherever the last sample put it.
- **Leaving a `SceneView` clears what leaving it should clear.** Its
  `PointerLeave` arm had never run, so an item stayed hovered for ever, the
  tooltip stayed armed, and the cursor stayed on `Grab` with the pointer outside
  the view.
- **Two `ItemFlags` do what their documentation says.** An item without
  `IS_VISIBLE` is no longer clickable or draggable, and one without `IS_ENABLED`
  no longer eats a click.
- **Paint order and hit order agree.** Equal-`z` ties were resolved to the
  bottom-most item, exactly inverting paint, and the scene's two pickers were
  wired to opposite halves of the dispatch pipeline — so a tap beat every card
  and a drag lost to every card.
- **A card's published rectangle tracks the camera.** A heavyweight item's
  accessibility bounds were its arena rectangle in scene coordinates while a
  lightweight item's were projected to the screen, so the two tiers disagreed and
  a pan, zoom or rotation moved neither. Both are published in scene space now,
  under one declared camera transform, and an accessibility hit-test at the
  painted position finds the card.
- **A selection change no pointer made** — "select all", a search result, or the
  other pane of a shared `SceneSelection` — reaches the published accessibility
  tree. Both panes kept describing the previous selection, at its previous
  position.
- **An item's height can be changed from assistive technology.** `Increment` on a
  "Resize top" or "Resize bottom" slider reported the action handled, announced
  an unchanged number and moved nothing.
- **`Esc` cancels a transform the pointer started**, not only one begun from the
  keyboard.
- **A revoked contact ends the gesture through the cancel path**: `on_end` fires
  with `TransformOutcome::Cancelled` and the edge auto-pan stops. The pan used to
  keep tweening for up to thirty seconds with no input, and the hook an app tears
  its overlay down on never fired.
- `TransformConfig::min_size` floors only the axes the dragged handle drives.
  Dragging the bottom edge of a 2 × 100 hairline used to widen it to 4.
- A geometry constraint that accepts a change leaves a magnetised drag alone on a
  **rotated** item; the comparison deciding whether the rule had overruled the
  magnet was exact across a rotation round-trip that is not bit-exact.
- A banded region — a lasso drawn as a stroke — is answered in the frame where
  its band is round, so an anisotropic scale no longer lets a containment query
  pick an item the matching shape query then rejects. A zero-length segment, and
  an open polyline's phantom closing chord, are both handled.

#### The minimap

- **It stays inside its own frame.** Zooming in projected the viewport rectangle
  outside the widget, and nothing clipped the result, so the minimap painted over
  its neighbours — a caller-supplied border by half its own width, unclamped. The
  projection now runs through the union of content and viewport, and the widget
  clips its own paint.
- Its content extent is computed in one place; paint and click used to carry
  separate copies of the same formula.

#### Rendering and canvas

- **A dashed or dotted stroke reaches the screen.** `stroke_rect`,
  `stroke_rounded_rect`, `stroke_circle`, `stroke_ellipse` and `draw_line` all
  accepted a `StrokeStyle` and dropped it, along with `line_cap` and `line_join`.
  A styled stroke now routes to the tier that carries the pattern, and a solid
  one keeps its cheaper tier.
- **The renderer no longer paints what hit-testing cannot see.** A path opening
  with an arc was rasterised with an injected `MoveTo` at the bitmap origin,
  drawing a long spoke from there to the shape — visibly painted, and a click
  inside it hit nothing. The atlas opens each implicit subpath where the
  flattener opens it.
- `Path::transformed` and `Path::flatten` agree about where a subpath begins.
  They did not for an arc following a `Close`, so rotating a two-loop lasso
  changed what it selected.

#### Input

- **Pen samples are spaced by the device's own clock.** Both pen backends stamped
  zero and the translator then stamped one instant across a whole drained batch,
  so velocity, smoothing and prediction were all computed from zero spacing. On
  Windows the batch was also genuinely one packet per message — the history
  buffer was never drained.
- **`PointerSample::coalesced` reaches a handler.** It was populated and then
  discarded, with no accessor and two constructors writing it out empty, so a
  tool written the obvious way drew at frame rate on a 200–360 Hz digitizer.

#### Platform

- **A compositor that exits no longer takes the application down as a crash.**
  When the display server goes away, the window surface stops answering for the
  adapter it was matched against, and the next `Surface::configure` failed
  inside wgpu's default error handler, which panics. What the user saw was
  `wgpu error: Validation Error / In Surface::configure / Surface does not
  support the adapter's queue family`, and what that reads like is a GPU
  mismatch. It is not one: `request_adapter` filters candidates on the very
  query that fails there, so the adapter had answered yes to the same question
  moments earlier. The message cost a real investigation, and a bug report
  aimed at the renderer for a compositor crash.
  Every `Surface::configure` now runs inside an error scope, so the failure is
  returned rather than thrown. A surface with no formats left for the adapter
  it was matched against is reported as a lost display server, in those words;
  anything else keeps wgpu's own message, so a genuine mistake is not
  relabelled as a dead compositor.
- The same event reaching winit first is no longer a panic either. Both Linux
  backends report a failed dispatch or flush as `ExitFailure(errno)`, and
  `run` treated every error alike. A lost display connection now exits
  cleanly with one line naming the cause; `NotSupported`, `Os` and
  `RecreationAttempt` stay fatal, since those are genuine startup faults where
  a backtrace is the useful answer.
- **Opening a window no longer kills a GNOME session on a machine with no
  touchscreen.** The Wayland drag-and-drop backend asked the seat for its
  pointer and its touch as soon as a window attached, on the reasoning that a
  seat lacking the capability would hand back a proxy that never emits. The
  protocol says otherwise: `wl_seat::get_touch` without the touch capability is
  a `missing_capability` error, and the client is the one at fault. Mutter
  (GNOME 50) does not answer with that error — it serves the request out of a
  `MetaWaylandTouch` whose list head is still all-zero, because the `wl_list`
  is initialised only when a touch device appears, and writes through it.
  gnome-shell takes SIGSEGV, and since the compositor *is* the session, every
  window on the desktop dies with it, a second or two after the app opened
  one. KWin is unaffected, which is what made it read as a compositor bug
  rather than ours. Both objects are now bound from the `wl_seat::capabilities`
  event instead, and released when a capability is withdrawn — the press
  serials `start_drag` needs arrive on the same terms as before, since a seat
  that can start a drag is by definition one that announced the capability.
  (This is the cause of the lost display server the two entries above learned
  to survive.)


### Known limitations

- **An assistive-technology probe and the pointer still disagree over an
  *interactive* scene overlay.** `accesskit_consumer` resolves a hit by walking
  a node's children in reverse, and the scene emits its children in band order,
  so the heavyweight tier wins an explore-by-touch probe whatever band the
  overlay is in and whatever it claims. The press-claiming rule below fixes the
  *pointer* answer, not this one. Closing it means reordering an AccessKit child
  list, which is also the reading order — an accessibility-tree decision rather
  than a hit-test one. Documented in `docs/teksilo-scene-a11y.md` and pinned by
  `what_the_press_claiming_rule_does_and_does_not_reconcile`, so it cannot drift
  silently.


## [0.11.0] - 2026-09-16

The `teksu!` DSL reaches the code applications are actually made of: a call to
your own `fn row(..) -> impl Widget` is a child, where before only a stock
widget was. Alongside it the container API loses its twin methods, so a slot has
one name and that name takes a `WidgetId` or a widget.

Underneath, the GPU floor drops to what the renderer actually needs. A machine
with no Vulkan driver could not open a window at all; it now falls back to
OpenGL, which is what an older GPU has.

### Added

#### teksu

- A lowercase identifier that continues into a call, a method chain or an index
  at body position is a child: `VStack { my_row(x) }` and
  `VStack { row(1).spacing(4.0) }` compile. A lowercase identifier standing
  alone is still the argument-free property.
- A keyword-rooted head is a child too: `self.row(x)`, `Self::header()`,
  `crate::ui::header()`, `super::row()`.
- `#{ expr }` carries a widget value as well as a `WidgetId`, which is how a
  Rust struct literal is passed at body position: `#{ Card { title: t } }`.

#### Widgets

- `on_change` on `Checkbox`, `Toggle`, `RadioButton` and `Slider`, taking the
  value the activation produced and an `EventContext`, so flipping one can send an intent, set the
  theme or open a window — things a bare `Signal` write cannot do, because an
  observer receives only `&T`. They fire for the pointer, for `Space`, for an
  assistive-technology `Click`, and, for a checkbox inside a data-view row, for
  `Space` on that row. They do **not** fire for programmatic writes to the bound
  signal: there is no event in flight to carry, and the signal remains the
  source of truth. A tristate checkbox reports a `bool` too, since activation
  cycles `Checked` ↔ `Unchecked` only. `RadioButton` reports only a real change,
  so re-activating the selected button is silent. `Slider` reports every value a
  drag produces, but not a write that changes nothing (a drag past the end, a
  snap onto the grid point already held); it has no commit-on-release callback,
  so once-per-interaction work still belongs on the signal.
- `StandardListItem::on_checkbox_toggle` and the `StandardTreeItem` forwarder,
  which make the embedded checkbox's `on_change` reachable — the canonical row
  builds its own checkbox, so it was the one place the callback could not be
  installed. To *read* check state, `CheckedModel` remains the answer: it is the
  source of truth and it survives row recycling, which a per-row callback does
  not.
- `child_opt` on every container that has `child`, 38 of them, up from 7. A
  bare `teksu!` `if` now works inside a single-child wrapper, not only inside a
  stack.
- 45 accumulator builders gained the plural twin that a `for` loop needs:
  `tabs`, `static_tabs`, `panes`, `items`, `actions`, `lines`, `rails`,
  `docks`, `radios`, `full_width_rows`, `add_children` and others.

#### Core

- **Behaviour change.** The row-activation marker a widget publishes with
  `BuildContext::set_keyboard_toggle`, and the fallback passed to
  `EventContext::row_space_activate`, are now `Rc<dyn Fn(&mut EventContext)>`
  rather than `Rc<dyn Fn()>`. `Space` on a data view's focused row therefore
  runs with a context, which is what lets a row checkbox fire `on_change` on
  that path instead of only under the pointer.
- `Box<W>` implements `Widget` for any `W: Widget + ?Sized`, so a boxed widget
  goes wherever a widget goes and adds no arena node.
- `HandlerSet::merge_under` composes two handler sets, the later declaration
  winning.

#### Documentation

- The `teksu!` reference leads with the real widget catalog: worked examples for
  `ListView`, `TreeView`, `TableView`, `TabWidget`, `FormLayout`, `MenuList`,
  `Toolbar`, `Switcher` and `DockingLayout`, and a section listing only what
  genuinely does not work, with the compiler's own text.
- The spec gains a **Why there is no v4** section: what the DSL was measured to
  cost, the four charges against it that measurement did not support, the three
  silent-wrong-program bugs and the one grammar rule that did stand, and the two
  exits that stay available if the question reopens. It replaces the standalone
  decision note, which is removed.
- The binding trap is written down in both documents: binding names are one flat
  namespace per block, so two bindings sharing a name alias, both attach sites
  resolving to the later widget while the earlier one is built and attached
  nowhere.
- A root `NOTICE` file records what the theme presets derive from and on what
  terms: the WinUI theme-resource values under Microsoft's MIT licence, the
  Material 3 baseline tokens from documentation Google publishes under CC-BY-4.0,
  the macOS preset's mix of published and measured numbers, and every bundled
  font with its licence, its copyright line, and whether it is embedded by
  default.
- The trademark policy gains a **Third-party trademarks** section: it names the
  owners of macOS, Fluent, Material Design and Int UI, states that Teksilo is
  neither affiliated with nor endorsed by any of them, and separates the
  `fluent` theme preset from Project Fluent, the unrelated localization system
  behind Teksilo's translations.
- The two bundled-font license files are corrected. `roboto-LICENSE.txt` carried
  a summary of Apache-2.0 -- four of its nine clauses, paraphrased, with the
  redistribution conditions collapsed to one line -- where section 4(a) requires
  a copy; it now carries the complete text. `noto-LICENSE.txt` named one project
  and one year for two faces; it now carries the copyright line each font's own
  name table declares, `notofonts/arabic` 2022 and `notofonts/hebrew` 2024.

### Changed

- CI runs `cargo teksilo-fmt --check` over `crates` and `examples`.
- `FormLayout::lines` takes `impl IntoTeksiChild` in both columns; the field
  column used to require `impl Widget`, so a loop holding ids could not use it.
- `teksu-language-spec-v3.md` is the design rationale and names
  `teksu-macro-reference.md` normative for behaviour; fourteen divergences from
  the implementation are corrected, and appendices A.2, A.3, A.4 and A.6 are
  marked superseded where they describe an API that has since been removed.

### Removed

**Behaviour change, breaking.**

- `StandardTreeItem::on_toggle` / `on_toggle_rc` are renamed
  `on_chevron_toggle` / `on_chevron_toggle_rc`. They are the expand / collapse
  control, and the name became ambiguous the moment a row gained
  `on_checkbox_toggle`.

- `add_child`, `child_id`, `child_boxed` and every `*_id` slot twin, 80 methods.
  Call the slot by its own name instead: `.child(id)`, `.content(id)`,
  `.header(id)`, `.pane(id)`. Every widget-accepting slot method takes
  `impl IntoTeksiChild`, which is implemented for `WidgetId` and for every
  `Widget`. Not affected: `shortcut_id`, `static_tab_with_id`, the alternate
  constructors (`from_id`, `new_id`, `around_id`, `custom_id`,
  `with_child_id`), and `Breadcrumb::item_id`.
- `WidgetBuilder::dim_when_inactive` and `dim_when_inactive_default`. Wrap
  instead: `DimWhenInactive::new().factor(f).child(w)`.
- `Checkbox::labels_hidden(bool)` is now `Checkbox::labelled_externally()`, the
  name and shape `Toggle` already used for the same thing: the control's
  accessible name comes from an ancestor, so it renders no label of its own.
- `FormLayout::line_ids` no longer adds one row from two ids; it takes an
  iterator of `(label_id, field_id)` pairs and adds a row per pair. The
  single-row form is gone because `line` takes `impl IntoTeksiChild` and accepts
  a `WidgetId` directly.

### Fixed

#### Platform

- **Teksilo opens a window on a machine with no Vulkan driver.** OpenGL is the
  only backend such a machine has left — an older GPU, a VM whose guest driver
  stops at GL — and it was never handed the platform's display connection, so it
  could render offscreen but never present to a window. Startup died before the
  first frame with `incompatible_surface_backends: GL`. Confirmed fixed on both
  Wayland and X11 with the Vulkan driver removed.
- Adapter selection is a search rather than a single request. An adapter that
  enumerates but cannot open a device no longer ends the process, and an
  explicit software fallback is tried before giving up — the resilience the
  offscreen test device already had, and the window path did not.
- wgpu's own environment variables take effect: `WGPU_BACKEND`,
  `WGPU_POWER_PREF` and the rest were silently ignored, leaving no way to move
  off a backend whose driver is the problem.
- The remaining "no GPU" failure names the backends tried, the errors each gave,
  and what to install, in place of a `Debug`-printed wgpu struct.

#### Rendering

- Neither atlas asks for a texture the device cannot allocate. Both grow toward
  a 4096-pixel ceiling that is this renderer's own, not a fact about the
  hardware, and a downlevel device can sit below it; the path atlas now caps its
  growth to what the device reports, and a glyph atlas that arrives oversized is
  skipped rather than failing the frame.

#### Core

- **Behaviour change.** A builder method with no inherent twin on
  `WidgetWithHandlers` wrapped an already-wrapped widget, and only the outer
  handler set reached the node, so `.on_tap(cb).clips_children_on(true)` never
  fired. Handler sets at any depth now arrive.
- Chaining past `dim_when_inactive` retargeted the rest of the chain at the
  wrapper, so `VStack::new().dim_when_inactive(0.7).child(a).child(b)` built
  `DimWhenInactive > b` and lost the stack and `a`. The method is gone;
  `teksilo-teksu-guard` fails the build if a `WidgetBuilder` method returns a
  foreign wrapper again.
- **ArrowLeft reaches a text editor again when a second one is mounted beside
  it.** The dispatch root reads the inline-start arrow as "back toward the
  parent overlay" once two or more non-host overlays are stacked, and it counted
  every band alike. Each mounted `RichTextEditor` keeps one full-viewport
  affordance host in the `TextAffordance` band for its selection handles, so two
  editors on one page — a prose column and the synopsis next to it — read as a
  submenu over its parent menu: the key tore down an affordance host and
  returned, and no editor in that window saw an ArrowLeft for as long as both
  were up. The count now considers `OverlayBand::Standard` overlays only, the
  same line `OverlayBand::dismissed_by_outside_press` already draws for presses.
  A submenu over a mounted affordance still closes on the back key.

#### teksu

- `teksilo-fmt` re-indented a multi-line expression child by the block's own
  indent on every run, walking a multi-line argument list further right each
  time.


## [0.10.0] - 2026-09-14

One strand above all: the input model is a pointer model. A touchscreen, a pen
and a trackpad reach the widget tree as real pointers, a density knob resizes
every target with a 24 dp conformance floor at each density, and a mouse behaves
exactly as it always has. Around it: touch and a stylus in the automation
bridge, a target-size gate over every shipped preset, a previewer that exports
at a chosen density, every SVG icon drawn pixel-exact, and a window that opens
on GLES-3.1 class hardware. The rich text editor takes text-document 1.12.2,
so a sentence cut at a paragraph's end is the sentence and nothing more.
Breaking, pre-1.0: the pointer-event variants gained fields, two positions were
renamed, `WebViewHandle` gained a required method and `MemoryShared` is
non-exhaustive;
[docs/porting-widgets-to-the-pointer-model.md](docs/porting-widgets-to-the-pointer-model.md)
is the contract for a widget crossing over.

### Added

#### Touch, pen and density

The framework's input model was a mouse: one pointer, always hovering, always
precise, always present. It is now a pointer model, and a mouse behaves exactly as
it always has.

- **Touch input, end to end.** A touchscreen's contacts reach widgets as real
  pointers with their own identities, and a finger scrolls, selects, reorders,
  edits text, pinches, drags to and from the OS, and reaches a 24 dp target. Each
  contact gets a fresh identity per press, so an OS that reuses slot numbers cannot
  make two gestures look like one, and up to a documented cap of simultaneous
  contacts are tracked at once.
- **Pen and stylus.** Pressure, tilt, barrel rotation, the eraser end, the barrel
  button, and proximity as a first-class state — a stylus hovers before it touches.
  Wayland through `zwp_tablet_v2`, Windows through a `WM_POINTER*` window subclass;
  no winit upgrade required.
- **Trackpad gestures.** Pinch, rotate and two-finger scroll reach the widget tree.
- **`TargetDensity` — Compact, Comfortable and Touch.** One knob resizes every
  interactive target, gap and padding in the application: 24 / 32 / 44 dp targets,
  6 / 10 / 16 dp grab handles, spacing ×1.00 / 1.15 / 1.30. Compact is the default
  and is today's layout unchanged. Set it with `Theme::with_density` or
  `WidgetTree::set_input_density`; the shipped Material 3, Fluent and macOS presets
  project their own dimensions onto the ladder rather than inheriting Teksilo's.
- **A 24 dp conformance floor at every density, never scaled** — WCAG 2.2 SC 2.5.8
  (level AA). A build-breaking test measures every named widget fixture against it
  at all three densities.
- **Three hit mechanisms with disjoint jobs**, so a small control is reachable
  without being redrawn: `Widget::hit_outset` widens a target for one pointer kind
  only, `Widget::target_regions` lets a self-painting widget say where its parts
  are, and a miss-only slop pass re-attributes a near miss for a coarse pointer.
  None of them moves a painted pixel.
- **Kinetic scrolling.** A fling coasts and settles on the platform's own curve —
  Android's `OverScroller` or iOS's bouncing simulation, chosen per host by default
  — with rubber-band overscroll available per surface. Nine scrollable surfaces
  adopt it from one implementation.
- **Touch text editing** in every editing surface: the caret lands on the release,
  a hold selects the word under the finger, two draggable handles adjust the range,
  a magnifier shows the text under the handle, and a selection toolbar offers the
  clipboard. `RichTextEditor`, `CodeEditor`, `PlainTextEditor`, `LogView`,
  `TextInput`, `PasswordField`, `SearchField`, `SpinBox` and the date/time family.
- **A hold is a route.** Where a widget installs no long-press handler of its own,
  the tree resolves a hold to the node's context menu, else its tooltip, else
  nothing — so a finger reaches both affordances that were previously mouse-only.
  `LongPressRole` overrides the choice per subtree.
- **`touch_action` and `pan_claim` node declarations**, the CSS `touch-action`
  model: a subtree can forbid panning or pinching over itself, and a scrollable
  declares which axes it claims. A press freezes the effective value, so nothing
  a widget does mid-gesture can change what that gesture was allowed to become.
- **A runtime kill switch.** With `InputTokens::touch_enabled` off, the platform
  translator drops touch input and the router installs no touch-only recognizers —
  a mouse-only fallback with no rebuild of the binary.
- **Input tracing.** `TEKSILO_TRACE_INPUT=samples|gestures|all` prints every
  sample, every arbitration decision and every cancellation, guarded so that a
  normal run formats nothing.
- **`examples/touch_playground`** — a live pointer inspector (identity, kind,
  primary flag, pressure, tilt, twist, contact patch, speed, the frozen touch
  action, the press and the capture), five arbitration scenarios each naming which
  contender won the press, a density toggle, an editable kinetic-constants panel,
  and a touch-text surface.
- **A Touch tab in `examples/widget_catalog`**, and `--density compact|comfortable|touch`
  on the catalog itself.
- **[docs/touch-verification.md](docs/touch-verification.md)** — the hardware
  procedure, and [its sign-off sheet](docs/touch-verification-signoff.md).

#### Automation

- **An agent can drive touch, a stylus and two contacts.** New operations:
  a whole multi-touch sequence in one call (reporting the arbitration after every
  step), a two-finger pinch, a fling described in simulated time, a long press
  held for the active profile's own threshold, a pointer cancelled the way the
  system cancels one, a query of every live pointer with its capture and
  arbitration state, and a density switch. `inject_pointer`, `inject_key` and
  `type_text` take a `command` modifier beside `ctrl`, because a chord declared
  `Ctrl+S` resolves to ⌘S on macOS.

#### Accessibility

- **The target-size gate measures every shipped preset**, not the default theme
  alone: Int UI, macOS, Fluent and Material 3, each at all three densities, with
  light and dark compared for identical geometry. The fixtures moved into a
  crate the theme crates can reach, so a preset is audited by the same 68
  fixtures the default theme is.

#### Previewer

- **`--export-docs` renders at a chosen density**: `--density=compact,touch`
  writes `docs/widgets/img/<slug>-touch.png` beside the canonical image, and a
  catalog page grows a `## Density` section when one exists. Compact stays
  canonical and keeps every existing filename, so nothing committed moves.
- `teksilo_preview::PreviewPass` — the density a preview renders at, and the
  image-naming rule that follows from it.

#### Documentation

- **`docs/porting-widgets-to-the-pointer-model.md`** — the contract for moving a
  widget onto the pointer model, as numbered clauses, each stating the rule, how
  to comply, and what checks it.
- Documented constants are asserted against the pages that document them. The
  density ladder, all three gesture profiles and the kinetic constants are read
  back from their own tables by a test, so a number lives in one place.

### Changed

- `text-document` 1.12.2 and `text-typeset` 1.11.1.

#### Core

**The pointer-model behaviour changes.** Each is a token or a knob an application
can override, and none of them changes what a mouse does.

- **A mouse drag never pans.** Dragging the content of a scrollable surface
  scrolls it only for a touch or a stylus; a mouse scrolls with its wheel, exactly
  as before. Widen it per surface with `ScrollHandlingOptions::pan_devices`.
- **A touch or pen drag of an *item* waits for a long press.** Reordering a list
  row, a grid tile, a tab or a table column with a finger means holding it first,
  because the surface underneath has first refusal on a direct pointer's press. A
  mouse still drags from the first few pixels. `DragActivation` on the node decides;
  `Auto` is the default and resolves per pointer kind.
- **A touch or pen press commits on the release.** Selection, activation and caret
  placement happen when the contact lifts, not when it lands — so a press that
  slides off its target commits nothing. A mouse commits on the press, unchanged.
- **A press outside an overlay dismisses it on the release, and the dismissing
  press does not reach what is under it.** Dismissing a menu and activating the
  control beneath it are now two presses, on every pointer kind.
- **`on_hover` never fires for a touch contact,** and neither do `hover_within`
  and the hovered signals. A contact does not hover — that is what a contact is —
  so an affordance revealed only on hover is unreachable with a finger.
  `InputTokens::reveal` promotes those affordances to always-visible at the Touch
  density, and the tree's hold route reaches a tooltip regardless.
- **A pen in proximity hovers, and hover belongs to one pointer.** On a machine
  with both a mouse and a stylus, each one's hover follows its own device instead
  of a single shared "hovered" notion.
- **`advance_time` ticks gesture recognizers.** A test that advances the virtual
  clock now sees a long press ripen, a fling coast and a hold dispatch; the clock
  is one axis for animation, gestures and kinetics rather than three.
- **`WidgetEvent::PointerDown`, `PointerUp`, `PointerMove`, `PointerEnter` and
  `PointerLeave` now carry `pointer: PointerInfo`**, so a handler can tell a
  finger from a stylus from a mouse without reaching for the context.
  `PointerEnter` and `PointerLeave` become struct variants; a pattern that named
  them bare now needs `{ .. }`.
- **`PointerMove` also carries `modifiers: Modifiers`.** A drag reads Shift and
  Ctrl from the move rather than from the press, so a modifier pressed mid-drag
  reaches the widget.
- New constructors keep a mouse-describing call site to one line and default the
  pointer to `PointerInfo::mouse` at the epoch: `WidgetEvent::pointer_move_with`,
  `pointer_enter`, `pointer_leave`, beside the existing `pointer_down`,
  `pointer_up`, `pointer_move`.
- **`WidgetEvent::Scroll::position` and `PointerCancel::position` are renamed
  `window_position`.** Both stay in window-logical coordinates — the router
  routes by the first, and the kinetic tracker behind a pan follows the pointer
  rather than the widget — and they are the only positional fields a handler
  receives that are not localised to it. The frame is now in the name, so a
  reader that needs content coordinates is told to convert at every use.
- **`GestureEvent::PinchChanged` carries deltas, and says so.** `scale` is the
  factor since the *previous* sample and `rotation` the twist since the previous
  sample, in radians; fold each in rather than assigning it.
- **A drag handler is told which device carries the drag at every stage**,
  including the per-layout tick. Those previously reported the mouse, so a finger
  never got the wider auto-scroll band.
- **A coarse pointer's drag preview is placed clear of the contact patch**; a
  mouse's is unchanged.
- **The widget under an inbound OS drag revises the OS accept state**, so the
  cursor no longer promises a drop the target refuses. An OS drag aborted over a
  second window of the same application tears that window's session down, and a
  drag exported from a finger on Wayland uses that finger's press serial.
- **`WindowOps::begin_os_drag` and `ExternalDndGuard::begin_drag` take the
  device's `PointerKind`**, and both gain `set_drop_accepted`.
  `ExternalDragEvent` gains a `Cancelled` variant.
- **`TouchSelection::on_long_press` takes a `pointer: PointerInfo`.** A hold is
  recognised by a timer, so the context it is dispatched under had no device to
  report; the holding contact's identity is now an argument.
- **`WebViewHandle::set_input_passthrough` is a new required trait method**, for
  out-of-tree backends. `WebViewEvent::EngineFocusChanged` is new.
- **`MemoryShared` is `#[non_exhaustive]`** and gained four fields.
- `InspectorState::toggle()` is public. New:
  `teksilo_widgets::drop_target::{band_depth, region_at_floored, region_rect_floored}`,
  `styles::recipe_menu_item_style::menu_item_height`.

#### Widgets

- **Nine surfaces pan under a finger** from one implementation: `ScrollArea`, the
  five data views and the three text surfaces, plus `Terminal` and `SceneView`,
  which claim their own axes.
- **The window chrome answers a finger.** A resize strip stays 6 dp of paint and
  reaches the density's target size for a coarse pointer; a hold on the title bar
  asks the OS for its window menu where the platform has one.
- **A `SplitButton` chevron takes a direct pointer's press up to the conformance
  floor**, borrowing from the action half; a mouse's boundary stays where it is
  painted.
- **A `TableView` header cell's filter zone is the density's target size**, and
  the cell reports its three parts through `Widget::target_regions`.
- **A `DropTarget`'s edge zones — and a docking pane's five — are floored per
  axis and capped at a third of the extent.** Not pointer-kind-gated: the acting
  zone and the painted one must be one rectangle.
- **List and tree row minimum heights, combo-box dropdown rows, calendar
  navigation arrows, menu rows and code-editor completion rows follow the
  density ladder.**
- **A finger's tap on a `ToolBox` header or a `RadioTile` leaves it untinted**
  rather than resting hovered.
- **A toast pauses on a press-and-hold and dismisses on a horizontal swipe** for a
  coarse pointer, because hover-to-pause is unreachable with a finger.
- **Every reorder a drag can do, a keyboard and a menu can do too** — WCAG 2.5.7.
- **`WebView` in the default `Native` input mode** answers a press itself and
  revokes the pointer's interaction, declares no touch default over its rectangle,
  and opts out of hit widening; `Transparent` asks the engine to stop taking
  input. Its subview is mirrored at the intersection with every clipping ancestor,
  hidden when out of view, and stood down while an interactive overlay covers it.
  Engine focus moves the toolkit's focus onto the frame.
- **The debug inspector opens from `InspectorState::toggle()` or a corner-grip
  hold**, its pressed rows take the density's target size, and it has a Pointers
  tab listing every pointer declaration in the application's tree.
- **The widget previewer takes `--density`, switches it live, and its canvas zoom
  works** (pinch and Ctrl-wheel).

#### Terminal

- **A finger pans the scrollback with a kinetic hand-off**, quantised to lines so
  a sub-line sample is banked rather than dropped. Double- and triple-tap select
  the word and the line, a hold opens the terminal's own menu, and selection
  handles snap to cell boundaries.
- **A finger is never reported to the child program as a mouse.** Touch reporting
  is its own policy, separate from the mouse reporting a program requests.

### Fixed

#### Rendering

- **CPU-rasterized paths, which is every SVG icon, draw pixel-exact.** A Tier-3
  path's coverage mask is rasterized on its own integer grid, but its quad was
  placed at `bounds × scale_factor` and sized to `ceil` of that — so the quad sat
  at a fractional device position, and at a fractional display scale it was not
  even the same size as its atlas region.
  Sampled through the atlas's linear filter, both errors smear. A 1 px hairline
  drawn this way peaked at **48 % coverage instead of 100 %**, and a 16 dp dashed
  ring lost its gaps entirely and read as a grey haze. The path pipeline now snaps
  the quad out to whole device pixels and bakes the bitmap against that same
  origin, so one texel lands on one pixel — the guarantee
  `QuadVertex::from_glyph_quad_transformed` has always given glyphs, which is why
  text was sharp and icons were not. The rect now travels with the raster as one
  `PathPlacement`, so the two can no longer be derived apart. Snapping is skipped
  under a transform, where the mask is being resampled anyway and rounding would
  make a translating path step between pixels instead of gliding; a gradient's
  geometry is re-based onto the snapped quad, so it lands in the same place either
  way.
- **Two path-atlas entries no longer share an edge.** The shelf packer placed them
  flush, so an edge fragment of any quad that is not pixel-exact on its region
  read a texel belonging to the *next icon* rather than transparent space. Each
  entry now reserves a one-texel transparent gutter, matching the glyph atlas.

#### Core

- **A two-finger pinch reaches the zoom it asked for instead of running into
  `max_zoom`.** A spread to twice the starting span now leaves a `SceneView` at
  exactly twice, whatever the sample rate; before, each sample carried the ratio
  to the *start* of the gesture and the handler multiplied every one of them in,
  so a single spread compounded to the product of its intermediate ratios.
- **A trackpad twist turns content by the angle the user twisted.** One degree of
  rotation on the trackpad rotated a `SceneView` by one radian — about 57° —
  because winit reports degrees and the payload is read as radians. The
  conversion now happens where the incoming unit is known.
- `GestureEvent::PinchChanged` and `PinchPhase::Changed` now document `scale` and
  `rotation`: both are deltas against the previous sample, and `rotation` is in
  radians. Fold each sample in (`zoom *= scale`, `rotation += rotation`) rather
  than assigning it.
- **`TouchPinchRecognizer::scale` and `rotation` are renamed
  `cumulative_scale` and `cumulative_rotation`.** They report the totals since
  the gesture started, which is not what a `PinchChanged` carries; the names now
  say which of the two a caller is reading.
- **A `PointerCancel` for a touch contact reported the mouse, with no position**,
  so an application branching on the cancelled pointer's kind behaved wrongly.
- **A container that preserves its children across a rebuild destroyed and rebuilt
  its whole subtree instead**, whenever any builder method wrapped it. That covers
  every `Switcher`, `TabWidget`, `SceneView`, `DockingLayout`, `Repeater` and
  `PopoverWidget` with a handler attached.
- **A wrapped widget's declared shortcuts never reached the registry**, so they
  were missing from the rebinding UI as well as from the keyboard; a wrapped widget
  that opts out of layout memoisation was memoised anyway; a wrapped title bar
  stopped publishing its OS caption regions — a defect its own documentation had
  written up as a rule. Wrapped dialog content stopped lending its title to its
  shell and stopped directing initial focus; the context-menu key opened the
  view's menu rather than the selected row's; a table read its body to assistive
  technology before its header; a scene stopped grafting its items into the
  application's accessibility tree; empty tooltip content still raised a bubble.
- **A coarser density could lower a grip's reach**: an outset and the miss-only
  slop pass were combined in the wrong order.
- **A caret could be left outside a viewport that shrank**; a shrink now records a
  reveal.
- **Two overlay-dismissal defects a mouse could feel**, and a hold dispatched
  under a mouse identity that was never there.
- **A target-size allow-list entry is held to the floor the audit judged against,
  not to the generic 24 dp table.** Under a theme raising
  `InputTokens::min_target_conformance`, a `PinnedDp::ClearsFloor` axis excused
  the very failures the raised floor exists to report.
  `TargetMeasurement`/`TargetViolation` carry the measured floor as
  `conformance_floor`, and every consumer reads it instead of re-deriving one.

#### Platform

- **Teksilo could not open a window at all on GLES-3.1 class hardware.** A
  window asked its device for `wgpu::Limits::default()`, which demands eight
  colour attachments. A Raspberry Pi 4's V3D driver allows four, so device
  creation was refused and the application panicked before its first window
  existed. Nothing in the renderer wanted that headroom: every render pass has
  one colour attachment, it binds no storage buffers, its widest uniform
  binding is 8 KiB and its widest shader carries ten inter-stage variables. A
  window now asks for `downlevel_defaults` with the texture-dimension limits
  lifted to the adapter's own, which is the set the offscreen test renderer
  already opens with, so a frame that renders in a test renders in a window.
  An adapter sitting below even that floor gets one retry with its own reported
  limits, which cannot be refused on limit grounds.

#### Widgets

- **A Fluent list or tree row can be clicked again.** The preset's selection pill
  spans the whole row and was hit-tested ahead of the row's contents, so nothing
  inside a Fluent row — a checkbox, a disclosure arrow, a trailing button — took
  a press, by mouse or by finger.
- **A macOS switch and an icon button meet the 24 dp target floor.** Both are
  drawn at the size the preset asks for, Apple's 22 dp track and the 18 dp
  compact icon button among them; the node around the chrome is what grew.
- **Three controls showed no pressed appearance for a pointer at all** — the
  `ToolBox` header, `RadioTile`, and the calendar's month/year cell, the last only
  ever writing `false` into its own state.
- **A declared row height inside the row-metrics dead band was silently refused**,
  so an exact-height list reported a different total height from a uniform one.
- **A leaf row in a tree table no longer carries an invisible pointer target.**
- **The previewer's knob rows were unreachable by any pointer, mouse included**: an
  infinite height cap inside a scroll area measured `inf` tall, its `y` resolved to
  `NaN`, and a rectangle containing `NaN` contains no point.
- **With the debug inspector installed, switching density destroyed the wrapped
  application's tree.**
- **Four dimensions a shipped theme sets now reach the screen.** A table header
  cell pads by the Fluent gutter (12 dp, not 8); a calendar's navigation arrows
  are drawn the size macOS asks for (20 dp, not 24); a search field's suggestion
  rows carry the macOS row gutters (8 x 3 dp, not 10 x 4). Each was written on
  the theme's recipe and discarded, because the widget measured the shipped
  Int UI constant instead of asking the style. `TableStyle`, `CalendarStyle` and
  `SearchFieldStyle` now hand the dimension over, and a custom style keeps the
  ladder it had unless it says otherwise. Int UI at the default density is
  unchanged.
- **A theme may draw a control below the 24 dp target floor without costing the
  app its WCAG 2.2 SC 2.5.8 conformance.** A calendar's navigation arrow keeps
  whatever size the theme asks for and sits inside a box that reaches the floor,
  so macOS's 20 dp stepper is drawn at 20 dp and still answers a 24 dp press —
  from a mouse as much as from a finger. Under Int UI, whose arrow is already
  the floor, nothing moves at any density.

#### Terminal

- **A terminal placed anywhere but the window's top-left corner accepted no
  pointer input at all.**
- **The wheel scrolled the scrollback backwards**, and its report to the child
  program named cell (0, 0) instead of the cell under the pointer — so a
  full-screen program that splits its window scrolled the wrong pane.
- **Dragging a selection handle moved the selection to the neighbouring row.**

#### Previewer

- **The toolbar's Export PNG ignored the live density**, so exporting while the
  previewer was set to Touch produced a Compact image — over the Compact
  filename. The density now reaches both the render and the name.

#### Text

- **A sentence cut at a paragraph's end is the sentence, and bold lands on the
  selection.** From text-document 1.12.2. Once anything had been typed earlier
  in the document since the last deletion, a use case addressing a range read a
  block start the keystrokes had left behind, so Cut and Copy at a paragraph's
  end took the paragraph break and the head of the next paragraph along with
  the sentence, and bold, italic, replace and "make a list" landed the same
  number of characters late. In a document holding a table the caret now also
  reaches the last characters after it, and a selection to End includes them.
- **`--all-features` builds.** Five `fonts-*` features named a Noto face that is
  not in the repository, and because `include_bytes!` resolves at compile time,
  enabling one was a hard build error — so those five features, both
  `fonts-all` meta-features, and any `--all-features` build of the workspace
  had never compiled on any revision. A face is now embedded only if its file
  is present; enabling a feature without it warns and names the path to drop it
  at, rather than failing the build.
- **Dragging the caret handle moves the on-screen keyboard's candidate window
  with it.** Every editing surface reported the caret's position when a press
  placed it, and none did when a finger *dragged* it, so composing Japanese,
  Chinese or Korean after a handle drag put the candidate list at the caret's
  old position. `RichTextEditor`, `CodeEditor`, `PlainTextEditor`, `TextInput`,
  `PasswordField`, `SearchField`, `SpinBox` and the date/time family; the
  assistive-technology route onto the same handle reports it too.
- **The code editor's gutter returned from inside a clip scope when no text
  backend was installed**, leaving the render frame unbalanced.
- **A `PlainTextEditor` could neither replace nor suppress the context menu its
  documentation offered it**, and the `CodeEditor` family gained the right-click
  menu it never had.
- **`--all-features` builds.** Five `fonts-*` features named a Noto face that is
  not in the repository, and because `include_bytes!` resolves at compile time,
  enabling one was a hard build error — so those five features, both
  `fonts-all` meta-features, and any `--all-features` build of the workspace
  had never compiled on any revision. A face is now embedded only if its file
  is present; enabling a feature without it warns and names the path to drop it
  at, rather than failing the build.

#### Documentation

- **A `ScrollArea` in the `Thin` scroll-bar mode documented a keyboard route it
  does not have.** The bar's arrow / `Home` / `End` / `Page` handlers sit on a node
  that cannot take focus, under every mode — the same limit the
  `ScrollBarPolicy::AlwaysOff` documentation states from the other side.
- **`PointerInfo::primary`'s documentation described the wrong one of three
  similarly-named things.** The field is the W3C *per-kind* flag — a mouse and a
  first finger are both primary at once on a hybrid machine — and the rule it
  carried ("exactly one live pointer, a mouse always wins") belongs to the pointer
  table's own election.
- **`StandardListItem`'s documentation claimed the row reads its recipe's
  projected heights.** It projects the module constants instead; those two recipe
  fields have no reader.
- **The soft-keyboard documentation claimed a touch-placed caret leaves a stale
  IME area standing.** Each editing stack reports the area from its own touch path;
  the unused core method is superseded rather than missing.
- **Two committed catalog images had gone stale**, one of them contradicting a
  safety fix: the message-box preview showed **Yes** as the accented default
  after the widget had switched to **No**, and the colour-picker preview predated
  the widget growing its HSV row.
- **Catalog pages linked to rustdoc module pages that do not exist on docs.rs**,
  because the module is crate-internal; each link now resolves to the nearest
  published module.

#### teksu

- **`teksu!` bodies could not place `gesture_dead_zone` or `keyboard_capture`
  before a child**; both failed with "no method named `child`". A compile-time
  guard now keeps the DSL's builder-method list complete.
- **31 `teksu!` UI fixtures had never run** — a glob naming a directory that does
  not exist, which trybuild reports as "no tests enabled yet" and then passes —
  and one of them was asserting a caret column rustc does not emit.
- **A bare child in any popover produced the generic error** instead of the slot
  hint.

### Known limitations

- **The hardware sign-off is not done.** Everything above that a headless Linux
  host can check is checked by the suite;
  [docs/touch-verification.md](docs/touch-verification.md) is the procedure for
  the rest, and its [sign-off sheet](docs/touch-verification-signoff.md) is empty.
  One question in it can only be answered on a macOS trackpad: whether a positive
  trackpad rotation delta should be negated at the platform seam.
- **A running application does not switch density because a finger arrived.**
  `DensityPolicy::FollowLastPointer` has an ingress and no writer; what a stray
  tap should cost and when hysteresis commits are unanswered.
- **Overscroll is published but not painted.** `ScrollableAxes::overscroll`
  carries the value; nothing renders a stretch or a glow.
- **A plain `ScrollArea` has no keyboard scroll route.** Assistive technology can
  scroll it and the data views bring their own key handling, but a keyboard user
  facing a scroll region whose content holds no focus has none — a pre-existing
  WCAG 2.1.1 gap, now written down.
- **A finger cannot drag a window on Wayland.** No protocol for it exists.
- **The target-size gate is green for three crates' named fixtures**, not for the
  framework: four crates that own targets have no fixture list, and the lists
  install one preset.
- **Reordering a data-view row with a finger is unreliable on short rows.** A
  deferred drag is revoked if the first sample after the hold leaves the pressed
  row, and the touch drag slop is wider than a default tree row.
- **`cargo check --workspace --all-features` does not build on any revision**,
  including before this release: five of the seven optional fallback font faces
  are named by the build and were never committed.
- The full ledger, each entry with its measurement, is
  [Touch & pen](docs/touch-and-pen.md) §10.

## [0.9.5] - 2026-09-11

Three main strands: text ranges on every visible label, one chord table for
the bounded-scalar controls, and a submenu that survives the diagonal to
reach it. Plus `stretch_last_column` on the tables, an assistive-technology
whole-value write that commits, and a `FormLayout` that keeps its rows
across a rebuild. One breaking change: `TextInputField::on_access_set_value`
now returns whether the host accepted the string.

### Added

#### Bounded-scalar controls

See [docs/range-keyboard.md](docs/range-keyboard.md) for the full chord table.

- `common::range_nav`: the arrow, page and edge chords of a control that holds
  one bounded number, as pure functions over
  `(key, modifiers, kind, axis, direction)`. `Slider`, `SpinBox`, `ScrollBar`,
  the colour picker's hue and alpha strips, the `Splitter` handle and the dock
  resize handle each hand-rolled the same eight-key match and gave four
  different answers for it. Like `list_nav`, it takes no platform convention:
  Qt, GTK4, the Win32 trackbar and `<input type=range>` bind these keys
  identically on all three desktops.
- `PageUp` / `PageDown` in `Slider`, with `Slider::page_step` to size the jump.
  Unset it defaults to ten times the effective `step`, so with the default step
  of 1 % of the range a page is 10 % of it — WebKit's and Blink's rule for
  `<input type=range>`, `QAbstractSlider::pageStep`, `GtkScale`'s page
  increment, and the same `10 x` rule `SpinBox::page_step` already used. The
  slider was the only one of Teksilo's bounded-scalar widgets with no coarse
  step at all.
- `Slider` publishes `numeric_value_jump` and services `Action::SetValue`,
  taking either an `ActionData::NumericValue` or a numeric string and snapping
  to `step` exactly as a drag does. AT-SPI publishes the `Value` interface off
  `numeric_value` alone, so Orca's `Value.SetCurrentValue` already reached the
  widget and was dropped; macOS gates `setAccessibilityValue:` settability on
  the advertisement, which the node now carries.

#### Widgets

- **`Alt+ArrowDown` opens the popup and `Alt+ArrowUp` closes it** on
  `ComboBox`, `DateEdit` and every `PopoverButton` / `PopoverIconButton` — so
  `ColorEdit`, whose documentation has promised the chord since it was written.
  The Win32 / WinForms / WPF drop-down chord, the Win32 `DateTimePicker` chord,
  and the W3C ARIA combobox pattern: "displays the popup without moving focus",
  which is why the modified form exists beside a bare `ArrowDown` that both
  opens and advances.
- `TextInputField::on_access_set_value` (forwarded by `TextInput`): handle an
  assistive technology's whole-value write, given the string it set. Unset for
  a field whose bound `Signal<String>` **is** the value — the write has already
  landed and there is nothing to derive. `SpinBox` and the four date and time
  editors install one, because their text is only a projection of a typed
  value. The string is handed over rather than read back from the signal
  because the field defers its document→signal sync to the next frame tick, so
  a host reading the signal there would parse the text from *before* the edit.
- **`F4` toggles the popup** on the drop-down *fields* — `ComboBox` and
  `DateEdit` — the Win32 / Qt / WPF chord. Deliberately not on `PopoverWidget`,
  which also backs toolbar chevrons and menu buttons and carries no such
  convention. An app that registers `F4` as a `Shortcut` keeps it: shortcuts
  resolve before the focused widget sees the key, and `Alt+F4` is unaffected.

#### Accessibility

- **Every visible label that owns its own accessible name is reviewable by
  character, word and line**, routable on a braille display and trackable by a
  screen magnifier. `TextWidget` — the building block behind every label in the
  framework — now carries AccessKit text runs with real per-character extents,
  so a screen reader's review cursor can walk a paragraph, a braille cell can
  be routed to the word under it, and `AXBoundsForRange` / UIA's `TextPattern`
  / AT-SPI's `GetCharacterExtents` all answer. Before, a label was one
  unreviewable chunk; only the editors and the terminal exposed ranges, and
  even those exposed no geometry.
- `TextWidget::geometry_handle`, for a control that owns its name but paints
  its text through a hidden label. `Badge`, `GroupHeader` and the scene's
  `TextItem` use it and are now reviewable too.
- `teksilo_core::accessibility::text_runs`: the shared emitter every text
  surface goes through, and `teksilo_core::accessibility::audit`, which reports
  labels that repeat an ancestor's name, labels with no text ranges, and runs
  that disagree with the node they hang off.
- `DocumentFlow::block_line_geometry` and the `*_with_geometry` layout methods
  in text-typeset 1.11, which is where the per-character extents come from.

#### Data views

- `TableView::stretch_last_column` / `TreeTableView::stretch_last_column`:
  the last column in display order takes the width the other columns leave
  (Qt's `stretchLastSection`). Positional — it follows a reorder — and the
  stretched column has no grip of its own.

#### Core

- `EventContext::arm_overlay_safe_region` / `overlay_safe_region_armed`: an
  open overlay can claim a "safe triangle" from the point the pointer left its
  anchor to its own near edge. While the pointer is inside it, the overlay's
  pointer-leave grace is held off; leaving it starts that grace and coming back
  cancels it. Any widget whose hover would tear the overlay down asks whether a
  traversal is under way at all and stands aside for as long as one is, leaving
  the dismissal to that one re-evaluated grace. Bounded to 600 ms so it stays a
  travel allowance. Used by cascading submenus.
- `EventContext::show_overlay_after_replacing_siblings`: like
  `show_overlay_after_with_focus`, but the anchor's sibling overlays are
  dismissed when the overlay actually shows rather than when it was requested
  — the hover-switch that must not fire for a pointer merely passing through.

#### Automation

- `teksilo_automation::client`: the binary name, the matching version and the
  `cargo install` command for `teksilo-automation-mcp`, plus a `$PATH` lookup
  for it. Pure `std`; nothing spawns a process, because the only caller is on an
  app's startup path.

### Changed

#### Widgets

- `TextInputField::on_access_set_value` (and `TextInput`'s forwarder) now takes
  a callback returning `bool` — whether the host accepted the string — so the
  field can report a refused write to the assistive technology instead of
  claiming success. **Breaking.**
- `ScrollBarStyle::make_body` documents its right-to-left obligation, the way
  `SliderStyle::make_body` does: a horizontal bar's `scroll_ratio == 0.0` is the
  start of the content, which is the right-hand edge there, and the widget
  cannot enforce that a custom style mirrors.

#### Accessibility

- Dialogs and groups are named by their visible title through a `labelled_by`
  relation rather than by a copy of it, so the title stays reviewable in its own
  right. Live regions — `Banner`, `Toast`, `MessageBox` — keep their own name
  instead, because the announcement path reads a node's own value.
- The code editor and log view no longer announce "line 42 of 200". The ordinal
  needed a `Role::Paragraph` node per line, and that node is what dropped every
  text-change event on all three platforms; line position is available through
  line navigation everywhere, and in `CodeGutter`.
- `TextLayout` carries an optional `geometry`, `AccessNodeBuilder::build`
  returns a fourth element (the widget-local rects of any synthetic children),
  and `MockTextBackend` measures characters rather than bytes and treats a
  newline as a hard break.
- A markup label with `TextOverflow::Ellipsis` now measures as one line, which
  is how it was already painted.

#### Automation

- **The bridge announce now says when the MCP client is not installed**, and how
  to get it. An app needs nothing installed to be automatable: the bridge is
  compiled into the debug build and binds its own endpoint, and
  `teksilo-automation-mcp` is only the client an agent drives it through. That
  asymmetry is easy to get wrong from outside, and a harness that got it wrong
  ended up carrying its own copy of where to look, which version to ask for, and
  an account of this crate's protocol history. The absence is now reported where
  the instruction to use the client is given.

### Fixed

#### Bounded-scalar controls

- **`Ctrl` / `Alt` / `Super` chords no longer drive a bounded control.**
  `Ctrl+ArrowUp` stepped a `SpinBox`, `Ctrl+Home` drove a `Slider` to its
  minimum, `Ctrl+PageDown` scrolled a `ScrollBar` and `Ctrl+ArrowRight` resized
  a `Splitter` — each answering the key and reporting it handled, so the chord
  never reached the application's own Shortcut/Action pipeline. They fall
  through now, which is what `QAbstractSpinBox` does. `Shift` is deliberately
  untouched: it is not a distinct chord on any of these controls, and the
  single-line field binds nothing to `Shift+Up`, so rejecting it would only
  leave the chord dead. **Behaviour change.**
- **A `Splitter`'s resize arrows move the divider the way they point**, on
  both axes and in both layout directions. Two separate inversions: the pane
  order and the drag math have been mirrored since the widget shipped — the
  direction is written into a cell the drag path reads — but the keyboard was
  not, so `ArrowRight` pulled the divider left in a right-to-left window; and
  `increase` is axis-relative, so reading it as a geometric direction made
  `ArrowDown` shrink the pane above a *vertical* divider where it had always
  grown it. Both now resolve through `towards_trailing`, which is named for
  what it answers — "does the leading side get bigger" — rather than for a
  screen axis it does not track once the layout direction is folded in.
  Direction is read at event time, so a locale flip needs no rebuild.
  **Behaviour change.**
- **A `Trailing` or `Bottom` dock side resized in the wrong direction from the
  keyboard.** Its handle sits on the side's inner edge, so growing the side
  moves the handle *towards* the centre; the pointer path already inverted per
  side (`side_main`) and the arrows did not, so they moved the handle the way
  they did not point. **Behaviour change.**
- **A right-to-left `Slider` read every one of its three surfaces
  left-to-right.** A horizontal slider's minimum sits at the *leading* edge,
  which is the right one there, so the fill now grows leftward from a thumb
  that travels the other way, the click-to-jump reads from the other end, and
  the arrows follow. All three key off one answer, read at paint and at event
  time: mirroring any of them alone would leave the `Left` key and a leftward
  drag moving the thumb in opposite directions. A custom `SliderStyle` carries
  the same obligation, which its trait now states. **Behaviour change.**
- **A right-to-left horizontal `ScrollBar` disagreed with its own
  `ScrollArea`.** The area had already mirrored — it anchors content to the
  right and grows `scroll_x` leftward — while the bar placed its thumb at
  `bounds.x + offset`, so at `scroll_x = 0` the content showed its beginning
  and the thumb sat at the far end of the track, and a track click paged the
  wrong way. The thumb, the drag delta, the track-click direction and the
  arrows now key off one predicate. **Behaviour change.**
- `ScrollBar` no longer claims `Action::SetValue`. Its node is `set_hidden()`
  and it never advertised the action, so the arm was unreachable except to
  answer `Handled` to a `SetValue` bubbling up from a descendant and drop it.
- **The right-to-left horizontal `ScrollBar`'s *painted* thumb now mirrors
  too.** The widget's hit-test and drag were mirrored; the style that draws the
  thumb was not, so the thumb was rendered at one end of the track while the
  region that grabs it sat at the other, and it jumped the moment it was
  touched. Both painters in the default `RecipeScrollBarStyle` read
  `PaintContext::layout_direction`, and the trait now states the obligation the
  way `SliderStyle`'s does. **Behaviour change.**
- **A horizontal `ScrollBar`'s `PageUp` scrolled forward and its `PageDown`
  back**, the opposite of the vertical bar beside it. The page keys name a
  direction in the *content*, not on screen, so unlike the arrows they do not
  follow the bar's orientation — reading `increase` geometrically for them was
  what inverted the horizontal case. **Behaviour change.**
- **A vertical `Slider`, `HueStrip` and `AlphaStrip` put their maximum at the
  top.** All three grew their value downward, so `ArrowUp` — which the chord
  table reports as an increase — moved the thumb *down*: the keys and the
  pointer drove the control in opposite directions on screen. Qt's `QSlider`,
  GTK4's `GtkScale`, the Win32 trackbar and `<input type=range>` all put a
  vertical minimum at the bottom, so the geometry moved rather than the chord
  table. The hue strip's rainbow is reversed to match. **Behaviour change.**
- **`Ctrl+Enter` on a `Splitter` divider or a dock resize handle reaches the
  application.** Both matched `Enter` before any modifier test, so the chord
  collapsed a pane or hid a side and reported the key handled — the one row of
  the documented chord table those two did not honour, while every other key on
  them did. **Behaviour change.**
- **An assistive technology's `Slider` write lands on the grid its arrows
  walk.** The advertised `numeric_value_step`, an arrow press and `Increment`
  all move by the effective step — 1 % of the range when none is configured —
  while `SetValue` snapped to the *configured* step, so on a stepless slider a
  write landed between two values every other path could reach, and a screen
  reader then announced a number its own Up arrow could not produce.
  **Behaviour change.**

#### Widgets

- **A `SpinBox` now handles the `Action::SetValue` it advertises.** It carried
  the advertisement — which macOS needs, since AXValue settability is gated on
  it — while its handler could not see an `ActionData` payload at all, so every
  assistive-technology write was dropped: a `NumericValue` from macOS's
  `setAccessibilityValue:` with an `NSNumber` or from AT-SPI's
  `Value.SetCurrentValue`, and a `Value` string from an `NSString` or from
  Teksilo's own automation `set_value` tool, which was a silent no-op against
  every `SpinBox` in the catalog. Both shapes now go through the widget's own
  commit: a number is clamped and published as sent, a string takes the parse
  `Enter` takes, so a custom `value_from_text` and the locale's decimal
  separator are honoured and an unparseable one is *reported* unhandled rather
  than failing quietly. A read-only spin box advertises and services none of
  `Increment` / `Decrement` / `SetValue`.
- **An assistive-technology `SetValue` aimed at a composite's inner text node
  now commits.** A `SpinBox` or a date editor publishes two nodes — the value
  root and the `Role::TextInput` beneath it — and setting the field replaced
  the displayed string and stopped there, so the typed value stayed stale
  until the next blur and `on_value_changed` never fired. The field commits
  through its host now, by the same parse, clamp and revert `Enter` performs.
  A plain `TextInput` is unchanged: its bound signal already *is* the value.
- **A modified letter chord over a focused `ComboBox` no longer changes the
  selection.** Type-ahead matched any key carrying a character and returned
  `Handled`, so an unregistered `Ctrl+C` appended `c` to the prefix, jumped the
  value to the first item starting with it, and blocked every ancestor
  `on_key`. `Ctrl` / `Alt` / `Super` now fall through — `Shift` still types, as
  in `MenuList` — and the same rule covers the arrow, `Home`/`End` and page
  keys, so `Ctrl+Home` no longer picks item 0.
- **`ComboBox` arrows stop at the ends instead of wrapping.** Its page keys
  already clamped, so the widget disagreed with itself inside one handler, and
  wrapping means one keypress too many sends a setting from "Never" to
  "Always". Win32, `QComboBox`, GTK, the ARIA listbox pattern and Teksilo's own
  `ListView` all stop at the ends; menus still wrap, because a menu is a list
  of commands rather than a value. **Behaviour change.**
- **`Alt+ArrowDown` on a `DateEdit` no longer steps the date.** The segment
  stepper reads only `Shift`, so the chord two module docs promised as "opens
  the calendar popover" quietly moved the value back one day. Other `Ctrl` /
  `Super`-modified arrows now fall through instead of stepping.
- **`DateEdit` and `TimeEdit` documented step sizes they have never applied.**
  Both describe *segment*-relative stepping now — one unit of the field under
  the caret, ten with `Shift`, ten on a page key and a hundred on
  `Shift`+page — which is what the code does and what `QDateTimeEdit` does.
  `TimeEdit::step_minutes` is documented as the inert builder it has been since
  segment stepping replaced whole-value stepping.
- `SplitButton`'s `ArrowDown` accepts a bare or `Alt`-modified chord, as its
  comment always claimed; `Ctrl+ArrowDown` and `Cmd+ArrowDown` no longer open
  the menu.
- `SpinBox::read_only` documented that keyboard and button stepping still
  worked. It never did — the keys, the wheel and the buttons are all gated,
  which is what `QAbstractSpinBox::readOnly` does too.
- **A read-only `SpinBox`, `DateEdit`, `TimeEdit`, `DateTimeEdit` or
  `DateRangeEdit` refuses an assistive technology's write on its *inner text
  node* as well as on its root.** Not advertising an action is not the same as
  refusing it: an adapter dispatches what the technology asks for, and AT-SPI
  publishes `EditableText` off the interface set rather than off the action
  list, so a write aimed at the field went straight past the composite's
  read-only gate and rewrote the value. **Behaviour change.**
- **An assistive technology's whole-value write reports the host's verdict.**
  `SetValue` on a text-projected composite answered `Handled` whatever the
  parse said, so `"twelve"` in Orca's value entry and in macOS's
  `setAccessibilityValue:` both read back as success while the field quietly
  reverted to the value it still held. `TextInputField::on_access_set_value`
  now returns whether the host accepted the string. **Behaviour change.**
- **`AltGr`-composed characters reach a `ComboBox`'s and a `MenuList`'s
  type-ahead.** Both refused the union of `Ctrl` / `Alt` / `Super`, and `AltGr`
  arrives as `Ctrl+Alt` on Windows, X11 and Wayland alike — so every character
  behind it (`@` on a German layout, `€` on a French one, `ą` on a Polish one)
  was dead for type-ahead while the unshifted ones kept working. `Ctrl` alone
  and `Alt` alone stay refused. **Behaviour change.**

#### Data views

- `TableView` / `TreeTableView`: dragging a column divider now moves it with
  the pointer. Only the columns after the divider reflow; a `Flex` column
  before it is frozen at its current width in the same `column_widths_signal`
  write. Before, the resized column's delta was shared with every flex column,
  so the divider lagged the pointer (or stood still) while the dividers before
  it slid the other way.
- `TableView` / `TreeTableView`: dropping a dragged column at the very front
  or the very end of a strip with no pinned pane on that side moves it there
  instead of pinning it `Leading` / `Trailing`.
- `TableView` / `TreeTableView`: the header strip's column separators now
  follow a column resize and a horizontal scroll. The strip's bounds change on
  neither, so its cached paint was replayed and the lines stayed where they
  were while the cells moved.
- **A row height a view *declares* is laid out at the height it declares.**
  `ListView::item_height_fn`, `TableView::row_height_fn` and `GridView`'s exact
  `item_height` fed the offset table through the same setter a measurement pass
  uses, whose sub-pixel epsilon exists to stop a re-measure from oscillating the
  scroll anchor. So a declared height within `0.01` px of the table's internal
  placeholder was discarded as jitter and the row kept the placeholder — a list
  of 1.005 px rows laid every row out at 1.0 px, and the arithmetic uniform-height
  mode describing the same geometry then disagreed with it. Declared heights and
  measured ones now take different doors.

#### Core

- **An assistive-technology `Action::Focus` on a composite lands on the node
  that takes the keys.** The dispatcher services `Focus` itself and focused the
  targeted node directly, while `ctx.request_focus` has always walked to the
  first focusable descendant. So an assistive technology — or the automation
  `focus_node` tool — aimed at a `SpinBox`, `DateEdit` or `TextInput` parked
  focus on a composite root that accepts no keystrokes, and, because
  `on_key_preview` fires only on *strict* ancestors of the focused node,
  disarmed the composite's own stepping keys in the process. The walk is taken
  only from a node that **advertises** `Action::Focus`, which is what a
  composite does and a `Panel`, a `GroupBox`, a landmark or a label does not:
  walking in from any non-focusable node moved the keyboard onto the first
  control inside it — one the technology could have named itself and did not —
  and then reported success.
- **An app-installed `.on_access_action(..)` fires on a widget that services
  the payload shape itself.** The dispatcher called
  `on_access_action_request` *instead of* `on_access_action` whenever the
  former was set, so adding an application handler to a `Slider`, `SpinBox`,
  `TextInput`, `CodeEditor` or `TabBar` produced a handler that never ran, with
  nothing at the call site to say so. Every installed slot now fires for one
  dispatched action, and the action counts as handled if any of them says so.

#### Menus

- **Menu item labels line up on one leading inset again under the Fluent and
  macOS presets.** Both stack the shared menu row over their own highlight
  rect, and the row was measured at its content width and centred there — so
  each label sat further in by half its own slack, ragged from row to row.
- **`MenuItemRecipe`'s `icon_column_width`, `padding_horizontal` and
  `separator_height` now reach the parts of the row they describe.** The
  leading icon/check column, the trailing chevron column and `MenuSeparator`
  read the active style through the new
  `MenuItemStyle::metrics() -> MenuItemMetrics` (defaulted, so an existing
  style needs no change) instead of the IntUI module constants. macOS menus
  get their 14 dp check column and 11 dp separator, Fluent its 11 dp trailing
  column and 3 dp `MenuFlyoutSeparatorThemePadding`.
- **A submenu survives the diagonal to reach it.** The safe triangle now
  holds off the submenu overlay's own pointer-leave grace, not just a sibling
  row's hover-switch: the grace used to start the moment the pointer left the
  trigger row and closed the submenu 150 ms later, mid-flight, however slowly
  the user was travelling. It is armed where the diagonal starts — the point
  the pointer leaves the trigger — so a submenu opened by click, Enter or
  ArrowRight is covered too, and it expires after 600 ms so a parked pointer
  releases the menu instead of pinning it.
- **The submenu no longer goes the instant the pointer leaves the trigger
  row.** The safe triangle is a needle at its apex, and the sample that decided
  whether the user was heading for the submenu was the first one off the row —
  a pixel or two out, where the cone is a few degrees wide. For a menu wider
  than its submenu is tall, which is the usual shape, any departure steeper
  than about 30° missed, and one miss was final: the region could only ever be
  armed as the pointer left the row, so nothing could re-arm it. Straying out
  of the cone now merely starts the ordinary close delay, and heading back in
  cancels it; a sibling row stands aside for the whole traversal instead of
  ruling on that one sample. A change of mind still closes the submenu, one
  close delay later rather than at once.
- **Crossing a neighbouring submenu trigger no longer closes the submenu you
  are walking to.** The hover-switch between two submenu triggers now dismisses
  the open submenu when the new one *opens*, not when the pointer first touches
  the row — so passing through costs nothing and settling still swaps on the
  same frame.
- **A submenu trigger stays highlighted while its submenu is on screen.** It
  used to un-highlight as soon as the pointer left the row, which is the whole
  time the submenu is up, leaving the open panel with no visible parent. Its
  `set_expanded` was reporting collapsed over the same window.

#### Accessibility

- Eleven labels announced their control's name a second time — in `Banner`,
  the docking activity bar (twice), `MessageBox`, `SearchField`, `Stepper`, the
  calendar's zoom cell, a tab header, `Toast`, `Toggle` and `TooltipWidget`.
  They are hidden now; the control keeps the name.
- The privacy-settings rows painted their label twice on screen.
- A markup label announced its raw source — brackets, parentheses and URL and
  all — instead of its rendered text, and its links were labelled with a
  mis-sliced fragment of that source and re-identified whenever the label
  rewrapped.
- A label bound to a signal changed on screen without telling assistive
  technology, and a widget that moved, resized, or was re-themed or re-scaled
  went on reporting the position and metrics it had before.
- A `labelled_by` relation pointing at a node absent from the tree — a dormant
  tab panel, a pruned stack — crashed the consumer as it built the name.
- The rich-text and code editors emitted no text-change events at all: their
  runs sat under `Role::Paragraph` nodes, and a run's update routes to its
  filtered parent, which supports no text ranges.

#### Layout

- `FormLayout` survives a rebuild. Its rows are handed in once and cannot be
  reconstructed, so it now re-attaches them rather than re-deriving them —
  before, any rebuild (a locale switch, a signal on an ancestor) left an empty
  form measuring zero by zero, and took whatever the user had typed with it.

## [0.9.4] - 2026-09-05

One fix, to the fallback the automation bridge takes when `$TMPDIR` is too deep
to hold a socket: it could not bind at all on macOS, and on Linux it reached
for a permission change on `/tmp` that was never its to make.

### Fixed

#### Automation

- **The short `/tmp` fallback tried to make `/tmp` itself owner-only.** The
  bridge drops to `/tmp/tka-<pid>` when `$TMPDIR` would overflow `sun_path`,
  and then tightened that path's *parent*. On macOS it could therefore never
  bind: `/tmp` is a symlink, which the check rejects by design, the target
  not being what it would be protecting. On Linux the same call chmods a
  `1777` `/tmp` to `0700` — `EPERM` for a normal user, and a silent success,
  for every other process on the machine, for one running as root. Only the
  bridge's own descriptor directory is tightened now; the per-process socket
  directory underneath is still created `0700`.

## [0.9.3] - 2026-09-04

Three unrelated strands: one keyboard contract for the five data views, MCP
automation on Windows and macOS, and a text field that stops painting a
selection it does not own.

### Added

#### Data views

See [docs/data-view-keyboard.md](docs/data-view-keyboard.md) for the full chord
table.

- `common::list_nav`: the edge-and-page chords as pure functions over
  `(key, modifiers, view kind)`, with `_for` twins so both platform branches
  are reachable from one host's test run.
- `SelectionModel::extend_to_additive`, and `Ctrl+Shift`+navigation on top of
  it: a second disjoint range can be built without losing the first.
- `Ctrl+Shift+A` deselects everything, in all five views.
- Tree expand chords in `TreeView` and `TreeTableView`: `*` expands a subtree,
  `+` and `-` one level, `→` on an open node moves to its first child.
- macOS aliases, all previously dead: `⌘↓` opens the focused row, `⌘↑`
  collapses or ascends, `⌥→` / `⌥←` expand or collapse a subtree.
- `PageUp` / `PageDown` in `ScrollBar` and `MenuList`; `Home` / `End` /
  `PageUp` / `PageDown` in `CommandPalette`.

#### Automation

- `teksilo-platform::automation_transport`, behind the `automation` feature:
  the per-OS endpoint the live bridge binds. Unix domain socket, Windows named
  pipe.
- `teksilo-automation::wire`: framing, token handshake and endpoint descriptor
  in pure `std` + `serde`, shared by both ends of the bridge.
- `install_automation_bridge_in_debug()` works on Linux, macOS and Windows, and
  is still a no-op in release on all three.
- The app publishes an endpoint descriptor at
  `<runtime dir>/teksilo-automation/<pid>.json`, so attaching needs nothing
  scraped from stderr.
- `--attach` (newest live app), `--attach-pid <pid>` and `--list` in
  `teksilo-automation-mcp`; `--connect <endpoint> --token <uuid>` remains as
  the explicit escape hatch.
- `command` modifier on `inject_key`, `inject_pointer` and `scroll`: the
  platform's primary accelerator, Control on Windows and Linux and ⌘ on macOS,
  where `ctrl` stays literal.
- Screenshots return a `{width, height, scale}` block beside the image. Pixels
  are physical; every other coordinate in the toolkit is logical.
- Error codes `GPU_READBACK_FAILED`, `BRIDGE_TIMEOUT`, `BRIDGE_DROPPED`,
  `BAD_REQUEST` and `BRIDGE_IO`, as constants rather than message strings.
- A `test-automation` CI job on Linux, macOS and Windows, driving a real window
  over the real endpoint and carrying the release canary.

#### Core

- `EventContext::focused()`, the widget that held focus when the event batch
  began. A widget-scoped shortcut is matched before the focused widget is
  offered the key, so a container that binds a key its own children also handle
  had no way to tell whether one of them was standing under it. Part of the
  same per-dispatch snapshot as the pointer position and the overlay bounds, so
  it reads `None` in a hand-made `EventContext`, and it is the focus as of
  dispatch time rather than a live read: a handler that has already called
  `request_focus` still sees the old value, which is the useful reading for one
  deciding whether to act at all.

### Changed

- **One GPU device per process**, shared by every window (`teksilo-platform`)
  and every offscreen renderer (`teksilo-render`), instead of one per window
  and one per caller. Each still gets its own surface and its own `Renderer`,
  so no caller sees another's cached glyphs; a window the shared adapter cannot
  present to gets its own device.
- `wait_for_condition` spends its budget as simulated frames rather than wall
  clock, so the same budget buys the same number of frames on every platform.
  The wall-clock backstop is 1× the budget, floor 250 ms. **Behaviour change.**
- The live bridge's reply wait is bounded at 15 s, reported as
  `BRIDGE_TIMEOUT`. **Behaviour change.**
- The transport's `probe` answers `Live` / `Busy` / `Dead` rather than a bool.
  **Behaviour change**: only an unambiguous absence unregisters an app.
- `try_read_texture_rgba` returns a `Result`, so a lost device costs one
  screenshot rather than the thread. **Behaviour change.**
- Offscreen renderers take the adapter's real limits rather than
  `downlevel_defaults`, which capped textures at 2048 where the path atlas
  grows to 4096.
- The Unix runtime directory on macOS is `$TMPDIR`, not the shared `/tmp`.
- `PlatformWindow::new` and `new_with_a11y` share their GPU and swapchain
  setup, and differ only in whether an AccessKit adapter is attached.

### Fixed

#### Data views

- **A `Shift` range could only grow.** `Shift+End` then `Shift+Home` selected
  the whole collection instead of reversing. Ranges are recomputed from a
  committed base. **Behaviour change** for anything driving
  `SelectionModel::extend_to` directly.
- **`Ctrl`+`Home` / `End` / `Page` moved the selection.** They move the cursor
  and leave the selection alone. **Behaviour change.**
- **`TableView`'s `Home` moved the column in every mode**, including the
  default `MultiRow`, which also made `Shift+Home` a no-op there. Scope follows
  the cursor topology. **Behaviour change.**
- **`GridView` paged by an estimated row height** and scrolled twice per
  keypress, and its `Home` / `End` stopped at the ends of a reflow row rather
  than the first and last tile. **Behaviour change.**
- **`GridView`'s `Ctrl+A` ignored the selection mode**, and its `Space` never
  toggled.
- **An open cell editor lost keys to the table**: `PageDown` inside an editor
  paged the cursor out from under the edit.
- **`TreeTableView`'s `←` was a dead key on every leaf**, and its expand /
  collapse arrows ignored the modifiers, so `Shift+→` opened a row instead of
  extending the selection.
- **`TreeView`'s expand / collapse arrows ignored the layout direction**, so a
  right-to-left tree collapsed on the wrong key.
- **Type-ahead could not reach an accented label**: case was folded with
  `to_ascii_lowercase`, which leaves `É` alone on both sides.
- **A selectable `TableView` exposed no selection to Windows assistive tech.**
  It announces `Role::Grid` now, and its cells `Role::GridCell` in a
  cell-selection mode. No effect on macOS or AT-SPI, where the roles coincide.
- **`TreeTableView` advertised an expand it never performed**, so Windows could
  ask a row to open and watch nothing happen.
- **`TableView`, `TreeTableView` and `GridView` ignored
  `Action::ScrollIntoView`**, so assistive tech had no way to bring a row or a
  tile into view.

#### Automation

- **Two concurrent offscreen renders killed the process** roughly a quarter of
  the time on a WARP host: two D3D12 WARP devices rasterizing at once fault
  inside `d3d10warp.dll`. Closed by the shared device above. The same fault was
  latent, never live, for windows.
- **`create_test_renderer` reported "no GPU" on machines that have one.**
  Adapter selection is a search: preferred, then an explicit software
  fallback, so a host that enumerates an adapter it cannot open still gets a
  device.
- **A value-taking flag with its value missing** (`--connect`, `--attach-pid`,
  `--token`) quietly started the demo server. It is an error.
- **`--list` poisoned the `--attach` that followed it** on Windows. The pipe
  server recycles an instance a client opened and dropped before it could be
  connected, and `connect` waits out `ERROR_PIPE_BUSY`.
- **A stale descriptor, left by an app that exited without unwinding, was
  offered as live.** Descriptors are probed and pruned; one that probes `Busy`
  is kept.
- **A descriptor outlived a failed bridge start**, handing `--attach-pid` an
  endpoint that answers nobody. It is retracted if the accept thread fails to
  spawn.
- **A read deadline on the Unix socket expired as `WouldBlock`**, not as the
  `TimedOut` the transport trait documents and the Windows named pipe already
  returns.

#### Widgets

- **A text field that does not hold focus no longer paints its selection**, in
  `TextInput`, `PasswordField`, `SpinBox`, `SearchField`, `DateEdit` /
  `TimeEdit` / `DateTimeEdit`, `HexColorInput` and `FilePickerField`.
  **Behaviour change**, visual only: the selection state is unchanged, a field
  that keeps focus while its window goes inactive still dims rather than hides,
  and `RichTextEditor`, `CodeEditor` and `LogView` are unaffected.
- **Enter in a `MessageBox` answers for the focused button**, and falls back to
  `default_button` only when the focus is not on one of the box's own buttons.
  The shortcut carrying Enter is widget-scoped, so it was matched before the
  focused button was offered the key, and the default answered for a button the
  user had deliberately tabbed to. **Behaviour change**, and the case it was
  destructive in is the ordinary one: a `YesNo` confirmation defaults to No, so
  standing on Yes and pressing Enter closed the dialog reporting No, and the
  caller saw a user who had declined. Escape is unchanged, Space was always the
  focused button, and a box whose focus sits on its checkbox still gets the
  default.

### Security

All of these concern the automation bridge, which is debug-only.

- The Windows named pipe carries an **owner-only DACL** built from the process
  token's SID. The default descriptor grants read access to Everyone and to the
  anonymous account. `PIPE_REJECT_REMOTE_CLIENTS` is set as a second layer.
- The Unix socket is `0600` in a `0700` per-process directory, created before
  the descriptor is published.
- The endpoint descriptor, which carries the token, is created with
  `create_new` and its mode in the same `open` rather than written and then
  `chmod`ed, so it also refuses a symlink planted at its path.
- An existing runtime directory must be a real directory rather than a symlink,
  and a mode reachable by others is tightened to `0700`. The documented
  fallback for a Unix with neither `$XDG_RUNTIME_DIR` nor `$TMPDIR` is the
  shared `/tmp`.
- The token handshake carries an end-to-end deadline, so a peer dripping one
  byte per timeout cannot hold the single connection slot.

### Known limitations

- A selected *row* still reports no `IsSelected` on Windows: `Role::Row` is
  absent from `accesskit_windows`' selection-item list, which carries its own
  `// TODO: tables (#29)`.
- `Role::TreeGrid` maps to `NSAccessibilityTableRole`, so a `TreeTableView`
  reads flat under VoiceOver where a `TreeView` does not.
- Keyboard access to the column header — sort, resize, reorder — is missing,
  and remains a WCAG 2.1.1 / 2.5.7 exposure.


## [0.9.2] - 2026-09-03

Accessibility. Every entry changes what a screen reader says, and four of them
fix something that reached no assistive client at all.

### Added

- `TextInput::field_id()`, the id of the inner node that actually takes focus,
  so a form can send focus to the field a validator refused and a modal can
  pick one field out of several. Take the slot before `ctx.add`, read it after,
  as with `caret_setter` and `handle`. `TextInput` also answers
  `initial_focus_hint` with that field now.
- `WindowConfig::app_id`, the identity a desktop matches a window against.
  Defaults to `None`, which leaves winit's behaviour unchanged; set it to the
  basename of the installed desktop entry. One call covers Wayland and X11.
  Windows and macOS ignore it.

### Fixed

- **A labelled `TextInput` was nameless to every screen reader**, on every
  platform, always: the name was written to the composite's own
  `Role::GenericContainer` node, which `accesskit_consumer`'s filter excludes
  unconditionally. It goes on the inner field now, and is locale-reactive where
  the old snapshot was not. `TimeEdit`, `HexColorInput`, `FilePickerField`,
  `SearchField` and `FontPicker` forward into the same call and are fixed with
  it; an explicit `access_label` still wins. **Behaviour change** in what a
  screen reader says.
- **`PreviewCanvas` and the inspector body named a `GenericContainer`** too.
  Both are `Role::Group` now.
- **Nothing focusable advertised `Action::Focus`**, so assistive technology
  could not put focus in a `ListView`, `TreeView`, `TableView`,
  `TreeTableView`, `GridView`, `MenuList` or `OverlayTrigger` — each of which
  is the only focusable node in its subtree. It is derived from the arena's
  focusable flag now rather than left to each widget;
  `access_remove_action(Action::Focus)` still takes it away. **Behaviour
  change:** every focusable node carries the action.
- **No data view told a screen reader which row was current.** Arrowing through
  a `ListView` was silent to NVDA. All five views nominate the current row as
  their `active_descendant`, gated on the view holding focus, and reveal it
  when they take focus; `ListView` also reveals on a selection change.
  `TableView`'s reveal is vertical only. **Behaviour change.**
- **A selection move replaced every realized row node**, resetting the scroll
  offset and the keyboard anchor and handing the accessibility tree fresh node
  ids on every keystroke. `ListItemWrapper` is the rebuild boundary now, so
  only the two rows whose state flipped are rebuilt.
- **A multi-select `ListView`, `TreeView` or `TreeTableView` reported that it
  could hold one row.** `multiselectable` is published, gated on the selection
  mode — `accesskit_windows` picks `ElementAddedToSelection` over
  `ElementSelected` from that property, so publishing it unconditionally would
  raise the wrong event. `TableView` is left out: `Role::Table` exposes no
  selection for the property to describe.

### Known limitations

- `TreeView` publishes no `size_of_set`. A flattened tree cannot express "the
  2nd of 5 siblings" from one container value; that needs a `Role::Group` per
  expanded branch, which changes the tree shape for every tree widget.


## [0.9.1] - 2026-09-02

Accessibility again, plus the documentation sweep that followed it and four
independent fixes. Two of the accessibility entries change what every existing
application announces.

### Added

- **A context menu can be opened from the keyboard**, on every widget that
  already has a `.context_menu(..)`: the dedicated Menu key (`Key::ContextMenu`,
  new), Shift+F10, and Ctrl+Shift+M on macOS, where neither of the other two
  exists. Modifiers are matched exactly and the chords sit below shortcut
  resolution, so an application that binds Shift+F10 keeps it. **Breaking:**
  `Key` is not `#[non_exhaustive]`, so the new variant breaks an exhaustive
  match, and a settings file containing it does not load on an older build.
- `Widget::context_menu_key_target`, default `None`, so a focusable container
  can nominate a descendant as the menu target. All five data views implement
  it against their keyboard cursor, falling back to the first selected row; the
  menu is anchored at the target's own bounds.
- `ctx.announce(msg)` and `ctx.announce_with(msg, Politeness)`, on
  `EventContext`, `BuildContext` and `WidgetTree`: an announcement that reaches
  a screen reader on all three platforms, including repeats of the same
  message. Takes `impl Into<String>`, so `tr!(..)` works directly. Messages
  queue rather than replace one another. Do not pair it with a `show_toast()`
  on the same path — a toast is already a live region, and the user hears
  everything twice.
- `WidgetTree::accessibility_tree_snapshot`, which builds a `TreeUpdate` for
  inspection without caching it, bumping the AT version, recording
  announcements or advancing the live regions.
- `WeakEditorHandle` and `EditorHandle::downgrade`, for a rich-text handler that
  must not keep its own editor alive. Handlers stored on the editor's state
  (`on_image_activated`, `on_link_activated`, `on_change`, `on_text_inserted`,
  the image resolver and the rest) make the state own itself if they capture a
  strong handle, and nothing afterwards can break the ring.
- crates.io metadata on every crate: `homepage`, `documentation`, `keywords`
  and `categories`, so each links to its own docs.rs page. The workspace root
  gained `homepage = "https://teksilo.rs"` and the canonical `repository` URL.

### Changed

- `text-document` 1.12 and `text-typeset` 1.10.
- **A failed `assert_node` is a failure on every automation transport.** It
  returns `AutomationReply::Err { code: "ASSERTION_FAILED" }` rather than
  `Ok(AssertionResult { passed: false })`, so `isError` falls out for the MCP
  server and the socket bridge alike. A property assertion against a node that
  is not in the tree is `NOT_FOUND`; `kind: "exists"` against a missing node
  stays `ASSERTION_FAILED`. **Breaking** for callers that matched on `Ok` and
  read `.passed`.
- **`MessageBoxButtons::YesNo` and `YesNoCancel` default to No**, which also
  takes initial focus. Enter on a confirmation dialog declines. `Ok`,
  `OkCancel`, `SaveDiscardCancel` and `RetryIgnoreAbort` are unchanged. Put Yes
  back with `.default_button(StandardButton::Yes)` where the question is safe.
  **Behaviour change.**
- **A font face is registered without copying its bytes.** `FontFaceSpec::data`
  is `text_typeset::SharedFontData` (`Arc<dyn AsRef<[u8]> + Sync + Send>`,
  re-exported from `teksilo-text`), and `VecFontRegistrar` uses
  `register_font_shared`. A `&'static [u8]` now shares rodata instead of being
  copied twice and held for the life of the process. **Breaking** for code that
  names the field's type; `Arc<Vec<u8>>` still coerces. Worth 12.8 MB of
  baseline in a downstream application bundling eight serifs.

### Fixed

- **No collection ever announced "of N", and `ListView` announced nothing at
  all.** AccessKit resolves `size_of_set` by walking *up* from an item, unlike
  ARIA's per-item `aria-setsize`, and all fifteen of Teksilo's writes were on
  items, so the property was inert everywhere. The count now sits on the
  container in `ListView`, the tab bar, the combo panel, `SearchField`'s
  suggestions, the code editor's completion popup, `GridView`, `ColumnFlow`,
  `SegmentedControl`, `RadioTileGroup`, the stepper and the docking rail.
  `ListView` rows publish their position in the **model**, not in the realized
  window. `TreeView` and `TreeTableView` drop a write no adapter read. See
  0.9.2's known limitation for what a flattened tree still cannot say.
  **Behaviour change.**
- **Every position, row, column and level was one too high.** AccessKit's
  `position_in_set`, `row_index`, `column_index` and `level` are 0-based where
  their ARIA counterparts are 1-based, and both consuming adapters add the 1
  back, so the first tab of five announced as "tab 2" and a root tree item as
  "level 2", with no way to say "level 1" at all. macOS reads none of the four,
  which is why it went unseen there. The public API stays 1-based and the
  conversion happens once at the `AccessNodeBuilder` boundary; a new
  `set_level` joins the other three, and the heading clamp no longer makes
  `<h1>` unreachable. `aria_ordinal_conventions.rs` fails the build if a widget
  reaches past the typed setter. **Behaviour change** across all fourteen
  affected widgets; remove any hand-compensation for the old behaviour.
- **53 places where the documentation contradicted the code.** Among them:
  `teksilo = "0.7"` in three places in the app guide; a claim that builder-call
  order is irrelevant, when `install_toast_default()` panics unless
  `.application(..)` came first; a minimal-build recipe that dropped the `i18n`
  feature and so did not compile; `Expand::flex`'s own doc writing `flex(0)`
  against an `f32`; and 19 uses of non-existent `ButtonVariant` names in the
  teksu spec. Four dead fields went with them, the two competing `typos`
  configurations became one at the repository root, and the widget catalog is
  regenerated.
- **A keystroke recoloured the whole rich-text document.** A block with no
  overlay reported a miss rather than the no-op it had performed, and the frame
  loop treats a miss as grounds to fall back to `flow_snapshot()`.
- **A closed window never released its event subscriptions**, holding whatever
  its closures captured for the life of the process:
  `TreeAppContext::subscription_callbacks` is shared by every window and was
  purged per-widget only. Plain entries carry a window id now.
- **A long category label starved a chart's plot to nothing.** A tilted x-axis
  band was subtracted from the chart height with no floor, and both `BarChart`
  and `LineChart` return early on a zero-height plot — no bars, no grid, no
  axis, no diagnostic. The band is capped at half the chart height and labels
  ellipsize into the width they are granted.
- **Observing a derived signal panicked.** `Signal::observe` rejected anything
  built with `map`, `zip`, `and` or `not`, so the macOS native-menu bridge
  aborted the process before the first window was drawn, through an
  Objective-C frame it could not unwind. Derived signals subscribe on every
  upstream root now. `flat_map` still reports `ReadOnly`, having no fixed root.
- **The X11 drag-and-drop teardown is confirmed by the server**, so `XdndProxy`
  cannot outlive the window it points at and leave the property aimed at a
  destroyed window. 6 failures in 300 runs before, 0 in 600 after.
- **Publish order ignored dev-dependencies and the umbrella crate**, which is
  what failed three crates mid-release for 0.9.0.


## [0.9.0] - 2026-08-31

### Added

- **The framework's own strings speak twenty-one more languages.** ar-SA,
  cs-CZ, da-DK, de-DE, el-GR, es-ES, fi-FI, he-IL, hu-HU, it-IT, ja-JP, ko-KR,
  nb-NO, nl-NL, pl-PL, pt-PT, ro-RO, ru-RU, sv-SE, tr-TR and uk-UA join English
  and French in `framework_locales()`, covering all 308 user-facing strings.
  Each carries its real CLDR cardinal plural categories rather than a copy of
  English's one/other shape.
- `runtime_override` takes a directory as well as a single `.ftl` file, and the
  watcher follows every resource under it. Reloading one file used to replace
  the locale's whole bundle, dropping every key its siblings defined.
- **A number can be read back in the locale it was written in.**
  `NumberSymbols` recovers a locale's separators, signs and digits from ICU's
  own formatted output, so the display and parse directions cannot drift, and
  it works in strings rather than `f64`, so an `i64` past 2^53 keeps its
  precision. `SpinBox` gained `.localized(bool)`, **default on**, and
  `.use_grouping(bool)`, default off as in Qt. **Behaviour change:** a French
  user sees and types `12,5`.
- **The widget catalog renders its own pictures.** `teksilo-widgets-previewer
  --export-docs` renders every registered widget through the production wgpu
  renderer into `docs/widgets/img/`, headless and with no display server; 95 of
  the 136 pages open with a preview. The images are committed rather than built
  in CI, which has no GPU adapter.
- `WidgetTree::text_surfaces()`, `focused_text_surface()` and
  `focused_is_text_surface()`, so an application owning a global `Ctrl+Z` can
  route it to whatever is being edited, including surfaces it did not build.
- **Cell editing with click triggers and persistent focus.** A per-column
  `EditTriggers` bitmask chooses single or double click,
  `on_cell_edit_dismissed` ends an edit on a click away, and
  `BuildContext::focus_into` keeps keyboard focus in a tree-table editor across
  rebuilds. Double-click-to-edit no longer
  costs the row selection on the first click.
- `Button::icon_keeps_color`, for a glyph whose colour is the information — a
  filter chip's tag colour, a legend swatch, a status disc. The same opt-out
  `MenuItem` already had.

### Changed

- **Overlay and tooltip bodies are built on first use** rather than on every
  rebuild of their owner. New `BuildContext::add_deferred`, `add_deferred_boxed`
  and `DeferredSubtree`. The old `ctx.add` + `set_dormant` pair paid a full
  `build()` for content the user may never open, which is invisible in a dialog
  and dominant in a virtualized collection.

### Fixed

- **A language switch did not reach the date and time fields.** Each derives its
  convention — pattern, first day of week, 12- vs 24-hour clock — once in
  `build()`, and `set_locale` deliberately does not rebuild.
- **Escape reached neither past a tooltip nor out of a text field**, two
  independent swallows: the dismissal path treats a hover-shown tooltip as a
  dismissal target and returns, and a focused `TextInputField` had no `Escape`
  arm, so it fell into the printable-character branch. Every dialog whose
  cancel sits outside a field had the same hole.
- **A menu row activated by keyboard panicked on `open_window`** while the same
  row opened its window fine by mouse: the synthetic click was drained through
  `WidgetTree::click`, the test entry point, which installs `NoopWindowOps`.
- **A drop into a folder looked like a drop after it.** Three verdicts shared
  one visual: the `Into` box was painted at the row's exact bounds, so its
  edges occupied the pixels the `Before` and `After` lines use.
- **The four Level-A findings of the 2026-08-28 internal accessibility
  assessment**, including a keyboard trap in `Terminal` (WCAG 2.1.2), which
  answered `Handled` to every `KeyDown` so no chord could leave the widget. The
  assessment document was re-checked against source and reframed as an internal
  engineering assessment — not an ACR, not a VPAT, not third-party verified —
  with a section stating what was not done.


## [0.8.0] - 2026-08-27

Two complete design languages, and the macOS accelerator convention that
building them exposed.

### Added

- **The macOS (Aqua / Dark Aqua) preset**, replacing a stub: opt in with the
  umbrella crate's `theme-macos` feature, reach it as
  `teksilo::prelude::macos::{light, dark}`. 28 style slots, eight of them real
  `impl FooStyle` blocks (push-button bezel, accent focus ring, `NSSwitch`,
  14 dp checkbox and radio, field focus halo, slider knob, menu row, list-row
  selection capsule). The full AppKit vocabulary — four label grades, two
  selection families, the bezel description, the eight System Settings accents
  — is on the `MacOsPalette` extension. `light_with_accent(Color)` /
  `dark_with_accent(Color)` and the `SystemAccent` enum rebuild the accent
  family; `linkColor` deliberately does not follow. Apple publishes almost none
  of this, so every literal is tagged at its definition `[HIG]`, `[measured]`
  or `[derived]`, and four deviations from Apple's own numbers carry the
  contrast measurement that forced each.
  **Known limitations:** the OS accent is not read (the platform layer returns
  only light/dark on macOS); vibrancy uses each material's opaque fallback; the
  `TableView` / `GridView` selection band is an accent wash rather than the
  capsule; San Francisco is named under the optional `system-fonts` feature,
  not bundled.
- **The Fluent (Windows 11 / WinUI 3) preset**, likewise, behind
  `theme-fluent`, as `teksilo::prelude::fluent::{light, dark}`. Every colour is
  transcribed from WinUI's own `Common_themeresources_any.xaml` in `#AARRGGBB`
  notation, so the file diffs against the theme dictionary line by line. 25
  style slots, eight real `impl FooStyle` blocks (button elevation edge,
  two-tone focus ring, `ToggleSwitch`, filled unchecked checkbox and radio,
  field accent underline, two-circle slider thumb, neutral menu hover, list-row
  selection pill). `FluentPalette` carries the graded control fills, on-accent
  strokes and system fills `ColorTokens` has no slot for.
  `light_with_accent(Color)` / `dark_with_accent(Color)` rebuild the accent
  family, leaving every neutral untouched.
  **Known limitations:** Mica and Acrylic use the opaque fallback WinUI itself
  falls back to; Segoe UI Variable is named under `system-fonts`, not bundled.
- `StandardMenu::settings_intent("app.settings")`, with `.settings(label)` for
  the text: a **Settings…** row in the macOS App menu, under About, on ⌘, —
  placement an ordinary `MenuEntry` cannot reach. Unlike Quit there is no system
  fallback, so leaving it unset omits the row rather than rendering a dead one.
- The automation `scroll` op takes `ctrl` / `shift` / `alt` / `meta` beside
  `dx` / `dy`, mirroring `inject_key`. All default false. A probe could
  previously describe Ctrl+wheel but not perform it.
- `StandardItemStyle::selected_label_role` and
  `MenuItemStyle::highlighted_label_role`, both defaulting to `None`, so a
  design language with a solid selection fill can recolour the text on top of
  it. A row builds its label before any `make_body` runs, so it could not.
- `TwistArrow::color(impl Into<ColorProp>)`, taking any colour, role or signal.

### Changed

- **A declared `Ctrl` shortcut fires on ⌘ on macOS.** `KeyStroke::ctrl(Key::F)`
  is read as the platform's primary accelerator, the convention Qt spells
  `Qt::CTRL` and the one the native menu bar always applied when building key
  equivalents. **Behaviour change on macOS:** the chord no longer fires on
  physical ⌃. Opt a chord out with `ShortcutBuilder::literal_modifiers()` —
  Ctrl+Tab, and anything whose ⌘ form the system takes. User overrides stay
  literal, so ⌃F is still bindable. New API: `Modifiers::COMMAND` /
  `Modifiers::command()`, `KeyStroke::command()` / `command_shift()` /
  `with_command_convention()`, `Shortcut::declared_keystrokes()`,
  `ShortcutBuilder::literal_modifiers()`.
- The widget catalog's `ThemeSwitcher` and `--theme` offer macOS and Fluent
  (`macos-light`, `macos-dark`, `fluent-light`, `fluent-dark`). Theme
  restore-on-launch moved to a named `theme_from_id`, and the example gained
  its first tests, including a persist/restore round trip over every offered
  preset.

### Fixed

- **Caret motion follows the platform's own layout.** macOS spreads word, line
  edge and document across three modifiers on the arrows — `⌥←/→`, `⌘←/→`,
  `⌘↑/↓`, with `⌥↑/↓` for paragraph — where Windows and Linux use `Ctrl+←/→`
  and bare `Home`/`End`. Every text surface read a single accelerator flag, so
  `⌘←` jumped a word, `⌘↑` moved one line, and `⌥←` did nothing. The chords go
  through the new `common::text_nav`, fixing `RichTextEditor`, `CodeEditor` and
  everything on `TextInputField`; word-delete moves with them. `Alt+↑/↓` keeps
  move-line in the code editor on every platform. `LogView` is untouched, having
  no caret. `⌘⌫` (delete-to-line-start) is not implemented and falls through to
  a single-character delete.
- **Accelerator chords across the widget catalog**: select-all, the
  discontiguous-selection click, the marquee's additive modifier and Ctrl+Home /
  End all tested physical Control, so on macOS ⌘A did not select all while
  ⌃-click — the secondary click there — did extend a selection. The five data
  views, `Calendar` and the colour picker's swatch grid test
  `Modifiers::command()` now. The text surfaces tested `ctrl() || super_key()`,
  which also made the Win key act as Ctrl on Windows and Linux. The
  Explorer-style cursor pair, Ctrl+Tab, Ctrl+Space and the terminal's control
  codes deliberately stay literal and say so at their sites. Built-in
  context-menu labels built their accelerator text from hard-coded `Ctrl`, so a
  right-click read "Copy ⌃C" while the menu bar showed ⌘C.
- **A tree row's chevron ignored its row's colour.** `TwistArrow` painted a
  hardcoded `TextRole::Secondary`, which under a style that flips a selected
  row's label left a grey smudge on an accent capsule at roughly 2.5:1, under
  WCAG SC 1.4.11's 3:1 floor. `StandardTreeItem` hands it the label's own role.
- **The `SpinBox` mouse wheel was inverted** against `QAbstractSpinBox`,
  `GtkSpinButton`, WinUI's `NumberBox` and its own ArrowDown key: `ScrollDelta`
  is already negated so positive y increases a scroll *offset*, and `SpinBox`
  is the one consumer mapping a notch to a value. The wheel path had no test
  coverage; it has three.


## [0.7.0] - 2026-08-08

### Added

- **`DockAction`**, a dockless command button in the docking activity rail,
  added with `DockRail::action(..)` and rendered by the framework so it matches
  a real activity item. Deliberately more restricted than an activity: never
  draggable, never hidable, never overflow-parked.
  `DockActionPlacement::{Start, End, Pinned}` picks the cluster, `Pinned`
  sitting past the spacer at the rail's far edge. `DockActionId::named("…")` is
  a `const fn`, so ids are module-scope constants and stay stable across runs
  for the accessibility tree and the automation bridge.
  `DockAction::toggled(signal)` is **reflect-only** — the rail never writes it,
  so a derived signal is safe. Nothing about an action is persisted:
  `DockLayoutState` is unchanged and needs no migration, and `DockPolicy` has
  nothing to gate.
- `DockRail::leading_slot` / `trailing_slot`, reaching a side that shows its tab
  strip rather than its rail, where `top_slot` / `bottom_slot` could not. They
  are composed with the "hidden activities" hamburger `DockSidePanel` already
  spends the trailing slot on, so declaring one cannot silently drop the other,
  and a side with zero docks renders them rather than returning early. Their
  visibility contract is weaker than the rail slots' and documented as such:
  they live inside the collapsing content region and disappear with it.
- `ListModel::reconcile_by_key(new_items, key_fn)`, which diffs the live model
  against a new authoritative `Vec<T>` and emits minimal granular `DataChange`s
  — coalesced removes and inserts, single-row moves only where something is out
  of place — and **never** a blanket `Reset`, which would clear the user's
  positional selection on every peer write. This is what
  `PersistedListModel<T>`'s live-reload path is built on.
- `adjust_single_index_for_change` in `data_change.rs`, used by `ListView`'s
  focused-index tracking so a single-selection widget keeps its focus on the
  right row across a reload-driven reconciliation.

### Changed

- **`teksilo-settings` is cross-process safe by default**, not by opt-in.
  `SettingsStore`, `SettingsFile<T>` and `PersistedListModel<T>` — and
  `MruList<T>` and `WindowStateService` on top of them — merge every write
  against the document read fresh under an exclusive lock, and a peer process's
  write arrives live through the `Signal` or `ListModel` a caller is already
  bound to, via a new `notify`-based watcher. Nothing to remember to call,
  unlike `QSettings::sync()`. See [docs/settings.md](docs/settings.md).
  **Breaking:**
  - `SettingsFile::load_shared` is removed; `load` / `load_strict` are
    unconditionally correct, and dropped their now-meaningless `delay`
    parameter.
  - `MruList::toggle_pin` is removed, replaced by `set_pinned(key, bool)`. A
    toggle's effect depends on the state at the moment it runs, which a
    replayable write cannot assume.
  - `PersistedTreeModel<T>` and its `collection::tree` module are removed. They
    had no consumers and carried the whole-snapshot clobber the rest of the
    crate was being hardened against. Reintroduce it ops-based if a real
    consumer appears; do not resurrect the deleted version.
  - `Keyed` is a new trait (`type Key`, `fn key(&self) -> Self::Key`) that
    `MruEntry` now requires alongside its pin and touch methods. An existing
    `impl MruEntry` needs a companion `impl Keyed`.

  `SettingsFile::mutate`, every `SettingsStore` signal, and `MruList::add` /
  `touch` / `remove` / `clear` keep their call-site shape.
- `NotificationArchiveModel::remove(index: usize)` is now
  `remove_by_id(id: u64)`. **Breaking:** an index names a position a peer's
  insert, or this crate's own debounce, can invalidate before the removal
  runs.

### Fixed

- **The docking activity rail was an invalid ARIA `tablist`.**
  `DockActivityBar` set `Role::TabList` on its whole root, so the slots, the
  overflow trigger and the action clusters were non-`Role::Tab` children of a
  tablist, which the ARIA Tabs pattern forbids and real screen readers navigate
  poorly. The role sits on a `DockRailTabList` wrapping only the items now, with
  everything else a sibling under a property-free root the AT pass prunes.
  Restricting the AT children instead would have deleted those controls from the
  tree, trading a spec violation for a WCAG 2.1.1 failure. No app-facing API
  changed.


## Earlier history

Entries before this file was introduced are not backfilled; see `git log`
for the full history.

[Unreleased]: https://github.com/FernTech-EU/teksilo/compare/v0.34.0...HEAD
[0.34.0]: https://github.com/FernTech-EU/teksilo/compare/v0.33.1...v0.34.0
[0.33.1]: https://github.com/FernTech-EU/teksilo/compare/v0.33.0...v0.33.1
[0.33.0]: https://github.com/FernTech-EU/teksilo/compare/v0.32.1...v0.33.0
[0.32.1]: https://github.com/FernTech-EU/teksilo/compare/v0.32.0...v0.32.1
[0.32.0]: https://github.com/FernTech-EU/teksilo/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/FernTech-EU/teksilo/compare/v0.30.3...v0.31.0
[0.30.3]: https://github.com/FernTech-EU/teksilo/compare/v0.30.2...v0.30.3
[0.30.2]: https://github.com/FernTech-EU/teksilo/compare/v0.30.1...v0.30.2
[0.30.1]: https://github.com/FernTech-EU/teksilo/compare/v0.30.0...v0.30.1
[0.30.0]: https://github.com/FernTech-EU/teksilo/compare/v0.29.1...v0.30.0
[0.29.1]: https://github.com/FernTech-EU/teksilo/compare/v0.29.0...v0.29.1
[0.29.0]: https://github.com/FernTech-EU/teksilo/compare/v0.28.1...v0.29.0
[0.28.1]: https://github.com/FernTech-EU/teksilo/compare/v0.28.0...v0.28.1
[0.28.0]: https://github.com/FernTech-EU/teksilo/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/FernTech-EU/teksilo/compare/v0.26.0...v0.27.0
[0.26.0]: https://github.com/FernTech-EU/teksilo/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/FernTech-EU/teksilo/compare/v0.24.2...v0.25.0
[0.24.2]: https://github.com/FernTech-EU/teksilo/compare/v0.24.1...v0.24.2
[0.24.1]: https://github.com/FernTech-EU/teksilo/compare/v0.24.0...v0.24.1
[0.24.0]: https://github.com/FernTech-EU/teksilo/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/FernTech-EU/teksilo/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/FernTech-EU/teksilo/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/FernTech-EU/teksilo/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/FernTech-EU/teksilo/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/FernTech-EU/teksilo/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/FernTech-EU/teksilo/compare/v0.17.2...v0.18.0
[0.17.2]: https://github.com/FernTech-EU/teksilo/compare/v0.17.1...v0.17.2
[0.17.1]: https://github.com/FernTech-EU/teksilo/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/FernTech-EU/teksilo/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/FernTech-EU/teksilo/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/FernTech-EU/teksilo/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/FernTech-EU/teksilo/compare/v0.14.3...v0.15.0
[0.14.3]: https://github.com/FernTech-EU/teksilo/compare/v0.14.2...v0.14.3
[0.14.2]: https://github.com/FernTech-EU/teksilo/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/FernTech-EU/teksilo/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/FernTech-EU/teksilo/compare/v0.13.1...v0.14.0
[0.13.1]: https://github.com/FernTech-EU/teksilo/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/FernTech-EU/teksilo/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/FernTech-EU/teksilo/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/FernTech-EU/teksilo/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/FernTech-EU/teksilo/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/FernTech-EU/teksilo/compare/v0.9.5...v0.10.0
[0.9.5]: https://github.com/FernTech-EU/teksilo/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/FernTech-EU/teksilo/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/FernTech-EU/teksilo/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/FernTech-EU/teksilo/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/FernTech-EU/teksilo/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/FernTech-EU/teksilo/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/FernTech-EU/teksilo/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/FernTech-EU/teksilo/compare/v0.6.2...v0.7.0
