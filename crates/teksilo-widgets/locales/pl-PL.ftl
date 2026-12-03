# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Komunikaty frameworku teksilo-widgets — tłumaczenie polskie.
#
# Tylko w czasie działania programu: aplikacje, które rejestrują tę lokalizację
# przez `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`,
# otrzymują te tłumaczenia obok en-US. Klucze brakujące w pl-PL wracają do
# źródłowego en-US poprzez ręczny łańcuch zastępczy w
# `I18nManager::resolve_widget` (nadpisanie aplikacji aktywne → framework
# aktywny → źródło nadpisania aplikacji → źródło frameworku → nazwa klucza).
# Jest to własny mechanizm zastępczy teksilo-i18n, a nie wbudowany mechanizm
# `fluent-bundle` — każdy `FluentBundle` powstaje z jedną lokalizacją w
# łańcuchu, a wyszukiwanie wielojęzyczne odbywa się w warstwie `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Wykres słupkowy, { $series ->
        [one] { $series } seria
        [few] { $series } serie
        [many] { $series } serii
       *[other] { $series } serii
    }, { $categories ->
        [one] { $categories } kategoria
        [few] { $categories } kategorie
        [many] { $categories } kategorii
       *[other] { $categories } kategorii
    }
chart-line-summary =
    Wykres liniowy, { $series ->
        [one] { $series } seria
        [few] { $series } serie
        [many] { $series } serii
       *[other] { $series } serii
    }
chart-pie-summary =
    Wykres kołowy, { $slices ->
        [one] { $slices } wycinek
        [few] { $slices } wycinki
        [many] { $slices } wycinków
       *[other] { $slices } wycinka
    }
chart-legend-name = Legenda wykresu

