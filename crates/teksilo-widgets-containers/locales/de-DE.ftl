# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the German messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/de-DE.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Status
a11y-splitter-divider-name = Trennleiste
a11y-splitter-pane = Bereich
a11y-splitter-collapsed = Eingeklappt
a11y-splitter-expanded = Ausgeklappt
toolbar-more = Mehr
a11y-title-bar-name = Titelleiste des Fensters
a11y-window-controls-name = Fenstersteuerelemente
a11y-window-minimize-name = Minimieren
a11y-window-maximize-name = Maximieren
a11y-window-restore-name = Wiederherstellen
a11y-window-close-name = Schließen
tab-close-tooltip = Registerkarte schließen

# Ersatz-Fenstermenü, geöffnet per Rechtsklick auf eine angepasste TitleBar
# dort, wo das Betriebssystem keines bereitstellt (X11). Siehe en-US.ftl für
# den vollständigen Kontext und
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Wiederherstellen
window-menu-maximize = Maximieren
window-menu-minimize = Minimieren
window-menu-close = Schließen

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Linker Bereich
dock-side-right = Rechter Bereich
dock-side-top = Oberer Bereich
dock-side-bottom = Unterer Bereich
dock-centre = Hauptbereich
dock-rail-left = Linke Aktivitätsleiste
dock-rail-right = Rechte Aktivitätsleiste
dock-rail-top = Obere Aktivitätsleiste
dock-rail-bottom = Untere Aktivitätsleiste
dock-rail-actions-left =
    { $placement ->
        [start] Linke Aktivitätsleiste: Aktionen (oben)
        [pinned] Linke Aktivitätsleiste: Aktionen (unten)
       *[end] Linke Aktivitätsleiste: Aktionen
    }
dock-rail-actions-right =
    { $placement ->
        [start] Rechte Aktivitätsleiste: Aktionen (oben)
        [pinned] Rechte Aktivitätsleiste: Aktionen (unten)
       *[end] Rechte Aktivitätsleiste: Aktionen
    }
dock-rail-actions-top =
    { $placement ->
        [start] Obere Aktivitätsleiste: Aktionen (oben)
        [pinned] Obere Aktivitätsleiste: Aktionen (unten)
       *[end] Obere Aktivitätsleiste: Aktionen
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Untere Aktivitätsleiste: Aktionen (oben)
        [pinned] Untere Aktivitätsleiste: Aktionen (unten)
       *[end] Untere Aktivitätsleiste: Aktionen
    }
dock-rail-named = Aktivitätsleiste „{ $label }“
dock-rail-actions-named =
    { $placement ->
        [start] Aktivitätsleiste „{ $label }“: Aktionen (oben)
        [pinned] Aktivitätsleiste „{ $label }“: Aktionen (unten)
       *[end] Aktivitätsleiste „{ $label }“: Aktionen
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Links
dock-move-right = Rechts
dock-move-top = Oben
dock-move-bottom = Unten
dock-actions-name = Aktionen: { $title }
dock-more-actions-name = Weitere Aktionen: { $title }
dock-hide-activity = „{ $name }“ ausblenden
dock-move-to = Verschieben nach
dock-move-to-new-activity = In neue Aktivität verschieben
dock-move-to-side = Auf andere Seite verschieben
dock-activity-bar-size = Größe der Aktivitätsleiste
dock-tab-size = Größe der Registerkarten
dock-size-default = Standard
dock-size-compact = Kompakt
dock-size-icon-label = Symbol und Beschriftung
dock-display-text = Text
dock-display-icon = Symbol
dock-display-icon-text = Symbol und Text
dock-fallback-title = Bereich
dock-hidden-activities = Ausgeblendete Aktivitäten
dock-drop-here = Bereich hier ablegen
dock-missing-content = (Inhalt fehlt)
dock-more-panels = Weitere Bereiche
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Registerkarten nach links blättern
tab-bar-scroll-right = Registerkarten nach rechts blättern
tab-bar-scroll-up = Registerkarten nach oben blättern
tab-bar-scroll-down = Registerkarten nach unten blättern
tab-bar-show-all = Alle Registerkarten anzeigen
