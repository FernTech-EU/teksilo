# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the French messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/fr-FR.ftl says
# how an application registers and overrides it.

# FontPicker widget. Voir crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Police
font-picker-placeholder = Choisir une police…

# Grille de vignettes. Voir en-US.ftl pour le contexte complet et
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Aucun élément sélectionné
        [one] 1 élément sélectionné
       *[other] { $count } éléments sélectionnés
    }

grid-view-detail-name = Détails de l'élément { $position }

list-view-row-actions-hint = Appuyez sur { $enter } pour modifier la ligne. { $exit } revient à la liste.

data-view-move-submenu = Déplacer
data-view-move-up = Déplacer vers le haut
data-view-move-down = Déplacer vers le bas
data-view-move-to-top = Déplacer tout en haut
data-view-move-to-bottom = Déplacer tout en bas
data-view-move-left = Déplacer vers la gauche
data-view-move-right = Déplacer vers la droite
data-view-move-to-start = Déplacer au début
data-view-move-to-end = Déplacer à la fin
data-view-move-into-previous = Déplacer dans le précédent
data-view-move-out-one-level = Remonter d'un niveau
a11y-data-view-moved-to-position = { $name } déplacé en position { $position } sur { $count }
a11y-data-view-moved-to-position-unnamed = Déplacé en position { $position } sur { $count }
a11y-data-view-moved-to-level = { $name } déplacé au niveau { $level }
a11y-data-view-moved-to-level-unnamed = Déplacé au niveau { $level }

table-header-filter-trigger = Filtrer { $column }
