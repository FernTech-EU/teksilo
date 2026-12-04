<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-fields

The text-entry controls of the Teksilo widget library: `TextInput`,
`PasswordField`, `SearchField`, `SpinBox`, `FilePickerField` and
`TextScaleControl`, with the search field and spin box recipe styles. They are
built from the text field engine of `teksilo-widgets-text` and the buttons of
`teksilo-widgets-controls`.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::text_input::TextInput` for example. The split
into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
