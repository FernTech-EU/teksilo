// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! What an adapter makes of an item, asked through `accesskit_consumer`
//! as the adapters ask it, and an assistive `Focus` on it.

use teksilo_core::accesskit::{Action, NodeId};
use teksilo_core::widget_tree::WidgetTree;

/// Whether `item` reads as focusable to a platform adapter
/// (`Node::is_focusable`, which UIA's `IsKeyboardFocusable` reports),
/// asserting it is not the focus itself: the focus always reads as
/// focusable, whatever it advertises.
#[track_caller]
pub fn reads_as_focusable(tree: &mut WidgetTree, item: NodeId) -> bool {
    let consumer = accesskit_consumer::Tree::new(tree.sync_accessibility(), true);
    let state = consumer.state();
    let mut stack = vec![state.root()];
    while let Some(node) = stack.pop() {
        if node.locate().0 == item {
            assert!(
                !node.is_focused_in_tree(),
                "the item is the tree's focus, so it reads as focusable \
                 whatever it advertises"
            );
            return node.is_focusable(&accesskit_consumer::common_filter);
        }
        stack.extend(node.children());
    }
    panic!("{item:?} is not in the accessibility tree");
}

/// The node the platform reads as focused: the focus's active descendant,
/// or the focus itself.
pub fn platform_focus(tree: &mut WidgetTree) -> Option<NodeId> {
    let update = tree.sync_accessibility();
    let focus = update.focus;
    update
        .nodes
        .iter()
        .find(|(id, _)| *id == focus)
        .map(|(_, node)| node.active_descendant().unwrap_or(focus))
}

/// Dispatch an assistive `Focus` on `item`, as a platform adapter does,
/// and report whether something took it.
pub fn assistive_focus(tree: &mut WidgetTree, item: NodeId) -> bool {
    tree.dispatch_access_action(
        item,
        Action::Focus,
        None,
        &mut teksilo_core::window::NoopWindowOps,
    )
}
