# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Portuguese (European) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/pt-PT.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Ver crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Tipo de letra
font-picker-placeholder = Escolher um tipo de letra…

# Grelha de mosaicos. Ver en-US.ftl para o contexto completo e
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Nenhum item selecionado
        [one] 1 item selecionado
        [many] { $count } itens selecionados
       *[other] { $count } itens selecionados
    }

grid-view-detail-name = Detalhes do item { $position }

list-view-row-actions-hint = Prima { $enter } para editar a linha. { $exit } volta à lista.

data-view-move-submenu = Mover
data-view-move-up = Mover para cima
data-view-move-down = Mover para baixo
data-view-move-to-top = Mover para o topo
data-view-move-to-bottom = Mover para o fundo
data-view-move-left = Mover para a esquerda
data-view-move-right = Mover para a direita
data-view-move-to-start = Mover para o início
data-view-move-to-end = Mover para o fim
data-view-move-into-previous = Mover para dentro do anterior
data-view-move-out-one-level = Subir um nível
a11y-data-view-moved-to-position = { $name } movido para a posição { $position } de { $count }
a11y-data-view-moved-to-position-unnamed = Movido para a posição { $position } de { $count }
a11y-data-view-moved-to-level = { $name } movido para o nível { $level }
a11y-data-view-moved-to-level-unnamed = Movido para o nível { $level }

table-header-filter-trigger = Filtrar { $column }
