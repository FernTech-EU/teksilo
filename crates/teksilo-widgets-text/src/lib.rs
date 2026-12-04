// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::manual_find,
    clippy::redundant_guards,
    clippy::needless_range_loop,
    clippy::explicit_counter_loop,
    clippy::if_same_then_else,
    dead_code
)]

//! The text-editing layer of the Teksilo widget library: `TextInputField`,
//! the single-line editable text surface every text field is built on, its
//! validation strip, [`EditSource`], the text input and text selection
//! recipes, and the runtime the multi-line editors share with the field.
//!
//! Applications use these through `teksilo-widgets`, which re-exports every
//! public item of this crate at the path it has there
//! (`teksilo_widgets::primitives::TextInputField`,
//! `teksilo_widgets::EditSource`, ...). Items marked `#[doc(hidden)]` are
//! shared with the other `teksilo-widgets-*` crates and are not part of any
//! API.

// The base's modules this crate's widgets use, under their old names
// (migration scaffolding, as in teksilo-widgets' `common`).
#[cfg(test)]
pub(crate) use teksilo_widgets_base::scroll_bar;
pub(crate) use teksilo_widgets_base::{
    keystroke_format, menu_item, menu_list, text_base_direction,
};

pub(crate) mod common;
// Used by teksilo-widgets-editors and teksilo-widgets (`edit_source::EditSource`).
#[doc(hidden)]
pub mod edit_source;
pub mod primitives;
// The editor runtime: what the other widget crates use of this crate's
// internals (see its documentation). Used by teksilo-widgets-editors and
// teksilo-widgets.
#[doc(hidden)]
pub mod runtime;
pub mod styles;
pub(crate) mod text_paint;

pub use edit_source::EditSource;
