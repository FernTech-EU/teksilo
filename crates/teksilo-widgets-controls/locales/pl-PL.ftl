# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-controls: the Polish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/pl-PL.ftl says
# how an application registers and overrides it.

segmented-control-more = Więcej opcji
breadcrumb-overflow = Pokaż ukrytą ścieżkę
a11y-breadcrumb-current-page-value = bieżąca strona
a11y-builtin-browse = Przeglądaj
a11y-builtin-expand = Powiększ
a11y-builtin-search = Szukaj
a11y-builtin-copy = Kopiuj
a11y-builtin-clear = Wyczyść
a11y-builtin-add = Dodaj
a11y-builtin-bell = Powiadomienia
a11y-builtin-menu = Menu
a11y-builtin-more = Więcej akcji
a11y-builtin-visibility = Przełącz widoczność

slider-reset-to-default = Przywróć wartość domyślną

# DropZone — komunikaty obszaru „live” (czytniki ekranu). Liczba pojedyncza
# i mnoga są wybierane w kodzie Rust, a nie wyrażeniem select Fluent, dlatego
# formy z licznikiem zapisano tak, by były poprawne dla każdej liczby.
# Zobacz en-US.ftl po pełny kontekst i crates/teksilo-widgets-controls/src/drop_zone.rs.
drop-zone-hover-file-one = Upuść, aby dodać 1 plik
drop-zone-hover-file-many = Upuść, aby dodać pliki: { $count }
drop-zone-hover-text = Upuść, aby dodać tekst
drop-zone-hover-link-one = Upuść, aby dodać 1 link
drop-zone-hover-link-many = Upuść, aby dodać linki: { $count }
drop-zone-hover-generic = Upuść tutaj
drop-zone-hover-reject = Tego elementu nie można tutaj upuścić
drop-zone-added-file-one = Dodano 1 plik
drop-zone-added-file-many = Dodano pliki: { $count }
drop-zone-added-text = Dodano tekst
drop-zone-added-link-one = Dodano 1 link
drop-zone-added-link-many = Dodano linki: { $count }
drop-zone-rejected = Element nie został przyjęty

# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
split-button-show-menu = Pokaż menu
