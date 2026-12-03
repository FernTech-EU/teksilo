# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Romanian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ro-RO.ftl says
# how an application registers and overrides it.

# Calendar / DateEdit / TimeEdit / DateTimeEdit. Vezi
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# și modulele comune din crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = ianuarie
calendar-month-long-february = februarie
calendar-month-long-march = martie
calendar-month-long-april = aprilie
calendar-month-long-may = mai
calendar-month-long-june = iunie
calendar-month-long-july = iulie
calendar-month-long-august = august
calendar-month-long-september = septembrie
calendar-month-long-october = octombrie
calendar-month-long-november = noiembrie
calendar-month-long-december = decembrie

calendar-month-short-january = ian.
calendar-month-short-february = feb.
calendar-month-short-march = mar.
calendar-month-short-april = apr.
calendar-month-short-may = mai
calendar-month-short-june = iun.
calendar-month-short-july = iul.
calendar-month-short-august = aug.
calendar-month-short-september = sept.
calendar-month-short-october = oct.
calendar-month-short-november = nov.
calendar-month-short-december = dec.

calendar-weekday-long-monday = luni
calendar-weekday-long-tuesday = marți
calendar-weekday-long-wednesday = miercuri
calendar-weekday-long-thursday = joi
calendar-weekday-long-friday = vineri
calendar-weekday-long-saturday = sâmbătă
calendar-weekday-long-sunday = duminică

calendar-weekday-short-monday = lun.
calendar-weekday-short-tuesday = mar.
calendar-weekday-short-wednesday = mie.
calendar-weekday-short-thursday = joi
calendar-weekday-short-friday = vin.
calendar-weekday-short-saturday = sâm.
calendar-weekday-short-sunday = dum.

calendar-weekday-narrow-monday = L
calendar-weekday-narrow-tuesday = M
calendar-weekday-narrow-wednesday = M
calendar-weekday-narrow-thursday = J
calendar-weekday-narrow-friday = V
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = D

calendar-button-previous-month = Luna anterioară
calendar-button-next-month = Luna următoare
calendar-button-previous-year = Anul anterior
calendar-button-next-year = Anul următor
calendar-button-today = Astăzi
calendar-button-month-picker = Alegere lună
calendar-button-year-picker = Alegere an
calendar-week-number-column = Săpt.
calendar-name = Calendar
calendar-months-grid-label = Luni
calendar-years-grid-label = Ani
calendar-name-with-month = Calendar, { $month }
calendar-value-with-selection = { $focused } (selectat: { $selection })
calendar-value-on-selection = { $date } (selectat)
calendar-date-range = de la { $start } până la { $end }
calendar-decade = din { $start } până în { $end }
calendar-range-status = Selecție: { $start } – { $end }

date-edit-segment-year = An
date-edit-segment-month = Lună
date-edit-segment-day = Zi
date-edit-calendar-button = Alegere dată
date-range-edit-dialog-name = Alegeți un interval de date
date-edit-dialog-description = Enter alege data, Escape anulează.
date-range-edit-dialog-description = Enter pe prima zi, apoi pe ultima, alege intervalul. Escape anulează.
date-edit-committed = Data a fost setată la { $date }
date-range-edit-committed = Intervalul a fost setat de la { $start } până la { $end }
date-time-edit-committed = Data și ora au fost setate la { $value }
date-edit-trigger-tooltip = Deschidere calendar
date-edit-name = Dată
date-edit-placeholder = Selectați o dată

time-edit-segment-hour = Oră
time-edit-segment-minute = Minut
time-edit-segment-second = Secundă
time-edit-segment-period = a.m./p.m.
time-edit-period-am = a.m.
time-edit-period-pm = p.m.
time-edit-name = Oră
time-edit-placeholder = Selectați o oră

date-time-edit-name = Dată și oră
date-time-edit-placeholder = Selectați data și ora
date-time-edit-date-name = Dată
date-time-edit-time-name = Oră
date-time-edit-trigger-tooltip = Deschidere calendar
date-range-edit-name = Interval de date
date-range-edit-placeholder = Selectați un interval de date
date-range-edit-start-name = Dată de început
date-range-edit-end-name = Dată de sfârșit
date-range-edit-trigger-tooltip = Deschidere calendar de interval

# Mesaje de validare (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Corectat automat la { $value }
validation-corrected-with-notes = Corectat automat: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = zi { $raw } → { $clamped } (ultima zi a lunii)
validation-clamped-to-range = limitat la intervalul permis
validation-segment-year = an
validation-segment-month = lună
validation-segment-day = zi
validation-segment-hour = oră
validation-segment-minute = minut
validation-segment-second = secundă
validation-segment-value = valoare
date-edit-validation-not-a-date = Dată nevalidă
time-edit-validation-not-a-time = Oră nevalidă

# ── selector de culoare ──
color-picker-name = Selector de culoare
color-picker-hue-label = Nuanță
color-picker-saturation-label = Saturație
color-picker-value-label = Luminozitate
color-picker-alpha-label = Opacitate
color-picker-red-label = Roșu
color-picker-green-label = Verde
color-picker-blue-label = Albastru
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Culoare selectată
color-picker-current-color-readout = Culoare selectată { $hex }
color-picker-swatches-name = Culori predefinite
color-picker-swatch-label = Eșantion { $hex }
color-picker-swatch-selected-suffix = , selectat
color-picker-changed-announcement = Culoare schimbată în { $hex }
color-picker-done-label = Gata
color-picker-cancel-label = Anulare
color-edit-trigger-name = Culoare { $hex }
color-edit-trigger-name-empty = Culoare, niciuna
color-edit-trigger-tooltip = Deschidere selector de culoare
hex-color-input-invalid = Cod hexazecimal de culoare nevalid (se așteaptă #RRGGBB)
hex-color-input-invalid-with-alpha = Cod hexazecimal de culoare nevalid (se așteaptă #RRGGBB sau #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } a fost extins la { $value }
hex-color-input-corrected-uppercase = Normalizat la { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
