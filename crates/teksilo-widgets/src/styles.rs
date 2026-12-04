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
// the modules rendered here and the flat names listed as re-exports of them
// (see `primitives`).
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
// The recipes of `teksilo-widgets-controls`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_controls::styles::{
    AvatarRecipe, BadgeRecipe, BannerRecipe, CheckboxRecipe, DropTargetRecipe, DropZoneRecipe,
    IconButtonRecipe, LinkRecipe, ProgressBarRecipe, RADIO_TILE_CORNER_RADIUS,
    RADIO_TILE_VERTICAL_ROW_HEIGHT, RadioRecipe, RadioTileRecipe, RecipeAvatarStyle,
    RecipeBadgeStyle, RecipeBannerStyle, RecipeButtonStyle, RecipeCheckboxStyle,
    RecipeDropTargetStyle, RecipeDropZoneStyle, RecipeIconButtonStyle, RecipeLinkStyle,
    RecipeProgressBarStyle, RecipeRadioStyle, RecipeRadioTileStyle, RecipeSegmentedControlStyle,
    RecipeSliderStyle, RecipeSplitButtonStyle, RecipeToggleStyle, SegmentedControlRecipe,
    SliderRecipe, ToggleRecipe,
};
#[doc(inline)]
pub use teksilo_widgets_controls::styles::{
    recipe_avatar_style, recipe_badge_style, recipe_banner_style, recipe_button_style,
    recipe_checkbox_style, recipe_drop_target_style, recipe_drop_zone_style,
    recipe_icon_button_style, recipe_link_style, recipe_progress_bar_style, recipe_radio_style,
    recipe_radio_tile_style, recipe_segmented_control_style, recipe_slider_style,
    recipe_split_button_style, recipe_toggle_style,
};
// The recipes of `teksilo-widgets-fields`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_fields::styles::{
    RecipeSearchFieldStyle, RecipeSpinBoxStyle, SearchFieldRecipe,
};
#[doc(inline)]
pub use teksilo_widgets_fields::styles::{recipe_search_field_style, recipe_spin_box_style};
// The recipes of `teksilo-widgets-pickers`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_pickers::styles::{
    CalendarRecipe, ColorPickerRecipe, DateEditRecipe, RecipeCalendarStyle, RecipeColorPickerStyle,
    RecipeDateEditStyle,
};
#[doc(inline)]
pub use teksilo_widgets_pickers::styles::{
    recipe_calendar_style, recipe_color_picker_style, recipe_date_edit_style,
};

// The recipes of `teksilo-widgets-collections`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_collections::styles::{
    ComboBoxRecipe, RecipeComboBoxStyle, RecipeGridViewStyle, RecipeListContainerStyle,
    RecipeStandardItemStyle, RecipeTableStyle, StandardItemRecipe, TableRecipe,
};
#[doc(inline)]
pub use teksilo_widgets_collections::styles::{
    recipe_combo_box_style, recipe_grid_view_style, recipe_list_container_style,
    recipe_standard_item_style, recipe_table_style,
};

// The recipes of `teksilo-widgets-containers`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_containers::styles::{
    RecipeSplitterStyle, RecipeTabStyle, SplitterRecipe, TabRecipe,
};
#[doc(inline)]
pub use teksilo_widgets_containers::styles::{recipe_splitter_style, recipe_tab_style};

// The recipes of `teksilo-widgets-dialogs`, likewise.
#[doc(no_inline)]
pub use teksilo_widgets_dialogs::styles::{
    RecipeSnackbarStyle, RecipeToastStyle, SnackbarRecipe, ToastRecipe,
};
#[doc(inline)]
pub use teksilo_widgets_dialogs::styles::{recipe_snackbar_style, recipe_toast_style};
