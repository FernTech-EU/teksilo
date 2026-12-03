// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! What a screen reader can reach inside a wrapper, walked the way an
//! adapter walks.
//!
//! The AT-SPI, UIA and macOS adapters all build the tree they expose through
//! `accesskit_consumer::common_filter`, and that filter reads a hidden node as
//! `ExcludeSubtree`: the node goes, and so does everything under it, because
//! `NodeRef::is_hidden` is inherited from every ancestor (accesskit_consumer
//! 0.39 `filters.rs:22-24`, `node.rs:457-459`). Only the focused node escapes,
//! since the filter includes it before it looks at the flag. A wrapper that
//! meant "I am only chrome" and said so with `set_hidden()` therefore took its
//! content with it, and a reader could reach whichever control held focus and
//! nothing around it: not the rest of a dialog, not a card's body, not the
//! items of an open menu.
//!
//! The node that says "only chrome" is a `Role::GenericContainer` carrying
//! nothing else. The framework's presentational pass drops it from the update
//! and promotes its children, and if something keeps it there (an override, a
//! relation pointing at it) the filter still reads it as `ExcludeNode`, which
//! drops the node and keeps its children.
//!
//! Every test here mounts named content inside one wrapper, focuses nothing
//! unless it says so, and walks `filtered_children(common_filter)` down from
//! the window. That is the walk behind Orca's flat review (its
//! `getOnScreenObjects` gathers AT-SPI children, which atspi_common lists
//! through the filter, node.rs:84), and the children the Windows adapter
//! hands UIA navigation (accesskit_windows node.rs:1076-1083); what NVDA's
//! object navigation does with those is not observed here. The raw
//! `TreeUpdate` is not enough to see this: a hidden subtree is still in it,
//! node for node.
//!
//! Reaching content has a second edge, which the `heard` tests hold. A
//! node's politeness is inherited by every descendant that sets none
//! (accesskit_consumer 0.39 `node.rs:906-910`), and all three adapters
//! announce each named node that enters the filtered tree, or is renamed
//! there, with a politeness other than off. So a live region that was
//! announced by its name alone while a hidden wrapper kept its content out
//! is announced once for every named node in that content as soon as the
//! wrapper lets it through. Each live region in this crate that speaks by
//! its name gives its content `Live::Off`, and the one-dialog tests hold the
//! other thing a revealed dialog brought in: a dialog inside a dialog.

#![cfg(test)]

use accesskit_consumer::{NodeRef, Tree, common_filter};
use teksilo_canvas::SizeProposal;
use teksilo_core::accessibility::widget_id_to_node_id;
use teksilo_core::accesskit::{NodeId, Role, TreeUpdate};
use teksilo_core::widget_id::WidgetId;
use teksilo_core::widget_tree::WidgetTree;
use teksilo_i18n::lit;

use crate::button::Button;
use crate::primitives::{HStack, TextWidget, VStack};

/// One node the filtered walk visited: its role, and the name an adapter
/// announces for it (a `Role::Label` carries its text in `value`).
#[derive(Debug, Clone, PartialEq)]
struct Reached {
    role: Role,
    name: Option<String>,
    /// Whether an adapter announces the node when it enters the tree.
    live: teksilo_core::accesskit::Live,
}

fn spoken(node: &NodeRef<'_>) -> Option<String> {
    let text = if node.role() == Role::Label {
        node.value()
    } else {
        node.label()
    }?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn walk(node: NodeRef<'_>, out: &mut Vec<Reached>) {
    for child in node.filtered_children(&common_filter) {
        out.push(Reached {
            role: child.role(),
            name: spoken(&child),
            live: child.live(),
        });
        walk(child, out);
    }
}

/// Every node an adapter reaches from the window, in reading order.
fn reached(update: &TreeUpdate) -> Vec<Reached> {
    let tree = Tree::new(update.clone(), false);
    let mut out = Vec::new();
    walk(tree.state().root(), &mut out);
    out
}

/// `target`, if the filtered walk down from `node` reaches it.
fn find<'a>(node: NodeRef<'a>, target: NodeId) -> Option<NodeRef<'a>> {
    if node.locate().0 == target {
        return Some(node);
    }
    node.filtered_children(&common_filter)
        .find_map(|child| find(child, target))
}

/// Every node an adapter reaches below `widget`'s node, which the walk
/// itself has to reach first.
#[track_caller]
fn reached_below(update: &TreeUpdate, widget: WidgetId) -> Vec<Reached> {
    let tree = Tree::new(update.clone(), false);
    let Some(node) = find(tree.state().root(), widget_id_to_node_id(widget)) else {
        panic!("the filtered walk never reaches {widget:?}, so nothing under it can be tested");
    };
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

#[track_caller]
fn assert_reaches(what: &str, reached: &[Reached], role: Role, name: &str) {
    assert!(
        reached
            .iter()
            .any(|r| r.role == role && r.name.as_deref() == Some(name)),
        "{what}: a screen reader cannot reach the {role:?} \"{name}\"; the filtered walk \
         reaches only {reached:?}"
    );
}

fn themed_tree() -> WidgetTree {
    WidgetTree::new().with_theme(teksilo_core::presets::intui::light())
}

fn laid_out(tree: &mut WidgetTree) -> TreeUpdate {
    tree.layout(SizeProposal::exact(800.0, 600.0));
    tree.sync_accessibility()
}

/// A label and a button, the two things every wrapper below has to let
/// through: something to read and something to press.
fn content() -> VStack {
    VStack::new()
        .child(TextWidget::new(lit!("Inner text")))
        .child(Button::new(lit!("Inner action")))
}

#[track_caller]
fn assert_content_reachable(what: &str, reached: &[Reached]) {
    assert_reaches(what, reached, Role::Label, "Inner text");
    assert_reaches(what, reached, Role::Button, "Inner action");
}

// ── Dialogs ─────────────────────────────────────────────────────────────

mod dialogs {
    use super::*;
    use crate::dialog::{DialogContent, ModalContainer};

    fn confirmation() -> DialogContent {
        DialogContent::new()
            .title(lit!("Delete file?"))
            .supporting_text(lit!("It cannot be recovered."))
            .body(content())
            .footer(
                HStack::new()
                    .child(Button::new(lit!("Cancel")))
                    .child(Button::new(lit!("Delete"))),
            )
    }

    #[test]
    fn everything_in_a_dialog_is_reachable_inside_the_dialog() {
        // The dialog's own node is the one a reader is told they are in, so
        // the content has to be under it, not merely somewhere in the window.
        let mut tree = themed_tree();
        let dialog = tree.add(ModalContainer::new(confirmation()));
        let update = laid_out(&mut tree);
        let inside = reached_below(&update, dialog);

        let what = "a ModalContainer on the default DialogStyle";
        assert_reaches(what, &inside, Role::Label, "Delete file?");
        assert_reaches(what, &inside, Role::Label, "It cannot be recovered.");
        assert_content_reachable(what, &inside);
        assert_reaches(what, &inside, Role::Button, "Cancel");
        assert_reaches(what, &inside, Role::Button, "Delete");
    }

    #[test]
    fn focus_on_one_control_leaves_the_rest_of_the_dialog_reachable() {
        // How a dialog is actually met: focus lands on one control, and the
        // reader walks from there to find out what it is being asked. An
        // adapter still reports a focused node inside a hidden subtree, since
        // the filter includes it before it looks at the flag, which is how a
        // dialog could be answered with Tab and Enter while reading as empty
        // to anything that looked around. It is not even among the dialog's
        // children: the walk down skips the hidden subtree whole.
        let mut tree = themed_tree();
        let dialog = tree.add(ModalContainer::new(
            DialogContent::new()
                .title(lit!("Delete file?"))
                .supporting_text(lit!("It cannot be recovered."))
                .footer(Button::new(lit!("Cancel"))),
        ));
        tree.layout(SizeProposal::exact(800.0, 600.0));
        // The only button in this dialog.
        let Some(cancel) = tree.find_by_role(Role::Button) else {
            panic!("the footer button was never built");
        };
        tree.focus(cancel);
        let update = laid_out(&mut tree);
        assert_eq!(
            update.focus,
            widget_id_to_node_id(cancel),
            "the test has to hold focus on the button it says it does"
        );
        let inside = reached_below(&update, dialog);

        let what = "a dialog with focus on its Cancel button";
        assert_reaches(what, &inside, Role::Button, "Cancel");
        assert_reaches(what, &inside, Role::Label, "Delete file?");
        assert_reaches(what, &inside, Role::Label, "It cannot be recovered.");
    }
}

/// Mounts content inside whatever `wrap` builds around it, the way a widget
/// mounts the body its style makes. For the style surfaces whose widget is
/// private or needs a presentation pipeline to show.
struct Wrapped {
    content: Option<Box<dyn teksilo_core::widget::Widget>>,
    wrap: Box<dyn Fn(&mut teksilo_core::build_context::BuildContext, WidgetId) -> WidgetId>,
    root: Option<WidgetId>,
}

impl Wrapped {
    fn new(
        content: impl teksilo_core::widget::Widget + 'static,
        wrap: impl Fn(&mut teksilo_core::build_context::BuildContext, WidgetId) -> WidgetId + 'static,
    ) -> Self {
        Self {
            content: Some(Box::new(content)),
            wrap: Box::new(wrap),
            root: None,
        }
    }
}

impl std::fmt::Debug for Wrapped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wrapped").finish_non_exhaustive()
    }
}

impl teksilo_core::widget::Widget for Wrapped {
    fn build(&mut self, ctx: &mut teksilo_core::build_context::BuildContext) -> Vec<WidgetId> {
        if let Some(content) = self.content.take() {
            let content_id = ctx.add_boxed(content);
            self.root = Some((self.wrap)(ctx, content_id));
        }
        self.root.into_iter().collect()
    }

    fn layout_response(
        &self,
        proposal: SizeProposal,
        ctx: &teksilo_core::widget::LayoutContext,
    ) -> teksilo_core::widget::LayoutResponse {
        self.root
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn place_children(
        &self,
        bounds: teksilo_canvas::Rect,
        _proposal: SizeProposal,
        children: &mut [teksilo_core::widget::WidgetPlacement],
        _ctx: &teksilo_core::widget::LayoutContext,
    ) {
        for child in children.iter_mut() {
            child.origin = bounds.origin();
            child.size = bounds.size();
        }
    }

    fn accessibility(&self, builder: &mut teksilo_core::accessibility::AccessNodeBuilder) {
        builder.set_role(Role::GenericContainer);
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root.into_iter().collect()
    }
}

// ── Surfaces: the chrome a style draws around content ───────────────────

mod surfaces {
    use super::*;
    use crate::card::Card;
    use crate::panel::Panel;
    use crate::radio_tile::RadioTile;

    #[test]
    fn a_cards_slots_are_reachable_inside_the_card() {
        // `Card` is the `Role::Group`; the frame `RecipeCardStyle` draws is
        // chrome under it, and the macOS, Fluent and Material 3 card styles
        // all delegate to that frame.
        let mut tree = themed_tree();
        let card = tree.add(
            Card::new()
                .header(TextWidget::new(lit!("Card title")))
                .content(content()),
        );
        let update = laid_out(&mut tree);
        let inside = reached_below(&update, card);
        assert_reaches("a Card", &inside, Role::Label, "Card title");
        assert_content_reachable("a Card", &inside);
    }

    #[test]
    fn a_panels_child_is_reachable_inside_the_panel() {
        let mut tree = themed_tree();
        let panel = tree.add(Panel::new().child(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("a Panel", &reached_below(&update, panel));
    }

    #[test]
    fn a_presentational_panels_child_is_reachable() {
        // `a11y_presentational` promises to drop the panel's own group and
        // keep its children, which is what a toolbar and a status bar build
        // on.
        let mut tree = themed_tree();
        tree.add(Panel::new().a11y_presentational().child(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("an a11y_presentational Panel", &reached(&update));
    }

    #[test]
    fn a_toolbars_items_are_reachable_inside_the_toolbar() {
        let mut tree = themed_tree();
        let toolbar = tree.add(crate::toolbar::Toolbar::new().child(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("a Toolbar", &reached_below(&update, toolbar));
    }

    #[test]
    fn a_status_bars_items_are_reachable_inside_the_status_bar() {
        let mut tree = themed_tree();
        let status = tree.add(crate::status_bar::StatusBar::new().child(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("a StatusBar", &reached_below(&update, status));
    }

    #[test]
    fn a_snackbars_message_and_action_are_reachable() {
        // The frame `RecipeSnackbarStyle` draws inside the snackbar's
        // `Role::Alert`, reached here without the overlay that shows it.
        use teksilo_core::styles::{SnackbarStyle, SnackbarStyleConfig};
        let mut tree = themed_tree();
        tree.add(Wrapped::new(content(), |ctx, content| {
            crate::styles::RecipeSnackbarStyle::default()
                .make_body(&SnackbarStyleConfig { content }, ctx)
        }));
        let update = laid_out(&mut tree);
        assert_content_reachable("a RecipeSnackbarStyle frame", &reached(&update));
    }

    #[test]
    fn a_radio_tiles_body_is_reachable() {
        // A tile's typed title and description are folded into its own
        // name and description and hidden one by one. A `body` is not: it
        // is documented as exposed as it is, and only the frame around it
        // stood in the way.
        let mut tree = themed_tree();
        tree.add(RadioTile::new().title(lit!("Tile")).body(content()));
        let update = laid_out(&mut tree);
        let all = reached(&update);
        assert_reaches("a RadioTile", &all, Role::RadioButton, "Tile");
        assert_content_reachable("a RadioTile body", &all);
    }
}

// ── Popovers ────────────────────────────────────────────────────────────

mod popovers {
    use super::*;
    use crate::menu_item::MenuItem;
    use crate::menu_list::MenuList;

    #[test]
    fn a_menus_items_are_reachable_inside_the_menu() {
        // The `Menu` variant of `RecipePopoverStyle` draws the panel of every
        // `MenuList`, `ComboBox` drop-down and search suggestion list. Its
        // owner carries the container role, so the surface is chrome.
        let mut tree = themed_tree();
        let menu = tree.add(
            MenuList::new()
                .item(MenuItem::new(lit!("Open")))
                .item(MenuItem::new(lit!("Save"))),
        );
        let update = laid_out(&mut tree);
        let inside = reached_below(&update, menu);
        assert_reaches("a MenuList", &inside, Role::MenuItem, "Open");
        assert_reaches("a MenuList", &inside, Role::MenuItem, "Save");
    }

    #[test]
    fn a_presentational_popover_surface_lets_its_content_through() {
        // The surface itself, as any `PopoverStyle` caller builds it.
        use crate::popover_surface::PopoverSurface;
        let mut tree = themed_tree();
        tree.add(PopoverSurface::new(
            teksilo_core::widget::PendingChild::Deferred(Box::new(content())),
            teksilo_core::overlay::OverlayPlacement::Below,
            false,
            0.0,
            String::new(),
            teksilo_canvas::EdgeInsets::ZERO,
            teksilo_tokens::SurfaceRole::Raised,
            4.0,
            true,
        ));
        let update = laid_out(&mut tree);
        assert_content_reachable("a presentational PopoverSurface", &reached(&update));
    }
}

// ── Toasts ──────────────────────────────────────────────────────────────

mod toasts {
    use super::*;
    use crate::toast::{Toast, ToastAction, ToastHost, ToastInstallOptions, ToastRegistry};
    use teksilo_core::accesskit::Live;

    #[test]
    fn a_toast_is_reachable_and_live() {
        // A toast is a live `Role::Status` (or `Alert`), and AT-SPI announces
        // a live node when it enters the filtered tree
        // (accesskit_atspi_common adapter.rs:72-77). A toast under a hidden
        // host never entered it, so it was neither announced nor reachable.
        let options = ToastInstallOptions {
            archive: None,
            ..ToastInstallOptions::default()
        };
        let registry = ToastRegistry::new(options.clone());
        registry.enqueue(Toast::info(lit!("Saved")).action(ToastAction::new(lit!("Undo"), |_| {})));
        let mut tree = themed_tree();
        tree.add(ToastHost::new(registry.clone(), options));
        let update = laid_out(&mut tree);
        let all = reached(&update);

        assert_reaches("a toast", &all, Role::Status, "Saved");
        // A toast action is drawn and exposed as a link.
        assert_reaches("a toast", &all, Role::Link, "Undo");
        assert!(
            all.iter()
                .any(|r| r.name.as_deref() == Some("Saved") && r.live == Live::Polite),
            "an information toast must reach the filtered tree as a polite live region: {all:?}"
        );
    }
}

// ── Layout primitives ───────────────────────────────────────────────────

mod primitives {
    use super::*;
    use crate::primitives::{AspectRatio, MaxSize, Switcher};
    use teksilo_core::signal::Signal;

    #[test]
    fn a_max_size_child_is_reachable() {
        let mut tree = themed_tree();
        tree.add(MaxSize::width(640.0).child(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("a MaxSize", &reached(&update));
    }

    #[test]
    fn an_aspect_ratio_child_is_reachable() {
        let mut tree = themed_tree();
        tree.add(AspectRatio::new(1.5).child(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("an AspectRatio", &reached(&update));
    }

    #[test]
    fn a_switchers_shown_page_is_reachable() {
        // The pages not shown are dormant, which is what keeps them out of
        // the tree; the shown one has to stay in it.
        let mut tree = themed_tree();
        tree.add(
            Switcher::new(Signal::new(0_usize))
                .child(content())
                .child(TextWidget::new(lit!("Other page"))),
        );
        let update = laid_out(&mut tree);
        let all = reached(&update);
        assert_content_reachable("a Switcher", &all);
        assert!(
            !all.iter().any(|r| r.name.as_deref() == Some("Other page")),
            "a page the Switcher is not showing must stay out of the tree: {all:?}"
        );
    }

    #[test]
    fn a_tab_panel_and_its_content_are_reachable() {
        // `TabWidget` shows its panels through a `Switcher`, so the selected
        // `Role::TabPanel` went with it, content and all.
        let mut tree = themed_tree();
        tree.add(
            crate::tab_widget::TabWidget::new(Signal::new(None)).tab(lit!("General"), content()),
        );
        let update = laid_out(&mut tree);
        let all = reached(&update);
        assert_reaches("a TabWidget", &all, Role::TabPanel, "General");
        assert_content_reachable("a TabWidget's panel", &all);
    }

    #[test]
    fn a_capped_menus_items_are_reachable() {
        // Past `max_visible_items` a menu wraps its rows in a `MaxSize`.
        use crate::menu_item::MenuItem;
        use crate::menu_list::MenuList;
        let mut tree = themed_tree();
        let menu = tree.add(
            MenuList::new()
                .max_visible_items(1)
                .item(MenuItem::new(lit!("Open")))
                .item(MenuItem::new(lit!("Save")))
                .item(MenuItem::new(lit!("Close"))),
        );
        let update = laid_out(&mut tree);
        let inside = reached_below(&update, menu);
        assert_reaches("a capped MenuList", &inside, Role::MenuItem, "Open");
        assert_reaches("a capped MenuList", &inside, Role::MenuItem, "Save");
    }
}

// ── Composite shells ────────────────────────────────────────────────────

mod shells {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn a_snackbars_trigger_is_reachable() {
        // `Snackbar` is a layout shell around the button that shows it.
        let mut tree = themed_tree();
        tree.add(
            crate::snackbar::Snackbar::new(lit!("Show message"))
                .content(TextWidget::new(lit!("Saved"))),
        );
        let update = laid_out(&mut tree);
        assert_reaches(
            "a Snackbar",
            &reached(&update),
            Role::Button,
            "Show message",
        );
    }

    #[test]
    fn the_notification_bell_is_reachable() {
        use crate::notification::{NotificationArchiveModel, NotificationCenterButton};
        let mut tree = themed_tree();
        tree.add(NotificationCenterButton::new(Rc::new(
            NotificationArchiveModel::in_memory(),
        )));
        let update = laid_out(&mut tree);
        let bell = teksilo_i18n::tr_widget!(a11y_builtin_bell()).resolve_now();
        assert_reaches(
            "a NotificationCenterButton",
            &reached(&update),
            Role::Button,
            &bell,
        );
    }

    #[test]
    fn a_title_bars_centre_content_is_reachable() {
        // `TitleBar::center` is documented for a search box or breadcrumbs,
        // and it is mounted inside the drag region.
        use teksilo_canvas::{Point, Size};
        use teksilo_core::{HitRegions, PlatformError, PlatformTitleBarHost, ResizeEdge};

        #[derive(Debug)]
        struct Host;
        impl PlatformTitleBarHost for Host {
            fn reserved_leading_inset(&self) -> Size {
                Size::ZERO
            }
            fn reserved_trailing_inset(&self) -> Size {
                Size::ZERO
            }
            fn renders_custom_controls(&self) -> bool {
                false
            }
            fn needs_custom_resize_handles(&self) -> bool {
                false
            }
            fn begin_drag(&self) -> Result<(), PlatformError> {
                Ok(())
            }
            fn begin_resize(&self, _edge: ResizeEdge) -> Result<(), PlatformError> {
                Ok(())
            }
            fn show_window_menu(&self, _at: Point) -> Result<(), PlatformError> {
                Ok(())
            }
            fn update_hit_regions(&self, _regions: &HitRegions) {}
        }

        let mut tree = themed_tree();
        tree.add(crate::title_bar::TitleBar::new(Rc::new(Host)).center(content()));
        let update = laid_out(&mut tree);
        assert_content_reachable("a TitleBar's centre", &reached(&update));
    }

    #[test]
    fn an_unlabelled_splitter_panes_content_is_reachable() {
        // An unlabelled pane is documented as transparent, its content
        // representing itself. A labelled one is a named group.
        use crate::splitter::Splitter;
        use crate::splitter::SplitterModel;
        let mut tree = themed_tree();
        tree.add(
            Splitter::new(SplitterModel::new(
                2,
                teksilo_tokens::Orientation::Horizontal,
            ))
            .pane(content())
            .pane(TextWidget::new(lit!("Second pane")))
            .pane_label(1, "Details".to_string()),
        );
        let update = laid_out(&mut tree);
        let all = reached(&update);
        assert_content_reachable("an unlabelled Splitter pane", &all);
        assert_reaches("a labelled Splitter pane", &all, Role::Group, "Details");
        assert_reaches("a labelled Splitter pane", &all, Role::Label, "Second pane");
    }

    #[test]
    fn a_collapsed_panes_sliver_is_reachable() {
        // A `collapsed_size` keeps a sliver of a collapsed pane on screen, an
        // accordion's header say, and its content stays live to fill it. The
        // pane dropped its group when it collapsed by hiding itself, and took
        // the sliver with it.
        use crate::splitter::{Splitter, SplitterModel};
        let model = SplitterModel::new(2, teksilo_tokens::Orientation::Vertical);
        model.set_collapsed_size(0, 24.0);
        model.set_collapsed_immediate(0, true);
        let mut tree = themed_tree();
        tree.add(
            Splitter::new(model.clone())
                .pane(content())
                .pane(TextWidget::new(lit!("Second pane")))
                .pane_label(0, "Header pane".to_string()),
        );
        let update = laid_out(&mut tree);
        assert!(
            model.is_collapsed(0),
            "the test has to hold the pane collapsed"
        );
        assert_content_reachable("a collapsed Splitter pane's sliver", &reached(&update));
    }

    #[test]
    fn a_tree_table_rows_cells_are_reachable() {
        // Each row is a `TreeRowA11y` carrying `Role::Row`, around a
        // `BodyRow` built not to announce a second row.
        use crate::table_view::column::{CellContext, Column, ColumnWidth};
        use teksilo_data::{SortFilterTreeModel, TreeModel};
        let model = TreeModel::new();
        model.insert_root(0, "readme");
        model.insert_root(1, "guide");
        let mut tree = themed_tree();
        tree.add(
            crate::TreeTableView::from_projection(SortFilterTreeModel::new(model))
                .add_column(
                    Column::<&str>::new("name", lit!("Name"), |row, _: &CellContext| {
                        Box::new(TextWidget::new(lit!(*row)))
                    })
                    .width(ColumnWidth::Flex(1.0)),
                )
                .row_height(20.0),
        );
        let update = laid_out(&mut tree);
        let all = reached(&update);
        assert_reaches("a TreeTableView row", &all, Role::Label, "readme");
        assert_reaches("a TreeTableView row", &all, Role::Label, "guide");
    }
}

// ── Calendar ────────────────────────────────────────────────────────────

mod calendar {
    use super::*;
    use crate::calendar::Calendar;
    use teksilo_core::signal::Signal;

    fn published(update: &TreeUpdate, role: Role) -> usize {
        update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == role)
            .count()
    }

    #[test]
    fn every_day_cell_and_header_button_is_reachable_inside_the_grid() {
        // A day cell names its date in full, says whether it is selected
        // and whether it is today, and the header holds the arrows and the
        // title button. The grid's own value carries the cursor; the cells
        // and buttons are what a reader reviews around it.
        let mut tree = themed_tree();
        let calendar = tree.add(Calendar::single(Signal::new(None)));
        let update = laid_out(&mut tree);
        let inside = reached_below(&update, calendar);

        let cells = published(&update, Role::GridCell);
        assert!(cells >= 28, "a month grid publishes its days: {cells}");
        let reached_cells = inside.iter().filter(|r| r.role == Role::GridCell).count();
        assert_eq!(
            reached_cells, cells,
            "every day cell the calendar publishes must be reachable inside it"
        );

        let buttons = published(&update, Role::Button);
        assert!(buttons >= 4, "the header publishes its arrows: {buttons}");
        let reached_buttons = inside.iter().filter(|r| r.role == Role::Button).count();
        assert_eq!(
            reached_buttons, buttons,
            "every header button the calendar publishes must be reachable inside it"
        );
    }
}

// ── What a live region says ─────────────────────────────────────────────

mod heard {
    use super::*;
    use accesskit_consumer::{FilterResult, TreeChangeHandler};
    use teksilo_core::accesskit::Live;
    use teksilo_core::signal::Signal;
    use teksilo_core::widget_builder::WidgetBuilder;

    /// What each platform's adapter announces for the changes
    /// `accesskit_consumer` reports, by the adapters' own rules, read out of
    /// atspi_common 0.20, windows 0.35 and macos 0.27:
    ///
    /// * a named node entering the filtered tree with an inherited
    ///   politeness other than off is announced by all three
    ///   (atspi_common adapter.rs:71-77 and 281-297, windows
    ///   adapter.rs:255-263 and 313-324, macos event.rs:236-241 and
    ///   300-310), and AT-SPI announces a whole subtree that was excluded
    ///   as one and is no longer (adapter.rs:84-89);
    /// * such a node renamed while it stays is announced by all three
    ///   (atspi_common node.rs:610-622 and the same Windows and macOS
    ///   lines);
    /// * a change of politeness alone is announced by Windows and macOS.
    ///
    /// The announced text is the name, which for a `Role::Label` comes from
    /// its value (accesskit_consumer node.rs:744-746).
    #[derive(Debug, Default)]
    struct Heard {
        atspi: Vec<String>,
        uia: Vec<String>,
        macos: Vec<String>,
    }

    fn name(node: &NodeRef<'_>) -> Option<String> {
        if node.label_comes_from_value() {
            node.value()
        } else {
            node.label()
        }
    }

    impl Heard {
        /// Every platform announced `expected`, and nothing else.
        #[track_caller]
        fn assert_only(&self, what: &str, expected: &str) {
            for (platform, heard) in [
                ("AT-SPI", &self.atspi),
                ("UIA", &self.uia),
                ("macOS", &self.macos),
            ] {
                assert_eq!(
                    heard.as_slice(),
                    [expected.to_string()],
                    "{what}: {platform} must announce \"{expected}\" once and nothing else"
                );
            }
        }

        /// No platform announced anything.
        #[track_caller]
        fn assert_nothing(&self, what: &str) {
            for (platform, heard) in [
                ("AT-SPI", &self.atspi),
                ("UIA", &self.uia),
                ("macOS", &self.macos),
            ] {
                assert!(
                    heard.is_empty(),
                    "{what}: {platform} must announce nothing, and announced {heard:?}"
                );
            }
        }

        fn atspi_entered(&mut self, node: &NodeRef<'_>, subtree: bool) {
            if node.live() != Live::Off
                && let Some(text) = name(node)
            {
                self.atspi.push(text);
            }
            if subtree {
                for child in node.filtered_children(&common_filter) {
                    self.atspi_entered(&child, true);
                }
            }
        }
    }

    impl TreeChangeHandler for Heard {
        fn node_added(&mut self, node: &NodeRef<'_>) {
            if common_filter(node) != FilterResult::Include || node.live() == Live::Off {
                return;
            }
            if let Some(text) = name(node) {
                self.atspi.push(text.clone());
                self.uia.push(text.clone());
                self.macos.push(text);
            }
        }

        fn node_updated(&mut self, old: &NodeRef<'_>, new: &NodeRef<'_>) {
            let was = common_filter(old);
            if common_filter(new) != FilterResult::Include {
                return;
            }
            let live = new.live() != Live::Off;
            let text = name(new);
            let renamed = text != name(old);
            if was != FilterResult::Include {
                self.atspi_entered(new, was == FilterResult::ExcludeSubtree);
            } else if live && renamed {
                self.atspi.push(text.clone().unwrap_or_default());
            }
            if live
                && let Some(text) = text
                && (was != FilterResult::Include || renamed || new.live() != old.live())
            {
                self.uia.push(text.clone());
                self.macos.push(text);
            }
        }

        fn focus_moved(&mut self, _old: Option<&NodeRef<'_>>, _new: Option<&NodeRef<'_>>) {}

        fn node_removed(&mut self, _node: &NodeRef<'_>) {}
    }

    /// What the adapters announce as everything in `update` arrives in a
    /// window that held nothing, the way a popover, a dialog or a toast
    /// arrives.
    fn appearing(update: TreeUpdate) -> Heard {
        let Some(info) = update.tree.clone() else {
            panic!("a full update names its root");
        };
        let empty = TreeUpdate {
            nodes: vec![(info.root, teksilo_core::accesskit::Node::new(Role::Window))],
            tree: Some(info),
            tree_id: update.tree_id,
            focus: update.focus,
        };
        let mut adapters = Tree::new(empty, true);
        let mut heard = Heard::default();
        adapters.update_and_process_changes(update, &mut heard);
        heard
    }

    /// What the adapters announce between the tree as it stands and the
    /// tree after `change`.
    fn across(tree: &mut WidgetTree, change: impl FnOnce(&mut WidgetTree)) -> Heard {
        let mut adapters = Tree::new(laid_out(tree), true);
        change(tree);
        let mut heard = Heard::default();
        adapters.update_and_process_changes(laid_out(tree), &mut heard);
        heard
    }

    /// A calendar in March 2027, and the signal that turns its month.
    fn calendar_in_march() -> (
        crate::calendar::Calendar,
        Signal<crate::common::datetime::types::YearMonth>,
    ) {
        let calendar = crate::calendar::Calendar::single(Signal::new(Some(
            crate::common::datetime::Date::constant(2027, 3, 12),
        )));
        let month = calendar.visible_month_signal();
        (calendar, month)
    }

    fn to_april(month: &Signal<crate::common::datetime::types::YearMonth>) {
        month.set(crate::common::datetime::types::YearMonth::new(2027, 4));
    }

    #[test]
    fn a_calendar_announces_nothing_as_a_live_region() {
        // The month and the day are heard through the focus: the grid
        // names the day under the cursor as its active descendant, and a
        // keyboard change of month is a focus change to a day whose name
        // says the month (`calendar::tests`). A grid that was also live
        // said its name as it opened and on every change of month, on top
        // of the focus, and every named day under it inherited that and
        // was announced with it.
        let (_mgr, mut tree) = teksilo_widgets_testkit::locale_switch_test::speaking(
            "fr-FR",
            crate::framework_locales(),
        );
        let (calendar, month) = calendar_in_march();
        tree.add(calendar);
        let opening = appearing(laid_out(&mut tree));
        let turning = across(&mut tree, |_| to_april(&month));
        teksilo_i18n::thread_local::clear();
        opening.assert_nothing("a calendar opening");
        turning.assert_nothing("a change of month");
    }

    #[test]
    fn a_calendar_in_a_live_region_lends_it_no_day() {
        // An application's own live region around a calendar speaks the
        // grid's name, which inherits the region's politeness. The 42
        // days, the weekdays and the header buttons are named too, and
        // would inherit it as well: a calendar opening there was 55
        // announcements and a change of month 43, in hash order, each
        // cutting off the one before in Orca, which speaks every
        // announcement with interrupt set.
        let (_mgr, mut tree) = teksilo_widgets_testkit::locale_switch_test::speaking(
            "fr-FR",
            crate::framework_locales(),
        );
        let (calendar, month) = calendar_in_march();
        tree.add(VStack::new().child(calendar).access_live(Live::Polite));
        let opening = appearing(laid_out(&mut tree));
        let turning = across(&mut tree, |_| to_april(&month));
        teksilo_i18n::thread_local::clear();
        opening.assert_only(
            "a calendar opening in a live region",
            "Calendrier, mars 2027",
        );
        turning.assert_only(
            "a change of month in a live region",
            "Calendrier, avril 2027",
        );
    }

    #[test]
    fn a_message_box_is_announced_by_its_title_alone() {
        // The box is an assertive live region named by its title. Once the
        // dialog panel stopped hiding it, its text, its informative text
        // and both buttons inherited that politeness, and five assertive
        // announcements arrived in hash order, each cutting off the one
        // before.
        let mut tree = themed_tree();
        tree.add(crate::dialog::ModalContainer::new(
            crate::message_box::MessageBox::warning(lit!("Delete Lunch?"))
                .text(lit!("The event goes."))
                .informative_text(lit!("It cannot be undone."))
                .buttons(crate::message_box::MessageBoxButtons::YesNo),
        ));
        appearing(laid_out(&mut tree)).assert_only("a message box opening", "Delete Lunch?");
    }

    /// A palette with three commands, presented the way `present` mounts
    /// it: inside a `ModalContainer`.
    fn palette_tree() -> (WidgetTree, WidgetId) {
        use teksilo_core::shortcut::Shortcut;
        let mut tree = themed_tree();
        for (id, command) in [
            ("file.new", "New Work"),
            ("file.export", "Export"),
            ("view.zoom", "Zoom In"),
        ] {
            tree.shortcut_registry_mut()
                .register(Shortcut::new(id).name(command).category("File").build());
        }
        let container = tree.add(crate::dialog::ModalContainer::new(
            crate::command_palette::CommandPalette::new(),
        ));
        (tree, container)
    }

    #[test]
    fn a_command_palette_is_announced_by_its_name_alone() {
        // The palette is a polite live region. Revealed, its field, its
        // rows and their categories each inherited that as it opened.
        let (mut tree, container) = palette_tree();
        let update = laid_out(&mut tree);
        let Some(palette) = tree
            .children(container)
            .first()
            .and_then(|panel| tree.children(*panel).first().copied())
        else {
            panic!("the palette sits under the dialog panel");
        };
        let Some(palette_name) = tree.accessibility_node(palette).name().map(str::to_string) else {
            panic!("the palette names itself");
        };
        appearing(update).assert_only("a command palette opening", &palette_name);
    }

    #[test]
    fn typing_in_a_command_palette_announces_no_row() {
        // Every keystroke that changes the rows renames or adds them, and
        // each one inherited the palette's politeness.
        let (mut tree, _) = palette_tree();
        laid_out(&mut tree);
        let Some(field) = tree.find_by_role(Role::SearchInput) else {
            panic!("the palette has a search field");
        };
        tree.focus(field);
        let heard = across(&mut tree, |tree| tree.type_text(field, "ex"));
        for (platform, heard) in [
            ("AT-SPI", &heard.atspi),
            ("UIA", &heard.uia),
            ("macOS", &heard.macos),
        ] {
            assert!(
                heard.is_empty(),
                "typing in the palette: {platform} must not announce the rows it filters: \
                 {heard:?}"
            );
        }
    }

    #[test]
    fn a_snackbar_is_announced_once() {
        // The documented pattern: the message as the content, and the same
        // words as the announcement that names the alert. With the frame
        // no longer hiding the message, it inherited the alert's politeness
        // and was announced a second time.
        let mut tree = themed_tree();
        tree.add(
            crate::snackbar::Snackbar::new(lit!("Show"))
                .content(TextWidget::new(lit!("File deleted.")))
                .announcement(lit!("File deleted.")),
        );
        laid_out(&mut tree);
        let Some(trigger) = tree.find_by_label("Show") else {
            panic!("the trigger is labelled");
        };
        let heard = across(&mut tree, |tree| {
            tree.dispatch_event(teksilo_core::event::WidgetEvent::AccessAction {
                action: teksilo_core::accesskit::Action::Click,
                target: Some(trigger),
                target_node: teksilo_core::accessibility::root_node_id(),
                data: None,
            });
        });
        heard.assert_only("a snackbar appearing", "File deleted.");
    }

    #[test]
    fn a_banner_in_a_panel_is_announced_by_its_title_alone() {
        // A banner is named by its title. Inside a panel, whose frame used
        // to hide it whole, it was not heard at all; revealed, its
        // description, its action and its dismiss button each inherited
        // its politeness and were announced after the title.
        let mut tree = themed_tree();
        tree.add(
            crate::panel::Panel::new().child(
                crate::banner::Banner::warning(lit!("Disk almost full"))
                    .description(lit!("Two gigabytes left."))
                    .action(Button::new(lit!("Clean up")))
                    .on_dismiss(|_| {}),
            ),
        );
        appearing(laid_out(&mut tree)).assert_only("a banner appearing", "Disk almost full");
    }

    #[test]
    fn a_toast_is_announced_by_its_title_alone() {
        // A toast is named by its title and carries its body as its
        // description. Its body, its action and its close button each
        // inherited its politeness once the host stopped hiding it.
        use crate::toast::{Toast, ToastAction, ToastHost, ToastInstallOptions, ToastRegistry};
        let options = ToastInstallOptions {
            archive: None,
            ..ToastInstallOptions::default()
        };
        let registry = ToastRegistry::new(options.clone());
        let mut tree = themed_tree();
        tree.add(ToastHost::new(registry.clone(), options));
        let heard = across(&mut tree, |_| {
            registry.enqueue(
                Toast::info(lit!("Saved"))
                    .body(lit!("Three events written."))
                    .action(ToastAction::new(lit!("Undo"), |_| {})),
            );
        });
        heard.assert_only("a toast arriving", "Saved");
    }
}

// ── One dialog ──────────────────────────────────────────────────────────

mod one_dialog {
    use super::*;

    /// How many dialogs sit between the control `role` names and the
    /// window, in the tree an adapter walks: the ancestors Orca speaks as a
    /// focus change enters them (speech_generator.py `_generateAncestors`).
    #[track_caller]
    fn dialogs_above(update: &TreeUpdate, control: WidgetId) -> Vec<Option<String>> {
        let tree = Tree::new(update.clone(), false);
        let Some(mut node) = find(tree.state().root(), widget_id_to_node_id(control)) else {
            panic!("the control has to be in the tree an adapter walks");
        };
        let mut dialogs = Vec::new();
        while let Some(parent) = node.filtered_parent(&common_filter) {
            if matches!(parent.role(), Role::Dialog | Role::AlertDialog) {
                dialogs.push(parent.label());
            }
            node = parent;
        }
        dialogs
    }

    #[test]
    fn a_message_box_is_one_dialog() {
        // Presented, a message box sits in a `ModalContainer`. With the
        // panel between them no longer hiding it, a reader walking up from
        // a button met the box's `AlertDialog` and the container's
        // `Dialog`, both named by the title, and Orca speaks each dialog
        // ancestor a focus change enters: the title twice.
        let mut tree = themed_tree();
        tree.add(crate::dialog::ModalContainer::new(
            crate::message_box::MessageBox::warning(lit!("Delete Lunch?"))
                .buttons(crate::message_box::MessageBoxButtons::YesNo),
        ));
        tree.layout(SizeProposal::exact(800.0, 600.0));
        let Some(no) = tree.find_by_label("No") else {
            panic!("a YesNo box has a No button");
        };
        let update = laid_out(&mut tree);
        assert_eq!(
            dialogs_above(&update, no),
            vec![Some("Delete Lunch?".to_string())],
            "one dialog, named once, between a message box's button and the window"
        );
    }

    #[test]
    fn a_command_palette_is_one_dialog() {
        let mut tree = themed_tree();
        tree.add(crate::dialog::ModalContainer::new(
            crate::command_palette::CommandPalette::new(),
        ));
        let update = laid_out(&mut tree);
        let Some(field) = tree.find_by_role(Role::SearchInput) else {
            panic!("the palette has a search field");
        };
        let dialogs = dialogs_above(&update, field);
        assert_eq!(
            dialogs.len(),
            1,
            "one dialog between the palette's field and the window: {dialogs:?}"
        );
    }

    #[test]
    fn a_dialog_around_plain_content_is_still_the_dialog() {
        // The container stands back only for content that is itself a
        // dialog. Around a form it is the dialog, named by its title.
        let mut tree = themed_tree();
        tree.add(
            crate::dialog::ModalContainer::new(
                VStack::new().child(Button::new(lit!("Inner action"))),
            )
            .title(lit!("Settings")),
        );
        tree.layout(SizeProposal::exact(800.0, 600.0));
        let Some(button) = tree.find_by_label("Inner action") else {
            panic!("the button is labelled");
        };
        let update = laid_out(&mut tree);
        assert_eq!(
            dialogs_above(&update, button),
            vec![Some("Settings".to_string())]
        );
    }
}
