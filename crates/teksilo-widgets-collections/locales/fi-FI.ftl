# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Finnish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/fi-FI.ftl says
# how an application registers and overrides it.

# FontPicker-osa. Katso crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Fontti
font-picker-placeholder = Valitse fontti…

# Ruudukkonäkymä. Katso en-US.ftl koko kontekstista ja
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Ei valittuja kohteita
        [one] 1 kohde valittu
       *[other] { $count } kohdetta valittu
    }

grid-view-detail-name = Kohteen { $position } tiedot

list-view-row-actions-hint = Muokkaa riviä painamalla { $enter }. { $exit } palaa luetteloon.

data-view-move-submenu = Siirrä
data-view-move-up = Siirrä ylös
data-view-move-down = Siirrä alas
data-view-move-to-top = Siirrä ylimmäksi
data-view-move-to-bottom = Siirrä alimmaksi
data-view-move-left = Siirrä vasemmalle
data-view-move-right = Siirrä oikealle
data-view-move-to-start = Siirrä alkuun
data-view-move-to-end = Siirrä loppuun
data-view-move-into-previous = Siirrä edellisen sisään
data-view-move-out-one-level = Siirrä taso ylemmäs
a11y-data-view-moved-to-position = { $name } siirretty kohtaan { $position }/{ $count }
a11y-data-view-moved-to-position-unnamed = Siirretty kohtaan { $position }/{ $count }
a11y-data-view-moved-to-level = { $name } siirretty tasolle { $level }
a11y-data-view-moved-to-level-unnamed = Siirretty tasolle { $level }

table-header-filter-trigger = Suodata { $column }
