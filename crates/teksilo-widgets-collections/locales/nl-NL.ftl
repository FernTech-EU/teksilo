# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Dutch messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/nl-NL.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Zie crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Lettertype
font-picker-placeholder = Kies een lettertype…

# Tegelraster. Zie en-US.ftl voor de volledige context en
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Geen item geselecteerd
        [one] 1 item geselecteerd
       *[other] { $count } items geselecteerd
    }

grid-view-detail-name = Details van item { $position }

list-view-row-actions-hint = Druk op { $enter } om de rij te bewerken. { $exit } keert terug naar de lijst.

data-view-move-submenu = Verplaatsen
data-view-move-up = Omhoog verplaatsen
data-view-move-down = Omlaag verplaatsen
data-view-move-to-top = Naar boven verplaatsen
data-view-move-to-bottom = Naar onder verplaatsen
data-view-move-left = Naar links verplaatsen
data-view-move-right = Naar rechts verplaatsen
data-view-move-to-start = Naar het begin verplaatsen
data-view-move-to-end = Naar het einde verplaatsen
data-view-move-into-previous = In vorige verplaatsen
data-view-move-out-one-level = Eén niveau omhoog verplaatsen
a11y-data-view-moved-to-position = { $name } verplaatst naar positie { $position } van { $count }
a11y-data-view-moved-to-position-unnamed = Verplaatst naar positie { $position } van { $count }
a11y-data-view-moved-to-level = { $name } verplaatst naar niveau { $level }
a11y-data-view-moved-to-level-unnamed = Verplaatst naar niveau { $level }

table-header-filter-trigger = { $column } filteren
