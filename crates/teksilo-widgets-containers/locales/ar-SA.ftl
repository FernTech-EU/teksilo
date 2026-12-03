# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Arabic messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ar-SA.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = الحالة
a11y-splitter-divider-name = فاصل التقسيم
a11y-splitter-pane = جزء
a11y-splitter-collapsed = مطوي
a11y-splitter-expanded = موسّع
toolbar-more = المزيد
a11y-title-bar-name = شريط عنوان النافذة
a11y-window-controls-name = عناصر التحكم بالنافذة
a11y-window-minimize-name = تصغير
a11y-window-maximize-name = تكبير
a11y-window-restore-name = استعادة
a11y-window-close-name = إغلاق
tab-close-tooltip = إغلاق علامة التبويب

# قائمة النافذة الاحتياطية، تُفتح بالنقر بالزر الأيمن على شريط عنوان مخصص
# على الأنظمة التي لا توفّر قائمة نافذة (X11). انظر en-US.ftl للسياق الكامل
# و crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = استعادة
window-menu-maximize = تكبير
window-menu-minimize = تصغير
window-menu-close = إغلاق

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = اللوحة اليسرى
dock-side-right = اللوحة اليمنى
dock-side-top = اللوحة العلوية
dock-side-bottom = اللوحة السفلية
dock-centre = المنطقة الرئيسية
dock-rail-left = شريط النشاط الأيسر
dock-rail-right = شريط النشاط الأيمن
dock-rail-top = شريط النشاط العلوي
dock-rail-bottom = شريط النشاط السفلي
dock-rail-actions-left =
    { $placement ->
        [start] شريط النشاط الأيسر: إجراءات (أعلى)
        [pinned] شريط النشاط الأيسر: إجراءات (أسفل)
       *[end] شريط النشاط الأيسر: إجراءات
    }
dock-rail-actions-right =
    { $placement ->
        [start] شريط النشاط الأيمن: إجراءات (أعلى)
        [pinned] شريط النشاط الأيمن: إجراءات (أسفل)
       *[end] شريط النشاط الأيمن: إجراءات
    }
dock-rail-actions-top =
    { $placement ->
        [start] شريط النشاط العلوي: إجراءات (أعلى)
        [pinned] شريط النشاط العلوي: إجراءات (أسفل)
       *[end] شريط النشاط العلوي: إجراءات
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] شريط النشاط السفلي: إجراءات (أعلى)
        [pinned] شريط النشاط السفلي: إجراءات (أسفل)
       *[end] شريط النشاط السفلي: إجراءات
    }
dock-rail-named = شريط النشاط «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] شريط النشاط «{ $label }»: إجراءات (أعلى)
        [pinned] شريط النشاط «{ $label }»: إجراءات (أسفل)
       *[end] شريط النشاط «{ $label }»: إجراءات
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = اليسار
dock-move-right = اليمين
dock-move-top = الأعلى
dock-move-bottom = الأسفل
dock-actions-name = إجراءات: { $title }
dock-more-actions-name = إجراءات أخرى: { $title }
dock-hide-activity = إخفاء «{ $name }»
dock-move-to = نقل إلى
dock-move-to-new-activity = نقل إلى نشاط جديد
dock-move-to-side = نقل إلى جانب
dock-activity-bar-size = حجم شريط النشاط
dock-tab-size = حجم علامات التبويب
dock-size-default = افتراضي
dock-size-compact = مضغوط
dock-size-icon-label = أيقونة وتسمية
dock-display-text = نص
dock-display-icon = أيقونة
dock-display-icon-text = أيقونة ونص
dock-fallback-title = لوحة
dock-hidden-activities = الأنشطة المخفية
dock-drop-here = أفلت لوحة هنا
dock-missing-content = (المحتوى مفقود)
dock-more-panels = لوحات أخرى
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = تمرير علامات التبويب إلى اليسار
tab-bar-scroll-right = تمرير علامات التبويب إلى اليمين
tab-bar-scroll-up = تمرير علامات التبويب إلى الأعلى
tab-bar-scroll-down = تمرير علامات التبويب إلى الأسفل
tab-bar-show-all = إظهار كل علامات التبويب
