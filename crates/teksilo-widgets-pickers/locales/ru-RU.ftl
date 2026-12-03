# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Russian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ru-RU.ftl says
# how an application registers and overrides it.

# Календарь / DateEdit / TimeEdit / DateTimeEdit. См.
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# и общие модули в crates/teksilo-widgets-pickers/src/common/datetime/.
# Названия месяцев и дней недели — самостоятельные (stand-alone) формы CLDR.
calendar-month-long-january = январь
calendar-month-long-february = февраль
calendar-month-long-march = март
calendar-month-long-april = апрель
calendar-month-long-may = май
calendar-month-long-june = июнь
calendar-month-long-july = июль
calendar-month-long-august = август
calendar-month-long-september = сентябрь
calendar-month-long-october = октябрь
calendar-month-long-november = ноябрь
calendar-month-long-december = декабрь

calendar-month-short-january = янв.
calendar-month-short-february = февр.
calendar-month-short-march = март
calendar-month-short-april = апр.
calendar-month-short-may = май
calendar-month-short-june = июнь
calendar-month-short-july = июль
calendar-month-short-august = авг.
calendar-month-short-september = сент.
calendar-month-short-october = окт.
calendar-month-short-november = нояб.
calendar-month-short-december = дек.

calendar-weekday-long-monday = понедельник
calendar-weekday-long-tuesday = вторник
calendar-weekday-long-wednesday = среда
calendar-weekday-long-thursday = четверг
calendar-weekday-long-friday = пятница
calendar-weekday-long-saturday = суббота
calendar-weekday-long-sunday = воскресенье

calendar-weekday-short-monday = пн
calendar-weekday-short-tuesday = вт
calendar-weekday-short-wednesday = ср
calendar-weekday-short-thursday = чт
calendar-weekday-short-friday = пт
calendar-weekday-short-saturday = сб
calendar-weekday-short-sunday = вс

calendar-weekday-narrow-monday = П
calendar-weekday-narrow-tuesday = В
calendar-weekday-narrow-wednesday = С
calendar-weekday-narrow-thursday = Ч
calendar-weekday-narrow-friday = П
calendar-weekday-narrow-saturday = С
calendar-weekday-narrow-sunday = В

calendar-button-previous-month = Предыдущий месяц
calendar-button-next-month = Следующий месяц
calendar-button-previous-year = Предыдущий год
calendar-button-next-year = Следующий год
calendar-button-today = Сегодня
calendar-button-month-picker = Выбрать месяц
calendar-button-year-picker = Выбрать год
calendar-week-number-column = Нед.
calendar-name = Календарь
calendar-months-grid-label = Месяцы
calendar-years-grid-label = Годы
calendar-name-with-month = Календарь, { $month }
calendar-value-with-selection = { $focused } (выбрано: { $selection })
calendar-value-on-selection = { $date } (выбрано)
calendar-date-range = { $start } – { $end }
calendar-decade = с { $start } по { $end }
calendar-range-status = Выбрано: { $start } – { $end }

date-edit-segment-year = Год
date-edit-segment-month = Месяц
date-edit-segment-day = День
date-edit-calendar-button = Выбрать дату
date-range-edit-dialog-name = Выбор диапазона дат
date-edit-dialog-description = Enter выбирает дату, Escape отменяет.
date-range-edit-dialog-description = Enter на первом дне, затем на последнем выбирает диапазон. Escape отменяет.
date-edit-committed = Выбрана дата: { $date }
date-range-edit-committed = Выбран диапазон: с { $start } по { $end }
date-time-edit-committed = Выбраны дата и время: { $value }
date-edit-trigger-tooltip = Открыть календарь
date-edit-name = Дата
date-edit-placeholder = Выберите дату

time-edit-segment-hour = Час
time-edit-segment-minute = Минута
time-edit-segment-second = Секунда
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Время
time-edit-placeholder = Выберите время

date-time-edit-name = Дата и время
date-time-edit-placeholder = Выберите дату и время
date-time-edit-date-name = Дата
date-time-edit-time-name = Время
date-time-edit-trigger-tooltip = Открыть календарь
date-range-edit-name = Диапазон дат
date-range-edit-placeholder = Выберите диапазон дат
date-range-edit-start-name = Начальная дата
date-range-edit-end-name = Конечная дата
date-range-edit-trigger-tooltip = Открыть календарь диапазона

# Сообщения проверки ввода (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Исправлено на { $value }
validation-corrected-with-notes = Исправлено: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = день { $raw } → { $clamped } (последний день месяца)
validation-clamped-to-range = приведено к допустимому диапазону
validation-segment-year = год
validation-segment-month = месяц
validation-segment-day = день
validation-segment-hour = час
validation-segment-minute = минута
validation-segment-second = секунда
validation-segment-value = значение
date-edit-validation-not-a-date = Недопустимая дата
time-edit-validation-not-a-time = Недопустимое время

# ── выбор цвета ──
color-picker-name = Выбор цвета
color-picker-hue-label = Цветовой тон
color-picker-saturation-label = Насыщенность
color-picker-value-label = Яркость
color-picker-alpha-label = Непрозрачность
color-picker-red-label = Красный
color-picker-green-label = Зелёный
color-picker-blue-label = Синий
color-picker-red-short = К
color-picker-green-short = З
color-picker-blue-short = С
color-picker-alpha-short = А
color-picker-hue-short = Ц
color-picker-saturation-short = Н
color-picker-value-short = Я
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Выбранный цвет
color-picker-current-color-readout = Выбранный цвет { $hex }
color-picker-swatches-name = Образцы цветов
color-picker-swatch-label = Образец { $hex }
color-picker-swatch-selected-suffix = , выбран
color-picker-changed-announcement = Цвет изменён на { $hex }
color-picker-done-label = Готово
color-picker-cancel-label = Отмена
color-edit-trigger-name = Цвет { $hex }
color-edit-trigger-name-empty = Цвет, не выбран
color-edit-trigger-tooltip = Открыть выбор цвета
hex-color-input-invalid = Недопустимый шестнадцатеричный код цвета (ожидается #RRGGBB)
hex-color-input-invalid-with-alpha = Недопустимый шестнадцатеричный код цвета (ожидается #RRGGBB или #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } развёрнуто до { $value }
hex-color-input-corrected-uppercase = Приведено к виду { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
