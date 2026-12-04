<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-pickers

The value pickers of the Teksilo widget library: `Calendar`, `DateEdit`,
`TimeEdit`, `DateTimeEdit`, `DateRangeEdit`, `ColorPicker`, `ColorEdit` and
`HexColorInput`, the date and time support they share (`common::datetime`),
and the calendar, colour picker and date edit recipe styles. They are built
from the text field engine of `teksilo-widgets-text`, the buttons of
`teksilo-widgets-controls` and the fields of `teksilo-widgets-fields`.

Applications do not depend on it directly: they use
[`teksilo-widgets`](https://crates.io/crates/teksilo-widgets) (or the
`teksilo` umbrella crate), which re-exports every public item of this crate at
the same path, `teksilo_widgets::date_edit::DateEdit` for example. The split
into several crates only shortens rebuilds; the API is the facade's.

Items marked `#[doc(hidden)]` are shared with the other `teksilo-widgets-*`
crates and are not part of any API: they may change in any release.

Licensed under the Mozilla Public License 2.0.
