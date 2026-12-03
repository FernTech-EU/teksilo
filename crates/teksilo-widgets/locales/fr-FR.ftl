# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — French translation.
#
# Runtime-only: applications that register this locale via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# get these translations alongside en-US. Keys missing from fr-FR
# fall back to the en-US source via `I18nManager::resolve_widget`'s
# manual fallback chain (app override active → framework active →
# app override source → framework source → key placeholder). This is
# teksilo-i18n's own fallback, not `fluent-bundle`'s built-in per-key
# fallback — each `FluentBundle` is constructed with a single locale
# in its chain, and the multi-locale lookup is handled at the
# `I18nManager` layer.

# teksilo-charts : BarChart, LineChart, PieChart, ChartLegend. Ces clés
# figurent aussi dans crates/teksilo-charts/locales/en-US.ftl.
chart-bar-summary =
    Graphique à barres, { $series ->
        [one] { $series } série
       *[other] { $series } séries
    }, { $categories ->
        [one] { $categories } catégorie
       *[other] { $categories } catégories
    }
chart-line-summary =
    Graphique en courbes, { $series ->
        [one] { $series } série
       *[other] { $series } séries
    }
chart-pie-summary =
    Graphique en secteurs, { $slices ->
        [one] { $slices } secteur
       *[other] { $slices } secteurs
    }
chart-legend-name = Légende du graphique

