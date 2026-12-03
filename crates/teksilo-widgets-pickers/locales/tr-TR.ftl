# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Turkish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/tr-TR.ftl says
# how an application registers and overrides it.

# Takvim / DateEdit / TimeEdit / DateTimeEdit. Bkz.
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# ve crates/teksilo-widgets-pickers/src/common/datetime/ altındaki ortak modüller.
calendar-month-long-january = Ocak
calendar-month-long-february = Şubat
calendar-month-long-march = Mart
calendar-month-long-april = Nisan
calendar-month-long-may = Mayıs
calendar-month-long-june = Haziran
calendar-month-long-july = Temmuz
calendar-month-long-august = Ağustos
calendar-month-long-september = Eylül
calendar-month-long-october = Ekim
calendar-month-long-november = Kasım
calendar-month-long-december = Aralık

calendar-month-short-january = Oca
calendar-month-short-february = Şub
calendar-month-short-march = Mar
calendar-month-short-april = Nis
calendar-month-short-may = May
calendar-month-short-june = Haz
calendar-month-short-july = Tem
calendar-month-short-august = Ağu
calendar-month-short-september = Eyl
calendar-month-short-october = Eki
calendar-month-short-november = Kas
calendar-month-short-december = Ara

calendar-weekday-long-monday = Pazartesi
calendar-weekday-long-tuesday = Salı
calendar-weekday-long-wednesday = Çarşamba
calendar-weekday-long-thursday = Perşembe
calendar-weekday-long-friday = Cuma
calendar-weekday-long-saturday = Cumartesi
calendar-weekday-long-sunday = Pazar

calendar-weekday-short-monday = Pzt
calendar-weekday-short-tuesday = Sal
calendar-weekday-short-wednesday = Çar
calendar-weekday-short-thursday = Per
calendar-weekday-short-friday = Cum
calendar-weekday-short-saturday = Cmt
calendar-weekday-short-sunday = Paz

calendar-weekday-narrow-monday = P
calendar-weekday-narrow-tuesday = S
calendar-weekday-narrow-wednesday = Ç
calendar-weekday-narrow-thursday = P
calendar-weekday-narrow-friday = C
calendar-weekday-narrow-saturday = C
calendar-weekday-narrow-sunday = P

calendar-button-previous-month = Önceki ay
calendar-button-next-month = Sonraki ay
calendar-button-previous-year = Önceki yıl
calendar-button-next-year = Sonraki yıl
calendar-button-today = Bugün
calendar-button-month-picker = Ay seç
calendar-button-year-picker = Yıl seç
calendar-week-number-column = Hafta
calendar-name = Takvim
calendar-months-grid-label = Aylar
calendar-years-grid-label = Yıllar
calendar-name-with-month = Takvim, { $month }
calendar-value-with-selection = { $focused } (seçilen: { $selection })
calendar-value-on-selection = { $date } (seçili)
calendar-date-range = { $start } – { $end }
calendar-decade = { $start }–{ $end }
calendar-range-status = Seçilen: { $start } – { $end }

date-edit-segment-year = Yıl
date-edit-segment-month = Ay
date-edit-segment-day = Gün
date-edit-calendar-button = Tarih seç
date-range-edit-dialog-name = Tarih aralığı seçin
date-edit-dialog-description = Enter tarihi seçer, Escape iptal eder.
date-range-edit-dialog-description = İlk günde ve ardından son günde Enter aralığı seçer. Escape iptal eder.
date-edit-committed = Tarih ayarlandı: { $date }
date-range-edit-committed = Aralık ayarlandı: { $start } ile { $end } arası
date-time-edit-committed = Tarih ve saat ayarlandı: { $value }
date-edit-trigger-tooltip = Takvimi aç
date-edit-name = Tarih
date-edit-placeholder = Bir tarih seçin

time-edit-segment-hour = Saat
time-edit-segment-minute = Dakika
time-edit-segment-second = Saniye
time-edit-segment-period = ÖÖ/ÖS
time-edit-period-am = ÖÖ
time-edit-period-pm = ÖS
time-edit-name = Saat
time-edit-placeholder = Bir saat seçin

date-time-edit-name = Tarih ve saat
date-time-edit-placeholder = Tarih ve saat seçin
date-time-edit-date-name = Tarih
date-time-edit-time-name = Saat
date-time-edit-trigger-tooltip = Takvimi aç
date-range-edit-name = Tarih aralığı
date-range-edit-placeholder = Tarih aralığı seçin
date-range-edit-start-name = Başlangıç tarihi
date-range-edit-end-name = Bitiş tarihi
date-range-edit-trigger-tooltip = Aralık takvimini aç

# Doğrulama geri bildirimi (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Otomatik düzeltildi: { $value }
validation-corrected-with-notes = Otomatik düzeltildi: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = gün { $raw } → { $clamped } (ayın son günü)
validation-clamped-to-range = izin verilen aralığa sınırlandı
validation-segment-year = yıl
validation-segment-month = ay
validation-segment-day = gün
validation-segment-hour = saat
validation-segment-minute = dakika
validation-segment-second = saniye
validation-segment-value = değer
date-edit-validation-not-a-date = Geçersiz tarih
time-edit-validation-not-a-time = Geçersiz saat

# ── renk seçici ──
color-picker-name = Renk seçici
color-picker-hue-label = Renk tonu
color-picker-saturation-label = Doygunluk
color-picker-value-label = Parlaklık
color-picker-alpha-label = Opaklık
color-picker-red-label = Kırmızı
color-picker-green-label = Yeşil
color-picker-blue-label = Mavi
color-picker-red-short = K
color-picker-green-short = Y
color-picker-blue-short = M
color-picker-alpha-short = A
color-picker-hue-short = T
color-picker-saturation-short = D
color-picker-value-short = P
color-picker-hex-label = Onaltılık
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Seçili renk
color-picker-current-color-readout = Seçili renk { $hex }
color-picker-swatches-name = Hazır renkler
color-picker-swatch-label = Renk örneği { $hex }
color-picker-swatch-selected-suffix = , seçili
color-picker-changed-announcement = Renk { $hex } olarak değiştirildi
color-picker-done-label = Bitti
color-picker-cancel-label = İptal
color-edit-trigger-name = Renk { $hex }
color-edit-trigger-name-empty = Renk, yok
color-edit-trigger-tooltip = Renk seçiciyi aç
hex-color-input-invalid = Geçersiz onaltılık renk kodu (beklenen: #RRGGBB)
hex-color-input-invalid-with-alpha = Geçersiz onaltılık renk kodu (beklenen: #RRGGBB veya #RRGGBBAA)
hex-color-input-corrected-shortform = Genişletildi: { $raw } → { $value }
hex-color-input-corrected-uppercase = Normalleştirildi: { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
