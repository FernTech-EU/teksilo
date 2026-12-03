# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-controls: the Russian messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ru-RU.ftl says
# how an application registers and overrides it.

segmented-control-more = Другие параметры
breadcrumb-overflow = Показать скрытый путь
a11y-breadcrumb-current-page-value = текущая страница
a11y-builtin-browse = Обзор
a11y-builtin-expand = Развернуть
a11y-builtin-search = Поиск
a11y-builtin-copy = Копировать
a11y-builtin-clear = Очистить
a11y-builtin-add = Добавить
a11y-builtin-bell = Уведомления
a11y-builtin-menu = Меню
a11y-builtin-more = Другие действия
a11y-builtin-visibility = Показать или скрыть

slider-reset-to-default = Сбросить до значения по умолчанию

# DropZone — объявления «живой» области для программ чтения с экрана.
# Форма единственного/множественного числа выбирается в Rust, а не
# выражением Fluent, поэтому строки со счётчиком построены так, чтобы
# оставаться грамматичными при любом значении. См. en-US.ftl для полного
# контекста и crates/teksilo-widgets-controls/src/drop_zone.rs.
drop-zone-hover-file-one = Отпустите, чтобы добавить 1 файл
drop-zone-hover-file-many = Отпустите, чтобы добавить файлы: { $count }
drop-zone-hover-text = Отпустите, чтобы добавить текст
drop-zone-hover-link-one = Отпустите, чтобы добавить 1 ссылку
drop-zone-hover-link-many = Отпустите, чтобы добавить ссылки: { $count }
drop-zone-hover-generic = Отпустите здесь
drop-zone-hover-reject = Этот элемент нельзя поместить сюда
drop-zone-added-file-one = Добавлен 1 файл
drop-zone-added-file-many = Добавлено файлов: { $count }
drop-zone-added-text = Текст добавлен
drop-zone-added-link-one = Добавлена 1 ссылка
drop-zone-added-link-many = Добавлено ссылок: { $count }
drop-zone-rejected = Элемент не принят

# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
split-button-show-menu = Показать меню
