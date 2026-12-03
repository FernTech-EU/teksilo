# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# מחרוזות המסגרת teksilo-widgets — תרגום לעברית.
#
# בזמן ריצה בלבד: יישומים שרושמים את הלוקאל הזה באמצעות
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# מקבלים את התרגומים האלה לצד en-US. מפתחות שחסרים ב-he-IL נופלים
# חזרה למקור ב-en-US דרך שרשרת הנפילה הידנית של
# `I18nManager::resolve_widget` (עקיפת היישום הפעילה → המסגרת הפעילה →
# מקור עקיפת היישום → מקור המסגרת → שם המפתח). זו שרשרת הנפילה של
# teksilo-i18n עצמה, ולא זו המובנית של `fluent-bundle` לכל מפתח — כל
# `FluentBundle` נבנה עם לוקאל יחיד בשרשרת שלו, והחיפוש הרב-לשוני
# מתבצע בשכבת `I18nManager`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    תרשים עמודות, { $series ->
        [one] סדרה אחת
        [two] שתי סדרות
       *[other] { $series } סדרות
    }, { $categories ->
        [one] קטגוריה אחת
        [two] שתי קטגוריות
       *[other] { $categories } קטגוריות
    }
chart-line-summary =
    תרשים קווי, { $series ->
        [one] סדרה אחת
        [two] שתי סדרות
       *[other] { $series } סדרות
    }
chart-pie-summary =
    תרשים עוגה, { $slices ->
        [one] פלח אחד
        [two] שני פלחים
       *[other] { $slices } פלחים
    }
chart-legend-name = מקרא התרשים

