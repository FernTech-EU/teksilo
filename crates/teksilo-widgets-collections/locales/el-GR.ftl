# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Greek messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/el-GR.ftl says
# how an application registers and overrides it.

# Widget FontPicker. Βλ. crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = Γραμματοσειρά
font-picker-placeholder = Επιλέξτε γραμματοσειρά…

# Πλέγμα πλακιδίων. Δείτε το en-US.ftl για το πλήρες πλαίσιο και
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Κανένα επιλεγμένο στοιχείο
        [one] 1 επιλεγμένο στοιχείο
       *[other] { $count } επιλεγμένα στοιχεία
    }

grid-view-detail-name = Λεπτομέρειες στοιχείου { $position }

list-view-row-actions-hint = Πατήστε { $enter } για επεξεργασία της γραμμής. Το { $exit } επιστρέφει στη λίστα.

data-view-move-submenu = Μετακίνηση
data-view-move-up = Μετακίνηση πάνω
data-view-move-down = Μετακίνηση κάτω
data-view-move-to-top = Μετακίνηση στην κορυφή
data-view-move-to-bottom = Μετακίνηση στο τέλος της λίστας
data-view-move-left = Μετακίνηση αριστερά
data-view-move-right = Μετακίνηση δεξιά
data-view-move-to-start = Μετακίνηση στην αρχή
data-view-move-to-end = Μετακίνηση στο τέλος
data-view-move-into-previous = Μετακίνηση μέσα στο προηγούμενο
data-view-move-out-one-level = Μετακίνηση ένα επίπεδο πάνω
a11y-data-view-moved-to-position = { $name }: μετακινήθηκε στη θέση { $position } από { $count }
a11y-data-view-moved-to-position-unnamed = Μετακινήθηκε στη θέση { $position } από { $count }
a11y-data-view-moved-to-level = { $name }: μετακινήθηκε στο επίπεδο { $level }
a11y-data-view-moved-to-level-unnamed = Μετακινήθηκε στο επίπεδο { $level }

table-header-filter-trigger = Φιλτράρισμα { $column }
