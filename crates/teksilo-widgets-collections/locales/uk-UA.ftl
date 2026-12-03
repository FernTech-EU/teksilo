# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Ukrainian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/uk-UA.ftl says
# how an application registers and overrides it.

# Віджет FontPicker. Див. crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Шрифт
font-picker-placeholder = Виберіть шрифт…

# Сітка плиток. Див. en-US.ftl для повного контексту
# та crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Жодного елемента не вибрано
        [one] Вибрано { $count } елемент
        [few] Вибрано { $count } елементи
        [many] Вибрано { $count } елементів
       *[other] Вибрано { $count } елемента
    }

grid-view-detail-name = Відомості про елемент { $position }

list-view-row-actions-hint = Натисніть { $enter }, щоб змінити рядок. { $exit } повертає до списку.

data-view-move-submenu = Перемістити
data-view-move-up = Перемістити вгору
data-view-move-down = Перемістити вниз
data-view-move-to-top = Перемістити на початок списку
data-view-move-to-bottom = Перемістити в кінець списку
data-view-move-left = Перемістити ліворуч
data-view-move-right = Перемістити праворуч
data-view-move-to-start = Перемістити на початок
data-view-move-to-end = Перемістити в кінець
data-view-move-into-previous = Перемістити всередину попереднього
data-view-move-out-one-level = Перемістити на рівень вище
a11y-data-view-moved-to-position = { $name } переміщено на позицію { $position } з { $count }
a11y-data-view-moved-to-position-unnamed = Переміщено на позицію { $position } з { $count }
a11y-data-view-moved-to-level = { $name } переміщено на рівень { $level }
a11y-data-view-moved-to-level-unnamed = Переміщено на рівень { $level }

table-header-filter-trigger = Фільтр: { $column }
