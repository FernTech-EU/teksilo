# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Cadenas del framework teksilo-widgets — traducción al español (España).
#
# Solo en tiempo de ejecución: las aplicaciones que registran esta
# configuración regional mediante
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# obtienen estas traducciones junto a en-US. Las claves que falten en
# es-ES recurren al original en-US a través de la cadena de reserva
# manual de `I18nManager::resolve_widget` (anulación de la aplicación
# activa → framework activo → origen de la anulación de la aplicación →
# origen del framework → marcador de la clave). Se trata de la reserva
# propia de teksilo-i18n, no de la reserva por clave integrada en
# `fluent-bundle`: cada `FluentBundle` se construye con una sola
# configuración regional en su cadena, y la búsqueda multilingüe se
# resuelve en la capa `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Gráfico de barras, { $series ->
        [one] { $series } serie
       *[other] { $series } series
    }, { $categories ->
        [one] { $categories } categoría
       *[other] { $categories } categorías
    }
chart-line-summary =
    Gráfico de líneas, { $series ->
        [one] { $series } serie
       *[other] { $series } series
    }
chart-pie-summary =
    Gráfico circular, { $slices ->
        [one] { $slices } sector
       *[other] { $slices } sectores
    }
chart-legend-name = Leyenda del gráfico

