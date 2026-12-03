// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! What a screen reader gets from the language switcher's open list.

use crate::language_switcher::LanguageSwitcher;
use teksilo_canvas::SizeProposal;
use teksilo_core::accesskit::Role;
use teksilo_core::event::{Key, Modifiers};
use teksilo_core::widget_tree::WidgetTree;

fn laid_out(tree: &mut WidgetTree) {
    tree.layout(SizeProposal::exact(400.0, 600.0));
}

fn press(tree: &mut WidgetTree, key: Key, modifiers: Modifiers) {
    tree.press_key(key, modifiers);
    laid_out(tree);
}

#[test]
fn the_language_switcher_changes_the_language_only_on_enter() {
    use teksilo_widgets_testkit::locale_switch_test::speaking;
    let (_mgr, mut tree) = speaking("en-US", crate::framework_locales());
    tree.add(LanguageSwitcher::new().locales(vec![
        "en-US".parse().unwrap(),
        "fr-FR".parse().unwrap(),
        "ja-JP".parse().unwrap(),
    ]));
    laid_out(&mut tree);
    let combo = tree
        .find_by_role(Role::ComboBox)
        .expect("the switcher is a combo box");
    tree.focus(combo);
    laid_out(&mut tree);

    press(&mut tree, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(
        tree.take_pending_locale_request(),
        None,
        "arrowing to a language must not switch to it"
    );
    press(&mut tree, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(tree.take_pending_locale_request(), None);
    press(&mut tree, Key::Enter, Modifiers::NONE);
    assert_eq!(tree.take_pending_locale_request().as_deref(), Some("ja-JP"));
    teksilo_i18n::thread_local::clear();
}
