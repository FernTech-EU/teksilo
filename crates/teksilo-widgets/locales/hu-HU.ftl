# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets keretrendszer-szövegek — magyar (hu-HU) fordítás.
#
# Csak futásidőben érvényes: azok az alkalmazások kapják meg, amelyek az
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# hívással regisztrálják ezt a nyelvet. A hu-HU fájlból hiányzó kulcsok
# az en-US forrásra esnek vissza az `I18nManager::resolve_widget` saját
# tartalék láncán keresztül (alkalmazás-felülbírálás aktív → keretrendszer
# aktív → alkalmazás-felülbírálás forrás → keretrendszer forrás → kulcs
# helyőrzőként). Ez a teksilo-i18n saját tartalékmechanizmusa, nem a
# `fluent-bundle` beépített, kulcsonkénti tartaléka: minden `FluentBundle`
# egyetlen nyelvvel jön létre, a többnyelvű keresés az `I18nManager`
# rétegben történik.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Oszlopdiagram, { $series ->
        [one] { $series } adatsor
       *[other] { $series } adatsor
    }, { $categories ->
        [one] { $categories } kategória
       *[other] { $categories } kategória
    }
chart-line-summary =
    Vonaldiagram, { $series ->
        [one] { $series } adatsor
       *[other] { $series } adatsor
    }
chart-pie-summary =
    Kördiagram, { $slices ->
        [one] { $slices } körcikk
       *[other] { $slices } körcikk
    }
chart-legend-name = Diagram jelmagyarázata

