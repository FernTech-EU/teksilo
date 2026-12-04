# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Hungarian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/hu-HU.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Állapot
a11y-splitter-divider-name = Elválasztó
a11y-splitter-pane = Ablaktábla
a11y-splitter-collapsed = Összecsukva
a11y-splitter-expanded = Kibontva
toolbar-more = Továbbiak
a11y-title-bar-name = Ablak címsora
a11y-window-controls-name = Ablakvezérlők
a11y-window-minimize-name = Minimalizálás
a11y-window-maximize-name = Maximalizálás
a11y-window-restore-name = Visszaállítás
a11y-window-close-name = Bezárás
tab-close-tooltip = Lap bezárása

# Tartalék ablakmenü, amely egyéni TitleBar jobb gombos kattintására nyílik
# meg azokon a platformokon, ahol az operációs rendszer nem kínál ablakmenüt
# (X11). Lásd en-US.ftl a teljes kontextusért és
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Visszaállítás
window-menu-maximize = Maximalizálás
window-menu-minimize = Minimalizálás
window-menu-close = Bezárás

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Bal oldali panel
dock-side-right = Jobb oldali panel
dock-side-top = Felső panel
dock-side-bottom = Alsó panel
dock-centre = Fő terület
dock-rail-left = Bal oldali tevékenységsáv
dock-rail-right = Jobb oldali tevékenységsáv
dock-rail-top = Felső tevékenységsáv
dock-rail-bottom = Alsó tevékenységsáv
dock-rail-actions-left =
    { $placement ->
        [start] Bal oldali tevékenységsáv: műveletek (fent)
        [pinned] Bal oldali tevékenységsáv: műveletek (lent)
       *[end] Bal oldali tevékenységsáv: műveletek
    }
dock-rail-actions-right =
    { $placement ->
        [start] Jobb oldali tevékenységsáv: műveletek (fent)
        [pinned] Jobb oldali tevékenységsáv: műveletek (lent)
       *[end] Jobb oldali tevékenységsáv: műveletek
    }
dock-rail-actions-top =
    { $placement ->
        [start] Felső tevékenységsáv: műveletek (fent)
        [pinned] Felső tevékenységsáv: műveletek (lent)
       *[end] Felső tevékenységsáv: műveletek
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Alsó tevékenységsáv: műveletek (fent)
        [pinned] Alsó tevékenységsáv: műveletek (lent)
       *[end] Alsó tevékenységsáv: műveletek
    }
dock-rail-named = „{ $label }” tevékenységsáv
dock-rail-actions-named =
    { $placement ->
        [start] „{ $label }” tevékenységsáv: műveletek (fent)
        [pinned] „{ $label }” tevékenységsáv: műveletek (lent)
       *[end] „{ $label }” tevékenységsáv: műveletek
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Balra
dock-move-right = Jobbra
dock-move-top = Fel
dock-move-bottom = Le
dock-actions-name = Műveletek: { $title }
dock-more-actions-name = További műveletek: { $title }
dock-hide-activity = „{ $name }” elrejtése
dock-move-to = Áthelyezés ide
dock-move-to-new-activity = Áthelyezés új tevékenységbe
dock-move-to-side = Áthelyezés másik oldalra
dock-activity-bar-size = Tevékenységsáv mérete
dock-tab-size = Lapfülek mérete
dock-size-default = Alapértelmezett
dock-size-compact = Tömör
dock-size-icon-label = Ikon és felirat
dock-display-text = Szöveg
dock-display-icon = Ikon
dock-display-icon-text = Ikon és szöveg
dock-fallback-title = Panel
dock-hidden-activities = Rejtett tevékenységek
dock-drop-here = Ejtsen ide egy panelt
dock-missing-content = (hiányzó tartalom)
dock-more-panels = Egyéb panelek
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Lapfülek görgetése balra
tab-bar-scroll-right = Lapfülek görgetése jobbra
tab-bar-scroll-up = Lapfülek görgetése felfelé
tab-bar-scroll-down = Lapfülek görgetése lefelé
tab-bar-show-all = Összes lapfül megjelenítése
