// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the snackbar and the toasts. teksilo-widgets puts
//! them in its `styles` beside the other crates' recipes.

// The lower crates' recipes the dialogs use, under the paths they name them by
// (migration scaffolding, as in teksilo-widgets' `common`).
pub(crate) use teksilo_widgets_collections::styles::recipe_standard_item_style;
pub(crate) use teksilo_widgets_controls::styles::RecipeButtonStyle;

pub mod recipe_snackbar_style;
pub mod recipe_toast_style;

pub use recipe_snackbar_style::{RecipeSnackbarStyle, SnackbarRecipe};
pub use recipe_toast_style::{RecipeToastStyle, ToastRecipe};
