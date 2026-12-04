# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-collections: the Hebrew messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/he-IL.ftl says
# how an application registers and overrides it.

# הווידג'ט FontPicker. ראו crates/teksilo-widgets-collections/src/font_picker.rs.
font-picker-label = גופן
font-picker-placeholder = יש לבחור גופן…

# רשת אריחים. ראו en-US.ftl להקשר המלא ואת
# crates/teksilo-widgets-collections/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] לא נבחר אף פריט
        [one] פריט אחד נבחר
        [two] שני פריטים נבחרו
        [many] { $count } פריטים נבחרו
       *[other] { $count } פריטים נבחרו
    }

grid-view-detail-name = פרטי פריט { $position }

list-view-row-actions-hint = הקישו { $enter } כדי לערוך את השורה. { $exit } חוזר לרשימה.

data-view-move-submenu = העברה
data-view-move-up = העברה למעלה
data-view-move-down = העברה למטה
data-view-move-to-top = העברה לראש
data-view-move-to-bottom = העברה לתחתית
data-view-move-left = העברה שמאלה
data-view-move-right = העברה ימינה
data-view-move-to-start = העברה להתחלה
data-view-move-to-end = העברה לסוף
data-view-move-into-previous = העברה לתוך הקודם
data-view-move-out-one-level = העברה רמה אחת החוצה
a11y-data-view-moved-to-position = { $name } הועבר למקום { $position } מתוך { $count }
a11y-data-view-moved-to-position-unnamed = הועבר למקום { $position } מתוך { $count }
a11y-data-view-moved-to-level = { $name } הועבר לרמה { $level }
a11y-data-view-moved-to-level-unnamed = הועבר לרמה { $level }

table-header-filter-trigger = סינון { $column }
