# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets çerçeve metinleri — Türkçe çeviri.
#
# Yalnızca çalışma zamanında geçerlidir: bu yerel ayarı
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# ile kaydeden uygulamalar bu çevirileri en-US ile birlikte alır.
# tr-TR'de bulunmayan anahtarlar, `I18nManager::resolve_widget`in elle
# kurulmuş yedekleme zinciri üzerinden en-US kaynağına döner (uygulama
# geçersiz kılması etkin → çerçeve etkin → uygulama geçersiz kılma
# kaynağı → çerçeve kaynağı → anahtar yer tutucusu). Bu, teksilo-i18n'in
# kendi yedeklemesidir; `fluent-bundle`in anahtar başına yerleşik
# yedeklemesi değildir — her `FluentBundle` zincirinde tek bir yerel ayarla
# oluşturulur ve çok yerel ayarlı arama `I18nManager` katmanında yapılır.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Çubuk grafik, { $series ->
        [one] { $series } seri
       *[other] { $series } seri
    }, { $categories ->
        [one] { $categories } kategori
       *[other] { $categories } kategori
    }
chart-line-summary =
    Çizgi grafik, { $series ->
        [one] { $series } seri
       *[other] { $series } seri
    }
chart-pie-summary =
    Pasta grafik, { $slices ->
        [one] { $slices } dilim
       *[other] { $slices } dilim
    }
chart-legend-name = Grafik açıklaması

