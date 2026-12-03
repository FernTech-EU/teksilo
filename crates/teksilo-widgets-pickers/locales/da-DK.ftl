# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Danish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/da-DK.ftl says
# how an application registers and overrides it.

# Kalender / DateEdit / TimeEdit / DateTimeEdit. Se
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# og fællesmodulerne under crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = januar
calendar-month-long-february = februar
calendar-month-long-march = marts
calendar-month-long-april = april
calendar-month-long-may = maj
calendar-month-long-june = juni
calendar-month-long-july = juli
calendar-month-long-august = august
calendar-month-long-september = september
calendar-month-long-october = oktober
calendar-month-long-november = november
calendar-month-long-december = december

calendar-month-short-january = jan.
calendar-month-short-february = feb.
calendar-month-short-march = mar.
calendar-month-short-april = apr.
calendar-month-short-may = maj
calendar-month-short-june = jun.
calendar-month-short-july = jul.
calendar-month-short-august = aug.
calendar-month-short-september = sep.
calendar-month-short-october = okt.
calendar-month-short-november = nov.
calendar-month-short-december = dec.

calendar-weekday-long-monday = mandag
calendar-weekday-long-tuesday = tirsdag
calendar-weekday-long-wednesday = onsdag
calendar-weekday-long-thursday = torsdag
calendar-weekday-long-friday = fredag
calendar-weekday-long-saturday = lørdag
calendar-weekday-long-sunday = søndag

calendar-weekday-short-monday = man.
calendar-weekday-short-tuesday = tirs.
calendar-weekday-short-wednesday = ons.
calendar-weekday-short-thursday = tors.
calendar-weekday-short-friday = fre.
calendar-weekday-short-saturday = lør.
calendar-weekday-short-sunday = søn.

calendar-weekday-narrow-monday = M
calendar-weekday-narrow-tuesday = T
calendar-weekday-narrow-wednesday = O
calendar-weekday-narrow-thursday = T
calendar-weekday-narrow-friday = F
calendar-weekday-narrow-saturday = L
calendar-weekday-narrow-sunday = S

calendar-button-previous-month = Forrige måned
calendar-button-next-month = Næste måned
calendar-button-previous-year = Forrige år
calendar-button-next-year = Næste år
calendar-button-today = I dag
calendar-button-month-picker = Vælg måned
calendar-button-year-picker = Vælg år
calendar-week-number-column = Uge
calendar-name = Kalender
calendar-months-grid-label = Måneder
calendar-years-grid-label = År
calendar-name-with-month = Kalender, { $month }
calendar-value-with-selection = { $focused } (valgt: { $selection })
calendar-value-on-selection = { $date } (valgt)
calendar-date-range = fra { $start } til { $end }
calendar-decade = fra { $start } til { $end }
calendar-range-status = Valgt: { $start } – { $end }

date-edit-segment-year = År
date-edit-segment-month = Måned
date-edit-segment-day = Dag
date-edit-calendar-button = Vælg dato
date-range-edit-dialog-name = Vælg et datointerval
date-edit-dialog-description = Enter vælger datoen, Escape annullerer.
date-range-edit-dialog-description = Enter på den første dag og derefter på den sidste vælger intervallet. Escape annullerer.
date-edit-committed = Dato sat til { $date }
date-range-edit-committed = Interval sat fra { $start } til { $end }
date-time-edit-committed = Dato og klokkeslæt sat til { $value }
date-edit-trigger-tooltip = Åbn kalender
date-edit-name = Dato
date-edit-placeholder = Vælg en dato

time-edit-segment-hour = Time
time-edit-segment-minute = Minut
time-edit-segment-second = Sekund
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Klokkeslæt
time-edit-placeholder = Vælg et klokkeslæt

date-time-edit-name = Dato og klokkeslæt
date-time-edit-placeholder = Vælg dato og klokkeslæt
date-time-edit-date-name = Dato
date-time-edit-time-name = Klokkeslæt
date-time-edit-trigger-tooltip = Åbn kalender
date-range-edit-name = Datointerval
date-range-edit-placeholder = Vælg datointerval
date-range-edit-start-name = Startdato
date-range-edit-end-name = Slutdato
date-range-edit-trigger-tooltip = Åbn intervalkalender

# Valideringsbeskeder (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Rettet automatisk til { $value }
validation-corrected-with-notes = Rettet automatisk: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = dag { $raw } → { $clamped } (sidste dag i måneden)
validation-clamped-to-range = begrænset til det tilladte interval
validation-segment-year = år
validation-segment-month = måned
validation-segment-day = dag
validation-segment-hour = time
validation-segment-minute = minut
validation-segment-second = sekund
validation-segment-value = værdi
date-edit-validation-not-a-date = Ugyldig dato
time-edit-validation-not-a-time = Ugyldigt klokkeslæt

# ── farvevælger ──
color-picker-name = Farvevælger
color-picker-hue-label = Farvetone
color-picker-saturation-label = Mætning
color-picker-value-label = Lysstyrke
color-picker-alpha-label = Uigennemsigtighed
color-picker-red-label = Rød
color-picker-green-label = Grøn
color-picker-blue-label = Blå
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = F
color-picker-saturation-short = M
color-picker-value-short = L
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Valgt farve
color-picker-current-color-readout = Valgt farve { $hex }
color-picker-swatches-name = Foruddefinerede farver
color-picker-swatch-label = Farveprøve { $hex }
color-picker-swatch-selected-suffix = , valgt
color-picker-changed-announcement = Farve ændret til { $hex }
color-picker-done-label = Færdig
color-picker-cancel-label = Annuller
color-edit-trigger-name = Farve { $hex }
color-edit-trigger-name-empty = Farve, ingen
color-edit-trigger-tooltip = Åbn farvevælger
hex-color-input-invalid = Ugyldig hexadecimal farve (forventet #RRGGBB)
hex-color-input-invalid-with-alpha = Ugyldig hexadecimal farve (forventet #RRGGBB eller #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } udvidet til { $value }
hex-color-input-corrected-uppercase = Normaliseret til { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
