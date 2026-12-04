// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the calendar, the colour picker and the date edit.
//! teksilo-widgets puts them in its `styles` beside the other crates'
//! recipes.

// The text crate's recipe the date and time fields use, under the paths they
// name it by (migration scaffolding, as in `common`).
pub(crate) use teksilo_widgets_text::styles::{TextInputRecipe, recipe_text_input_style};

pub mod recipe_calendar_style;
pub mod recipe_color_picker_style;
pub mod recipe_date_edit_style;

pub use recipe_calendar_style::{CalendarRecipe, RecipeCalendarStyle};
pub use recipe_color_picker_style::{ColorPickerRecipe, RecipeColorPickerStyle};
pub use recipe_date_edit_style::{DateEditRecipe, RecipeDateEditStyle};
