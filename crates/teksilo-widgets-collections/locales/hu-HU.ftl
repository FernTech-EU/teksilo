# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Hungarian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/hu-HU.ftl says
# how an application registers and overrides it.

# FontPicker widget. Lásd crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Betűtípus
font-picker-placeholder = Válasszon betűtípust…

# Csempés rács. Lásd en-US.ftl a teljes kontextusért és
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Nincs kiválasztott elem
        [one] 1 elem kiválasztva
       *[other] { $count } elem kiválasztva
    }

grid-view-detail-name = { $position }. elem részletei

list-view-row-actions-hint = A sor szerkesztéséhez nyomja meg a { $enter } billentyűt. A { $exit } visszavisz a listához.

data-view-move-submenu = Áthelyezés
data-view-move-up = Mozgatás felfelé
data-view-move-down = Mozgatás lefelé
data-view-move-to-top = Mozgatás a tetejére
data-view-move-to-bottom = Mozgatás az aljára
data-view-move-left = Mozgatás balra
data-view-move-right = Mozgatás jobbra
data-view-move-to-start = Mozgatás az elejére
data-view-move-to-end = Mozgatás a végére
data-view-move-into-previous = Áthelyezés az előzőbe
data-view-move-out-one-level = Áthelyezés egy szinttel feljebb
a11y-data-view-moved-to-position = { $name } áthelyezve: { $position }. / { $count }
a11y-data-view-moved-to-position-unnamed = Áthelyezve: { $position }. / { $count }
a11y-data-view-moved-to-level = { $name } áthelyezve a(z) { $level }. szintre
a11y-data-view-moved-to-level-unnamed = Áthelyezve a(z) { $level }. szintre

table-header-filter-trigger = { $column } szűrése
