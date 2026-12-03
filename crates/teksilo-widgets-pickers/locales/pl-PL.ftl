# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Polish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/pl-PL.ftl says
# how an application registers and overrides it.

# Kalendarz / DateEdit / TimeEdit / DateTimeEdit. Zobacz
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# oraz wspólne moduły w crates/teksilo-widgets-pickers/src/common/datetime/.
# Nazwy miesięcy i dni tygodnia w formie samodzielnej (CLDR stand-alone).
calendar-month-long-january = styczeń
calendar-month-long-february = luty
calendar-month-long-march = marzec
calendar-month-long-april = kwiecień
calendar-month-long-may = maj
calendar-month-long-june = czerwiec
calendar-month-long-july = lipiec
calendar-month-long-august = sierpień
calendar-month-long-september = wrzesień
calendar-month-long-october = październik
calendar-month-long-november = listopad
calendar-month-long-december = grudzień

calendar-month-short-january = sty
calendar-month-short-february = lut
calendar-month-short-march = mar
calendar-month-short-april = kwi
calendar-month-short-may = maj
calendar-month-short-june = cze
calendar-month-short-july = lip
calendar-month-short-august = sie
calendar-month-short-september = wrz
calendar-month-short-october = paź
calendar-month-short-november = lis
calendar-month-short-december = gru

calendar-weekday-long-monday = poniedziałek
calendar-weekday-long-tuesday = wtorek
calendar-weekday-long-wednesday = środa
calendar-weekday-long-thursday = czwartek
calendar-weekday-long-friday = piątek
calendar-weekday-long-saturday = sobota
calendar-weekday-long-sunday = niedziela

calendar-weekday-short-monday = pon.
calendar-weekday-short-tuesday = wt.
calendar-weekday-short-wednesday = śr.
calendar-weekday-short-thursday = czw.
calendar-weekday-short-friday = pt.
calendar-weekday-short-saturday = sob.
calendar-weekday-short-sunday = niedz.

calendar-weekday-narrow-monday = P
calendar-weekday-narrow-tuesday = W
calendar-weekday-narrow-wednesday = Ś
calendar-weekday-narrow-thursday = C
calendar-weekday-narrow-friday = P
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = N

calendar-button-previous-month = Poprzedni miesiąc
calendar-button-next-month = Następny miesiąc
calendar-button-previous-year = Poprzedni rok
calendar-button-next-year = Następny rok
calendar-button-today = Dzisiaj
calendar-button-month-picker = Wybierz miesiąc
calendar-button-year-picker = Wybierz rok
calendar-week-number-column = Tydz.
calendar-name = Kalendarz
calendar-months-grid-label = Miesiące
calendar-years-grid-label = Lata
calendar-name-with-month = Kalendarz, { $month }
calendar-value-with-selection = { $focused } (zaznaczono: { $selection })
calendar-value-on-selection = { $date } (zaznaczono)
calendar-date-range = { $start } – { $end }
calendar-decade = od { $start } do { $end }
calendar-range-status = Zaznaczono: { $start } – { $end }

date-edit-segment-year = Rok
date-edit-segment-month = Miesiąc
date-edit-segment-day = Dzień
date-edit-calendar-button = Wybierz datę
date-range-edit-dialog-name = Wybierz zakres dat
date-edit-dialog-description = Enter wybiera datę, Escape anuluje.
date-range-edit-dialog-description = Enter na pierwszym dniu, a potem na ostatnim wybiera zakres. Escape anuluje.
date-edit-committed = Ustawiono datę: { $date }
date-range-edit-committed = Ustawiono zakres od { $start } do { $end }
date-time-edit-committed = Ustawiono datę i godzinę: { $value }
date-edit-trigger-tooltip = Otwórz kalendarz
date-edit-name = Data
date-edit-placeholder = Wybierz datę

time-edit-segment-hour = Godzina
time-edit-segment-minute = Minuta
time-edit-segment-second = Sekunda
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Godzina
time-edit-placeholder = Wybierz godzinę

date-time-edit-name = Data i godzina
date-time-edit-placeholder = Wybierz datę i godzinę
date-time-edit-date-name = Data
date-time-edit-time-name = Godzina
date-time-edit-trigger-tooltip = Otwórz kalendarz
date-range-edit-name = Zakres dat
date-range-edit-placeholder = Wybierz zakres dat
date-range-edit-start-name = Data początkowa
date-range-edit-end-name = Data końcowa
date-range-edit-trigger-tooltip = Otwórz kalendarz zakresu

# Komunikaty walidacji (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Poprawiono na { $value }
validation-corrected-with-notes = Poprawiono: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = dzień { $raw } → { $clamped } (ostatni dzień miesiąca)
validation-clamped-to-range = ograniczono do dozwolonego zakresu
validation-segment-year = rok
validation-segment-month = miesiąc
validation-segment-day = dzień
validation-segment-hour = godzina
validation-segment-minute = minuta
validation-segment-second = sekunda
validation-segment-value = wartość
date-edit-validation-not-a-date = Nieprawidłowa data
time-edit-validation-not-a-time = Nieprawidłowa godzina

# ── wybór koloru ──
color-picker-name = Wybór koloru
color-picker-hue-label = Odcień
color-picker-saturation-label = Nasycenie
color-picker-value-label = Jasność
color-picker-alpha-label = Krycie
color-picker-red-label = Czerwony
color-picker-green-label = Zielony
color-picker-blue-label = Niebieski
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Wybrany kolor
color-picker-current-color-readout = Wybrany kolor { $hex }
color-picker-swatches-name = Predefiniowane kolory
color-picker-swatch-label = Próbka { $hex }
color-picker-swatch-selected-suffix = , wybrana
color-picker-changed-announcement = Kolor zmieniony na { $hex }
color-picker-done-label = Gotowe
color-picker-cancel-label = Anuluj
color-edit-trigger-name = Kolor { $hex }
color-edit-trigger-name-empty = Kolor, brak
color-edit-trigger-tooltip = Otwórz wybór koloru
hex-color-input-invalid = Nieprawidłowy kolor szesnastkowy (oczekiwano #RRGGBB)
hex-color-input-invalid-with-alpha = Nieprawidłowy kolor szesnastkowy (oczekiwano #RRGGBB lub #RRGGBBAA)
hex-color-input-corrected-shortform = Rozwinięto { $raw } do { $value }
hex-color-input-corrected-uppercase = Znormalizowano do { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
