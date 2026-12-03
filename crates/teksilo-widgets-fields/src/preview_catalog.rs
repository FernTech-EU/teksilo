// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The catalog entries of the types of the `teksilo-widgets-fields` crate
//! (design: `WidgetCatalog` is foreign, so each impl must sit with its type).
//!
//! Not an API: the whole module is `#[doc(hidden)]` (used by teksilo-widgets).

use crate::password_field::{PasswordField, RevealMode};
use crate::primitives::FixedSize;
use crate::primitives::text_input_field::EchoMode;
use crate::text_input::TextInput;
use crate::text_scale_control::TextScaleControl;
use teksilo_core::signal::Signal;
use teksilo_core::styles::TextInputVariant;
use teksilo_core::widget::Widget;
use teksilo_i18n::lit;
use teksilo_preview::{
    KnobOverrides, KnobSpec, KnobValues, PreviewVariant, WidgetCatalog, register_widget_catalog_at,
};
use teksilo_widgets_base::preview_catalog::icons;

/// Maps a `variant` enum-knob index to `TextInputVariant` (declaration order).
fn text_input_variant(idx: usize) -> TextInputVariant {
    match idx {
        1 => TextInputVariant::Filled,
        2 => TextInputVariant::Underline,
        3 => TextInputVariant::Bare,
        _ => TextInputVariant::Outlined,
    }
}

impl WidgetCatalog for TextInput {
    fn id() -> &'static str {
        "text_input"
    }
    fn group() -> &'static str {
        "Controls"
    }
    fn display_name() -> &'static str {
        "TextInput"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("value", "Value", "")
            .ctor(0)
            .enum_(
                "variant",
                "Variant",
                "TextInputVariant",
                &["Outlined", "Filled", "Underline", "Bare"],
                0,
            )
            .text("placeholder", "Placeholder", "Type here…")
            .bool_("enabled", "Enabled", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        Box::new(
            FixedSize::new().width(220.0_f32).child(
                TextInput::new(knobs.text("value"))
                    .variant(text_input_variant(knobs.enum_("variant").get()))
                    .placeholder(lit!(knobs.text("placeholder").get()))
                    .enabled(knobs.bool_("enabled").get()),
            ),
        )
    }
    fn icon() -> Option<Box<dyn Widget>> {
        Some(icons::text_input())
    }
}
register_widget_catalog_at!("crates/teksilo-widgets-fields/src/text_input.rs", TextInput);

// ---------------------------------------------------------------------------
// TextScaleControl
// ---------------------------------------------------------------------------

impl WidgetCatalog for TextScaleControl {
    fn id() -> &'static str {
        "text_scale_control"
    }
    fn group() -> &'static str {
        "Accessibility"
    }
    fn display_name() -> &'static str {
        "TextScaleControl"
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![PreviewVariant::defaults("default")]
    }
    fn build(_variant: &str, _knobs: &KnobValues) -> Box<dyn Widget> {
        // Ephemeral signal: the catalog has no app context, so this previews
        // the control's chrome without driving real app-wide rescaling.
        Box::new(TextScaleControl::new(Signal::new(1.0_f32)).label(lit!("Text size")))
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-fields/src/text_scale_control.rs",
    TextScaleControl
);

// =========================================================================
// Secure input family (PasswordField)
// =========================================================================

impl WidgetCatalog for PasswordField {
    fn id() -> &'static str {
        "password-field"
    }
    fn group() -> &'static str {
        "Inputs"
    }
    fn display_name() -> &'static str {
        "PasswordField"
    }
    fn knobs() -> KnobSpec {
        KnobSpec::new()
            .text("placeholder", "Placeholder", "Enter your password")
            .text("text", "Initial text", "hunter2")
            .choice(
                "echo_mode",
                "Echo mode",
                &["Masked", "NoEcho", "RevealWhileTyping"],
                0,
            )
            .choice(
                "reveal_mode",
                "Reveal button",
                &["Toggle", "Hold", "None"],
                0,
            )
            .bool_("enabled", "Enabled", true)
            .bool_("caps_warning", "Caps Lock warning", true)
    }
    fn variants() -> Vec<PreviewVariant> {
        vec![
            PreviewVariant::defaults("default"),
            PreviewVariant::knobs(
                "reveal-while-typing",
                KnobOverrides::new().choice("echo_mode", 2),
            ),
            PreviewVariant::knobs(
                "hold-to-reveal",
                KnobOverrides::new().choice("reveal_mode", 1),
            ),
            PreviewVariant::knobs("no-echo", KnobOverrides::new().choice("echo_mode", 1)),
            PreviewVariant::knobs(
                "no-reveal-button",
                KnobOverrides::new().choice("reveal_mode", 2),
            ),
            PreviewVariant::knobs("disabled", KnobOverrides::new().bool_("enabled", false)),
        ]
    }
    fn build(_variant: &str, knobs: &KnobValues) -> Box<dyn Widget> {
        let placeholder = knobs.text("placeholder").get();
        let initial = knobs.text("text").get();
        let echo = match knobs.choice("echo_mode").get() {
            1 => EchoMode::NoEcho,
            2 => EchoMode::RevealWhileTyping,
            _ => EchoMode::Masked,
        };
        let reveal = match knobs.choice("reveal_mode").get() {
            1 => RevealMode::Hold,
            2 => RevealMode::None,
            _ => RevealMode::Toggle,
        };
        let enabled = knobs.bool_("enabled").get();
        let caps = knobs.bool_("caps_warning").get();
        Box::new(
            PasswordField::new(Signal::new(initial))
                .label(lit!("Password"))
                .placeholder(lit!(placeholder))
                .echo_mode(echo)
                .reveal_mode(reveal)
                .enabled(enabled)
                .caps_lock_warning(caps),
        )
    }
}
register_widget_catalog_at!(
    "crates/teksilo-widgets-fields/src/password_field.rs",
    PasswordField
);

/// Keeps this group's catalog entries in a binary: called through
/// `teksilo_widgets::link_preview_catalog` (see
/// `teksilo_widgets_base::preview_catalog::__preview_anchor`).
// Used by teksilo-widgets.
#[doc(hidden)]
#[inline(never)]
pub fn __preview_anchor() {
    std::hint::black_box(());
}
