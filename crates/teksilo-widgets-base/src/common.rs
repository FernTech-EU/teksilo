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

// Used by teksilo-widgets.
#[doc(hidden)]
pub mod column_geometry;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod conformance_box;
pub mod drag_autoscroll;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod interaction;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod item_focus;
// Used by teksilo-widgets (the text field, the editors, the log view).
#[doc(hidden)]
pub mod primary_selection;
// Used by teksilo-widgets and teksilo-scene (`option_blocks_key`).
#[doc(hidden)]
pub mod range_nav;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod scroll;
pub mod scrollable;
// Used by teksilo-widgets and teksilo-app (`localize_standard_shortcuts`).
#[doc(hidden)]
pub mod standard_edit;
// Used by teksilo-widgets.
#[doc(hidden)]
pub mod text_nav;
