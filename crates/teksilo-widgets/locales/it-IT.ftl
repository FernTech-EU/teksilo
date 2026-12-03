# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — traduzione italiana.
#
# Solo a runtime: le applicazioni che registrano questa lingua tramite
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# ottengono queste traduzioni accanto a en-US. Le chiavi assenti da
# it-IT ricadono sulla sorgente en-US attraverso la catena di fallback
# manuale di `I18nManager::resolve_widget` (override applicativo attivo →
# framework attivo → sorgente dell'override applicativo → sorgente del
# framework → segnaposto della chiave). Si tratta del fallback proprio di
# teksilo-i18n, non di quello per chiave incorporato in `fluent-bundle`:
# ogni `FluentBundle` viene costruito con una sola lingua nella propria
# catena e la ricerca multilingue è gestita al livello di `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Grafico a barre, { $series ->
        [one] { $series } serie
       *[other] { $series } serie
    }, { $categories ->
        [one] { $categories } categoria
       *[other] { $categories } categorie
    }
chart-line-summary =
    Grafico a linee, { $series ->
        [one] { $series } serie
       *[other] { $series } serie
    }
chart-pie-summary =
    Grafico a torta, { $slices ->
        [one] { $slices } spicchio
       *[other] { $slices } spicchi
    }
chart-legend-name = Legenda del grafico

