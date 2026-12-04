# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Finnish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/fi-FI.ftl says
# how an application registers and overrides it.

# Kalenteri / DateEdit / TimeEdit / DateTimeEdit. Katso
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# ja yhteiset moduulit polussa crates/teksilo-widgets-pickers/src/common/datetime/.
# Kuukausien nimet ovat CLDR:n erillismuotoja (nominatiivi), koska niitä
# käytetään yksinään kuukausiruudukossa. Kokonaiset päivämäärät, joissa
# kuukausi on partitiivissa, muotoilee ICU, eivätkä ne tule tästä tiedostosta.
calendar-month-long-january = tammikuu
calendar-month-long-february = helmikuu
calendar-month-long-march = maaliskuu
calendar-month-long-april = huhtikuu
calendar-month-long-may = toukokuu
calendar-month-long-june = kesäkuu
calendar-month-long-july = heinäkuu
calendar-month-long-august = elokuu
calendar-month-long-september = syyskuu
calendar-month-long-october = lokakuu
calendar-month-long-november = marraskuu
calendar-month-long-december = joulukuu

calendar-month-short-january = tammi
calendar-month-short-february = helmi
calendar-month-short-march = maalis
calendar-month-short-april = huhti
calendar-month-short-may = touko
calendar-month-short-june = kesä
calendar-month-short-july = heinä
calendar-month-short-august = elo
calendar-month-short-september = syys
calendar-month-short-october = loka
calendar-month-short-november = marras
calendar-month-short-december = joulu

calendar-weekday-long-monday = maanantai
calendar-weekday-long-tuesday = tiistai
calendar-weekday-long-wednesday = keskiviikko
calendar-weekday-long-thursday = torstai
calendar-weekday-long-friday = perjantai
calendar-weekday-long-saturday = lauantai
calendar-weekday-long-sunday = sunnuntai

calendar-weekday-short-monday = ma
calendar-weekday-short-tuesday = ti
calendar-weekday-short-wednesday = ke
calendar-weekday-short-thursday = to
calendar-weekday-short-friday = pe
calendar-weekday-short-saturday = la
calendar-weekday-short-sunday = su

calendar-weekday-narrow-monday = M
calendar-weekday-narrow-tuesday = T
calendar-weekday-narrow-wednesday = K
calendar-weekday-narrow-thursday = T
calendar-weekday-narrow-friday = P
calendar-weekday-narrow-saturday = L
calendar-weekday-narrow-sunday = S

calendar-button-previous-month = Edellinen kuukausi
calendar-button-next-month = Seuraava kuukausi
calendar-button-previous-year = Edellinen vuosi
calendar-button-next-year = Seuraava vuosi
calendar-button-today = Tänään
calendar-button-month-picker = Valitse kuukausi
calendar-button-year-picker = Valitse vuosi
calendar-week-number-column = Vk
calendar-name = Kalenteri
calendar-months-grid-label = Kuukaudet
calendar-years-grid-label = Vuodet
calendar-name-with-month = Kalenteri, { $month }
calendar-value-with-selection = { $focused } (valittu: { $selection })
calendar-value-on-selection = { $date } (valittu)
calendar-date-range = { $start } – { $end }
calendar-decade = vuodet { $start }–{ $end }
calendar-range-status = Valittu: { $start } – { $end }

date-edit-segment-year = Vuosi
date-edit-segment-month = Kuukausi
date-edit-segment-day = Päivä
date-edit-calendar-button = Valitse päivämäärä
date-range-edit-dialog-name = Valitse aikaväli
date-edit-dialog-description = Enter valitsee päivämäärän, Esc peruuttaa.
date-range-edit-dialog-description = Enter ensimmäisen päivän kohdalla ja sitten viimeisen kohdalla valitsee aikavälin. Esc peruuttaa.
date-edit-committed = Päivämääräksi asetettiin { $date }
date-range-edit-committed = Aikaväli asetettiin alkamaan { $start } ja päättymään { $end }
date-time-edit-committed = Päivämääräksi ja ajaksi asetettiin { $value }
date-edit-trigger-tooltip = Avaa kalenteri
date-edit-name = Päivämäärä
date-edit-placeholder = Valitse päivämäärä

time-edit-segment-hour = Tunti
time-edit-segment-minute = Minuutti
time-edit-segment-second = Sekunti
time-edit-segment-period = ap./ip.
time-edit-period-am = ap.
time-edit-period-pm = ip.
time-edit-name = Kellonaika
time-edit-placeholder = Valitse kellonaika

date-time-edit-name = Päivämäärä ja kellonaika
date-time-edit-placeholder = Valitse päivämäärä ja kellonaika
date-time-edit-date-name = Päivämäärä
date-time-edit-time-name = Kellonaika
date-time-edit-trigger-tooltip = Avaa kalenteri
date-range-edit-name = Päivämääräväli
date-range-edit-placeholder = Valitse päivämääräväli
date-range-edit-start-name = Alkamispäivä
date-range-edit-end-name = Päättymispäivä
date-range-edit-trigger-tooltip = Avaa päivämäärävälin kalenteri

# Kelpoisuustarkistuksen palaute (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Korjattu automaattisesti arvoksi { $value }
validation-corrected-with-notes = Korjattu automaattisesti: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = päivä { $raw } → { $clamped } (kuukauden viimeinen päivä)
validation-clamped-to-range = rajattu sallitulle välille
validation-segment-year = vuosi
validation-segment-month = kuukausi
validation-segment-day = päivä
validation-segment-hour = tunti
validation-segment-minute = minuutti
validation-segment-second = sekunti
validation-segment-value = arvo
date-edit-validation-not-a-date = Virheellinen päivämäärä
time-edit-validation-not-a-time = Virheellinen kellonaika

# ── värivalitsin ──
color-picker-name = Värivalitsin
color-picker-hue-label = Sävy
color-picker-saturation-label = Kylläisyys
color-picker-value-label = Kirkkaus
color-picker-alpha-label = Peittävyys
color-picker-red-label = Punainen
color-picker-green-label = Vihreä
color-picker-blue-label = Sininen
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Heksa
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Valittu väri
color-picker-current-color-readout = Valittu väri { $hex }
color-picker-swatches-name = Värimallit
color-picker-swatch-label = Värimalli { $hex }
color-picker-swatch-selected-suffix = , valittu
color-picker-changed-announcement = Väriksi vaihdettiin { $hex }
color-picker-done-label = Valmis
color-picker-cancel-label = Peruuta
color-edit-trigger-name = Väri { $hex }
color-edit-trigger-name-empty = Väri, ei valintaa
color-edit-trigger-tooltip = Avaa värivalitsin
hex-color-input-invalid = Virheellinen heksaväri (odotettiin muotoa #RRGGBB)
hex-color-input-invalid-with-alpha = Virheellinen heksaväri (odotettiin muotoa #RRGGBB tai #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } laajennettiin muotoon { $value }
hex-color-input-corrected-uppercase = Normalisoitiin muotoon { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
