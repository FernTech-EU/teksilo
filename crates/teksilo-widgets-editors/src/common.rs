// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! What the editors share among themselves: the scroll behaviour of a text
//! surface and the caret of a wrapped line.

// The base's shared internals and the editor runtime of
// `teksilo-widgets-text`, under the module names they had in teksilo-widgets
// (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::common::{
    drag_autoscroll, interaction, primary_selection, scroll, scrollable, standard_edit, text_nav,
};
pub(crate) use teksilo_widgets_text::runtime::{
    composition, document_offsets, editor_runtime, input_editor, input_trace, notices,
    pending_arrivals, surface_place, word_step,
};

#[cfg(test)]
mod editor_focus_tests;
#[cfg(test)]
mod ime_commit_record_tests;
pub(crate) mod text_scroll;
pub(crate) mod wrapped_caret;
