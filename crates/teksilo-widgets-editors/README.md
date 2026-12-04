<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-editors

The multi-line document editors of the Teksilo widget library:
`RichTextEditor` (and its read-only viewer), `CodeEditor`, `PlainTextEditor`
and `LogView`, the editors' rebindable shortcuts (`FormatShortcut`,
`CodeShortcut`) and the rich text editor recipe.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::rich_text::RichTextEditor` for example. The
split into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
