<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-controls

The self-contained interactive controls of the Teksilo widget library:
`Button`, `IconButton`, `CommandLinkButton`, `SplitButton`, the popover
buttons, `Checkbox`, `RadioButton` and `RadioGroup`, `RadioTile` and
`RadioTileGroup`, `Toggle`, `Slider`, `SegmentedControl`, `Link`, `Badge`,
`Avatar`, `ProgressBar`, `Spinner`, `Breadcrumb`, `Banner`, `DropZone` and
`DropTarget`, with their recipe styles.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::button::Button` for example. The split into
several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
