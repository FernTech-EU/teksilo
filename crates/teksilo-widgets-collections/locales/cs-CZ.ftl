# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Czech messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/cs-CZ.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Viz crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Písmo
font-picker-placeholder = Vyberte písmo…

# Mřížka dlaždic. Viz en-US.ftl pro úplný kontext a
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Není vybrána žádná položka
        [one] Vybrána 1 položka
        [few] Vybrány { $count } položky
        [many] Vybráno { $count } položky
       *[other] Vybráno { $count } položek
    }

grid-view-detail-name = Podrobnosti položky { $position }

list-view-row-actions-hint = Stisknutím { $enter } upravíte řádek. { $exit } se vrátí do seznamu.

data-view-move-submenu = Přesunout
data-view-move-up = Přesunout nahoru
data-view-move-down = Přesunout dolů
data-view-move-to-top = Přesunout úplně nahoru
data-view-move-to-bottom = Přesunout úplně dolů
data-view-move-left = Přesunout doleva
data-view-move-right = Přesunout doprava
data-view-move-to-start = Přesunout na začátek
data-view-move-to-end = Přesunout na konec
data-view-move-into-previous = Přesunout do předchozího
data-view-move-out-one-level = Přesunout o úroveň výš
a11y-data-view-moved-to-position = { $name } přesunuto na pozici { $position } z { $count }
a11y-data-view-moved-to-position-unnamed = Přesunuto na pozici { $position } z { $count }
a11y-data-view-moved-to-level = { $name } přesunuto na úroveň { $level }
a11y-data-view-moved-to-level-unnamed = Přesunuto na úroveň { $level }

table-header-filter-trigger = Filtrovat { $column }
