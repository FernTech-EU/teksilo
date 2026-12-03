# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Cadeias do teksilo-widgets — tradução para português europeu.
#
# Apenas em tempo de execução: as aplicações que registam esta localização
# através de `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# obtêm estas traduções juntamente com en-US. As chaves em falta em pt-PT
# recorrem à origem en-US através da cadeia de recurso manual de
# `I18nManager::resolve_widget` (substituição da aplicação ativa → framework
# ativo → origem da substituição da aplicação → origem do framework →
# marcador da chave). Este é o recurso do próprio teksilo-i18n e não o
# recurso por chave incorporado no `fluent-bundle` — cada `FluentBundle` é
# construído com uma única localização na sua cadeia e a pesquisa
# multilocalização é tratada na camada `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Gráfico de barras, { $series ->
        [one] { $series } série
       *[other] { $series } séries
    }, { $categories ->
        [one] { $categories } categoria
       *[other] { $categories } categorias
    }
chart-line-summary =
    Gráfico de linhas, { $series ->
        [one] { $series } série
       *[other] { $series } séries
    }
chart-pie-summary =
    Gráfico circular, { $slices ->
        [one] { $slices } setor
       *[other] { $slices } setores
    }
chart-legend-name = Legenda do gráfico

