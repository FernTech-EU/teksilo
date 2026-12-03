# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Arabic (العربية) translation.
#
# ترجمة عربية لسلاسل إطار العمل teksilo-widgets.
#
# تُستعمل في وقت التشغيل فقط: التطبيقات التي تسجّل هذه اللغة عبر
#   `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# تحصل على هذه الترجمات إلى جانب en-US. وأي مفتاح غير موجود هنا يعود
# تلقائيًا إلى النص المصدر في en-US عبر سلسلة الاحتياط اليدوية في
# `I18nManager::resolve_widget` (تجاوز التطبيق النشط ← إطار العمل النشط ←
# مصدر تجاوز التطبيق ← مصدر إطار العمل ← اسم المفتاح). وهذه سلسلة احتياط
# خاصة بـ teksilo-i18n وليست الاحتياط المدمج في `fluent-bundle`.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    مخطط شريطي، { $series ->
        [zero] لا سلاسل
        [one] سلسلة واحدة
        [two] سلسلتان
        [few] { $series } سلاسل
        [many] { $series } سلسلة
       *[other] { $series } سلسلة
    }، { $categories ->
        [zero] لا فئات
        [one] فئة واحدة
        [two] فئتان
        [few] { $categories } فئات
        [many] { $categories } فئة
       *[other] { $categories } فئة
    }
chart-line-summary =
    مخطط خطي، { $series ->
        [zero] لا سلاسل
        [one] سلسلة واحدة
        [two] سلسلتان
        [few] { $series } سلاسل
        [many] { $series } سلسلة
       *[other] { $series } سلسلة
    }
chart-pie-summary =
    مخطط دائري، { $slices ->
        [zero] لا قطاعات
        [one] قطاع واحد
        [two] قطاعان
        [few] { $slices } قطاعات
        [many] { $slices } قطاعًا
       *[other] { $slices } قطاع
    }
chart-legend-name = وسيلة إيضاح المخطط

