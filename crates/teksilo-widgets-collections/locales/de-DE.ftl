# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the German messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/de-DE.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Siehe crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Schriftart
font-picker-placeholder = Schriftart auswählen…

# Kachelraster. Siehe en-US.ftl für den vollständigen Kontext und
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Kein Element ausgewählt
        [one] 1 Element ausgewählt
       *[other] { $count } Elemente ausgewählt
    }

grid-view-detail-name = Details zu Element { $position }

list-view-row-actions-hint = Drücken Sie { $enter }, um die Zeile zu bearbeiten. { $exit } kehrt zur Liste zurück.

data-view-move-submenu = Verschieben
data-view-move-up = Nach oben verschieben
data-view-move-down = Nach unten verschieben
data-view-move-to-top = Ganz nach oben verschieben
data-view-move-to-bottom = Ganz nach unten verschieben
data-view-move-left = Nach links verschieben
data-view-move-right = Nach rechts verschieben
data-view-move-to-start = An den Anfang verschieben
data-view-move-to-end = An das Ende verschieben
data-view-move-into-previous = In das vorherige verschieben
data-view-move-out-one-level = Eine Ebene höher verschieben
a11y-data-view-moved-to-position = { $name } an Position { $position } von { $count } verschoben
a11y-data-view-moved-to-position-unnamed = An Position { $position } von { $count } verschoben
a11y-data-view-moved-to-level = { $name } auf Ebene { $level } verschoben
a11y-data-view-moved-to-level-unnamed = Auf Ebene { $level } verschoben

table-header-filter-trigger = { $column } filtern
