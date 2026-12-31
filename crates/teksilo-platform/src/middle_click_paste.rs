// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Whether the desktop lets a middle click paste the primary selection.
//!
//! GNOME has a setting for it, `org.gnome.desktop.interface
//! gtk-enable-primary-paste`, which GTK applications and Firefox follow and
//! which GNOME 50 ships switched off. It stops the paste only: selecting text
//! still sets the primary selection. The setting is read through the settings
//! portal, else with the `gsettings` tool.
//!
//! KDE Plasma has no such setting for applications (KWin can remove the
//! primary selection from the compositor altogether, and then there is none
//! to paste), and neither have macOS and Windows, which have no primary
//! selection. There the answer is `None`, and the caller keeps pasting
//! wherever a primary selection exists.
//!
//! `teksilo-app` hands the answer to the application's
//! [`ClipboardHandle`](crate::clipboard::ClipboardHandle)
//! (`set_middle_click_paste`), which the text widgets ask before pasting.

/// What `gsettings get` prints for a boolean key, or `None` for anything
/// else.
pub fn parse_bool(text: &str) -> Option<bool> {
    match text.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Whether the desktop lets a middle click paste, `None` when it has no
/// setting for it or the setting cannot be read.
///
/// On Linux outside KDE this makes a D-Bus call to the settings portal
/// bounded at half a second and may run `gsettings`: call it at startup and
/// when the desktop may have changed, not every frame.
pub fn query_desktop_middle_click_paste() -> Option<bool> {
    platform::query()
}

#[cfg(target_os = "linux")]
mod platform {
    use super::parse_bool;
    use crate::linux_helpers::{Desktop, detect_desktop, read_gsettings};
    use crate::linux_portal::read_portal_bool;

    /// GNOME's interface settings schema, and its primary paste key.
    const GNOME_INTERFACE: &str = "org.gnome.desktop.interface";
    /// The key of [`GNOME_INTERFACE`] that lets a middle click paste.
    const PRIMARY_PASTE: &str = "gtk-enable-primary-paste";

    /// No setting on KDE; GNOME's setting elsewhere.
    pub(super) fn query() -> Option<bool> {
        match detect_desktop() {
            Desktop::Kde => None,
            _ => read_portal_bool(GNOME_INTERFACE, PRIMARY_PASTE).or_else(|| {
                read_gsettings(GNOME_INTERFACE, PRIMARY_PASTE)
                    .as_deref()
                    .and_then(parse_bool)
            }),
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    /// No primary selection, so no setting about pasting it.
    pub(super) fn query() -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gsettings_boolean_is_read_and_anything_else_is_no_answer() {
        assert_eq!(parse_bool("true"), Some(true));
        assert_eq!(parse_bool(" false\n"), Some(false));
        assert_eq!(parse_bool(""), None);
        assert_eq!(parse_bool("True"), None);
        assert_eq!(parse_bool("1"), None);
    }

    #[test]
    fn the_query_never_panics() {
        // Whatever this machine answers, a setting or none.
        let answer = query_desktop_middle_click_paste();
        eprintln!("the desktop's middle-click paste setting: {answer:?}");
    }
}
