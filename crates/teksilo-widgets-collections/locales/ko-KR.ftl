# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Korean messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ko-KR.ftl says
# how an application registers and overrides it.

# FontPicker 위젯. crates/teksilo-widgets-collections/src/font_picker.rs 참조.
font-picker-label = 글꼴
font-picker-placeholder = 글꼴 선택…

# 타일 그리드. 전체 맥락은 en-US.ftl 및
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs 참조.
grid-view-selection-count =
    { $count ->
        [0] 선택된 항목 없음
       *[other] 항목 { $count }개 선택됨
    }

grid-view-detail-name = 항목 { $position } 세부 정보

list-view-row-actions-hint = { $enter } 키를 눌러 행을 편집합니다. { $exit } 키를 누르면 목록으로 돌아갑니다.

data-view-move-submenu = 이동
data-view-move-up = 위로 이동
data-view-move-down = 아래로 이동
data-view-move-to-top = 맨 위로 이동
data-view-move-to-bottom = 맨 아래로 이동
data-view-move-left = 왼쪽으로 이동
data-view-move-right = 오른쪽으로 이동
data-view-move-to-start = 처음으로 이동
data-view-move-to-end = 끝으로 이동
data-view-move-into-previous = 이전 항목 안으로 이동
data-view-move-out-one-level = 한 단계 위로 이동
a11y-data-view-moved-to-position = { $name }을(를) { $count }개 중 { $position }번째로 이동함
a11y-data-view-moved-to-position-unnamed = { $count }개 중 { $position }번째로 이동함
a11y-data-view-moved-to-level = { $name }을(를) { $level }단계로 이동함
a11y-data-view-moved-to-level-unnamed = { $level }단계로 이동함

table-header-filter-trigger = { $column } 필터
