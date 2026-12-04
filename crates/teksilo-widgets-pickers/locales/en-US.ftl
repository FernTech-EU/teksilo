# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the English (source language) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/en-US.ftl says
# how an application registers and overrides it.

# Calendar / DateEdit / TimeEdit / DateTimeEdit. Strings consumed by
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# and the shared modules under crates/teksilo-widgets-pickers/src/common/datetime/.
# Month and weekday names use long/short/narrow widths; the widget picks
# the variant that fits the available cell width.
calendar-month-long-january = January
calendar-month-long-february = February
calendar-month-long-march = March
calendar-month-long-april = April
calendar-month-long-may = May
calendar-month-long-june = June
calendar-month-long-july = July
calendar-month-long-august = August
calendar-month-long-september = September
calendar-month-long-october = October
calendar-month-long-november = November
calendar-month-long-december = December

calendar-month-short-january = Jan
calendar-month-short-february = Feb
calendar-month-short-march = Mar
calendar-month-short-april = Apr
calendar-month-short-may = May
calendar-month-short-june = Jun
calendar-month-short-july = Jul
calendar-month-short-august = Aug
calendar-month-short-september = Sep
calendar-month-short-october = Oct
calendar-month-short-november = Nov
calendar-month-short-december = Dec

calendar-weekday-long-monday = Monday
calendar-weekday-long-tuesday = Tuesday
calendar-weekday-long-wednesday = Wednesday
calendar-weekday-long-thursday = Thursday
calendar-weekday-long-friday = Friday
calendar-weekday-long-saturday = Saturday
calendar-weekday-long-sunday = Sunday

calendar-weekday-short-monday = Mon
calendar-weekday-short-tuesday = Tue
calendar-weekday-short-wednesday = Wed
calendar-weekday-short-thursday = Thu
calendar-weekday-short-friday = Fri
calendar-weekday-short-saturday = Sat
calendar-weekday-short-sunday = Sun

calendar-weekday-narrow-monday = M
calendar-weekday-narrow-tuesday = T
calendar-weekday-narrow-wednesday = W
calendar-weekday-narrow-thursday = T
calendar-weekday-narrow-friday = F
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = S

calendar-button-previous-month = Previous month
calendar-button-next-month = Next month
calendar-button-previous-year = Previous year
calendar-button-next-year = Next year
calendar-button-today = Today
calendar-button-month-picker = Pick month
calendar-button-year-picker = Pick year
calendar-week-number-column = Week
calendar-name = Calendar
calendar-months-grid-label = Months
calendar-years-grid-label = Years
# $month is the visible month with its year, already written by ICU for
# the locale: "September 2026", "septembre 2026". A day cell is named by ICU
# alone ("Monday, August 31, 2026"), so no message assembles a date.
calendar-name-with-month = Calendar, { $month }
# The calendar's accessibility value: the day under the keyboard cursor,
# then the selection. $focused and $selection are dates written in full by
# ICU; in range mode $selection is calendar-date-range. Words rather than an
# en-dash between two dates, because some screen readers skip U+2013.
calendar-value-with-selection = { $focused } (selected: { $selection })
# The value when the day under the cursor is the one selected day: the day
# said once, marked selected. $date is written in full by ICU.
calendar-value-on-selection = { $date } (selected)
calendar-date-range = { $start } to { $end }
# The title of the years view: $start and $end are years, as digits.
calendar-decade = { $start } to { $end }
calendar-range-status = Selected: { $start } – { $end }

date-edit-segment-year = Year
date-edit-segment-month = Month
date-edit-segment-day = Day
date-edit-calendar-button = Choose date
date-range-edit-dialog-name = Choose a date range
date-edit-dialog-description = Enter selects the date, Escape cancels.
date-range-edit-dialog-description = Enter on the first day, then on the last, selects the range. Escape cancels.
date-edit-committed = Date set to { $date }
date-range-edit-committed = Range set from { $start } to { $end }
date-time-edit-committed = Date and time set to { $value }
date-edit-trigger-tooltip = Open calendar
date-edit-name = Date
date-edit-placeholder = Select a date

time-edit-segment-hour = Hour
time-edit-segment-minute = Minute
time-edit-segment-second = Second
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Time
time-edit-placeholder = Select a time

date-time-edit-name = Date and time
date-time-edit-placeholder = Select date and time
date-time-edit-date-name = Date
date-time-edit-time-name = Time
date-time-edit-trigger-tooltip = Open calendar
date-range-edit-name = Date range
date-range-edit-placeholder = Select date range
date-range-edit-start-name = Start date
date-range-edit-end-name = End date
date-range-edit-trigger-tooltip = Open range calendar

# Validation feedback (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Auto-corrected to { $value }
validation-corrected-with-notes = Auto-corrected: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = day { $raw } → { $clamped } (last day of month)
validation-clamped-to-range = clamped to allowed range
validation-segment-year = year
validation-segment-month = month
validation-segment-day = day
validation-segment-hour = hour
validation-segment-minute = minute
validation-segment-second = second
validation-segment-value = value
date-edit-validation-not-a-date = Not a valid date
time-edit-validation-not-a-time = Not a valid time

# ── color picker ──
color-picker-name = Color picker
color-picker-hue-label = Hue
color-picker-saturation-label = Saturation
color-picker-value-label = Brightness
color-picker-alpha-label = Opacity
color-picker-red-label = Red
color-picker-green-label = Green
color-picker-blue-label = Blue
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Selected color
color-picker-current-color-readout = Selected color { $hex }
color-picker-swatches-name = Color presets
color-picker-swatch-label = Swatch { $hex }
color-picker-swatch-selected-suffix = , selected
color-picker-changed-announcement = Color changed to { $hex }
color-picker-done-label = Done
color-picker-cancel-label = Cancel
color-edit-trigger-name = Color { $hex }
color-edit-trigger-name-empty = Color, none
color-edit-trigger-tooltip = Open color picker
hex-color-input-invalid = Not a valid hex color (expected #RRGGBB)
hex-color-input-invalid-with-alpha = Not a valid hex color (expected #RRGGBB or #RRGGBBAA)
hex-color-input-corrected-shortform = Expanded { $raw } to { $value }
hex-color-input-corrected-uppercase = Normalized to { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
