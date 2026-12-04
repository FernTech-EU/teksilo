# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Japanese messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ja-JP.ftl says
# how an application registers and overrides it.

# FontPicker ウィジェット。crates/teksilo-widgets-collections/src/font_picker.rs を参照。
font-picker-label = フォント
font-picker-placeholder = フォントを選択…

# タイルグリッド。完全な文脈は en-US.ftl と
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs を参照。
grid-view-selection-count =
    { $count ->
        [0] 選択中の項目はありません
       *[other] { $count }件の項目を選択中
    }

grid-view-detail-name = 項目 { $position } の詳細

list-view-row-actions-hint = { $enter } キーで行を編集します。{ $exit } キーでリストに戻ります。

data-view-move-submenu = 移動
data-view-move-up = 上へ移動
data-view-move-down = 下へ移動
data-view-move-to-top = 先頭へ移動
data-view-move-to-bottom = 末尾へ移動
data-view-move-left = 左へ移動
data-view-move-right = 右へ移動
data-view-move-to-start = 最初へ移動
data-view-move-to-end = 最後へ移動
data-view-move-into-previous = 前の項目の中へ移動
data-view-move-out-one-level = 1 つ上の階層へ移動
a11y-data-view-moved-to-position = { $name } を { $count } 件中 { $position } 番目に移動しました
a11y-data-view-moved-to-position-unnamed = { $count } 件中 { $position } 番目に移動しました
a11y-data-view-moved-to-level = { $name } をレベル { $level } に移動しました
a11y-data-view-moved-to-level-unnamed = レベル { $level } に移動しました

table-header-filter-trigger = { $column } をフィルター
