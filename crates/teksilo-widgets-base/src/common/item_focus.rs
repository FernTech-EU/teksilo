// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! An assistive `Focus` on an item a widget points at through its
//! `active_descendant`.
//!
//! A data view keeps keyboard focus on itself and names its current row or
//! cell to a screen reader as its active descendant. The item must still say
//! it can take focus: `accesskit_consumer` answers UIA's
//! `IsKeyboardFocusable` from the node's own `Action::Focus` alone, so an item
//! that did not advertise it read "not focusable" while it had the focus, and
//! a client that asks for focus on it had nothing to ask. Advertised, the
//! action has to do what the keyboard does: move the widget's cursor to the
//! item and give the widget keyboard focus. The router offers an assistive
//! `Focus` on a node that is not focusable itself to the widgets on its path
//! first, so the owner's handler, installed with [`on_item_focus`], is where
//! it lands.

use teksilo_core::accessibility::node_id_to_widget_id_maybe;
use teksilo_core::accesskit::{Action, ActionData, NodeId};
use teksilo_core::event::EventResponse;
use teksilo_core::widget::EventContext;
use teksilo_core::widget_id::WidgetId;

/// An `on_access_action_request` handler for `owner`, the widget that keeps
/// focus and points at its items.
///
/// `move_to` is given the item's widget id and moves the owner's cursor there,
/// returning `false` for a node that is not one of its items. The handler then
/// asks for keyboard focus on `owner`. Every other action is ignored, so it
/// passes on.
// Used by teksilo-widgets.
#[doc(hidden)]
pub fn on_item_focus(
    owner: WidgetId,
    mut move_to: impl FnMut(WidgetId, &mut EventContext) -> bool + 'static,
) -> impl FnMut(Action, NodeId, Option<ActionData>, &mut EventContext) -> EventResponse + 'static {
    move |action, node, _data, ctx| {
        if action != Action::Focus {
            return EventResponse::Ignored;
        }
        let Some(item) = node_id_to_widget_id_maybe(node) else {
            return EventResponse::Ignored;
        };
        if item == owner || !move_to(item, ctx) {
            return EventResponse::Ignored;
        }
        ctx.request_focus(owner);
        EventResponse::Handled
    }
}
