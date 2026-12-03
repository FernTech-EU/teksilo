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

a11y-status-bar-name = 상태
a11y-snackbar-name = 스낵바
a11y-language-switcher-name = 언어
a11y-splitter-divider-name = 분할 구분선
a11y-splitter-pane = 창
a11y-splitter-collapsed = 축소됨
a11y-splitter-expanded = 확장됨
a11y-breadcrumb-current-page-value = 현재 페이지
toolbar-more = 더 보기
a11y-title-bar-name = 창 제목 표시줄
a11y-window-controls-name = 창 컨트롤
a11y-window-minimize-name = 최소화
a11y-window-maximize-name = 최대화
a11y-window-restore-name = 복원
a11y-window-close-name = 닫기
a11y-stepper-indicator-strip-name = 단계
a11y-stepper-step-announcement = { $total }단계 중 { $n }단계, { $title }
a11y-stepper-content-name = 단계 내용
tab-close-tooltip = 탭 닫기
notifications-title = 알림
notifications-empty = 알림 없음
notifications-mark-all-read = 모두 읽음으로 표시
notifications-clear = 모두 지우기
notifications-filter-placeholder = 알림 검색
notifications-bucket-today = 오늘
notifications-bucket-yesterday = 어제
notifications-bucket-this-week = 이번 주
notifications-bucket-earlier = 이전
notifications-archive-replay-disabled = (더 이상 사용할 수 없음)
a11y-shortcut-settings-name = 바로 가기 키 설정

# MessageBox — 표준 단추 레이블과 세부 정보 표시.
messagebox-btn-close = 닫기
messagebox-btn-yes = 예
messagebox-btn-no = 아니요
messagebox-btn-yes-to-all = 모두 예
messagebox-btn-no-to-all = 모두 아니요
messagebox-btn-save = 저장
messagebox-btn-save-all = 모두 저장
messagebox-btn-discard = 저장 안 함
messagebox-btn-apply = 적용
messagebox-btn-reset = 재설정
messagebox-btn-restore-defaults = 기본값 복원
messagebox-btn-abort = 중단
messagebox-btn-retry = 다시 시도
messagebox-btn-ignore = 무시
messagebox-btn-open = 열기
messagebox-btn-help = 도움말
messagebox-show-details = 자세한 내용 표시

# PrivacySettings 위젯. crates/teksilo-widgets/src/privacy_settings.rs 참조.
# GDPR 제13조 고지 사항과 작업 단추. 매개변수를 받는 키는 Fluent 변수
# 구문 { $name }을 사용합니다.
privacy-not-configured = 이 애플리케이션에는 원격 분석이 구성되어 있지 않습니다.
privacy-a11y-group-name = 개인 정보 및 원격 분석 설정
privacy-heading = 개인 정보 및 원격 분석
privacy-notice-controller = 데이터는 { $processor }에서 처리하며, 기술 수탁자는 { $adapter }입니다(수집 지점: { $endpoint }).
privacy-notice-purposes = 처리 목적: 애플리케이션 개선 — 어떤 기능이 사용되는지, 오류가 어디에 몰리는지, 어떤 플랫폼에서 실행되는지. 문서 내용, 클립보드, 키 입력, 화면 캡처는 수집하지 않습니다.
privacy-notice-lawful-anonymous = 처리 근거: 제품 개선에 대한 당사의 정당한 이익(GDPR Art. 6(1)(f); CNIL 이용자 측정 면제).
privacy-notice-lawful-pseudonymous = 처리 근거: 이용자의 명시적 동의(GDPR Art. 6(1)(a)).
privacy-notice-retention = 보유 기간: 서버에 저장된 데이터는 최대 { $days }일 동안 보관됩니다.
privacy-notice-withdrawal-right = 동의 철회권: 아래의 각 항목은 언제든지 끌 수 있습니다. "동의 철회"를 클릭하면 모든 수집이 중단되며, 가명 모드에서는 "내 데이터 삭제"를 클릭해 서버의 기록을 삭제할 수 있습니다.
privacy-notice-policy-link = 개인정보처리방침 전문: { $url }

privacy-scope-section-heading = 애플리케이션은 무엇을 공유할 수 있나요?
privacy-scope-anonymous-metrics-label = 익명 사용 통계
privacy-scope-anonymous-metrics-description = 어떤 단추 / 메뉴 항목 / 바로 가기 키를 사용했는지에 대한 집계와 앱 버전, 운영 체제 정보.
privacy-scope-crash-reports-label = 충돌 보고서
privacy-scope-crash-reports-description = 앱이 충돌했을 때의 스택 추적과 프로세스 메타데이터. 문서 내용과 파일 경로는 포함되지 않습니다.
privacy-scope-feature-flags-label = 기능 플래그
privacy-scope-feature-flags-description = 애플리케이션이 기능 플래그 업데이트를 받을 수 있도록 합니다(예: 새 도구의 단계적 배포).

privacy-btn-reject-all = 모두 거부
privacy-btn-accept-all = 모두 허용
privacy-btn-erase = 내 데이터 삭제
privacy-btn-erase-tooltip = 이 설치에 대해 기록된 모든 이벤트를 삭제하도록 서버에 요청한 다음, 로컬에서 동의를 철회합니다.
privacy-btn-fetch = 내 데이터 가져오기
privacy-btn-fetch-tooltip = 서버가 내 설치 ID로 기록한 모든 이벤트를 가져옵니다. 결과는 JSON으로 저장할 수 있습니다.
privacy-btn-withdraw = 동의 철회
privacy-btn-withdraw-tooltip = 새로운 데이터 수집을 중단합니다. 이미 서버에 기록된 데이터는 그대로 남으므로, 함께 삭제하려면 먼저 "내 데이터 삭제"를 사용하세요.
privacy-btn-switch-to-anonymous = 익명 모드로 전환
privacy-btn-switch-to-pseudonymous = 가명 모드로 전환

privacy-identity-heading = 서버에 저장된 내 데이터
privacy-identity-install-id = 설치 ID: { $id }
privacy-identity-retention = 서버는 내 기록을 최대 { $days }일 동안 보관합니다.

privacy-mode-heading = 개인 정보 모드
privacy-mode-current-anonymous = 현재: 익명(설치 ID 없음)
privacy-mode-current-pseudonymous = 현재: 가명(설치 ID 있음)
privacy-mode-blurb-anonymous = 익명 모드는 기기별 식별자를 전송하지 않습니다. 모드를 전환하면 서버에 있는 기존 기록이 삭제되고 로컬 설치 UUID도 파기됩니다. 이 작업은 되돌릴 수 없습니다.
privacy-mode-blurb-pseudonymous = 가명 모드는 임의의 설치 UUID를 생성합니다. 서버에 저장된 기록을 가져오거나 삭제할 수 있습니다. 명시적 동의가 필요하며, 전환할 때 동의를 다시 요청합니다.

privacy-confirm-mode-switch-title = 개인 정보 모드를 전환할까요?
privacy-confirm-mode-switch-leaving-pseudonymous = 내 설치 ID로 기록된 모든 이벤트를 삭제하도록 서버에 요청하고, 로컬 설치 UUID를 파기하며, 동의 결정을 초기화한 뒤 개인 정보 모드를 전환합니다. 계속할까요?
privacy-confirm-mode-switch-leaving-anonymous = 동의 결정을 초기화하고 개인 정보 모드를 전환합니다. 새로운 데이터를 수집하기 전에 동의를 다시 요청합니다. 계속할까요?
privacy-confirm-erase-title = 내 데이터를 삭제할까요?
privacy-confirm-erase-text = 내 설치 ID로 기록된 모든 이벤트에 대해 삭제 요청을 보내고, 로컬에 남아 있는 버퍼를 모두 파기하며, 더 이상 데이터가 수집되지 않도록 동의를 철회합니다. 이 작업은 되돌릴 수 없습니다.
privacy-confirm-withdraw-title = 동의를 철회할까요?
privacy-confirm-withdraw-text = 이 앱에서 더 이상 분석 이벤트를 수집하지 않습니다. 이미 서버에 기록된 데이터는 그대로 남으므로, 함께 삭제하려면 철회하기 전에 "내 데이터 삭제"를 사용하세요.

privacy-fetch-success-title = 서버에 저장된 내 데이터
privacy-fetch-success-text = 이 설치에 대해 이벤트 { $count }건을 가져왔습니다.
privacy-fetch-saved-to = 저장 위치: { $path }
privacy-fetch-write-error = 다음 파일에 쓸 수 없습니다: { $path } — { $error }
privacy-fetch-error-title = 데이터를 가져오지 못했습니다

privacy-inspect-title = 전송 데이터 검사(버퍼에 저장된 이벤트 { $count }건)
privacy-inspect-empty = 이 세션에서는 아직 전송된 이벤트가 없습니다. 앱을 사용해 보세요 — 클릭, 메뉴, 바로 가기 키가 모두 여기를 거쳐 갑니다.
privacy-inspect-summary = 최근 이벤트 { $count }건을 최신순으로 표시합니다.

# ThemeSwitcher 위젯. crates/teksilo-widgets/src/theme_switcher.rs 참조.
theme-switcher-label = 테마
theme-switcher-light = 밝게
theme-switcher-dark = 어둡게
theme-switcher-system = 시스템

# FontPicker 위젯. crates/teksilo-widgets/src/font_picker.rs 참조.
font-picker-label = 글꼴
font-picker-placeholder = 글꼴 선택…

# 설정 저장 실패 알림. 전체 맥락은 en-US.ftl 참조
# (teksilo::install_toast를 통해 ToastRegistry::show_settings_write_failed에서
# 발생).
settings-write-failed-toast-title = 설정을 저장하지 못했습니다
settings-write-failed-toast-body = { $file } 저장이 { $attempts }회 시도 후 실패했습니다. 대기 중이던 변경 사항 { $dropped }건이 삭제되었습니다. { $message }

# 대체 창 메뉴. OS가 창 메뉴를 제공하지 않는 환경(X11)에서 사용자 지정
# TitleBar를 마우스 오른쪽 단추로 클릭하면 열립니다. 전체 맥락은 en-US.ftl 및
# crates/teksilo-widgets/src/title_bar/window_menu.rs 참조.
window-menu-restore = 복원
window-menu-maximize = 최대화
window-menu-minimize = 최소화
window-menu-close = 닫기

# 알림 본문 펼치기. 전체 맥락은 en-US.ftl 및
# crates/teksilo-widgets/src/toast/body.rs 참조.
toast-show-more = 자세히 보기
toast-show-less = 간략히 보기
toast-copy-body = 복사
toast-body-copied = 복사됨

# 명령 팔레트. 전체 맥락은 en-US.ftl 및
# crates/teksilo-widgets/src/command_palette.rs 참조.
command-palette-placeholder = 명령 입력
command-palette-empty = 일치하는 명령 없음
command-palette-category = { $category }:
# 팔레트 대화 상자와 검색 필드의 접근성 이름. 화면에는 표시되지 않습니다.
command-palette-title = 명령 팔레트
# 대화 상자 설명으로 안내되며, 검색어를 좁힐 때마다 다시 안내됩니다.
# 한국어는 CLDR 기수 복수 범주가 other 하나뿐이므로 [0]과 *[other]만 둡니다.
command-palette-result-count =
    { $count ->
        [0] 일치하는 명령 없음
       *[other] 명령 { $count }개
    }

# 타일 그리드. 전체 맥락은 en-US.ftl 및
# crates/teksilo-widgets/src/grid_view/selection_count.rs 참조.
grid-view-selection-count =
    { $count ->
        [0] 선택된 항목 없음
       *[other] 항목 { $count }개 선택됨
    }

grid-view-detail-name = 항목 { $position } 세부 정보

list-view-row-actions-hint = { $enter } 키를 눌러 행을 편집합니다. { $exit } 키를 누르면 목록으로 돌아갑니다.

shortcut-settings-uncategorized = 일반
shortcut-settings-search-placeholder = 명령 또는 키 검색
shortcut-settings-search-label = 바로 가기 키 검색
shortcut-settings-find-by-keys = 키로 찾기
shortcut-settings-find-hint = 찾을 키를 누르세요. { $escape } 키로 끝냅니다.
shortcut-settings-modified-only = 변경한 항목만
shortcut-settings-reset-all = 모두 재설정…
shortcut-settings-reset-all-prompt = 모든 바로 가기 키를 기본값으로 되돌릴까요?
shortcut-settings-reset-all-confirm = 모두 재설정
shortcut-settings-cancel = 취소
shortcut-settings-reassign = 다시 할당
shortcut-settings-reset = 기본값으로 재설정
shortcut-settings-add-alternative = 대체 바로 가기 키 추가
shortcut-settings-not-set = 설정 안 됨
shortcut-settings-recording = 키를 누르세요…
shortcut-settings-recording-hint = 새 바로 가기 키를 누르세요. { $escape } 키는 취소, { $delete } 키는 삭제합니다.
shortcut-settings-conflict = { $chord }은(는) 이미 { $command }에서 사용 중입니다.
shortcut-settings-needs-modifier = { $chord }에는 보조 키가 필요합니다. { $first } 또는 { $second }을(를) 추가하세요.
shortcut-settings-reserved = { $chord }은(는) 예약되어 있어 할당할 수 없습니다.
shortcut-settings-unusable = { $chord }은(는) 바로 가기 키로 사용할 수 없습니다.
shortcut-settings-empty = 표시할 바로 가기 키가 없습니다.
shortcut-settings-no-match = “{ $query }”와(과) 일치하는 바로 가기 키가 없습니다.
shortcut-settings-no-chord-match = { $chord }을(를) 사용하는 바로 가기 키가 없습니다.
shortcut-settings-none-modified = 변경된 바로 가기 키가 없습니다.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: 바로 가기 키 없음
a11y-shortcut-settings-alternative = { $command }, 대체: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: 대체 바로 가기 키 추가
a11y-shortcut-settings-reset = { $command }을(를) 기본값으로 재설정
a11y-shortcut-settings-recording = { $command }의 바로 가기 키를 기록하는 중
a11y-shortcut-settings-modified = 기본값에서 변경되었습니다.
a11y-shortcut-settings-removed-from = { $command }에서 { $chord }을(를) 제거했습니다.
a11y-shortcut-settings-reset-all-done = 모든 바로 가기 키가 기본값으로 돌아갔습니다.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] { $chord }을(를) 사용하는 바로 가기 키가 없습니다.
       *[other] { $chord }을(를) 사용하는 바로 가기 키가 { $count }개 있습니다.
    }

# DockingLayout side regions (crates/teksilo-widgets/src/docking/a11y.rs):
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
