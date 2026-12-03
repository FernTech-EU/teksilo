# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Hungarian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/hu-HU.ftl says
# how an application registers and overrides it.

# Naptár / DateEdit / TimeEdit / DateTimeEdit. Lásd
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# és a közös modulokat a crates/teksilo-widgets-pickers/src/common/datetime/ alatt.
calendar-month-long-january = január
calendar-month-long-february = február
calendar-month-long-march = március
calendar-month-long-april = április
calendar-month-long-may = május
calendar-month-long-june = június
calendar-month-long-july = július
calendar-month-long-august = augusztus
calendar-month-long-september = szeptember
calendar-month-long-october = október
calendar-month-long-november = november
calendar-month-long-december = december

calendar-month-short-january = jan.
calendar-month-short-february = febr.
calendar-month-short-march = márc.
calendar-month-short-april = ápr.
calendar-month-short-may = máj.
calendar-month-short-june = jún.
calendar-month-short-july = júl.
calendar-month-short-august = aug.
calendar-month-short-september = szept.
calendar-month-short-october = okt.
calendar-month-short-november = nov.
calendar-month-short-december = dec.

calendar-weekday-long-monday = hétfő
calendar-weekday-long-tuesday = kedd
calendar-weekday-long-wednesday = szerda
calendar-weekday-long-thursday = csütörtök
calendar-weekday-long-friday = péntek
calendar-weekday-long-saturday = szombat
calendar-weekday-long-sunday = vasárnap

calendar-weekday-short-monday = H
calendar-weekday-short-tuesday = K
calendar-weekday-short-wednesday = Sze
calendar-weekday-short-thursday = Cs
calendar-weekday-short-friday = P
calendar-weekday-short-saturday = Szo
calendar-weekday-short-sunday = V

calendar-weekday-narrow-monday = H
calendar-weekday-narrow-tuesday = K
calendar-weekday-narrow-wednesday = Sz
calendar-weekday-narrow-thursday = Cs
calendar-weekday-narrow-friday = P
calendar-weekday-narrow-saturday = Sz
calendar-weekday-narrow-sunday = V

calendar-button-previous-month = Előző hónap
calendar-button-next-month = Következő hónap
calendar-button-previous-year = Előző év
calendar-button-next-year = Következő év
calendar-button-today = Ma
calendar-button-month-picker = Hónap kiválasztása
calendar-button-year-picker = Év kiválasztása
calendar-week-number-column = Hét
calendar-name = Naptár
calendar-months-grid-label = Hónapok
calendar-years-grid-label = Évek
calendar-name-with-month = Naptár, { $month }
calendar-value-with-selection = { $focused } (kijelölve: { $selection })
calendar-value-on-selection = { $date } (kijelölve)
calendar-date-range = { $start } – { $end }
calendar-decade = { $start }–{ $end }
calendar-range-status = Kijelölve: { $start } – { $end }

date-edit-segment-year = Év
date-edit-segment-month = Hónap
date-edit-segment-day = Nap
date-edit-calendar-button = Dátum kiválasztása
date-range-edit-dialog-name = Dátumtartomány kiválasztása
date-edit-dialog-description = Az Enter kiválasztja a dátumot, az Escape megszakítja.
date-range-edit-dialog-description = Enter az első napon, majd az utolsón kiválasztja a tartományt. Az Escape megszakítja.
date-edit-committed = Dátum beállítva: { $date }
date-range-edit-committed = Tartomány beállítva: { $start } és { $end } között
date-time-edit-committed = Dátum és idő beállítva: { $value }
date-edit-trigger-tooltip = Naptár megnyitása
date-edit-name = Dátum
date-edit-placeholder = Válasszon dátumot

time-edit-segment-hour = Óra
time-edit-segment-minute = Perc
time-edit-segment-second = Másodperc
time-edit-segment-period = de./du.
time-edit-period-am = de.
time-edit-period-pm = du.
time-edit-name = Idő
time-edit-placeholder = Válasszon időpontot

date-time-edit-name = Dátum és idő
date-time-edit-placeholder = Válasszon dátumot és időpontot
date-time-edit-date-name = Dátum
date-time-edit-time-name = Idő
date-time-edit-trigger-tooltip = Naptár megnyitása
date-range-edit-name = Dátumtartomány
date-range-edit-placeholder = Válasszon dátumtartományt
date-range-edit-start-name = Kezdő dátum
date-range-edit-end-name = Záró dátum
date-range-edit-trigger-tooltip = Tartománynaptár megnyitása

# Ellenőrzési visszajelzés (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Automatikusan javítva erre: { $value }
validation-corrected-with-notes = Automatikus javítás: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = nap { $raw } → { $clamped } (a hónap utolsó napja)
validation-clamped-to-range = a megengedett tartományra korlátozva
validation-segment-year = év
validation-segment-month = hónap
validation-segment-day = nap
validation-segment-hour = óra
validation-segment-minute = perc
validation-segment-second = másodperc
validation-segment-value = érték
date-edit-validation-not-a-date = Érvénytelen dátum
time-edit-validation-not-a-time = Érvénytelen időpont

# ── színválasztó ──
color-picker-name = Színválasztó
color-picker-hue-label = Árnyalat
color-picker-saturation-label = Telítettség
color-picker-value-label = Fényerő
color-picker-alpha-label = Átlátszatlanság
color-picker-red-label = Vörös
color-picker-green-label = Zöld
color-picker-blue-label = Kék
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Kiválasztott szín
color-picker-current-color-readout = Kiválasztott szín: { $hex }
color-picker-swatches-name = Előre beállított színek
color-picker-swatch-label = Színminta: { $hex }
color-picker-swatch-selected-suffix = , kiválasztva
color-picker-changed-announcement = A szín erre változott: { $hex }
color-picker-done-label = Kész
color-picker-cancel-label = Mégse
color-edit-trigger-name = Szín: { $hex }
color-edit-trigger-name-empty = Szín, nincs
color-edit-trigger-tooltip = Színválasztó megnyitása
hex-color-input-invalid = Érvénytelen hexadecimális színkód (várt formátum: #RRGGBB)
hex-color-input-invalid-with-alpha = Érvénytelen hexadecimális színkód (várt formátum: #RRGGBB vagy #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } kibontva erre: { $value }
hex-color-input-corrected-uppercase = Normalizálva erre: { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
