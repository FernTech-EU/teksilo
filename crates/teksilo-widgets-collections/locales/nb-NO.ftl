# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Norwegian Bokmal messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/nb-NO.ftl says
# how an application registers and overrides it.

# Widgeten FontPicker. Se crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Skrift
font-picker-placeholder = Velg en skrift…

# Flisrutenett. Se en-US.ftl for full kontekst og
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Ingen elementer valgt
        [one] 1 element valgt
       *[other] { $count } elementer valgt
    }

grid-view-detail-name = Detaljer for element { $position }

list-view-row-actions-hint = Trykk { $enter } for å redigere raden. { $exit } går tilbake til listen.

data-view-move-submenu = Flytt
data-view-move-up = Flytt opp
data-view-move-down = Flytt ned
data-view-move-to-top = Flytt øverst
data-view-move-to-bottom = Flytt nederst
data-view-move-left = Flytt til venstre
data-view-move-right = Flytt til høyre
data-view-move-to-start = Flytt til starten
data-view-move-to-end = Flytt til slutten
data-view-move-into-previous = Flytt inn i forrige
data-view-move-out-one-level = Flytt ut ett nivå
a11y-data-view-moved-to-position = { $name } flyttet til plass { $position } av { $count }
a11y-data-view-moved-to-position-unnamed = Flyttet til plass { $position } av { $count }
a11y-data-view-moved-to-level = { $name } flyttet til nivå { $level }
a11y-data-view-moved-to-level-unnamed = Flyttet til nivå { $level }

table-header-filter-trigger = Filtrer { $column }
