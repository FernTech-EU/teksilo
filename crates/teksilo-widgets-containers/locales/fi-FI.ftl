# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Finnish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/fi-FI.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Tila
a11y-splitter-divider-name = Jakaja
a11y-splitter-pane = Ruutu
a11y-splitter-collapsed = Kutistettu
a11y-splitter-expanded = Laajennettu
toolbar-more = Lisää toimintoja
a11y-title-bar-name = Ikkunan otsikkorivi
a11y-window-controls-name = Ikkunan hallintapainikkeet
a11y-window-minimize-name = Pienennä
a11y-window-maximize-name = Suurenna
a11y-window-restore-name = Palauta
a11y-window-close-name = Sulje
tab-close-tooltip = Sulje välilehti

# Varajärjestelmän ikkunavalikko, joka avautuu napsauttamalla mukautettua
# TitleBar-palkkia hiiren oikealla painikkeella alustoilla, joilla
# käyttöjärjestelmä ei tarjoa omaa ikkunavalikkoa (X11). Katso en-US.ftl koko
# konteksti ja crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Palauta
window-menu-maximize = Suurenna
window-menu-minimize = Pienennä
window-menu-close = Sulje

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Vasen paneeli
dock-side-right = Oikea paneeli
dock-side-top = Yläpaneeli
dock-side-bottom = Alapaneeli
dock-centre = Pääalue
dock-rail-left = Vasen toimintopalkki
dock-rail-right = Oikea toimintopalkki
dock-rail-top = Ylätoimintopalkki
dock-rail-bottom = Alatoimintopalkki
dock-rail-actions-left =
    { $placement ->
        [start] Vasen toimintopalkki: toiminnot (ylhäällä)
        [pinned] Vasen toimintopalkki: toiminnot (alhaalla)
       *[end] Vasen toimintopalkki: toiminnot
    }
dock-rail-actions-right =
    { $placement ->
        [start] Oikea toimintopalkki: toiminnot (ylhäällä)
        [pinned] Oikea toimintopalkki: toiminnot (alhaalla)
       *[end] Oikea toimintopalkki: toiminnot
    }
dock-rail-actions-top =
    { $placement ->
        [start] Ylätoimintopalkki: toiminnot (ylhäällä)
        [pinned] Ylätoimintopalkki: toiminnot (alhaalla)
       *[end] Ylätoimintopalkki: toiminnot
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Alatoimintopalkki: toiminnot (ylhäällä)
        [pinned] Alatoimintopalkki: toiminnot (alhaalla)
       *[end] Alatoimintopalkki: toiminnot
    }
dock-rail-named = Toimintopalkki ”{ $label }”
dock-rail-actions-named =
    { $placement ->
        [start] Toimintopalkki ”{ $label }”: toiminnot (ylhäällä)
        [pinned] Toimintopalkki ”{ $label }”: toiminnot (alhaalla)
       *[end] Toimintopalkki ”{ $label }”: toiminnot
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Vasemmalle
dock-move-right = Oikealle
dock-move-top = Ylös
dock-move-bottom = Alas
dock-actions-name = Toiminnot: { $title }
dock-more-actions-name = Lisää toimintoja: { $title }
dock-hide-activity = Piilota ”{ $name }”
dock-move-to = Siirrä
dock-move-to-new-activity = Siirrä uuteen toimintoon
dock-move-to-side = Siirrä toiselle puolelle
dock-activity-bar-size = Toimintopalkin koko
dock-tab-size = Välilehtien koko
dock-size-default = Oletus
dock-size-compact = Tiivis
dock-size-icon-label = Kuvake ja nimi
dock-display-text = Teksti
dock-display-icon = Kuvake
dock-display-icon-text = Kuvake ja teksti
dock-fallback-title = Paneeli
dock-hidden-activities = Piilotetut toiminnot
dock-drop-here = Pudota paneeli tähän
dock-missing-content = (sisältö puuttuu)
dock-more-panels = Muut paneelit
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Vieritä välilehtiä vasemmalle
tab-bar-scroll-right = Vieritä välilehtiä oikealle
tab-bar-scroll-up = Vieritä välilehtiä ylös
tab-bar-scroll-down = Vieritä välilehtiä alas
tab-bar-show-all = Näytä kaikki välilehdet
