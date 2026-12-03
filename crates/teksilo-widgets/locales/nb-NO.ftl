# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Rammeverkstrenger for teksilo-widgets — oversettelse til norsk bokmål.
#
# Kun ved kjøretid: programmer som registrerer denne lokaliteten via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# får disse oversettelsene ved siden av en-US. Nøkler som mangler i
# nb-NO, faller tilbake til kilden i en-US via den manuelle
# tilbakefallskjeden i `I18nManager::resolve_widget` (programoverstyring
# aktiv → rammeverk aktivt → programoverstyring kilde → rammeverk kilde
# → nøkkelplassholder). Dette er teksilo-i18n sin egen mekanisme, ikke
# den innebygde per-nøkkel-mekanismen i `fluent-bundle` — hver
# `FluentBundle` bygges med bare én lokalitet i kjeden, og oppslag på
# tvers av lokaliteter håndteres i `I18nManager`-laget.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Stolpediagram, { $series ->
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
    Sektordiagram, { $slices ->
        [one] { $slices } sektor
       *[other] { $slices } sektorer
    }
chart-legend-name = Diagramforklaring

