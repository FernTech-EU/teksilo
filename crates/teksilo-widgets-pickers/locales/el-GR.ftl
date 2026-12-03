# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Greek messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/el-GR.ftl says
# how an application registers and overrides it.

# Ημερολόγιο / DateEdit / TimeEdit / DateTimeEdit. Βλ.
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# και τα κοινά αρθρώματα στο crates/teksilo-widgets-pickers/src/common/datetime/.
# Ονόματα μηνών και ημερών κατά CLDR (πλήρη / σύντομα / στενά).
calendar-month-long-january = Ιανουάριος
calendar-month-long-february = Φεβρουάριος
calendar-month-long-march = Μάρτιος
calendar-month-long-april = Απρίλιος
calendar-month-long-may = Μάιος
calendar-month-long-june = Ιούνιος
calendar-month-long-july = Ιούλιος
calendar-month-long-august = Αύγουστος
calendar-month-long-september = Σεπτέμβριος
calendar-month-long-october = Οκτώβριος
calendar-month-long-november = Νοέμβριος
calendar-month-long-december = Δεκέμβριος

calendar-month-short-january = Ιαν
calendar-month-short-february = Φεβ
calendar-month-short-march = Μάρ
calendar-month-short-april = Απρ
calendar-month-short-may = Μάι
calendar-month-short-june = Ιούν
calendar-month-short-july = Ιούλ
calendar-month-short-august = Αύγ
calendar-month-short-september = Σεπ
calendar-month-short-october = Οκτ
calendar-month-short-november = Νοέ
calendar-month-short-december = Δεκ

calendar-weekday-long-monday = Δευτέρα
calendar-weekday-long-tuesday = Τρίτη
calendar-weekday-long-wednesday = Τετάρτη
calendar-weekday-long-thursday = Πέμπτη
calendar-weekday-long-friday = Παρασκευή
calendar-weekday-long-saturday = Σάββατο
calendar-weekday-long-sunday = Κυριακή

calendar-weekday-short-monday = Δευ
calendar-weekday-short-tuesday = Τρί
calendar-weekday-short-wednesday = Τετ
calendar-weekday-short-thursday = Πέμ
calendar-weekday-short-friday = Παρ
calendar-weekday-short-saturday = Σάβ
calendar-weekday-short-sunday = Κυρ

calendar-weekday-narrow-monday = Δ
calendar-weekday-narrow-tuesday = Τ
calendar-weekday-narrow-wednesday = Τ
calendar-weekday-narrow-thursday = Π
calendar-weekday-narrow-friday = Π
calendar-weekday-narrow-saturday = Σ
calendar-weekday-narrow-sunday = Κ

calendar-button-previous-month = Προηγούμενος μήνας
calendar-button-next-month = Επόμενος μήνας
calendar-button-previous-year = Προηγούμενο έτος
calendar-button-next-year = Επόμενο έτος
calendar-button-today = Σήμερα
calendar-button-month-picker = Επιλογή μήνα
calendar-button-year-picker = Επιλογή έτους
calendar-week-number-column = Εβδ.
calendar-name = Ημερολόγιο
calendar-months-grid-label = Μήνες
calendar-years-grid-label = Έτη
calendar-name-with-month = Ημερολόγιο, { $month }
calendar-value-with-selection = { $focused } (επιλογή: { $selection })
calendar-value-on-selection = { $date } (επιλεγμένη)
calendar-date-range = από { $start } έως { $end }
calendar-decade = από { $start } έως { $end }
calendar-range-status = Επιλογή: { $start } – { $end }

date-edit-segment-year = Έτος
date-edit-segment-month = Μήνας
date-edit-segment-day = Ημέρα
date-edit-calendar-button = Επιλογή ημερομηνίας
date-range-edit-dialog-name = Επιλογή εύρους ημερομηνιών
date-edit-dialog-description = Το Enter επιλέγει την ημερομηνία, το Escape ακυρώνει.
date-range-edit-dialog-description = Το Enter στην πρώτη ημέρα και μετά στην τελευταία επιλέγει το εύρος. Το Escape ακυρώνει.
date-edit-committed = Η ημερομηνία ορίστηκε σε { $date }
date-range-edit-committed = Το εύρος ορίστηκε από { $start } έως { $end }
date-time-edit-committed = Η ημερομηνία και η ώρα ορίστηκαν σε { $value }
date-edit-trigger-tooltip = Άνοιγμα ημερολογίου
date-edit-name = Ημερομηνία
date-edit-placeholder = Επιλέξτε ημερομηνία

time-edit-segment-hour = Ώρα
time-edit-segment-minute = Λεπτό
time-edit-segment-second = Δευτερόλεπτο
time-edit-segment-period = π.μ./μ.μ.
time-edit-period-am = π.μ.
time-edit-period-pm = μ.μ.
time-edit-name = Ώρα
time-edit-placeholder = Επιλέξτε ώρα

date-time-edit-name = Ημερομηνία και ώρα
date-time-edit-placeholder = Επιλέξτε ημερομηνία και ώρα
date-time-edit-date-name = Ημερομηνία
date-time-edit-time-name = Ώρα
date-time-edit-trigger-tooltip = Άνοιγμα ημερολογίου
date-range-edit-name = Εύρος ημερομηνιών
date-range-edit-placeholder = Επιλέξτε εύρος ημερομηνιών
date-range-edit-start-name = Ημερομηνία έναρξης
date-range-edit-end-name = Ημερομηνία λήξης
date-range-edit-trigger-tooltip = Άνοιγμα ημερολογίου εύρους

# Σχόλια επικύρωσης (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = Αυτόματη διόρθωση σε { $value }
validation-corrected-with-notes = Αυτόματη διόρθωση: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = ημέρα { $raw } → { $clamped } (τελευταία ημέρα του μήνα)
validation-clamped-to-range = περιορίστηκε στο επιτρεπτό εύρος
validation-segment-year = έτος
validation-segment-month = μήνας
validation-segment-day = ημέρα
validation-segment-hour = ώρα
validation-segment-minute = λεπτό
validation-segment-second = δευτερόλεπτο
validation-segment-value = τιμή
date-edit-validation-not-a-date = Μη έγκυρη ημερομηνία
time-edit-validation-not-a-time = Μη έγκυρη ώρα

# ── επιλογέας χρώματος ──
color-picker-name = Επιλογέας χρώματος
color-picker-hue-label = Απόχρωση
color-picker-saturation-label = Κορεσμός
color-picker-value-label = Φωτεινότητα
color-picker-alpha-label = Αδιαφάνεια
color-picker-red-label = Κόκκινο
color-picker-green-label = Πράσινο
color-picker-blue-label = Μπλε
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = Επιλεγμένο χρώμα
color-picker-current-color-readout = Επιλεγμένο χρώμα { $hex }
color-picker-swatches-name = Προκαθορισμένα χρώματα
color-picker-swatch-label = Δείγμα χρώματος { $hex }
color-picker-swatch-selected-suffix = , επιλεγμένο
color-picker-changed-announcement = Το χρώμα άλλαξε σε { $hex }
color-picker-done-label = Τέλος
color-picker-cancel-label = Άκυρο
color-edit-trigger-name = Χρώμα { $hex }
color-edit-trigger-name-empty = Χρώμα, κανένα
color-edit-trigger-tooltip = Άνοιγμα επιλογέα χρώματος
hex-color-input-invalid = Μη έγκυρος δεκαεξαδικός κωδικός χρώματος (αναμένεται #RRGGBB)
hex-color-input-invalid-with-alpha = Μη έγκυρος δεκαεξαδικός κωδικός χρώματος (αναμένεται #RRGGBB ή #RRGGBBAA)
hex-color-input-corrected-shortform = Το { $raw } αναπτύχθηκε σε { $value }
hex-color-input-corrected-uppercase = Κανονικοποιήθηκε σε { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
