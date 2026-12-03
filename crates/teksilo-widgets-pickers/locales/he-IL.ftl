# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Hebrew messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/he-IL.ftl says
# how an application registers and overrides it.

# לוח שנה / DateEdit / TimeEdit / DateTimeEdit. ראו
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# ואת המודולים המשותפים תחת crates/teksilo-widgets-pickers/src/common/datetime/.
# שמות החודשים והימים לפי CLDR עבור he.
calendar-month-long-january = ינואר
calendar-month-long-february = פברואר
calendar-month-long-march = מרץ
calendar-month-long-april = אפריל
calendar-month-long-may = מאי
calendar-month-long-june = יוני
calendar-month-long-july = יולי
calendar-month-long-august = אוגוסט
calendar-month-long-september = ספטמבר
calendar-month-long-october = אוקטובר
calendar-month-long-november = נובמבר
calendar-month-long-december = דצמבר

calendar-month-short-january = ינו׳
calendar-month-short-february = פבר׳
calendar-month-short-march = מרץ
calendar-month-short-april = אפר׳
calendar-month-short-may = מאי
calendar-month-short-june = יוני
calendar-month-short-july = יולי
calendar-month-short-august = אוג׳
calendar-month-short-september = ספט׳
calendar-month-short-october = אוק׳
calendar-month-short-november = נוב׳
calendar-month-short-december = דצמ׳

calendar-weekday-long-monday = יום שני
calendar-weekday-long-tuesday = יום שלישי
calendar-weekday-long-wednesday = יום רביעי
calendar-weekday-long-thursday = יום חמישי
calendar-weekday-long-friday = יום שישי
calendar-weekday-long-saturday = יום שבת
calendar-weekday-long-sunday = יום ראשון

calendar-weekday-short-monday = יום ב׳
calendar-weekday-short-tuesday = יום ג׳
calendar-weekday-short-wednesday = יום ד׳
calendar-weekday-short-thursday = יום ה׳
calendar-weekday-short-friday = יום ו׳
calendar-weekday-short-saturday = שבת
calendar-weekday-short-sunday = יום א׳

calendar-weekday-narrow-monday = ב׳
calendar-weekday-narrow-tuesday = ג׳
calendar-weekday-narrow-wednesday = ד׳
calendar-weekday-narrow-thursday = ה׳
calendar-weekday-narrow-friday = ו׳
calendar-weekday-narrow-saturday = ש׳
calendar-weekday-narrow-sunday = א׳

calendar-button-previous-month = החודש הקודם
calendar-button-next-month = החודש הבא
calendar-button-previous-year = השנה הקודמת
calendar-button-next-year = השנה הבאה
calendar-button-today = היום
calendar-button-month-picker = בחירת חודש
calendar-button-year-picker = בחירת שנה
calendar-week-number-column = שבוע
calendar-name = לוח שנה
calendar-months-grid-label = חודשים
calendar-years-grid-label = שנים
calendar-name-with-month = לוח שנה, { $month }
calendar-value-with-selection = { $focused } (נבחר: { $selection })
calendar-value-on-selection = { $date } (נבחר)
calendar-date-range = { $start } עד { $end }
calendar-decade = { $start } עד { $end }
calendar-range-status = נבחר: { $start } – { $end }

date-edit-segment-year = שנה
date-edit-segment-month = חודש
date-edit-segment-day = יום
date-edit-calendar-button = בחירת תאריך
date-range-edit-dialog-name = בחירת טווח תאריכים
date-edit-dialog-description = Enter בוחר את התאריך, Escape מבטל.
date-range-edit-dialog-description = Enter על היום הראשון ואחר כך על האחרון בוחר את הטווח. Escape מבטל.
date-edit-committed = התאריך נקבע: { $date }
date-range-edit-committed = הטווח נקבע מתאריך { $start } עד { $end }
date-time-edit-committed = התאריך והשעה נקבעו: { $value }
date-edit-trigger-tooltip = פתיחת לוח השנה
date-edit-name = תאריך
date-edit-placeholder = יש לבחור תאריך

time-edit-segment-hour = שעה
time-edit-segment-minute = דקה
time-edit-segment-second = שנייה
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = שעה
time-edit-placeholder = יש לבחור שעה

date-time-edit-name = תאריך ושעה
date-time-edit-placeholder = יש לבחור תאריך ושעה
date-time-edit-date-name = תאריך
date-time-edit-time-name = שעה
date-time-edit-trigger-tooltip = פתיחת לוח השנה
date-range-edit-name = טווח תאריכים
date-range-edit-placeholder = יש לבחור טווח תאריכים
date-range-edit-start-name = תאריך התחלה
date-range-edit-end-name = תאריך סיום
date-range-edit-trigger-tooltip = פתיחת לוח השנה לבחירת טווח

# משוב אימות (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = תוקן אוטומטית ל-{ $value }
validation-corrected-with-notes = תוקן אוטומטית: { $notes }
validation-segment-clamped = { $segment } { $raw } ← { $clamped }
validation-day-clamped-to-month = יום { $raw } ← { $clamped } (היום האחרון בחודש)
validation-clamped-to-range = הוגבל לטווח המותר
validation-segment-year = שנה
validation-segment-month = חודש
validation-segment-day = יום
validation-segment-hour = שעה
validation-segment-minute = דקה
validation-segment-second = שנייה
validation-segment-value = ערך
date-edit-validation-not-a-date = תאריך לא תקין
time-edit-validation-not-a-time = שעה לא תקינה

# ── בורר הצבעים ──
color-picker-name = בורר צבעים
color-picker-hue-label = גוון
color-picker-saturation-label = רוויה
color-picker-value-label = בהירות
color-picker-alpha-label = אטימות
color-picker-red-label = אדום
color-picker-green-label = ירוק
color-picker-blue-label = כחול
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = הצבע הנבחר
color-picker-current-color-readout = הצבע הנבחר { $hex }
color-picker-swatches-name = צבעים מוגדרים מראש
color-picker-swatch-label = דוגמית { $hex }
color-picker-swatch-selected-suffix = , נבחרה
color-picker-changed-announcement = הצבע שונה ל-{ $hex }
color-picker-done-label = סיום
color-picker-cancel-label = ביטול
color-edit-trigger-name = צבע { $hex }
color-edit-trigger-name-empty = צבע, ללא
color-edit-trigger-tooltip = פתיחת בורר הצבעים
hex-color-input-invalid = קוד צבע הקסדצימלי לא תקין (נדרש #RRGGBB)
hex-color-input-invalid-with-alpha = קוד צבע הקסדצימלי לא תקין (נדרש #RRGGBB או #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } הורחב ל-{ $value }
hex-color-input-corrected-uppercase = תוקן ל-{ $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
