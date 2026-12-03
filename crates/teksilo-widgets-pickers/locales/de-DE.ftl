# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the German messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/de-DE.ftl says
# how an application registers and overrides it.

# Kalender / DateEdit / TimeEdit / DateTimeEdit. Siehe
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# und die gemeinsamen Module unter crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = Januar
calendar-month-long-february = Februar
calendar-month-long-march = März
calendar-month-long-april = April
calendar-month-long-may = Mai
calendar-month-long-june = Juni
calendar-month-long-july = Juli
calendar-month-long-august = August
calendar-month-long-september = September
calendar-month-long-october = Oktober
calendar-month-long-november = November
calendar-month-long-december = Dezember

calendar-month-short-january = Jan.
calendar-month-short-february = Feb.
calendar-month-short-march = März
calendar-month-short-april = Apr.
calendar-month-short-may = Mai
calendar-month-short-june = Juni
calendar-month-short-july = Juli
calendar-month-short-august = Aug.
calendar-month-short-september = Sept.
calendar-month-short-october = Okt.
calendar-month-short-november = Nov.
calendar-month-short-december = Dez.

calendar-weekday-long-monday = Montag
calendar-weekday-long-tuesday = Dienstag
calendar-weekday-long-wednesday = Mittwoch
calendar-weekday-long-thursday = Donnerstag
calendar-weekday-long-friday = Freitag
calendar-weekday-long-saturday = Samstag
calendar-weekday-long-sunday = Sonntag

calendar-weekday-short-monday = Mo.
calendar-weekday-short-tuesday = Di.
calendar-weekday-short-wednesday = Mi.
calendar-weekday-short-thursday = Do.
calendar-weekday-short-friday = Fr.
calendar-weekday-short-saturday = Sa.
calendar-weekday-short-sunday = So.

calendar-weekday-narrow-monday = M
calendar-weekday-narrow-tuesday = D
calendar-weekday-narrow-wednesday = M
calendar-weekday-narrow-thursday = D
calendar-weekday-narrow-friday = F
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = S

calendar-button-previous-month = Vorheriger Monat
calendar-button-next-month = Nächster Monat
calendar-button-previous-year = Vorheriges Jahr
calendar-button-next-year = Nächstes Jahr
calendar-button-today = Heute
calendar-button-month-picker = Monat wählen
calendar-button-year-picker = Jahr wählen
calendar-week-number-column = KW
calendar-name = Kalender
calendar-months-grid-label = Monate
calendar-years-grid-label = Jahre
calendar-name-with-month = Kalender, { $month }
calendar-value-with-selection = { $focused } (ausgewählt: { $selection })
calendar-value-on-selection = { $date } (ausgewählt)
calendar-date-range = vom { $start } bis { $end }
calendar-decade = { $start } bis { $end }
calendar-range-status = Auswahl: { $start } – { $end }

date-edit-segment-year = Jahr
date-edit-segment-month = Monat
date-edit-segment-day = Tag
date-edit-calendar-button = Datum wählen
date-range-edit-dialog-name = Zeitraum auswählen
date-edit-dialog-description = Eingabe wählt das Datum, Esc bricht ab.
date-range-edit-dialog-description = Eingabe auf dem ersten Tag, dann auf dem letzten, wählt den Zeitraum. Esc bricht ab.
date-edit-committed = Datum gesetzt auf { $date }
date-range-edit-committed = Zeitraum gesetzt von { $start } bis { $end }
date-time-edit-committed = Datum und Uhrzeit gesetzt auf { $value }
date-edit-trigger-tooltip = Kalender öffnen
date-edit-name = Datum
date-edit-placeholder = Datum auswählen

time-edit-segment-hour = Stunde
time-edit-segment-minute = Minute
time-edit-segment-second = Sekunde
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Uhrzeit
time-edit-placeholder = Uhrzeit auswählen

date-time-edit-name = Datum und Uhrzeit
date-time-edit-placeholder = Datum und Uhrzeit auswählen
date-time-edit-date-name = Datum
date-time-edit-time-name = Uhrzeit
date-time-edit-trigger-tooltip = Kalender öffnen
date-range-edit-name = Datumsbereich
date-range-edit-placeholder = Datumsbereich auswählen
date-range-edit-start-name = Startdatum
date-range-edit-end-name = Enddatum
date-range-edit-trigger-tooltip = Bereichskalender öffnen

# Validierungsrückmeldung (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Automatisch korrigiert auf { $value }
validation-corrected-with-notes = Automatisch korrigiert: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = Tag { $raw } → { $clamped } (letzter Tag des Monats)
validation-clamped-to-range = auf den zulässigen Bereich begrenzt
validation-segment-year = Jahr
validation-segment-month = Monat
validation-segment-day = Tag
validation-segment-hour = Stunde
validation-segment-minute = Minute
validation-segment-second = Sekunde
validation-segment-value = Wert
date-edit-validation-not-a-date = Kein gültiges Datum
time-edit-validation-not-a-time = Keine gültige Uhrzeit

# ── Farbauswahl ──
color-picker-name = Farbauswahl
color-picker-hue-label = Farbton
color-picker-saturation-label = Sättigung
color-picker-value-label = Helligkeit
color-picker-alpha-label = Deckkraft
color-picker-red-label = Rot
color-picker-green-label = Grün
color-picker-blue-label = Blau
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = F
color-picker-saturation-short = S
color-picker-value-short = H
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Ausgewählte Farbe
color-picker-current-color-readout = Ausgewählte Farbe { $hex }
color-picker-swatches-name = Farbvorgaben
color-picker-swatch-label = Farbfeld { $hex }
color-picker-swatch-selected-suffix = , ausgewählt
color-picker-changed-announcement = Farbe geändert in { $hex }
color-picker-done-label = Fertig
color-picker-cancel-label = Abbrechen
color-edit-trigger-name = Farbe { $hex }
color-edit-trigger-name-empty = Farbe, keine
color-edit-trigger-tooltip = Farbauswahl öffnen
hex-color-input-invalid = Kein gültiger Hex-Farbwert (erwartet: #RRGGBB)
hex-color-input-invalid-with-alpha = Kein gültiger Hex-Farbwert (erwartet: #RRGGBB oder #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } zu { $value } erweitert
hex-color-input-corrected-uppercase = Normalisiert zu { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
