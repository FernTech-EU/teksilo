# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Russian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ru-RU.ftl says
# how an application registers and overrides it.

# Виджет FontPicker. См. crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Шрифт
font-picker-placeholder = Выберите шрифт…

# Сетка плиток. См. en-US.ftl для полного контекста и
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Ни один элемент не выбран
        [one] Выбран { $count } элемент
        [few] Выбрано { $count } элемента
        [many] Выбрано { $count } элементов
       *[other] Выбрано { $count } элемента
    }

grid-view-detail-name = Сведения об элементе { $position }

list-view-row-actions-hint = Нажмите { $enter }, чтобы изменить строку. { $exit } возвращает к списку.

data-view-move-submenu = Переместить
data-view-move-up = Переместить вверх
data-view-move-down = Переместить вниз
data-view-move-to-top = Переместить в начало списка
data-view-move-to-bottom = Переместить в конец списка
data-view-move-left = Переместить влево
data-view-move-right = Переместить вправо
data-view-move-to-start = Переместить в начало
data-view-move-to-end = Переместить в конец
data-view-move-into-previous = Переместить внутрь предыдущего
data-view-move-out-one-level = Переместить на уровень выше
a11y-data-view-moved-to-position = { $name } перемещён на позицию { $position } из { $count }
a11y-data-view-moved-to-position-unnamed = Перемещено на позицию { $position } из { $count }
a11y-data-view-moved-to-level = { $name } перемещён на уровень { $level }
a11y-data-view-moved-to-level-unnamed = Перемещено на уровень { $level }

table-header-filter-trigger = Фильтр: { $column }
