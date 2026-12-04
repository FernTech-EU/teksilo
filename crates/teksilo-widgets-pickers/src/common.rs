// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The date and time support the pickers share. teksilo-widgets puts
//! `datetime` in its `common` beside the other crates' shared modules.

// The base's shared internals the pickers use, under the path they name them
// by (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_base::common::{
    conformance_box, interaction, item_focus, range_nav,
};

pub mod datetime;
