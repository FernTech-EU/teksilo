// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! System clipboard abstraction.
//!
//! Widgets do not talk to `arboard` directly — they hold a `ClipboardHandle`
//! handed to them by the host application, which lets tests swap in a pure
//! in-memory backend.
//!
//! The trait carries two payload kinds:
//!
//!  * **Plain text** (`get_text` / `set_text`) — the universal baseline.
//!  * **HTML** (`get_html` / `set_html`) — rich content that round-trips
//!    between applications on Linux (`text/html`), macOS (`public.html`),
//!    and Windows (`CF_HTML`). `set_html` takes a plain-text alternative
//!    because real platform clipboards demand both payloads in the same
//!    transaction — writing HTML alone means pasting into a plain-text
//!    surface (Notepad, terminal) yields nothing.
//!
//! Backends without native HTML support inherit default trait bodies that
//! gracefully degrade: `get_html` reports unsupported, `set_html` falls
//! back to writing the plain-text payload. Callers who query `has_html`
//! before building rich-paste menu state avoid speculatively probing an
//! X11 selection owner when no HTML payload exists.
//!
//! Extension point for RTF / other typed payloads: add `get_rtf` /
//! `set_rtf` with the same default-body convention. The named-method
//! approach is preferred over a generic `get(mime)` for IDE
//! discoverability and for keeping the ergonomic "write HTML + plain in
//! one call" contract visible in the signature.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[cfg(all(feature = "clipboard", unix, not(target_os = "macos")))]
mod wayland;

/// Backend-agnostic clipboard interface. Implementors read and write system
/// clipboard payloads. Errors are returned as strings so backends do not need a
/// shared error type.
pub trait ClipboardBackend {
    fn get_text(&mut self) -> Result<String, String>;
    fn set_text(&mut self, text: &str) -> Result<(), String>;
    fn has_text(&mut self) -> bool {
        self.get_text().map(|s| !s.is_empty()).unwrap_or(false)
    }

    /// Read an HTML payload from the system clipboard. Backends without
    /// HTML support return `Err("unsupported".into())`; callers typically
    /// check `has_html` first and fall back to `get_text`.
    fn get_html(&mut self) -> Result<String, String> {
        Err("unsupported".into())
    }

    /// Write an HTML payload and a plain-text alternative onto the
    /// clipboard in one transaction. Real platform clipboards demand
    /// both so apps that only understand plain text still see the
    /// copied content.
    ///
    /// Default body: drop the HTML payload and call `set_text` with
    /// the plain alternative. Backends that support HTML natively
    /// override this method to write both payloads to the OS clipboard.
    fn set_html(&mut self, _html: &str, plain_fallback: &str) -> Result<(), String> {
        self.set_text(plain_fallback)
    }

    /// Whether the clipboard currently carries an HTML payload. Default
    /// body returns `false`; HTML-capable backends override to perform
    /// a real probe. The probe may be expensive (X11 selection-owner
    /// round-trip), so callers should invoke `has_html` only when
    /// building menu state, not per-frame.
    fn has_html(&mut self) -> bool {
        false
    }

    /// Whether this backend has a primary selection: the X11 and Wayland
    /// selection that holds what the user last selected and that the middle
    /// button pastes, apart from the clipboard. Default body: `false`, which
    /// is the answer on macOS and Windows.
    ///
    /// Widgets ask this before either call below, so a platform without one
    /// neither copies on selection nor pastes on a middle click.
    fn supports_primary_selection(&mut self) -> bool {
        false
    }

    /// Read the primary selection as text. `Err` when the backend has none,
    /// or when it is empty or holds no text.
    fn get_primary_text(&mut self) -> Result<String, String> {
        Err("unsupported".into())
    }

    /// Make `text` the primary selection. The clipboard is left as it is.
    fn set_primary_text(&mut self, _text: &str) -> Result<(), String> {
        Err("unsupported".into())
    }
}

/// Shared handle passed to widgets. Interior mutability so multiple widgets
/// in the same window can call into the same backend without the host having
/// to own a mutable reference per frame.
#[derive(Clone)]
pub struct ClipboardHandle {
    inner: Rc<RefCell<dyn ClipboardBackend>>,
    /// Whether the desktop lets a middle click paste; shared by every clone.
    middle_click_paste: Rc<Cell<bool>>,
}

impl ClipboardHandle {
    pub fn new<B: ClipboardBackend + 'static>(backend: B) -> Self {
        Self {
            inner: Rc::new(RefCell::new(backend)),
            middle_click_paste: Rc::new(Cell::new(true)),
        }
    }

    #[cfg(feature = "clipboard")]
    fn from_box(backend: Box<dyn ClipboardBackend>) -> Self {
        Self {
            inner: Rc::new(RefCell::new(BoxedBackend(backend))),
            middle_click_paste: Rc::new(Cell::new(true)),
        }
    }

    pub fn get_text(&self) -> Result<String, String> {
        self.inner.borrow_mut().get_text()
    }

    pub fn set_text(&self, text: &str) -> Result<(), String> {
        self.inner.borrow_mut().set_text(text)
    }

    pub fn has_text(&self) -> bool {
        self.inner.borrow_mut().has_text()
    }

    /// Read an HTML payload from the system clipboard, or `Err` when
    /// the backend lacks HTML support or the clipboard has none.
    pub fn get_html(&self) -> Result<String, String> {
        self.inner.borrow_mut().get_html()
    }

    /// Write HTML and a plain-text alternative in one transaction. See
    /// [`ClipboardBackend::set_html`] for the platform-behaviour rationale.
    pub fn set_html(&self, html: &str, plain_fallback: &str) -> Result<(), String> {
        self.inner.borrow_mut().set_html(html, plain_fallback)
    }

    /// Whether the clipboard currently carries an HTML payload. Callers
    /// should invoke this only when building menu state (e.g. right-click
    /// context menu), not per-frame: the probe can round-trip to the
    /// selection owner on X11.
    pub fn has_html(&self) -> bool {
        self.inner.borrow_mut().has_html()
    }

    /// Whether the platform has a primary selection (X11 and Wayland). See
    /// [`ClipboardBackend::supports_primary_selection`].
    pub fn supports_primary_selection(&self) -> bool {
        self.inner.borrow_mut().supports_primary_selection()
    }

    /// Whether a middle click pastes the primary selection: the platform has
    /// one, and the desktop has not switched the paste off (GNOME's
    /// `gtk-enable-primary-paste`, which GNOME 50 ships off). Selecting text
    /// still sets the primary selection either way, as it does in the
    /// desktop's own applications.
    pub fn pastes_on_middle_click(&self) -> bool {
        self.middle_click_paste.get() && self.supports_primary_selection()
    }

    /// Say whether the desktop lets a middle click paste; `true` until told
    /// otherwise. Every clone of the handle shares the answer. `teksilo-app`
    /// calls it with
    /// [`query_desktop_middle_click_paste`](crate::middle_click_paste::query_desktop_middle_click_paste)
    /// at startup and when the desktop's settings change.
    pub fn set_middle_click_paste(&self, enabled: bool) {
        self.middle_click_paste.set(enabled);
    }

    /// Read the primary selection as text: what a middle click pastes.
    pub fn get_primary_text(&self) -> Result<String, String> {
        self.inner.borrow_mut().get_primary_text()
    }

    /// Make `text` the primary selection: what a widget does with the text
    /// the user has just selected. The clipboard is left as it is.
    pub fn set_primary_text(&self, text: &str) -> Result<(), String> {
        self.inner.borrow_mut().set_primary_text(text)
    }
}

/// A boxed backend, so a backend chosen at run time fits [`ClipboardHandle`].
#[cfg(feature = "clipboard")]
struct BoxedBackend(Box<dyn ClipboardBackend>);

#[cfg(feature = "clipboard")]
impl ClipboardBackend for BoxedBackend {
    fn get_text(&mut self) -> Result<String, String> {
        self.0.get_text()
    }
    fn set_text(&mut self, text: &str) -> Result<(), String> {
        self.0.set_text(text)
    }
    fn has_text(&mut self) -> bool {
        self.0.has_text()
    }
    fn get_html(&mut self) -> Result<String, String> {
        self.0.get_html()
    }
    fn set_html(&mut self, html: &str, plain_fallback: &str) -> Result<(), String> {
        self.0.set_html(html, plain_fallback)
    }
    fn has_html(&mut self) -> bool {
        self.0.has_html()
    }
    fn supports_primary_selection(&mut self) -> bool {
        self.0.supports_primary_selection()
    }
    fn get_primary_text(&mut self) -> Result<String, String> {
        self.0.get_primary_text()
    }
    fn set_primary_text(&mut self, text: &str) -> Result<(), String> {
        self.0.set_primary_text(text)
    }
}

impl std::fmt::Debug for ClipboardHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClipboardHandle").finish_non_exhaustive()
    }
}

/// In-memory clipboard used by headless tests and by apps that opt out of the
/// real system clipboard. Not shared across processes.
///
/// It has no primary selection unless made by
/// [`with_primary_selection`](Self::with_primary_selection): it also stands in
/// for the system clipboard on platforms that have none.
#[derive(Debug, Default)]
pub struct MemoryClipboard {
    text: Option<String>,
    html: Option<String>,
    /// `None`: no primary selection. `Some`: its text, empty at first.
    primary: Option<String>,
}

impl MemoryClipboard {
    pub fn new() -> Self {
        Self::default()
    }

    /// A clipboard with a primary selection too, as on X11 and Wayland.
    pub fn with_primary_selection() -> Self {
        Self {
            primary: Some(String::new()),
            ..Self::default()
        }
    }
}

impl ClipboardBackend for MemoryClipboard {
    fn get_text(&mut self) -> Result<String, String> {
        Ok(self.text.clone().unwrap_or_default())
    }

    fn set_text(&mut self, text: &str) -> Result<(), String> {
        self.text = Some(text.to_string());
        // Setting plain text invalidates any stored HTML — the HTML
        // payload was associated with the *previous* plain content,
        // and returning it now would be semantically wrong.
        self.html = None;
        Ok(())
    }

    fn has_text(&mut self) -> bool {
        self.text.as_deref().map(|s| !s.is_empty()).unwrap_or(false)
    }

    fn get_html(&mut self) -> Result<String, String> {
        match self.html.as_deref() {
            Some(h) if !h.is_empty() => Ok(h.to_string()),
            _ => Err("no html payload".into()),
        }
    }

    fn set_html(&mut self, html: &str, plain_fallback: &str) -> Result<(), String> {
        self.html = Some(html.to_string());
        self.text = Some(plain_fallback.to_string());
        Ok(())
    }

    fn has_html(&mut self) -> bool {
        self.html.as_deref().map(|s| !s.is_empty()).unwrap_or(false)
    }

    fn supports_primary_selection(&mut self) -> bool {
        self.primary.is_some()
    }

    fn get_primary_text(&mut self) -> Result<String, String> {
        self.primary.clone().ok_or_else(|| "unsupported".into())
    }

    fn set_primary_text(&mut self, text: &str) -> Result<(), String> {
        match &mut self.primary {
            Some(primary) => {
                *primary = text.to_string();
                Ok(())
            }
            None => Err("unsupported".into()),
        }
    }
}

#[cfg(feature = "clipboard")]
pub use arboard_backend::ArboardClipboard;

/// The system clipboard for the display winit connected to, or an in-process
/// [`MemoryClipboard`] when none can be reached.
///
/// * **Wayland**: the core clipboard protocol (`wl_data_device`) on winit's own
///   connection, which every compositor implements, GNOME's included, and
///   which a sandbox with no X server can reach. The `ext`/`wlr` data-control
///   protocols `arboard` uses are not preferred even where they exist: they
///   are meant for clipboard managers, Mutter offers neither, and one code path
///   on every compositor is one path tested. `arboard` is tried only if the
///   core protocol cannot be set up.
/// * **X11, macOS, Windows**: [`ArboardClipboard`].
///
/// On Wayland a copy needs one of the application's windows to have keyboard
/// focus, as the core protocol requires: with none focused (every window
/// closed, or a copy made after the user switched to another application),
/// `set_text` and `set_html` return an error and the clipboard keeps what it
/// held. Pastes likewise see the current clipboard only while a window is
/// focused. On KDE and wlroots compositors, where `arboard` used data-control,
/// that is new.
///
/// When no system clipboard can be reached the reason is written to stderr
/// and copy and paste keep working inside this process only, so the next
/// "my clipboard is its own" report can be told apart in a log.
#[cfg(feature = "clipboard")]
pub fn system_clipboard(display: &winit::event_loop::OwnedDisplayHandle) -> ClipboardHandle {
    let wayland = {
        use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
        display
            .display_handle()
            .is_ok_and(|handle| matches!(handle.as_raw(), RawDisplayHandle::Wayland(_)))
    };
    let opened = choose_backend(
        wayland,
        || open_wayland(display),
        || ArboardClipboard::new().map(|b| Box::new(b) as Box<dyn ClipboardBackend>),
    );
    for warning in &opened.warnings {
        eprintln!("teksilo-platform: {warning}");
    }
    match opened.backend {
        Some(backend) => ClipboardHandle::from_box(backend),
        None => ClipboardHandle::new(MemoryClipboard::new()),
    }
}

#[cfg(all(feature = "clipboard", unix, not(target_os = "macos")))]
fn open_wayland(
    display: &winit::event_loop::OwnedDisplayHandle,
) -> Result<Box<dyn ClipboardBackend>, String> {
    wayland::WaylandClipboard::new(display).map(|b| Box::new(b) as Box<dyn ClipboardBackend>)
}

#[cfg(all(feature = "clipboard", not(all(unix, not(target_os = "macos")))))]
fn open_wayland(
    _display: &winit::event_loop::OwnedDisplayHandle,
) -> Result<Box<dyn ClipboardBackend>, String> {
    Err("Wayland is not supported on this platform".into())
}

/// The backend [`choose_backend`] settled on, and what to say about the way
/// there.
#[cfg(feature = "clipboard")]
struct Chosen<B> {
    /// `None`: no system clipboard; the caller falls back to memory.
    backend: Option<B>,
    warnings: Vec<String>,
}

/// The fallback decision, apart from the backends themselves so it is tested
/// without a display: the core Wayland protocol on a Wayland display, then
/// `arboard`; `arboard` alone elsewhere; and every failure said out loud.
#[cfg(feature = "clipboard")]
fn choose_backend<B>(
    wayland: bool,
    open_wayland: impl FnOnce() -> Result<B, String>,
    open_arboard: impl FnOnce() -> Result<B, String>,
) -> Chosen<B> {
    let mut warnings = Vec::new();
    if wayland {
        match open_wayland() {
            Ok(backend) => {
                return Chosen {
                    backend: Some(backend),
                    warnings,
                };
            }
            Err(err) => warnings.push(format!(
                "the Wayland clipboard (wl_data_device) is unavailable: {err}; trying arboard"
            )),
        }
    }
    match open_arboard() {
        Ok(backend) => Chosen {
            backend: Some(backend),
            warnings,
        },
        Err(err) => {
            warnings.push(format!(
                "the system clipboard is unavailable ({err}); copy and paste work only inside this application"
            ));
            Chosen {
                backend: None,
                warnings,
            }
        }
    }
}

#[cfg(feature = "clipboard")]
mod arboard_backend {
    use super::ClipboardBackend;
    use arboard::{Clipboard, Error};

    /// Real system clipboard backed by `arboard`: the X11, macOS and Windows
    /// clipboard. [`system_clipboard`](super::system_clipboard) picks it for
    /// those, and the core Wayland protocol on a Wayland display.
    pub struct ArboardClipboard {
        inner: Clipboard,
    }

    impl ArboardClipboard {
        pub fn new() -> Result<Self, String> {
            Clipboard::new()
                .map(|inner| Self { inner })
                .map_err(|e| e.to_string())
        }
    }

    impl ClipboardBackend for ArboardClipboard {
        fn get_text(&mut self) -> Result<String, String> {
            self.inner.get_text().map_err(|e| e.to_string())
        }

        fn set_text(&mut self, text: &str) -> Result<(), String> {
            self.inner
                .set_text(text.to_string())
                .map_err(|e| e.to_string())
        }

        fn get_html(&mut self) -> Result<String, String> {
            self.inner.get().html().map_err(|e| e.to_string())
        }

        fn set_html(&mut self, html: &str, plain_fallback: &str) -> Result<(), String> {
            // `arboard::Clipboard::set_html(html, alt_text)` writes both
            // HTML and the plain-text alternative in a single transaction
            // — matching the Linux `text/html` + `UTF8_STRING` pair, macOS
            // `NSPasteboardTypeHTML` + `NSPasteboardTypeString`, and
            // Windows `CF_HTML` + `CF_UNICODETEXT`.
            self.inner
                .set_html(html.to_string(), Some(plain_fallback.to_string()))
                .map_err(|e| e.to_string())
        }

        fn has_html(&mut self) -> bool {
            match self.inner.get().html() {
                Ok(s) => !s.is_empty(),
                // `ContentNotAvailable` just means the clipboard does
                // not currently carry an HTML payload — expected, not an
                // error. Any other error (backend disconnect, IPC) also
                // resolves to `false`: the menu treats "don't know" as
                // "nothing to paste" and we avoid leaking a flaky X11
                // round-trip into UI state.
                Err(Error::ContentNotAvailable) => false,
                Err(_) => false,
            }
        }

        // The X11 `PRIMARY` selection. (On a Wayland display this backend is
        // the fallback only, and `arboard` answers through data-control where
        // the compositor has it.)
        #[cfg(all(unix, not(target_os = "macos")))]
        fn supports_primary_selection(&mut self) -> bool {
            true
        }

        #[cfg(all(unix, not(target_os = "macos")))]
        fn get_primary_text(&mut self) -> Result<String, String> {
            use arboard::{GetExtLinux, LinuxClipboardKind};
            self.inner
                .get()
                .clipboard(LinuxClipboardKind::Primary)
                .text()
                .map_err(|e| e.to_string())
        }

        #[cfg(all(unix, not(target_os = "macos")))]
        fn set_primary_text(&mut self, text: &str) -> Result<(), String> {
            use arboard::{LinuxClipboardKind, SetExtLinux};
            self.inner
                .set()
                .clipboard(LinuxClipboardKind::Primary)
                .text(text.to_string())
                .map_err(|e| e.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_backend_roundtrip() {
        let handle = ClipboardHandle::new(MemoryClipboard::new());
        assert!(!handle.has_text());
        handle.set_text("hello").unwrap();
        assert!(handle.has_text());
        assert_eq!(handle.get_text().unwrap(), "hello");
        handle.set_text("").unwrap();
        assert!(!handle.has_text());
    }

    #[test]
    fn handle_is_cloneable_and_shares_state() {
        let a = ClipboardHandle::new(MemoryClipboard::new());
        let b = a.clone();
        a.set_text("shared").unwrap();
        assert_eq!(b.get_text().unwrap(), "shared");
    }

    #[test]
    fn memory_backend_html_roundtrip() {
        let handle = ClipboardHandle::new(MemoryClipboard::new());
        assert!(!handle.has_html(), "empty clipboard has no html");

        handle.set_html("<p>a</p>", "a").unwrap();
        assert!(handle.has_html(), "set_html must flip has_html");
        assert_eq!(handle.get_html().unwrap(), "<p>a</p>");
        assert_eq!(
            handle.get_text().unwrap(),
            "a",
            "set_html must also install the plain-text alternative"
        );
    }

    #[test]
    fn memory_backend_set_text_invalidates_html() {
        // Self-round-trip detection in the rich-text editor compares
        // the stored plain text against what the system clipboard
        // currently reports. If we left the old HTML behind after a
        // plain-text overwrite, paste would reinsert a rich fragment
        // whose plain form no longer matches the clipboard.
        let handle = ClipboardHandle::new(MemoryClipboard::new());
        handle.set_html("<b>old</b>", "old").unwrap();
        assert!(handle.has_html());
        handle.set_text("new").unwrap();
        assert!(
            !handle.has_html(),
            "plain-text overwrite must invalidate stale html"
        );
        assert!(handle.get_html().is_err());
    }

    #[test]
    fn handle_html_shared_state() {
        let a = ClipboardHandle::new(MemoryClipboard::new());
        let b = a.clone();
        a.set_html("<p>shared</p>", "shared").unwrap();
        assert_eq!(b.get_html().unwrap(), "<p>shared</p>");
        assert_eq!(b.get_text().unwrap(), "shared");
    }

    #[test]
    fn a_memory_clipboard_has_no_primary_selection_unless_asked_for() {
        let handle = ClipboardHandle::new(MemoryClipboard::new());
        assert!(!handle.supports_primary_selection());
        assert!(handle.set_primary_text("x").is_err());
        assert!(handle.get_primary_text().is_err());
    }

    #[test]
    fn a_middle_click_pastes_where_there_is_a_primary_selection_the_desktop_allows() {
        let none = ClipboardHandle::new(MemoryClipboard::new());
        assert!(!none.pastes_on_middle_click(), "no primary selection");
        let clipboard = ClipboardHandle::new(MemoryClipboard::with_primary_selection());
        assert!(clipboard.pastes_on_middle_click(), "allowed until told");
        // The desktop's setting reaches every clone, and stops the paste only.
        clipboard.clone().set_middle_click_paste(false);
        assert!(!clipboard.pastes_on_middle_click());
        assert!(clipboard.supports_primary_selection());
        clipboard.set_primary_text("selected").unwrap();
        assert_eq!(clipboard.get_primary_text().unwrap(), "selected");
        clipboard.set_middle_click_paste(true);
        assert!(clipboard.pastes_on_middle_click());
    }

    #[test]
    fn the_primary_selection_and_the_clipboard_are_apart() {
        let handle = ClipboardHandle::new(MemoryClipboard::with_primary_selection());
        assert!(handle.supports_primary_selection());
        handle.set_text("copied").unwrap();
        handle.set_primary_text("selected").unwrap();
        assert_eq!(handle.get_text().unwrap(), "copied");
        assert_eq!(handle.get_primary_text().unwrap(), "selected");
    }

    #[cfg(feature = "clipboard")]
    #[test]
    fn wayland_uses_the_core_protocol_and_says_nothing() {
        let chosen = choose_backend(true, || Ok("wayland"), || Ok("arboard"));
        assert_eq!(chosen.backend, Some("wayland"));
        assert!(chosen.warnings.is_empty());
    }

    #[cfg(feature = "clipboard")]
    #[test]
    fn x11_never_tries_the_wayland_protocol() {
        let chosen = choose_backend(
            false,
            || -> Result<&str, String> { panic!("Wayland opened on an X11 display") },
            || Ok("arboard"),
        );
        assert_eq!(chosen.backend, Some("arboard"));
        assert!(chosen.warnings.is_empty());
    }

    #[cfg(feature = "clipboard")]
    #[test]
    fn a_failed_wayland_clipboard_falls_back_to_arboard_and_says_so() {
        let chosen = choose_backend(true, || Err("no seat".into()), || Ok("arboard"));
        assert_eq!(chosen.backend, Some("arboard"));
        assert_eq!(chosen.warnings.len(), 1);
        assert!(
            chosen.warnings[0].contains("no seat"),
            "{:?}",
            chosen.warnings
        );
    }

    #[cfg(feature = "clipboard")]
    #[test]
    fn no_system_clipboard_at_all_is_reported_never_silent() {
        // The Flatpak case behind this backend: Wayland with no core-protocol
        // clipboard and no X server for arboard.
        let chosen: Chosen<&str> = choose_backend(
            true,
            || Err("no data device manager".into()),
            || Err("X11 server connection timed out".into()),
        );
        assert!(chosen.backend.is_none());
        assert_eq!(chosen.warnings.len(), 2);
        assert!(chosen.warnings[1].contains("only inside this application"));
        assert!(chosen.warnings[1].contains("X11 server connection timed out"));
    }

    #[test]
    fn default_set_html_falls_back_to_plain_text() {
        // A hand-rolled backend that does not override set_html / get_html
        // must still round-trip plain text correctly via the default trait
        // body — writes become `set_text(plain_fallback)` so pasting into
        // a plain-text surface continues to work.
        struct PlainOnly {
            text: Option<String>,
        }
        impl ClipboardBackend for PlainOnly {
            fn get_text(&mut self) -> Result<String, String> {
                Ok(self.text.clone().unwrap_or_default())
            }
            fn set_text(&mut self, text: &str) -> Result<(), String> {
                self.text = Some(text.to_string());
                Ok(())
            }
        }

        let handle = ClipboardHandle::new(PlainOnly { text: None });
        assert!(!handle.has_html());
        assert!(handle.get_html().is_err());
        handle.set_html("<p>ignored</p>", "fallback").unwrap();
        assert_eq!(handle.get_text().unwrap(), "fallback");
        assert!(!handle.has_html(), "plain-only backend never reports html");
    }
}
