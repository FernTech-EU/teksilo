// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Default `Recipe*Style` impls — the IntUI look ships here. Apps that
//! want a different design language write their own `impl FooStyle`
//! blocks (per-call via `Foo::style(...)` or theme-wide via
//! `theme.style_slots`).
//!
//! Each impl widget composes a small subtree (or for chrome-dense
//! widgets like Toggle, a tiny private leaf widget that paints
//! directly) so the public `Foo` widget itself stays pure
//! composition over the `FooStyle` trait — no `paint()` method on
//! any themable widget.

// The recipes of `teksilo-widgets-base`, at their paths of before the split:
// the modules rendered here, the flat names listed as re-exports of them (see
// `primitives`), and the base's shared palette helper for this crate's recipes.
pub(crate) use teksilo_widgets_base::styles::window_resolution_colors;
#[doc(no_inline)]
pub use teksilo_widgets_base::styles::{
    CardRecipe, DialogRecipe, MenuItemRecipe, PanelRecipe, PopoverRecipe, RecipeCardStyle,
    RecipeDialogStyle, RecipeMenuItemStyle, RecipePanelStyle, RecipePopoverStyle,
    RecipeScrollBarStyle, RecipeTooltipStyle, ScrollBarRecipe, TooltipRecipe,
};
// The recipes of `teksilo-widgets-text`, likewise.
#[doc(inline)]
pub use teksilo_widgets_base::styles::{
    recipe_card_style, recipe_dialog_style, recipe_menu_item_style, recipe_panel_style,
    recipe_popover_style, recipe_scroll_bar_style, recipe_tooltip_style,
};
#[doc(no_inline)]
pub use teksilo_widgets_text::styles::{
    RecipeTextInputStyle, RecipeTextSelectionStyle, TextInputRecipe, TextSelectionRecipe,
};
#[doc(inline)]
pub use teksilo_widgets_text::styles::{recipe_text_input_style, recipe_text_selection_style};
// The recipe of `teksilo-widgets-editors`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_editors::styles::RecipeRichTextEditorStyle;
#[doc(inline)]
pub use teksilo_widgets_editors::styles::recipe_rich_text_editor_style;

pub mod recipe_avatar_style;
pub mod recipe_badge_style;
pub mod recipe_banner_style;
pub mod recipe_button_style;
pub mod recipe_calendar_style;
pub mod recipe_checkbox_style;
pub mod recipe_color_picker_style;
pub mod recipe_combo_box_style;
pub mod recipe_date_edit_style;
pub mod recipe_drop_target_style;
pub mod recipe_drop_zone_style;
pub mod recipe_grid_view_style;
pub mod recipe_icon_button_style;
pub mod recipe_link_style;
pub mod recipe_list_container_style;
pub mod recipe_progress_bar_style;
pub mod recipe_radio_style;
pub mod recipe_radio_tile_style;
pub mod recipe_search_field_style;
pub mod recipe_segmented_control_style;
pub mod recipe_slider_style;
pub mod recipe_snackbar_style;
pub mod recipe_spin_box_style;
pub mod recipe_split_button_style;
pub mod recipe_splitter_style;
pub mod recipe_standard_item_style;
pub mod recipe_tab_style;
pub mod recipe_table_style;
pub mod recipe_toast_style;
pub mod recipe_toggle_style;

pub use recipe_avatar_style::{AvatarRecipe, RecipeAvatarStyle};
pub use recipe_badge_style::{BadgeRecipe, RecipeBadgeStyle};
pub use recipe_banner_style::{BannerRecipe, RecipeBannerStyle};
pub use recipe_button_style::RecipeButtonStyle;
pub use recipe_calendar_style::{CalendarRecipe, RecipeCalendarStyle};
pub use recipe_checkbox_style::{CheckboxRecipe, RecipeCheckboxStyle};
pub use recipe_color_picker_style::{ColorPickerRecipe, RecipeColorPickerStyle};
pub use recipe_combo_box_style::{ComboBoxRecipe, RecipeComboBoxStyle};
pub use recipe_date_edit_style::{DateEditRecipe, RecipeDateEditStyle};
pub use recipe_drop_target_style::{DropTargetRecipe, RecipeDropTargetStyle};
pub use recipe_drop_zone_style::{DropZoneRecipe, RecipeDropZoneStyle};
pub use recipe_grid_view_style::RecipeGridViewStyle;
pub use recipe_icon_button_style::{IconButtonRecipe, RecipeIconButtonStyle};
pub use recipe_link_style::{LinkRecipe, RecipeLinkStyle};
pub use recipe_list_container_style::RecipeListContainerStyle;
pub use recipe_progress_bar_style::{ProgressBarRecipe, RecipeProgressBarStyle};
pub use recipe_radio_style::{RadioRecipe, RecipeRadioStyle};
pub use recipe_radio_tile_style::{
    RADIO_TILE_CORNER_RADIUS, RADIO_TILE_VERTICAL_ROW_HEIGHT, RadioTileRecipe, RecipeRadioTileStyle,
};
pub use recipe_search_field_style::{RecipeSearchFieldStyle, SearchFieldRecipe};
pub use recipe_segmented_control_style::{RecipeSegmentedControlStyle, SegmentedControlRecipe};
pub use recipe_slider_style::{RecipeSliderStyle, SliderRecipe};
pub use recipe_snackbar_style::{RecipeSnackbarStyle, SnackbarRecipe};
pub use recipe_spin_box_style::RecipeSpinBoxStyle;
pub use recipe_split_button_style::RecipeSplitButtonStyle;
pub use recipe_splitter_style::{RecipeSplitterStyle, SplitterRecipe};
pub use recipe_standard_item_style::{RecipeStandardItemStyle, StandardItemRecipe};
pub use recipe_tab_style::{RecipeTabStyle, TabRecipe};
pub use recipe_table_style::{RecipeTableStyle, TableRecipe};
pub use recipe_toast_style::{RecipeToastStyle, ToastRecipe};
pub use recipe_toggle_style::{RecipeToggleStyle, ToggleRecipe};
