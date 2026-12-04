// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Cross-widget shared infrastructure.
//!
//! Helpers and types reused by more than one widget in `teksilo-widgets` but
//! that don't fit cleanly under any single widget's module. Members are
//! re-exported by their submodule name; rebinding through `common::*`
//! is intentional so the widget code reads `common::datetime::Date`
//! without dragging the underlying crate name (`jiff`) into the public
//! surface.

// The modules of `common` that are in `teksilo-widgets-base`. Public ones keep
// their path here; `scroll` and `standard_edit` are the base's internals whose
// public items this crate's root re-exports (`OverscrollBehavior`,
// `localize_standard_shortcuts`).
pub(crate) use teksilo_widgets_base::common::{scroll, standard_edit};
// Named by doc links only, since the editors moved out.
#[cfg(doc)]
pub(crate) use teksilo_widgets_base::common::text_nav;
#[doc(inline)]
pub use teksilo_widgets_base::common::{drag_autoscroll, scrollable};
// The date and time support of `teksilo-widgets-pickers`, at its path of
// before the split.
#[doc(inline)]
pub use teksilo_widgets_pickers::common::datetime;
// The row moves of `teksilo-widgets-collections`, at their path of before the
// split.
#[doc(inline)]
pub use teksilo_widgets_collections::common::ordered_move;

#[cfg(test)]
mod caret_blink_cost_tests;
