<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-dialogs

The modal and transient surfaces and the ready-made application panels of the
Teksilo widget library: `Dialog`, `MessageBox`, `InputDialog`, `Stepper` and
`Wizard`, `Snackbar`, toasts with the notification log and its bell button,
`CommandPalette`, `ShortcutSettings`, `PrivacySettings` (feature `telemetry`),
`ThemeSwitcher` and `LanguageSwitcher`, and the snackbar and toast recipe
styles. They are built from the base layer of `teksilo-widgets-base`, the text
and editor crates, the controls of `teksilo-widgets-controls`, the fields of
`teksilo-widgets-fields` and the data views of `teksilo-widgets-collections`.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::message_box::MessageBox` for example. The
split into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
