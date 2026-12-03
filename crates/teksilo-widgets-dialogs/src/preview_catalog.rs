// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The catalog entries of the types of the `teksilo-widgets-dialogs` crate
//! (design: `WidgetCatalog` is foreign, so each impl must sit with its type).
//!
//! Not an API: the whole module is `#[doc(hidden)]` (used by teksilo-widgets).

use crate::language_switcher::LanguageSwitcher;
use crate::panel::Panel;
use crate::primitives::TextWidget;
use crate::snackbar::Snackbar;
use crate::theme_switcher::ThemeSwitcher;
use teksilo_core::widget::Widget;
use teksilo_i18n::lit;
use teksilo_preview::{
    KnobOverrides, KnobSpec, KnobValues, PreviewVariant, WidgetCatalog, register_widget_catalog_at,
};
use teksilo_tokens::{BorderRole, SurfaceRole, TextRole, TextStyleRole};
use teksilo_widgets_base::preview_catalog::icons;

// ---------------------------------------------------------------------------
// LanguageSwitcher
// ---------------------------------------------------------------------------

impl WidgetCatalog for LanguageSwitcher {
    fn id() -> &'static str {
        "language_switcher"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "LanguageSwitcher"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        // The previewer has no `I18nManager`, so seed an explicit locale
        // list to demonstrate the endonym + tag display ("français (fr-FR)").
        let locales = ["en-US", "fr-FR", "de-DE", "es-ES", "ar-SA", "ja-JP"]
            .iter()
            .map(|t| t.parse().expect("valid BCP-47 tag"))
            .collect();
        Box::new(LanguageSwitcher::new().locales(locales))
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::combo_box())
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-dialogs/src/language_switcher.rs",
    LanguageSwitcher
);

// ---------------------------------------------------------------------------
// ThemeSwitcher
// ---------------------------------------------------------------------------

impl WidgetCatalog for ThemeSwitcher {
    fn id() -> &'static str {
        "theme_switcher"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "ThemeSwitcher"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        // Default Light / Dark / System — the System entry follows the OS.
        Box::new(ThemeSwitcher::new())
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::combo_box())
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-dialogs/src/theme_switcher.rs",
    ThemeSwitcher
);

// ---------------------------------------------------------------------------
// Snackbar
// ---------------------------------------------------------------------------

/// `Snackbar` in this codebase is an *overlay-trigger* pattern: a
/// labelled button that opens a popup with the supplied content when
/// clicked. The `label` argument names the trigger button; `.content()`
/// (required — `expect(...)` panics if missing) holds the popup body.
/// We populate both: the trigger reads from a `trigger_label` knob and
/// the popup body reads from a `message` knob, wrapped in a `Panel`
/// for readability when the popup opens.
impl WidgetCatalog for Snackbar {
    fn id() -> &'static str {
        "snackbar"
    }
    fn group() -> &'static str {
        "Feedback"
    }
    fn display_name() -> &'static str {
        "Snackbar"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("trigger_label", "Trigger label", "Show notification")
            .text("message", "Message", "File saved successfully.")
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "long",
                KnobOverrides::new().text(
                    "message",
                    "The operation completed but with warnings — review the log for details.",
                ),
            ),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let trigger_label = knobs.text("trigger_label").get();
        let message = knobs.text("message").get();
        let popup_content = Panel::new()
            .background(SurfaceRole::Raised)
            .border_color(BorderRole::Default)
            .border_width(1.0)
            .corner_radius(6.0)
            .padding(12.0)
            .child(
                TextWidget::new(lit!(message))
                    .style(TextStyleRole::Body)
                    .color(TextRole::Primary),
            );
        Box::new(Snackbar::new(lit!(trigger_label)).content(popup_content))
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-dialogs/src/snackbar.rs", Snackbar);

/// Keeps this group's catalog entries in a binary: called through
/// `teksilo_widgets::link_preview_catalog` (see
/// `teksilo_widgets_base::preview_catalog::__preview_anchor`).
// Used by teksilo-widgets.
#[doc(hidden)]
#[inline(never)]
pub fn __preview_anchor() {
    std::hint::black_box(());
}
