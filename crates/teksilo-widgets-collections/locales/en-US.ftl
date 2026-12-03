# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the English (source language) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/en-US.ftl says
# how an application registers and overrides it.

# FontPicker widget. See crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Font
font-picker-placeholder = Select a font…

# Said when a click, a key or a marquee changes how many tiles of a GridView
# are selected, and carried as the grid's value. See
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] No item selected
        [one] 1 item selected
       *[other] { $count } items selected
    }

# The accessible name of a GridView detail band whose tile has no name of
# its own to lend, because it has scrolled out of the realized window and
# the application gives no tile label. $position is the tile's place in
# the grid, counting from 1. See crates/teksilo-widgets-collections/src/grid_view/detail.rs.
grid-view-detail-name = Details of item { $position }

# ListView in action mode (`RowKeyboard::Actions`): the description of a
# row holding a control. $enter is the key that moves focus into the row
# (F2, or Enter when the list has no activation), $exit is Escape, both named
# as this platform and locale name keys. See
# crates/teksilo-widgets-collections/src/list_item_a11y.rs.
list-view-row-actions-hint = Press { $enter } to edit the row. { $exit } returns to the list.

# Moving a row, a tile or a tab without dragging it (data views, tab strips).
# The submenu, in a row's or tab's context menu, that holds the commands moving it.
data-view-move-submenu = Move
data-view-move-up = Move Up
data-view-move-down = Move Down
data-view-move-to-top = Move to Top
data-view-move-to-bottom = Move to Bottom
data-view-move-left = Move Left
data-view-move-right = Move Right
data-view-move-to-start = Move to Start
data-view-move-to-end = Move to End
# Makes a tree row a child of the row above it (indent).
data-view-move-into-previous = Move Into Previous
# Makes a tree row the next sibling of its parent (outdent).
data-view-move-out-one-level = Move Out One Level
# Announced after a row or tab moved: $name is its text, $position its new place, $count how many there are.
a11y-data-view-moved-to-position = { $name } moved to { $position } of { $count }
a11y-data-view-moved-to-position-unnamed = Moved to { $position } of { $count }
# Announced after a tree row moved in or out: $level is its new depth, 1 at the top.
a11y-data-view-moved-to-level = { $name } moved to level { $level }
a11y-data-view-moved-to-level-unnamed = Moved to level { $level }

# The name of a table header's filter button: $column is the column's title.
table-header-filter-trigger = Filter by { $column }
