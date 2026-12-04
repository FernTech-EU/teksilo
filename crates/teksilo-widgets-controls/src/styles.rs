// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The default styles of the controls. teksilo-widgets puts them in its
//! `styles` beside the other crates' recipes.

// The base's recipes and palette helper this crate's controls and recipes use,
// under the paths they name them by (migration scaffolding, as in `common`).
// The card recipe is named by a doc link only, the tooltip recipe by tests only.
#[cfg(doc)]
pub(crate) use teksilo_widgets_base::styles::RecipeCardStyle;
pub(crate) use teksilo_widgets_base::styles::RecipePopoverStyle;
pub(crate) use teksilo_widgets_base::styles::window_resolution_colors;
#[cfg(test)]
pub(crate) use teksilo_widgets_base::styles::{RecipeTooltipStyle, recipe_tooltip_style};

pub mod recipe_avatar_style;
pub mod recipe_badge_style;
pub mod recipe_banner_style;
pub mod recipe_button_style;
pub mod recipe_checkbox_style;
pub mod recipe_drop_target_style;
pub mod recipe_drop_zone_style;
pub mod recipe_icon_button_style;
pub mod recipe_link_style;
pub mod recipe_progress_bar_style;
pub mod recipe_radio_style;
pub mod recipe_radio_tile_style;
pub mod recipe_segmented_control_style;
pub mod recipe_slider_style;
pub mod recipe_split_button_style;
pub mod recipe_toggle_style;

pub use recipe_avatar_style::{AvatarRecipe, RecipeAvatarStyle};
pub use recipe_badge_style::{BadgeRecipe, RecipeBadgeStyle};
pub use recipe_banner_style::{BannerRecipe, RecipeBannerStyle};
pub use recipe_button_style::RecipeButtonStyle;
pub use recipe_checkbox_style::{CheckboxRecipe, RecipeCheckboxStyle};
pub use recipe_drop_target_style::{DropTargetRecipe, RecipeDropTargetStyle};
pub use recipe_drop_zone_style::{DropZoneRecipe, RecipeDropZoneStyle};
pub use recipe_icon_button_style::{IconButtonRecipe, RecipeIconButtonStyle};
pub use recipe_link_style::{LinkRecipe, RecipeLinkStyle};
pub use recipe_progress_bar_style::{ProgressBarRecipe, RecipeProgressBarStyle};
pub use recipe_radio_style::{RadioRecipe, RecipeRadioStyle};
pub use recipe_radio_tile_style::{
    RADIO_TILE_CORNER_RADIUS, RADIO_TILE_VERTICAL_ROW_HEIGHT, RadioTileRecipe, RecipeRadioTileStyle,
};
pub use recipe_segmented_control_style::{RecipeSegmentedControlStyle, SegmentedControlRecipe};
pub use recipe_slider_style::{RecipeSliderStyle, SliderRecipe};
pub use recipe_split_button_style::RecipeSplitButtonStyle;
pub use recipe_toggle_style::{RecipeToggleStyle, ToggleRecipe};
