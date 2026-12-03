# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Swedish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/sv-SE.ftl says
# how an application registers and overrides it.

# Kalender / DateEdit / TimeEdit / DateTimeEdit. Se
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# och de gemensamma modulerna under crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = januari
calendar-month-long-february = februari
calendar-month-long-march = mars
calendar-month-long-april = april
calendar-month-long-may = maj
calendar-month-long-june = juni
calendar-month-long-july = juli
calendar-month-long-august = augusti
calendar-month-long-september = september
calendar-month-long-october = oktober
calendar-month-long-november = november
calendar-month-long-december = december

calendar-month-short-january = jan.
calendar-month-short-february = feb.
calendar-month-short-march = mars
calendar-month-short-april = apr.
calendar-month-short-may = maj
calendar-month-short-june = juni
calendar-month-short-july = juli
calendar-month-short-august = aug.
calendar-month-short-september = sep.
calendar-month-short-october = okt.
calendar-month-short-november = nov.
calendar-month-short-december = dec.

calendar-weekday-long-monday = måndag
calendar-weekday-long-tuesday = tisdag
calendar-weekday-long-wednesday = onsdag
calendar-weekday-long-thursday = torsdag
calendar-weekday-long-friday = fredag
calendar-weekday-long-saturday = lördag
calendar-weekday-long-sunday = söndag

calendar-weekday-short-monday = mån
calendar-weekday-short-tuesday = tis
calendar-weekday-short-wednesday = ons
calendar-weekday-short-thursday = tors
calendar-weekday-short-friday = fre
calendar-weekday-short-saturday = lör
calendar-weekday-short-sunday = sön

calendar-weekday-narrow-monday = M
calendar-weekday-narrow-tuesday = T
calendar-weekday-narrow-wednesday = O
calendar-weekday-narrow-thursday = T
calendar-weekday-narrow-friday = F
calendar-weekday-narrow-saturday = L
calendar-weekday-narrow-sunday = S

calendar-button-previous-month = Föregående månad
calendar-button-next-month = Nästa månad
calendar-button-previous-year = Föregående år
calendar-button-next-year = Nästa år
calendar-button-today = Idag
calendar-button-month-picker = Välj månad
calendar-button-year-picker = Välj år
calendar-week-number-column = V.
calendar-name = Kalender
calendar-months-grid-label = Månader
calendar-years-grid-label = År
calendar-name-with-month = Kalender, { $month }
calendar-value-with-selection = { $focused } (valt: { $selection })
calendar-value-on-selection = { $date } (vald)
calendar-date-range = från { $start } till { $end }
calendar-decade = från { $start } till { $end }
calendar-range-status = Valt: { $start } – { $end }

date-edit-segment-year = År
date-edit-segment-month = Månad
date-edit-segment-day = Dag
date-edit-calendar-button = Välj datum
date-range-edit-dialog-name = Välj ett datumintervall
date-edit-dialog-description = Retur väljer datumet, Escape avbryter.
date-range-edit-dialog-description = Retur på den första dagen och sedan på den sista väljer intervallet. Escape avbryter.
date-edit-committed = Datum satt till { $date }
date-range-edit-committed = Intervall satt från { $start } till { $end }
date-time-edit-committed = Datum och tid satta till { $value }
date-edit-trigger-tooltip = Öppna kalendern
date-edit-name = Datum
date-edit-placeholder = Välj ett datum

time-edit-segment-hour = Timme
time-edit-segment-minute = Minut
time-edit-segment-second = Sekund
time-edit-segment-period = fm/em
time-edit-period-am = fm
time-edit-period-pm = em
time-edit-name = Tid
time-edit-placeholder = Välj en tid

date-time-edit-name = Datum och tid
date-time-edit-placeholder = Välj datum och tid
date-time-edit-date-name = Datum
date-time-edit-time-name = Tid
date-time-edit-trigger-tooltip = Öppna kalendern
date-range-edit-name = Datumintervall
date-range-edit-placeholder = Välj datumintervall
date-range-edit-start-name = Startdatum
date-range-edit-end-name = Slutdatum
date-range-edit-trigger-tooltip = Öppna intervallkalendern

# Valideringsåterkoppling (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Rättat automatiskt till { $value }
validation-corrected-with-notes = Rättat automatiskt: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = dag { $raw } → { $clamped } (månadens sista dag)
validation-clamped-to-range = begränsat till tillåtet intervall
validation-segment-year = år
validation-segment-month = månad
validation-segment-day = dag
validation-segment-hour = timme
validation-segment-minute = minut
validation-segment-second = sekund
validation-segment-value = värde
date-edit-validation-not-a-date = Ogiltigt datum
time-edit-validation-not-a-time = Ogiltig tid

# ── färgväljare ──
color-picker-name = Färgväljare
color-picker-hue-label = Nyans
color-picker-saturation-label = Mättnad
color-picker-value-label = Ljusstyrka
color-picker-alpha-label = Opacitet
color-picker-red-label = Röd
color-picker-green-label = Grön
color-picker-blue-label = Blå
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = N
color-picker-saturation-short = M
color-picker-value-short = L
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Vald färg
color-picker-current-color-readout = Vald färg { $hex }
color-picker-swatches-name = Färgförval
color-picker-swatch-label = Färgruta { $hex }
color-picker-swatch-selected-suffix = , vald
color-picker-changed-announcement = Färgen ändrades till { $hex }
color-picker-done-label = Klar
color-picker-cancel-label = Avbryt
color-edit-trigger-name = Färg { $hex }
color-edit-trigger-name-empty = Färg, ingen
color-edit-trigger-tooltip = Öppna färgväljaren
hex-color-input-invalid = Ogiltig hexadecimal färgkod (förväntat #RRGGBB)
hex-color-input-invalid-with-alpha = Ogiltig hexadecimal färgkod (förväntat #RRGGBB eller #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } utökades till { $value }
hex-color-input-corrected-uppercase = Normaliserat till { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
