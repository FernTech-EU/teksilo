# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Italian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/it-IT.ftl says
# how an application registers and overrides it.

# Calendario / DateEdit / TimeEdit / DateTimeEdit. Vedi
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# e i moduli condivisi in crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = gennaio
calendar-month-long-february = febbraio
calendar-month-long-march = marzo
calendar-month-long-april = aprile
calendar-month-long-may = maggio
calendar-month-long-june = giugno
calendar-month-long-july = luglio
calendar-month-long-august = agosto
calendar-month-long-september = settembre
calendar-month-long-october = ottobre
calendar-month-long-november = novembre
calendar-month-long-december = dicembre

calendar-month-short-january = gen
calendar-month-short-february = feb
calendar-month-short-march = mar
calendar-month-short-april = apr
calendar-month-short-may = mag
calendar-month-short-june = giu
calendar-month-short-july = lug
calendar-month-short-august = ago
calendar-month-short-september = set
calendar-month-short-october = ott
calendar-month-short-november = nov
calendar-month-short-december = dic

calendar-weekday-long-monday = lunedì
calendar-weekday-long-tuesday = martedì
calendar-weekday-long-wednesday = mercoledì
calendar-weekday-long-thursday = giovedì
calendar-weekday-long-friday = venerdì
calendar-weekday-long-saturday = sabato
calendar-weekday-long-sunday = domenica

calendar-weekday-short-monday = lun
calendar-weekday-short-tuesday = mar
calendar-weekday-short-wednesday = mer
calendar-weekday-short-thursday = gio
calendar-weekday-short-friday = ven
calendar-weekday-short-saturday = sab
calendar-weekday-short-sunday = dom

calendar-weekday-narrow-monday = L
calendar-weekday-narrow-tuesday = M
calendar-weekday-narrow-wednesday = M
calendar-weekday-narrow-thursday = G
calendar-weekday-narrow-friday = V
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = D

calendar-button-previous-month = Mese precedente
calendar-button-next-month = Mese successivo
calendar-button-previous-year = Anno precedente
calendar-button-next-year = Anno successivo
calendar-button-today = Oggi
calendar-button-month-picker = Scegli il mese
calendar-button-year-picker = Scegli l'anno
calendar-week-number-column = Sett.
calendar-name = Calendario
calendar-months-grid-label = Mesi
calendar-years-grid-label = Anni
calendar-name-with-month = Calendario, { $month }
calendar-value-with-selection = { $focused } (selezionato: { $selection })
calendar-value-on-selection = { $date } (selezionato)
calendar-date-range = dal { $start } al { $end }
calendar-decade = dal { $start } al { $end }
calendar-range-status = Selezione: { $start } – { $end }

date-edit-segment-year = Anno
date-edit-segment-month = Mese
date-edit-segment-day = Giorno
date-edit-calendar-button = Scegli una data
date-range-edit-dialog-name = Scegli un intervallo di date
date-edit-dialog-description = Invio sceglie la data, Esc annulla.
date-range-edit-dialog-description = Invio sul primo giorno e poi sull'ultimo sceglie l'intervallo. Esc annulla.
date-edit-committed = Data impostata: { $date }
date-range-edit-committed = Intervallo impostato dal { $start } al { $end }
date-time-edit-committed = Data e ora impostate: { $value }
date-edit-trigger-tooltip = Apri il calendario
date-edit-name = Data
date-edit-placeholder = Seleziona una data

time-edit-segment-hour = Ora
time-edit-segment-minute = Minuto
time-edit-segment-second = Secondo
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Ora
time-edit-placeholder = Seleziona un'ora

date-time-edit-name = Data e ora
date-time-edit-placeholder = Seleziona data e ora
date-time-edit-date-name = Data
date-time-edit-time-name = Ora
date-time-edit-trigger-tooltip = Apri il calendario
date-range-edit-name = Intervallo di date
date-range-edit-placeholder = Seleziona un intervallo di date
date-range-edit-start-name = Data di inizio
date-range-edit-end-name = Data di fine
date-range-edit-trigger-tooltip = Apri il calendario dell'intervallo

# Riscontro di convalida (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Corretto automaticamente in { $value }
validation-corrected-with-notes = Corretto automaticamente: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = giorno { $raw } → { $clamped } (ultimo giorno del mese)
validation-clamped-to-range = riportato all'intervallo consentito
validation-segment-year = anno
validation-segment-month = mese
validation-segment-day = giorno
validation-segment-hour = ora
validation-segment-minute = minuto
validation-segment-second = secondo
validation-segment-value = valore
date-edit-validation-not-a-date = Data non valida
time-edit-validation-not-a-time = Ora non valida

# ── selettore colore ──
color-picker-name = Selettore colore
color-picker-hue-label = Tonalità
color-picker-saturation-label = Saturazione
color-picker-value-label = Luminosità
color-picker-alpha-label = Opacità
color-picker-red-label = Rosso
color-picker-green-label = Verde
color-picker-blue-label = Blu
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Colore selezionato
color-picker-current-color-readout = Colore selezionato { $hex }
color-picker-swatches-name = Colori predefiniti
color-picker-swatch-label = Campione { $hex }
color-picker-swatch-selected-suffix = , selezionato
color-picker-changed-announcement = Colore cambiato in { $hex }
color-picker-done-label = Fine
color-picker-cancel-label = Annulla
color-edit-trigger-name = Colore { $hex }
color-edit-trigger-name-empty = Colore, nessuno
color-edit-trigger-tooltip = Apri il selettore colore
hex-color-input-invalid = Colore esadecimale non valido (previsto #RRGGBB)
hex-color-input-invalid-with-alpha = Colore esadecimale non valido (previsto #RRGGBB o #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } espanso in { $value }
hex-color-input-corrected-uppercase = Normalizzato in { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
