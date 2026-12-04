# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Romanian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ro-RO.ftl says
# how an application registers and overrides it.

# Widgetul FontPicker. Vezi crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Font
font-picker-placeholder = Alegeți un font…

# Grilă de dale. Vezi en-US.ftl pentru contextul complet și
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Niciun element selectat
        [one] Un element selectat
        [few] { $count } elemente selectate
       *[other] { $count } de elemente selectate
    }

grid-view-detail-name = Detaliile elementului { $position }

list-view-row-actions-hint = Apăsați { $enter } pentru a edita rândul. { $exit } revine la listă.

data-view-move-submenu = Mută
data-view-move-up = Mută în sus
data-view-move-down = Mută în jos
data-view-move-to-top = Mută sus de tot
data-view-move-to-bottom = Mută jos de tot
data-view-move-left = Mută la stânga
data-view-move-right = Mută la dreapta
data-view-move-to-start = Mută la început
data-view-move-to-end = Mută la sfârșit
data-view-move-into-previous = Mută în cel anterior
data-view-move-out-one-level = Mută un nivel mai sus
a11y-data-view-moved-to-position = { $name } mutat pe poziția { $position } din { $count }
a11y-data-view-moved-to-position-unnamed = Mutat pe poziția { $position } din { $count }
a11y-data-view-moved-to-level = { $name } mutat la nivelul { $level }
a11y-data-view-moved-to-level-unnamed = Mutat la nivelul { $level }

table-header-filter-trigger = Filtrează { $column }
