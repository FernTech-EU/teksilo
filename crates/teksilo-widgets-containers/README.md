<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-containers

The layout containers and window chrome of the Teksilo widget library:
`TabWidget` and `TabBar`, `DockingLayout`, `Splitter`, `ToolBox`, `Toolbar`,
`MenuBar`, `TitleBar` with its window controls and frame, `StatusBar`,
`GroupBox` and `GroupHeader`, and the tab and splitter recipe styles. They are
built from the base layer of `teksilo-widgets-base`, the controls of
`teksilo-widgets-controls` and the data views of
`teksilo-widgets-collections`.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::tab_widget::TabWidget` for example. The split
into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
