// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The row infrastructure the data views share: row metrics and offsets, row
//! moves, keyboard navigation, type-ahead, tree expansion and accessibility.
//! teksilo-widgets puts `ordered_move` in its `common` beside the other
//! crates' shared modules.

// The base's shared internals the data views use, under the path they name
// them by (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::common::{
    column_geometry, drag_autoscroll, interaction, item_focus, range_nav, scroll, scrollable,
    standard_edit,
};
// Named by doc links only.
#[cfg(doc)]
pub(crate) use teksilo_widgets_base::common::text_nav;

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
