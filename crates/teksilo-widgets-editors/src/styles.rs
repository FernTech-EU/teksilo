// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default style of the rich text editor. teksilo-widgets puts it in its
//! `styles` beside the other crates' recipes.

// The text crate's recipes this one is drawn from, under the paths this
// crate's modules name them by (migration scaffolding, as in `common`).
#[cfg(test)]
pub(crate) use teksilo_widgets_text::styles::recipe_text_input_style;
pub(crate) use teksilo_widgets_text::styles::{RecipeTextSelectionStyle, TextInputRecipe};

pub mod recipe_rich_text_editor_style;

pub use recipe_rich_text_editor_style::RecipeRichTextEditorStyle;
