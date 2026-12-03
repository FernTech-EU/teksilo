<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-text

The text-editing layer of the Teksilo widget library: `TextInputField`, the
single-line editable text surface every text field is built on, its
`ValidationStrip`, `EditSource`, the text input and text selection recipes,
and the runtime the multi-line editors share with the field (composition,
the platform input system's journal, caret blink, notices, the text paint
pass).

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::primitives::TextInputField` for example. The
split into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
