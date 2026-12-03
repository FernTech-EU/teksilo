// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the combo box, the grid view, the list containers,
//! the standard rows and the tables. teksilo-widgets puts them in its
//! `styles` beside the other crates' recipes.

// The base's recipes the data views use, under the paths they name them by
// (migration scaffolding, as in `common`).
pub(crate) use teksilo_widgets_base::styles::{RecipePopoverStyle, recipe_menu_item_style};

pub mod recipe_combo_box_style;
pub mod recipe_grid_view_style;
pub mod recipe_list_container_style;
pub mod recipe_standard_item_style;
pub mod recipe_table_style;

pub use recipe_combo_box_style::{ComboBoxRecipe, RecipeComboBoxStyle};
pub use recipe_grid_view_style::RecipeGridViewStyle;
pub use recipe_list_container_style::RecipeListContainerStyle;
pub use recipe_standard_item_style::{RecipeStandardItemStyle, StandardItemRecipe};
pub use recipe_table_style::{RecipeTableStyle, TableRecipe};
