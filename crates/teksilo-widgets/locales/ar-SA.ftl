# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Arabic (العربية) translation.
#
# ترجمة عربية لسلاسل إطار العمل teksilo-widgets.
#
# تُستعمل في وقت التشغيل فقط: التطبيقات التي تسجّل هذه اللغة عبر
#   `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# تحصل على هذه الترجمات إلى جانب en-US. وأي مفتاح غير موجود هنا يعود
# تلقائيًا إلى النص المصدر في en-US عبر سلسلة الاحتياط اليدوية في
# `I18nManager::resolve_widget` (تجاوز التطبيق النشط ← إطار العمل النشط ←
# مصدر تجاوز التطبيق ← مصدر إطار العمل ← اسم المفتاح). وهذه سلسلة احتياط
# خاصة بـ teksilo-i18n وليست الاحتياط المدمج في `fluent-bundle`.

a11y-status-bar-name = الحالة
a11y-snackbar-name = إشعار
a11y-language-switcher-name = اللغة
a11y-splitter-divider-name = فاصل التقسيم
a11y-splitter-pane = جزء
a11y-splitter-collapsed = مطوي
a11y-splitter-expanded = موسّع
a11y-breadcrumb-current-page-value = الصفحة الحالية
toolbar-more = المزيد
a11y-title-bar-name = شريط عنوان النافذة
a11y-window-controls-name = عناصر التحكم بالنافذة
a11y-window-minimize-name = تصغير
a11y-window-maximize-name = تكبير
a11y-window-restore-name = استعادة
a11y-window-close-name = إغلاق
a11y-stepper-indicator-strip-name = الخطوات
a11y-stepper-step-announcement = الخطوة { $n } من { $total }، { $title }
a11y-stepper-content-name = محتوى الخطوة
tab-close-tooltip = إغلاق علامة التبويب
notifications-title = الإشعارات
notifications-empty = لا توجد إشعارات
notifications-mark-all-read = تحديد الكل كمقروء
notifications-clear = مسح الكل
notifications-filter-placeholder = البحث في الإشعارات
notifications-bucket-today = اليوم
notifications-bucket-yesterday = أمس
notifications-bucket-this-week = هذا الأسبوع
notifications-bucket-earlier = أقدم
notifications-archive-replay-disabled = (لم يعد متاحًا)
a11y-shortcut-settings-name = إعدادات الاختصارات

# MessageBox — الأزرار القياسية وإظهار التفاصيل. انظر
# crates/teksilo-widgets/src/message_box.rs.
messagebox-btn-close = إغلاق
messagebox-btn-yes = نعم
messagebox-btn-no = لا
messagebox-btn-yes-to-all = نعم للكل
messagebox-btn-no-to-all = لا للكل
messagebox-btn-save = حفظ
messagebox-btn-save-all = حفظ الكل
messagebox-btn-discard = تجاهل التغييرات
messagebox-btn-apply = تطبيق
messagebox-btn-reset = إعادة تعيين
messagebox-btn-restore-defaults = استعادة الإعدادات الافتراضية
messagebox-btn-abort = إحباط
messagebox-btn-retry = إعادة المحاولة
messagebox-btn-ignore = تجاهل
messagebox-btn-open = فتح
messagebox-btn-help = مساعدة
messagebox-show-details = إظهار التفاصيل

# الودجة PrivacySettings. انظر crates/teksilo-widgets/src/privacy_settings.rs.
# إفصاح المادة 13 من اللائحة العامة لحماية البيانات + أزرار الإجراءات.
# المفاتيح ذات المعاملات تستعمل صيغة Fluent { $name }.
privacy-not-configured = القياس عن بُعد غير مُهيَّأ لهذا التطبيق.
privacy-a11y-group-name = إعدادات الخصوصية والقياس عن بُعد
privacy-heading = الخصوصية والقياس عن بُعد
privacy-notice-controller = تُعالَج البيانات بواسطة { $processor }؛ والمعالج التقني هو { $adapter } (نقطة النهاية: { $endpoint }).
privacy-notice-purposes = الأغراض: تحسين التطبيق — أي الميزات تُستعمل، وأين تتركّز الأخطاء البرمجية، وعلى أي أنظمة تشغيل نعمل. لا يُجمع أي محتوى للمستندات، ولا الحافظة، ولا ضغطات المفاتيح، ولا لقطات الشاشة.
privacy-notice-lawful-anonymous = الأساس القانوني: مصلحتنا المشروعة في تحسين المنتج (اللائحة العامة لحماية البيانات، المادة 6(1)(f)؛ واستثناء قياس الجمهور الصادر عن الهيئة الفرنسية CNIL).
privacy-notice-lawful-pseudonymous = الأساس القانوني: موافقتك الصريحة (اللائحة العامة لحماية البيانات، المادة 6(1)(a)).
privacy-notice-retention = مدة الاحتفاظ: الحد الأقصى لبقاء البيانات على الخادم بالأيام ({ $days }).
privacy-notice-withdrawal-right = حق السحب: يمكنك في أي وقت إيقاف أي مفتاح تبديل أدناه، أو النقر على «سحب الموافقة» لإيقاف كل عمليات الجمع، أو النقر في الوضع المستعار على «محو بياناتي» لحذف السجلات من الخادم.
privacy-notice-policy-link = سياسة الخصوصية الكاملة: { $url }

privacy-scope-section-heading = ما الذي يمكن للتطبيق مشاركته؟
privacy-scope-anonymous-metrics-label = مقاييس استعمال مجهولة الهوية
privacy-scope-anonymous-metrics-description = عدد مرات استعمال الأزرار وعناصر القوائم والاختصارات، إضافةً إلى إصدار التطبيق ونظام التشغيل.
privacy-scope-crash-reports-label = تقارير الأعطال
privacy-scope-crash-reports-description = تتبُّع المكدّس وبيانات العملية الوصفية عند تعطّل التطبيق. لا يُرسَل أي محتوى للمستندات ولا أي مسارات ملفات.
privacy-scope-feature-flags-label = أعلام الميزات
privacy-scope-feature-flags-description = تتيح للتطبيق تلقّي تحديثات أعلام الميزات (مثل الطرح التدريجي لأدوات جديدة).

privacy-btn-reject-all = رفض الكل
privacy-btn-accept-all = قبول الكل
privacy-btn-erase = محو بياناتي
privacy-btn-erase-tooltip = يطلب من الخادم حذف كل حدث مُسجَّل لعملية التثبيت هذه، ثم يسحب الموافقة محليًا.
privacy-btn-fetch = جلب بياناتي
privacy-btn-fetch-tooltip = يجلب كل حدث سجّله الخادم تحت معرّف التثبيت الخاص بك. ويمكنك حفظ النتيجة بتنسيق JSON.
privacy-btn-withdraw = سحب الموافقة
privacy-btn-withdraw-tooltip = يوقف جمع أي بيانات جديدة. أما البيانات المسجَّلة على الخادم فتبقى محفوظة — استعمل «محو بياناتي» أولًا إذا أردت حذفها.
privacy-btn-switch-to-anonymous = التبديل إلى الوضع المجهول
privacy-btn-switch-to-pseudonymous = التبديل إلى الوضع المستعار

privacy-identity-heading = بياناتك على الخادم
privacy-identity-install-id = معرّف التثبيت: { $id }
privacy-identity-retention = الحد الأقصى لمدة احتفاظ الخادم بسجلاتك بالأيام ({ $days }).

privacy-mode-heading = وضع الخصوصية
privacy-mode-current-anonymous = الوضع الحالي: مجهول (بلا معرّف تثبيت)
privacy-mode-current-pseudonymous = الوضع الحالي: مستعار (يوجد معرّف تثبيت)
privacy-mode-blurb-anonymous = لا يرسل الوضع المجهول أي معرّف خاص بالجهاز. وسيؤدي التبديل إليه إلى محو سجلاتك الموجودة على الخادم وحذف معرّف التثبيت المحلي (UUID) — ولا يمكن التراجع عن ذلك.
privacy-mode-blurb-pseudonymous = ينشئ الوضع المستعار معرّف تثبيت عشوائيًا (UUID). وسيصبح بإمكانك جلب سجلاتك على الخادم أو محوها. ويتطلب هذا الوضع موافقة صريحة، ويعيد طلبها عند التبديل.

privacy-confirm-mode-switch-title = تغيير وضع الخصوصية؟
privacy-confirm-mode-switch-leaving-pseudonymous = سيؤدي هذا الإجراء إلى مطالبة الخادم بمحو كل حدث مُسجَّل تحت معرّف التثبيت الخاص بك، وحذف معرّف التثبيت المحلي (UUID)، وإعادة تعيين قرار الموافقة، وتغيير وضع الخصوصية. هل تريد المتابعة؟
privacy-confirm-mode-switch-leaving-anonymous = سيؤدي هذا الإجراء إلى إعادة تعيين قرار الموافقة وتغيير وضع الخصوصية. وستُسأل من جديد قبل جمع أي بيانات جديدة. هل تريد المتابعة؟
privacy-confirm-erase-title = محو بياناتك؟
privacy-confirm-erase-text = يرسل هذا الإجراء طلب حذف لكل حدث مُسجَّل تحت معرّف التثبيت الخاص بك، ويتخلّص من كل ما لا يزال في الذاكرة المؤقتة محليًا، ويسحب الموافقة حتى لا تُجمع أي بيانات أخرى. ولا يمكن التراجع عن هذا الإجراء.
privacy-confirm-withdraw-title = سحب الموافقة؟
privacy-confirm-withdraw-text = لن تُجمع أي أحداث تحليلية أخرى من هذا التطبيق. أما البيانات المسجَّلة على الخادم فتبقى محفوظة — استعمل «محو بياناتي» قبل سحب الموافقة إذا أردت حذفها أيضًا.

privacy-fetch-success-title = بياناتك على الخادم
privacy-fetch-success-text = تم جلب الأحداث الخاصة بعملية التثبيت هذه: { $count }.
privacy-fetch-saved-to = حُفظ في: { $path }
privacy-fetch-write-error = تعذّرت كتابة الملف { $path }: { $error }
privacy-fetch-error-title = تعذّر جلب بياناتك

privacy-inspect-title = فحص البيانات المُرسَلة (الأحداث في الذاكرة المؤقتة: { $count })
privacy-inspect-empty = لم يُرسَل أي حدث في هذه الجلسة بعد. جرّب التفاعل مع التطبيق — فالنقرات والقوائم والاختصارات تمرّ جميعها من هنا.
privacy-inspect-summary = عرض آخر الأحداث ({ $count })، من الأحدث إلى الأقدم.

# الودجة ThemeSwitcher. انظر crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = السمة
theme-switcher-light = فاتحة
theme-switcher-dark = داكنة
theme-switcher-system = النظام

# الودجة FontPicker. انظر crates/teksilo-widgets/src/font_picker.rs.
font-picker-label = الخط
font-picker-placeholder = اختر خطًا…

# إشعار فشل كتابة الإعدادات. انظر en-US.ftl للسياق الكامل (يُطلقه
# ToastRegistry::show_settings_write_failed عبر teksilo::install_toast).
settings-write-failed-toast-title = تعذّر حفظ الإعدادات
settings-write-failed-toast-body = تعذّر حفظ { $file } بعد { $attempts } من المحاولات؛ وتم تجاهل التغييرات المُعلَّقة ({ $dropped }). { $message }

# قائمة النافذة الاحتياطية، تُفتح بالنقر بالزر الأيمن على شريط عنوان مخصص
# على الأنظمة التي لا توفّر قائمة نافذة (X11). انظر en-US.ftl للسياق الكامل
# و crates/teksilo-widgets/src/title_bar/window_menu.rs.
window-menu-restore = استعادة
window-menu-maximize = تكبير
window-menu-minimize = تصغير
window-menu-close = إغلاق

# كشف نص الإشعار المنبثق. انظر en-US.ftl للسياق الكامل و
# crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = عرض المزيد
toast-show-less = عرض أقل
toast-copy-body = نسخ
toast-body-copied = تم النسخ

# لوحة الأوامر. انظر en-US.ftl للسياق الكامل و
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = اكتب أمرًا
command-palette-empty = لا يوجد أمر مطابق
command-palette-category = { $category }:
# الاسم المتاح لقارئات الشاشة لمربع حوار اللوحة ولحقل البحث فيها. لا يظهر
# على الشاشة إطلاقًا، فهو الشيء الوحيد الذي يخبر مستخدم قارئ الشاشة بما فُتح.
command-palette-title = لوحة الأوامر
# يُعلَن كوصف لمربع الحوار ويُعاد إعلانه كلما ضاق نطاق البحث. أذرع الجمع
# تتبع فئات CLDR العربية الست (zero/one/two/few/many/other)؛ الذراع الحرفي
# [0] يسبق فئة zero ويعطي صياغة «لا نتائج».
command-palette-result-count =
    { $count ->
        [0] لا يوجد أمر مطابق
        [zero] لا يوجد أمر مطابق
        [one] أمر واحد
        [two] أمران
        [few] { $count } أوامر
        [many] { $count } أمرًا
       *[other] { $count } أمر
    }

# شبكة المربعات. راجع en-US.ftl للسياق الكامل و
# crates/teksilo-widgets/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] لم يُحدَّد أي عنصر
        [zero] لم يُحدَّد أي عنصر
        [one] عنصر واحد محدَّد
        [two] عنصران محدَّدان
        [few] { $count } عناصر محدَّدة
        [many] { $count } عنصرًا محدَّدًا
       *[other] { $count } عنصر محدَّد
    }

grid-view-detail-name = تفاصيل العنصر { $position }

list-view-row-actions-hint = اضغط { $enter } لتحرير الصف. يعيدك { $exit } إلى القائمة.

shortcut-settings-uncategorized = عام
shortcut-settings-search-placeholder = البحث عن الأوامر أو المفاتيح
shortcut-settings-search-label = البحث في الاختصارات
shortcut-settings-find-by-keys = البحث بالمفاتيح
shortcut-settings-find-hint = اضغط المفاتيح التي تبحث عنها. يوقف { $escape } البحث.
shortcut-settings-modified-only = المعدّلة فقط
shortcut-settings-reset-all = إعادة تعيين الكل…
shortcut-settings-reset-all-prompt = هل تريد إعادة كل الاختصارات إلى الإعدادات الافتراضية؟
shortcut-settings-reset-all-confirm = إعادة تعيين الكل
shortcut-settings-cancel = إلغاء
shortcut-settings-reassign = إعادة التعيين
shortcut-settings-reset = إعادة إلى الافتراضي
shortcut-settings-add-alternative = إضافة اختصار بديل
shortcut-settings-not-set = غير محدد
shortcut-settings-recording = اضغط المفاتيح…
shortcut-settings-recording-hint = اضغط الاختصار الجديد. يلغي { $escape }، ويزيله { $delete }.
shortcut-settings-conflict = { $chord } مستخدم بالفعل في { $command }.
shortcut-settings-needs-modifier = يحتاج { $chord } إلى مفتاح تعديل: أضف { $first } أو { $second }.
shortcut-settings-reserved = { $chord } محجوز ولا يمكن تعيينه.
shortcut-settings-unusable = لا يمكن استخدام { $chord } اختصارًا.
shortcut-settings-empty = لا توجد اختصارات لعرضها.
shortcut-settings-no-match = لا يوجد اختصار يطابق «{ $query }».
shortcut-settings-no-chord-match = لا يوجد اختصار يستخدم { $chord }.
shortcut-settings-none-modified = لم يُغيَّر أي اختصار.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: بلا اختصار
a11y-shortcut-settings-alternative = { $command }، بديل: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: إضافة اختصار بديل
a11y-shortcut-settings-reset = إعادة { $command } إلى الافتراضي
a11y-shortcut-settings-recording = جارٍ تسجيل اختصار لـ { $command }
a11y-shortcut-settings-modified = مُغيَّر عن الافتراضي.
a11y-shortcut-settings-removed-from = أُزيل { $chord } من { $command }.
a11y-shortcut-settings-reset-all-done = عادت كل الاختصارات إلى الإعدادات الافتراضية.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] لا يوجد اختصار يستخدم { $chord }.
        [zero] لا يوجد اختصار يستخدم { $chord }.
        [one] اختصار واحد يستخدم { $chord }.
        [two] اختصاران يستخدمان { $chord }.
        [few] { $count } اختصارات تستخدم { $chord }.
        [many] { $count } اختصارًا يستخدم { $chord }.
       *[other] { $count } اختصار يستخدم { $chord }.
    }

# DockingLayout side regions (crates/teksilo-widgets/src/docking/a11y.rs):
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
# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    مخطط شريطي، { $series ->
        [zero] لا سلاسل
        [one] سلسلة واحدة
        [two] سلسلتان
        [few] { $series } سلاسل
        [many] { $series } سلسلة
       *[other] { $series } سلسلة
    }، { $categories ->
        [zero] لا فئات
        [one] فئة واحدة
        [two] فئتان
        [few] { $categories } فئات
        [many] { $categories } فئة
       *[other] { $categories } فئة
    }
chart-line-summary =
    مخطط خطي، { $series ->
        [zero] لا سلاسل
        [one] سلسلة واحدة
        [two] سلسلتان
        [few] { $series } سلاسل
        [many] { $series } سلسلة
       *[other] { $series } سلسلة
    }
chart-pie-summary =
    مخطط دائري، { $slices ->
        [zero] لا قطاعات
        [one] قطاع واحد
        [two] قطاعان
        [few] { $slices } قطاعات
        [many] { $slices } قطاعًا
       *[other] { $slices } قطاع
    }
chart-legend-name = وسيلة إيضاح المخطط

data-view-move-submenu = نقل
data-view-move-up = نقل لأعلى
data-view-move-down = نقل لأسفل
data-view-move-to-top = نقل إلى الأعلى
data-view-move-to-bottom = نقل إلى الأسفل
data-view-move-left = نقل لليسار
data-view-move-right = نقل لليمين
data-view-move-to-start = نقل إلى البداية
data-view-move-to-end = نقل إلى النهاية
data-view-move-into-previous = نقل إلى داخل السابق
data-view-move-out-one-level = نقل مستوى واحد للخارج
a11y-data-view-moved-to-position = نُقل { $name } إلى الموضع { $position } من { $count }
a11y-data-view-moved-to-position-unnamed = نُقل إلى الموضع { $position } من { $count }
a11y-data-view-moved-to-level = نُقل { $name } إلى المستوى { $level }
a11y-data-view-moved-to-level-unnamed = نُقل إلى المستوى { $level }

table-header-filter-trigger = تصفية { $column }
