# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Turkish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/tr-TR.ftl says
# how an application registers and overrides it.

# FontPicker widget'ı. Bkz. crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Yazı tipi
font-picker-placeholder = Bir yazı tipi seçin…

# Döşeme ızgarası. Tam bağlam için en-US.ftl ve
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs dosyasına bakın.
grid-view-selection-count =
    { $count ->
        [0] Seçili öğe yok
        [one] 1 öğe seçili
       *[other] { $count } öğe seçili
    }

grid-view-detail-name = { $position }. öğenin ayrıntıları

list-view-row-actions-hint = Satırı düzenlemek için { $enter } tuşuna basın. { $exit } listeye döner.

data-view-move-submenu = Taşı
data-view-move-up = Yukarı taşı
data-view-move-down = Aşağı taşı
data-view-move-to-top = En üste taşı
data-view-move-to-bottom = En alta taşı
data-view-move-left = Sola taşı
data-view-move-right = Sağa taşı
data-view-move-to-start = Başa taşı
data-view-move-to-end = Sona taşı
data-view-move-into-previous = Öncekinin içine taşı
data-view-move-out-one-level = Bir düzey yukarı taşı
a11y-data-view-moved-to-position = { $name } { $count } öğeden { $position }. konuma taşındı
a11y-data-view-moved-to-position-unnamed = { $count } öğeden { $position }. konuma taşındı
a11y-data-view-moved-to-level = { $name } { $level }. düzeye taşındı
a11y-data-view-moved-to-level-unnamed = { $level }. düzeye taşındı

table-header-filter-trigger = { $column } filtrele
