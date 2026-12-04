# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Arabic messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/ar-SA.ftl says
# how an application registers and overrides it.

# الودجة FontPicker. انظر crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = الخط
font-picker-placeholder = اختر خطًا…

# شبكة المربعات. راجع en-US.ftl للسياق الكامل و
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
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
