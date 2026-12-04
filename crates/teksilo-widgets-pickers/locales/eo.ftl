# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Esperanto messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/eo.ftl says
# how an application registers and overrides it.

# Calendar / DateEdit / TimeEdit / DateTimeEdit.
calendar-month-long-january = januaro
calendar-month-long-february = februaro
calendar-month-long-march = marto
calendar-month-long-april = aprilo
calendar-month-long-may = majo
calendar-month-long-june = junio
calendar-month-long-july = julio
calendar-month-long-august = aŭgusto
calendar-month-long-september = septembro
calendar-month-long-october = oktobro
calendar-month-long-november = novembro
calendar-month-long-december = decembro

calendar-month-short-january = jan
calendar-month-short-february = feb
calendar-month-short-march = mar
calendar-month-short-april = apr
calendar-month-short-may = maj
calendar-month-short-june = jun
calendar-month-short-july = jul
calendar-month-short-august = aŭg
calendar-month-short-september = sep
calendar-month-short-october = okt
calendar-month-short-november = nov
calendar-month-short-december = dec

calendar-weekday-long-monday = lundo
calendar-weekday-long-tuesday = mardo
calendar-weekday-long-wednesday = merkredo
calendar-weekday-long-thursday = ĵaŭdo
calendar-weekday-long-friday = vendredo
calendar-weekday-long-saturday = sabato
calendar-weekday-long-sunday = dimanĉo

calendar-weekday-short-monday = lun
calendar-weekday-short-tuesday = mar
calendar-weekday-short-wednesday = mer
calendar-weekday-short-thursday = ĵaŭ
calendar-weekday-short-friday = ven
calendar-weekday-short-saturday = sab
calendar-weekday-short-sunday = dim

calendar-weekday-narrow-monday = L
calendar-weekday-narrow-tuesday = M
calendar-weekday-narrow-wednesday = M
calendar-weekday-narrow-thursday = Ĵ
calendar-weekday-narrow-friday = V
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = D

calendar-button-previous-month = Antaŭa monato
calendar-button-next-month = Sekva monato
calendar-button-previous-year = Antaŭa jaro
calendar-button-next-year = Sekva jaro
calendar-button-today = Hodiaŭ
calendar-button-month-picker = Elekti monaton
calendar-button-year-picker = Elekti jaron
calendar-week-number-column = Semajno
calendar-name = Kalendaro
calendar-months-grid-label = Monatoj
calendar-years-grid-label = Jaroj
calendar-name-with-month = Kalendaro, { $month }
calendar-value-with-selection = { $focused } (elektita: { $selection })
calendar-value-on-selection = { $date } (elektita)
calendar-date-range = de { $start } ĝis { $end }
calendar-decade = de { $start } ĝis { $end }
calendar-range-status = Elektita: { $start } – { $end }

date-edit-segment-year = Jaro
date-edit-segment-month = Monato
date-edit-segment-day = Tago
date-edit-calendar-button = Elekti daton
date-range-edit-dialog-name = Elekti datintervalon
date-edit-dialog-description = Enigo elektas la daton, Esk nuligas.
date-range-edit-dialog-description = Enigo sur la unua tago, poste sur la lasta, elektas la intervalon. Esk nuligas.
date-edit-committed = Dato agordita al { $date }
date-range-edit-committed = Intervalo agordita de { $start } ĝis { $end }
date-time-edit-committed = Dato kaj horo agorditaj al { $value }
date-edit-trigger-tooltip = Malfermi kalendaron
date-edit-name = Dato
date-edit-placeholder = Elektu daton

time-edit-segment-hour = Horo
time-edit-segment-minute = Minuto
time-edit-segment-second = Sekundo
time-edit-segment-period = ATM/PTM
time-edit-period-am = ATM
time-edit-period-pm = PTM
time-edit-name = Horo
time-edit-placeholder = Elektu horon

date-time-edit-name = Dato kaj horo
date-time-edit-placeholder = Elektu daton kaj horon
date-time-edit-date-name = Dato
date-time-edit-time-name = Horo
date-time-edit-trigger-tooltip = Malfermi kalendaron
date-range-edit-name = Datintervalo
date-range-edit-placeholder = Elektu datintervalon
date-range-edit-start-name = Komenca dato
date-range-edit-end-name = Fina dato
date-range-edit-trigger-tooltip = Malfermi intervalkalendaron

# Validation feedback.
validation-corrected-to = Aŭtomate korektita al { $value }
validation-corrected-with-notes = Aŭtomate korektita: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = tago { $raw } → { $clamped } (lasta tago de la monato)
validation-clamped-to-range = limigita al la permesita intervalo
validation-segment-year = jaro
validation-segment-month = monato
validation-segment-day = tago
validation-segment-hour = horo
validation-segment-minute = minuto
validation-segment-second = sekundo
validation-segment-value = valoro
date-edit-validation-not-a-date = Nevalida dato
time-edit-validation-not-a-time = Nevalida horo

# Color picker.
color-picker-name = Kolorelektilo
color-picker-hue-label = Nuanco
color-picker-saturation-label = Satureco
color-picker-value-label = Heleco
color-picker-alpha-label = Opakeco
color-picker-red-label = Ruĝo
color-picker-green-label = Verdo
color-picker-blue-label = Bluo
color-picker-red-short = R
color-picker-green-short = V
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = N
color-picker-saturation-short = S
color-picker-value-short = H
color-picker-hex-label = Deksesuma
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Elektita koloro
color-picker-current-color-readout = Elektita koloro { $hex }
color-picker-swatches-name = Antaŭdifinitaj koloroj
color-picker-swatch-label = Kolorprovaĵo { $hex }
color-picker-swatch-selected-suffix = , elektita
color-picker-changed-announcement = Koloro ŝanĝita al { $hex }
color-picker-done-label = Prete
color-picker-cancel-label = Nuligi
color-edit-trigger-name = Koloro { $hex }
color-edit-trigger-name-empty = Koloro, neniu
color-edit-trigger-tooltip = Malfermi kolorelektilon
hex-color-input-invalid = Nevalida deksesuma koloro (atendata: #RRGGBB)
hex-color-input-invalid-with-alpha = Nevalida deksesuma koloro (atendata: #RRGGBB aŭ #RRGGBBAA)
hex-color-input-corrected-shortform = Etendis { $raw } al { $value }
hex-color-input-corrected-uppercase = Normigita al { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
