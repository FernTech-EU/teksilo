// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The modal surface: the panel chrome that wraps a modal's content
//! ([`ModalContainer`]) and the full-viewport dimming layer behind it
//! ([`ModalScrim`]).
//!
//! Both are re-exported from the `dialog` module, where they are documented
//! beside `Dialog`, and from the crate root. They live here, apart from the
//! dialog widgets, because the application layer presents a modal with them
//! and needs nothing else from the dialog module.

use std::cell::Cell;
use std::rc::Rc;

use teksilo_canvas::{Rect, Size, SizeProposal};
use teksilo_core::accessibility::AccessNodeBuilder;
use teksilo_core::build_context::BuildContext;
#[cfg(doc)]
use teksilo_core::modal::ModalCloseBehavior;
use teksilo_core::overlay::OverlayId;
use teksilo_core::styles::{DialogStyleConfig, SharedDialogStyle};
use teksilo_core::widget::{LayoutContext, Widget, WidgetPlacement};
use teksilo_core::widget_builder::HandlerSet;
use teksilo_core::widget_id::WidgetId;
use teksilo_i18n::LocalizedString;

/// Rounded panel chrome that wraps a modal dialog's content widget.
///
/// All visual dimensions (padding, corner radius, min-width, shadow) are owned
/// by the active [`DialogStyle`](teksilo_core::styles::DialogStyle); per-instance
/// overrides are available via [`Self::padding`] and [`Self::min_width`].
pub struct ModalContainer {
    content_id: Option<WidgetId>,
    pending_content: Option<Box<dyn Widget>>,
    padding_override: Option<f32>,
    min_width_override: Option<f32>,
    /// Explicit accessible title for the dialog. Set via `.title(...)`
    /// — typically the same string the inner `DialogContent` uses as
    /// its visual title. When `None`, `accessibility()` falls back to
    /// the generic i18n `a11y_dialog_name` string so there's always
    /// a non-empty name for screen readers.
    /// AT name for the `Role::Dialog` node. Kept as a `LocalizedString`
    /// (not eagerly resolved) so an explicit `.title(tr!(...))` follows a
    /// live locale switch — `accessibility()` re-resolves on the AT
    /// re-walk. The content-derived hint path is wrapped as a literal
    /// (the core `accessible_title_hint` trait returns a plain `String`,
    /// since core can't name `LocalizedString`); dialogs rebuild on show
    /// so the hint is still current-locale at present time.
    title: Option<LocalizedString>,
    /// Per-call override for the modal panel chrome. Replaces the
    /// theme-wide `style_slots.dialog` and the IntUI default
    /// `RecipeDialogStyle` for just this container.
    style_override: Option<SharedDialogStyle>,
    /// Build state — the `DialogStyle::make_panel` root.
    root_child_id: Option<WidgetId>,
    /// True once the container has been wired to the title its content
    /// paints. It must then set no name of its own: the consumer prefers a
    /// node's own label over its `labelled_by` targets, so doing both would
    /// silently drop the relation.
    named_by_content: bool,
    /// True when the content's own node is already a `Role::Dialog` or
    /// `Role::AlertDialog` (a `MessageBox`, a `CommandPalette`). The
    /// container then publishes no dialog of its own, see `accessibility`.
    content_is_dialog: bool,
}

impl ModalContainer {
    /// Wrap `content` inside a modal panel with default chrome.
    pub fn new(content: impl Widget + 'static) -> Self {
        Self::boxed(Box::new(content))
    }

    // Used by teksilo-widgets.
    #[doc(hidden)]
    pub fn boxed(content: Box<dyn Widget>) -> Self {
        Self {
            content_id: None,
            pending_content: Some(content),
            padding_override: None,
            min_width_override: None,
            title: None,
            style_override: None,
            root_child_id: None,
            named_by_content: false,
            content_is_dialog: false,
        }
    }

    /// Override the content padding (logical pixels) from the theme default.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding_override = Some(padding.max(0.0));
        self
    }

    /// Override the minimum panel width (logical pixels) from the theme default.
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width_override = Some(min_width.max(0.0));
        self
    }

    /// Per-call style override for the modal panel chrome. Replaces the
    /// theme-wide default `DialogStyle` for just this container.
    pub fn style(mut self, style: impl teksilo_core::styles::DialogStyle) -> Self {
        self.style_override = Some(Rc::new(style));
        self
    }

    /// Accessible title for the dialog, announced as the dialog's name
    /// when the content paints no title of its own. Content that does —
    /// e.g. `DialogContent::title` — names the dialog by pointing at that
    /// label and wins over this string, so the two should match. Content
    /// that is itself a dialog names itself, and the container then
    /// publishes no node for this title to name.
    pub fn title(mut self, title: impl Into<LocalizedString>) -> Self {
        let ls: LocalizedString = title.into();
        self.title = Some(ls);
        self
    }
}

impl std::fmt::Debug for ModalContainer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModalContainer")
            .field("padding_override", &self.padding_override)
            .field("min_width_override", &self.min_width_override)
            .finish()
    }
}

impl Widget for ModalContainer {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        if let Some(content) = self.pending_content.take() {
            // Read the content's own role the way the overlay manager does
            // when it decides what a host surface is: a content widget that
            // is already a dialog names, describes and announces itself.
            let mut probe = AccessNodeBuilder::new();
            content.accessibility(&mut probe);
            self.content_is_dialog = matches!(
                probe.role(),
                teksilo_core::accesskit::Role::Dialog | teksilo_core::accesskit::Role::AlertDialog
            );
            // If the caller didn't set an explicit `.title(...)`,
            // ask the content widget for a suggested title — e.g.
            // `DialogContent::accessible_title_hint` returns its
            // own visible title. This lets dialogs announce their
            // real name without forcing callers to duplicate the
            // string at both the content and the container level.
            if self.title.is_none()
                && !self.content_is_dialog
                && let Some(hint) = content.accessible_title_hint()
            {
                // The core `accessible_title_hint` trait can only return a
                // plain `String`, so wrap it as a literal. Resolved fresh
                // at present time (dialogs rebuild on show).
                self.title = Some(LocalizedString::literal(hint));
            }
            let content_id = ctx.add_boxed(content);
            self.content_id = Some(content_id);
            // Name the dialog by pointing at the title it already paints,
            // rather than by a second copy of the string. `build()` runs
            // eagerly on insertion, so the content's title node exists by
            // now; an explicit `.title(..)` on the container yields to it,
            // because the visible title is what a reader will find when
            // they go looking for the name they heard.
            if !self.content_is_dialog
                && let Some(title_id) = ctx.accessible_title_node(content_id)
            {
                let self_id = ctx.self_id();
                ctx.access_labelled_by(self_id, title_id);
                self.named_by_content = true;
            }
        }

        // The panel chrome (rounded surface + border + content
        // padding) is owned by the active `DialogStyle`; the modal
        // mounting / dismissal pipeline stays on this widget.
        let content_id = self
            .content_id
            .expect("ModalContainer requires content — none was set");
        let style: SharedDialogStyle = self
            .style_override
            .clone()
            .or_else(|| ctx.theme().style_slots.dialog.clone())
            .unwrap_or_else(|| {
                Rc::new(crate::styles::RecipeDialogStyle::for_tokens(
                    &ctx.theme().input,
                ))
            });
        let cfg = DialogStyleConfig {
            content: content_id,
            has_scrim: true,
            padding_override: self.padding_override,
            min_width_override: self.min_width_override,
        };
        let root_id = style.make_panel(&cfg, ctx);
        self.root_child_id = Some(root_id);
        vec![root_id]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        self.root_child_id
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(240.0, 120.0))
            .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        if self.content_is_dialog {
            // The content is the dialog: a `MessageBox` is a modal, named
            // and described `AlertDialog`, a `CommandPalette` a modal, named
            // `Dialog`. A second dialog around it, named by the same title,
            // put two dialogs on every path from a control inside to the
            // window, and Orca speaks each named ancestor a focus change
            // enters (speech_generator.py `_generateAncestors`; a dialog and
            // an alert are never layout-only to it, script_utilities.py
            // `isLayoutOnly` and `_topLevelRoles`), so the title was heard
            // twice. A bare `GenericContainer` is dropped by every adapter
            // with the content kept. A modal is a host surface by its
            // placement, not by this role (`overlay_is_host_surface`).
            builder.set_role(teksilo_core::accesskit::Role::GenericContainer);
            return;
        }
        builder.set_role(teksilo_core::accesskit::Role::Dialog);
        // A container named through a relation must not also set a name:
        // the consumer prefers the node's own label, so setting both would
        // silently drop the relation and announce a stale copy.
        if !self.named_by_content {
            let name = self
                .title
                .as_ref()
                .map(|t| t.resolve_now())
                .unwrap_or_else(|| teksilo_i18n::tr_widget!(a11y_dialog_name()).resolve_now());
            builder.set_name(name);
        }
        // ModalContainer is always modal — it's the one path that goes
        // through `ModalRequest` / `ModalPresentation`. A dialog that
        // doesn't block outside interaction would use `Popover` instead.
        builder.set_modal();
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root_child_id.into_iter().collect()
    }
}

/// Full-viewport dimming scrim painted behind a [`ModalContainer`].
///
/// Mounted by the modal-presentation pipeline (teksilo-app) as a separate
/// `OverlayPlacement::FullViewport` overlay pushed BEFORE the centered
/// modal overlay so it z-orders below the panel. The chrome itself is
/// delegated to the active `DialogStyle::make_scrim`; clicking the
/// scrim dismisses the linked modal when the modal's
/// [`ModalCloseBehavior`] permits click-outside dismissal.
///
/// The dismissal cascade is wired via
/// `OverlayManager::set_parent_overlay` AFTER both overlays are
/// pushed — the scrim's `parent_overlay` is set to the modal's id, so
/// any dismiss of the modal cascades through `dismiss_immediate` and
/// also dismisses the scrim. The scrim's own `dismiss` behavior is
/// `Manual` — it never dismisses itself directly.
pub struct ModalScrim {
    style_override: Option<SharedDialogStyle>,
    /// Filled in by the framework AFTER the modal overlay is pushed
    /// — the scrim is mounted FIRST (so it z-orders below the modal),
    /// so the modal's `OverlayId` isn't yet known at build time. The
    /// scrim's on-tap closure reads through this `Cell` at click time
    /// rather than capturing a value that doesn't exist yet.
    dismiss_target: Rc<Cell<Option<OverlayId>>>,
    /// Whether clicking the scrim should dismiss `dismiss_target`.
    /// Reflects the modal's [`ModalCloseBehavior`]: `true` for
    /// `ClickOutside` and `EscapeOrClickOutside`; `false` for
    /// `EscapeKey` and `Manual` (clicks on the dim are absorbed but
    /// do not dismiss).
    click_to_dismiss: bool,
    root_child_id: Option<WidgetId>,
}

impl ModalScrim {
    /// Build a new scrim; wire it with [`Self::dismiss_target`] and
    /// [`Self::click_to_dismiss`] after construction.
    pub fn new() -> Self {
        Self {
            style_override: None,
            dismiss_target: Rc::new(Cell::new(None)),
            click_to_dismiss: false,
            root_child_id: None,
        }
    }

    /// Per-call style override for the scrim chrome. Replaces the
    /// theme-wide default `DialogStyle` for just this scrim.
    pub fn style(mut self, style: impl teksilo_core::styles::DialogStyle) -> Self {
        self.style_override = Some(Rc::new(style));
        self
    }

    /// Handle to the modal-overlay id the scrim dismisses on click.
    /// The framework fills this AFTER the modal is pushed (see the
    /// in-tree modal pipeline in `teksilo-app`).
    pub fn dismiss_target(mut self, target: Rc<Cell<Option<OverlayId>>>) -> Self {
        self.dismiss_target = target;
        self
    }

    /// Enable click-to-dismiss on the scrim. Should mirror whether the
    /// modal's [`ModalCloseBehavior`] permits click-outside dismissal.
    pub fn click_to_dismiss(mut self, enabled: bool) -> Self {
        self.click_to_dismiss = enabled;
        self
    }
}

impl Default for ModalScrim {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for ModalScrim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModalScrim")
            .field("click_to_dismiss", &self.click_to_dismiss)
            .finish()
    }
}

impl Widget for ModalScrim {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let style: SharedDialogStyle = self
            .style_override
            .clone()
            .or_else(|| ctx.theme().style_slots.dialog.clone())
            .unwrap_or_else(|| {
                Rc::new(crate::styles::RecipeDialogStyle::for_tokens(
                    &ctx.theme().input,
                ))
            });
        let chrome_id = style.make_scrim(ctx);

        // A scrim is never re-attributed to and never widens. The size formula
        // already excludes a full-viewport node from the slop pass by
        // arithmetic, but a scrim's whole contract is that it receives exactly
        // the presses that land on it — saying so outright means the guarantee
        // does not quietly depend on how large the scrim happens to be.
        let mut handlers = HandlerSet::new().no_hit_slop();
        if self.click_to_dismiss {
            let target = self.dismiss_target.clone();
            handlers = handlers.on_tap(move |_event, ctx| {
                if let Some(modal_id) = target.get() {
                    ctx.dismiss_overlay(modal_id);
                }
            });
        }
        ctx.apply_self_handlers(handlers);

        self.root_child_id = Some(chrome_id);
        vec![chrome_id]
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        // The scrim's actual size is determined by
        // `OverlayPlacement::FullViewport` in `position_overlays`,
        // which overrides the intrinsic size to the full viewport. We
        // still report the child's wanted size so the proposal flows
        // correctly when the framework probes the intrinsic size.
        self.root_child_id
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = teksilo_canvas::Point::new(bounds.x, bounds.y);
            child.size = Size::new(bounds.width, bounds.height);
        }
    }

    fn accessibility(&self, builder: &mut AccessNodeBuilder) {
        // Hidden from the AT: the modal panel above carries the
        // `Role::Dialog` node with the accessible name.
        builder.set_hidden();
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root_child_id.into_iter().collect()
    }
}

/// The label of a modal's OK button, "OK". The message box, the input dialog
/// and the calendar dialog name their OK buttons with it, because this crate
/// owns the message.
// Used by teksilo-widgets and teksilo-widgets-pickers.
#[doc(hidden)]
pub fn ok_label() -> LocalizedString {
    teksilo_i18n::tr_widget!(messagebox_btn_ok())
}

/// The label of a modal's Cancel button, "Cancel". The message box, the input
/// dialog and the calendar dialog name their Cancel buttons with it, because
/// this crate owns the message.
// Used by teksilo-widgets and teksilo-widgets-pickers.
#[doc(hidden)]
pub fn cancel_label() -> LocalizedString {
    teksilo_i18n::tr_widget!(messagebox_btn_cancel())
}
