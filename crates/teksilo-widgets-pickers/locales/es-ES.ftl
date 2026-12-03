# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Spanish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/es-ES.ftl says
# how an application registers and overrides it.

# Calendario / DateEdit / TimeEdit / DateTimeEdit. Consulte
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# y los módulos comunes bajo crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = enero
calendar-month-long-february = febrero
calendar-month-long-march = marzo
calendar-month-long-april = abril
calendar-month-long-may = mayo
calendar-month-long-june = junio
calendar-month-long-july = julio
calendar-month-long-august = agosto
calendar-month-long-september = septiembre
calendar-month-long-october = octubre
calendar-month-long-november = noviembre
calendar-month-long-december = diciembre

calendar-month-short-january = ene
calendar-month-short-february = feb
calendar-month-short-march = mar
calendar-month-short-april = abr
calendar-month-short-may = may
calendar-month-short-june = jun
calendar-month-short-july = jul
calendar-month-short-august = ago
calendar-month-short-september = sept
calendar-month-short-october = oct
calendar-month-short-november = nov
calendar-month-short-december = dic

calendar-weekday-long-monday = lunes
calendar-weekday-long-tuesday = martes
calendar-weekday-long-wednesday = miércoles
calendar-weekday-long-thursday = jueves
calendar-weekday-long-friday = viernes
calendar-weekday-long-saturday = sábado
calendar-weekday-long-sunday = domingo

calendar-weekday-short-monday = lun
calendar-weekday-short-tuesday = mar
calendar-weekday-short-wednesday = mié
calendar-weekday-short-thursday = jue
calendar-weekday-short-friday = vie
calendar-weekday-short-saturday = sáb
calendar-weekday-short-sunday = dom

calendar-weekday-narrow-monday = L
calendar-weekday-narrow-tuesday = M
calendar-weekday-narrow-wednesday = X
calendar-weekday-narrow-thursday = J
calendar-weekday-narrow-friday = V
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = D

calendar-button-previous-month = Mes anterior
calendar-button-next-month = Mes siguiente
calendar-button-previous-year = Año anterior
calendar-button-next-year = Año siguiente
calendar-button-today = Hoy
calendar-button-month-picker = Elegir mes
calendar-button-year-picker = Elegir año
calendar-week-number-column = Sem.
calendar-name = Calendario
calendar-months-grid-label = Meses
calendar-years-grid-label = Años
calendar-name-with-month = Calendario, { $month }
calendar-value-with-selection = { $focused } (seleccionado: { $selection })
calendar-value-on-selection = { $date } (seleccionado)
calendar-date-range = del { $start } al { $end }
calendar-decade = de { $start } a { $end }
calendar-range-status = Selección: { $start } – { $end }

date-edit-segment-year = Año
date-edit-segment-month = Mes
date-edit-segment-day = Día
date-edit-calendar-button = Elegir fecha
date-range-edit-dialog-name = Elegir un intervalo de fechas
date-edit-dialog-description = Intro elige la fecha, Escape cancela.
date-range-edit-dialog-description = Intro en el primer día y luego en el último elige el intervalo. Escape cancela.
date-edit-committed = Fecha establecida: { $date }
date-range-edit-committed = Intervalo establecido del { $start } al { $end }
date-time-edit-committed = Fecha y hora establecidas: { $value }
date-edit-trigger-tooltip = Abrir calendario
date-edit-name = Fecha
date-edit-placeholder = Seleccione una fecha

time-edit-segment-hour = Hora
time-edit-segment-minute = Minuto
time-edit-segment-second = Segundo
time-edit-segment-period = a. m./p. m.
time-edit-period-am = a. m.
time-edit-period-pm = p. m.
time-edit-name = Hora
time-edit-placeholder = Seleccione una hora

date-time-edit-name = Fecha y hora
date-time-edit-placeholder = Seleccione fecha y hora
date-time-edit-date-name = Fecha
date-time-edit-time-name = Hora
date-time-edit-trigger-tooltip = Abrir calendario
date-range-edit-name = Intervalo de fechas
date-range-edit-placeholder = Seleccione un intervalo de fechas
date-range-edit-start-name = Fecha de inicio
date-range-edit-end-name = Fecha de fin
date-range-edit-trigger-tooltip = Abrir calendario de intervalos

# Mensajes de validación (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Corregido automáticamente a { $value }
validation-corrected-with-notes = Corregido automáticamente: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = día { $raw } → { $clamped } (último día del mes)
validation-clamped-to-range = ajustado al intervalo permitido
validation-segment-year = año
validation-segment-month = mes
validation-segment-day = día
validation-segment-hour = hora
validation-segment-minute = minuto
validation-segment-second = segundo
validation-segment-value = valor
date-edit-validation-not-a-date = Fecha no válida
time-edit-validation-not-a-time = Hora no válida

# ── selector de color ──
color-picker-name = Selector de color
color-picker-hue-label = Tono
color-picker-saturation-label = Saturación
color-picker-value-label = Brillo
color-picker-alpha-label = Opacidad
color-picker-red-label = Rojo
color-picker-green-label = Verde
color-picker-blue-label = Azul
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Color seleccionado
color-picker-current-color-readout = Color seleccionado { $hex }
color-picker-swatches-name = Muestras predefinidas
color-picker-swatch-label = Muestra { $hex }
color-picker-swatch-selected-suffix = , seleccionada
color-picker-changed-announcement = Color cambiado a { $hex }
color-picker-done-label = Listo
color-picker-cancel-label = Cancelar
color-edit-trigger-name = Color { $hex }
color-edit-trigger-name-empty = Color, ninguno
color-edit-trigger-tooltip = Abrir selector de color
hex-color-input-invalid = Color hexadecimal no válido (se esperaba #RRGGBB)
hex-color-input-invalid-with-alpha = Color hexadecimal no válido (se esperaba #RRGGBB o #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } ampliado a { $value }
hex-color-input-corrected-uppercase = Normalizado a { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
