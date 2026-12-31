<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Teksilo Widget Catalog

A categorized index of every widget that ships in the workspace. One line
per widget; the source link is the authoritative reference. For full
public API surfaces (struct, builder methods, enums, module doc) of one
or more widgets, run `python3 tools/extract_widget_api.py <Widget…>`
or `--all` for everything.

For per-subsystem docs (data binding, accessibility overrides,
animation, drag-and-drop, multi-window, settings, i18n, theming,
shortcuts/intents/actions), see [SUMMARY.md](SUMMARY.md).

## Styling status

All 42 themable widgets are on the four-tier styling system
([docs/styling-system.md](styling-system.md)): each ships a `*Style`
trait in `teksilo-core::styles::*` plus a default `Recipe*Style` impl in
the `styles` module of the widget's crate (`crates/teksilo-widgets-*/src/styles/`).
The widget builds its parts, hands a
`*StyleConfig` to the active style, and uses the returned `WidgetId`
as its root child, no themable widget self-paints. Style resolution
is per-call `.style(impl FooStyle)` → theme-wide
`theme.style_slots.<slot>` → recipe default.

| Widget | Variant enum | Style trait | Slot |
| --- | --- | --- | --- |
| `Toggle` | `ToggleVariant` (Switch/Pill/Square/Inset) | `ToggleStyle` | `style_slots.toggle` |
| `Button` | `ButtonVariant` (Filled/Tinted/Outlined/Plain/Ghost/Link/Destructive) | `ButtonStyle` | `style_slots.button` |
| `Checkbox` | `CheckboxVariant` (Square/Rounded/Circle) | `CheckboxStyle` | `style_slots.checkbox` |
| `RadioButton` | `RadioVariant` (Circle/Square/Rounded) | `RadioStyle` | `style_slots.radio` |
| `RadioTile` | `RadioTileVariant` (Outlined/Elevated/Filled) | `RadioTileStyle` | `style_slots.radio_tile` |
| `IconButton` | `IconButtonSize` (Compact/Default/Toolbar/Large/Hero) | `IconButtonStyle` | `style_slots.icon_button` |
| `Panel` | `PanelVariant` (Plain/Sunken/Raised/Highlighted) | `PanelStyle` | `style_slots.panel` |
| `Card` | `CardVariant` (Plain/Elevated/Outlined/Filled) | `CardStyle` | `style_slots.card` |
| `TooltipWidget` |, | `TooltipStyle` | `style_slots.tooltip` |
| `MenuItem` |, | `MenuItemStyle` | `style_slots.menu_item` |
| `StandardListItem` / `StandardTreeItem` |, | `StandardItemStyle` | `style_slots.standard_item` |
| `Popover` | `PopoverVariant` (Default/Menu/Tooltip), surface | `PopoverStyle` | `style_slots.popover` |
| `ScrollBar` | `ScrollBarVariant` (Permanent/Overlay/Thin) + `ScrollBarOrientation` | `ScrollBarStyle` | `style_slots.scroll_bar` |
| `TabBar` |, (carries `TabBarOrientation`) | `TabStyle` | `style_slots.tab` |
| `ComboBox` | `ComboBoxVariant` (Outlined/Filled/Underline/Plain) | `ComboBoxStyle` | `style_slots.combo_box` |
| `Slider` | `SliderVariant` (Continuous/Discrete/Range) + `SliderOrientation` | `SliderStyle` | `style_slots.slider` |
| `TextInput` | `TextInputVariant` (Outlined/Filled/Underline/Bare) | `TextInputStyle` | `style_slots.text_input` |

The 17 legacy per-widget dimension structs in `teksilo-tokens::components`
were deleted; their IntUI constants now live in the matching
`crates/teksilo-widgets-*/src/styles/recipe_*_style.rs` modules. The dimension
data for non-themable widgets (toolbar, status bar, dialog, accordion,
badge, progress bar, table, …) lives directly in those same
`recipe_*_style.rs` modules as `pub const` blocks. Four sibling preset
crates ship, Material 3 (`theme-material3`), Fluent / Windows 11
(`theme-fluent`), macOS Aqua (`theme-macos`) and KDE Plasma's Breeze
(`theme-kde`). Image-backed styles, the `ImageTheme` TOML loader, and a
GTK4-Adwaita preset are still pending.

End-to-end demo of the slot bag + per-call override: see
[`examples/theme_styles/`](../examples/theme_styles/).

---

## Layout primitives: `crates/teksilo-widgets-base/src/primitives/`

The composable building blocks of every widget tree. See
[layout-primitives.md](layout-primitives.md) for the layout protocol,
slack distribution math, and worked examples.

- [HStack](../crates/teksilo-widgets-base/src/primitives/hstack.rs), horizontal stack with cross-axis alignment, spacing, and slack distribution.
- [VStack](../crates/teksilo-widgets-base/src/primitives/vstack.rs), vertical stack; same model.
- [ZStack](../crates/teksilo-widgets-base/src/primitives/zstack.rs), overlay stack at a shared origin with two-axis alignment.
- [Grid](../crates/teksilo-widgets-base/src/primitives/grid.rs), fixed/fr/auto track grid (`TrackSize`); explicit cell placement.
- [Wrap](../crates/teksilo-widgets-base/src/primitives/wrap.rs), flow layout that wraps to new rows when out of width.
- [MasonryLayout](../crates/teksilo-widgets-base/src/primitives/masonry.rs), variable-height grid packing into the shortest column (Pinterest-style).
- [ColumnFlow](../crates/teksilo-widgets-base/src/primitives/column_flow.rs), newspaper columns whose count follows the available width: drops a column and re-partitions every child as the width shrinks. Contiguous source-order runs, so reading and focus order stay correct at every count; `min`/`max_column_width`, `max_columns`, `column_rule`, opt-in `semantic_list`, reactive `column_count_signal()`. Pair with a `ScrollArea` for vertical overflow.
- [FormLayout](../crates/teksilo-widgets-base/src/primitives/form_layout.rs), labelled rows with column alignment for settings panels.
- [Center](../crates/teksilo-widgets-base/src/primitives/center.rs), centers a single child within the space it is given (fills a bounded axis, shrink-wraps an open one; `flex = 0`, so it does not claim stack slack, wrap in `Expand` for that).
- [Expand](../crates/teksilo-widgets-base/src/primitives/expand.rs), flex-basis-zero workhorse for ratio splits and full-bleed children.
- [Shrinkable](../crates/teksilo-widgets-base/src/primitives/shrinkable.rs), shrink counterpart to `Expand`: opts a child into compression (down to a `min` floor) when a stack is over-constrained. Native shrink covers single-line / ellipsis text; controls (`Button` etc.) stay rigid and overflow via [`Toolbar`](widgets/toolbar.md).
- [Padding](../crates/teksilo-widgets-base/src/primitives/padding.rs), uniform or per-edge inset around a single child (propagates flex/shrink/min).
- [Spacer](../crates/teksilo-widgets-base/src/primitives/spacer.rs), flexible empty space that consumes slack via `flex = 1.0`.
- [Divider](../crates/teksilo-widgets-base/src/primitives/divider.rs), 1 dp themed line, horizontal or vertical.
- [FixedSize](../crates/teksilo-widgets-base/src/primitives/fixed_size.rs), pins width/height regardless of parent proposal.
- [MinSize](../crates/teksilo-widgets-base/src/primitives/min_size.rs), clamps response to a floor (touch-target enforcement, etc.).
- [MaxSize](../crates/teksilo-widgets-base/src/primitives/max_size.rs), clamps response to a ceiling.
- [AspectRatio](../crates/teksilo-widgets-base/src/primitives/aspect_ratio.rs), constrains a child to a fixed width-to-height ratio.
- [AnchorLayer](../crates/teksilo-widgets-base/src/primitives/anchor_layer.rs), holds real widgets at points the app computes, over a picture, a chart, a map or a 3D view: they follow a tracked `Signal` without being rebuilt, come and go with the keys of a `Signal<Vec<K>>`, stand on a chosen side of their point, wait at the edge or go when it leaves, unless the user is working in them.
- [Switcher](../crates/teksilo-widgets-base/src/primitives/switcher.rs), shows one of N children, driven by `Signal<usize>`.
- [DeadZone](../crates/teksilo-widgets-base/src/primitives/dead_zone.rs), layout-transparent **gesture dead zone**: a press inside it never arms a drag/swipe on an ancestor. Wrap interactive controls (buttons, a `⋮` menu) inside a draggable/swipeable container (a dock-panel header, a card, a list row) so clicking them, even with click jitter, can't start the ancestor's drag. The framework counterpart of Electron's `-webkit-app-region: no-drag`; backed by the node-level `gesture_dead_zone` flag (robust by construction, not a recognizer-timing race).
- [FocusScope](../crates/teksilo-widgets-base/src/focus_scope.rs), layout-transparent **Tab traversal boundary** (lives at crate root). Scopes its descendants' `tab_index` so sibling regions don't interleave, and traps or passes Tab via `TraversalScopePolicy::{Cycle, Continue}`. See [events-and-gestures.md §6.1](events-and-gestures.md).
- [TouchTarget](../crates/teksilo-widgets-base/src/primitives/touch_target.rs), the last-resort hit-targeting mechanism: grows the layout around an undersized control to a conforming touch target, siblings reflowing, and only at `TargetDensity::Touch`. Use only when `Widget::hit_outset` (a thin grip claiming space, hit-only) and the miss-only slop pass (an isolated near-miss catch, also hit-only) aren't enough because a neighboring target leaves no space to borrow. See [density-and-targets.md](density-and-targets.md).

## Visual primitives

Direct draw surfaces with no internal composition.

- [RectWidget](../crates/teksilo-widgets-base/src/primitives/rect_widget.rs), themed rectangle (background, border, corner radius); reactive bindings.
- [TextWidget](../crates/teksilo-widgets-base/src/primitives/text_widget.rs), single-line text via the `TextBackend`; reactive content + color.
- [IconWidget](../crates/teksilo-widgets-base/src/primitives/icon_widget.rs), vector icon rendered through the path atlas; `IconMode` for tinted vs. raw.
- [ImageWidget](../crates/teksilo-widgets-base/src/primitives/image_widget.rs), bitmap with `ImageFit` (fill / contain / cover / none / scale-down).
- [LiveImage](../crates/teksilo-widgets-base/src/primitives/live_image.rs), a picture another thread rewrites many times a second (a VM screen, a video frame, a camera preview), fed through a `LiveImageSource`: a commit repaints nothing, and the window uploads what changed; windows on one GPU upload a commit once. A producer that hands over whole frames writes through a `LiveImageDiffWriter`, which commits only what changed. `LiveImageSizing`, `ImageFit`, orientation, `scaling` (`Trilinear` builds a mip chain for thumbnails), device-pixel snapping, a placeholder while not live, `pause_when_inactive`, `dim_when_disabled`, and a `LiveImageHandle` that maps widget points to source pixels.
- [ImageMask](../crates/teksilo-widgets-base/src/primitives/image_mask.rs), CPU-side anti-aliased alpha mask (`ImageMaskShape`); used by Avatar and other shaped-image patterns.
- [ValidationStrip](../crates/teksilo-widgets-text/src/primitives/validation_strip.rs), inline error/warning/success strip under a field.
- [TextInputField](../crates/teksilo-widgets-text/src/primitives/text_input_field.rs), primitive single-line editable text used inside the higher-level field widgets.
- [TwistArrow](../crates/teksilo-widgets-base/src/primitives/twist_arrow.rs), small chevron that indicates and toggles a tree node's expansion (used by `TreeView` / `TreeTableView`).

---

## Containers and chrome

Themed framing, sectioning, and window-level structure.

- [Panel](../crates/teksilo-widgets-base/src/panel.rs), themed background + border + corner radius + padding.
- [Card](../crates/teksilo-widgets-base/src/card.rs), elevated panel with shadow and optional header/footer slots.
- [GroupBox](../crates/teksilo-widgets-containers/src/group_box.rs), labelled bordered group for related controls.
- [GroupHeader](../crates/teksilo-widgets-containers/src/group_header.rs), section header (label + trailing rule line) for settings forms.
- [Toolbar](../crates/teksilo-widgets-containers/src/toolbar.rs), command bar (`ToolbarAction`/`ToolbarItem`) with **automatic overflow**: excess actions collapse into a `⌄` `MenuList` popover (Qt extension / NSToolbar overflow / WinUI CommandBar). Per-action overflow priority, `always_overflow`, toggle, pinned custom widgets, **collapsible custom widgets** (`overflow_as` menu row / `overflow_widget` live embedded control / the `ToolbarOverflow` trait), separators, flexible space, display mode, orientation, `is_overflowing()`. Full ARIA toolbar a11y (Role::Toolbar + orientation, roving tab-index + arrow nav, chevron `HasPopup::Menu`, no AT duplication of overflowed items). Its buttons take no focus from a click (`focus_on_click(false)`), so a text field keeps its caret and commits (`on_commit_fn`) before the command runs, which goes from the field. Built on `LayoutContext::measure_intrinsic`. Reference: [docs/widgets/toolbar.md](widgets/toolbar.md).
- [StatusBar](../crates/teksilo-widgets-containers/src/status_bar.rs), bottom-of-window status text strip with `Role::Status`.
- [Banner](../crates/teksilo-widgets-controls/src/banner.rs), persistent inline info / success / warning / error strip (`BannerSeverity`); `Role::Status` + `Live::Polite`.
- [DropZone](../crates/teksilo-widgets-controls/src/drop_zone.rs), standalone "drop files here" target for external (OS) drag-and-drop; `accept_extensions` filter, `allow_multiple`, `on_files_dropped` / `on_text_dropped` / `on_urls_dropped`, keyboard Browse fallback; Tier-3 `DropZoneStyle`, `Role::Group` + `Live::Polite`. See [drag-and-drop.md §11.4](drag-and-drop.md).
- [DropTarget](../crates/teksilo-widgets-controls/src/drop_target.rs), *wrapping* drop container: turns any child into a drop target without hiding it (the child stays fully visible; the highlight is a border, not a fill). Reacts to internal (typed `DragPayload`) **and** external drops; optional centered hint popup; `accept_external_*` / `accept_typed::<T>` / `accept_when` filters, `on_drop` / `on_drop_typed::<T>`, `targeted_signal` (SwiftUI `isTargeted` pattern); Tier-3 `DropTargetStyle`, `Role::Group`. See [drag-and-drop.md §11.6](drag-and-drop.md).
- [Accordion](../crates/teksilo-widgets-base/src/accordion.rs), vertically stacked collapsible sections, multiple-open allowed.
- [ToolBox](../crates/teksilo-widgets-containers/src/tool_box.rs), vertically stacked collapsible pages, exactly one expanded (Qt `QToolBox` analog).
- [ScrollArea](../crates/teksilo-widgets-base/src/scroll_area.rs), viewport with overlay or permanent scrollbars (`ScrollBarMode`, `ScrollBarPolicy`).
- [ScrollBar](../crates/teksilo-widgets-base/src/scroll_bar.rs), standalone scrollbar, drag/track-click/keyboard.
- [Splitter](../crates/teksilo-widgets-containers/src/splitter.rs), N-pane resizable splitter with draggable, collapsible dividers, per-pane stretch, and a serializable `SplitterModel`. See [docs/widgets/splitter.md](widgets/splitter.md).
- [DockingLayout](../crates/teksilo-widgets-containers/src/docking.rs), VS Code-style dockable layout: a centre slot + 4 collapsible/splittable/draggable side regions (leading/trailing/top/bottom), per-corner ownership, activity rail, drag-to-dock five-zone overlay, and a serializable `DockingModel`. See [docs/widgets/docking.md](widgets/docking.md).
- [TabWidget](../crates/teksilo-widgets-containers/src/tab_widget.rs), tab bar + content switcher; data-source-driven `TabBar<T>` underneath. See [tab-widget.md](tab-widget.md).
- [Stepper](../crates/teksilo-widgets-dialogs/src/stepper.rs), embeddable step-flow widget (Material / Ant / Flutter "stepper"): horizontal or vertical, linear or non-linear, per-step completion state.
- [Wizard](../crates/teksilo-widgets-dialogs/src/stepper/wizard.rs), thin modal launcher built on `Stepper`: a multi-step flow with header, footer, and step switching.
- [Breadcrumb](../crates/teksilo-widgets-controls/src/breadcrumb.rs), clickable path segments with chevron separators (`BreadcrumbItem`). **Automatic overflow**: when too narrow the middle crumbs collapse into a trailing-of-root `…` `MenuList` dropdown (Windows Explorer / web breadcrumb pattern) while the root + current crumb stay; `is_overflowing()` signal. RTL-aware separators (chevron mirrors). Built on `measure_intrinsic` + `MenuList::item_when`.
- [TitleBar](../crates/teksilo-widgets-containers/src/title_bar.rs), custom window title bar with drag region, resize strip, and window controls. See [title-bar.md](title-bar.md).

---

## Buttons

- [Button](../crates/teksilo-widgets-controls/src/button.rs), seven `ButtonVariant`s (Filled / Tinted / Outlined / Plain / Ghost / Link / Destructive) × five interaction states; `IconLocation` for leading/trailing icon; chrome via the `ButtonStyle` trait (see Styling status above). Reference exemplar, read the source.
- [IconButton](../crates/teksilo-widgets-controls/src/icon_button.rs), square icon-only button at five `IconButtonSize` steps (Compact / Default / Toolbar / Large / Hero). `.embedded()` mode for trailing-slot use inside fields. Includes `BuiltInIcons` factory.
- [CommandLinkButton](../crates/teksilo-widgets-controls/src/command_link_button.rs), large two-line CTA: leading icon + bold title + secondary description; flat surface.
- [PopoverButton](../crates/teksilo-widgets-controls/src/popover_widget.rs), Button preset that opens a Popover when activated (`type PopoverButton = PopoverWidget<Button>`).
- [PopoverIconButton](../crates/teksilo-widgets-controls/src/popover_widget.rs), IconButton variant of the same (`type PopoverIconButton = PopoverWidget<IconButton>`).
- [OverlayTrigger](../crates/teksilo-widgets-base/src/overlay_trigger.rs), wraps an arbitrary non-button widget (a table-header filter glyph, a tag chip) so it can drive a `PopoverWidget`: supplies the activate route, `has_popup`/`expanded` a11y annotations, and the arena `enabled` gate that `PopoverButton`/`PopoverIconButton` get from `Button`/`IconButton`.
- [SplitButton](../crates/teksilo-widgets-controls/src/split_button.rs), main action region + chevron region that opens a related-actions menu.

## Inputs and indicators

- [Checkbox](../crates/teksilo-widgets-controls/src/checkbox.rs), two-state and tristate (`CheckState`).
- [RadioButton](../crates/teksilo-widgets-controls/src/radio_button.rs), single radio, bound to a shared value via [RadioGroup](../crates/teksilo-widgets-controls/src/radio_group.rs) for mutual exclusion.
- [RadioTile](../crates/teksilo-widgets-controls/src/radio_tile.rs) / [RadioTileGroup](../crates/teksilo-widgets-controls/src/radio_tile_group.rs), "selectable card" radios: icon + title + inline radio + wrapping description. N-ary group with `TileLayout::{Row, Grid, Column, Vertical}` (equal-size cards, adaptive wrapping grid, or a compact settings list with trailing meta), a WAI-ARIA roving radiogroup keyboard, and `Role::RadioGroup` + per-tile `Role::RadioButton`.
- [Toggle](../crates/teksilo-widgets-controls/src/toggle.rs), on/off control; four `ToggleVariant`s (Switch / Pill / Square / Inset) via the `ToggleStyle` trait.
- [Slider](../crates/teksilo-widgets-controls/src/slider.rs), horizontal or vertical, optional stepping. Arrows move one `step` (1 % of the range by default), `PageUp`/`PageDown` one `page_step` (ten times that, so 10 % of the range, `QAbstractSlider::pageStep`, `GtkScale` and `<input type=range>` all agree), `Home`/`End` the bounds; both distances are published to assistive technology and `Action::SetValue` is serviced. `.value_tooltip(|v| ..)` shows the value as text by the thumb ("-3.0 dB") while the slider is hovered, dragged or focused from the keyboard, following the thumb as it moves, and publishes the same text as the accessible value; `.default_value(v)` resets to `v` on a double-click or through a "Reset to default" accessibility action. See [range-keyboard.md](range-keyboard.md).
- [SegmentedControl](../crates/teksilo-widgets-controls/src/segmented_control.rs), segmented chooser keyed by `SegmentId` (so a contributed segment can't re-point the selection); segments that don't fit overflow into a chevron menu, with the selected one always visible; `RadioGroup` AT role. See [segmented-control.md](segmented-control.md).
- [ComboBox](../crates/teksilo-widgets-collections/src/combo_box.rs), selection-only dropdown; virtualized via `ListView` past `max_visible_items`.
- [FontPicker](../crates/teksilo-widgets-collections/src/font_picker.rs), lists/searches/filters all installed fonts with per-row in-font samples; spacing + writing-system filters (off-thread coverage index). See [font-picker.md](font-picker.md).
- [ProgressBar](../crates/teksilo-widgets-controls/src/progress_bar.rs), determinate or indeterminate; linear.
- [Spinner](../crates/teksilo-widgets-controls/src/spinner.rs), circular-arc loading indicator on the shader-driven `AnimatedQuadKind::SpinnerArc` pipeline; honours `prefers-reduced-motion`.
- [Link](../crates/teksilo-widgets-controls/src/link.rs), typographic hyperlink with hover and visited states.
- [Badge](../crates/teksilo-widgets-controls/src/badge.rs), passive count/label pill.
- [Avatar](../crates/teksilo-widgets-controls/src/avatar.rs), user identity (image / initials fallback / hash-derived tint); circular / rounded-square / square shapes; presence indicator with corner positioning.

---

## Text input family

- [TextInput](../crates/teksilo-widgets-fields/src/text_input.rs), styled single-line input on top of `TextInputField`; `ValidationState`. Save its text in `on_commit_fn` (runs on a real blur and before a command from a control that takes no focus, once per edit); `on_blur_fn` only says focus left.
- [RichTextEditor](../crates/teksilo-widgets-editors/src/rich_text.rs), full editing surface with IME, formatting commands, undo/redo, intrinsic-mode sizing (`min_lines` / `max_lines`, and `fit_width` for a width that follows the text); also runs read-only as the rich-text viewer (`ScrollPolicy`).
- [CodeEditor / PlainTextEditor](../crates/teksilo-widgets-editors/src/code_editor/widget.rs), multi-line source / plain-text editors over one core: gutter, current-line band, injected language-agnostic indentation / comment / bracket handling, multiple carets, caret-anchored completion, paragraph/run accessibility. See [docs/code-editor.md](code-editor.md).
- [LogView](../crates/teksilo-widgets-editors/src/code_editor/log_view.rs), read-only, append-only, tail-following streaming view scaling to 100k+ lines via windowed layout; derived follow-tail, scrollback cap, injected per-line severity colour, windowed accessibility. See [docs/log-view.md](log-view.md).
- [SpinBox](../crates/teksilo-widgets-fields/src/spin_box.rs), numeric input with `WrapMode`, `StepType`, `ButtonLayout`, `WheelMode`, `WidthPolicy`.
- [SearchField](../crates/teksilo-widgets-fields/src/search_field.rs), TextInput preset with leading magnifier glyph and clear-X; `Role::SearchInput`.
- [PasswordField](../crates/teksilo-widgets-fields/src/password_field.rs), secure entry with an embedded reveal toggle, character masking, Caps Lock warning, and clipboard protection. `EchoMode` (Masked / NoEcho / RevealWhileTyping), `RevealMode` (Toggle / Hold / None), `AtRevealPolicy` (SwapRole / AlwaysProtected). Masks at the text-engine layer (`Role::PasswordInput`; plaintext never reaches the shaper, glyph atlas, or AT value while masked). On Linux the keys typed into it reach the AT-SPI registry without their characters (keycode and modifiers only; see `teksilo_platform::key_report`). Demo: `cargo run -p password-field`.
- [FilePickerField](../crates/teksilo-widgets-fields/src/file_picker_field.rs), TextInput + Browse button wired to the native file dialog; `FilePickerKind::OpenFile / PickFolder / SaveFile`.
- [InputDialog](../crates/teksilo-widgets-dialogs/src/input_dialog.rs), single-field input modal: title + prompt + TextInput + Cancel/OK; `on_result` delivers `Some(value)` / `None`.

### Date and time

- [Calendar](../crates/teksilo-widgets-pickers/src/calendar.rs), month grid with WAI-ARIA grid keyboard pattern; `CalendarMode::Single` / `Range` (`DateRange`); `WeekNumberDisplay` toggle. Locale-derived first day of week and format pattern.
- [DateEdit](../crates/teksilo-widgets-pickers/src/date_edit.rs), date input with trailing calendar-icon trigger; `WidthPolicy`, `ValidationBehavior`.
- [TimeEdit](../crates/teksilo-widgets-pickers/src/time_edit.rs), time input; `TimeFormat`, `SecondsMode`.
- [DateTimeEdit](../crates/teksilo-widgets-pickers/src/date_time_edit.rs), combined date + time input.
- [DateRangeEdit](../crates/teksilo-widgets-pickers/src/date_range_edit.rs), two-date range input.

### Color

- [HexColorInput](../crates/teksilo-widgets-pickers/src/hex_color_input.rs), hex code text input with live swatch.
- [ColorEdit](../crates/teksilo-widgets-pickers/src/color_edit.rs), compact color editor with swatch trigger.
- [ColorPicker](../crates/teksilo-widgets-pickers/src/color_picker.rs), full HSV picker; `ColorPickerLayout` controls panel arrangement.
- [ColorSwatch](../crates/teksilo-widgets-pickers/src/color_picker/swatch.rs), single clickable color cell (`Role::ColorWell`) for composing custom swatch rows/palettes outside the bundled grid; `Prop<Color>`-bound so it can track a live preview.

---

## Menus

- [MenuBar](../crates/teksilo-widgets-containers/src/menu_bar.rs), top-of-window menu strip; widget-based on Windows/Linux. `MenuBar::application()` shows the application menu the application tree declares with `ctx.set_application_menu(model)`, which on macOS (with `install_native_menu()`) is the system `NSMenu`; `MenuBar::from_model(..).native_on_macos(..)` gives a window a menu of its own. See [native-menu.md](native-menu.md) (on-device validation pending). `MenuBar::build` installs an `Rc<dyn MenubarDispatcher>` into [`WindowState`](../crates/teksilo-core/src/window/state.rs) on every platform so the framework can intercept **F10**, **`Alt+<letter>`**, and **bare-Alt-tap** *before* focus-based key dispatch, matching Win32's `WM_SYSKEYDOWN` semantics. Returns `MenubarAction::{OpenMenu, FocusTrigger, Intercept}`. An Alt tap counts when the window saw both the press and the release of Alt, with no other key between (`WindowState::note_alt_key_from_os`), so the release of an Alt held as the window took the focus (after Alt+F4 or Alt+Tab) is none. Mnemonic-derived chords NEVER enter `ShortcutRegistry`, by construction `ShortcutSettings` cannot list them, which is the correct behaviour (mnemonics are derived from labels, change with locale, and are not user-rebindable per Win32 / GNOME HIG).

  **macOS-specific behaviour**: the dispatcher's `Alt+<letter>` branch is compiled out on macOS because Option+letter is typing there (Option+E starts an accent, Option+F types ƒ) and the branch intercepts every Alt+letter even when no mnemonic matches, which would silently break accented and symbol input. The press itself reaches the app as the key the chord names (`Key::F`, text "ƒ"), so an `Alt+<letter>` *shortcut* does fire on macOS (see [shortcut-intent-action.md](shortcut-intent-action.md), "Option chords on macOS"). **F10**, **bare-Alt-tap → focus menubar**, and **bare-letter activation inside an open menu** all continue to work on macOS (none holds Option). Mnemonic underlines are also hidden on macOS via `cfg!(target_os = "macos")` in `MenuLabel::paint` so the UI doesn't promise a chord that won't fire. Use F10 + arrows + Enter for keyboard menu navigation, and the existing `Shortcut` system for Cmd+? accelerators.
- [MenuList](../crates/teksilo-widgets-base/src/menu_list.rs), overlay menu panel; accepts arbitrary `impl Widget` children. `MenuSeparator` for inline rules. Full keyboard suite: ArrowUp/Down + wrap, `Home`/`End`, Enter/Space activates the focused item, ArrowRight opens submenus, ArrowLeft/Esc bubble. **Type-ahead** with 500 ms default reset (`.type_ahead_timeout(d)` override), ASCII case-fold, separators skipped. **In-menu mnemonic activation**: bare letter (no modifiers) inside an open menu activates the item whose `&`-marker matches; mnemonic wins over type-ahead when both could fire. **Surface**: `.inset(dp)` sets the gap between the surface and its rows (default 4 dp; the `max_visible_items` scroll cap follows it), and `.surface_style(style)` gives one list its own `PopoverStyle` ahead of the theme's popover slot (which a `ComboBox` dropdown shares).
- [MenuItem](../crates/teksilo-widgets-base/src/menu_item.rs), keyboard-highlightable menu row with `for_shortcut(id)` for live-rebinding labels. **Modes** via builder methods:
  - `.checked(Signal<bool>)` → `Role::MenuItemCheckBox`, checkmark glyph in the leading slot, click flips the bound signal.
  - `.check_state(Signal<CheckState>)` → tri-state checkbox; click cycles Unchecked↔Checked (Indeterminate is external-source-only per Windows convention); rendered glyph: check / dash / spacer.
  - `.radio(value, Signal<usize>)` → `Role::MenuItemRadio`, filled-dot glyph when `selected == value`. Radio items in the same `MenuList` auto-group via `Signal::same` and announce "2 of N" via `push_to_radio_group`.
  - `.reflect_checked(..)` / `.reflect_radio(value, Signal<usize>)` → the same roles, glyphs and grouping, read-only: activation does not write the signal, so the item's `on_activate` changes the state through whatever owns it.

  All four (icon / check / tristate / radio) are mutually exclusive, a `debug_assert!` fires if both `.icon(...)` and a check/radio mode are set. AT state mirrors [`Checkbox`](../crates/teksilo-widgets-controls/src/checkbox.rs) exactly: `set_toggled(bool)` for binary, `inner_mut().set_toggled(Toggled::Mixed)` for Indeterminate.
- **Mnemonics** use the in-string Windows / Qt `&` convention: `&Save` underlines 'S' when Alt is held; `&&` produces a literal `&`. [`MenuLabel`](../crates/teksilo-widgets-base/src/menu_item/menu_label.rs) (private leaf widget) renders the underline via `canvas.draw_underline` gated on [`WindowState::alt_down`](../crates/teksilo-core/src/window/state.rs); the AT name strips the `&`, and the mnemonic letter is written to `inner_mut().set_access_key("S")` for Windows Narrator. Parser at [`mnemonic.rs`](../crates/teksilo-widgets-base/src/menu_item/mnemonic.rs).
- **Safe-triangle submenu hover gate**: the mechanism lives in [`teksilo-core::overlay::safe_triangle`](../crates/teksilo-core/src/overlay/safe_triangle.rs), not in the widget, since both a sibling row's hover-switch and the overlay's own `PointerLeave` dismissal grace must honour the same region. The trigger arms the region from its hover-leave (`ctx.arm_overlay_safe_region(sub_id)`); sibling rows read it via `ctx.pointer_in_overlay_safe_region(content_id)`. The enclosing MenuList's [`SafeTriangleState`](../crates/teksilo-widgets-base/src/menu_list.rs) now tracks only *which* submenu is open. A sibling submenu trigger's hover-switch instead calls `ctx.show_overlay_after_replacing_siblings(...)`, which dismisses the open sibling only when the new submenu opens, so a pointer merely crossing the row costs nothing.

## Overlays and dialogs

See [tooltips.md](tooltips.md) for the tooltip system.

- [TooltipWidget](../crates/teksilo-widgets-base/src/tooltip.rs), plain, rich, or composite tooltips (three tiers, per-anchor mutual exclusion); sticky-on-dwell promotion to non-modal `Role::Dialog`; `TooltipRegistry` for app-wide reuse. Rich tier carries inline markup + shortcut chip + "more" disclosure; composite tier ([`CompositeTooltipWidget`](../crates/teksilo-widgets-base/src/tooltip/composite.rs)) hosts an arbitrary widget tree (CK3-style: tabbed sections, charts, progress bars).
- [Popover](../crates/teksilo-widgets-controls/src/popover_widget.rs), anchored overlay accepting arbitrary `impl Widget` content; configurable placement, dismissal, optional caret.
- [CommandPalette](../crates/teksilo-widgets-dialogs/src/command_palette.rs), type-to-run access to every registered command. Application-agnostic: its content is the tree's `ShortcutRegistry`, so a command becomes searchable just by registering it (bound to a keystroke or not); activating a row sends the same intent a menu row or chord would. `CommandPalette::new().present(ctx)` shows it near the top of the window, dismissed by Escape or an outside click; a command runs in whatever the palette was opened over.
- [Dialog](../crates/teksilo-widgets-dialogs/src/dialog.rs), modal dialog frame; `DialogContent` / `ModalContainer` for content + presentation.
- [MessageBox](../crates/teksilo-widgets-dialogs/src/message_box.rs), predefined info/warning/error/question modals (`MessageBoxSeverity`); semantic-role buttons (`ButtonRole`, `StandardButton`, `MessageBoxButton`, `MessageBoxButtons`) with platform-aware ordering; result via `MessageBoxResult`.
- [Snackbar](../crates/teksilo-widgets-dialogs/src/snackbar.rs), queued auto-dismissing toast with animated slide-in.
- [Toast](../crates/teksilo-widgets-dialogs/src/toast.rs), stackable, action-rich, severity-aware floating notification (`info` / `success` / `warning` / `error` / `loading`); link + button actions; `Toast::id` update-in-place; persistent archive backing; corner-anchored hover-pause stack. The "upgrade path" from `Snackbar`. Full reference: [widgets/toast.md](widgets/toast.md).
- [ToastHost](../crates/teksilo-widgets-dialogs/src/toast/host.rs), per-window invisible widget owning the toast queue + per-frame timer + hover-pause; mounted by `install_toast`.
- [NotificationLog](../crates/teksilo-widgets-dialogs/src/notification/log.rs), archive UI: mark-all-read / clear toolbar + day-bucket section headers (Today / Yesterday / This week / Earlier) + replayable action buttons.
- [NotificationCenterButton](../crates/teksilo-widgets-dialogs/src/notification/center_button.rs), bell icon + live unread-count badge + popover containing a `NotificationLog`. Marks-all-read on popover open.
- [NotificationLogDialog](../crates/teksilo-widgets-dialogs/src/notification/log_dialog.rs), one-liner `::show(archive, ctx)` modal preset.
- [Shadow](../crates/teksilo-widgets-base/src/shadow.rs), drop-shadow primitive used by elevated surfaces (`AttachedSide` for one-sided shadows).

---

## Data-driven widgets

Backed by the `teksilo-data` reactive collections. See [data-models.md](data-models.md) for the underlying `ListModel<T>` / `TreeModel<T>` / `SelectionModel` / sort-filter projections. All five (ListView/TreeView/TableView/TreeTableView/GridView) share cross-widget row-drag export machinery, `ActivateOn`, `ViewId`, `RowDragData<T>`, in [data_views.rs](../crates/teksilo-widgets-collections/src/data_views.rs); see [drag-and-drop.md §12](drag-and-drop.md).

- [Repeater](../crates/teksilo-widgets-collections/src/repeater.rs), non-virtualized siblings driven by `ListModel<T>` change notifications; for small bounded collections.
- [ListView](../crates/teksilo-widgets-collections/src/list_view.rs), virtualized vertical list for large/unbounded collections. Optional sections (`.sections(provider)`, the same `SectionProvider` / `grouping_sections` as `GridView`): a full-width header row above each group (`.section_header_delegate`, `.section_header_height`), virtualized and counted in the scroll extent in all three row-height modes, with the current group's header pinned at the top by `.pinned_section_headers(true)`. Indices stay item indices everywhere (selection, activation, keyboard, drag and drop); headers are `Role::Heading` nodes between the `Role::ListBoxOption` rows.
- [GridView](../crates/teksilo-widgets-collections/src/grid_view.rs), virtualized **2D tile grid** (photo-gallery / icon-view / collection-view) bound to `ListModel<T>` / `ListDataSource`. Pluggable `GridLayoutStrategy`: `UniformGrid` (fixed size / fixed column count / adaptive min-width), `VariableRowGrid` (rows sized to tallest tile, auto-measure + scroll-anchoring or exact `.item_height`), `VirtualizedMasonry` (Pinterest waterfall). Flat `SelectionModel` (Single/Multi) with click/Ctrl/Shift + rubber-band marquee, full 2D keyboard nav (arrows / Home-End / PageUp-Down / type-ahead / Alt+Arrow reorder), drag-to-reorder routed through the source's `drag`/`can_accept`/`accept_drop` (+ `on_item_drop` escape hatch for foreign payloads), per-tile activation + context menu, sections (`grouping_sections`) with sticky pinned headers, empty/loading states, source-driven lazy loading (`request_window` + `can_fetch_more`/`fetch_more` + placeholder rows), and `Role::Grid > Role::GridCell` accessibility. See [grid-view.md](grid-view.md); demo `cargo run -p grid-view`.
- [TreeView](../crates/teksilo-widgets-collections/src/tree_view.rs), hierarchical list with twist-arrow expand/collapse. The 4-arg [`new_with_context`](../crates/teksilo-widgets-collections/src/tree_view.rs) variant passes a `TreeRowContext` carrying a one-line `toggle_callback()` for chevron wiring.
- [StandardListItem](../crates/teksilo-widgets-collections/src/standard_item.rs), canonical row layout for `ListView` delegates: `[checkbox?] [leading_slot?] [center_slot?] [label] [Spacer] [trailing_slot?]`, plus an optional subtitle line with its own `[subtitle_leading_slot?] [subtitle] [Spacer] [subtitle_trailing_slot?]`. Selection / hover / pressed background routes through `SurfaceRole::Selected` / `AccentSubtle` / `Pressed` (theme-driven, rounded `item_corner_radius: 8.0`, mirrors `MenuItem` / `ComboBox`). Optional two-state (`Signal<bool>`) or tri-state (`Signal<CheckState>`) checkbox at the start of the row, independent of row selection. See the worked example in [examples/data_collections/src/main.rs](../examples/data_collections/src/main.rs).
- [StandardTreeItem](../crates/teksilo-widgets-collections/src/standard_item.rs), `StandardListItem` plus depth-driven indent and a chevron column (always reserved, even for leaves, so labels at the same depth align). `.from_entry(&FlatEntry)` sets depth + has_children + is_expanded in one call; `.on_chevron_toggle(...)` / `.on_chevron_toggle_rc(...)` wires the chevron tap to a `TreeSliceHandle::toggle_expand` callback (cleanest with `TreeView::new_with_context`); `.on_checkbox_toggle(...)` is the row checkbox's, forwarded to the embedded `Checkbox::on_change`.
- [TableView](../crates/teksilo-widgets-collections/src/table_view.rs), multi-column, virtualized; sort/filter via `SortFilterListModel`, drag-resize and drag-reorder columns, pinned Leading/Trailing, cell + row selection, edit hooks, row drag-drop reorder, full `Role::Table` AT tree. See [table-view.md](table-view.md).
- [TreeTableView](../crates/teksilo-widgets-collections/src/tree_table_view.rs), hierarchical multi-column variant of TableView; `Role::TreeGrid`. Optional full-width group rows (`.full_width_row(..)` + `.full_width_row_delegate(..)`: one cell across every column, still a selectable, expandable, draggable row of the tree) and pinned ancestor rows (`.pinned_ancestors(depth)`: the groups above the first visible row stay under the header, pushed up as the next one arrives). See [table-view.md](table-view.md#group-rows-and-pinned-ancestors-treetableview).

Worked TreeView delegate using both new pieces:

```rust
let tree_checks: TreeCheckedModel<Item> = state.app_state();
TreeView::new_with_context(model, move |item, entry, selected, ctx| {
    let mut row = StandardTreeItem::new(lit!(&item.title))
        .from_entry(entry)
        .selected(selected)
        .on_chevron_toggle_rc(ctx.toggle_callback());
    if entry.has_children {
        row = row.tristate_checkbox(tree_checks.signal_for(entry.node_id));
    }
    Box::new(row)
})
```

## Charts: `crates/teksilo-charts/src/`

Sits at the same tier as `teksilo-widgets` (no dep on widgets). Series
data is a [`ChartModel<T>`](../crates/teksilo-data/src/chart_model.rs)
(`teksilo-data`, see [data-models.md](data-models.md)), not a `Prop`/
`Signal`-bound `Vec`. See [charts.md](charts.md).

- [BarChart](../crates/teksilo-charts/src/bar_chart.rs), vertical or horizontal bars; single or grouped series; optional value labels, axis labels, grid lines, hover tooltips.
- [LineChart](../crates/teksilo-charts/src/line_chart.rs), points connected by polylines; single or multiple series; optional area fill; hover tooltips on data points.
- [PieChart](../crates/teksilo-charts/src/pie_chart.rs), pie + donut variants; donut variant has a center slot.

All three sit on the Tier-3 styling ladder via
[`ChartStyle`](../crates/teksilo-core/src/styles/chart_style.rs)
(`.style(...)` / `theme.style_slots.chart`), an all-recipe trait
distinct from the widget world's `make_*(cfg, ctx) -> WidgetId`
traits; its default `RecipeChartStyle` lives in `teksilo-charts`
itself, not in a widget crate's `styles` module (see
[styling-system.md](charts.md)).
Gridlines support dashed/dotted patterns (theme-wide via a custom
`ChartStyle`, or per-axis via `AxisConfig::gridline_dash`); area and
donut fills support gradients. Full reference:
[charts.md §11](charts.md).

Shared infrastructure ([axis.rs](../crates/teksilo-charts/src/axis.rs), [legend.rs](../crates/teksilo-charts/src/legend.rs), [palette.rs](../crates/teksilo-charts/src/palette.rs), [layout.rs](../crates/teksilo-charts/src/layout.rs), [hit.rs](../crates/teksilo-charts/src/hit.rs)) is reused across all three; `ChartSeries<T>` / `ChartDatum<T>` construction DTOs live in `teksilo-data` and are re-exported from `teksilo_charts`.

---

## Animation wrappers: `crates/teksilo-widgets-base/src/animations/`

Wrappers that animate a child subtree without the caller managing scheduler state. See [animation.md](animation.md) for `Signal<f32>::animate_to` and the underlying scheduler.

- [Fade](../crates/teksilo-widgets-base/src/animations/fade.rs), opacity tween 0↔1; layout-transparent.
- [Pulse](../crates/teksilo-widgets-base/src/animations/pulse.rs), sine-driven looping opacity oscillation (recording-indicator pattern).
- [Cycle](../crates/teksilo-widgets-base/src/animations/cycle.rs), cycles through children on a fixed period.
- [Crossfade](../crates/teksilo-widgets-base/src/animations/crossfade.rs), keyed builder; old fades to new on key change.
- [Collapse](../crates/teksilo-widgets-base/src/animations/collapse.rs), height-collapse tween used by Accordion and disclosure patterns.
- [Unroll](../crates/teksilo-widgets-base/src/animations/unroll.rs), the horizontal sibling of `Collapse`: a width-unroll tween for side panels and inline reveals.
- [SmoothSize](../crates/teksilo-widgets-base/src/animations/smooth_size.rs), auto-sizes to the child's intrinsic size and animates every change (`SmoothSizeAxes`).
- [Slide](../crates/teksilo-widgets-base/src/animations/slide.rs), slides a child in/out from a chosen edge (`SlideEdge`); layout-stable.
- [Shake](../crates/teksilo-widgets-base/src/animations/shake.rs), damped horizontal oscillation triggered by a `Signal<u32>` bump (invalid-input feedback).
- [Scale](../crates/teksilo-widgets-base/src/animations/scale.rs), uniform 2D scale 0↔1 (`ScaleOrigin`); visual-only by default, optional layout-driving mode.
- [Rotate](../crates/teksilo-widgets-base/src/animations/rotate.rs), rotates a child subtree by a `Prop<f32>` angle in radians.
- [Blur](../crates/teksilo-widgets-base/src/animations/blur.rs), Gaussian-equivalent blur on the child subtree via dual-Kawase chain; sub-perceptual radii are zero-cost.

---

## Settings widgets

Pre-built UI for common app-level concerns.

- [ShortcutSettings](../crates/teksilo-widgets-dialogs/src/shortcut_settings.rs), full keyboard-shortcut rebind UI: chords drawn as key caps that record a new chord when clicked, search by name or by keys, confirmation before a chord moves from another command, per-row and global reset, one Tab stop with arrow-key navigation. See [shortcut-intent-action.md](shortcut-intent-action.md).
- [PrivacySettings](../crates/teksilo-widgets-dialogs/src/privacy_settings.rs) **(`telemetry` feature)**, consent toggles for telemetry adapters; ties into the [telemetry.md](telemetry.md) consent gate.
- [TextScaleControl](../crates/teksilo-widgets-fields/src/text_scale_control.rs), a specialized `SpinBox` (80 %–200 %) for the global "grow all text" accessibility setting; binds the persisted `TEXT_SCALE_KEY`, applies app-wide on edit. See [text-scale.md](text-scale.md).
- [ThemeSwitcher](../crates/teksilo-widgets-dialogs/src/theme_switcher.rs), drop-in app-theme picker for settings screens & toolbars (native / OS-follow themes, persistence); applies app-wide on select.
- [LanguageSwitcher](../crates/teksilo-widgets-dialogs/src/language_switcher.rs), drop-in UI-language picker for settings screens; switches the active locale app-wide. See [i18n.md](i18n.md).

---

## Cross-references

- Layout protocol and slack distribution: [layout-primitives.md](layout-primitives.md)
- Events, gestures, focus, attached handlers: [events-and-gestures.md](events-and-gestures.md)
- Accessibility overrides on every widget: [accessibility-overrides.md](accessibility-overrides.md)
- Animation scheduler and `MotionTokens`: [animation.md](animation.md)
- Theming and role-based color resolution: [reactive-theme.md](reactive-theme.md)
- Drag and drop integration: [drag-and-drop.md](drag-and-drop.md)
- Settings persistence (`SettingsStore`, `SettingsFile<T>`, `MruList<T>`): [settings.md](settings.md)
- Global text-scale accessibility setting (`TextScaleControl`, `ctx.text_scale`, `follow_text_scale`): [text-scale.md](text-scale.md)
- i18n (`tr!`, `tr_signal!`, locale-aware formatting): [i18n.md](i18n.md)
- Shortcuts / intents / actions: [shortcut-intent-action.md](shortcut-intent-action.md)
- Multi-window orchestration: [multi-window.md](multi-window.md)
- Inspector for runtime introspection: [inspector.md](inspector.md)
- Framework internals (Canvas, rendering pipeline, threading, testability): [architecture.md](architecture.md)
- Full per-widget API extraction: `python3 tools/extract_widget_api.py <Widget…>` or `--all`
