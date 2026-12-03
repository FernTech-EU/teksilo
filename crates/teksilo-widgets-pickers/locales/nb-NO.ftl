# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Norwegian Bokmal messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/nb-NO.ftl says
# how an application registers and overrides it.

# Kalender / DateEdit / TimeEdit / DateTimeEdit. Se
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# og fellesmodulene under crates/teksilo-widgets-pickers/src/common/datetime/.
# Måneds- og ukedagsnavn følger CLDR for nb i lang, kort og smal bredde.
calendar-month-long-january = januar
calendar-month-long-february = februar
calendar-month-long-march = mars
calendar-month-long-april = april
calendar-month-long-may = mai
calendar-month-long-june = juni
calendar-month-long-july = juli
calendar-month-long-august = august
calendar-month-long-september = september
calendar-month-long-october = oktober
calendar-month-long-november = november
calendar-month-long-december = desember

calendar-month-short-january = jan.
calendar-month-short-february = feb.
calendar-month-short-march = mars
calendar-month-short-april = apr.
calendar-month-short-may = mai
calendar-month-short-june = juni
calendar-month-short-july = juli
calendar-month-short-august = aug.
calendar-month-short-september = sep.
calendar-month-short-october = okt.
calendar-month-short-november = nov.
calendar-month-short-december = des.

calendar-weekday-long-monday = mandag
calendar-weekday-long-tuesday = tirsdag
calendar-weekday-long-wednesday = onsdag
calendar-weekday-long-thursday = torsdag
calendar-weekday-long-friday = fredag
calendar-weekday-long-saturday = lørdag
calendar-weekday-long-sunday = søndag

calendar-weekday-short-monday = man.
calendar-weekday-short-tuesday = tir.
calendar-weekday-short-wednesday = ons.
calendar-weekday-short-thursday = tor.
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
calendar-button-next-month = Neste måned
calendar-button-previous-year = Forrige år
calendar-button-next-year = Neste år
calendar-button-today = I dag
calendar-button-month-picker = Velg måned
calendar-button-year-picker = Velg år
calendar-week-number-column = Uke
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
date-edit-calendar-button = Velg dato
date-range-edit-dialog-name = Velg et datointervall
date-edit-dialog-description = Enter velger datoen, Escape avbryter.
date-range-edit-dialog-description = Enter på den første dagen og deretter på den siste velger intervallet. Escape avbryter.
date-edit-committed = Dato satt til { $date }
date-range-edit-committed = Intervall satt fra { $start } til { $end }
date-time-edit-committed = Dato og klokkeslett satt til { $value }
date-edit-trigger-tooltip = Åpne kalenderen
date-edit-name = Dato
date-edit-placeholder = Velg en dato

time-edit-segment-hour = Time
time-edit-segment-minute = Minutt
time-edit-segment-second = Sekund
time-edit-segment-period = a.m./p.m.
time-edit-period-am = a.m.
time-edit-period-pm = p.m.
time-edit-name = Klokkeslett
time-edit-placeholder = Velg et klokkeslett

date-time-edit-name = Dato og klokkeslett
date-time-edit-placeholder = Velg dato og klokkeslett
date-time-edit-date-name = Dato
date-time-edit-time-name = Klokkeslett
date-time-edit-trigger-tooltip = Åpne kalenderen
date-range-edit-name = Datointervall
date-range-edit-placeholder = Velg datointervall
date-range-edit-start-name = Startdato
date-range-edit-end-name = Sluttdato
date-range-edit-trigger-tooltip = Åpne intervallkalenderen

# Validering (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Rettet automatisk til { $value }
validation-corrected-with-notes = Rettet automatisk: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = dag { $raw } → { $clamped } (siste dag i måneden)
validation-clamped-to-range = justert til tillatt område
validation-segment-year = år
validation-segment-month = måned
validation-segment-day = dag
validation-segment-hour = time
validation-segment-minute = minutt
validation-segment-second = sekund
validation-segment-value = verdi
date-edit-validation-not-a-date = Ugyldig dato
time-edit-validation-not-a-time = Ugyldig klokkeslett

# ── fargevelger ──
color-picker-name = Fargevelger
color-picker-hue-label = Fargetone
color-picker-saturation-label = Metning
color-picker-value-label = Lysstyrke
color-picker-alpha-label = Dekkevne
color-picker-red-label = Rød
color-picker-green-label = Grønn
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
color-picker-current-color-label = Valgt farge
color-picker-current-color-readout = Valgt farge { $hex }
color-picker-swatches-name = Forhåndsvalgte farger
color-picker-swatch-label = Fargeprøve { $hex }
color-picker-swatch-selected-suffix = , valgt
color-picker-changed-announcement = Fargen er endret til { $hex }
color-picker-done-label = Ferdig
color-picker-cancel-label = Avbryt
color-edit-trigger-name = Farge { $hex }
color-edit-trigger-name-empty = Farge, ingen
color-edit-trigger-tooltip = Åpne fargevelgeren
hex-color-input-invalid = Ugyldig heksadesimal farge (forventet #RRGGBB)
hex-color-input-invalid-with-alpha = Ugyldig heksadesimal farge (forventet #RRGGBB eller #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } utvidet til { $value }
hex-color-input-corrected-uppercase = Normalisert til { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
