# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Japanese messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ja-JP.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = ステータス
a11y-splitter-divider-name = 分割バー
a11y-splitter-pane = ペイン
a11y-splitter-collapsed = 折りたたみ済み
a11y-splitter-expanded = 展開済み
toolbar-more = その他
a11y-title-bar-name = ウィンドウのタイトルバー
a11y-window-controls-name = ウィンドウコントロール
a11y-window-minimize-name = 最小化
a11y-window-maximize-name = 最大化
a11y-window-restore-name = 元に戻す
a11y-window-close-name = 閉じる
tab-close-tooltip = タブを閉じる

# 代替のウィンドウメニュー。OS がウィンドウメニューを提供しない環境（X11）で
# カスタム TitleBar を右クリックすると開く。完全な文脈は en-US.ftl と
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs を参照。「元のサイズに
# 戻す」と「最大化」は排他で、常に一方のみ表示される。
window-menu-restore = 元のサイズに戻す
window-menu-maximize = 最大化
window-menu-minimize = 最小化
window-menu-close = 閉じる

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = 左パネル
dock-side-right = 右パネル
dock-side-top = 上パネル
dock-side-bottom = 下パネル
dock-centre = メイン領域
dock-rail-left = 左アクティビティバー
dock-rail-right = 右アクティビティバー
dock-rail-top = 上アクティビティバー
dock-rail-bottom = 下アクティビティバー
dock-rail-actions-left =
    { $placement ->
        [start] 左アクティビティバー: 操作（上）
        [pinned] 左アクティビティバー: 操作（下）
       *[end] 左アクティビティバー: 操作
    }
dock-rail-actions-right =
    { $placement ->
        [start] 右アクティビティバー: 操作（上）
        [pinned] 右アクティビティバー: 操作（下）
       *[end] 右アクティビティバー: 操作
    }
dock-rail-actions-top =
    { $placement ->
        [start] 上アクティビティバー: 操作（上）
        [pinned] 上アクティビティバー: 操作（下）
       *[end] 上アクティビティバー: 操作
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] 下アクティビティバー: 操作（上）
        [pinned] 下アクティビティバー: 操作（下）
       *[end] 下アクティビティバー: 操作
    }
dock-rail-named = アクティビティバー「{ $label }」
dock-rail-actions-named =
    { $placement ->
        [start] アクティビティバー「{ $label }」: 操作（上）
        [pinned] アクティビティバー「{ $label }」: 操作（下）
       *[end] アクティビティバー「{ $label }」: 操作
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = 左
dock-move-right = 右
dock-move-top = 上
dock-move-bottom = 下
dock-actions-name = 操作: { $title }
dock-more-actions-name = その他の操作: { $title }
dock-hide-activity = 「{ $name }」を非表示
dock-move-to = 移動先
dock-move-to-new-activity = 新しいアクティビティに移動
dock-move-to-side = 別の側に移動
dock-activity-bar-size = アクティビティバーのサイズ
dock-tab-size = タブのサイズ
dock-size-default = 標準
dock-size-compact = コンパクト
dock-size-icon-label = アイコンとラベル
dock-display-text = テキスト
dock-display-icon = アイコン
dock-display-icon-text = アイコンとテキスト
dock-fallback-title = パネル
dock-hidden-activities = 非表示のアクティビティ
dock-drop-here = ここにパネルをドロップ
dock-missing-content = （内容がありません）
dock-more-panels = その他のパネル
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = タブを左にスクロール
tab-bar-scroll-right = タブを右にスクロール
tab-bar-scroll-up = タブを上にスクロール
tab-bar-scroll-down = タブを下にスクロール
tab-bar-show-all = すべてのタブを表示
