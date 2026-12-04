# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets 프레임워크 문자열 — 한국어(ko-KR) 번역.
#
# 런타임 전용: `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# 로 이 로케일을 등록한 애플리케이션만 en-US와 함께 이 번역을 사용합니다.
# ko-KR에 없는 키는 `I18nManager::resolve_widget`의 수동 폴백 체인
# (앱 재정의 활성 → 프레임워크 활성 → 앱 재정의 원본 → 프레임워크 원본 →
# 키 자리표시자)을 통해 en-US 원문으로 대체됩니다. 이는 `fluent-bundle`의
# 키 단위 폴백이 아니라 teksilo-i18n 자체의 폴백입니다. 각 `FluentBundle`은
# 체인에 로케일 하나만 두고 생성되며, 다중 로케일 조회는 `I18nManager`
# 계층에서 처리합니다.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    막대 차트, { $series ->
       *[other] 계열 { $series }개
    }, { $categories ->
       *[other] 범주 { $categories }개
    }
chart-line-summary =
    선 차트, { $series ->
       *[other] 계열 { $series }개
    }
chart-pie-summary =
    원형 차트, { $slices ->
       *[other] 조각 { $slices }개
    }
chart-legend-name = 차트 범례

