# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Czech messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/cs-CZ.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Stav
a11y-splitter-divider-name = Rozdělovač
a11y-splitter-pane = Podokno
a11y-splitter-collapsed = Sbaleno
a11y-splitter-expanded = Rozbaleno
toolbar-more = Více
a11y-title-bar-name = Záhlaví okna
a11y-window-controls-name = Ovládací prvky okna
a11y-window-minimize-name = Minimalizovat
a11y-window-maximize-name = Maximalizovat
a11y-window-restore-name = Obnovit
a11y-window-close-name = Zavřít
tab-close-tooltip = Zavřít kartu

# Záložní nabídka okna, otevřená klepnutím pravým tlačítkem na vlastní
# TitleBar tam, kde ji operační systém neposkytuje (X11). Viz en-US.ftl pro
# úplný kontext a crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Obnovit
window-menu-maximize = Maximalizovat
window-menu-minimize = Minimalizovat
window-menu-close = Zavřít

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Levý panel
dock-side-right = Pravý panel
dock-side-top = Horní panel
dock-side-bottom = Dolní panel
dock-centre = Hlavní oblast
dock-rail-left = Levý panel aktivit
dock-rail-right = Pravý panel aktivit
dock-rail-top = Horní panel aktivit
dock-rail-bottom = Dolní panel aktivit
dock-rail-actions-left =
    { $placement ->
        [start] Levý panel aktivit: akce (nahoře)
        [pinned] Levý panel aktivit: akce (dole)
       *[end] Levý panel aktivit: akce
    }
dock-rail-actions-right =
    { $placement ->
        [start] Pravý panel aktivit: akce (nahoře)
        [pinned] Pravý panel aktivit: akce (dole)
       *[end] Pravý panel aktivit: akce
    }
dock-rail-actions-top =
    { $placement ->
        [start] Horní panel aktivit: akce (nahoře)
        [pinned] Horní panel aktivit: akce (dole)
       *[end] Horní panel aktivit: akce
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Dolní panel aktivit: akce (nahoře)
        [pinned] Dolní panel aktivit: akce (dole)
       *[end] Dolní panel aktivit: akce
    }
dock-rail-named = Panel aktivit „{ $label }“
dock-rail-actions-named =
    { $placement ->
        [start] Panel aktivit „{ $label }“: akce (nahoře)
        [pinned] Panel aktivit „{ $label }“: akce (dole)
       *[end] Panel aktivit „{ $label }“: akce
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Vlevo
dock-move-right = Vpravo
dock-move-top = Nahoru
dock-move-bottom = Dolů
dock-actions-name = Akce: { $title }
dock-more-actions-name = Další akce: { $title }
dock-hide-activity = Skrýt „{ $name }“
dock-move-to = Přesunout do
dock-move-to-new-activity = Přesunout do nové aktivity
dock-move-to-side = Přesunout na stranu
dock-activity-bar-size = Velikost panelu aktivit
dock-tab-size = Velikost karet
dock-size-default = Výchozí
dock-size-compact = Kompaktní
dock-size-icon-label = Ikona a popisek
dock-display-text = Text
dock-display-icon = Ikona
dock-display-icon-text = Ikona a text
dock-fallback-title = Panel
dock-hidden-activities = Skryté aktivity
dock-drop-here = Sem přetáhněte panel
dock-missing-content = (chybí obsah)
dock-more-panels = Další panely
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Posunout karty doleva
tab-bar-scroll-right = Posunout karty doprava
tab-bar-scroll-up = Posunout karty nahoru
tab-bar-scroll-down = Posunout karty dolů
tab-bar-show-all = Zobrazit všechny karty
