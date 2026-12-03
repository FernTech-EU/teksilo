# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Czech translation (čeština).
#
# Runtime-only: applications that register this locale via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# get these translations alongside en-US. Keys missing from cs-CZ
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
    Sloupcový graf, { $series ->
        [one] { $series } řada
        [few] { $series } řady
        [many] { $series } řady
       *[other] { $series } řad
    }, { $categories ->
        [one] { $categories } kategorie
        [few] { $categories } kategorie
        [many] { $categories } kategorie
       *[other] { $categories } kategorií
    }
chart-line-summary =
    Spojnicový graf, { $series ->
        [one] { $series } řada
        [few] { $series } řady
        [many] { $series } řady
       *[other] { $series } řad
    }
chart-pie-summary =
    Výsečový graf, { $slices ->
        [one] { $slices } výseč
        [few] { $slices } výseče
        [many] { $slices } výseče
       *[other] { $slices } výsečí
    }
chart-legend-name = Legenda grafu

