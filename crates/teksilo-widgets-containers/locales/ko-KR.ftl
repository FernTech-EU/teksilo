# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Korean messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ko-KR.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = 상태
a11y-splitter-divider-name = 분할 구분선
a11y-splitter-pane = 창
a11y-splitter-collapsed = 축소됨
a11y-splitter-expanded = 확장됨
toolbar-more = 더 보기
a11y-title-bar-name = 창 제목 표시줄
a11y-window-controls-name = 창 컨트롤
a11y-window-minimize-name = 최소화
a11y-window-maximize-name = 최대화
a11y-window-restore-name = 복원
a11y-window-close-name = 닫기
tab-close-tooltip = 탭 닫기

# 대체 창 메뉴. OS가 창 메뉴를 제공하지 않는 환경(X11)에서 사용자 지정
# TitleBar를 마우스 오른쪽 단추로 클릭하면 열립니다. 전체 맥락은 en-US.ftl 및
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs 참조.
window-menu-restore = 복원
window-menu-maximize = 최대화
window-menu-minimize = 최소화
window-menu-close = 닫기

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = 왼쪽 패널
dock-side-right = 오른쪽 패널
dock-side-top = 위쪽 패널
dock-side-bottom = 아래쪽 패널
dock-centre = 주 영역
dock-rail-left = 왼쪽 작업 표시줄
dock-rail-right = 오른쪽 작업 표시줄
dock-rail-top = 위쪽 작업 표시줄
dock-rail-bottom = 아래쪽 작업 표시줄
dock-rail-actions-left =
    { $placement ->
        [start] 왼쪽 작업 표시줄: 동작 (위)
        [pinned] 왼쪽 작업 표시줄: 동작 (아래)
       *[end] 왼쪽 작업 표시줄: 동작
    }
dock-rail-actions-right =
    { $placement ->
        [start] 오른쪽 작업 표시줄: 동작 (위)
        [pinned] 오른쪽 작업 표시줄: 동작 (아래)
       *[end] 오른쪽 작업 표시줄: 동작
    }
dock-rail-actions-top =
    { $placement ->
        [start] 위쪽 작업 표시줄: 동작 (위)
        [pinned] 위쪽 작업 표시줄: 동작 (아래)
       *[end] 위쪽 작업 표시줄: 동작
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] 아래쪽 작업 표시줄: 동작 (위)
        [pinned] 아래쪽 작업 표시줄: 동작 (아래)
       *[end] 아래쪽 작업 표시줄: 동작
    }
dock-rail-named = “{ $label }” 작업 표시줄
dock-rail-actions-named =
    { $placement ->
        [start] “{ $label }” 작업 표시줄: 동작 (위)
        [pinned] “{ $label }” 작업 표시줄: 동작 (아래)
       *[end] “{ $label }” 작업 표시줄: 동작
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = 왼쪽
dock-move-right = 오른쪽
dock-move-top = 위쪽
dock-move-bottom = 아래쪽
dock-actions-name = 동작: { $title }
dock-more-actions-name = 기타 동작: { $title }
dock-hide-activity = “{ $name }” 숨기기
dock-move-to = 이동
dock-move-to-new-activity = 새 작업으로 이동
dock-move-to-side = 다른 쪽으로 이동
dock-activity-bar-size = 작업 표시줄 크기
dock-tab-size = 탭 크기
dock-size-default = 기본
dock-size-compact = 작게
dock-size-icon-label = 아이콘과 레이블
dock-display-text = 텍스트
dock-display-icon = 아이콘
dock-display-icon-text = 아이콘과 텍스트
dock-fallback-title = 패널
dock-hidden-activities = 숨긴 작업
dock-drop-here = 여기에 패널을 놓으세요
dock-missing-content = (내용 없음)
dock-more-panels = 다른 패널
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = 탭을 왼쪽으로 스크롤
tab-bar-scroll-right = 탭을 오른쪽으로 스크롤
tab-bar-scroll-up = 탭을 위로 스크롤
tab-bar-scroll-down = 탭을 아래로 스크롤
tab-bar-show-all = 모든 탭 표시
