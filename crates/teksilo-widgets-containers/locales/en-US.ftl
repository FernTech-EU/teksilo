# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the English (source language) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/en-US.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Status
a11y-splitter-divider-name = Splitter divider
a11y-splitter-pane = Pane
a11y-splitter-collapsed = Collapsed
a11y-splitter-expanded = Expanded
toolbar-more = More
a11y-title-bar-name = Window title bar
a11y-window-controls-name = Window controls
a11y-window-minimize-name = Minimize
a11y-window-maximize-name = Maximize
a11y-window-restore-name = Restore
a11y-window-close-name = Close
tab-close-tooltip = Close tab

# Fallback window menu, opened by right-clicking a custom TitleBar on
# platforms with no OS window menu (X11 — winit's show_window_menu is a stub
# there and KWin does not implement _GTK_SHOW_WINDOW_MENU). See
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs. Restore and Maximize
# are mutually exclusive; only one is shown at a time.
window-menu-restore = Restore
window-menu-maximize = Maximize
window-menu-minimize = Minimize
window-menu-close = Close

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Left panel
dock-side-right = Right panel
dock-side-top = Top panel
dock-side-bottom = Bottom panel
# The DockingLayout centre (where the editor usually sits), as F6 names it
# when it moves focus there; the sides are named by the dock-side-* rows.
dock-centre = Main area
dock-rail-left = Left activity bar
dock-rail-right = Right activity bar
dock-rail-top = Top activity bar
dock-rail-bottom = Bottom activity bar
dock-rail-actions-left =
    { $placement ->
        [start] Left activity bar actions (top)
        [pinned] Left activity bar actions (bottom)
       *[end] Left activity bar actions
    }
dock-rail-actions-right =
    { $placement ->
        [start] Right activity bar actions (top)
        [pinned] Right activity bar actions (bottom)
       *[end] Right activity bar actions
    }
dock-rail-actions-top =
    { $placement ->
        [start] Top activity bar actions (top)
        [pinned] Top activity bar actions (bottom)
       *[end] Top activity bar actions
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Bottom activity bar actions (top)
        [pinned] Bottom activity bar actions (bottom)
       *[end] Bottom activity bar actions
    }
dock-rail-named = { $label } activity bar
dock-rail-actions-named =
    { $placement ->
        [start] { $label } activity bar actions (top)
        [pinned] { $label } activity bar actions (bottom)
       *[end] { $label } activity bar actions
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Left
dock-move-right = Right
dock-move-top = Top
dock-move-bottom = Bottom
dock-actions-name = Actions: { $title }
dock-more-actions-name = More actions: { $title }
dock-hide-activity = Hide "{ $name }"
dock-move-to = Move to
dock-move-to-new-activity = Move to new activity
dock-move-to-side = Move to side
dock-activity-bar-size = Activity bar size
dock-tab-size = Tab size
dock-size-default = Default
dock-size-compact = Compact
dock-size-icon-label = Icon + Label
dock-display-text = Text
dock-display-icon = Icon
dock-display-icon-text = Icon + Text
dock-fallback-title = Panel
dock-hidden-activities = Hidden activities
dock-drop-here = Drop a panel here
dock-missing-content = (missing content)
dock-more-panels = More panels
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Scroll tabs left
tab-bar-scroll-right = Scroll tabs right
tab-bar-scroll-up = Scroll tabs up
tab-bar-scroll-down = Scroll tabs down
tab-bar-show-all = Show all tabs
