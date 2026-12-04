# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Swedish translation.
#
# Runtime-only: applications that register this locale via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# get these translations alongside en-US. Keys missing from sv-SE
# fall back to the en-US source via `I18nManager::resolve_widget`'s
# manual fallback chain (app override active → framework active →
# app override source → framework source → key placeholder). This is
# teksilo-i18n's own fallback, not `fluent-bundle`'s built-in per-key
# fallback — each `FluentBundle` is constructed with a single locale
# in its chain, and the multi-locale lookup is handled at the
# `I18nManager` layer.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Stapeldiagram, { $series ->
        [one] { $series } serie
       *[other] { $series } serier
    }, { $categories ->
        [one] { $categories } kategori
       *[other] { $categories } kategorier
    }
chart-line-summary =
    Linjediagram, { $series ->
        [one] { $series } serie
       *[other] { $series } serier
    }
chart-pie-summary =
    Cirkeldiagram, { $slices ->
        [one] { $slices } sektor
       *[other] { $slices } sektorer
    }
chart-legend-name = Diagramförklaring

