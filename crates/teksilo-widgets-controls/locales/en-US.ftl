# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-controls: the English (source language) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/en-US.ftl says
# how an application registers and overrides it.

segmented-control-more = More options
breadcrumb-overflow = Show hidden path
a11y-breadcrumb-current-page-value = current page
a11y-builtin-browse = Browse
a11y-builtin-expand = Expand
a11y-builtin-search = Search
a11y-builtin-copy = Copy
a11y-builtin-clear = Clear
a11y-builtin-add = Add
a11y-builtin-bell = Notifications
a11y-builtin-menu = Menu
a11y-builtin-more = More actions
a11y-builtin-visibility = Toggle visibility

# Slider: the assistive-technology action that puts the value back to the
# default the application declared, as a double-click on the slider does.
# See `Slider::default_value` in crates/teksilo-widgets-controls/src/slider.rs.
slider-reset-to-default = Reset to default

# DropZone live-region announcements. An OS drag-drop has no AT verb, so
# a Live::Polite status line narrates hover / drop for screen readers.
# Singular vs plural is selected in Rust (not a Fluent select expression)
# so the `tr_widget!` compile-time English fallback works for apps that
# don't register the framework bundle. Consumed by
# crates/teksilo-widgets-controls/src/drop_zone.rs.
drop-zone-hover-file-one = Drop to add 1 file
drop-zone-hover-file-many = Drop to add { $count } files
drop-zone-hover-text = Drop to add text
drop-zone-hover-link-one = Drop to add 1 link
drop-zone-hover-link-many = Drop to add { $count } links
drop-zone-hover-generic = Drop here
drop-zone-hover-reject = This item can't be dropped here
drop-zone-added-file-one = Added 1 file
drop-zone-added-file-many = Added { $count } files
drop-zone-added-text = Added text
drop-zone-added-link-one = Added 1 link
drop-zone-added-link-many = Added { $count } links
drop-zone-rejected = Item not accepted

# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
split-button-show-menu = Show dropdown menu
