# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Рядки фреймворку teksilo-widgets — український переклад.
#
# Лише під час виконання: застосунки, які реєструють цю локаль через
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`,
# отримують ці переклади поряд з en-US. Ключі, відсутні в uk-UA,
# повертаються до джерела en-US через ланцюжок ручного резервування
# `I18nManager::resolve_widget` (активне перевизначення застосунку →
# активний фреймворк → джерело перевизначення застосунку → джерело
# фреймворку → заповнювач ключа). Це власне резервування teksilo-i18n,
# а не вбудоване поключове резервування `fluent-bundle`: кожен
# `FluentBundle` створюється з однією локаллю в ланцюжку, а
# багатолокальний пошук виконується на рівні `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Стовпчикова діаграма, { $series ->
        [one] { $series } ряд
        [few] { $series } ряди
        [many] { $series } рядів
       *[other] { $series } ряду
    }, { $categories ->
        [one] { $categories } категорія
        [few] { $categories } категорії
        [many] { $categories } категорій
       *[other] { $categories } категорії
    }
chart-line-summary =
    Лінійний графік, { $series ->
        [one] { $series } ряд
        [few] { $series } ряди
        [many] { $series } рядів
       *[other] { $series } ряду
    }
chart-pie-summary =
    Кругова діаграма, { $slices ->
        [one] { $slices } сектор
        [few] { $slices } сектори
        [many] { $slices } секторів
       *[other] { $slices } сектора
    }
chart-legend-name = Легенда діаграми

