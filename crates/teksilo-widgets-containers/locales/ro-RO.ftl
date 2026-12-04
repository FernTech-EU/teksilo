# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Romanian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ro-RO.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Stare
a11y-splitter-divider-name = Separator de panouri
a11y-splitter-pane = Panou
a11y-splitter-collapsed = Restrâns
a11y-splitter-expanded = Extins
toolbar-more = Mai multe
a11y-title-bar-name = Bara de titlu a ferestrei
a11y-window-controls-name = Controale fereastră
a11y-window-minimize-name = Minimizare
a11y-window-maximize-name = Maximizare
a11y-window-restore-name = Restaurare
a11y-window-close-name = Închidere
tab-close-tooltip = Închidere filă

# Meniu de fereastră de rezervă, deschis cu clic dreapta pe o TitleBar
# personalizată acolo unde sistemul nu oferă unul (X11). Restaurare și
# Maximizare se exclud reciproc; se afișează doar unul. Vezi en-US.ftl
# pentru contextul complet și
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Restaurare
window-menu-maximize = Maximizare
window-menu-minimize = Minimizare
window-menu-close = Închidere

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Panoul din stânga
dock-side-right = Panoul din dreapta
dock-side-top = Panoul de sus
dock-side-bottom = Panoul de jos
dock-centre = Zona principală
dock-rail-left = Bara de activitate din stânga
dock-rail-right = Bara de activitate din dreapta
dock-rail-top = Bara de activitate de sus
dock-rail-bottom = Bara de activitate de jos
dock-rail-actions-left =
    { $placement ->
        [start] Bara de activitate din stânga: acțiuni (sus)
        [pinned] Bara de activitate din stânga: acțiuni (jos)
       *[end] Bara de activitate din stânga: acțiuni
    }
dock-rail-actions-right =
    { $placement ->
        [start] Bara de activitate din dreapta: acțiuni (sus)
        [pinned] Bara de activitate din dreapta: acțiuni (jos)
       *[end] Bara de activitate din dreapta: acțiuni
    }
dock-rail-actions-top =
    { $placement ->
        [start] Bara de activitate de sus: acțiuni (sus)
        [pinned] Bara de activitate de sus: acțiuni (jos)
       *[end] Bara de activitate de sus: acțiuni
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Bara de activitate de jos: acțiuni (sus)
        [pinned] Bara de activitate de jos: acțiuni (jos)
       *[end] Bara de activitate de jos: acțiuni
    }
dock-rail-named = Bara de activitate „{ $label }”
dock-rail-actions-named =
    { $placement ->
        [start] Bara de activitate „{ $label }”: acțiuni (sus)
        [pinned] Bara de activitate „{ $label }”: acțiuni (jos)
       *[end] Bara de activitate „{ $label }”: acțiuni
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Stânga
dock-move-right = Dreapta
dock-move-top = Sus
dock-move-bottom = Jos
dock-actions-name = Acțiuni: { $title }
dock-more-actions-name = Mai multe acțiuni: { $title }
dock-hide-activity = Ascunde „{ $name }”
dock-move-to = Mută în
dock-move-to-new-activity = Mută într-o activitate nouă
dock-move-to-side = Mută pe o latură
dock-activity-bar-size = Dimensiunea barei de activitate
dock-tab-size = Dimensiunea filelor
dock-size-default = Implicit
dock-size-compact = Compact
dock-size-icon-label = Pictogramă și etichetă
dock-display-text = Text
dock-display-icon = Pictogramă
dock-display-icon-text = Pictogramă și text
dock-fallback-title = Panou
dock-hidden-activities = Activități ascunse
dock-drop-here = Plasați un panou aici
dock-missing-content = (conținut lipsă)
dock-more-panels = Alte panouri
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Derulează filele spre stânga
tab-bar-scroll-right = Derulează filele spre dreapta
tab-bar-scroll-up = Derulează filele în sus
tab-bar-scroll-down = Derulează filele în jos
tab-bar-show-all = Afișează toate filele
