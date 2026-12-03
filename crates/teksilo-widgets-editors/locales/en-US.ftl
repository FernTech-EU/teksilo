# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-editors: the English (source language) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/en-US.ftl says
# how an application registers and overrides it.

# Built-in text-field / rich-text context menu items.
menu-open-link = Open Link
menu-toggle-blockquote = Toggle blockquote
menu-remove-blockquote = Remove blockquote

# The description of a CodeEditor that takes Tab, telling a reader how to
# leave it (WCAG 2.1.2). $next and $previous are key chords written for the
# platform and the locale: "Ctrl+Tab" and "Ctrl+Shift+Tab" here, "Strg+Tab"
# in German, "⌃⇥" on macOS. See
# crates/teksilo-widgets-editors/src/code_editor/keyboard.rs.
code-editor-tab-escape-hint = Tab indents. { $next } moves to the next control, { $previous } to the previous one.

# The description of a RichTextEditor that takes Tab, telling a reader what
# Tab does there and how to leave it (WCAG 2.1.2). $next and $previous are
# key chords written for the platform and the locale, as in
# code-editor-tab-escape-hint. See
# crates/teksilo-widgets-editors/src/rich_text/keyboard.rs.
rich-text-tab-escape-hint = Tab indents, inserts a tab or moves to the next table cell. { $next } moves to the next control, { $previous } to the previous one.

# The editors' own shortcuts, listed while such an editor exists:
# RichTextEditor's format.* and CodeEditor's code.* commands.
shortcut-format-bold = Bold
shortcut-format-italic = Italic
shortcut-format-underline = Underline
shortcut-format-insert-paragraph = Insert Paragraph
shortcut-code-toggle-comment = Toggle Comment
shortcut-code-duplicate = Duplicate
shortcut-category-format = Format
shortcut-category-code = Code
