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
    column_geometry, conformance_box, interaction, item_focus, range_nav, scroll, standard_edit,
    text_nav,
};
#[doc(inline)]
pub use teksilo_widgets_base::common::{drag_autoscroll, scrollable};

#[cfg(test)]
mod caret_blink_cost_tests;
pub(crate) mod composition;
pub mod datetime;
pub(crate) mod document_offsets;
pub(crate) mod drop_bands;
#[cfg(test)]
mod editor_focus_tests;
pub(crate) mod editor_runtime;
#[cfg(test)]
mod ime_commit_record_tests;
pub(crate) mod input_batch;
pub(crate) mod input_editor;
pub(crate) mod input_journal;
pub(crate) mod input_trace;
pub(crate) mod list_nav;
pub(crate) mod notices;
pub mod ordered_move;
pub(crate) mod pending_arrivals;
pub(crate) mod row_metrics;
pub(crate) mod row_offsets;
pub(crate) mod row_reveal;
pub(crate) mod text_scroll;
pub(crate) mod tree_a11y;
pub(crate) mod tree_expand;
pub(crate) mod type_ahead;
pub(crate) mod viewport;
pub(crate) mod word_step;
pub(crate) mod wrapped_caret;
