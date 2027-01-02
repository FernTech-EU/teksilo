// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

pub mod accessibility_prefs;
#[cfg(feature = "automation")]
pub mod automation_transport;
pub mod clipboard;
#[doc(hidden)]
pub mod desktop;
pub mod double_click;
pub mod event_translation;
pub mod external_dnd;
#[cfg(feature = "file-dialog")]
pub mod file_dialog;
pub mod font_hinting;
mod gpu_loss;
pub mod icon_theme;
pub mod key_report;
#[cfg(target_os = "linux")]
pub(crate) mod linux_helpers;
#[cfg(target_os = "linux")]
pub(crate) mod linux_portal;
pub mod middle_click_paste;
#[cfg(feature = "native-menu")]
pub mod native_menu;
pub mod open_uri;
#[doc(hidden)]
pub mod os_quit;
pub mod os_theme;
pub mod pen;
#[cfg(all(windows, any(feature = "automation", feature = "single-instance")))]
mod pipe_security;
pub mod pointer_backend;
#[doc(hidden)]
pub mod pointer_hold;
pub mod safe_area;
pub mod session;
#[cfg(feature = "single-instance")]
pub mod single_instance;
pub mod soft_keyboard;
pub mod taskbar;
pub mod text_input_hook;
pub mod title_bar_host;
#[doc(hidden)]
pub mod touchpad_pinch;
mod wake;
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) mod wayland_data;
pub mod window;
pub mod window_activation;
pub mod window_system;
#[cfg(all(unix, not(target_os = "macos")))]
pub mod x11;

pub use accessibility_prefs::AccessibilityPreferences;
#[cfg(feature = "automation")]
pub use automation_transport::{BoundTransport, TransportListener, TransportStream};
#[cfg(feature = "clipboard")]
pub use clipboard::{ArboardClipboard, system_clipboard};
pub use clipboard::{ClipboardBackend, ClipboardHandle, MemoryClipboard};
pub use event_translation::TranslationState;
#[cfg(feature = "rfd-backend")]
pub use file_dialog::RfdAsyncBackend;
#[cfg(feature = "file-dialog")]
pub use file_dialog::{
    EventContextFileDialogExt, FileDialogBackend, FileDialogEventPayload, FileDialogHandle,
    FileDialogRequest, FileDialogResult, FileFilter, MemoryFileDialog, RequestId,
};
pub use open_uri::{EventContextOpenUriExt, OpenTarget, OpenUriError, OpenUriHandle};
pub use pen::{PenBatching, PenButtons, PenCaps, PenPacket, PenSource, create_pen_source};
pub use pointer_backend::{
    BackendCaps, BackendEvent, InputSample, PlatformKind, PointerBackend, SoftKeyboardSupport,
};
pub use safe_area::{SafeAreaSides, window_safe_area};
pub use title_bar_host::create_title_bar_host;
pub use wake::LiveWakeStats;
pub use window::{FrameOutcome, OffscreenCapture, PlatformWindow, install_display_handle};
pub use window_system::{
    WindowSystem, active_window_system, attach_child_window, mark_modal_before_show,
    set_automatic_window_tabbing, set_listed_in_window_menu, set_transient_for_before_show,
    supports_native_modal_windows, window_system_for_display_handle,
};
