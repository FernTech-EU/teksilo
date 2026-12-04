# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Frameworkteksten van teksilo-widgets — Nederlandse vertaling.
#
# Alleen tijdens runtime: toepassingen die deze locale registreren via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# krijgen deze vertalingen naast en-US. Sleutels die in nl-NL ontbreken
# vallen terug op de bron en-US via de handmatige terugvalketen van
# `I18nManager::resolve_widget` (app-override actief → framework actief →
# app-override bron → framework bron → sleutelplaatshouder). Dit is de
# eigen terugval van teksilo-i18n, niet de ingebouwde terugval per sleutel
# van `fluent-bundle` — elke `FluentBundle` wordt met één enkele locale in
# zijn keten opgebouwd, en het opzoeken over meerdere locales gebeurt op
# het niveau van `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Staafdiagram, { $series ->
        [one] { $series } reeks
       *[other] { $series } reeksen
    }, { $categories ->
        [one] { $categories } categorie
       *[other] { $categories } categorieën
    }
chart-line-summary =
    Lijndiagram, { $series ->
        [one] { $series } reeks
       *[other] { $series } reeksen
    }
chart-pie-summary =
    Cirkeldiagram, { $slices ->
        [one] { $slices } segment
       *[other] { $slices } segmenten
    }
chart-legend-name = Legenda van de grafiek

