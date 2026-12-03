<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-base

The base layer of the Teksilo widget library: layout and rendering primitives
(`HStack`, `VStack`, `ZStack`, `Grid`, `TextWidget`, `IconWidget`,
`LiveImage`, ...), scrolling (`ScrollArea`, `ScrollBar`), the animation
wrappers, surfaces (`Panel`, `Card`, `PopoverSurface`, the modal scrim), the
tooltip system, popup menus and the application menu model.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::primitives::HStack` for example. The split
into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
