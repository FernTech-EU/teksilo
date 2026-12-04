# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Italian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/it-IT.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Vedi crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Carattere
font-picker-placeholder = Scegli un carattere…

# Griglia di riquadri. Vedi en-US.ftl per il contesto completo e
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Nessun elemento selezionato
        [one] 1 elemento selezionato
        [many] { $count } di elementi selezionati
       *[other] { $count } elementi selezionati
    }

grid-view-detail-name = Dettagli dell'elemento { $position }

list-view-row-actions-hint = Premi { $enter } per modificare la riga. { $exit } torna all'elenco.

data-view-move-submenu = Sposta
data-view-move-up = Sposta su
data-view-move-down = Sposta giù
data-view-move-to-top = Sposta in cima
data-view-move-to-bottom = Sposta in fondo
data-view-move-left = Sposta a sinistra
data-view-move-right = Sposta a destra
data-view-move-to-start = Sposta all'inizio
data-view-move-to-end = Sposta alla fine
data-view-move-into-previous = Sposta nel precedente
data-view-move-out-one-level = Sposta su di un livello
a11y-data-view-moved-to-position = { $name } spostato in posizione { $position } di { $count }
a11y-data-view-moved-to-position-unnamed = Spostato in posizione { $position } di { $count }
a11y-data-view-moved-to-level = { $name } spostato al livello { $level }
a11y-data-view-moved-to-level-unnamed = Spostato al livello { $level }

table-header-filter-trigger = Filtra { $column }
