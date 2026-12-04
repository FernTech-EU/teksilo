# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Arabic messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ar-SA.ftl says
# how an application registers and overrides it.

# التقويم / DateEdit / TimeEdit / DateTimeEdit. انظر
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# والوحدات المشتركة تحت crates/teksilo-widgets-pickers/src/common/datetime/.
# أسماء الأشهر والأيام مطابقة لبيانات CLDR للعربية؛ الصيغة المختصرة في
# العربية مطابقة للصيغة الطويلة وفق CLDR.
calendar-month-long-january = يناير
calendar-month-long-february = فبراير
calendar-month-long-march = مارس
calendar-month-long-april = أبريل
calendar-month-long-may = مايو
calendar-month-long-june = يونيو
calendar-month-long-july = يوليو
calendar-month-long-august = أغسطس
calendar-month-long-september = سبتمبر
calendar-month-long-october = أكتوبر
calendar-month-long-november = نوفمبر
calendar-month-long-december = ديسمبر

calendar-month-short-january = يناير
calendar-month-short-february = فبراير
calendar-month-short-march = مارس
calendar-month-short-april = أبريل
calendar-month-short-may = مايو
calendar-month-short-june = يونيو
calendar-month-short-july = يوليو
calendar-month-short-august = أغسطس
calendar-month-short-september = سبتمبر
calendar-month-short-october = أكتوبر
calendar-month-short-november = نوفمبر
calendar-month-short-december = ديسمبر

calendar-weekday-long-monday = الاثنين
calendar-weekday-long-tuesday = الثلاثاء
calendar-weekday-long-wednesday = الأربعاء
calendar-weekday-long-thursday = الخميس
calendar-weekday-long-friday = الجمعة
calendar-weekday-long-saturday = السبت
calendar-weekday-long-sunday = الأحد

calendar-weekday-short-monday = الاثنين
calendar-weekday-short-tuesday = الثلاثاء
calendar-weekday-short-wednesday = الأربعاء
calendar-weekday-short-thursday = الخميس
calendar-weekday-short-friday = الجمعة
calendar-weekday-short-saturday = السبت
calendar-weekday-short-sunday = الأحد

calendar-weekday-narrow-monday = ن
calendar-weekday-narrow-tuesday = ث
calendar-weekday-narrow-wednesday = ر
calendar-weekday-narrow-thursday = خ
calendar-weekday-narrow-friday = ج
calendar-weekday-narrow-saturday = س
calendar-weekday-narrow-sunday = ح

calendar-button-previous-month = الشهر السابق
calendar-button-next-month = الشهر التالي
calendar-button-previous-year = السنة السابقة
calendar-button-next-year = السنة التالية
calendar-button-today = اليوم
calendar-button-month-picker = اختيار الشهر
calendar-button-year-picker = اختيار السنة
calendar-week-number-column = أسبوع
calendar-name = التقويم
calendar-months-grid-label = الأشهر
calendar-years-grid-label = السنوات
calendar-name-with-month = التقويم، { $month }
calendar-value-with-selection = { $focused } (المحدَّد: { $selection })
calendar-value-on-selection = { $date } (المحدَّد)
calendar-date-range = من { $start } إلى { $end }
calendar-decade = من { $start } إلى { $end }
calendar-range-status = المحدَّد: { $start } – { $end }

date-edit-segment-year = السنة
date-edit-segment-month = الشهر
date-edit-segment-day = اليوم
date-edit-calendar-button = اختيار التاريخ
date-range-edit-dialog-name = اختيار نطاق تاريخ
date-edit-dialog-description = Enter يختار التاريخ، وEscape يلغي.
date-range-edit-dialog-description = اضغط Enter على اليوم الأول ثم على الأخير لاختيار النطاق. Escape يلغي.
date-edit-committed = تم تعيين التاريخ إلى { $date }
date-range-edit-committed = تم تعيين النطاق من { $start } إلى { $end }
date-time-edit-committed = تم تعيين التاريخ والوقت إلى { $value }
date-edit-trigger-tooltip = فتح التقويم
date-edit-name = التاريخ
date-edit-placeholder = حدّد تاريخًا

time-edit-segment-hour = الساعة
time-edit-segment-minute = الدقيقة
time-edit-segment-second = الثانية
time-edit-segment-period = ص/م
time-edit-period-am = ص
time-edit-period-pm = م
time-edit-name = الوقت
time-edit-placeholder = حدّد وقتًا

date-time-edit-name = التاريخ والوقت
date-time-edit-placeholder = حدّد التاريخ والوقت
date-time-edit-date-name = التاريخ
date-time-edit-time-name = الوقت
date-time-edit-trigger-tooltip = فتح التقويم
date-range-edit-name = نطاق التواريخ
date-range-edit-placeholder = حدّد نطاق التواريخ
date-range-edit-start-name = تاريخ البداية
date-range-edit-end-name = تاريخ النهاية
date-range-edit-trigger-tooltip = فتح تقويم النطاق

# ملاحظات التحقق من الإدخال (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = تم التصحيح تلقائيًا إلى { $value }
validation-corrected-with-notes = تم التصحيح تلقائيًا: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = اليوم { $raw } → { $clamped } (آخر يوم في الشهر)
validation-clamped-to-range = تم حصره ضمن النطاق المسموح به
validation-segment-year = السنة
validation-segment-month = الشهر
validation-segment-day = اليوم
validation-segment-hour = الساعة
validation-segment-minute = الدقيقة
validation-segment-second = الثانية
validation-segment-value = القيمة
date-edit-validation-not-a-date = تاريخ غير صالح
time-edit-validation-not-a-time = وقت غير صالح

# ── منتقي الألوان ──
color-picker-name = منتقي الألوان
color-picker-hue-label = تدرج اللون
color-picker-saturation-label = التشبع
color-picker-value-label = السطوع
color-picker-alpha-label = العتامة
color-picker-red-label = أحمر
color-picker-green-label = أخضر
color-picker-blue-label = أزرق
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = سداسي عشري
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = اللون المحدَّد
color-picker-current-color-readout = اللون المحدَّد { $hex }
color-picker-swatches-name = ألوان معدّة مسبقًا
color-picker-swatch-label = عينة لون { $hex }
color-picker-swatch-selected-suffix = ، محدَّدة
color-picker-changed-announcement = تم تغيير اللون إلى { $hex }
color-picker-done-label = تم
color-picker-cancel-label = إلغاء
color-edit-trigger-name = اللون { $hex }
color-edit-trigger-name-empty = اللون، بلا تحديد
color-edit-trigger-tooltip = فتح منتقي الألوان
hex-color-input-invalid = رمز لون سداسي عشري غير صالح (المتوقع #RRGGBB)
hex-color-input-invalid-with-alpha = رمز لون سداسي عشري غير صالح (المتوقع #RRGGBB أو #RRGGBBAA)
hex-color-input-corrected-shortform = تم توسيع { $raw } إلى { $value }
hex-color-input-corrected-uppercase = تم التوحيد إلى { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
