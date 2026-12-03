# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Norwegian Bokmal messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/nb-NO.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Status
a11y-splitter-divider-name = Skillelinje
a11y-splitter-pane = Rute
a11y-splitter-collapsed = Skjult
a11y-splitter-expanded = Utvidet
toolbar-more = Mer
a11y-title-bar-name = Tittellinje for vinduet
a11y-window-controls-name = Vinduskontroller
a11y-window-minimize-name = Minimer
a11y-window-maximize-name = Maksimer
a11y-window-restore-name = Gjenopprett
a11y-window-close-name = Lukk
tab-close-tooltip = Lukk fane

# Reserve-vindusmeny, åpnet med høyreklikk på en egendefinert TitleBar
# der operativsystemet ikke har noen vindusmeny (X11). Se en-US.ftl for
# fullstendig kontekst og
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs. Gjenopprett og
# Maksimer vises aldri samtidig.
window-menu-restore = Gjenopprett
window-menu-maximize = Maksimer
window-menu-minimize = Minimer
window-menu-close = Lukk

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Venstre panel
dock-side-right = Høyre panel
dock-side-top = Øvre panel
dock-side-bottom = Nedre panel
dock-centre = Hovedområde
dock-rail-left = Venstre aktivitetslinje
dock-rail-right = Høyre aktivitetslinje
dock-rail-top = Øvre aktivitetslinje
dock-rail-bottom = Nedre aktivitetslinje
dock-rail-actions-left =
    { $placement ->
        [start] Venstre aktivitetslinje: handlinger (øverst)
        [pinned] Venstre aktivitetslinje: handlinger (nederst)
       *[end] Venstre aktivitetslinje: handlinger
    }
dock-rail-actions-right =
    { $placement ->
        [start] Høyre aktivitetslinje: handlinger (øverst)
        [pinned] Høyre aktivitetslinje: handlinger (nederst)
       *[end] Høyre aktivitetslinje: handlinger
    }
dock-rail-actions-top =
    { $placement ->
        [start] Øvre aktivitetslinje: handlinger (øverst)
        [pinned] Øvre aktivitetslinje: handlinger (nederst)
       *[end] Øvre aktivitetslinje: handlinger
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Nedre aktivitetslinje: handlinger (øverst)
        [pinned] Nedre aktivitetslinje: handlinger (nederst)
       *[end] Nedre aktivitetslinje: handlinger
    }
dock-rail-named = Aktivitetslinjen «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] Aktivitetslinjen «{ $label }»: handlinger (øverst)
        [pinned] Aktivitetslinjen «{ $label }»: handlinger (nederst)
       *[end] Aktivitetslinjen «{ $label }»: handlinger
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Venstre
dock-move-right = Høyre
dock-move-top = Øverst
dock-move-bottom = Nederst
dock-actions-name = Handlinger: { $title }
dock-more-actions-name = Flere handlinger: { $title }
dock-hide-activity = Skjul «{ $name }»
dock-move-to = Flytt til
dock-move-to-new-activity = Flytt til ny aktivitet
dock-move-to-side = Flytt til side
dock-activity-bar-size = Størrelse på aktivitetslinjen
dock-tab-size = Størrelse på faner
dock-size-default = Standard
dock-size-compact = Kompakt
dock-size-icon-label = Ikon og etikett
dock-display-text = Tekst
dock-display-icon = Ikon
dock-display-icon-text = Ikon og tekst
dock-fallback-title = Panel
dock-hidden-activities = Skjulte aktiviteter
dock-drop-here = Slipp et panel her
dock-missing-content = (innhold mangler)
dock-more-panels = Andre paneler
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Rull fanene til venstre
tab-bar-scroll-right = Rull fanene til høyre
tab-bar-scroll-up = Rull fanene opp
tab-bar-scroll-down = Rull fanene ned
tab-bar-show-all = Vis alle faner
