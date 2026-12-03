# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the French messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/fr-FR.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = État
a11y-splitter-divider-name = Séparateur
a11y-splitter-pane = Volet
a11y-splitter-collapsed = Réduit
a11y-splitter-expanded = Déployé
toolbar-more = Plus
a11y-title-bar-name = Barre de titre de la fenêtre
a11y-window-controls-name = Contrôles de la fenêtre
a11y-window-minimize-name = Réduire
a11y-window-maximize-name = Agrandir
a11y-window-restore-name = Restaurer
a11y-window-close-name = Fermer
tab-close-tooltip = Fermer l'onglet

# Menu fenêtre de repli, ouvert par un clic droit sur une TitleBar
# personnalisée là où l'OS n'en fournit pas (X11). Voir en-US.ftl pour le
# contexte complet et crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Restaurer
window-menu-maximize = Agrandir
window-menu-minimize = Réduire
window-menu-close = Fermer

# Régions latérales de DockingLayout (crates/teksilo-widgets-containers/src/docking/a11y.rs) :
# nommées d'après leur place à l'écran, inversée de droite à gauche.
dock-side-left = Panneau de gauche
dock-side-right = Panneau de droite
dock-side-top = Panneau du haut
dock-side-bottom = Panneau du bas
dock-centre = Zone principale
dock-rail-left = Barre d'activité de gauche
dock-rail-right = Barre d'activité de droite
dock-rail-top = Barre d'activité du haut
dock-rail-bottom = Barre d'activité du bas
dock-rail-actions-left =
    { $placement ->
        [start] Barre d'activité de gauche : actions (haut)
        [pinned] Barre d'activité de gauche : actions (bas)
       *[end] Barre d'activité de gauche : actions
    }
dock-rail-actions-right =
    { $placement ->
        [start] Barre d'activité de droite : actions (haut)
        [pinned] Barre d'activité de droite : actions (bas)
       *[end] Barre d'activité de droite : actions
    }
dock-rail-actions-top =
    { $placement ->
        [start] Barre d'activité du haut : actions (haut)
        [pinned] Barre d'activité du haut : actions (bas)
       *[end] Barre d'activité du haut : actions
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Barre d'activité du bas : actions (haut)
        [pinned] Barre d'activité du bas : actions (bas)
       *[end] Barre d'activité du bas : actions
    }
dock-rail-named = Barre d'activité « { $label } »
dock-rail-actions-named =
    { $placement ->
        [start] Barre d'activité « { $label } » : actions (haut)
        [pinned] Barre d'activité « { $label } » : actions (bas)
       *[end] Barre d'activité « { $label } » : actions
    }
# Menus et en-têtes des panneaux de DockingLayout (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Gauche
dock-move-right = Droite
dock-move-top = Haut
dock-move-bottom = Bas
dock-actions-name = Actions : { $title }
dock-more-actions-name = Plus d'actions : { $title }
dock-hide-activity = Masquer « { $name } »
dock-move-to = Déplacer vers
dock-move-to-new-activity = Déplacer vers une nouvelle activité
dock-move-to-side = Déplacer vers un côté
dock-activity-bar-size = Taille de la barre d'activité
dock-tab-size = Taille des onglets
dock-size-default = Par défaut
dock-size-compact = Compacte
dock-size-icon-label = Icône et libellé
dock-display-text = Texte
dock-display-icon = Icône
dock-display-icon-text = Icône et texte
dock-fallback-title = Panneau
dock-hidden-activities = Activités masquées
dock-drop-here = Déposez un panneau ici
dock-missing-content = (contenu absent)
dock-more-panels = Autres panneaux
# SplitButton et TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Faire défiler les onglets vers la gauche
tab-bar-scroll-right = Faire défiler les onglets vers la droite
tab-bar-scroll-up = Faire défiler les onglets vers le haut
tab-bar-scroll-down = Faire défiler les onglets vers le bas
tab-bar-show-all = Afficher tous les onglets
