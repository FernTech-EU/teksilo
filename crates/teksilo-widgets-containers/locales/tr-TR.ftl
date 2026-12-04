# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Turkish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/tr-TR.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Durum
a11y-splitter-divider-name = Bölme ayırıcısı
a11y-splitter-pane = Bölme
a11y-splitter-collapsed = Daraltılmış
a11y-splitter-expanded = Genişletilmiş
toolbar-more = Daha fazla
a11y-title-bar-name = Pencere başlık çubuğu
a11y-window-controls-name = Pencere denetimleri
a11y-window-minimize-name = Küçült
a11y-window-maximize-name = Büyült
a11y-window-restore-name = Geri yükle
a11y-window-close-name = Kapat
tab-close-tooltip = Sekmeyi kapat

# Yedek pencere menüsü; işletim sisteminin pencere menüsü sunmadığı yerlerde
# (X11) özel bir TitleBar üzerine sağ tıklayınca açılır. Tam bağlam için bkz.
# en-US.ftl ve crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Geri Yükle
window-menu-maximize = Büyült
window-menu-minimize = Küçült
window-menu-close = Kapat

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Sol panel
dock-side-right = Sağ panel
dock-side-top = Üst panel
dock-side-bottom = Alt panel
dock-centre = Ana alan
dock-rail-left = Sol etkinlik çubuğu
dock-rail-right = Sağ etkinlik çubuğu
dock-rail-top = Üst etkinlik çubuğu
dock-rail-bottom = Alt etkinlik çubuğu
dock-rail-actions-left =
    { $placement ->
        [start] Sol etkinlik çubuğu: eylemler (üstte)
        [pinned] Sol etkinlik çubuğu: eylemler (altta)
       *[end] Sol etkinlik çubuğu: eylemler
    }
dock-rail-actions-right =
    { $placement ->
        [start] Sağ etkinlik çubuğu: eylemler (üstte)
        [pinned] Sağ etkinlik çubuğu: eylemler (altta)
       *[end] Sağ etkinlik çubuğu: eylemler
    }
dock-rail-actions-top =
    { $placement ->
        [start] Üst etkinlik çubuğu: eylemler (üstte)
        [pinned] Üst etkinlik çubuğu: eylemler (altta)
       *[end] Üst etkinlik çubuğu: eylemler
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Alt etkinlik çubuğu: eylemler (üstte)
        [pinned] Alt etkinlik çubuğu: eylemler (altta)
       *[end] Alt etkinlik çubuğu: eylemler
    }
dock-rail-named = “{ $label }” etkinlik çubuğu
dock-rail-actions-named =
    { $placement ->
        [start] “{ $label }” etkinlik çubuğu: eylemler (üstte)
        [pinned] “{ $label }” etkinlik çubuğu: eylemler (altta)
       *[end] “{ $label }” etkinlik çubuğu: eylemler
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Sol
dock-move-right = Sağ
dock-move-top = Üst
dock-move-bottom = Alt
dock-actions-name = Eylemler: { $title }
dock-more-actions-name = Diğer eylemler: { $title }
dock-hide-activity = “{ $name }” gizle
dock-move-to = Taşı
dock-move-to-new-activity = Yeni etkinliğe taşı
dock-move-to-side = Kenara taşı
dock-activity-bar-size = Etkinlik çubuğu boyutu
dock-tab-size = Sekme boyutu
dock-size-default = Varsayılan
dock-size-compact = Sıkışık
dock-size-icon-label = Simge ve etiket
dock-display-text = Metin
dock-display-icon = Simge
dock-display-icon-text = Simge ve metin
dock-fallback-title = Panel
dock-hidden-activities = Gizli etkinlikler
dock-drop-here = Bir paneli buraya bırakın
dock-missing-content = (içerik eksik)
dock-more-panels = Diğer paneller
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Sekmeleri sola kaydır
tab-bar-scroll-right = Sekmeleri sağa kaydır
tab-bar-scroll-up = Sekmeleri yukarı kaydır
tab-bar-scroll-down = Sekmeleri aşağı kaydır
tab-bar-show-all = Tüm sekmeleri göster
