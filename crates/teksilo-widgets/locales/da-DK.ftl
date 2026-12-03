# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework-strenge — dansk oversættelse.
#
# Kun ved kørsel: programmer, der registrerer denne lokalitet via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`,
# får disse oversættelser ved siden af en-US. Nøgler, der mangler i
# da-DK, falder tilbage til en-US-kilden via
# `I18nManager::resolve_widget`s manuelle fallback-kæde
# (programoverstyring aktiv → framework aktiv → programoverstyring kilde
# → framework kilde → nøgleerstatning). Det er teksilo-i18n's egen
# fallback, ikke `fluent-bundle`s indbyggede fallback pr. nøgle — hvert
# `FluentBundle` oprettes med én enkelt lokalitet i sin kæde, og
# opslag på tværs af lokaliteter håndteres i `I18nManager`-laget.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Søjlediagram, { $series ->
        [one] { $series } serie
       *[other] { $series } serier
    }, { $categories ->
        [one] { $categories } kategori
       *[other] { $categories } kategorier
    }
chart-line-summary =
    Kurvediagram, { $series ->
        [one] { $series } serie
       *[other] { $series } serier
    }
chart-pie-summary =
    Cirkeldiagram, { $slices ->
        [one] { $slices } sektor
       *[other] { $slices } sektorer
    }
chart-legend-name = Diagramforklaring

