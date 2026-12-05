// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The desktop's double-click time: the longest gap between two mouse clicks
//! that the desktop still reads as one double-click.
//!
//! Each desktop keeps its own setting, and a user who lengthened it expects
//! every application to follow:
//!
//! | desktop | where it is read | unit | default |
//! | --- | --- | --- | --- |
//! | KDE Plasma | `kdeglobals [KDE] DoubleClickInterval`, through the `kdeglobals` cascade | ms | 400 |
//! | GNOME and other gsettings desktops | `org.gnome.desktop.peripherals.mouse double-click`, through the settings portal, else the `gsettings` tool | ms | 400 |
//! | Windows | `GetDoubleClickTime` | ms | 500 |
//! | macOS | `NSEvent.doubleClickInterval` | s | 0.5 |
//!
//! Whatever is read is kept between
//! [`GestureProfile::DESKTOP_DOUBLE_CLICK_MIN`] and
//! [`GestureProfile::DESKTOP_DOUBLE_CLICK_MAX`], so a corrupt setting can
//! make a double-click neither impossible nor everlasting. A value that is
//! not a positive number is no answer at all. With no answer the caller
//! keeps the mouse profile's own interval
//! ([`GestureProfile::MOUSE`]'s 400 ms).
//!
//! `teksilo-app` hands the answer to each window's tree
//! (`WidgetTree::set_desktop_double_click_interval`).

use std::time::Duration;

use teksilo_tokens::GestureProfile;

/// The double-click time KDE uses when `kdeglobals` does not set
/// `DoubleClickInterval`: the default Plasma's Qt platform theme
/// (plasma-integration) reads it with, which is also Qt's own.
pub const KDE_DEFAULT_DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// A double-click time given in whole milliseconds, kept in the accepted
/// range; `None` for zero or a negative value, which no desktop means.
pub fn from_millis(millis: i64) -> Option<Duration> {
    let millis = u64::try_from(millis).ok().filter(|&m| m > 0)?;
    Some(GestureProfile::clamp_desktop_double_click(
        Duration::from_millis(millis),
    ))
}

/// A double-click time given in seconds (macOS), kept in the accepted range;
/// `None` for zero, a negative value, NaN or infinity.
pub fn from_seconds(seconds: f64) -> Option<Duration> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    // Clamp before converting, so a huge value cannot overflow a Duration.
    let max = GestureProfile::DESKTOP_DOUBLE_CLICK_MAX.as_secs_f64();
    Some(GestureProfile::clamp_desktop_double_click(
        Duration::from_secs_f64(seconds.min(max)),
    ))
}

/// A double-click time written as text, in milliseconds: a `kdeglobals`
/// value (`500`), or what `gsettings get` prints for an integer key (`400`,
/// or `int32 400` when the type is spelled out). `None` for anything that is
/// not a positive whole number.
pub fn parse_millis(text: &str) -> Option<Duration> {
    let text = text.trim();
    let text = text.strip_prefix("int32").map_or(text, str::trim_start);
    from_millis(text.parse::<i64>().ok()?)
}

/// The desktop's double-click time, `None` when it cannot be read (a Linux
/// desktop with neither a `kdeglobals` nor a GNOME setting, an error, a
/// nonsense value, a platform with no such setting).
///
/// On Linux this reads files (KDE), or makes a D-Bus call to the settings
/// portal bounded at half a second and may run `gsettings` (elsewhere): call
/// it at startup and when the desktop may have changed, not every frame.
pub fn query_desktop_double_click_interval() -> Option<Duration> {
    platform::query()
}

#[cfg(target_os = "linux")]
mod platform {
    use std::time::Duration;

    use teksilo_kde_scheme::KdeConfigLocations;

    use super::parse_millis;
    use crate::linux_helpers::{Desktop, detect_desktop, read_gsettings};
    use crate::linux_portal::read_portal_i32;
    use crate::os_theme::kde;

    /// GNOME's mouse settings schema, and its double-click key.
    const GNOME_MOUSE: &str = "org.gnome.desktop.peripherals.mouse";
    /// The key of [`GNOME_MOUSE`] holding the double-click time.
    const GNOME_DOUBLE_CLICK: &str = "double-click";

    /// KDE's `kdeglobals` on a KDE session, GNOME's setting elsewhere.
    pub(super) fn query() -> Option<Duration> {
        match detect_desktop() {
            Desktop::Kde => {
                let locations = KdeConfigLocations::from_env(kde::process_env);
                kde::kde_double_click_interval(&locations, &kde::process_env, kde::read_file)
            }
            _ => gnome(),
        }
    }

    /// GNOME's setting, through the settings portal (which also answers
    /// inside a sandbox), else through the `gsettings` tool.
    fn gnome() -> Option<Duration> {
        match read_portal_i32(GNOME_MOUSE, GNOME_DOUBLE_CLICK) {
            Some(millis) => super::from_millis(i64::from(millis)),
            None => read_gsettings(GNOME_MOUSE, GNOME_DOUBLE_CLICK)
                .as_deref()
                .and_then(parse_millis),
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::time::Duration;

    /// `GetDoubleClickTime`, in milliseconds. It cannot fail; Windows keeps
    /// its own value between 200 and 5000 ms when it is set through the
    /// control panel, and a value written to the registry by hand is still
    /// clamped here.
    pub(super) fn query() -> Option<Duration> {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;

        // SAFETY: takes no argument and only reads a system setting.
        let millis = unsafe { GetDoubleClickTime() };
        super::from_millis(i64::from(millis))
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::time::Duration;

    /// `NSEvent.doubleClickInterval`, in seconds: the "Double-click speed"
    /// of System Settings, Accessibility, Pointer Control.
    pub(super) fn query() -> Option<Duration> {
        super::from_seconds(objc2_app_kit::NSEvent::doubleClickInterval())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
mod platform {
    use std::time::Duration;

    /// No double-click setting is known on this platform.
    pub(super) fn query() -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(millis: u64) -> Option<Duration> {
        Some(Duration::from_millis(millis))
    }

    #[test]
    fn milliseconds_in_range_are_taken_as_they_are() {
        assert_eq!(from_millis(400), ms(400));
        assert_eq!(from_millis(500), ms(500));
        assert_eq!(from_millis(100), ms(100));
        assert_eq!(from_millis(5000), ms(5000));
    }

    #[test]
    fn milliseconds_out_of_range_are_clamped() {
        assert_eq!(from_millis(1), ms(100));
        assert_eq!(from_millis(99), ms(100));
        assert_eq!(from_millis(5001), ms(5000));
        assert_eq!(from_millis(i64::MAX), ms(5000));
    }

    #[test]
    fn zero_or_negative_milliseconds_are_no_answer() {
        assert_eq!(from_millis(0), None);
        assert_eq!(from_millis(-400), None);
        assert_eq!(from_millis(i64::MIN), None);
    }

    #[test]
    fn seconds_convert_and_clamp() {
        assert_eq!(from_seconds(0.5), ms(500));
        assert_eq!(from_seconds(0.25), ms(250));
        assert_eq!(from_seconds(0.01), ms(100));
        assert_eq!(from_seconds(5.0), ms(5000));
        assert_eq!(from_seconds(1e300), ms(5000));
        assert_eq!(from_seconds(0.0), None);
        assert_eq!(from_seconds(-1.0), None);
        assert_eq!(from_seconds(f64::NAN), None);
        assert_eq!(from_seconds(f64::INFINITY), None);
    }

    #[test]
    fn text_reads_as_kdeglobals_and_gsettings_write_it() {
        assert_eq!(parse_millis("400"), ms(400));
        assert_eq!(parse_millis(" 650\n"), ms(650));
        assert_eq!(parse_millis("int32 400"), ms(400));
        assert_eq!(parse_millis("20"), ms(100));
        assert_eq!(parse_millis("99999999"), ms(5000));
    }

    #[test]
    fn text_that_is_not_a_positive_number_is_no_answer() {
        assert_eq!(parse_millis(""), None);
        assert_eq!(parse_millis("fast"), None);
        assert_eq!(parse_millis("0"), None);
        assert_eq!(parse_millis("-5"), None);
        assert_eq!(parse_millis("400ms"), None);
        assert_eq!(parse_millis("0.4"), None);
        assert_eq!(parse_millis("int32"), None);
    }

    #[test]
    fn query_does_not_panic() {
        // Whatever this machine says, the answer is in range or absent.
        if let Some(interval) = query_desktop_double_click_interval() {
            assert!(interval >= GestureProfile::DESKTOP_DOUBLE_CLICK_MIN);
            assert!(interval <= GestureProfile::DESKTOP_DOUBLE_CLICK_MAX);
        }
    }
}
