<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-collections

The data views of the Teksilo widget library: `ListView`, `TreeView`,
`TableView`, `TreeTableView`, `GridView` and `Repeater`, the standard rows
(`StandardListItem`, `StandardTreeItem`), the list-backed `ComboBox` and
`FontPicker`, the row infrastructure they share (row metrics and offsets, row
moves, keyboard navigation, type-ahead, tree expansion) and their recipe
styles. They are built from the base layer of `teksilo-widgets-base`, the
controls of `teksilo-widgets-controls` and the text field of
`teksilo-widgets-fields`.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::table_view::TableView` for example. The split
into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
