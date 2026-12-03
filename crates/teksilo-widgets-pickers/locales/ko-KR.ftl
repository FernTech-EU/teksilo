# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-pickers: the Korean messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ko-KR.ftl says
# how an application registers and overrides it.

# 달력 / DateEdit / TimeEdit / DateTimeEdit. 전체 맥락은 en-US.ftl 참조.
# crates/teksilo-widgets-pickers/src/{calendar,date_edit,time_edit,date_time_edit}.rs
# 및 crates/teksilo-widgets-pickers/src/common/datetime/ 아래의 공통 모듈.
calendar-month-long-january = 1월
calendar-month-long-february = 2월
calendar-month-long-march = 3월
calendar-month-long-april = 4월
calendar-month-long-may = 5월
calendar-month-long-june = 6월
calendar-month-long-july = 7월
calendar-month-long-august = 8월
calendar-month-long-september = 9월
calendar-month-long-october = 10월
calendar-month-long-november = 11월
calendar-month-long-december = 12월

calendar-month-short-january = 1월
calendar-month-short-february = 2월
calendar-month-short-march = 3월
calendar-month-short-april = 4월
calendar-month-short-may = 5월
calendar-month-short-june = 6월
calendar-month-short-july = 7월
calendar-month-short-august = 8월
calendar-month-short-september = 9월
calendar-month-short-october = 10월
calendar-month-short-november = 11월
calendar-month-short-december = 12월

calendar-weekday-long-monday = 월요일
calendar-weekday-long-tuesday = 화요일
calendar-weekday-long-wednesday = 수요일
calendar-weekday-long-thursday = 목요일
calendar-weekday-long-friday = 금요일
calendar-weekday-long-saturday = 토요일
calendar-weekday-long-sunday = 일요일

calendar-weekday-short-monday = 월
calendar-weekday-short-tuesday = 화
calendar-weekday-short-wednesday = 수
calendar-weekday-short-thursday = 목
calendar-weekday-short-friday = 금
calendar-weekday-short-saturday = 토
calendar-weekday-short-sunday = 일

calendar-weekday-narrow-monday = 월
calendar-weekday-narrow-tuesday = 화
calendar-weekday-narrow-wednesday = 수
calendar-weekday-narrow-thursday = 목
calendar-weekday-narrow-friday = 금
calendar-weekday-narrow-saturday = 토
calendar-weekday-narrow-sunday = 일

calendar-button-previous-month = 이전 달
calendar-button-next-month = 다음 달
calendar-button-previous-year = 이전 연도
calendar-button-next-year = 다음 연도
calendar-button-today = 오늘
calendar-button-month-picker = 월 선택
calendar-button-year-picker = 연도 선택
calendar-week-number-column = 주
calendar-name = 달력
calendar-months-grid-label = 월
calendar-years-grid-label = 연도
calendar-name-with-month = 달력, { $month }
calendar-value-with-selection = { $focused } (선택: { $selection })
calendar-value-on-selection = { $date } (선택됨)
calendar-date-range = { $start }부터 { $end }까지
calendar-decade = { $start }년부터 { $end }년까지
calendar-range-status = 선택: { $start } – { $end }

date-edit-segment-year = 연도
date-edit-segment-month = 월
date-edit-segment-day = 일
date-edit-calendar-button = 날짜 선택
date-range-edit-dialog-name = 날짜 범위 선택
date-edit-dialog-description = Enter로 날짜를 선택하고 Escape로 취소합니다.
date-range-edit-dialog-description = 첫째 날에서 Enter를 누른 다음 마지막 날에서 Enter를 누르면 범위가 선택됩니다. Escape로 취소합니다.
date-edit-committed = 날짜를 { $date }로 설정함
date-range-edit-committed = 범위를 { $start }부터 { $end }까지로 설정함
date-time-edit-committed = 날짜와 시간을 { $value }(으)로 설정함
date-edit-trigger-tooltip = 달력 열기
date-edit-name = 날짜
date-edit-placeholder = 날짜 선택

time-edit-segment-hour = 시
time-edit-segment-minute = 분
time-edit-segment-second = 초
time-edit-segment-period = 오전/오후
time-edit-period-am = 오전
time-edit-period-pm = 오후
time-edit-name = 시간
time-edit-placeholder = 시간 선택

date-time-edit-name = 날짜 및 시간
date-time-edit-placeholder = 날짜 및 시간 선택
date-time-edit-date-name = 날짜
date-time-edit-time-name = 시간
date-time-edit-trigger-tooltip = 달력 열기
date-range-edit-name = 날짜 범위
date-range-edit-placeholder = 날짜 범위 선택
date-range-edit-start-name = 시작 날짜
date-range-edit-end-name = 종료 날짜
date-range-edit-trigger-tooltip = 범위 달력 열기

# 유효성 검사 피드백 (TextInputField + DateEdit/TimeEdit)
validation-corrected-to = 자동 수정됨: { $value }
validation-corrected-with-notes = 자동 수정됨: { $notes }
validation-segment-clamped = { $segment } { $raw } → { $clamped }
validation-day-clamped-to-month = 일 { $raw } → { $clamped }(해당 월의 마지막 날)
validation-clamped-to-range = 허용 범위로 조정됨
validation-segment-year = 연도
validation-segment-month = 월
validation-segment-day = 일
validation-segment-hour = 시
validation-segment-minute = 분
validation-segment-second = 초
validation-segment-value = 값
date-edit-validation-not-a-date = 유효한 날짜가 아닙니다
time-edit-validation-not-a-time = 유효한 시간이 아닙니다

# ── 색 선택기 ──
color-picker-name = 색 선택기
color-picker-hue-label = 색조
color-picker-saturation-label = 채도
color-picker-value-label = 명도
color-picker-alpha-label = 불투명도
color-picker-red-label = 빨강
color-picker-green-label = 초록
color-picker-blue-label = 파랑
color-picker-red-short = R
color-picker-green-short = G
color-picker-blue-short = B
color-picker-alpha-short = A
color-picker-hue-short = H
color-picker-saturation-short = S
color-picker-value-short = V
color-picker-hex-label = Hex
color-picker-hex-placeholder = #RRGGBB
color-picker-current-color-label = 선택한 색
color-picker-current-color-readout = 선택한 색 { $hex }
color-picker-swatches-name = 미리 설정된 색
color-picker-swatch-label = 색 견본 { $hex }
color-picker-swatch-selected-suffix = , 선택됨
color-picker-changed-announcement = 색 변경됨: { $hex }
color-picker-done-label = 완료
color-picker-cancel-label = 취소
color-edit-trigger-name = 색 { $hex }
color-edit-trigger-name-empty = 색, 없음
color-edit-trigger-tooltip = 색 선택기 열기
hex-color-input-invalid = 유효한 16진수 색상 코드가 아닙니다(#RRGGBB 형식이어야 합니다)
hex-color-input-invalid-with-alpha = 유효한 16진수 색상 코드가 아닙니다(#RRGGBB 또는 #RRGGBBAA 형식이어야 합니다)
hex-color-input-corrected-shortform = 확장됨: { $raw } → { $value }
hex-color-input-corrected-uppercase = 정규화됨: { $value }
hex-color-input-placeholder = #RRGGBB
hex-color-input-placeholder-with-alpha = #RRGGBBAA
color-edit-trigger-empty-placeholder = —
