// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The text-editing machinery the field shares with the editors: composition,
//! the platform input system's journal and batch, notices, caret blink and
//! debounce, document offsets and word steps.
//!
//! Private to this crate; what the other widget crates use of it is listed
//! in [`crate::runtime`].

// The base's shared internals this crate's modules use, under their old
// names (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::common::{
    interaction, primary_selection, standard_edit, text_nav,
};

pub(crate) mod composition;
pub(crate) mod document_offsets;
pub(crate) mod editor_runtime;
pub(crate) mod input_batch;
pub(crate) mod input_editor;
pub(crate) mod input_journal;
pub(crate) mod input_trace;
pub(crate) mod notices;
pub(crate) mod pending_arrivals;
pub(crate) mod surface_place;
pub(crate) mod word_step;
