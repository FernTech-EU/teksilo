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
// their path here; the others are the base's shared internals that the widgets
// of this crate use, re-imported under their old names (migration scaffolding:
// the later crates of the split name them from the base directly).
pub(crate) use teksilo_widgets_base::common::{
    column_geometry, interaction, item_focus, range_nav, scroll, standard_edit,
};
// Named by doc links only, since the editors moved out.
#[cfg(doc)]
pub(crate) use teksilo_widgets_base::common::text_nav;
#[doc(inline)]
pub use teksilo_widgets_base::common::{drag_autoscroll, scrollable};
// The editor runtime of `teksilo-widgets-text`, under the module name it had
// here (migration scaffolding, as above): `message_box` names its `TabKey`.
pub(crate) use teksilo_widgets_text::runtime::editor_runtime;
// The date and time support of `teksilo-widgets-pickers`, at its path of
// before the split.
#[doc(inline)]
pub use teksilo_widgets_pickers::common::datetime;

#[cfg(test)]
mod caret_blink_cost_tests;
pub(crate) mod drop_bands;
pub(crate) mod list_nav;
pub mod ordered_move;
pub(crate) mod row_metrics;
pub(crate) mod row_offsets;
pub(crate) mod row_reveal;
pub(crate) mod tree_a11y;
pub(crate) mod tree_expand;
pub(crate) mod type_ahead;
pub(crate) mod viewport;
