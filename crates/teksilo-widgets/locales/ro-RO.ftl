# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Șirurile cadrului teksilo-widgets — traducerea în limba română.
#
# Doar la execuție: aplicațiile care înregistrează această limbă prin
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# primesc aceste traduceri alături de en-US. Cheile absente din ro-RO
# revin la sursa en-US prin lanțul manual de rezervă din
# `I18nManager::resolve_widget` (suprascrierea aplicației activă →
# cadrul activ → sursa suprascrierii aplicației → sursa cadrului →
# substituentul cheii). Este mecanismul propriu al teksilo-i18n, nu
# rezerva per-cheie a `fluent-bundle` — fiecare `FluentBundle` este
# construit cu o singură limbă în lanț, iar căutarea multilingvă se
# face la nivelul `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Diagramă cu bare, { $series ->
        [one] { $series } serie
        [few] { $series } serii
       *[other] { $series } de serii
    }, { $categories ->
        [one] { $categories } categorie
        [few] { $categories } categorii
       *[other] { $categories } de categorii
    }
chart-line-summary =
    Diagramă cu linii, { $series ->
        [one] { $series } serie
        [few] { $series } serii
       *[other] { $series } de serii
    }
chart-pie-summary =
    Diagramă circulară, { $slices ->
        [one] { $slices } sector
        [few] { $slices } sectoare
       *[other] { $slices } de sectoare
    }
chart-legend-name = Legenda diagramei

