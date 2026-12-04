# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Dutch messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/nl-NL.ftl says
# how an application registers and overrides it.

# Kalender / DateEdit / TimeEdit / DateTimeEdit. Zie
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# en de gedeelde modules onder crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = januari
calendar-month-long-february = februari
calendar-month-long-march = maart
calendar-month-long-april = april
calendar-month-long-may = mei
calendar-month-long-june = juni
calendar-month-long-july = juli
calendar-month-long-august = augustus
calendar-month-long-september = september
calendar-month-long-october = oktober
calendar-month-long-november = november
calendar-month-long-december = december

calendar-month-short-january = jan
calendar-month-short-february = feb
calendar-month-short-march = mrt
calendar-month-short-april = apr
calendar-month-short-may = mei
calendar-month-short-june = jun
calendar-month-short-july = jul
calendar-month-short-august = aug
calendar-month-short-september = sep
calendar-month-short-october = okt
calendar-month-short-november = nov
calendar-month-short-december = dec

calendar-weekday-long-monday = maandag
calendar-weekday-long-tuesday = dinsdag
calendar-weekday-long-wednesday = woensdag
calendar-weekday-long-thursday = donderdag
calendar-weekday-long-friday = vrijdag
calendar-weekday-long-saturday = zaterdag
calendar-weekday-long-sunday = zondag

calendar-weekday-short-monday = ma
calendar-weekday-short-tuesday = di
calendar-weekday-short-wednesday = wo
calendar-weekday-short-thursday = do
calendar-weekday-short-friday = vr
calendar-weekday-short-saturday = za
calendar-weekday-short-sunday = zo

calendar-weekday-narrow-monday = M
calendar-weekday-narrow-tuesday = D
calendar-weekday-narrow-wednesday = W
calendar-weekday-narrow-thursday = D
calendar-weekday-narrow-friday = V
calendar-weekday-narrow-saturday = Z
calendar-weekday-narrow-sunday = Z

calendar-button-previous-month = Vorige maand
calendar-button-next-month = Volgende maand
calendar-button-previous-year = Vorig jaar
calendar-button-next-year = Volgend jaar
calendar-button-today = Vandaag
calendar-button-month-picker = Maand kiezen
calendar-button-year-picker = Jaar kiezen
calendar-week-number-column = Wk
calendar-name = Kalender
calendar-months-grid-label = Maanden
calendar-years-grid-label = Jaren
calendar-name-with-month = Kalender, { $month }
calendar-value-with-selection = { $focused } (geselecteerd: { $selection })
calendar-value-on-selection = { $date } (geselecteerd)
calendar-date-range = { $start } tot en met { $end }
calendar-decade = { $start } tot en met { $end }
calendar-range-status = Geselecteerd: { $start } – { $end }

date-edit-segment-year = Jaar
date-edit-segment-month = Maand
date-edit-segment-day = Dag
date-edit-calendar-button = Datum kiezen
date-range-edit-dialog-name = Kies een periode
date-edit-dialog-description = Enter kiest de datum, Escape annuleert.
date-range-edit-dialog-description = Enter op de eerste dag en daarna op de laatste kiest de periode. Escape annuleert.
date-edit-committed = Datum ingesteld op { $date }
date-range-edit-committed = Periode ingesteld van { $start } tot { $end }
date-time-edit-committed = Datum en tijd ingesteld op { $value }
date-edit-trigger-tooltip = Kalender openen
date-edit-name = Datum
date-edit-placeholder = Selecteer een datum

time-edit-segment-hour = Uur
time-edit-segment-minute = Minuut
time-edit-segment-second = Seconde
time-edit-segment-period = a.m./p.m.
time-edit-period-am = a.m.
time-edit-period-pm = p.m.
time-edit-name = Tijd
time-edit-placeholder = Selecteer een tijd

date-time-edit-name = Datum en tijd
date-time-edit-placeholder = Selecteer datum en tijd
date-time-edit-date-name = Datum
date-time-edit-time-name = Tijd
date-time-edit-trigger-tooltip = Kalender openen
date-range-edit-name = Datumbereik
date-range-edit-placeholder = Selecteer een datumbereik
date-range-edit-start-name = Begindatum
date-range-edit-end-name = Einddatum
date-range-edit-trigger-tooltip = Bereikkalender openen

# Validatiemeldingen (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Automatisch gecorrigeerd naar { $value }
validation-corrected-with-notes = Automatisch gecorrigeerd: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = dag { $raw } → { $clamped } (laatste dag van de maand)
validation-clamped-to-range = teruggebracht tot het toegestane bereik
validation-segment-year = jaar
validation-segment-month = maand
validation-segment-day = dag
validation-segment-hour = uur
validation-segment-minute = minuut
validation-segment-second = seconde
validation-segment-value = waarde
date-edit-validation-not-a-date = Ongeldige datum
time-edit-validation-not-a-time = Ongeldige tijd

# ── kleurkiezer ──
color-picker-name = Kleurkiezer
color-picker-hue-label = Tint
color-picker-saturation-label = Verzadiging
color-picker-value-label = Helderheid
color-picker-alpha-label = Dekking
color-picker-red-label = Rood
color-picker-green-label = Groen
color-picker-blue-label = Blauw
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = T
color-picker-saturation-short = V
color-picker-value-short = H
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Geselecteerde kleur
color-picker-current-color-readout = Geselecteerde kleur { $hex }
color-picker-swatches-name = Voorgedefinieerde kleuren
color-picker-swatch-label = Kleurstaal { $hex }
color-picker-swatch-selected-suffix = , geselecteerd
color-picker-changed-announcement = Kleur gewijzigd in { $hex }
color-picker-done-label = Gereed
color-picker-cancel-label = Annuleren
color-edit-trigger-name = Kleur { $hex }
color-edit-trigger-name-empty = Kleur, geen
color-edit-trigger-tooltip = Kleurkiezer openen
hex-color-input-invalid = Ongeldige hexadecimale kleurcode (verwacht: #RRGGBB)
hex-color-input-invalid-with-alpha = Ongeldige hexadecimale kleurcode (verwacht: #RRGGBB of #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } uitgebreid naar { $value }
hex-color-input-corrected-uppercase = Genormaliseerd naar { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
