# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Esperanto messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/eo.ftl says
# how an application registers and overrides it.

# ThemeSwitcher / FontPicker.
font-picker-label = Tiparo
font-picker-placeholder = Elektu tiparon…

grid-view-selection-count =
    { $count ->
        [0] Neniu ero elektita
        [one] 1 ero elektita
       *[other] { $count } eroj elektitaj
    }

grid-view-detail-name = Detaloj de ero { $position }

list-view-row-actions-hint = Premu { $enter } por redakti la vicon. { $exit } revenas al la listo.

data-view-move-submenu = Movi
data-view-move-up = Movi supren
data-view-move-down = Movi suben
data-view-move-to-top = Movi al la supro
data-view-move-to-bottom = Movi al la malsupro
data-view-move-left = Movi maldekstren
data-view-move-right = Movi dekstren
data-view-move-to-start = Movi al la komenco
data-view-move-to-end = Movi al la fino
data-view-move-into-previous = Movi en la antaŭan
data-view-move-out-one-level = Movi unu nivelon eksteren
a11y-data-view-moved-to-position = { $name } movita al { $position } el { $count }
a11y-data-view-moved-to-position-unnamed = Movita al { $position } el { $count }
a11y-data-view-moved-to-level = { $name } movita al nivelo { $level }
a11y-data-view-moved-to-level-unnamed = Movita al nivelo { $level }

table-header-filter-trigger = Filtri { $column }
