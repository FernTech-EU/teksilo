# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Ukrainian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/uk-UA.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Стан
a11y-splitter-divider-name = Роздільник
a11y-splitter-pane = Панель
a11y-splitter-collapsed = Згорнуто
a11y-splitter-expanded = Розгорнуто
toolbar-more = Більше
a11y-title-bar-name = Рядок заголовка вікна
a11y-window-controls-name = Елементи керування вікном
a11y-window-minimize-name = Згорнути
a11y-window-maximize-name = Розгорнути
a11y-window-restore-name = Відновити
a11y-window-close-name = Закрити
tab-close-tooltip = Закрити вкладку

# Резервне меню вікна, що відкривається правим кліком на власному TitleBar
# там, де ОС не надає системного меню (X11). Див. en-US.ftl для повного
# контексту та crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Відновити
window-menu-maximize = Розгорнути
window-menu-minimize = Згорнути
window-menu-close = Закрити

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Ліва панель
dock-side-right = Права панель
dock-side-top = Верхня панель
dock-side-bottom = Нижня панель
dock-centre = Основна область
dock-rail-left = Ліва панель дій
dock-rail-right = Права панель дій
dock-rail-top = Верхня панель дій
dock-rail-bottom = Нижня панель дій
dock-rail-actions-left =
    { $placement ->
        [start] Ліва панель дій: команди (угорі)
        [pinned] Ліва панель дій: команди (унизу)
       *[end] Ліва панель дій: команди
    }
dock-rail-actions-right =
    { $placement ->
        [start] Права панель дій: команди (угорі)
        [pinned] Права панель дій: команди (унизу)
       *[end] Права панель дій: команди
    }
dock-rail-actions-top =
    { $placement ->
        [start] Верхня панель дій: команди (угорі)
        [pinned] Верхня панель дій: команди (унизу)
       *[end] Верхня панель дій: команди
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Нижня панель дій: команди (угорі)
        [pinned] Нижня панель дій: команди (унизу)
       *[end] Нижня панель дій: команди
    }
dock-rail-named = Панель дій «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] Панель дій «{ $label }»: команди (угорі)
        [pinned] Панель дій «{ $label }»: команди (унизу)
       *[end] Панель дій «{ $label }»: команди
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Ліворуч
dock-move-right = Праворуч
dock-move-top = Угору
dock-move-bottom = Донизу
dock-actions-name = Команди: { $title }
dock-more-actions-name = Інші команди: { $title }
dock-hide-activity = Сховати «{ $name }»
dock-move-to = Перемістити
dock-move-to-new-activity = Перемістити в нову активність
dock-move-to-side = Перемістити на бік
dock-activity-bar-size = Розмір панелі дій
dock-tab-size = Розмір вкладок
dock-size-default = Типовий
dock-size-compact = Компактний
dock-size-icon-label = Значок і підпис
dock-display-text = Текст
dock-display-icon = Значок
dock-display-icon-text = Значок і текст
dock-fallback-title = Панель
dock-hidden-activities = Приховані активності
dock-drop-here = Перетягніть панель сюди
dock-missing-content = (немає вмісту)
dock-more-panels = Інші панелі
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Прокрутити вкладки ліворуч
tab-bar-scroll-right = Прокрутити вкладки праворуч
tab-bar-scroll-up = Прокрутити вкладки вгору
tab-bar-scroll-down = Прокрутити вкладки вниз
tab-bar-show-all = Показати всі вкладки
