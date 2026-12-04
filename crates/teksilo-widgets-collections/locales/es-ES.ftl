# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Spanish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/es-ES.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Consulte crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Fuente
font-picker-placeholder = Seleccione una fuente…

# Cuadrícula de mosaicos. Consulte en-US.ftl para el contexto completo y
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Ningún elemento seleccionado
        [one] 1 elemento seleccionado
        [many] { $count } de elementos seleccionados
       *[other] { $count } elementos seleccionados
    }

grid-view-detail-name = Detalles del elemento { $position }

list-view-row-actions-hint = Pulse { $enter } para editar la fila. { $exit } vuelve a la lista.

data-view-move-submenu = Mover
data-view-move-up = Mover arriba
data-view-move-down = Mover abajo
data-view-move-to-top = Mover al principio
data-view-move-to-bottom = Mover al final
data-view-move-left = Mover a la izquierda
data-view-move-right = Mover a la derecha
data-view-move-to-start = Mover al inicio
data-view-move-to-end = Mover al final
data-view-move-into-previous = Mover dentro del anterior
data-view-move-out-one-level = Subir un nivel
a11y-data-view-moved-to-position = { $name } movido a la posición { $position } de { $count }
a11y-data-view-moved-to-position-unnamed = Movido a la posición { $position } de { $count }
a11y-data-view-moved-to-level = { $name } movido al nivel { $level }
a11y-data-view-moved-to-level-unnamed = Movido al nivel { $level }

table-header-filter-trigger = Filtrar { $column }
