# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Portuguese (European) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/pt-PT.ftl says
# how an application registers and overrides it.

# Calendário / DateEdit / TimeEdit / DateTimeEdit. Ver
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# e os módulos comuns em crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = janeiro
calendar-month-long-february = fevereiro
calendar-month-long-march = março
calendar-month-long-april = abril
calendar-month-long-may = maio
calendar-month-long-june = junho
calendar-month-long-july = julho
calendar-month-long-august = agosto
calendar-month-long-september = setembro
calendar-month-long-october = outubro
calendar-month-long-november = novembro
calendar-month-long-december = dezembro

calendar-month-short-january = jan.
calendar-month-short-february = fev.
calendar-month-short-march = mar.
calendar-month-short-april = abr.
calendar-month-short-may = mai.
calendar-month-short-june = jun.
calendar-month-short-july = jul.
calendar-month-short-august = ago.
calendar-month-short-september = set.
calendar-month-short-october = out.
calendar-month-short-november = nov.
calendar-month-short-december = dez.

calendar-weekday-long-monday = segunda-feira
calendar-weekday-long-tuesday = terça-feira
calendar-weekday-long-wednesday = quarta-feira
calendar-weekday-long-thursday = quinta-feira
calendar-weekday-long-friday = sexta-feira
calendar-weekday-long-saturday = sábado
calendar-weekday-long-sunday = domingo

calendar-weekday-short-monday = seg.
calendar-weekday-short-tuesday = ter.
calendar-weekday-short-wednesday = qua.
calendar-weekday-short-thursday = qui.
calendar-weekday-short-friday = sex.
calendar-weekday-short-saturday = sáb.
calendar-weekday-short-sunday = dom.

calendar-weekday-narrow-monday = S
calendar-weekday-narrow-tuesday = T
calendar-weekday-narrow-wednesday = Q
calendar-weekday-narrow-thursday = Q
calendar-weekday-narrow-friday = S
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = D

calendar-button-previous-month = Mês anterior
calendar-button-next-month = Mês seguinte
calendar-button-previous-year = Ano anterior
calendar-button-next-year = Ano seguinte
calendar-button-today = Hoje
calendar-button-month-picker = Escolher mês
calendar-button-year-picker = Escolher ano
calendar-week-number-column = Sem.
calendar-name = Calendário
calendar-months-grid-label = Meses
calendar-years-grid-label = Anos
calendar-name-with-month = Calendário, { $month }
calendar-value-with-selection = { $focused } (selecionado: { $selection })
calendar-value-on-selection = { $date } (selecionado)
calendar-date-range = de { $start } a { $end }
calendar-decade = de { $start } a { $end }
calendar-range-status = Seleção: { $start } – { $end }

date-edit-segment-year = Ano
date-edit-segment-month = Mês
date-edit-segment-day = Dia
date-edit-calendar-button = Escolher data
date-range-edit-dialog-name = Escolher um intervalo de datas
date-edit-dialog-description = Enter escolhe a data, Escape cancela.
date-range-edit-dialog-description = Enter no primeiro dia e depois no último escolhe o intervalo. Escape cancela.
date-edit-committed = Data definida: { $date }
date-range-edit-committed = Intervalo definido de { $start } a { $end }
date-time-edit-committed = Data e hora definidas: { $value }
date-edit-trigger-tooltip = Abrir calendário
date-edit-name = Data
date-edit-placeholder = Selecionar uma data

time-edit-segment-hour = Hora
time-edit-segment-minute = Minuto
time-edit-segment-second = Segundo
time-edit-segment-period = a.m./p.m.
time-edit-period-am = a.m.
time-edit-period-pm = p.m.
time-edit-name = Hora
time-edit-placeholder = Selecionar uma hora

date-time-edit-name = Data e hora
date-time-edit-placeholder = Selecionar a data e a hora
date-time-edit-date-name = Data
date-time-edit-time-name = Hora
date-time-edit-trigger-tooltip = Abrir calendário
date-range-edit-name = Intervalo de datas
date-range-edit-placeholder = Selecionar um intervalo de datas
date-range-edit-start-name = Data de início
date-range-edit-end-name = Data de fim
date-range-edit-trigger-tooltip = Abrir calendário de intervalos

# Comentários de validação (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Corrigido automaticamente para { $value }
validation-corrected-with-notes = Corrigido automaticamente: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = dia { $raw } → { $clamped } (último dia do mês)
validation-clamped-to-range = ajustado ao intervalo permitido
validation-segment-year = ano
validation-segment-month = mês
validation-segment-day = dia
validation-segment-hour = hora
validation-segment-minute = minuto
validation-segment-second = segundo
validation-segment-value = valor
date-edit-validation-not-a-date = Data inválida
time-edit-validation-not-a-time = Hora inválida

# ── seletor de cor ──
color-picker-name = Seletor de cor
color-picker-hue-label = Matiz
color-picker-saturation-label = Saturação
color-picker-value-label = Brilho
color-picker-alpha-label = Opacidade
color-picker-red-label = Vermelho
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
color-picker-current-color-label = Cor selecionada
color-picker-current-color-readout = Cor selecionada { $hex }
color-picker-swatches-name = Cores predefinidas
color-picker-swatch-label = Amostra { $hex }
color-picker-swatch-selected-suffix = , selecionada
color-picker-changed-announcement = Cor alterada para { $hex }
color-picker-done-label = Concluído
color-picker-cancel-label = Cancelar
color-edit-trigger-name = Cor { $hex }
color-edit-trigger-name-empty = Cor, nenhuma
color-edit-trigger-tooltip = Abrir seletor de cor
hex-color-input-invalid = Cor hexadecimal inválida (esperado #RRGGBB)
hex-color-input-invalid-with-alpha = Cor hexadecimal inválida (esperado #RRGGBB ou #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } expandido para { $value }
hex-color-input-corrected-uppercase = Normalizado para { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
