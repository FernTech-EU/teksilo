// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the text field and of text selection.
//! teksilo-widgets puts them in its `styles` beside the other crates' recipes.

pub mod recipe_text_input_style;
pub mod recipe_text_selection_style;

pub use recipe_text_input_style::{RecipeTextInputStyle, TextInputRecipe};
pub use recipe_text_selection_style::{RecipeTextSelectionStyle, TextSelectionRecipe};
