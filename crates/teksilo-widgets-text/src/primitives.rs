// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The text field and its validation strip. teksilo-widgets puts them in its
//! `primitives` beside the base's.

// The base's primitives, under the paths this crate's modules name them by
// (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::primitives::*;

/// `TextInputField` — raw editable text surface primitive built on the
/// `text-typeset` / `text-document` stack. Consumed by `TextInput` (the
/// styled composite) and `SpinBox` (numeric input) and available to
/// third-party composites that need inline editable text.
pub mod text_input_field;
pub mod validation_strip;

pub use text_input_field::{
    AtRevealPolicy, EchoMode, InputPurpose, TextFieldHandle, TextInputField,
};
pub use validation_strip::ValidationStrip;
