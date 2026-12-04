# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Japanese messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ja-JP.ftl says
# how an application registers and overrides it.

# カレンダー / DateEdit / TimeEdit / DateTimeEdit。
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# と crates/teksilo-widgets-pickers/src/common/datetime/ 配下の共通モジュールを参照。
# 月名・曜日名は CLDR の ja に従う（月名は long と short が同一、曜日は
# short と narrow が同一）。
calendar-month-long-january = 1月
calendar-month-long-february = 2月
calendar-month-long-march = 3月
calendar-month-long-april = 4月
calendar-month-long-may = 5月
calendar-month-long-june = 6月
calendar-month-long-july = 7月
calendar-month-long-august = 8月
calendar-month-long-september = 9月
calendar-month-long-october = 10月
calendar-month-long-november = 11月
calendar-month-long-december = 12月

calendar-month-short-january = 1月
calendar-month-short-february = 2月
calendar-month-short-march = 3月
calendar-month-short-april = 4月
calendar-month-short-may = 5月
calendar-month-short-june = 6月
calendar-month-short-july = 7月
calendar-month-short-august = 8月
calendar-month-short-september = 9月
calendar-month-short-october = 10月
calendar-month-short-november = 11月
calendar-month-short-december = 12月

calendar-weekday-long-monday = 月曜日
calendar-weekday-long-tuesday = 火曜日
calendar-weekday-long-wednesday = 水曜日
calendar-weekday-long-thursday = 木曜日
calendar-weekday-long-friday = 金曜日
calendar-weekday-long-saturday = 土曜日
calendar-weekday-long-sunday = 日曜日

calendar-weekday-short-monday = 月
calendar-weekday-short-tuesday = 火
calendar-weekday-short-wednesday = 水
calendar-weekday-short-thursday = 木
calendar-weekday-short-friday = 金
calendar-weekday-short-saturday = 土
calendar-weekday-short-sunday = 日

calendar-weekday-narrow-monday = 月
calendar-weekday-narrow-tuesday = 火
calendar-weekday-narrow-wednesday = 水
calendar-weekday-narrow-thursday = 木
calendar-weekday-narrow-friday = 金
calendar-weekday-narrow-saturday = 土
calendar-weekday-narrow-sunday = 日

calendar-button-previous-month = 前の月
calendar-button-next-month = 次の月
calendar-button-previous-year = 前の年
calendar-button-next-year = 次の年
calendar-button-today = 今日
calendar-button-month-picker = 月を選択
calendar-button-year-picker = 年を選択
calendar-week-number-column = 週
calendar-name = カレンダー
calendar-months-grid-label = 月の一覧
calendar-years-grid-label = 年の一覧
calendar-name-with-month = カレンダー、{ $month }
calendar-value-with-selection = { $focused }（選択：{ $selection }）
calendar-value-on-selection = { $date }（選択中）
calendar-date-range = { $start }から{ $end }まで
calendar-decade = { $start }年から{ $end }年まで
calendar-range-status = 選択：{ $start } – { $end }

date-edit-segment-year = 年
date-edit-segment-month = 月
date-edit-segment-day = 日
date-edit-calendar-button = 日付を選択
date-range-edit-dialog-name = 日付範囲を選択
date-edit-dialog-description = Enter で日付を選択、Escape でキャンセルします。
date-range-edit-dialog-description = 最初の日で Enter、続けて最後の日で Enter を押すと範囲を選択します。Escape でキャンセルします。
date-edit-committed = 日付を{ $date }に設定しました
date-range-edit-committed = 範囲を{ $start }から{ $end }までに設定しました
date-time-edit-committed = 日時を{ $value }に設定しました
date-edit-trigger-tooltip = カレンダーを開く
date-edit-name = 日付
date-edit-placeholder = 日付を選択

time-edit-segment-hour = 時
time-edit-segment-minute = 分
time-edit-segment-second = 秒
time-edit-segment-period = 午前/午後
time-edit-period-am = 午前
time-edit-period-pm = 午後
time-edit-name = 時刻
time-edit-placeholder = 時刻を選択

date-time-edit-name = 日付と時刻
date-time-edit-placeholder = 日付と時刻を選択
date-time-edit-date-name = 日付
date-time-edit-time-name = 時刻
date-time-edit-trigger-tooltip = カレンダーを開く
date-range-edit-name = 日付範囲
date-range-edit-placeholder = 日付範囲を選択
date-range-edit-start-name = 開始日
date-range-edit-end-name = 終了日
date-range-edit-trigger-tooltip = 範囲選択カレンダーを開く

# 入力の検証フィードバック（TextInputField + DateEdit/TimeEdit）
validation-corrected-to = { $value } に自動修正しました
validation-corrected-with-notes = 自動修正：{ $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = 日 { $raw } → { $clamped }（その月の最終日）
validation-clamped-to-range = 許容範囲に丸めました
validation-segment-year = 年
validation-segment-month = 月
validation-segment-day = 日
validation-segment-hour = 時
validation-segment-minute = 分
validation-segment-second = 秒
validation-segment-value = 値
date-edit-validation-not-a-date = 無効な日付です
time-edit-validation-not-a-time = 無効な時刻です

# ── カラーピッカー ──
color-picker-name = カラーピッカー
color-picker-hue-label = 色相
color-picker-saturation-label = 彩度
color-picker-value-label = 明度
color-picker-alpha-label = 不透明度
color-picker-red-label = 赤
color-picker-green-label = 緑
color-picker-blue-label = 青
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = HEX
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = 選択中の色
color-picker-current-color-readout = 選択中の色 { $hex }
color-picker-swatches-name = 定義済みの色
color-picker-swatch-label = 色見本 { $hex }
color-picker-swatch-selected-suffix = 、選択中
color-picker-changed-announcement = 色を { $hex } に変更しました
color-picker-done-label = 完了
color-picker-cancel-label = キャンセル
color-edit-trigger-name = 色 { $hex }
color-edit-trigger-name-empty = 色、なし
color-edit-trigger-tooltip = カラーピッカーを開く
hex-color-input-invalid = 無効な16進カラーコードです（#RRGGBB 形式）
hex-color-input-invalid-with-alpha = 無効な16進カラーコードです（#RRGGBB または #RRGGBBAA 形式）
hex-color-input-corrected-shortform = { $raw } を { $value } に展開しました
hex-color-input-corrected-uppercase = { $value } に正規化しました
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
