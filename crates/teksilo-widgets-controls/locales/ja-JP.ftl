# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-controls: the Japanese messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ja-JP.ftl says
# how an application registers and overrides it.

segmented-control-more = その他のオプション
breadcrumb-overflow = 非表示のパスを表示
a11y-breadcrumb-current-page-value = 現在のページ
a11y-builtin-browse = 参照
a11y-builtin-expand = 拡大
a11y-builtin-search = 検索
a11y-builtin-copy = コピー
a11y-builtin-clear = クリア
a11y-builtin-add = 追加
a11y-builtin-bell = 通知
a11y-builtin-menu = メニュー
a11y-builtin-more = その他の操作
a11y-builtin-visibility = 表示/非表示の切り替え

slider-reset-to-default = 既定値に戻す

# DropZone のライブリージョン読み上げ（スクリーンリーダー）。単数・複数の
# 選択は Fluent ではなく Rust 側で行う。日本語には文法的な数がないため
# -one と -many は同じ言い回しになる。詳しい経緯は en-US.ftl を参照。
drop-zone-hover-file-one = ドロップして1個のファイルを追加
drop-zone-hover-file-many = ドロップして{ $count }個のファイルを追加
drop-zone-hover-text = ドロップしてテキストを追加
drop-zone-hover-link-one = ドロップして1件のリンクを追加
drop-zone-hover-link-many = ドロップして{ $count }件のリンクを追加
drop-zone-hover-generic = ここにドロップ
drop-zone-hover-reject = この項目はここにドロップできません
drop-zone-added-file-one = 1個のファイルを追加しました
drop-zone-added-file-many = { $count }個のファイルを追加しました
drop-zone-added-text = テキストを追加しました
drop-zone-added-link-one = 1件のリンクを追加しました
drop-zone-added-link-many = { $count }件のリンクを追加しました
drop-zone-rejected = 項目は受け付けられませんでした

# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
split-button-show-menu = メニューを表示
