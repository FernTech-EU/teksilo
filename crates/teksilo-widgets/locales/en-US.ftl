# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings.
#
# These are the English source-language messages for framework-internal
# user-facing strings — accessibility names, descriptions, and similar
# labels that originate in teksilo-widgets source code rather than in
# application code.
#
# The proc macro `tr_widget!` (exported from `teksilo-i18n-macros` and
# re-exported via `teksilo-i18n::tr_widget`) validates every invocation in
# teksilo-widgets source against this file at compile time.
#
# At runtime, applications opt into the framework bundle via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# on the builder chain. This is **not** automatic — teksilo-app is
# deliberately widget-agnostic, so each application that uses
# teksilo-widgets must register the bundle explicitly. Applications that
# don't register the bundle still see the correct English text via the
# macro's compile-time fallback (see architecture §12.13.3 for the
# deviation from the spec's auto-registration).
#
# Applications can also override individual keys via
# `I18nConfig::override_widget_strings(...)` — those overrides win over
# the framework bundle in the §12.13.5 lookup precedence. Use this to
# ship a Japanese translation of the a11y labels when teksilo-widgets
# itself only ships English and French.

a11y-status-bar-name = Status
a11y-snackbar-name = Snackbar
a11y-language-switcher-name = Language
a11y-splitter-divider-name = Splitter divider
a11y-splitter-pane = Pane
a11y-splitter-collapsed = Collapsed
a11y-splitter-expanded = Expanded
a11y-breadcrumb-current-page-value = current page
toolbar-more = More
a11y-title-bar-name = Window title bar
a11y-window-controls-name = Window controls
a11y-window-minimize-name = Minimize
a11y-window-maximize-name = Maximize
a11y-window-restore-name = Restore
a11y-window-close-name = Close
a11y-stepper-indicator-strip-name = Steps
a11y-stepper-step-announcement = Step { $n } of { $total }, { $title }
a11y-stepper-content-name = Step content
tab-close-tooltip = Close tab
notifications-title = Notifications
notifications-empty = No notifications
notifications-mark-all-read = Mark all read
notifications-clear = Clear all
notifications-filter-placeholder = Search notifications
notifications-bucket-today = Today
notifications-bucket-yesterday = Yesterday
notifications-bucket-this-week = This week
notifications-bucket-earlier = Earlier
notifications-archive-replay-disabled = (no longer available)
a11y-shortcut-settings-name = Shortcut settings

# MessageBox standard button labels. These are the canonical English
# labels used when a caller doesn't override with
# `MessageBoxButton::label`. See `crates/teksilo-widgets/src/message_box.rs`.
messagebox-btn-close = Close
messagebox-btn-yes = Yes
messagebox-btn-no = No
messagebox-btn-yes-to-all = Yes to All
messagebox-btn-no-to-all = No to All
messagebox-btn-save = Save
messagebox-btn-save-all = Save All
messagebox-btn-discard = Discard
messagebox-btn-apply = Apply
messagebox-btn-reset = Reset
messagebox-btn-restore-defaults = Restore Defaults
messagebox-btn-abort = Abort
messagebox-btn-retry = Retry
messagebox-btn-ignore = Ignore
messagebox-btn-open = Open
messagebox-btn-help = Help
messagebox-show-details = Show details

# PrivacySettings widget. Strings are surfaced by
# `crates/teksilo-widgets/src/privacy_settings.rs`. RGPD/GDPR Art. 13
# disclosure plus action buttons. Param-bearing keys use Fluent
# variable syntax `{ $name }`.
privacy-not-configured = Telemetry is not configured for this application.
privacy-a11y-group-name = Privacy & Telemetry settings
privacy-heading = Privacy & Telemetry
privacy-notice-controller = Data is processed by { $processor }; the technical processor is { $adapter } (endpoint: { $endpoint }).
privacy-notice-purposes = Purposes: improve the application — which features are used, where bugs cluster, what platforms we run on. No content of documents, no clipboard, no keystrokes, no screen captures.
privacy-notice-lawful-anonymous = Lawful basis: our legitimate interest in product improvement (GDPR Art. 6(1)(f); CNIL audience-measurement exemption).
privacy-notice-lawful-pseudonymous = Lawful basis: your explicit consent (GDPR Art. 6(1)(a)).
privacy-notice-retention = Retention: server-side data is kept for at most { $days } days.
privacy-notice-withdrawal-right = Right to withdraw: you can disable any toggle below at any time, click "Withdraw consent" to stop all collection, or in pseudonymous mode "Erase my data" to delete the records from the server.
privacy-notice-policy-link = Full privacy policy: { $url }

privacy-scope-section-heading = What can the application share?
privacy-scope-anonymous-metrics-label = Anonymous usage metrics
privacy-scope-anonymous-metrics-description = Counts of which buttons / menu items / shortcuts are used, plus app version and OS.
privacy-scope-crash-reports-label = Crash reports
privacy-scope-crash-reports-description = Stack traces and process metadata when the app crashes. No document content, no file paths.
privacy-scope-feature-flags-label = Feature flags
privacy-scope-feature-flags-description = Lets the application receive feature-flag updates (e.g. gradual rollout of new tools).

privacy-btn-reject-all = Reject all
privacy-btn-accept-all = Accept all
privacy-btn-erase = Erase my data
privacy-btn-erase-tooltip = Asks the server to delete every event recorded for this install, then withdraws consent locally.
privacy-btn-fetch = Get my data
privacy-btn-fetch-tooltip = Fetches every event the server has recorded under your install ID. You can save the result as JSON.
privacy-btn-withdraw = Withdraw consent
privacy-btn-withdraw-tooltip = Stops new data collection. Already-recorded server data is preserved — use "Erase my data" first if you want it deleted.
privacy-btn-switch-to-anonymous = Switch to Anonymous mode
privacy-btn-switch-to-pseudonymous = Switch to Pseudonymous mode

privacy-identity-heading = Your data on the server
privacy-identity-install-id = Install ID: { $id }
privacy-identity-retention = Server retains your records for at most { $days } days.

privacy-mode-heading = Privacy mode
privacy-mode-current-anonymous = Currently: Anonymous (no install ID)
privacy-mode-current-pseudonymous = Currently: Pseudonymous (install ID present)
privacy-mode-blurb-anonymous = Anonymous mode transmits no per-device identifier. Switching will erase your existing server records and discard the local install UUID — this cannot be undone.
privacy-mode-blurb-pseudonymous = Pseudonymous mode generates a random install UUID. You'll be able to fetch or erase your records on the server. Requires explicit consent and re-prompts on switch.

privacy-confirm-mode-switch-title = Switch privacy mode?
privacy-confirm-mode-switch-leaving-pseudonymous = This will ask the server to erase every event recorded under your install ID, drop the local install UUID, reset your consent decision, and switch the privacy mode. Do you want to continue?
privacy-confirm-mode-switch-leaving-anonymous = This will reset your consent decision and switch the privacy mode. You'll be re-prompted before any new data is collected. Continue?
privacy-confirm-erase-title = Erase your data?
privacy-confirm-erase-text = This sends a deletion request for every event recorded under your install ID, drops anything still buffered locally, and withdraws consent so no further data is collected. The action cannot be undone.
privacy-confirm-withdraw-title = Withdraw consent?
privacy-confirm-withdraw-text = No further analytics events will be collected from this app. Already-recorded server data is preserved — use "Erase my data" before withdrawing if you want it deleted as well.

privacy-fetch-success-title = Your data on the server
privacy-fetch-success-text = Fetched { $count } events for this install.
privacy-fetch-saved-to = Saved to: { $path }
privacy-fetch-write-error = Could not write file { $path }: { $error }
privacy-fetch-error-title = Couldn't fetch your data

privacy-inspect-title = Inspect data sent ({ $count } event(s) buffered)
privacy-inspect-empty = No events have been emitted in this session yet. Try interacting with the app — clicks, menus, and shortcuts all flow through here.
privacy-inspect-summary = Showing the last { $count } event(s), newest first.

# ThemeSwitcher widget. See crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Theme
theme-switcher-light = Light
theme-switcher-dark = Dark
theme-switcher-system = System

# FontPicker widget. See crates/teksilo-widgets/src/font_picker.rs.
font-picker-label = Font
font-picker-placeholder = Select a font…

# Settings-write-failure toast. Enqueued by
# `ToastRegistry::show_settings_write_failed` when a `teksilo-settings`
# background write permanently discards its queued patches
# (`AppEvent::SettingsWriteFailed`), wired up by
# `teksilo::install_toast`'s app-event observer in
# crates/teksilo/src/toast_install.rs. This reports real data loss — a
# preference change, a recents entry, a window position — not a status
# blip, so the toast is Error severity and persistent (no auto-dismiss).
settings-write-failed-toast-title = Settings couldn't be saved
settings-write-failed-toast-body = { $file } failed to save after { $attempts } attempts; { $dropped } queued change(s) discarded. { $message }

# Fallback window menu, opened by right-clicking a custom TitleBar on
# platforms with no OS window menu (X11 — winit's show_window_menu is a stub
# there and KWin does not implement _GTK_SHOW_WINDOW_MENU). See
# crates/teksilo-widgets/src/title_bar/window_menu.rs. Restore and Maximize
# are mutually exclusive; only one is shown at a time.
window-menu-restore = Restore
window-menu-maximize = Maximize
window-menu-minimize = Minimize
window-menu-close = Close

# Toast body disclosure. A toast body long enough to need more than
# `TOAST_BODY_COLLAPSED_LINES` lines is clamped and gets this thin toggle row —
# without it a raw error chain (paths, causes) can grow a toast to a quarter of
# the window. See crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Show more
toast-show-less = Show less
toast-copy-body = Copy
toast-body-copied = Copied

# CommandPalette. The palette lists whatever an application registered in its
# ShortcutRegistry, so these are the only strings the widget itself contributes.
# See crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Type a command
command-palette-empty = No matching command
# A palette row starts with the command's category, then the command:
# "File: New Window". Keep { $category } at the start: the letters a query
# matched are highlighted in it.
command-palette-category = { $category }:
# Accessible name of the palette dialog and of its search field. Never shown
# on screen — the palette has no visible title bar — so it is the only thing
# telling a screen-reader user what just opened.
command-palette-title = Command palette
# Announced as the dialog's description and re-announced as the query narrows,
# so the match count is available without arrowing through the whole list.
command-palette-result-count =
    { $count ->
        [0] No matching command
        [one] 1 command
       *[other] { $count } commands
    }

# Said when a click, a key or a marquee changes how many tiles of a GridView
# are selected, and carried as the grid's value. See
# crates/teksilo-widgets/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] No item selected
        [one] 1 item selected
       *[other] { $count } items selected
    }

# The accessible name of a GridView detail band whose tile has no name of
# its own to lend, because it has scrolled out of the realized window and
# the application gives no tile label. $position is the tile's place in
# the grid, counting from 1. See crates/teksilo-widgets/src/grid_view/detail.rs.
grid-view-detail-name = Details of item { $position }

# ListView in action mode (`RowKeyboard::Actions`): the description of a
# row holding a control. $enter is the key that moves focus into the row
# (F2, or Enter when the list has no activation), $exit is Escape, both named
# as this platform and locale name keys. See
# crates/teksilo-widgets/src/list_item_a11y.rs.
list-view-row-actions-hint = Press { $enter } to edit the row. { $exit } returns to the list.

# ShortcutSettings: the header of the group holding every shortcut that
# declared no category. See crates/teksilo-widgets/src/shortcut_settings.rs.
shortcut-settings-uncategorized = General
# ShortcutSettings: toolbar, rows, prompts and what a screen reader
# hears. { $chord } is a key combination as the platform writes it
# ("Ctrl+S", "⌘S"), { $command } a command's name, { $escape } and
# { $delete } the names of those keys, { $first } and { $second } the
# two modifier keys a shortcut usually starts with ("Ctrl", "Alt").
shortcut-settings-search-placeholder = Search commands or keys
shortcut-settings-search-label = Search shortcuts
shortcut-settings-find-by-keys = Find by keys
shortcut-settings-find-hint = Press the keys to look for. { $escape } stops.
shortcut-settings-modified-only = Modified only
shortcut-settings-reset-all = Reset all…
shortcut-settings-reset-all-prompt = Reset every shortcut to its default?
shortcut-settings-reset-all-confirm = Reset all
shortcut-settings-cancel = Cancel
shortcut-settings-reassign = Reassign
shortcut-settings-reset = Reset to default
shortcut-settings-add-alternative = Add an alternative shortcut
shortcut-settings-not-set = Not set
shortcut-settings-recording = Press keys…
shortcut-settings-recording-hint = Press the new shortcut. { $escape } cancels, { $delete } removes it.
shortcut-settings-conflict = { $chord } is already used by { $command }.
shortcut-settings-needs-modifier = { $chord } needs a modifier: add { $first } or { $second }.
shortcut-settings-reserved = { $chord } is reserved and can't be assigned.
shortcut-settings-unusable = { $chord } can't be used as a shortcut.
shortcut-settings-empty = No shortcuts to show.
shortcut-settings-no-match = No shortcut matches “{ $query }”.
shortcut-settings-no-chord-match = No shortcut uses { $chord }.
shortcut-settings-none-modified = No shortcut has been changed.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: no shortcut
a11y-shortcut-settings-alternative = { $command }, alternative: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: add an alternative shortcut
a11y-shortcut-settings-reset = Reset { $command } to its default
a11y-shortcut-settings-recording = Recording a shortcut for { $command }
a11y-shortcut-settings-modified = Changed from the default.
a11y-shortcut-settings-removed-from = { $chord } removed from { $command }.
a11y-shortcut-settings-reset-all-done = All shortcuts are back to their defaults.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] No shortcut uses { $chord }.
        [one] One shortcut uses { $chord }.
       *[other] { $count } shortcuts use { $chord }.
    }

# DockingLayout side regions (crates/teksilo-widgets/src/docking/a11y.rs):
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
# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Bar chart, { $series ->
        [one] { $series } series
       *[other] { $series } series
    }, { $categories ->
        [one] { $categories } category
       *[other] { $categories } categories
    }
chart-line-summary =
    Line chart, { $series ->
        [one] { $series } series
       *[other] { $series } series
    }
chart-pie-summary =
    Pie chart, { $slices ->
        [one] { $slices } slice
       *[other] { $slices } slices
    }
chart-legend-name = Chart legend

# Moving a row, a tile or a tab without dragging it (data views, tab strips).
# The submenu, in a row's or tab's context menu, that holds the commands moving it.
data-view-move-submenu = Move
data-view-move-up = Move Up
data-view-move-down = Move Down
data-view-move-to-top = Move to Top
data-view-move-to-bottom = Move to Bottom
data-view-move-left = Move Left
data-view-move-right = Move Right
data-view-move-to-start = Move to Start
data-view-move-to-end = Move to End
# Makes a tree row a child of the row above it (indent).
data-view-move-into-previous = Move Into Previous
# Makes a tree row the next sibling of its parent (outdent).
data-view-move-out-one-level = Move Out One Level
# Announced after a row or tab moved: $name is its text, $position its new place, $count how many there are.
a11y-data-view-moved-to-position = { $name } moved to { $position } of { $count }
a11y-data-view-moved-to-position-unnamed = Moved to { $position } of { $count }
# Announced after a tree row moved in or out: $level is its new depth, 1 at the top.
a11y-data-view-moved-to-level = { $name } moved to level { $level }
a11y-data-view-moved-to-level-unnamed = Moved to level { $level }

# The name of a table header's filter button: $column is the column's title.
table-header-filter-trigger = Filter by { $column }
