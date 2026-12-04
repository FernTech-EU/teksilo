# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Russian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ru-RU.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Состояние
a11y-splitter-divider-name = Разделитель
a11y-splitter-pane = Область
a11y-splitter-collapsed = Свёрнуто
a11y-splitter-expanded = Развёрнуто
toolbar-more = Ещё
a11y-title-bar-name = Строка заголовка окна
a11y-window-controls-name = Элементы управления окном
a11y-window-minimize-name = Свернуть
a11y-window-maximize-name = Развернуть
a11y-window-restore-name = Восстановить
a11y-window-close-name = Закрыть
tab-close-tooltip = Закрыть вкладку

# Резервное меню окна, открываемое правой кнопкой мыши по пользовательской
# строке заголовка там, где ОС не предоставляет собственного меню (X11).
# См. en-US.ftl для полного контекста и
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Восстановить
window-menu-maximize = Развернуть
window-menu-minimize = Свернуть
window-menu-close = Закрыть

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Левая панель
dock-side-right = Правая панель
dock-side-top = Верхняя панель
dock-side-bottom = Нижняя панель
dock-centre = Основная область
dock-rail-left = Левая панель действий
dock-rail-right = Правая панель действий
dock-rail-top = Верхняя панель действий
dock-rail-bottom = Нижняя панель действий
dock-rail-actions-left =
    { $placement ->
        [start] Левая панель действий: команды (вверху)
        [pinned] Левая панель действий: команды (внизу)
       *[end] Левая панель действий: команды
    }
dock-rail-actions-right =
    { $placement ->
        [start] Правая панель действий: команды (вверху)
        [pinned] Правая панель действий: команды (внизу)
       *[end] Правая панель действий: команды
    }
dock-rail-actions-top =
    { $placement ->
        [start] Верхняя панель действий: команды (вверху)
        [pinned] Верхняя панель действий: команды (внизу)
       *[end] Верхняя панель действий: команды
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Нижняя панель действий: команды (вверху)
        [pinned] Нижняя панель действий: команды (внизу)
       *[end] Нижняя панель действий: команды
    }
dock-rail-named = Панель действий «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] Панель действий «{ $label }»: команды (вверху)
        [pinned] Панель действий «{ $label }»: команды (внизу)
       *[end] Панель действий «{ $label }»: команды
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Влево
dock-move-right = Вправо
dock-move-top = Вверх
dock-move-bottom = Вниз
dock-actions-name = Команды: { $title }
dock-more-actions-name = Другие команды: { $title }
dock-hide-activity = Скрыть «{ $name }»
dock-move-to = Переместить
dock-move-to-new-activity = Переместить в новую активность
dock-move-to-side = Переместить на сторону
dock-activity-bar-size = Размер панели действий
dock-tab-size = Размер вкладок
dock-size-default = По умолчанию
dock-size-compact = Компактный
dock-size-icon-label = Значок и подпись
dock-display-text = Текст
dock-display-icon = Значок
dock-display-icon-text = Значок и текст
dock-fallback-title = Панель
dock-hidden-activities = Скрытые активности
dock-drop-here = Перетащите панель сюда
dock-missing-content = (нет содержимого)
dock-more-panels = Другие панели
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Прокрутить вкладки влево
tab-bar-scroll-right = Прокрутить вкладки вправо
tab-bar-scroll-up = Прокрутить вкладки вверх
tab-bar-scroll-down = Прокрутить вкладки вниз
tab-bar-show-all = Показать все вкладки
