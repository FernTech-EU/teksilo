# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets Framework-Zeichenketten — deutsche Übersetzung.
#
# Nur zur Laufzeit: Anwendungen, die dieses Gebietsschema über
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# registrieren, erhalten diese Übersetzungen zusätzlich zu en-US. In
# de-DE fehlende Schlüssel fallen über die manuelle Fallback-Kette von
# `I18nManager::resolve_widget` auf die Quelle en-US zurück
# (App-Überschreibung aktiv → Framework aktiv → App-Überschreibung
# Quelle → Framework-Quelle → Schlüsselplatzhalter). Das ist der
# eigene Fallback von teksilo-i18n, nicht der eingebaute Fallback pro
# Schlüssel von `fluent-bundle` — jedes `FluentBundle` wird mit nur
# einem Gebietsschema in seiner Kette erzeugt, die Suche über mehrere
# Gebietsschemata erfolgt in der Schicht `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Balkendiagramm, { $series ->
        [one] { $series } Datenreihe
       *[other] { $series } Datenreihen
    }, { $categories ->
        [one] { $categories } Kategorie
       *[other] { $categories } Kategorien
    }
chart-line-summary =
    Liniendiagramm, { $series ->
        [one] { $series } Datenreihe
       *[other] { $series } Datenreihen
    }
chart-pie-summary =
    Kreisdiagramm, { $slices ->
        [one] { $slices } Segment
       *[other] { $slices } Segmente
    }
chart-legend-name = Diagrammlegende

