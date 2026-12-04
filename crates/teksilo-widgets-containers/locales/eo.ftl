# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Esperanto messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/eo.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Stato
a11y-splitter-divider-name = Panela dividilo
a11y-splitter-pane = Panelo
a11y-splitter-collapsed = Faldita
a11y-splitter-expanded = Malfaldita
toolbar-more = Pli
a11y-title-bar-name = Fenestra titolbreto
a11y-window-controls-name = Fenestraj regiloj
a11y-window-minimize-name = Minimumigi
a11y-window-maximize-name = Maksimumigi
a11y-window-restore-name = Restarigi
a11y-window-close-name = Fermi
tab-close-tooltip = Fermi langeton

# Window menu / toast disclosure.
window-menu-restore = Restarigi
window-menu-maximize = Maksimumigi
window-menu-minimize = Minimumigi
window-menu-close = Fermi

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Maldekstra panelo
dock-side-right = Dekstra panelo
dock-side-top = Supra panelo
dock-side-bottom = Malsupra panelo
dock-centre = Ĉefa areo
dock-rail-left = Maldekstra agadbreto
dock-rail-right = Dekstra agadbreto
dock-rail-top = Supra agadbreto
dock-rail-bottom = Malsupra agadbreto
dock-rail-actions-left =
    { $placement ->
        [start] Maldekstra agadbreto: agoj (supre)
        [pinned] Maldekstra agadbreto: agoj (malsupre)
       *[end] Maldekstra agadbreto: agoj
    }
dock-rail-actions-right =
    { $placement ->
        [start] Dekstra agadbreto: agoj (supre)
        [pinned] Dekstra agadbreto: agoj (malsupre)
       *[end] Dekstra agadbreto: agoj
    }
dock-rail-actions-top =
    { $placement ->
        [start] Supra agadbreto: agoj (supre)
        [pinned] Supra agadbreto: agoj (malsupre)
       *[end] Supra agadbreto: agoj
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Malsupra agadbreto: agoj (supre)
        [pinned] Malsupra agadbreto: agoj (malsupre)
       *[end] Malsupra agadbreto: agoj
    }
dock-rail-named = Agadbreto “{ $label }”
dock-rail-actions-named =
    { $placement ->
        [start] Agadbreto “{ $label }”: agoj (supre)
        [pinned] Agadbreto “{ $label }”: agoj (malsupre)
       *[end] Agadbreto “{ $label }”: agoj
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Maldekstren
dock-move-right = Dekstren
dock-move-top = Supren
dock-move-bottom = Malsupren
dock-actions-name = Agoj: { $title }
dock-more-actions-name = Pliaj agoj: { $title }
dock-hide-activity = Kaŝi “{ $name }”
dock-move-to = Movi al
dock-move-to-new-activity = Movi al nova agado
dock-move-to-side = Movi al flanko
dock-activity-bar-size = Grando de agadbreto
dock-tab-size = Grando de langetoj
dock-size-default = Implicita
dock-size-compact = Kompakta
dock-size-icon-label = Piktogramo kaj etikedo
dock-display-text = Teksto
dock-display-icon = Piktogramo
dock-display-icon-text = Piktogramo kaj teksto
dock-fallback-title = Panelo
dock-hidden-activities = Kaŝitaj agadoj
dock-drop-here = Demetu panelon ĉi tie
dock-missing-content = (enhavo mankas)
dock-more-panels = Aliaj paneloj
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Rulumi langetojn maldekstren
tab-bar-scroll-right = Rulumi langetojn dekstren
tab-bar-scroll-up = Rulumi langetojn supren
tab-bar-scroll-down = Rulumi langetojn malsupren
tab-bar-show-all = Montri ĉiujn langetojn
