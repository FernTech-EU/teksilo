# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Συμβολοσειρές του teksilo-widgets — ελληνική μετάφραση.
#
# Μόνο κατά την εκτέλεση: οι εφαρμογές που δηλώνουν αυτήν τη γλώσσα μέσω
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# λαμβάνουν αυτές τις μεταφράσεις μαζί με τα en-US. Τα κλειδιά που
# λείπουν από το el-GR επανέρχονται στην πηγή en-US μέσω της χειροκίνητης
# αλυσίδας εφεδρείας της `I18nManager::resolve_widget` (παράκαμψη
# εφαρμογής ενεργή → πλαίσιο ενεργό → πηγή παράκαμψης εφαρμογής → πηγή
# πλαισίου → σύμβολο κράτησης θέσης του κλειδιού). Πρόκειται για την
# εφεδρεία του ίδιου του teksilo-i18n και όχι για την ενσωματωμένη
# ανά κλειδί εφεδρεία του `fluent-bundle` — κάθε `FluentBundle`
# κατασκευάζεται με μία μόνο γλώσσα στην αλυσίδα του και η αναζήτηση σε
# πολλές γλώσσες γίνεται στο επίπεδο του `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Ραβδόγραμμα, { $series ->
        [one] { $series } σειρά
       *[other] { $series } σειρές
    }, { $categories ->
        [one] { $categories } κατηγορία
       *[other] { $categories } κατηγορίες
    }
chart-line-summary =
    Γράφημα γραμμών, { $series ->
        [one] { $series } σειρά
       *[other] { $series } σειρές
    }
chart-pie-summary =
    Κυκλικό γράφημα, { $slices ->
        [one] { $slices } τομέας
       *[other] { $slices } τομείς
    }
chart-legend-name = Υπόμνημα γραφήματος

