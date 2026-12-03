# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-base: the English (source language) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/en-US.ftl says
# how an application registers and overrides it.

a11y-dialog-name = Dialog
a11y-tooltip-name = Tooltip
keystroke-modifier-ctrl = Ctrl
keystroke-modifier-shift = Shift
keystroke-modifier-alt = Alt
keystroke-modifier-super = Super
keystroke-separator = +
keystroke-key-space = Space
keystroke-key-enter = Enter
keystroke-key-escape = Esc
keystroke-key-tab = Tab
keystroke-key-backspace = Backspace
keystroke-key-delete = Del
keystroke-key-arrow-up = Up
keystroke-key-arrow-down = Down
keystroke-key-arrow-left = Left
keystroke-key-arrow-right = Right
keystroke-key-home = Home
keystroke-key-end = End
keystroke-key-page-up = PageUp
keystroke-key-page-down = PageDown

# Rich tooltip "more" disclosure label (the Accordion title revealing the
# long-form body inside a sticky rich tooltip).
tooltip-more = More

# Built-in text-field / rich-text context menu items.
menu-cut = Cut
menu-copy = Copy
menu-paste = Paste
menu-paste-unformatted = Paste Unformatted
menu-select-all = Select All
menu-undo = Undo
menu-redo = Redo

# The group holding the standard edit shortcuts every window registers
# (cut, copy, paste, undo, redo, select all), named from the menu-* rows.
shortcut-category-edit = Edit
# The command, rebindable in the shortcut settings, that moves keyboard
# focus to the next large part of a window (a side panel, the centre, a
# bottom panel): F6 by default.
shortcut-focus-next-region = Next Region
# The same command backwards: Shift+F6 by default.
shortcut-focus-previous-region = Previous Region
# The group the two region commands are listed under in the shortcut
# settings and the command palette.
shortcut-category-navigation = Navigation

# The OK and Cancel labels of a modal's standard buttons: the message box's,
# the input dialog's and the calendar dialog's, which read them through
# modal::ok_label and modal::cancel_label. The ids keep their messagebox-
# prefix.
messagebox-btn-ok = OK
messagebox-btn-cancel = Cancel
