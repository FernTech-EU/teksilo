# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Ukrainian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/uk-UA.ftl says
# how an application registers and overrides it.

# Календар / DateEdit / TimeEdit / DateTimeEdit. Див.
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# та спільні модулі в crates/teksilo-widgets-pickers/src/common/datetime/.
# Назви місяців і днів тижня подано в самостійній (називній) формі за CLDR.
calendar-month-long-january = січень
calendar-month-long-february = лютий
calendar-month-long-march = березень
calendar-month-long-april = квітень
calendar-month-long-may = травень
calendar-month-long-june = червень
calendar-month-long-july = липень
calendar-month-long-august = серпень
calendar-month-long-september = вересень
calendar-month-long-october = жовтень
calendar-month-long-november = листопад
calendar-month-long-december = грудень

calendar-month-short-january = січ.
calendar-month-short-february = лют.
calendar-month-short-march = бер.
calendar-month-short-april = квіт.
calendar-month-short-may = трав.
calendar-month-short-june = черв.
calendar-month-short-july = лип.
calendar-month-short-august = серп.
calendar-month-short-september = вер.
calendar-month-short-october = жовт.
calendar-month-short-november = лист.
calendar-month-short-december = груд.

calendar-weekday-long-monday = понеділок
calendar-weekday-long-tuesday = вівторок
calendar-weekday-long-wednesday = середа
calendar-weekday-long-thursday = четвер
calendar-weekday-long-friday = пʼятниця
calendar-weekday-long-saturday = субота
calendar-weekday-long-sunday = неділя

calendar-weekday-short-monday = пн
calendar-weekday-short-tuesday = вт
calendar-weekday-short-wednesday = ср
calendar-weekday-short-thursday = чт
calendar-weekday-short-friday = пт
calendar-weekday-short-saturday = сб
calendar-weekday-short-sunday = нд

calendar-weekday-narrow-monday = П
calendar-weekday-narrow-tuesday = В
calendar-weekday-narrow-wednesday = С
calendar-weekday-narrow-thursday = Ч
calendar-weekday-narrow-friday = П
calendar-weekday-narrow-saturday = С
calendar-weekday-narrow-sunday = Н

calendar-button-previous-month = Попередній місяць
calendar-button-next-month = Наступний місяць
calendar-button-previous-year = Попередній рік
calendar-button-next-year = Наступний рік
calendar-button-today = Сьогодні
calendar-button-month-picker = Вибрати місяць
calendar-button-year-picker = Вибрати рік
calendar-week-number-column = Тиж.
calendar-name = Календар
calendar-months-grid-label = Місяці
calendar-years-grid-label = Роки
calendar-name-with-month = Календар, { $month }
calendar-value-with-selection = { $focused } (вибрано: { $selection })
calendar-value-on-selection = { $date } (вибрано)
calendar-date-range = { $start } – { $end }
calendar-decade = з { $start } по { $end }
calendar-range-status = Вибрано: { $start } – { $end }

date-edit-segment-year = Рік
date-edit-segment-month = Місяць
date-edit-segment-day = День
date-edit-calendar-button = Вибрати дату
date-range-edit-dialog-name = Вибір діапазону дат
date-edit-dialog-description = Enter вибирає дату, Escape скасовує.
date-range-edit-dialog-description = Enter на першому дні, потім на останньому вибирає діапазон. Escape скасовує.
date-edit-committed = Вибрано дату: { $date }
date-range-edit-committed = Вибрано діапазон: з { $start } по { $end }
date-time-edit-committed = Вибрано дату й час: { $value }
date-edit-trigger-tooltip = Відкрити календар
date-edit-name = Дата
date-edit-placeholder = Виберіть дату

time-edit-segment-hour = Година
time-edit-segment-minute = Хвилина
time-edit-segment-second = Секунда
time-edit-segment-period = дп/пп
time-edit-period-am = дп
time-edit-period-pm = пп
time-edit-name = Час
time-edit-placeholder = Виберіть час

date-time-edit-name = Дата й час
date-time-edit-placeholder = Виберіть дату й час
date-time-edit-date-name = Дата
date-time-edit-time-name = Час
date-time-edit-trigger-tooltip = Відкрити календар
date-range-edit-name = Діапазон дат
date-range-edit-placeholder = Виберіть діапазон дат
date-range-edit-start-name = Початкова дата
date-range-edit-end-name = Кінцева дата
date-range-edit-trigger-tooltip = Відкрити календар діапазону

# Повідомлення перевірки (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Автоматично виправлено на { $value }
validation-corrected-with-notes = Автоматично виправлено: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = день { $raw } → { $clamped } (останній день місяця)
validation-clamped-to-range = обмежено дозволеним діапазоном
validation-segment-year = рік
validation-segment-month = місяць
validation-segment-day = день
validation-segment-hour = година
validation-segment-minute = хвилина
validation-segment-second = секунда
validation-segment-value = значення
date-edit-validation-not-a-date = Некоректна дата
time-edit-validation-not-a-time = Некоректний час

# ── вибір кольору ──
color-picker-name = Вибір кольору
color-picker-hue-label = Відтінок
color-picker-saturation-label = Насиченість
color-picker-value-label = Яскравість
color-picker-alpha-label = Непрозорість
color-picker-red-label = Червоний
color-picker-green-label = Зелений
color-picker-blue-label = Синій
color-picker-red-short = Ч
color-picker-green-short = З
color-picker-blue-short = С
color-picker-alpha-short = А
color-picker-hue-short = В
color-picker-saturation-short = Н
color-picker-value-short = Я
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Вибраний колір
color-picker-current-color-readout = Вибраний колір { $hex }
color-picker-swatches-name = Набір кольорів
color-picker-swatch-label = Зразок { $hex }
color-picker-swatch-selected-suffix = , вибрано
color-picker-changed-announcement = Колір змінено на { $hex }
color-picker-done-label = Готово
color-picker-cancel-label = Скасувати
color-edit-trigger-name = Колір { $hex }
color-edit-trigger-name-empty = Колір, немає
color-edit-trigger-tooltip = Відкрити вибір кольору
hex-color-input-invalid = Некоректний шістнадцятковий колір (очікується #RRGGBB)
hex-color-input-invalid-with-alpha = Некоректний шістнадцятковий колір (очікується #RRGGBB або #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } розгорнуто до { $value }
hex-color-input-corrected-uppercase = Нормалізовано до { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
