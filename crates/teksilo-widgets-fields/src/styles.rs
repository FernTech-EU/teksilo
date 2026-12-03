// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the search field and the spin box. teksilo-widgets
//! puts them in its `styles` beside the other crates' recipes.

// The text crate's and the base's recipes the fields and these recipes use,
// under the paths they name them by (migration scaffolding, as in `common`).
pub(crate) use teksilo_widgets_base::styles::RecipePopoverStyle;
pub(crate) use teksilo_widgets_text::styles::{
    RecipeTextInputStyle, TextInputRecipe, recipe_text_input_style,
};

pub mod recipe_search_field_style;
pub mod recipe_spin_box_style;

pub use recipe_search_field_style::{RecipeSearchFieldStyle, SearchFieldRecipe};
pub use recipe_spin_box_style::RecipeSpinBoxStyle;
