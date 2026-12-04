// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the splitter and the tabs. teksilo-widgets puts them
//! in its `styles` beside the other crates' recipes.

// The lower crates' recipes the containers use, under the paths they name
// them by (migration scaffolding, as in `common`).
pub(crate) use teksilo_widgets_base::styles::recipe_menu_item_style;
pub(crate) use teksilo_widgets_controls::styles::{recipe_button_style, recipe_icon_button_style};

pub mod recipe_splitter_style;
pub mod recipe_tab_style;

pub use recipe_splitter_style::{RecipeSplitterStyle, SplitterRecipe};
pub use recipe_tab_style::{RecipeTabStyle, TabRecipe};
