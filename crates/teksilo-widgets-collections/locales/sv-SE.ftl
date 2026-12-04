# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Swedish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/sv-SE.ftl says
# how an application registers and overrides it.

# Widgeten FontPicker. Se crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Teckensnitt
font-picker-placeholder = Välj ett teckensnitt…

# Rutnät med paneler. Se en-US.ftl för fullständig kontext och
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Inget objekt valt
        [one] 1 objekt valt
       *[other] { $count } objekt valda
    }

grid-view-detail-name = Detaljer för objekt { $position }

list-view-row-actions-hint = Tryck på { $enter } för att redigera raden. { $exit } återgår till listan.

data-view-move-submenu = Flytta
data-view-move-up = Flytta upp
data-view-move-down = Flytta ned
data-view-move-to-top = Flytta överst
data-view-move-to-bottom = Flytta nederst
data-view-move-left = Flytta åt vänster
data-view-move-right = Flytta åt höger
data-view-move-to-start = Flytta till början
data-view-move-to-end = Flytta till slutet
data-view-move-into-previous = Flytta in i föregående
data-view-move-out-one-level = Flytta ut en nivå
a11y-data-view-moved-to-position = { $name } flyttad till plats { $position } av { $count }
a11y-data-view-moved-to-position-unnamed = Flyttad till plats { $position } av { $count }
a11y-data-view-moved-to-level = { $name } flyttad till nivå { $level }
a11y-data-view-moved-to-level-unnamed = Flyttad till nivå { $level }

table-header-filter-trigger = Filtrera { $column }
