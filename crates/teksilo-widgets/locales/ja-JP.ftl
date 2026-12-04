# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Japanese translation (日本語).
#
# Runtime-only: applications that register this locale via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# get these translations alongside en-US. Keys missing from ja-JP
# fall back to the en-US source via `I18nManager::resolve_widget`'s
# manual fallback chain (app override active → framework active →
# app override source → framework source → key placeholder). This is
# teksilo-i18n's own fallback, not `fluent-bundle`'s built-in per-key
# fallback — each `FluentBundle` is constructed with a single locale
# in its chain, and the multi-locale lookup is handled at the
# `I18nManager` layer.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    棒グラフ、{ $series ->
       *[other] { $series } 系列
    }、{ $categories ->
       *[other] { $categories } カテゴリ
    }
chart-line-summary =
    折れ線グラフ、{ $series ->
       *[other] { $series } 系列
    }
chart-pie-summary =
    円グラフ、{ $slices ->
       *[other] { $slices } 項目
    }
chart-legend-name = グラフの凡例

