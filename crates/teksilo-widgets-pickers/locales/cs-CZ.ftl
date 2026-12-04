# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Czech messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/cs-CZ.ftl says
# how an application registers and overrides it.

# Kalendář / DateEdit / TimeEdit / DateTimeEdit. Viz
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# a společné moduly v crates/teksilo-widgets-pickers/src/common/datetime/.
# Názvy měsíců jsou v samostatném (nominativním) tvaru podle CLDR — widget je
# používá i jako samostatné popisky v záhlaví kalendáře a ve výběru měsíce.
calendar-month-long-january = leden
calendar-month-long-february = únor
calendar-month-long-march = březen
calendar-month-long-april = duben
calendar-month-long-may = květen
calendar-month-long-june = červen
calendar-month-long-july = červenec
calendar-month-long-august = srpen
calendar-month-long-september = září
calendar-month-long-october = říjen
calendar-month-long-november = listopad
calendar-month-long-december = prosinec

calendar-month-short-january = led
calendar-month-short-february = úno
calendar-month-short-march = bře
calendar-month-short-april = dub
calendar-month-short-may = kvě
calendar-month-short-june = čvn
calendar-month-short-july = čvc
calendar-month-short-august = srp
calendar-month-short-september = zář
calendar-month-short-october = říj
calendar-month-short-november = lis
calendar-month-short-december = pro

calendar-weekday-long-monday = pondělí
calendar-weekday-long-tuesday = úterý
calendar-weekday-long-wednesday = středa
calendar-weekday-long-thursday = čtvrtek
calendar-weekday-long-friday = pátek
calendar-weekday-long-saturday = sobota
calendar-weekday-long-sunday = neděle

calendar-weekday-short-monday = po
calendar-weekday-short-tuesday = út
calendar-weekday-short-wednesday = st
calendar-weekday-short-thursday = čt
calendar-weekday-short-friday = pá
calendar-weekday-short-saturday = so
calendar-weekday-short-sunday = ne

calendar-weekday-narrow-monday = P
calendar-weekday-narrow-tuesday = Ú
calendar-weekday-narrow-wednesday = S
calendar-weekday-narrow-thursday = Č
calendar-weekday-narrow-friday = P
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = N

calendar-button-previous-month = Předchozí měsíc
calendar-button-next-month = Další měsíc
calendar-button-previous-year = Předchozí rok
calendar-button-next-year = Další rok
calendar-button-today = Dnes
calendar-button-month-picker = Vybrat měsíc
calendar-button-year-picker = Vybrat rok
calendar-week-number-column = Týd.
calendar-name = Kalendář
calendar-months-grid-label = Měsíce
calendar-years-grid-label = Roky
calendar-name-with-month = Kalendář, { $month }
calendar-value-with-selection = { $focused } (vybráno: { $selection })
calendar-value-on-selection = { $date } (vybráno)
calendar-date-range = { $start } až { $end }
calendar-decade = { $start } až { $end }
calendar-range-status = Vybráno: { $start } – { $end }

date-edit-segment-year = Rok
date-edit-segment-month = Měsíc
date-edit-segment-day = Den
date-edit-calendar-button = Vybrat datum
date-range-edit-dialog-name = Vybrat rozsah dat
date-edit-dialog-description = Enter vybere datum, Escape zruší.
date-range-edit-dialog-description = Enter na prvním dni a poté na posledním vybere rozsah. Escape zruší.
date-edit-committed = Datum nastaveno na { $date }
date-range-edit-committed = Rozsah nastaven od { $start } do { $end }
date-time-edit-committed = Datum a čas nastaveny na { $value }
date-edit-trigger-tooltip = Otevřít kalendář
date-edit-name = Datum
date-edit-placeholder = Vyberte datum

time-edit-segment-hour = Hodina
time-edit-segment-minute = Minuta
time-edit-segment-second = Sekunda
time-edit-segment-period = dop./odp.
time-edit-period-am = dop.
time-edit-period-pm = odp.
time-edit-name = Čas
time-edit-placeholder = Vyberte čas

date-time-edit-name = Datum a čas
date-time-edit-placeholder = Vyberte datum a čas
date-time-edit-date-name = Datum
date-time-edit-time-name = Čas
date-time-edit-trigger-tooltip = Otevřít kalendář
date-range-edit-name = Rozsah dat
date-range-edit-placeholder = Vyberte rozsah dat
date-range-edit-start-name = Počáteční datum
date-range-edit-end-name = Koncové datum
date-range-edit-trigger-tooltip = Otevřít kalendář rozsahu

# Zpětná vazba ověření (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Automaticky opraveno na { $value }
validation-corrected-with-notes = Automaticky opraveno: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = den { $raw } → { $clamped } (poslední den měsíce)
validation-clamped-to-range = upraveno na povolený rozsah
validation-segment-year = rok
validation-segment-month = měsíc
validation-segment-day = den
validation-segment-hour = hodina
validation-segment-minute = minuta
validation-segment-second = sekunda
validation-segment-value = hodnota
date-edit-validation-not-a-date = Neplatné datum
time-edit-validation-not-a-time = Neplatný čas

# ── výběr barvy ──
color-picker-name = Výběr barvy
color-picker-hue-label = Odstín
color-picker-saturation-label = Sytost
color-picker-value-label = Jas
color-picker-alpha-label = Krytí
color-picker-red-label = Červená
color-picker-green-label = Zelená
color-picker-blue-label = Modrá
color-picker-red-short = Č
color-picker-green-short = Z
color-picker-blue-short = M
color-picker-alpha-short = A
color-picker-hue-short = O
color-picker-saturation-short = S
color-picker-value-short = J
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Vybraná barva
color-picker-current-color-readout = Vybraná barva { $hex }
color-picker-swatches-name = Předvolby barev
color-picker-swatch-label = Vzorek { $hex }
color-picker-swatch-selected-suffix = , vybráno
color-picker-changed-announcement = Barva změněna na { $hex }
color-picker-done-label = Hotovo
color-picker-cancel-label = Zrušit
color-edit-trigger-name = Barva { $hex }
color-edit-trigger-name-empty = Barva, žádná
color-edit-trigger-tooltip = Otevřít výběr barvy
hex-color-input-invalid = Neplatný hexadecimální kód barvy (očekáváno #RRGGBB)
hex-color-input-invalid-with-alpha = Neplatný hexadecimální kód barvy (očekáváno #RRGGBB nebo #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } rozšířeno na { $value }
hex-color-input-corrected-uppercase = Normalizováno na { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
