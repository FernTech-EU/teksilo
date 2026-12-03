# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the French messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/fr-FR.ftl says
# how an application registers and overrides it.

# Calendrier / DateEdit / TimeEdit / DateTimeEdit. Voir
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# et les modules communs sous crates/teksilo-widgets-pickers/src/common/datetime/.
calendar-month-long-january = janvier
calendar-month-long-february = février
calendar-month-long-march = mars
calendar-month-long-april = avril
calendar-month-long-may = mai
calendar-month-long-june = juin
calendar-month-long-july = juillet
calendar-month-long-august = août
calendar-month-long-september = septembre
calendar-month-long-october = octobre
calendar-month-long-november = novembre
calendar-month-long-december = décembre

calendar-month-short-january = janv.
calendar-month-short-february = févr.
calendar-month-short-march = mars
calendar-month-short-april = avr.
calendar-month-short-may = mai
calendar-month-short-june = juin
calendar-month-short-july = juil.
calendar-month-short-august = août
calendar-month-short-september = sept.
calendar-month-short-october = oct.
calendar-month-short-november = nov.
calendar-month-short-december = déc.

calendar-weekday-long-monday = lundi
calendar-weekday-long-tuesday = mardi
calendar-weekday-long-wednesday = mercredi
calendar-weekday-long-thursday = jeudi
calendar-weekday-long-friday = vendredi
calendar-weekday-long-saturday = samedi
calendar-weekday-long-sunday = dimanche

calendar-weekday-short-monday = lun.
calendar-weekday-short-tuesday = mar.
calendar-weekday-short-wednesday = mer.
calendar-weekday-short-thursday = jeu.
calendar-weekday-short-friday = ven.
calendar-weekday-short-saturday = sam.
calendar-weekday-short-sunday = dim.

calendar-weekday-narrow-monday = L
calendar-weekday-narrow-tuesday = M
calendar-weekday-narrow-wednesday = M
calendar-weekday-narrow-thursday = J
calendar-weekday-narrow-friday = V
calendar-weekday-narrow-saturday = S
calendar-weekday-narrow-sunday = D

calendar-button-previous-month = Mois précédent
calendar-button-next-month = Mois suivant
calendar-button-previous-year = Année précédente
calendar-button-next-year = Année suivante
calendar-button-today = Aujourd'hui
calendar-button-month-picker = Choisir le mois
calendar-button-year-picker = Choisir l'année
calendar-week-number-column = Sem.
calendar-name = Calendrier
calendar-name-with-month = Calendrier, { $month }
calendar-value-with-selection = { $focused } (sélection : { $selection })
calendar-value-on-selection = { $date } (sélectionné)
calendar-date-range = du { $start } au { $end }
calendar-decade = de { $start } à { $end }
calendar-range-status = Sélection : { $start } – { $end }
calendar-months-grid-label = Mois
calendar-years-grid-label = Années

date-edit-segment-year = Année
date-edit-segment-month = Mois
date-edit-segment-day = Jour
date-edit-calendar-button = Choisir une date
date-range-edit-dialog-name = Choisir une période
date-edit-dialog-description = Entrée choisit la date, Échap annule.
date-range-edit-dialog-description = Entrée sur le premier jour, puis sur le dernier, choisit la période. Échap annule.
date-edit-committed = Date choisie : { $date }
date-range-edit-committed = Période choisie du { $start } au { $end }
date-time-edit-committed = Date et heure choisies : { $value }
date-edit-trigger-tooltip = Ouvrir le calendrier
date-edit-name = Date
date-edit-placeholder = Sélectionner une date

time-edit-segment-hour = Heure
time-edit-segment-minute = Minute
time-edit-segment-second = Seconde
time-edit-segment-period = AM/PM
time-edit-period-am = AM
time-edit-period-pm = PM
time-edit-name = Heure
time-edit-placeholder = Sélectionner une heure

date-time-edit-name = Date et heure
date-time-edit-placeholder = Sélectionner la date et l'heure
date-time-edit-date-name = Date
date-time-edit-time-name = Heure
date-time-edit-trigger-tooltip = Ouvrir le calendrier
date-range-edit-name = Plage de dates
date-range-edit-placeholder = Sélectionner une plage de dates
date-range-edit-start-name = Date de début
date-range-edit-end-name = Date de fin
date-range-edit-trigger-tooltip = Ouvrir le calendrier de plage

# Validation feedback (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Corrigé en { $value }
validation-corrected-with-notes = Corrigé : { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = jour { $raw } → { $clamped } (dernier jour du mois)
validation-clamped-to-range = ramené à la plage autorisée
validation-segment-year = année
validation-segment-month = mois
validation-segment-day = jour
validation-segment-hour = heure
validation-segment-minute = minute
validation-segment-second = seconde
validation-segment-value = valeur
date-edit-validation-not-a-date = Date invalide
time-edit-validation-not-a-time = Heure invalide

# ── color picker ──
color-picker-name = Sélecteur de couleur
color-picker-hue-label = Teinte
color-picker-saturation-label = Saturation
color-picker-value-label = Luminosité
color-picker-alpha-label = Opacité
color-picker-red-label = Rouge
color-picker-green-label = Vert
color-picker-blue-label = Bleu
color-picker-red-short = R
color-picker-green-short = V
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = T
color-picker-saturation-short = S
color-picker-value-short = L
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Couleur sélectionnée
color-picker-current-color-readout = Couleur sélectionnée { $hex }
color-picker-swatches-name = Nuances prédéfinies
color-picker-swatch-label = Nuance { $hex }
color-picker-swatch-selected-suffix = , sélectionnée
color-picker-changed-announcement = Couleur changée en { $hex }
color-picker-done-label = Terminé
color-picker-cancel-label = Annuler
color-edit-trigger-name = Couleur { $hex }
color-edit-trigger-name-empty = Couleur, aucune
color-edit-trigger-tooltip = Ouvrir le sélecteur de couleur
hex-color-input-invalid = Code couleur hexadécimal invalide (attendu #RRGGBB)
hex-color-input-invalid-with-alpha = Code couleur hexadécimal invalide (attendu #RRGGBB ou #RRGGBBAA)
hex-color-input-corrected-shortform = { $raw } développé en { $value }
hex-color-input-corrected-uppercase = Normalisé en { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
