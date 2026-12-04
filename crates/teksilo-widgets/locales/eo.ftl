# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Esperanto translation.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Stangodiagramo, { $series ->
        [one] { $series } serio
       *[other] { $series } serioj
    }, { $categories ->
        [one] { $categories } kategorio
       *[other] { $categories } kategorioj
    }
chart-line-summary =
    Liniodiagramo, { $series ->
        [one] { $series } serio
       *[other] { $series } serioj
    }
chart-pie-summary =
    Tortodiagramo, { $slices ->
        [one] { $slices } sektoro
       *[other] { $slices } sektoroj
    }
chart-legend-name = Legendo de la diagramo

