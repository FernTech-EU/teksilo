# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-kehyksen käyttöliittymätekstit — suomenkielinen käännös.
#
# Vain ajonaikainen: sovellukset, jotka rekisteröivät tämän kielialueen
# kutsulla `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`,
# saavat nämä käännökset en-US-tiedoston rinnalle. Avaimet, joita fi-FI:stä
# puuttuu, haetaan varalta en-US-lähdetiedostosta `I18nManager::resolve_widget`-
# funktion varamekanismilla (sovelluksen ohitus aktiivisena → kehys aktiivisena
# → sovelluksen ohitus lähdekielellä → kehys lähdekielellä → avaimen nimi).
# Kyseessä on teksilo-i18n:n oma varamekanismi, ei `fluent-bundle`-kirjaston
# avainkohtainen vara — jokainen `FluentBundle` rakennetaan yhdellä
# kielialueella, ja monikielinen haku hoidetaan `I18nManager`-kerroksessa.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Pylväskaavio, { $series ->
        [one] { $series } sarja
       *[other] { $series } sarjaa
    }, { $categories ->
        [one] { $categories } luokka
       *[other] { $categories } luokkaa
    }
chart-line-summary =
    Viivakaavio, { $series ->
        [one] { $series } sarja
       *[other] { $series } sarjaa
    }
chart-pie-summary =
    Ympyräkaavio, { $slices ->
        [one] { $slices } sektori
       *[other] { $slices } sektoria
    }
chart-legend-name = Kaavion selite

