// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Default `StandardItemStyle` impl driven by paint-recipe data.
//!
//! `RecipeStandardItemStyle` reproduces the IntUI selection chrome
//! used by `StandardListItem` / `StandardTreeItem`: a rounded
//! selection background inset horizontally so the rounded corners
//! show, with content padded inside. Selection / hover / pressed all
//! cycle through the same `SurfaceRole::{Selected | AccentSubtle |
//! Pressed}` cascade.
//!
//! The host widget composes the row contents (`[checkbox?]
//! [leading?] [center?] label_column [Spacer] [trailing?]`) and
//! passes the result as `cfg.content`; this style only owns the
//! chrome.

use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::styles::{SharedStandardItemStyle, StandardItemStyle, StandardItemStyleConfig};
use teksilo_core::widget_id::WidgetId;
use teksilo_tokens::{BorderRole, CornerRadius, InputTokens, SurfaceRole, TargetRole};

use crate::primitives::{Expand, Padding, RectWidget, ZStack};
use teksilo_core::styles::density::{dp, spacing};

// IntUI design tokens for StandardListItem / StandardTreeItem.
// The recipe owns its own dimensions.
pub const STANDARD_ITEM_ICON_SIZE: f32 = 16.0;
pub const STANDARD_ITEM_SUBTITLE_ICON_SIZE: f32 = 12.0;
pub const STANDARD_ITEM_SLOT_GAP: f32 = 8.0;
pub const STANDARD_ITEM_SUBTITLE_SLOT_GAP: f32 = 6.0;
pub const STANDARD_ITEM_LABEL_SUBTITLE_GAP: f32 = 2.0;
pub const STANDARD_ITEM_PADDING_HORIZONTAL: f32 = 8.0;
pub const STANDARD_ITEM_PADDING_VERTICAL: f32 = 4.0;
pub const STANDARD_ITEM_MIN_HEIGHT_SINGLE_LINE: f32 = 28.0;
pub const STANDARD_ITEM_MIN_HEIGHT_TWO_LINE: f32 = 44.0;
/// Compression floor for the label column when the caller opted its label or
/// subtitle into truncation (`label_overflow` / `subtitle_overflow`). Wide
/// enough that a truncated label keeps a few glyphs before the ellipsis rather
/// than collapsing to nothing on a very narrow row.
pub const STANDARD_ITEM_LABEL_COLUMN_MIN_WIDTH: f32 = 48.0;
pub const STANDARD_ITEM_CHEVRON_COLUMN_WIDTH: f32 = 16.0;
pub const STANDARD_ITEM_TREE_INDENT_STEP: f32 = 16.0;
pub const STANDARD_ITEM_ITEM_CORNER_RADIUS: f32 = 8.0;
pub const STANDARD_ITEM_BG_HORIZONTAL_INSET: f32 = 4.0;
/// Keyboard-focus ring thickness for the current item while its view is focused.
pub const STANDARD_ITEM_FOCUS_RING_WIDTH: f32 = 1.5;
/// Border thickness drawn around a *selected* item (in the `BorderRole::Focused`
/// accent colour) even without keyboard focus. A non-color-alone, >= 3:1
/// boundary cue so selection is perceivable beyond the low-contrast
/// `surface_selected` wash (WCAG 1.4.1 Use of Color / 1.4.11 Non-text
/// Contrast). Thinner than the keyboard-focus ring so the two stay
/// distinguishable.
pub const STANDARD_ITEM_SELECTION_EDGE_WIDTH: f32 = 1.0;

/// Configurable dimensions for [`RecipeStandardItemStyle`].
///
/// The [`Default`] implementation reads the module-level `pub const` tokens,
/// so a `RecipeStandardItemStyle::default()` is identical to the old unit struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandardItemRecipe {
    pub icon_size: f32,
    pub subtitle_icon_size: f32,
    pub slot_gap: f32,
    pub subtitle_slot_gap: f32,
    pub label_subtitle_gap: f32,
    pub padding_horizontal: f32,
    pub padding_vertical: f32,
    pub min_height_single_line: f32,
    pub min_height_two_line: f32,
    pub chevron_column_width: f32,
    pub tree_indent_step: f32,
    pub item_corner_radius: f32,
    pub bg_horizontal_inset: f32,
    pub focus_ring_width: f32,
    pub selection_edge_width: f32,
}

impl StandardItemRecipe {
    /// This recipe's dimensions resolved against a density's [`InputTokens`].
    ///
    /// [`Default`] is `for_tokens(&InputTokens::default())` — the Compact
    /// ladder — so the shipped values below are the Compact column by
    /// construction and cannot drift from it.
    pub fn for_tokens(tokens: &InputTokens) -> Self {
        Self {
            icon_size: STANDARD_ITEM_ICON_SIZE,
            subtitle_icon_size: STANDARD_ITEM_SUBTITLE_ICON_SIZE,
            slot_gap: spacing(STANDARD_ITEM_SLOT_GAP, tokens),
            subtitle_slot_gap: spacing(STANDARD_ITEM_SUBTITLE_SLOT_GAP, tokens),
            label_subtitle_gap: spacing(STANDARD_ITEM_LABEL_SUBTITLE_GAP, tokens),
            padding_horizontal: spacing(STANDARD_ITEM_PADDING_HORIZONTAL, tokens),
            padding_vertical: spacing(STANDARD_ITEM_PADDING_VERTICAL, tokens),
            min_height_single_line: dp(
                STANDARD_ITEM_MIN_HEIGHT_SINGLE_LINE,
                TargetRole::Target,
                tokens,
            ),
            min_height_two_line: dp(
                STANDARD_ITEM_MIN_HEIGHT_TWO_LINE,
                TargetRole::Target,
                tokens,
            ),
            chevron_column_width: STANDARD_ITEM_CHEVRON_COLUMN_WIDTH,
            tree_indent_step: spacing(STANDARD_ITEM_TREE_INDENT_STEP, tokens),
            item_corner_radius: STANDARD_ITEM_ITEM_CORNER_RADIUS,
            bg_horizontal_inset: spacing(STANDARD_ITEM_BG_HORIZONTAL_INSET, tokens),
            focus_ring_width: STANDARD_ITEM_FOCUS_RING_WIDTH,
            selection_edge_width: STANDARD_ITEM_SELECTION_EDGE_WIDTH,
        }
    }
}

impl Default for StandardItemRecipe {
    fn default() -> Self {
        Self::for_tokens(&InputTokens::default())
    }
}

/// Default `StandardItemStyle` shipped with Teksilo.
#[derive(Debug, Default, Clone, Copy)]
pub struct RecipeStandardItemStyle {
    pub recipe: StandardItemRecipe,
}

impl RecipeStandardItemStyle {
    pub fn new(recipe: StandardItemRecipe) -> Self {
        Self { recipe }
    }

    /// This style with every dimension resolved against a density's
    /// [`InputTokens`], as `RecipeStandardItemStyle::for_tokens(&ctx.theme().input)` at
    /// the widget's own build site.
    ///
    /// [`Default`] is the `TargetDensity::Compact` projection, so a Compact
    /// tree gets exactly the values this module documents.
    pub fn for_tokens(tokens: &InputTokens) -> Self {
        Self {
            recipe: StandardItemRecipe::for_tokens(tokens),
        }
    }
}

impl StandardItemStyle for RecipeStandardItemStyle {
    fn make_body(&self, cfg: &StandardItemStyleConfig, ctx: &mut BuildContext) -> WidgetId {
        // Background — `Selected` (when selected, regardless of hover)
        // > `Pressed` > `AccentSubtle` (hover) > Transparent. Disabled
        // is always Transparent (it shouldn't appear "pickable").
        let bg_role = bg_signal(
            &cfg.is_selected,
            &cfg.is_pressed,
            &cfg.is_hovered,
            &cfg.is_disabled,
            &self
                .selection_emphasis()
                .emphasised(&cfg.is_focused, &cfg.is_window_active),
        );

        // Keyboard-focus ring: drawn on the *current* item (selected, in a
        // single-selection view) while that view holds keyboard focus AND the
        // last input was keyboard (`:focus-visible`) — so it appears during Tab
        // / arrow navigation but NOT on a mouse click, and clears on any pointer
        // input. Width collapses to 0 otherwise. `BorderRole::Focused` is the
        // theme's focus-ring color.
        // Border width: the strong keyboard-focus ring on the current item
        // during keyboard navigation, OR a thinner always-on selection boundary
        // for any selected item (WCAG 1.4.1 / 1.4.11: a non-color, >= 3:1 cue so
        // selection is perceivable beyond the pale wash), OR none.
        let focus_ring_width = self.recipe.focus_ring_width;
        let selection_edge_width = self.recipe.selection_edge_width;
        let ring_width = cfg
            .is_selected
            .zip3(&cfg.is_focused, &cfg.is_focus_visible)
            .map(move |(sel, foc, vis)| {
                if *sel && *foc && *vis {
                    focus_ring_width
                } else if *sel {
                    selection_edge_width
                } else {
                    0.0
                }
            });

        // Selection rect, inset horizontally so the rounded corners
        // visually float inside the row's full-width hit area.
        let bg_rect = ctx.add(
            RectWidget::new()
                .background(bg_role)
                .corner_radius(CornerRadius::uniform(self.recipe.item_corner_radius))
                .border_color(BorderRole::Focused)
                .border_width(ring_width),
        );
        let bg_padded = ctx.add(
            Padding::new(
                0.0,
                self.recipe.bg_horizontal_inset,
                0.0,
                self.recipe.bg_horizontal_inset,
            )
            .child(bg_rect),
        );

        // Content padding so slot widgets don't touch the bg edges.
        // `Expand::horizontal` makes the row claim the full row width
        // even when its slot widgets have small intrinsic sizes —
        // without this, ZStack would center the natural-width content
        // and leave (e.g.) tree chevrons shifted off the leading edge.
        let content_expanded = ctx.add(Expand::horizontal().child(cfg.content));
        let content_padded = ctx.add(
            Padding::symmetric(self.recipe.padding_vertical, self.recipe.padding_horizontal)
                .child(content_expanded),
        );

        ctx.add(ZStack::new().child(bg_padded).child(content_padded))
    }

    /// This recipe's own floor. The recipe was resolved against a density
    /// when the style was built, so `tokens` is not consulted again: a preset
    /// that wrote its own `min_height_single_line` gets exactly that number.
    fn min_height_single_line(&self, _tokens: &InputTokens) -> f32 {
        self.recipe.min_height_single_line
    }

    /// This recipe's own floor for a two-line row, on the same terms as
    /// [`min_height_single_line`](Self::min_height_single_line).
    fn min_height_two_line(&self, _tokens: &InputTokens) -> f32 {
        self.recipe.min_height_two_line
    }
}

/// The `StandardItemStyle` a row built here renders with when it carries no
/// per-call override: the theme's slot, else the shipped recipe resolved
/// against the theme's density.
// Used by teksilo-widgets (the notification log).
#[doc(hidden)]
pub fn resolve_standard_item_style(ctx: &BuildContext) -> SharedStandardItemStyle {
    ctx.theme()
        .style_slots
        .standard_item
        .clone()
        .unwrap_or_else(|| {
            std::rc::Rc::new(RecipeStandardItemStyle::for_tokens(&ctx.theme().input))
                as SharedStandardItemStyle
        })
}

fn bg_signal(
    is_selected: &Signal<bool>,
    is_pressed: &Signal<bool>,
    is_hovered: &Signal<bool>,
    is_disabled: &Signal<bool>,
    emphasised: &Signal<bool>,
) -> Signal<SurfaceRole> {
    // `emphasised` is the style's `SelectionEmphasis` condition; by default
    // the view holds keyboard focus AND the host window is active, so a
    // selected row in an inactive window desaturates exactly as it does when
    // focus moves elsewhere in the same window.
    let combined = is_selected.zip3(is_pressed, is_hovered);
    combined.zip3(is_disabled, emphasised).map(
        |((selected, pressed, hovered), disabled, focused)| {
            if *disabled {
                SurfaceRole::Transparent
            } else if *selected {
                // Vivid selection while focused AND window-active; muted
                // "inactive" selection otherwise.
                if *focused {
                    SurfaceRole::Selected
                } else {
                    SurfaceRole::SelectedInactive
                }
            } else if *pressed {
                SurfaceRole::Pressed
            } else if *hovered {
                SurfaceRole::AccentSubtle
            } else {
                SurfaceRole::Transparent
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_core::styles::SelectionEmphasis;
    use teksilo_tokens::SurfaceRole;

    #[test]
    fn selection_role_requires_focus_and_window_active() {
        let selected = Signal::new(true);
        let pressed = Signal::new(false);
        let hovered = Signal::new(false);
        let disabled = Signal::new(false);
        let focused = Signal::new(true);
        let window_active = Signal::new(true);

        let role = bg_signal(
            &selected,
            &pressed,
            &hovered,
            &disabled,
            &SelectionEmphasis::default().emphasised(&focused, &window_active),
        );

        // Selected, view-focused, window-active → vivid.
        assert_eq!(role.get(), SurfaceRole::Selected);

        // Window goes inactive (view focus retained) → muted.
        window_active.set(false);
        assert_eq!(role.get(), SurfaceRole::SelectedInactive);

        // Window active again but view focus lost → still muted.
        window_active.set(true);
        focused.set(false);
        assert_eq!(role.get(), SurfaceRole::SelectedInactive);

        // Both satisfied again → vivid.
        focused.set(true);
        assert_eq!(role.get(), SurfaceRole::Selected);
    }

    /// The default style keeps the rule it had before the hook existed.
    #[test]
    fn the_recipe_keeps_the_default_selection_emphasis() {
        assert_eq!(
            RecipeStandardItemStyle::default().selection_emphasis(),
            SelectionEmphasis::ViewFocusedAndWindowActive
        );
    }

    /// Under `WindowActive` only the window mutes a selection: a view that
    /// loses keyboard focus inside an active window stays vivid.
    #[test]
    fn window_active_emphasis_ignores_view_focus() {
        let selected = Signal::new(true);
        let pressed = Signal::new(false);
        let hovered = Signal::new(false);
        let disabled = Signal::new(false);
        let focused = Signal::new(false);
        let window_active = Signal::new(true);

        let role = bg_signal(
            &selected,
            &pressed,
            &hovered,
            &disabled,
            &SelectionEmphasis::WindowActive.emphasised(&focused, &window_active),
        );

        assert_eq!(role.get(), SurfaceRole::Selected);
        window_active.set(false);
        assert_eq!(role.get(), SurfaceRole::SelectedInactive);
        focused.set(true);
        assert_eq!(role.get(), SurfaceRole::SelectedInactive);
        window_active.set(true);
        assert_eq!(role.get(), SurfaceRole::Selected);
    }
}
