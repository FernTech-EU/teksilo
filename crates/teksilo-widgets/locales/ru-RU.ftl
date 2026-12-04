# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Russian (русский) translation.
#
# Runtime-only: applications that register this locale via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# get these translations alongside en-US. Keys missing from ru-RU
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
    Гистограмма, { $series ->
        [one] { $series } ряд
        [few] { $series } ряда
        [many] { $series } рядов
       *[other] { $series } ряда
    }, { $categories ->
        [one] { $categories } категория
        [few] { $categories } категории
        [many] { $categories } категорий
       *[other] { $categories } категории
    }
chart-line-summary =
    Линейный график, { $series ->
        [one] { $series } ряд
        [few] { $series } ряда
        [many] { $series } рядов
       *[other] { $series } ряда
    }
chart-pie-summary =
    Круговая диаграмма, { $slices ->
        [one] { $slices } сектор
        [few] { $slices } сектора
        [many] { $slices } секторов
       *[other] { $slices } сектора
    }
chart-legend-name = Легенда диаграммы

