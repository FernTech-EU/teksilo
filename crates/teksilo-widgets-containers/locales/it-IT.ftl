# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Italian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/it-IT.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Stato
a11y-splitter-divider-name = Separatore
a11y-splitter-pane = Riquadro
a11y-splitter-collapsed = Compresso
a11y-splitter-expanded = Espanso
toolbar-more = Altro
a11y-title-bar-name = Barra del titolo della finestra
a11y-window-controls-name = Controlli della finestra
a11y-window-minimize-name = Riduci a icona
a11y-window-maximize-name = Ingrandisci
a11y-window-restore-name = Ripristina
a11y-window-close-name = Chiudi
tab-close-tooltip = Chiudi scheda

# Menu finestra di ripiego, aperto con un clic destro su una TitleBar
# personalizzata dove il sistema operativo non ne fornisce uno (X11). Vedi
# en-US.ftl per il contesto completo e
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs. Ripristina e
# Ingrandisci si escludono a vicenda: ne viene mostrato solo uno alla volta.
window-menu-restore = Ripristina
window-menu-maximize = Ingrandisci
window-menu-minimize = Riduci a icona
window-menu-close = Chiudi

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Pannello sinistro
dock-side-right = Pannello destro
dock-side-top = Pannello superiore
dock-side-bottom = Pannello inferiore
dock-centre = Area principale
dock-rail-left = Barra delle attività sinistra
dock-rail-right = Barra delle attività destra
dock-rail-top = Barra delle attività superiore
dock-rail-bottom = Barra delle attività inferiore
dock-rail-actions-left =
    { $placement ->
        [start] Barra delle attività sinistra: azioni (in alto)
        [pinned] Barra delle attività sinistra: azioni (in basso)
       *[end] Barra delle attività sinistra: azioni
    }
dock-rail-actions-right =
    { $placement ->
        [start] Barra delle attività destra: azioni (in alto)
        [pinned] Barra delle attività destra: azioni (in basso)
       *[end] Barra delle attività destra: azioni
    }
dock-rail-actions-top =
    { $placement ->
        [start] Barra delle attività superiore: azioni (in alto)
        [pinned] Barra delle attività superiore: azioni (in basso)
       *[end] Barra delle attività superiore: azioni
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Barra delle attività inferiore: azioni (in alto)
        [pinned] Barra delle attività inferiore: azioni (in basso)
       *[end] Barra delle attività inferiore: azioni
    }
dock-rail-named = Barra delle attività «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] Barra delle attività «{ $label }»: azioni (in alto)
        [pinned] Barra delle attività «{ $label }»: azioni (in basso)
       *[end] Barra delle attività «{ $label }»: azioni
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Sinistra
dock-move-right = Destra
dock-move-top = In alto
dock-move-bottom = In basso
dock-actions-name = Azioni: { $title }
dock-more-actions-name = Altre azioni: { $title }
dock-hide-activity = Nascondi «{ $name }»
dock-move-to = Sposta in
dock-move-to-new-activity = Sposta in una nuova attività
dock-move-to-side = Sposta su un lato
dock-activity-bar-size = Dimensione della barra delle attività
dock-tab-size = Dimensione delle schede
dock-size-default = Predefinita
dock-size-compact = Compatta
dock-size-icon-label = Icona ed etichetta
dock-display-text = Testo
dock-display-icon = Icona
dock-display-icon-text = Icona e testo
dock-fallback-title = Pannello
dock-hidden-activities = Attività nascoste
dock-drop-here = Rilascia qui un pannello
dock-missing-content = (contenuto mancante)
dock-more-panels = Altri pannelli
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Scorri le schede a sinistra
tab-bar-scroll-right = Scorri le schede a destra
tab-bar-scroll-up = Scorri le schede in alto
tab-bar-scroll-down = Scorri le schede in basso
tab-bar-show-all = Mostra tutte le schede
