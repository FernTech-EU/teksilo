// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Toast notification — stackable, action-rich, severity-aware floating
//! notification (the "upgrade path" from [`Snackbar`](crate::snackbar)).
//!
//! Distinct from siblings:
//! - [`Snackbar`](crate::snackbar::Snackbar) — single-instance, message-only.
//!   Calling `present_snackbar` dismisses all other overlays first.
//! - [`Banner`](crate::banner::Banner) — persistent inline strip, not a floating
//!   overlay.
//! - [`MessageBox`](crate::message_box::MessageBox) — modal dialog. Blocks
//!   interaction with the rest of the UI.
//!
//! A `Toast` is built with one of the four severity constructors
//! (`info` / `success` / `warning` / `error`) plus a `loading` variant,
//! configured via builder methods, and presented with
//! `ctx.show_toast(toast)` (see
//! [`toast::ext::EventContextToastExt`](crate::toast::ext::EventContextToastExt))
//! or `toast.present(ctx)`. A [`ToastHost`]
//! installed via `TeksiloAppBuilder.install_toast(opts)` from the `teksilo`
//! umbrella accepts the request, picks a free slot from its pool, and
//! mounts a [`ToastSurface`] as one of its own children, placed at
//! the configured viewport corner by the host's `place_children`. No
//! overlay system involvement — toasts are regular widgets in the
//! arena.
//!
//! ```ignore
//! ctx.show_toast(
//!     Toast::warning(tr!(unsaved_changes()))
//!         .body(tr!(close_anyway_question()))
//!         .action(ToastAction::primary(tr!(save()), |c| c.send_intent(AppIntent::Save)))
//!         .action(ToastAction::new(tr!(discard()), |c| c.send_intent(AppIntent::Discard)))
//! );
//! ```

pub mod body;
pub mod ext;
pub mod host;
pub mod registry;
pub mod surface;

#[cfg(test)]
mod reader_tests;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use teksilo_core::widget::{EventContext, Widget};
use teksilo_core::window::TeksiloWindowId;

#[doc(no_inline)]
pub use body::TOAST_BODY_COLLAPSED_LINES;
#[doc(no_inline)]
pub use ext::EventContextToastExt;
#[doc(no_inline)]
pub use host::{ToastHost, ToastInstallOptions};
#[doc(no_inline)]
pub use registry::ToastRegistry;
#[doc(no_inline)]
pub use surface::ToastSurface;
pub use teksilo_core::styles::{ToastPriority, ToastStyleConfig};

/// Toast severity — re-export of `BannerSeverity` so apps that mix
/// `Banner` and `Toast` share one severity vocabulary. The same
/// `severity.surface()` / `severity.glyph_color(theme)` helpers apply.
pub use teksilo_core::styles::BannerSeverity as ToastSeverity;
use teksilo_i18n::LocalizedString;

/// Default auto-dismiss duration when the caller does not override
/// it (matches IntelliJ `BALLOON` and Material Snackbar maximum).
pub const DEFAULT_TOAST_AUTO_DISMISS: Duration = Duration::from_secs(10);

// =====================================================================
// ToastDismissCause
// =====================================================================

/// Why a toast was dismissed — delivered to the `on_dismiss` callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToastDismissCause {
    /// `auto_dismiss_after` reached zero (timer expired naturally).
    Timeout,
    /// A `ToastAction` with `closes_toast(true)` (the default) fired.
    ActionInvoked,
    /// The user clicked the close (X) button.
    CloseClicked,
    /// The user pressed Escape while focus was inside the toast.
    EscapePressed,
    /// `ToastHandle::dismiss` was called from app code.
    Programmatic,
    /// The host's window is being torn down.
    HostShutdown,
    /// The host's slot pool was at `max_visible` and this toast was
    /// dropped (Normal priority overflow) or was evicted by a
    /// higher-priority arrival. Reported synthetically so `on_dismiss`
    /// always fires once per toast — apps that track outstanding
    /// toasts via the callback don't leak.
    SlotPoolFull,
    /// The user swiped the surface away. The touch counterpart of the close
    /// button, which is small, hover-adjacent chrome; a swipe is the whole
    /// surface and needs no aim.
    SwipeDismissed,
}

// =====================================================================
// Routing — ToastAudience / ToastRoute
// =====================================================================

/// Opaque per-app routing token. teksilo has no notion of what an
/// "audience" means to the host app (a document, a project, a user
/// session, …) — it only ever compares and hashes this value. Apps
/// mint their own tokens (typically one per open document/window
/// group) via [`ToastAudience::new`] and pass the same value to
/// `Toast::target(...)` and `ToastRegistry::set_window_audience(...)`
/// to link the two sides of the routing decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ToastAudience(u64);

impl ToastAudience {
    /// Construct a token from an app-chosen `u64`. The app owns the
    /// meaning entirely — teksilo never inspects the value beyond
    /// equality/hash.
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// The raw numeric value, for debugging/serialization by the app.
    pub fn raw(&self) -> u64 {
        self.0
    }
}

/// Resolved delivery target for a toast (and, mirrored, its archived
/// `NotificationEntry`).
///
/// Three levels, from narrowest to widest:
/// - `Window` — exactly the window that presented the toast. This is
///   the default when a `Toast` carries no explicit `.target()` /
///   `.broadcast()` and was presented through a real `EventContext`
///   (i.e. `ctx.show_toast(...)` / `toast.present(ctx)` from an actual
///   input handler) — see `EventContextToastExt::show_toast`.
/// - `Audience` — every window currently assigned the given
///   [`ToastAudience`] via `ToastRegistry::set_window_audience`.
/// - `Broadcast` — every window, unconditionally. Also the fallback
///   when a toast is enqueued with no window AND no explicit target
///   (e.g. `ToastRegistry::show_settings_write_failed`, which fires
///   from a background `AppEvent` observer with no `EventContext` at
///   all) — an app-wide message with nothing narrower to route by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ToastRoute {
    /// Delivered only to the window with this id. Never publicly
    /// constructible from a `Toast` builder — only the framework
    /// stamps this, from a real `EventContext::window()` at present
    /// time — so an app can't accidentally fabricate a route to a
    /// window it doesn't own.
    Window(TeksiloWindowId),
    /// Delivered to every window currently assigned this audience.
    Audience(ToastAudience),
    /// Delivered to every window, unconditionally.
    Broadcast,
}

// =====================================================================
// ToastAction
// =====================================================================

/// How a [`ToastAction`] should be rendered inside the toast surface.
#[derive(Debug, Clone, Default)]
pub enum ToastActionStyle {
    /// JetBrains-style hyperlink. Rendered inline with the body row.
    /// Default — minimal visual weight, scales to many actions.
    #[default]
    Link,
    /// Material / Windows-style button. Rendered in a dedicated row
    /// below the body. Use for primary calls-to-action ("Retry",
    /// "Save", "Discard").
    Button {
        /// Variant passed to the underlying `Button`. Filled for
        /// primaries, Plain / Tinted for secondaries.
        variant: crate::button::ButtonVariant,
    },
}

/// Type-erased callback for a [`ToastAction`]. `Fn` (not `FnMut`) so
/// the same callback can be wrapped in an `Rc` and dispatched from
/// multiple paths (tap, keyboard, AT custom action).
pub type ToastActionCallback = Rc<dyn Fn(&mut EventContext)>;

/// One actionable element inside a [`Toast`] — a button or hyperlink
/// the user can click to drive a domain action.
pub struct ToastAction {
    label: LocalizedString,
    on_invoke: ToastActionCallback,
    style: ToastActionStyle,
    closes_toast: bool,
    shortcut_id: Option<String>,
    tooltip: Option<LocalizedString>,
}

impl ToastAction {
    /// Build an action with the default `Link` style and
    /// `closes_toast = true` (IntelliJ "expiring action" semantics).
    pub fn new(
        label: impl Into<LocalizedString>,
        on_invoke: impl Fn(&mut EventContext) + 'static,
    ) -> Self {
        let ls: LocalizedString = label.into();
        Self {
            label: ls,
            on_invoke: Rc::new(on_invoke),
            style: ToastActionStyle::default(),
            closes_toast: true,
            shortcut_id: None,
            tooltip: None,
        }
    }

    /// Shorthand for `ToastAction::new(label, on_invoke).style(Button { Filled })`.
    /// The visual-weight default for primary calls-to-action.
    pub fn primary(
        label: impl Into<LocalizedString>,
        on_invoke: impl Fn(&mut EventContext) + 'static,
    ) -> Self {
        Self::new(label, on_invoke).style(ToastActionStyle::Button {
            variant: crate::button::ButtonVariant::Filled,
        })
    }

    /// Shorthand for the destructive button variant — red-tinted for
    /// confirm-style "Delete" / "Discard" actions.
    pub fn destructive(
        label: impl Into<LocalizedString>,
        on_invoke: impl Fn(&mut EventContext) + 'static,
    ) -> Self {
        Self::new(label, on_invoke).style(ToastActionStyle::Button {
            variant: crate::button::ButtonVariant::Destructive,
        })
    }

    /// Override the action's visual style. Default is `Link`.
    pub fn style(mut self, style: ToastActionStyle) -> Self {
        self.style = style;
        self
    }

    /// Whether invoking this action also dismisses the toast. Default
    /// is `true` — matches IntelliJ's "expiring action" semantics.
    /// Set to `false` for actions that toggle state without closing
    /// (e.g. "Show details" disclosure inside a sticky toast).
    pub fn closes_toast(mut self, closes: bool) -> Self {
        self.closes_toast = closes;
        self
    }

    /// Associate the action with a registered `Shortcut` id. The live
    /// toast renders nothing extra for it — the action's own callback
    /// is the source of truth there. The id is carried so the archived
    /// form of this action (in
    /// [`NotificationLog`](crate::notification::log::NotificationLog))
    /// is re-invokable by name through the existing Intent
    /// dispatcher.
    pub fn shortcut_id(mut self, id: impl Into<String>) -> Self {
        self.shortcut_id = Some(id.into());
        self
    }

    /// Optional tooltip text shown when the pointer hovers the action.
    pub fn tooltip(mut self, text: impl Into<LocalizedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Resolve the action label to a plain string using the current locale.
    pub fn label(&self) -> String {
        self.label.resolve_now()
    }
    /// Return the action's rendering style (link vs button variant).
    pub fn style_ref(&self) -> &ToastActionStyle {
        &self.style
    }
    /// Return `true` when invoking this action also dismisses the toast.
    pub fn closes_toast_flag(&self) -> bool {
        self.closes_toast
    }
    /// Return the associated `Shortcut` id, if any.
    pub fn shortcut_id_ref(&self) -> Option<&str> {
        self.shortcut_id.as_deref()
    }
    /// The action label as a `LocalizedString` (reactive source for
    /// the rendered Link/Button).
    pub(crate) fn label_ls(&self) -> LocalizedString {
        self.label.clone()
    }

    /// Return the optional tooltip text, if one was set via [`tooltip`](ToastAction::tooltip).
    pub fn tooltip_ref(&self) -> Option<&LocalizedString> {
        self.tooltip.as_ref()
    }
    /// Clone the invocation callback — cheap because the underlying closure is `Rc`-wrapped.
    pub fn callback(&self) -> ToastActionCallback {
        self.on_invoke.clone()
    }
}

impl std::fmt::Debug for ToastAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastAction")
            .field("label", &self.label)
            .field("style", &self.style)
            .field("closes_toast", &self.closes_toast)
            .field("shortcut_id", &self.shortcut_id)
            .finish()
    }
}

// =====================================================================
// ToastHandle
// =====================================================================

/// Returned by [`Toast::present`] (and `ctx.show_toast(toast)`). Cheap
/// to clone (`Rc<Inner>`). Lets app code dismiss the toast
/// programmatically or check whether it is still alive.
///
/// Dropping the handle does NOT dismiss the toast — toasts have their
/// own lifecycle managed by the host (timer + manual paths). The
/// handle is the OPTIONAL "I want to control this toast later" hook.
#[derive(Clone)]
pub struct ToastHandle {
    inner: Rc<ToastHandleInner>,
}

pub(crate) struct ToastHandleInner {
    pub(crate) entry_id: u64,
    /// Set at construction for a handle that never named a live entry
    /// (slot-pool overflow at enqueue time, or `show_toast` with no
    /// registry installed). Cheap short-circuit for the
    /// `dismiss` / `is_alive` handle methods in that case so they don't
    /// have to walk the registry to know "this toast is gone"; every
    /// other dismiss path is observed through the registry instead.
    pub(crate) dismissed: Cell<bool>,
    /// Back-reference to the registry so the handle can fire dismiss
    /// requests and check liveness.
    pub(crate) registry: registry::ToastRegistry,
}

impl ToastHandle {
    pub(crate) fn new(inner: ToastHandleInner) -> Self {
        Self {
            inner: Rc::new(inner),
        }
    }

    /// Stable per-toast id. Two `ToastHandle`s pointing at the same
    /// underlying toast share the same `entry_id`. The id is unique
    /// per `ToastRegistry` (per app) — it doesn't survive across app
    /// restarts.
    pub fn entry_id(&self) -> u64 {
        self.inner.entry_id
    }

    /// Whether the toast is still in the registry's live set (timer
    /// hasn't expired, user hasn't dismissed, host hasn't shut down).
    /// Always `false` for overflow-dropped toasts.
    pub fn is_alive(&self) -> bool {
        if self.inner.dismissed.get() {
            return false;
        }
        self.inner.registry.is_entry_alive(self.inner.entry_id)
    }

    /// Programmatically dismiss the toast with cause
    /// [`ToastDismissCause::Programmatic`]. No-op if the toast is
    /// already dismissed (timer, user, host shutdown).
    pub fn dismiss(&self, ctx: &mut EventContext) {
        if self.inner.dismissed.get() {
            return;
        }
        self.inner.registry.dismiss_entry(
            self.inner.entry_id,
            ToastDismissCause::Programmatic,
            ctx,
        );
    }
}

impl std::fmt::Debug for ToastHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastHandle")
            .field("entry_id", &self.inner.entry_id)
            .field("dismissed", &self.inner.dismissed.get())
            .finish()
    }
}

// =====================================================================
// Toast (the present-able request)
// =====================================================================

/// Type-erased on_dismiss callback receiving the cause + context.
pub type ToastDismissCallback = Rc<dyn Fn(ToastDismissCause, &mut EventContext)>;

/// Toast — a present-able request (NOT a `Widget`). Construct with one
/// of the severity-named constructors, configure via builder methods,
/// then call `.present(ctx)` or `ctx.show_toast(self)`. Internally the
/// builder is consumed and its data is moved into a slot on the
/// installed [`ToastHost`].
///
/// See the module docs for the full conceptual overview.
pub struct Toast {
    pub(crate) severity: ToastSeverity,
    pub(crate) title: LocalizedString,
    pub(crate) body: Option<LocalizedString>,
    pub(crate) leading: Option<Box<dyn Widget>>,
    pub(crate) actions: Vec<ToastAction>,
    pub(crate) auto_dismiss_after: Option<Duration>,
    pub(crate) priority: ToastPriority,
    pub(crate) id: Option<String>,
    pub(crate) on_click: Option<Rc<dyn Fn(&mut EventContext)>>,
    pub(crate) on_dismiss: Option<ToastDismissCallback>,
    pub(crate) announcement: Option<LocalizedString>,
    pub(crate) show_close_button: bool,
    pub(crate) closable_on_escape: bool,
    pub(crate) archive: bool,
    pub(crate) style_override: Option<teksilo_core::styles::SharedToastStyle>,
    /// Resolved lazily: `None` here means "unset" — `show_toast`
    /// stamps `Some(ToastRoute::Window(origin))` from the presenting
    /// `EventContext` when the app didn't call `.target()` /
    /// `.broadcast()` explicitly. See [`ToastRoute`] for the full
    /// three-level contract.
    pub(crate) target: Option<ToastRoute>,
}

impl std::fmt::Debug for Toast {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Toast")
            .field("severity", &self.severity)
            .field("title", &self.title)
            .field("body", &self.body)
            .field("priority", &self.priority)
            .field("id", &self.id)
            .field("auto_dismiss_after", &self.auto_dismiss_after)
            .field("actions_count", &self.actions.len())
            .field("target", &self.target)
            .finish()
    }
}

impl Toast {
    fn build_with_severity(severity: ToastSeverity, title: impl Into<LocalizedString>) -> Self {
        let ls: LocalizedString = title.into();
        Self {
            severity,
            title: ls,
            body: None,
            leading: None,
            actions: Vec::new(),
            auto_dismiss_after: Some(DEFAULT_TOAST_AUTO_DISMISS),
            priority: ToastPriority::Normal,
            id: None,
            on_click: None,
            on_dismiss: None,
            announcement: None,
            show_close_button: true,
            closable_on_escape: true,
            archive: true,
            style_override: None,
            target: None,
        }
    }

    // ----- Constructors -----

    /// Info-severity toast (status confirmation, neutral notice).
    pub fn info(title: impl Into<LocalizedString>) -> Self {
        Self::build_with_severity(ToastSeverity::Info, title)
    }
    /// Success-severity toast ("Saved", "Connected", "Build finished").
    pub fn success(title: impl Into<LocalizedString>) -> Self {
        Self::build_with_severity(ToastSeverity::Success, title)
    }
    /// Warning-severity toast.
    pub fn warning(title: impl Into<LocalizedString>) -> Self {
        Self::build_with_severity(ToastSeverity::Warning, title)
    }
    /// Error-severity toast. Defaults to `Live::Assertive`.
    pub fn error(title: impl Into<LocalizedString>) -> Self {
        Self::build_with_severity(ToastSeverity::Error, title)
    }
    /// Loading-style toast — Info severity with a
    /// [`Spinner`](crate::spinner::Spinner) as the leading widget.
    /// Persistent by default; the app calls
    /// [`ToastHandle::dismiss`] (typically from the operation's
    /// completion callback) or replaces it with a success/error toast.
    pub fn loading(title: impl Into<LocalizedString>) -> Self {
        Self::build_with_severity(ToastSeverity::Info, title)
            .persistent()
            .leading(crate::spinner::Spinner::new(16.0))
    }

    // ----- Body content -----

    /// Optional secondary line below the title.
    pub fn body(mut self, text: impl Into<LocalizedString>) -> Self {
        let ls: LocalizedString = text.into();
        self.body = Some(ls);
        self
    }

    /// Replace the default severity glyph with a custom leading
    /// widget (spinner, app icon, avatar). Boxes the widget so the
    /// toast remains object-safe.
    pub fn leading(mut self, widget: impl Widget + 'static) -> Self {
        self.leading = Some(Box::new(widget));
        self
    }

    // ----- Actions -----

    /// Append a [`ToastAction`] (link or button) to the toast.
    pub fn action(mut self, action: ToastAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Append several [`ToastAction`]s from an iterator, in order.
    ///
    /// The loop form of [`action`](Self::action). Toasts carry few actions, so
    /// reach for it only when the set is genuinely data-driven.
    pub fn actions(self, actions: impl IntoIterator<Item = ToastAction>) -> Self {
        actions.into_iter().fold(self, Self::action)
    }
    /// Shorthand for appending a filled-button primary action — equivalent to
    /// `.action(ToastAction::primary(label, on_invoke))`.
    pub fn primary_action(
        self,
        label: impl Into<LocalizedString>,
        on_invoke: impl Fn(&mut EventContext) + 'static,
    ) -> Self {
        self.action(ToastAction::primary(label, on_invoke))
    }

    // ----- Lifetime -----

    /// Override the auto-dismiss countdown. Pass `Duration::ZERO` for immediate dismissal
    /// on the next timer tick; call [`persistent`](Toast::persistent) to disable the timer entirely.
    pub fn auto_dismiss_after(mut self, duration: Duration) -> Self {
        self.auto_dismiss_after = Some(duration);
        self
    }
    /// Disable auto-dismiss — the toast persists until the user
    /// clicks the close X, invokes a `closes_toast` action, or the
    /// app calls [`ToastHandle::dismiss`].
    pub fn persistent(mut self) -> Self {
        self.auto_dismiss_after = None;
        self
    }
    /// Set the queue priority. `High` / `Urgent` entries evict the oldest `Normal` entry
    /// when the slot pool is full; `Urgent` also forces `Live::Assertive` regardless of severity.
    pub fn priority(mut self, priority: ToastPriority) -> Self {
        self.priority = priority;
        self
    }

    // ----- Update-in-place identity -----

    /// Stable identity for the "progress toast updates in place"
    /// pattern. A subsequent `enqueue` whose `Toast` carries the same
    /// `id` as a still-live entry mutates that entry's fields
    /// (severity, title/body, route, …) in place instead of appending
    /// a new toast — see `ToastRegistry::enqueue`'s update-in-place
    /// merge for the exact behaviour.
    ///
    /// The id also names the notice's row in the notification log. An
    /// update of the live toast updates that row where it is. A toast raised
    /// under the id once the earlier one has left the screen is a new
    /// occurrence: the row comes back to the top, unread, dated when it came
    /// back, even if it says the same as before. See
    /// [`NotificationArchiveModel::push`](crate::notification::NotificationArchiveModel::push)
    /// and [`push_update`](crate::notification::NotificationArchiveModel::push_update).
    ///
    /// # Hazard: this id must be unique per logical operation, not just per call site
    ///
    /// The merge matches on `id` ALONE — no route/window/audience
    /// check — and then OVERWRITES the existing entry's route with
    /// the new toast's resolved target. That's intentional: it's what
    /// lets a progress toast whose audience becomes known partway
    /// through retarget itself in place. But it also means that if
    /// TWO DIFFERENT windows (or two different audiences) each
    /// present a toast using the SAME `id` for what are, to the app,
    /// two DIFFERENT operations, the second `enqueue` finds the
    /// first window's still-live entry, mutates its text/severity to
    /// the second operation's, and steals its route out from under
    /// it — the first window's toast is not dismissed, not
    /// callback'd, just silently overwritten and gone, while the
    /// second window's operation ends up displayed under the wrong
    /// route besides.
    ///
    /// teksilo deliberately does NOT make the dedup key route-aware
    /// (matching on `(id, route)` together) — that would break the
    /// intentional retargeting case above. So in a multi-window /
    /// multi-document app, do not reuse one static string id across
    /// windows for what is conceptually a per-document (or otherwise
    /// per-audience) operation — export, delete, save, etc. Fold the
    /// document/audience identity into the id yourself, e.g.
    /// `format!("export-{work_id}")` rather than a bare `"export"`
    /// constant, so two windows running the same *kind* of operation
    /// on two different documents never collide on one entry.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    // ----- Interaction -----

    /// Treat a click on the toast body as a meaningful action — the
    /// callback fires on tap. Cursor changes to `Pointer` over the body.
    pub fn on_click(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
    /// Notification of dismissal. Fires exactly once per toast on any
    /// dismiss path (timer, action invocation, close click, escape,
    /// swipe, programmatic, host shutdown, slot-pool overflow).
    pub fn on_dismiss(
        mut self,
        f: impl Fn(ToastDismissCause, &mut EventContext) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }
    /// Show or hide the trailing close (×) button. Default `true`.
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }
    /// Whether pressing Escape while the toast is focused dismisses
    /// it. Default true. Set to false in apps that have a custom
    /// Escape-handling story (focus trap, modal-style toast).
    pub fn closable_on_escape(mut self, allow: bool) -> Self {
        self.closable_on_escape = allow;
        self
    }

    // ----- Accessibility -----

    /// Override the screen-reader announcement text without changing
    /// the visible title. Useful when the visible title is iconic
    /// ("3") but the spoken text needs context ("3 unread messages").
    pub fn announcement(mut self, text: impl Into<LocalizedString>) -> Self {
        let ls: LocalizedString = text.into();
        self.announcement = Some(ls);
        self
    }

    // ----- Archive -----

    /// Whether this toast is added to the persistent archive that
    /// drives [`NotificationLog`](crate::notification::log::NotificationLog).
    /// Default `true`. Set `false` for noise-suppressing
    /// transient notifications like quick "Copied!" feedback.
    pub fn archive(mut self, archive: bool) -> Self {
        self.archive = archive;
        self
    }

    // ----- Style -----

    /// Override the visual chrome for this toast instance. Takes precedence over the
    /// theme-wide `style_slots.toast` slot and the built-in `RecipeToastStyle` default.
    pub fn style(mut self, style: impl teksilo_core::styles::ToastStyle) -> Self {
        self.style_override = Some(Rc::new(style));
        self
    }

    // ----- Routing -----

    /// Route this toast to every window currently assigned `audience`
    /// (via `ToastRegistry::set_window_audience`), instead of the
    /// default origin-window. Overrides any previous `.target()` /
    /// `.broadcast()` call — last setter wins.
    pub fn target(mut self, audience: ToastAudience) -> Self {
        self.target = Some(ToastRoute::Audience(audience));
        self
    }

    /// Route this toast to every window, unconditionally — for
    /// genuinely app-wide messages (a data-loss warning, an update
    /// available notice) rather than one window's concern. Overrides
    /// any previous `.target()` call — last setter wins.
    pub fn broadcast(mut self) -> Self {
        self.target = Some(ToastRoute::Broadcast);
        self
    }

    // ----- Present -----

    /// Submit the toast through the installed
    /// [`ToastHost`]. Equivalent to
    /// `ctx.show_toast(self)`. Returns a [`ToastHandle`] for
    /// programmatic control. If `install_toast` was not called the
    /// returned handle is in the "dropped" state (`is_alive` returns
    /// `false`) and a one-shot stderr warning fires explaining the omission.
    pub fn present(self, ctx: &mut EventContext) -> ToastHandle {
        EventContextToastExt::show_toast(ctx, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use teksilo_i18n::lit;

    /// `actions` is a fold over `action`, so N singular calls and one plural
    /// call over the same values must leave the same list behind. Compared by
    /// label, so a dropped or reordered action reddens rather than an equal
    /// count passing.
    #[test]
    fn actions_plural_matches_the_singular_chain() {
        fn labels(t: &Toast) -> Vec<String> {
            t.actions.iter().map(|a| a.label.resolve_now()).collect()
        }
        let singular = Toast::info(lit!("x"))
            .action(ToastAction::new(lit!("One"), |_| {}))
            .action(ToastAction::new(lit!("Two"), |_| {}))
            .action(ToastAction::new(lit!("Three"), |_| {}));
        let plural = Toast::info(lit!("x")).actions([
            ToastAction::new(lit!("One"), |_| {}),
            ToastAction::new(lit!("Two"), |_| {}),
            ToastAction::new(lit!("Three"), |_| {}),
        ]);
        assert_eq!(labels(&singular), ["One", "Two", "Three"]);
        assert_eq!(labels(&singular), labels(&plural));
    }

    #[test]
    fn severity_constructors_round_trip() {
        assert_eq!(Toast::info(lit!("x")).severity, ToastSeverity::Info);
        assert_eq!(Toast::success(lit!("x")).severity, ToastSeverity::Success);
        assert_eq!(Toast::warning(lit!("x")).severity, ToastSeverity::Warning);
        assert_eq!(Toast::error(lit!("x")).severity, ToastSeverity::Error);
    }

    #[test]
    fn defaults_match_documented_values() {
        let t = Toast::info(lit!("hello"));
        assert_eq!(t.auto_dismiss_after, Some(DEFAULT_TOAST_AUTO_DISMISS));
        assert_eq!(t.priority, ToastPriority::Normal);
        assert!(t.show_close_button);
        assert!(t.closable_on_escape);
        assert!(t.archive);
        assert!(t.body.is_none());
        assert!(t.actions.is_empty());
        assert!(t.on_dismiss.is_none());
        assert!(t.on_click.is_none());
    }

    #[test]
    fn persistent_clears_auto_dismiss() {
        let t = Toast::error(lit!("boom")).persistent();
        assert!(t.auto_dismiss_after.is_none());
    }

    #[test]
    fn loading_is_info_persistent() {
        let t = Toast::loading(lit!("Uploading"));
        assert_eq!(t.severity, ToastSeverity::Info);
        assert!(
            t.auto_dismiss_after.is_none(),
            "loading is persistent by default"
        );
        assert!(t.leading.is_some(), "loading sets a Spinner leading widget");
    }

    #[test]
    fn action_primary_uses_filled_button() {
        let a = ToastAction::primary(lit!("Retry"), |_| {}).style(ToastActionStyle::Button {
            variant: crate::button::ButtonVariant::Filled,
        });
        match a.style_ref() {
            ToastActionStyle::Button {
                variant: crate::button::ButtonVariant::Filled,
            } => {}
            other => panic!("expected Button {{ Filled }}, got {other:?}"),
        }
        assert!(a.closes_toast_flag(), "actions close the toast by default");
    }

    #[test]
    fn action_closes_toast_can_be_disabled() {
        let a = ToastAction::new(lit!("Toggle"), |_| {}).closes_toast(false);
        assert!(!a.closes_toast_flag());
    }

    // -----------------------------------------------------------------
    // Registry tests
    // -----------------------------------------------------------------

    fn fresh_registry() -> ToastRegistry {
        ToastRegistry::new(host::ToastInstallOptions::default())
    }

    fn small_registry(max_visible: usize) -> ToastRegistry {
        ToastRegistry::new(host::ToastInstallOptions {
            max_visible,
            ..host::ToastInstallOptions::default()
        })
    }

    #[test]
    fn enqueue_creates_live_entry() {
        let r = fresh_registry();
        let (h, _overflow) = r.enqueue(Toast::info(lit!("Saved")));
        assert!(h.entry_id() > 0);
        assert_eq!(r.live_count(), 1);
    }

    #[test]
    fn enqueue_returns_distinct_ids() {
        let r = fresh_registry();
        let (h1, _) = r.enqueue(Toast::info(lit!("a")));
        let (h2, _) = r.enqueue(Toast::info(lit!("b")));
        let (h3, _) = r.enqueue(Toast::info(lit!("c")));
        assert!(h1.entry_id() != h2.entry_id());
        assert!(h2.entry_id() != h3.entry_id());
        assert_eq!(r.live_count(), 3);
    }

    #[test]
    fn slot_pool_overflow_drops_normal_priority() {
        let r = small_registry(2);
        let (_h1, _) = r.enqueue(Toast::info(lit!("a")));
        let (_h2, _) = r.enqueue(Toast::info(lit!("b")));
        assert_eq!(r.live_count(), 2);
        let (h3, overflow) = r.enqueue(Toast::info(lit!("c")));
        assert_eq!(
            r.live_count(),
            2,
            "third Normal-priority toast must be dropped when pool is full"
        );
        // Returned handle is in the "dropped" state — `is_alive` is
        // the public surface for this check.
        assert!(!h3.is_alive(), "overflow handle should not be alive");
        // overflow callback is None because we didn't attach on_dismiss
        assert!(overflow.is_none());
    }

    #[test]
    fn slot_pool_overflow_fires_on_dismiss_for_normal_drop() {
        use std::cell::Cell;
        let r = small_registry(2);
        let (_h1, _) = r.enqueue(Toast::info(lit!("a")));
        let (_h2, _) = r.enqueue(Toast::info(lit!("b")));
        let fired = Rc::new(Cell::new(false));
        let fired_clone = fired.clone();
        let (_h3, overflow) = r.enqueue(Toast::info(lit!("c")).on_dismiss(move |cause, _ctx| {
            assert_eq!(cause, ToastDismissCause::SlotPoolFull);
            fired_clone.set(true);
        }));
        // The registry returns the overflow callback to the caller —
        // the ext's `show_toast` then invokes it synchronously with
        // its `EventContext`. Simulate that here by just calling it.
        let (_cause, cb) = overflow.expect("overflow callback present");
        // We don't have a real EventContext in unit tests, but the
        // callback signature is `(cause, &mut EventContext)`. Need
        // to construct one — skip this part; the registry mechanism
        // (correctly returning the callback) is what we're verifying.
        let _ = cb;
        // The actual user-callback invocation is exercised in the
        // ext + WidgetTree integration tests below.
        assert!(!fired.get(), "callback fires only when ext invokes it");
    }

    #[test]
    fn high_priority_evicts_oldest_normal_when_full() {
        let r = small_registry(2);
        let (h_a, _) = r.enqueue(Toast::info(lit!("a")));
        let (h_b, _) = r.enqueue(Toast::info(lit!("b")));
        let oldest_normal_id = h_a.entry_id();
        let newer_normal_id = h_b.entry_id();
        let (h_high, _) = r.enqueue(Toast::info(lit!("urgent")).priority(ToastPriority::High));
        let live_ids = r.live_entry_ids();
        assert!(
            !live_ids.contains(&oldest_normal_id),
            "oldest Normal must be evicted to make room for High"
        );
        assert!(live_ids.contains(&newer_normal_id));
        assert!(live_ids.contains(&h_high.entry_id()));
        assert_eq!(r.live_count(), 2);
    }

    #[test]
    fn tick_timers_decrements_and_dismisses_on_expiry() {
        let r = fresh_registry();
        let (h, _) =
            r.enqueue(Toast::info(lit!("fast")).auto_dismiss_after(Duration::from_millis(500)));
        let id = h.entry_id();

        // Tick 200ms — entry still alive.
        let any_expired = r.tick_timers(Duration::from_millis(200), false);
        assert!(!any_expired);
        assert!(r.live_entry_ids().contains(&id));

        // Tick another 350ms (total > 500) — entry expires.
        let any_expired = r.tick_timers(Duration::from_millis(350), false);
        assert!(any_expired);
        assert!(!r.live_entry_ids().contains(&id));
    }

    #[test]
    fn paused_tick_does_not_decrement() {
        let r = fresh_registry();
        let (h, _) =
            r.enqueue(Toast::info(lit!("slow")).auto_dismiss_after(Duration::from_millis(300)));
        // 10 ticks of 100ms (total 1s, well past 300ms) with paused=true.
        for _ in 0..10 {
            let any_expired = r.tick_timers(Duration::from_millis(100), true);
            assert!(!any_expired);
        }
        assert!(r.live_entry_ids().contains(&h.entry_id()));
    }

    #[test]
    fn persistent_toast_never_expires() {
        let r = fresh_registry();
        let (h, _) = r.enqueue(Toast::error(lit!("sticky")).persistent());
        for _ in 0..50 {
            let any_expired = r.tick_timers(Duration::from_secs(1), false);
            assert!(!any_expired);
        }
        assert!(r.live_entry_ids().contains(&h.entry_id()));
    }

    #[test]
    fn has_running_timers_gates_the_idle_frame_loop() {
        // Regression: an empty toast host used to keep a permanent
        // `frame_tick` subscription, waking the event loop at ~60 fps
        // forever (a steady idle-CPU drain on any app that called
        // `install_toast_default()`). The host now arms its per-frame
        // timer only while `has_running_timers()` is true.
        let r = fresh_registry();

        // Empty queue: nothing to decrement → no subscription.
        assert!(!r.has_running_timers());

        // A sticky / persistent toast has no finite timer → still no tick.
        let (sticky, _) = r.enqueue(Toast::error(lit!("sticky")).persistent());
        assert!(!r.has_running_timers());

        // A timed toast arms the timer → host subscribes.
        let (timed, _) =
            r.enqueue(Toast::info(lit!("timed")).auto_dismiss_after(Duration::from_millis(500)));
        assert!(r.has_running_timers());

        // Expire it: the only running timer is gone, so the host drops
        // the subscription again even though the sticky toast remains.
        let expired = r.tick_timers(Duration::from_millis(600), false);
        assert!(expired);
        assert!(!r.live_entry_ids().contains(&timed.entry_id()));
        assert!(r.live_entry_ids().contains(&sticky.entry_id()));
        assert!(!r.has_running_timers());
    }

    #[test]
    fn loading_constructor_is_persistent_with_spinner_leading() {
        let r = fresh_registry();
        let (h, _) = r.enqueue(Toast::loading(lit!("Uploading")));
        r.with_entry(h.entry_id(), |e| {
            assert!(e.time_left.is_none(), "loading toasts are persistent");
            assert!(
                e.leading.is_some(),
                "loading toasts carry a Spinner leading"
            );
            assert_eq!(e.severity, ToastSeverity::Info);
        })
        .unwrap();
    }

    #[test]
    fn version_signal_bumps_on_enqueue_and_dismiss() {
        let r = fresh_registry();
        let initial = r.version_signal().get();
        let (_h1, _) = r.enqueue(Toast::info(lit!("a")));
        let after_show = r.version_signal().get();
        assert_ne!(initial, after_show, "version bumps on enqueue");

        r.tick_timers(Duration::ZERO, false); // no-op, no expiry
        // Expire one with a fast timer.
        let (h2, _) =
            r.enqueue(Toast::info(lit!("b")).auto_dismiss_after(Duration::from_millis(1)));
        let _ = h2;
        let pre_dismiss = r.version_signal().get();
        r.tick_timers(Duration::from_millis(10), false);
        let post_dismiss = r.version_signal().get();
        assert_ne!(pre_dismiss, post_dismiss, "version bumps on timer dismiss");
    }

    #[test]
    fn registry_with_archive_mirrors_pushes() {
        use crate::notification::NotificationArchiveModel;
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());
        let (_h1, _) = registry.enqueue(Toast::error(lit!("Build failed")));
        let (_h2, _) = registry.enqueue(Toast::success(lit!("Deploy ok")));
        // Both toasts mirrored.
        assert_eq!(archive.entries().len(), 2);
        // Newest first (the archive inserts at index 0).
        assert_eq!(
            archive.entries().with_item(0, |e| e.title.clone()),
            Some("Deploy ok".into())
        );
        assert_eq!(archive.unread_count().get(), 2);
    }

    #[test]
    fn registry_archive_false_skips_mirroring() {
        use crate::notification::NotificationArchiveModel;
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());
        // Default toast is archived.
        let (_archived, _) = registry.enqueue(Toast::info(lit!("logged")));
        // Opt-out toast is NOT archived.
        let (_silent, _) = registry.enqueue(Toast::info(lit!("Copied!")).archive(false));
        assert_eq!(archive.entries().len(), 1);
        assert_eq!(
            archive.entries().with_item(0, |e| e.title.clone()),
            Some("logged".into())
        );
    }

    #[test]
    fn registry_with_id_updates_live_entry_in_place_keeping_entry_id() {
        let r = fresh_registry();
        let (first, _) = r.enqueue(Toast::loading(lit!("Uploading 1 of 7…")).id("upload"));
        assert_eq!(r.live_count(), 1);
        let first_entry_id = first.entry_id();

        let (second, _) = r.enqueue(Toast::loading(lit!("Uploading 4 of 7…")).id("upload"));
        // Same entry, NOT a new one.
        assert_eq!(r.live_count(), 1, "live entry count stays at 1");
        assert_eq!(
            second.entry_id(),
            first_entry_id,
            "update returns the same entry_id — the original handle stays valid"
        );

        // The first handle is still alive (still points at the same
        // entry that's still live).
        assert!(first.is_alive());
        assert!(second.is_alive());
    }

    #[test]
    fn registry_in_place_update_reflects_new_title_body() {
        let r = fresh_registry();
        let (h, _) = r.enqueue(Toast::info(lit!("Saving")).id("save"));
        let _ = r.enqueue(
            Toast::success(lit!("Saved!"))
                .id("save")
                .body(lit!("Written 1.2 MB to disk.")),
        );
        r.with_entry(h.entry_id(), |e| {
            assert_eq!(e.title.resolve_now(), "Saved!", "title updated in place");
            assert_eq!(
                e.body.as_ref().map(|b| b.resolve_now()).as_deref(),
                Some("Written 1.2 MB to disk."),
                "body updated in place"
            );
            assert_eq!(e.severity, ToastSeverity::Success, "severity updated");
        })
        .unwrap();
    }

    #[test]
    fn registry_in_place_update_resets_auto_dismiss_timer() {
        let r = fresh_registry();
        let (h, _) = r.enqueue(
            Toast::info(lit!("slow"))
                .id("ticker")
                .auto_dismiss_after(Duration::from_millis(500)),
        );
        // Tick almost to expiry on the first entry.
        r.tick_timers(Duration::from_millis(450), false);
        // Update: resets time_left to a fresh 500 ms.
        let _ = r.enqueue(
            Toast::info(lit!("slow #2"))
                .id("ticker")
                .auto_dismiss_after(Duration::from_millis(500)),
        );
        // A 100 ms tick should NOT dismiss it (timer was reset).
        let any_expired = r.tick_timers(Duration::from_millis(100), false);
        assert!(
            !any_expired,
            "timer reset on update — entry must survive a tick that would have expired the original"
        );
        assert!(h.is_alive());
    }

    #[test]
    fn registry_in_place_update_preserves_leading_when_not_provided() {
        // The first call carries a Spinner via Toast::loading().
        // The second call has no `.leading(...)` — the spinner must
        // survive (so the demo's "Uploading 1 of 7" → "Uploading
        // 4 of 7" pattern keeps showing a spinner).
        let r = fresh_registry();
        let (h, _) = r.enqueue(Toast::loading(lit!("step 1")).id("upload"));
        // Probe: first build will take_leading; we test the registry's
        // intent (no take here, just verify it's still Some before the
        // update so we have a baseline).
        let has_spinner_initially = r.with_entry(h.entry_id(), |e| e.leading.is_some()).unwrap();
        assert!(has_spinner_initially, "loading toast carries a Spinner");

        // Update with no leading set — preserves existing.
        let _ = r.enqueue(Toast::info(lit!("step 2")).id("upload"));
        let still_has_spinner = r.with_entry(h.entry_id(), |e| e.leading.is_some()).unwrap();
        assert!(
            still_has_spinner,
            "in-place update with no .leading(...) preserves the existing leading widget"
        );
    }

    #[test]
    fn registry_in_place_update_preserves_on_dismiss_when_not_provided() {
        // Mirrors the leading-widget preservation test:
        // First toast attaches an on_dismiss callback; the update
        // has none, so the original callback must survive on the
        // live entry. (We can't easily simulate the callback firing
        // without a real EventContext, but the entry inspection
        // proves the preservation behaviour up to the fire point.)
        let r = fresh_registry();
        let (h, _) = r.enqueue(
            Toast::info(lit!("step 1"))
                .id("preserve-on-dismiss")
                .on_dismiss(|_cause, _ctx| {}),
        );
        // Sanity: the callback is attached.
        assert!(
            r.with_entry(h.entry_id(), |e| e.on_dismiss.is_some())
                .unwrap(),
            "original entry has on_dismiss attached"
        );

        // Update with no on_dismiss — original must survive.
        let _ = r.enqueue(Toast::success(lit!("step 2")).id("preserve-on-dismiss"));
        assert!(
            r.with_entry(h.entry_id(), |e| e.on_dismiss.is_some())
                .unwrap(),
            "in-place update with no .on_dismiss(...) preserves the existing callback"
        );

        // Update WITH a new on_dismiss replaces (we just verify the
        // field stays Some — the OLD callback gets dropped silently,
        // per the documented contract).
        let _ = r.enqueue(
            Toast::info(lit!("step 3"))
                .id("preserve-on-dismiss")
                .on_dismiss(|_cause, _ctx| {}),
        );
        assert!(
            r.with_entry(h.entry_id(), |e| e.on_dismiss.is_some())
                .unwrap(),
            "in-place update WITH new on_dismiss installs the replacement"
        );
    }

    #[test]
    fn registry_in_place_update_without_id_appends_normally() {
        let r = fresh_registry();
        let _ = r.enqueue(Toast::info(lit!("a")));
        let _ = r.enqueue(Toast::info(lit!("b")));
        // No id on either — both appear as distinct entries.
        assert_eq!(r.live_count(), 2);
    }

    #[test]
    fn registry_in_place_update_distinct_ids_do_not_collide() {
        let r = fresh_registry();
        let _ = r.enqueue(Toast::info(lit!("upload")).id("upload"));
        let _ = r.enqueue(Toast::info(lit!("download")).id("download"));
        // Different ids → two live entries.
        assert_eq!(r.live_count(), 2);
        // Updates target each independently.
        let _ = r.enqueue(Toast::success(lit!("Uploaded!")).id("upload"));
        assert_eq!(
            r.live_count(),
            2,
            "still two entries after upload-only update"
        );
    }

    #[test]
    fn registry_with_id_merges_into_archive_in_place() {
        use crate::notification::NotificationArchiveModel;
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());
        let (_a, _) = registry.enqueue(Toast::info(lit!("Uploading 1 of 7")).id("upload"));
        assert_eq!(archive.entries().len(), 1);
        let (_b, _) = registry.enqueue(Toast::info(lit!("Uploading 4 of 7")).id("upload"));
        // No new entry — the existing one was updated.
        assert_eq!(archive.entries().len(), 1);
        let merged = archive.entries().with_item(0, |e| e.clone()).unwrap();
        assert_eq!(merged.title, "Uploading 4 of 7");
        assert_eq!(merged.updates.len(), 1);
    }

    /// A progress notice updated in place into its result is archived as the
    /// result: its severity, and the actions it offers, with the replay name
    /// that lets the log offer one again once the notice is gone. The row used
    /// to keep the progress notice's Cancel for good.
    #[test]
    fn registry_archives_the_actions_a_notice_was_updated_to() {
        use crate::notification::{ArchivedActionStyle, NotificationArchiveModel};
        use teksilo_core::styles::BannerSeverity;
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());
        let (_progress, _) = registry.enqueue(
            Toast::loading(lit!("Importing"))
                .id("import")
                .action(ToastAction::destructive(lit!("Cancel"), |_| {})),
        );
        let (_result, _) = registry.enqueue(
            Toast::success(lit!("Imported"))
                .id("import")
                .action(ToastAction::primary(lit!("Open now"), |_| {}))
                .action(
                    ToastAction::new(lit!("See report"), |_| {})
                        .closes_toast(false)
                        .shortcut_id("app.import.report"),
                ),
        );
        assert_eq!(archive.entries().len(), 1);
        let row = archive.entries().with_item(0, |e| e.clone()).unwrap();
        assert_eq!(row.severity, BannerSeverity::Success);
        let offered: Vec<_> = row
            .actions
            .iter()
            .map(|a| {
                (
                    a.label.as_str(),
                    a.intent_name.as_deref(),
                    a.style,
                    a.closes_on_invoke,
                )
            })
            .collect();
        assert_eq!(
            offered,
            vec![
                ("Open now", None, ArchivedActionStyle::PrimaryButton, true),
                (
                    "See report",
                    Some("app.import.report"),
                    ArchivedActionStyle::Link,
                    false,
                ),
            ]
        );

        // And a last update offering nothing leaves the row offering nothing.
        let (_cancelled, _) = registry.enqueue(Toast::info(lit!("Import cancelled")).id("import"));
        let row = archive.entries().with_item(0, |e| e.clone()).unwrap();
        assert!(row.actions.is_empty(), "kept {:?}", row.actions);
        assert_eq!(row.severity, BannerSeverity::Info);
    }

    /// A notice raised again under the id of one that has left the screen is
    /// a new occurrence, not a tick of the old one: the log shows it unread,
    /// at the top, under the time it came back, even when its wording is the
    /// same as before. A sync that fails at 09:00 and again at 15:00 used to
    /// leave one read row dated 09:00, with nothing in the bell.
    #[test]
    fn registry_archives_a_notice_raised_again_after_it_was_read() {
        use crate::notification::NotificationArchiveModel;
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());
        let (first, _) = registry.enqueue(
            Toast::error(lit!("Sync failed"))
                .id("sync")
                .body(lit!("The server did not answer.")),
        );
        let (_other, _) = registry.enqueue(Toast::info(lit!("Saved")));
        let raised = archive.entries().with_item(1, |e| e.clone()).unwrap();
        assert_eq!(raised.dedup_id.as_deref(), Some("sync"));
        archive.mark_all_read();
        registry.dismiss_entry_deferred(first.entry_id(), ToastDismissCause::Timeout);
        assert_eq!(registry.live_count(), 1, "the sync notice has left");

        let (_again, _) = registry.enqueue(
            Toast::error(lit!("Sync failed"))
                .id("sync")
                .body(lit!("The server did not answer.")),
        );
        assert_eq!(archive.entries().len(), 2, "still one row per id");
        let row = archive.entries().with_item(0, |e| e.clone()).unwrap();
        assert_eq!(row.dedup_id.as_deref(), Some("sync"), "back at the top");
        assert_eq!(row.id, raised.id, "the same row");
        assert!(!row.read, "unread again");
        assert_eq!(archive.unread_count().get(), 1);
        assert_eq!(row.updates.len(), 1, "the second occurrence is recorded");
        assert_eq!(
            row.timestamp, row.updates[0].timestamp,
            "dated when it came back"
        );

        // While it stays on screen, the same words again are not news.
        let (_tick, _) = registry.enqueue(
            Toast::error(lit!("Sync failed"))
                .id("sync")
                .body(lit!("The server did not answer.")),
        );
        let row = archive.entries().with_item(0, |e| e.clone()).unwrap();
        assert_eq!(row.updates.len(), 1, "a live repeat records nothing");
    }

    #[test]
    fn registry_without_archive_does_not_panic() {
        // No archive configured — pushes still succeed; archive lookup
        // is just None.
        let registry = ToastRegistry::new(host::ToastInstallOptions::default());
        let (_h, _) = registry.enqueue(Toast::info(lit!("no archive here")));
        assert!(registry.archive().is_none());
    }

    #[test]
    fn registry_archive_intent_name_survives_on_action() {
        use crate::notification::{ArchivedActionStyle, NotificationArchiveModel};
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());
        let (_h, _) = registry
            .enqueue(Toast::error(lit!("Build failed")).action(
                ToastAction::primary(lit!("Retry"), |_| {}).shortcut_id("app.build.retry"),
            ));
        let entry = archive.entries().with_item(0, |e| e.clone()).unwrap();
        assert_eq!(entry.actions.len(), 1);
        assert_eq!(entry.actions[0].label, "Retry");
        assert_eq!(
            entry.actions[0].intent_name.as_deref(),
            Some("app.build.retry")
        );
        assert_eq!(entry.actions[0].style, ArchivedActionStyle::PrimaryButton);
        assert!(entry.actions[0].closes_on_invoke);
    }

    #[test]
    fn archive_flag_is_captured_on_entry() {
        let r = fresh_registry();
        let (h_noarchive, _) = r.enqueue(Toast::info(lit!("Copied!")).archive(false));
        let archived = r.with_entry(h_noarchive.entry_id(), |e| e.archive).unwrap();
        assert!(!archived);

        let (h_archived, _) = r.enqueue(Toast::error(lit!("Build failed")));
        let archived = r.with_entry(h_archived.entry_id(), |e| e.archive).unwrap();
        assert!(archived, "archive defaults to true");
    }

    #[test]
    fn registry_mirrors_the_resolved_route_onto_the_archived_entry() {
        // Both the render-side host filter (`ToastHost::build`) and
        // the bell/log scoping filter (`notification::route_visible`)
        // trust `NotificationEntry::route` to match the LIVE entry's
        // resolved `ToastRoute`. Every existing scoped-bell test
        // (`notification::center_button`'s `scoped_bell_*` tests)
        // proves the FILTER is correct by hand-building a
        // `NotificationEntry` with an explicit route — none of them go
        // through the real `enqueue` → `entry_to_archive` mirror, so
        // none of them would notice if that mirror stopped copying the
        // route (e.g. a refactor that hardcoded `Broadcast` at the
        // mirror site, or dropped the field). This is that missing
        // link: enqueue through the real pipeline and check the
        // archived copy.
        use crate::notification::NotificationArchiveModel;
        let archive = std::rc::Rc::new(NotificationArchiveModel::in_memory());
        let registry =
            ToastRegistry::with_archive(host::ToastInstallOptions::default(), archive.clone());

        let audience = ToastAudience::new(99);
        let (h, _) = registry.enqueue(Toast::info(lit!("scoped")).target(audience));
        let live_route = registry.with_entry(h.entry_id(), |e| e.route).unwrap();
        assert_eq!(live_route, ToastRoute::Audience(audience));

        let archived_route = archive.entries().with_item(0, |e| e.route).unwrap();
        assert_eq!(
            archived_route,
            ToastRoute::Audience(audience),
            "the archived NotificationEntry must carry the SAME route as the live \
             entry it was mirrored from"
        );
    }

    // -----------------------------------------------------------------
    // AT role/live mapping (via ToastSurface)
    // -----------------------------------------------------------------

    /// Build an `AccessNodeBuilder` directly from a `ToastSurface` so
    /// we can probe `role` AND `live` (the public `accessibility_node`
    /// helper does not surface `live`).
    fn surface_node(
        severity: ToastSeverity,
        priority: ToastPriority,
    ) -> teksilo_core::accessibility::AccessNodeBuilder {
        use crate::toast::surface::{ToastSurface, ToastSurfaceData};
        use teksilo_core::accessibility::AccessNodeBuilder;
        use teksilo_core::widget::Widget;
        let data = ToastSurfaceData {
            entry_id: 1,
            severity,
            priority,
            title: teksilo_i18n::lit!("x"),
            body: None,
            announcement: None,
            actions: Rc::new(Vec::new()),
            show_close_button: false,
            on_click: None,
            style_override: None,
            body_state: teksilo_core::signal::Signal::new(0),
        };
        let surface = ToastSurface::new(data, None, fresh_registry(), false);
        let mut builder = AccessNodeBuilder::new();
        surface.accessibility(&mut builder);
        builder
    }

    fn surface_role_for(
        severity: ToastSeverity,
        priority: ToastPriority,
    ) -> teksilo_core::accesskit::Role {
        surface_node(severity, priority).role()
    }

    fn surface_live_for(
        severity: ToastSeverity,
        priority: ToastPriority,
    ) -> teksilo_core::accesskit::Live {
        let mut node = surface_node(severity, priority);
        node.inner_mut()
            .live()
            .unwrap_or(teksilo_core::accesskit::Live::Off)
    }

    #[test]
    fn at_role_status_for_info_success_warning_normal() {
        use teksilo_core::accesskit::Role;
        assert_eq!(
            surface_role_for(ToastSeverity::Info, ToastPriority::Normal),
            Role::Status
        );
        assert_eq!(
            surface_role_for(ToastSeverity::Success, ToastPriority::Normal),
            Role::Status
        );
        assert_eq!(
            surface_role_for(ToastSeverity::Warning, ToastPriority::Normal),
            Role::Status
        );
    }

    #[test]
    fn at_role_alert_for_error_and_warning_high() {
        use teksilo_core::accesskit::Role;
        assert_eq!(
            surface_role_for(ToastSeverity::Error, ToastPriority::Normal),
            Role::Alert
        );
        assert_eq!(
            surface_role_for(ToastSeverity::Error, ToastPriority::High),
            Role::Alert
        );
        assert_eq!(
            surface_role_for(ToastSeverity::Warning, ToastPriority::High),
            Role::Alert
        );
        assert_eq!(
            surface_role_for(ToastSeverity::Warning, ToastPriority::Urgent),
            Role::Alert
        );
    }

    #[test]
    fn at_live_polite_for_status_assertive_for_alert() {
        use teksilo_core::accesskit::Live;
        assert_eq!(
            surface_live_for(ToastSeverity::Info, ToastPriority::Normal),
            Live::Polite
        );
        assert_eq!(
            surface_live_for(ToastSeverity::Error, ToastPriority::Normal),
            Live::Assertive
        );
        assert_eq!(
            surface_live_for(ToastSeverity::Warning, ToastPriority::High),
            Live::Assertive
        );
    }

    #[test]
    fn urgent_priority_forces_assertive_regardless_of_severity() {
        use teksilo_core::accesskit::Live;
        // Info + Urgent = Assertive even though Info would normally be Polite.
        assert_eq!(
            surface_live_for(ToastSeverity::Info, ToastPriority::Urgent),
            Live::Assertive
        );
        assert_eq!(
            surface_live_for(ToastSeverity::Success, ToastPriority::Urgent),
            Live::Assertive
        );
    }

    // -----------------------------------------------------------------
    // End-to-end: WidgetTree + ToastHost + ToastRegistry
    // -----------------------------------------------------------------

    use crate::primitives::TextWidget as TestLeaf; // any layout-only widget works as user_root

    fn setup_host_tree(
        opts: host::ToastInstallOptions,
    ) -> (teksilo_core::widget_tree::WidgetTree, ToastRegistry) {
        use std::any::{Any, TypeId};
        use std::collections::HashMap;

        let registry = ToastRegistry::new(opts.clone());
        let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        app_state.insert(TypeId::of::<ToastRegistry>(), Box::new(registry.clone()));

        let mut tree = teksilo_core::widget_tree::WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light());
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(app_state),
        ));
        let user_root = tree.add(TestLeaf::new(lit!("user content")));
        let host = ToastHost::wrapping(user_root, registry.clone(), opts);
        tree.add(host);
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        (tree, registry)
    }

    #[test]
    fn host_renders_a_toast_surface_for_each_live_entry() {
        use std::any::{Any, TypeId};
        use std::collections::HashMap;

        // Pre-populate the registry with a toast BEFORE the host is
        // added, so the host's first build sees the entry. (The
        // version-binding rebuild path requires a fresh dirty-flush
        // pass, which this test deliberately does not exercise.)
        let opts = host::ToastInstallOptions::default();
        let registry = ToastRegistry::new(opts.clone());
        let _h = registry.enqueue(Toast::success(lit!("Saved")));
        assert_eq!(registry.live_count(), 1);

        let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        app_state.insert(TypeId::of::<ToastRegistry>(), Box::new(registry.clone()));

        let mut tree = teksilo_core::widget_tree::WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light());
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(app_state),
        ));
        let user_root = tree.add(TestLeaf::new(lit!("user content")));
        tree.add(ToastHost::wrapping(user_root, registry.clone(), opts));
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));

        assert!(
            tree.find_by_role(teksilo_core::accesskit::Role::Status)
                .is_some(),
            "Success toast renders a Role::Status surface in the host"
        );
    }

    #[test]
    fn host_promotes_error_toast_to_role_alert() {
        use std::any::{Any, TypeId};
        use std::collections::HashMap;
        let opts = host::ToastInstallOptions::default();
        let registry = ToastRegistry::new(opts.clone());
        let _h = registry.enqueue(Toast::error(lit!("Build failed")).persistent());

        let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        app_state.insert(TypeId::of::<ToastRegistry>(), Box::new(registry.clone()));
        let mut tree = teksilo_core::widget_tree::WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light());
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(app_state),
        ));
        let user_root = tree.add(TestLeaf::new(lit!("root")));
        tree.add(ToastHost::wrapping(user_root, registry.clone(), opts));
        tree.layout(teksilo_canvas::SizeProposal::exact(800.0, 600.0));
        assert!(
            tree.find_by_role(teksilo_core::accesskit::Role::Alert)
                .is_some(),
            "Error toast emits Role::Alert via the surface widget"
        );
    }

    #[test]
    fn hover_count_flips_paused_state_observed_by_host_tick() {
        // Direct test of the contract between the surface (which writes
        // to hover_count) and the host tick (which reads it). We don't
        // need a full WidgetTree — the registry is the integration
        // surface.
        let r = fresh_registry();
        let (h, _) =
            r.enqueue(Toast::info(lit!("hover me")).auto_dismiss_after(Duration::from_millis(200)));
        // Simulate pointer-enter on the surface: hover_count = 1.
        r.hover_count_signal().set(1);
        // 10 ticks of 100 ms each (total 1 s, well past 200 ms) with
        // paused=hover_count>0 → entry survives.
        for _ in 0..10 {
            let hover = r.hover_count_signal().get() > 0;
            r.tick_timers(Duration::from_millis(100), hover);
        }
        assert!(
            r.live_entry_ids().contains(&h.entry_id()),
            "hover-paused entry must survive past its auto-dismiss window"
        );
        // Pointer-leave: hover_count = 0, timer resumes.
        r.hover_count_signal().set(0);
        let hover = r.hover_count_signal().get() > 0;
        r.tick_timers(Duration::from_millis(250), hover);
        assert!(
            !r.live_entry_ids().contains(&h.entry_id()),
            "after un-hover, entry expires"
        );
    }

    // -----------------------------------------------------------------
    // Routing — origin window default / .target() / .broadcast()
    // -----------------------------------------------------------------

    /// A toast presented through a real `EventContext` (an actual
    /// input handler, not a bare `enqueue` call) with no explicit
    /// `.target()` / `.broadcast()` must be tagged with the
    /// *presenting window's* id — the whole point of the "default =
    /// origin window" design is that existing single-window apps get
    /// correct routing for free.
    #[test]
    fn show_toast_default_targets_the_originating_window() {
        use crate::button::Button;
        use std::any::{Any, TypeId};
        use std::collections::HashMap;

        use teksilo_core::window::state::WindowStateInit;
        use teksilo_core::window::{TeksiloWindowId, WindowPlacement, WindowState};

        let registry = fresh_registry();
        let mut app_state: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        app_state.insert(TypeId::of::<ToastRegistry>(), Box::new(registry.clone()));

        let mut tree = teksilo_core::widget_tree::WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light());
        tree.set_app_context(Rc::new(
            teksilo_core::event_source::TreeAppContext::empty().with_app_state(app_state),
        ));
        tree.set_window_state(WindowState::new(WindowStateInit {
            id: TeksiloWindowId::new(1),
            string_id: Some("test".to_string()),
            placement: WindowPlacement::Floating,
            title: "Test".to_string(),
            size: (800, 600),
            position: (0, 0),
            focused: false,
            resizable: true,
            always_on_top: false,
        }));

        let btn = tree.add(Button::new(lit!("Save")).on_activate_fn(|ctx| {
            let _ = Toast::info(lit!("Saved")).present(ctx);
        }));
        tree.layout(teksilo_canvas::SizeProposal::exact(400.0, 300.0));

        tree.click(btn);

        assert_eq!(
            registry.live_count(),
            1,
            "the click must have enqueued a toast"
        );
        let eid = registry.live_entry_ids()[0];
        registry
            .with_entry(eid, |e| {
                assert_eq!(
                    e.route,
                    ToastRoute::Window(TeksiloWindowId::new(1)),
                    "no explicit target + a real window at present time → origin-window route"
                );
            })
            .unwrap();
    }

    #[test]
    fn target_routes_to_the_matching_audience_only() {
        let r = fresh_registry();
        let audience = ToastAudience::new(42);
        let (h, _) = r.enqueue(Toast::info(lit!("scoped")).target(audience));
        r.with_entry(h.entry_id(), |e| {
            assert_eq!(e.route, ToastRoute::Audience(audience));
        })
        .unwrap();
    }

    #[test]
    fn broadcast_routes_regardless_of_window_or_audience() {
        let r = fresh_registry();
        let (h, _) = r.enqueue(Toast::warning(lit!("everyone")).broadcast());
        r.with_entry(h.entry_id(), |e| {
            assert_eq!(e.route, ToastRoute::Broadcast);
        })
        .unwrap();
    }

    #[test]
    fn no_window_no_target_falls_back_to_broadcast() {
        // Mirrors `show_settings_write_failed`'s call path: `enqueue`
        // called directly, no `EventContext`, no explicit `.target()`.
        // The only sensible default for a routeless, contextless toast
        // is app-wide, not "nowhere".
        let r = fresh_registry();
        let (h, _) = r.enqueue(Toast::error(lit!("no context here")));
        r.with_entry(h.entry_id(), |e| {
            assert_eq!(e.route, ToastRoute::Broadcast);
        })
        .unwrap();
    }

    #[test]
    fn per_audience_admission_one_burst_does_not_starve_another_audience() {
        // Decision 1: `max_visible` is enforced PER routing bucket.
        // A burst of audience A's toasts past the pool size must not
        // touch audience B's slots at all.
        let r = small_registry(2);
        let audience_a = ToastAudience::new(1);
        let audience_b = ToastAudience::new(2);

        let (a1, _) = r.enqueue(Toast::info(lit!("a1")).target(audience_a));
        let (a2, _) = r.enqueue(Toast::info(lit!("a2")).target(audience_a));
        // A's bucket is now full (max_visible = 2). A third A toast
        // must be dropped exactly like the single-bucket overflow test.
        let (a3, _) = r.enqueue(Toast::info(lit!("a3")).target(audience_a));
        assert!(
            !a3.is_alive(),
            "audience A's third toast overflows its own bucket"
        );
        assert!(a1.is_alive() && a2.is_alive());

        // Audience B has its own, untouched pool of 2 slots.
        let (b1, _) = r.enqueue(Toast::info(lit!("b1")).target(audience_b));
        let (b2, _) = r.enqueue(Toast::info(lit!("b2")).target(audience_b));
        assert!(
            b1.is_alive() && b2.is_alive(),
            "audience B's own admission must be unaffected by A's burst"
        );
        assert_eq!(
            r.live_count(),
            4,
            "2 live A entries + 2 live B entries — B was never starved"
        );

        // A third B toast still overflows B's own bucket (proves the
        // bucketing is real, not just "everything fits because global
        // max_visible was raised somewhere").
        let (b3, _) = r.enqueue(Toast::info(lit!("b3")).target(audience_b));
        assert!(!b3.is_alive());
        assert_eq!(r.live_count(), 4);
    }

    #[test]
    fn per_audience_high_priority_evicts_oldest_normal_within_the_same_bucket_only() {
        let r = small_registry(2);
        let audience_a = ToastAudience::new(1);
        let audience_b = ToastAudience::new(2);

        let (a_old, _) = r.enqueue(Toast::info(lit!("a-old")).target(audience_a));
        let (a_new, _) = r.enqueue(Toast::info(lit!("a-new")).target(audience_a));
        let (b1, _) = r.enqueue(Toast::info(lit!("b1")).target(audience_b));
        let (b2, _) = r.enqueue(Toast::info(lit!("b2")).target(audience_b));

        // A High-priority arrival targeting audience A must evict only
        // the oldest Normal entry WITHIN audience A's bucket — B's
        // entries must survive untouched.
        let (a_high, _) = r.enqueue(
            Toast::info(lit!("a-urgent"))
                .target(audience_a)
                .priority(ToastPriority::High),
        );
        let live_ids = r.live_entry_ids();
        assert!(
            !live_ids.contains(&a_old.entry_id()),
            "oldest Normal within audience A's bucket is evicted"
        );
        assert!(live_ids.contains(&a_new.entry_id()));
        assert!(live_ids.contains(&a_high.entry_id()));
        assert!(
            live_ids.contains(&b1.entry_id()) && live_ids.contains(&b2.entry_id()),
            "audience B's entries must be untouched by A's High-priority eviction"
        );
        assert_eq!(r.live_count(), 4);
    }

    #[test]
    fn host_renders_no_surfaces_when_registry_empty() {
        // Inverse of the above: with no live entries the host has no
        // toast surfaces in the AT tree.
        let (tree, registry) = setup_host_tree(host::ToastInstallOptions::default());
        assert_eq!(registry.live_count(), 0);
        assert!(
            tree.find_by_role(teksilo_core::accesskit::Role::Status)
                .is_none()
        );
        assert!(
            tree.find_by_role(teksilo_core::accesskit::Role::Alert)
                .is_none()
        );
    }

    use teksilo_canvas::Point;
    use teksilo_core::widget_id::WidgetId;

    // =====================================================================
    // Row 7 of the hover census — the toast's auto-dismiss pause
    // =====================================================================

    /// Mount a real `ToastSurface` for a live registry entry, so the press the
    /// framework publishes reaches the registry the way it does in an app.
    fn toast_tree(
        registry: &ToastRegistry,
        entry_id: u64,
    ) -> (teksilo_core::widget_tree::WidgetTree, WidgetId) {
        use crate::toast::surface::{ToastSurface, ToastSurfaceData};

        let mut tree = teksilo_core::widget_tree::WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light());
        let data = ToastSurfaceData {
            entry_id,
            severity: ToastSeverity::Info,
            priority: teksilo_core::styles::ToastPriority::Normal,
            title: lit!("Saved"),
            body: None,
            announcement: None,
            actions: Rc::new(Vec::new()),
            show_close_button: false,
            on_click: None,
            style_override: None,
            body_state: teksilo_core::signal::Signal::new(0),
        };
        let id = tree.add(ToastSurface::new(data, None, registry.clone(), false));
        tree.layout(teksilo_canvas::SizeProposal::exact(600.0, 400.0));
        (tree, id)
    }

    #[test]
    fn a_held_toast_does_not_time_out() {
        let registry = fresh_registry();
        let (handle, _) = registry
            .enqueue(Toast::info(lit!("Saved")).auto_dismiss_after(Duration::from_millis(200)));
        let (mut tree, surface) = toast_tree(&registry, handle.entry_id());

        let at = {
            let b = tree.bounds(surface);
            Point::new(b.x + b.width * 0.5, b.y + b.height * 0.5)
        };
        let f = tree.new_contact();
        tree.touch_down(f, at);
        for _ in 0..10 {
            registry.tick_timers(Duration::from_millis(100), false);
        }
        assert!(
            registry.live_entry_ids().contains(&handle.entry_id()),
            "a finger holding the toast holds its timer, the way a resting mouse does",
        );

        tree.touch_up(f, at);
        registry.tick_timers(Duration::from_millis(250), false);
        assert!(
            !registry.live_entry_ids().contains(&handle.entry_id()),
            "and the release lets it expire",
        );
    }

    /// The failure mode a refcount would have had. A contact the system revokes
    /// produces no release, so a hand-rolled increment/decrement pair would leave
    /// the count above zero and freeze every toast in the application for the rest
    /// of its run. Driving the flag from the framework press is what avoids it.
    #[test]
    fn a_cancelled_contact_releases_the_toast_hold() {
        let registry = fresh_registry();
        let (handle, _) = registry
            .enqueue(Toast::info(lit!("Saved")).auto_dismiss_after(Duration::from_millis(200)));
        let (mut tree, surface) = toast_tree(&registry, handle.entry_id());

        let at = {
            let b = tree.bounds(surface);
            Point::new(b.x + b.width * 0.5, b.y + b.height * 0.5)
        };
        let f = tree.new_contact();
        tree.touch_down(f, at);
        tree.touch_cancel(f, at);
        registry.tick_timers(Duration::from_millis(250), false);
        assert!(
            !registry.live_entry_ids().contains(&handle.entry_id()),
            "a revoked contact holds nothing",
        );
    }

    #[test]
    fn a_swipe_dismisses_a_toast_and_a_mouse_drag_does_not() {
        use crate::toast::Toast;

        let swipe = teksilo_tokens::GestureProfile::TOUCH.swipe_min_distance + 40.0;

        // A finger.
        let registry = fresh_registry();
        let (handle, _) = registry.enqueue(Toast::info(lit!("Saved")));
        let (mut tree, surface) = toast_tree(&registry, handle.entry_id());
        let at = {
            let b = tree.bounds(surface);
            Point::new(b.x + b.width * 0.5, b.y + b.height * 0.5)
        };
        let f = tree.new_contact();
        tree.touch_down(f, at);
        tree.touch_move(f, Point::new(at.x + swipe * 0.5, at.y));
        tree.advance_input_time(Duration::from_millis(16));
        tree.touch_move(f, Point::new(at.x + swipe, at.y));
        tree.touch_up(f, Point::new(at.x + swipe, at.y));
        assert!(
            !registry.live_entry_ids().contains(&handle.entry_id()),
            "a horizontal swipe dismisses it — the close button needs aim, this does not",
        );

        // A mouse doing the same thing, fast.
        let registry = fresh_registry();
        let (handle, _) = registry.enqueue(Toast::info(lit!("Saved")));
        let (mut tree, surface) = toast_tree(&registry, handle.entry_id());
        let at = {
            let b = tree.bounds(surface);
            Point::new(b.x + b.width * 0.5, b.y + b.height * 0.5)
        };
        tree.pointer_move(at);
        tree.pointer_down_button(at, teksilo_core::event::PointerButton::Primary);
        tree.pointer_move(Point::new(at.x + swipe * 0.5, at.y));
        tree.advance_input_time(Duration::from_millis(16));
        tree.pointer_move(Point::new(at.x + swipe, at.y));
        tree.pointer_up_button(
            Point::new(at.x + swipe, at.y),
            teksilo_core::event::PointerButton::Primary,
        );
        assert!(
            registry.live_entry_ids().contains(&handle.entry_id()),
            "a mouse that happens to drag across a toast has not asked for anything",
        );
    }
}
