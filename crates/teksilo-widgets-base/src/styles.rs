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

pub mod recipe_card_style;
pub mod recipe_dialog_style;
pub mod recipe_menu_item_style;
pub mod recipe_panel_style;
pub mod recipe_popover_style;
pub mod recipe_scroll_bar_style;
pub mod recipe_tooltip_style;

pub use recipe_card_style::{CardRecipe, RecipeCardStyle};
pub use recipe_dialog_style::{DialogRecipe, RecipeDialogStyle};
pub use recipe_menu_item_style::{MenuItemRecipe, RecipeMenuItemStyle};
pub use recipe_panel_style::{PanelRecipe, RecipePanelStyle};
pub use recipe_popover_style::{PopoverRecipe, RecipePopoverStyle};
pub use recipe_scroll_bar_style::{RecipeScrollBarStyle, ScrollBarRecipe};
pub use recipe_tooltip_style::{RecipeTooltipStyle, TooltipRecipe};

use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;
use teksilo_core::styles::PaintState;
use teksilo_tokens::ColorTokens;

/// Reactive resolution palette for recipe colours: the palette the paint
/// walker paints with, [`Theme::paint_colors`](teksilo_core::styles::Theme::paint_colors) for the host window's
/// current [`PaintState`] (window activation and the high-contrast
/// preference).
///
/// A recipe style that **bakes** a colour into a `ColorProp::Bound(Signal)` /
/// `PaintProp` at build time (resolving a `RecipeColor` against the theme) must
/// resolve against this signal rather than a plain `ctx.theme_signal()`. A
/// `Bound` colour is a concrete value that `ColorProp::resolve` returns verbatim
/// and so ignores the paint walker's theme projection: accent chrome baked from
/// `theme_signal` (a Filled button fill, an accent focus border) would stay
/// vivid in a background window, and keep its normal colours under high
/// contrast, while paint-resolving controls (Toggle, Checkbox, which read
/// `colors.accent` in `paint()`) followed the projection. Resolving against
/// this keeps them in step, including a theme's own
/// [`PaintProjection`](teksilo_core::styles::PaintProjection).
///
/// Role-preserving paint paths (passing a `SurfaceRole` / `BorderRole` /
/// `Signal<Role>` straight to a widget so it resolves against `ctx.theme` at
/// paint) already follow the projection and need no change.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn window_resolution_colors(ctx: &BuildContext) -> Signal<ColorTokens> {
    let wa = ctx.window_active_signal();
    let hc = ctx.high_contrast_signal();
    ctx.theme_signal()
        .zip3(&wa, &hc)
        .map(|(theme, window_active, high_contrast)| {
            theme.paint_colors(PaintState {
                window_active: *window_active,
                high_contrast: *high_contrast,
            })
        })
}
