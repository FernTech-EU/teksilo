# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Danish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/da-DK.ftl says
# how an application registers and overrides it.

# FontPicker-widget. Se crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Skrifttype
font-picker-placeholder = Vælg en skrifttype…

# Flisegitter. Se en-US.ftl for den fulde kontekst og
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Intet element valgt
        [one] 1 element valgt
       *[other] { $count } elementer valgt
    }

grid-view-detail-name = Detaljer for element { $position }

list-view-row-actions-hint = Tryk på { $enter } for at redigere rækken. { $exit } vender tilbage til listen.

data-view-move-submenu = Flyt
data-view-move-up = Flyt op
data-view-move-down = Flyt ned
data-view-move-to-top = Flyt øverst
data-view-move-to-bottom = Flyt nederst
data-view-move-left = Flyt til venstre
data-view-move-right = Flyt til højre
data-view-move-to-start = Flyt til starten
data-view-move-to-end = Flyt til slutningen
data-view-move-into-previous = Flyt ind i forrige
data-view-move-out-one-level = Flyt ét niveau ud
a11y-data-view-moved-to-position = { $name } flyttet til plads { $position } af { $count }
a11y-data-view-moved-to-position-unnamed = Flyttet til plads { $position } af { $count }
a11y-data-view-moved-to-level = { $name } flyttet til niveau { $level }
a11y-data-view-moved-to-level-unnamed = Flyttet til niveau { $level }

table-header-filter-trigger = Filtrer { $column }
