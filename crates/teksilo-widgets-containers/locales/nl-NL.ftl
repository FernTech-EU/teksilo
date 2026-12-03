# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Dutch messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/nl-NL.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Status
a11y-splitter-divider-name = Splitsbalk
a11y-splitter-pane = Deelvenster
a11y-splitter-collapsed = Samengevouwen
a11y-splitter-expanded = Uitgevouwen
toolbar-more = Meer
a11y-title-bar-name = Titelbalk van het venster
a11y-window-controls-name = Vensterknoppen
a11y-window-minimize-name = Minimaliseren
a11y-window-maximize-name = Maximaliseren
a11y-window-restore-name = Herstellen
a11y-window-close-name = Sluiten
tab-close-tooltip = Tabblad sluiten

# Terugvalvenstermenu, geopend met een rechtermuisklik op een aangepaste
# TitleBar op platformen zonder venstermenu van het besturingssysteem (X11).
# Zie en-US.ftl voor de volledige context en
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Herstellen
window-menu-maximize = Maximaliseren
window-menu-minimize = Minimaliseren
window-menu-close = Sluiten

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Linkerpaneel
dock-side-right = Rechterpaneel
dock-side-top = Bovenpaneel
dock-side-bottom = Onderpaneel
dock-centre = Hoofdgebied
dock-rail-left = Linkeractiviteitenbalk
dock-rail-right = Rechteractiviteitenbalk
dock-rail-top = Bovenste activiteitenbalk
dock-rail-bottom = Onderste activiteitenbalk
dock-rail-actions-left =
    { $placement ->
        [start] Linkeractiviteitenbalk: acties (boven)
        [pinned] Linkeractiviteitenbalk: acties (onder)
       *[end] Linkeractiviteitenbalk: acties
    }
dock-rail-actions-right =
    { $placement ->
        [start] Rechteractiviteitenbalk: acties (boven)
        [pinned] Rechteractiviteitenbalk: acties (onder)
       *[end] Rechteractiviteitenbalk: acties
    }
dock-rail-actions-top =
    { $placement ->
        [start] Bovenste activiteitenbalk: acties (boven)
        [pinned] Bovenste activiteitenbalk: acties (onder)
       *[end] Bovenste activiteitenbalk: acties
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Onderste activiteitenbalk: acties (boven)
        [pinned] Onderste activiteitenbalk: acties (onder)
       *[end] Onderste activiteitenbalk: acties
    }
dock-rail-named = Activiteitenbalk ‘{ $label }’
dock-rail-actions-named =
    { $placement ->
        [start] Activiteitenbalk ‘{ $label }’: acties (boven)
        [pinned] Activiteitenbalk ‘{ $label }’: acties (onder)
       *[end] Activiteitenbalk ‘{ $label }’: acties
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Links
dock-move-right = Rechts
dock-move-top = Boven
dock-move-bottom = Onder
dock-actions-name = Acties: { $title }
dock-more-actions-name = Meer acties: { $title }
dock-hide-activity = ‘{ $name }’ verbergen
dock-move-to = Verplaatsen naar
dock-move-to-new-activity = Naar nieuwe activiteit verplaatsen
dock-move-to-side = Naar een zijde verplaatsen
dock-activity-bar-size = Grootte van activiteitenbalk
dock-tab-size = Grootte van tabbladen
dock-size-default = Standaard
dock-size-compact = Compact
dock-size-icon-label = Pictogram en label
dock-display-text = Tekst
dock-display-icon = Pictogram
dock-display-icon-text = Pictogram en tekst
dock-fallback-title = Paneel
dock-hidden-activities = Verborgen activiteiten
dock-drop-here = Zet hier een paneel neer
dock-missing-content = (inhoud ontbreekt)
dock-more-panels = Andere panelen
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Tabbladen naar links schuiven
tab-bar-scroll-right = Tabbladen naar rechts schuiven
tab-bar-scroll-up = Tabbladen omhoog schuiven
tab-bar-scroll-down = Tabbladen omlaag schuiven
tab-bar-show-all = Alle tabbladen tonen
