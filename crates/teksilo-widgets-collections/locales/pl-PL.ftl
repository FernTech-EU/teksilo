# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Polish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/pl-PL.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Zobacz crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Czcionka
font-picker-placeholder = Wybierz czcionkę…

# Siatka kafelków. Zobacz en-US.ftl po pełny kontekst
# i crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Nie wybrano żadnego elementu
        [one] Wybrano 1 element
        [few] Wybrano { $count } elementy
        [many] Wybrano { $count } elementów
       *[other] Wybrano { $count } elementu
    }

grid-view-detail-name = Szczegóły elementu { $position }

list-view-row-actions-hint = Naciśnij { $enter }, aby edytować wiersz. { $exit } wraca do listy.

data-view-move-submenu = Przenieś
data-view-move-up = Przenieś w górę
data-view-move-down = Przenieś w dół
data-view-move-to-top = Przenieś na górę
data-view-move-to-bottom = Przenieś na dół
data-view-move-left = Przenieś w lewo
data-view-move-right = Przenieś w prawo
data-view-move-to-start = Przenieś na początek
data-view-move-to-end = Przenieś na koniec
data-view-move-into-previous = Przenieś do poprzedniego
data-view-move-out-one-level = Przenieś poziom wyżej
a11y-data-view-moved-to-position = { $name } przeniesiono na pozycję { $position } z { $count }
a11y-data-view-moved-to-position-unnamed = Przeniesiono na pozycję { $position } z { $count }
a11y-data-view-moved-to-level = { $name } przeniesiono na poziom { $level }
a11y-data-view-moved-to-level-unnamed = Przeniesiono na poziom { $level }

table-header-filter-trigger = Filtruj { $column }
