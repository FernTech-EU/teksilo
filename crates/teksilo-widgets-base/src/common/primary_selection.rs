// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The primary selection, for the widgets that select text.
//!
//! On X11 and Wayland the text the user selects becomes the *primary
//! selection* as it is selected, apart from the clipboard, and a middle click
//! pastes it. A text widget calls [`publish`] when the user has finished a
//! selection (the release of a drag, a double or triple click, a selecting
//! key, Select All) and, on a middle click, [`text`] when
//! [`pastes_on_middle_click`] says the desktop lets it paste.
//!
//! Both do nothing where the platform has no primary selection (macOS,
//! Windows, a compositor without the protocol) or the application has no
//! clipboard, so a widget calls them without asking.

use teksilo_core::widget::EventContext;
use teksilo_platform::clipboard::ClipboardHandle;

fn handle(ctx: &EventContext) -> Option<ClipboardHandle> {
    ctx.app_state::<ClipboardHandle>()
        .filter(|clipboard| clipboard.supports_primary_selection())
        .cloned()
}

/// Whether a middle click pastes here: there is a primary selection, and the
/// desktop has not switched the paste off (GNOME's setting). A widget asks
/// before taking the click.
pub fn pastes_on_middle_click(ctx: &EventContext) -> bool {
    ctx.app_state::<ClipboardHandle>()
        .is_some_and(ClipboardHandle::pastes_on_middle_click)
}

/// Make the selected text the primary selection. `selected` is asked for the
/// text only where there is a primary selection to give it to; `None` or an
/// empty text leaves the primary selection as it is, as does a selection made
/// by anything but the user.
pub fn publish(ctx: &EventContext, selected: impl FnOnce() -> Option<String>) {
    let Some(clipboard) = handle(ctx) else {
        return;
    };
    if let Some(text) = selected().filter(|text| !text.is_empty()) {
        // Refused without keyboard focus on Wayland; nothing to tell the user.
        let _ = clipboard.set_primary_text(&text);
    }
}

/// The text a middle click pastes, if there is any.
pub fn text(ctx: &EventContext) -> Option<String> {
    handle(ctx)?
        .get_primary_text()
        .ok()
        .filter(|text| !text.is_empty())
}
