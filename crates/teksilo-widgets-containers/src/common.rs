// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The shared internals the containers name under `common`: the base's and
//! the collections' modules, re-imported under the paths they had in
//! teksilo-widgets (migration scaffolding, as in teksilo-widgets' `common`).

pub(crate) use teksilo_widgets_base::common::{drag_autoscroll, interaction, range_nav};
pub(crate) use teksilo_widgets_collections::common::ordered_move;
