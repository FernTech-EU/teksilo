# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings — Czech translation (čeština).
#
# Runtime-only: applications that register this locale via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# get these translations alongside en-US. Keys missing from cs-CZ
# fall back to the en-US source via `I18nManager::resolve_widget`'s
# manual fallback chain (app override active → framework active →
# app override source → framework source → key placeholder). This is
# teksilo-i18n's own fallback, not `fluent-bundle`'s built-in per-key
# fallback — each `FluentBundle` is constructed with a single locale
# in its chain, and the multi-locale lookup is handled at the
# `I18nManager` layer.

a11y-status-bar-name = Stav
a11y-snackbar-name = Oznámení
a11y-language-switcher-name = Jazyk
a11y-splitter-divider-name = Rozdělovač
a11y-splitter-pane = Podokno
a11y-splitter-collapsed = Sbaleno
a11y-splitter-expanded = Rozbaleno
a11y-breadcrumb-current-page-value = aktuální stránka
toolbar-more = Více
a11y-title-bar-name = Záhlaví okna
a11y-window-controls-name = Ovládací prvky okna
a11y-window-minimize-name = Minimalizovat
a11y-window-maximize-name = Maximalizovat
a11y-window-restore-name = Obnovit
a11y-window-close-name = Zavřít
a11y-stepper-indicator-strip-name = Kroky
a11y-stepper-step-announcement = Krok { $n } z { $total }, { $title }
a11y-stepper-content-name = Obsah kroku
tab-close-tooltip = Zavřít kartu
notifications-title = Oznámení
notifications-empty = Žádná oznámení
notifications-mark-all-read = Označit vše jako přečtené
notifications-clear = Vymazat vše
notifications-filter-placeholder = Hledat v oznámeních
notifications-bucket-today = Dnes
notifications-bucket-yesterday = Včera
notifications-bucket-this-week = Tento týden
notifications-bucket-earlier = Starší
notifications-archive-replay-disabled = (již není k dispozici)
a11y-shortcut-settings-name = Nastavení klávesových zkratek

# MessageBox — standardní tlačítka a zobrazení podrobností.
messagebox-btn-close = Zavřít
messagebox-btn-yes = Ano
messagebox-btn-no = Ne
messagebox-btn-yes-to-all = Ano pro vše
messagebox-btn-no-to-all = Ne pro vše
messagebox-btn-save = Uložit
messagebox-btn-save-all = Uložit vše
messagebox-btn-discard = Zahodit
messagebox-btn-apply = Použít
messagebox-btn-reset = Obnovit
messagebox-btn-restore-defaults = Obnovit výchozí nastavení
messagebox-btn-abort = Přerušit
messagebox-btn-retry = Opakovat
messagebox-btn-ignore = Ignorovat
messagebox-btn-open = Otevřít
messagebox-btn-help = Nápověda
messagebox-show-details = Zobrazit podrobnosti

# Widget PrivacySettings. Viz crates/teksilo-widgets/src/privacy_settings.rs.
# Informace podle čl. 13 GDPR + tlačítka akcí. Klíče s parametry používají
# syntaxi Fluent { $název }.
privacy-not-configured = Telemetrie není pro tuto aplikaci nakonfigurována.
privacy-a11y-group-name = Nastavení soukromí a telemetrie
privacy-heading = Soukromí a telemetrie
privacy-notice-controller = Údaje zpracovává { $processor }; technickým zpracovatelem je { $adapter } (koncový bod: { $endpoint }).
privacy-notice-purposes = Účely zpracování: zlepšování aplikace – které funkce se používají, kde se hromadí chyby, na jakých platformách aplikace běží. Žádný obsah dokumentů, žádná schránka, žádné stisky kláves, žádné snímky obrazovky.
privacy-notice-lawful-anonymous = Právní základ: náš oprávněný zájem na zlepšování produktu (GDPR čl. 6 odst. 1 písm. f); výjimka francouzského úřadu CNIL pro měření návštěvnosti).
privacy-notice-lawful-pseudonymous = Právní základ: váš výslovný souhlas (GDPR čl. 6 odst. 1 písm. a)).
privacy-notice-retention = Doba uložení dat na serveru (ve dnech): nejvýše { $days }.
privacy-notice-withdrawal-right = Právo odvolat souhlas: kterýkoli z níže uvedených přepínačů můžete kdykoli vypnout, kliknutím na „Odvolat souhlas“ zastavit veškeré shromažďování údajů, nebo v pseudonymním režimu kliknutím na „Vymazat moje údaje“ smazat záznamy ze serveru.
privacy-notice-policy-link = Úplné zásady ochrany osobních údajů: { $url }

privacy-scope-section-heading = Co může aplikace sdílet?
privacy-scope-anonymous-metrics-label = Anonymní statistiky používání
privacy-scope-anonymous-metrics-description = Počty použití tlačítek / položek nabídky / klávesových zkratek, verze aplikace a operační systém.
privacy-scope-crash-reports-label = Hlášení o pádech
privacy-scope-crash-reports-description = Výpisy zásobníku a metadata procesu při pádu aplikace. Žádný obsah dokumentů, žádné cesty k souborům.
privacy-scope-feature-flags-label = Příznaky funkcí
privacy-scope-feature-flags-description = Umožňuje aplikaci přijímat aktualizace příznaků funkcí (např. postupné zavádění nových nástrojů).

privacy-btn-reject-all = Odmítnout vše
privacy-btn-accept-all = Přijmout vše
privacy-btn-erase = Vymazat moje údaje
privacy-btn-erase-tooltip = Požádá server o výmaz všech událostí zaznamenaných pro tuto instalaci a poté místně odvolá souhlas.
privacy-btn-fetch = Získat moje údaje
privacy-btn-fetch-tooltip = Načte všechny události, které server zaznamenal pod vaším identifikátorem instalace. Výsledek můžete uložit ve formátu JSON.
privacy-btn-withdraw = Odvolat souhlas
privacy-btn-withdraw-tooltip = Zastaví shromažďování nových údajů. Již zaznamenaná data na serveru zůstávají zachována – pokud je chcete smazat, použijte nejprve „Vymazat moje údaje“.
privacy-btn-switch-to-anonymous = Přepnout do anonymního režimu
privacy-btn-switch-to-pseudonymous = Přepnout do pseudonymního režimu

privacy-identity-heading = Vaše údaje na serveru
privacy-identity-install-id = Identifikátor instalace: { $id }
privacy-identity-retention = Doba uchovávání vašich záznamů na serveru (ve dnech): nejvýše { $days }.

privacy-mode-heading = Režim ochrany soukromí
privacy-mode-current-anonymous = Aktuálně: anonymní (bez identifikátoru instalace)
privacy-mode-current-pseudonymous = Aktuálně: pseudonymní (identifikátor instalace je přítomen)
privacy-mode-blurb-anonymous = Anonymní režim nepřenáší žádný identifikátor zařízení. Přepnutím se smažou vaše stávající záznamy na serveru a zahodí se místní UUID instalace – tuto akci nelze vrátit zpět.
privacy-mode-blurb-pseudonymous = Pseudonymní režim vygeneruje náhodné UUID instalace. Své záznamy na serveru budete moci načíst nebo vymazat. Vyžaduje výslovný souhlas a při přepnutí se na něj znovu zeptá.

privacy-confirm-mode-switch-title = Změnit režim ochrany soukromí?
privacy-confirm-mode-switch-leaving-pseudonymous = Tato akce požádá server o vymazání všech událostí zaznamenaných pod vaším identifikátorem instalace, odstraní místní UUID instalace, zruší vaše rozhodnutí o souhlasu a změní režim ochrany soukromí. Chcete pokračovat?
privacy-confirm-mode-switch-leaving-anonymous = Tato akce zruší vaše rozhodnutí o souhlasu a změní režim ochrany soukromí. Před shromažďováním jakýchkoli nových údajů budete znovu dotázáni. Pokračovat?
privacy-confirm-erase-title = Vymazat vaše údaje?
privacy-confirm-erase-text = Tato akce odešle žádost o výmaz každé události zaznamenané pod vaším identifikátorem instalace, zahodí vše, co je ještě uloženo v místní vyrovnávací paměti, a odvolá souhlas, takže se nebudou shromažďovat žádné další údaje. Akci nelze vrátit zpět.
privacy-confirm-withdraw-title = Odvolat souhlas?
privacy-confirm-withdraw-text = Z této aplikace nebudou shromažďovány žádné další analytické události. Již zaznamenaná data na serveru zůstávají zachována – pokud je chcete smazat také, použijte před odvoláním souhlasu „Vymazat moje údaje“.

privacy-fetch-success-title = Vaše údaje na serveru
privacy-fetch-success-text = Načteny události pro tuto instalaci (počet: { $count }).
privacy-fetch-saved-to = Uloženo do: { $path }
privacy-fetch-write-error = Nepodařilo se zapsat soubor { $path }: { $error }
privacy-fetch-error-title = Vaše údaje se nepodařilo načíst

privacy-inspect-title = Kontrola odesílaných dat (počet událostí ve vyrovnávací paměti: { $count })
privacy-inspect-empty = V této relaci zatím nebyly odeslány žádné události. Zkuste s aplikací pracovat – kliknutí, nabídky i klávesové zkratky procházejí právě tudy.
privacy-inspect-summary = Zobrazeny poslední události (počet: { $count }), od nejnovější po nejstarší.

# Widget ThemeSwitcher. Viz crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Motiv
theme-switcher-light = Světlý
theme-switcher-dark = Tmavý
theme-switcher-system = Systémový

# Widget FontPicker. Viz crates/teksilo-widgets/src/font_picker.rs.
font-picker-label = Písmo
font-picker-placeholder = Vyberte písmo…

# Oznámení o selhání zápisu nastavení. Viz en-US.ftl pro úplný kontext
# (spouští ToastRegistry::show_settings_write_failed přes
# teksilo::install_toast).
settings-write-failed-toast-title = Nastavení se nepodařilo uložit
settings-write-failed-toast-body = Soubor { $file } se nepodařilo uložit (počet pokusů: { $attempts }); zahozeny čekající změny (počet: { $dropped }). { $message }

# Záložní nabídka okna, otevřená klepnutím pravým tlačítkem na vlastní
# TitleBar tam, kde ji operační systém neposkytuje (X11). Viz en-US.ftl pro
# úplný kontext a crates/teksilo-widgets/src/title_bar/window_menu.rs.
window-menu-restore = Obnovit
window-menu-maximize = Maximalizovat
window-menu-minimize = Minimalizovat
window-menu-close = Zavřít

# Rozbalení textu oznámení. Viz en-US.ftl pro úplný kontext a
# crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Zobrazit více
toast-show-less = Zobrazit méně
toast-copy-body = Kopírovat
toast-body-copied = Zkopírováno

# Paleta příkazů. Viz en-US.ftl pro úplný kontext a
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Zadejte příkaz
command-palette-empty = Žádný odpovídající příkaz
command-palette-category = { $category }:
command-palette-title = Paleta příkazů
command-palette-result-count =
    { $count ->
        [0] Žádný odpovídající příkaz
        [one] 1 příkaz
        [few] { $count } příkazy
        [many] { $count } příkazu
       *[other] { $count } příkazů
    }

# Mřížka dlaždic. Viz en-US.ftl pro úplný kontext a
# crates/teksilo-widgets/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Není vybrána žádná položka
        [one] Vybrána 1 položka
        [few] Vybrány { $count } položky
        [many] Vybráno { $count } položky
       *[other] Vybráno { $count } položek
    }

grid-view-detail-name = Podrobnosti položky { $position }

list-view-row-actions-hint = Stisknutím { $enter } upravíte řádek. { $exit } se vrátí do seznamu.

shortcut-settings-uncategorized = Obecné
shortcut-settings-search-placeholder = Hledat příkazy nebo klávesy
shortcut-settings-search-label = Hledat klávesové zkratky
shortcut-settings-find-by-keys = Hledat podle kláves
shortcut-settings-find-hint = Stiskněte hledané klávesy. { $escape } hledání ukončí.
shortcut-settings-modified-only = Jen změněné
shortcut-settings-reset-all = Obnovit vše…
shortcut-settings-reset-all-prompt = Obnovit všechny klávesové zkratky na výchozí?
shortcut-settings-reset-all-confirm = Obnovit vše
shortcut-settings-cancel = Zrušit
shortcut-settings-reassign = Přiřadit znovu
shortcut-settings-reset = Obnovit výchozí
shortcut-settings-add-alternative = Přidat alternativní zkratku
shortcut-settings-not-set = Nenastaveno
shortcut-settings-recording = Stiskněte klávesy…
shortcut-settings-recording-hint = Stiskněte novou zkratku. { $escape } zruší, { $delete } ji odstraní.
shortcut-settings-conflict = { $chord } už používá { $command }.
shortcut-settings-needs-modifier = { $chord } potřebuje modifikátor: přidejte { $first } nebo { $second }.
shortcut-settings-reserved = { $chord } je vyhrazená a nelze ji přiřadit.
shortcut-settings-unusable = { $chord } nelze použít jako zkratku.
shortcut-settings-empty = Žádné zkratky k zobrazení.
shortcut-settings-no-match = Hledání „{ $query }“ neodpovídá žádná zkratka.
shortcut-settings-no-chord-match = { $chord } nepoužívá žádná zkratka.
shortcut-settings-none-modified = Žádná zkratka nebyla změněna.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: bez zkratky
a11y-shortcut-settings-alternative = { $command }, alternativní: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: přidat alternativní zkratku
a11y-shortcut-settings-reset = Obnovit výchozí zkratku pro { $command }
a11y-shortcut-settings-recording = Nahrává se zkratka pro { $command }
a11y-shortcut-settings-modified = Změněno oproti výchozímu nastavení.
a11y-shortcut-settings-removed-from = { $chord } odebrána z { $command }.
a11y-shortcut-settings-reset-all-done = Všechny zkratky jsou opět výchozí.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] { $chord } nepoužívá žádná zkratka.
        [one] { $chord } používá jedna zkratka.
        [few] { $chord } používají { $count } zkratky.
        [many] { $chord } používá { $count } zkratky.
       *[other] { $chord } používá { $count } zkratek.
    }

# DockingLayout side regions (crates/teksilo-widgets/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Levý panel
dock-side-right = Pravý panel
dock-side-top = Horní panel
dock-side-bottom = Dolní panel
dock-centre = Hlavní oblast
dock-rail-left = Levý panel aktivit
dock-rail-right = Pravý panel aktivit
dock-rail-top = Horní panel aktivit
dock-rail-bottom = Dolní panel aktivit
dock-rail-actions-left =
    { $placement ->
        [start] Levý panel aktivit: akce (nahoře)
        [pinned] Levý panel aktivit: akce (dole)
       *[end] Levý panel aktivit: akce
    }
dock-rail-actions-right =
    { $placement ->
        [start] Pravý panel aktivit: akce (nahoře)
        [pinned] Pravý panel aktivit: akce (dole)
       *[end] Pravý panel aktivit: akce
    }
dock-rail-actions-top =
    { $placement ->
        [start] Horní panel aktivit: akce (nahoře)
        [pinned] Horní panel aktivit: akce (dole)
       *[end] Horní panel aktivit: akce
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Dolní panel aktivit: akce (nahoře)
        [pinned] Dolní panel aktivit: akce (dole)
       *[end] Dolní panel aktivit: akce
    }
dock-rail-named = Panel aktivit „{ $label }“
dock-rail-actions-named =
    { $placement ->
        [start] Panel aktivit „{ $label }“: akce (nahoře)
        [pinned] Panel aktivit „{ $label }“: akce (dole)
       *[end] Panel aktivit „{ $label }“: akce
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Vlevo
dock-move-right = Vpravo
dock-move-top = Nahoru
dock-move-bottom = Dolů
dock-actions-name = Akce: { $title }
dock-more-actions-name = Další akce: { $title }
dock-hide-activity = Skrýt „{ $name }“
dock-move-to = Přesunout do
dock-move-to-new-activity = Přesunout do nové aktivity
dock-move-to-side = Přesunout na stranu
dock-activity-bar-size = Velikost panelu aktivit
dock-tab-size = Velikost karet
dock-size-default = Výchozí
dock-size-compact = Kompaktní
dock-size-icon-label = Ikona a popisek
dock-display-text = Text
dock-display-icon = Ikona
dock-display-icon-text = Ikona a text
dock-fallback-title = Panel
dock-hidden-activities = Skryté aktivity
dock-drop-here = Sem přetáhněte panel
dock-missing-content = (chybí obsah)
dock-more-panels = Další panely
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Posunout karty doleva
tab-bar-scroll-right = Posunout karty doprava
tab-bar-scroll-up = Posunout karty nahoru
tab-bar-scroll-down = Posunout karty dolů
tab-bar-show-all = Zobrazit všechny karty
# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Sloupcový graf, { $series ->
        [one] { $series } řada
        [few] { $series } řady
        [many] { $series } řady
       *[other] { $series } řad
    }, { $categories ->
        [one] { $categories } kategorie
        [few] { $categories } kategorie
        [many] { $categories } kategorie
       *[other] { $categories } kategorií
    }
chart-line-summary =
    Spojnicový graf, { $series ->
        [one] { $series } řada
        [few] { $series } řady
        [many] { $series } řady
       *[other] { $series } řad
    }
chart-pie-summary =
    Výsečový graf, { $slices ->
        [one] { $slices } výseč
        [few] { $slices } výseče
        [many] { $slices } výseče
       *[other] { $slices } výsečí
    }
chart-legend-name = Legenda grafu

data-view-move-submenu = Přesunout
data-view-move-up = Přesunout nahoru
data-view-move-down = Přesunout dolů
data-view-move-to-top = Přesunout úplně nahoru
data-view-move-to-bottom = Přesunout úplně dolů
data-view-move-left = Přesunout doleva
data-view-move-right = Přesunout doprava
data-view-move-to-start = Přesunout na začátek
data-view-move-to-end = Přesunout na konec
data-view-move-into-previous = Přesunout do předchozího
data-view-move-out-one-level = Přesunout o úroveň výš
a11y-data-view-moved-to-position = { $name } přesunuto na pozici { $position } z { $count }
a11y-data-view-moved-to-position-unnamed = Přesunuto na pozici { $position } z { $count }
a11y-data-view-moved-to-level = { $name } přesunuto na úroveň { $level }
a11y-data-view-moved-to-level-unnamed = Přesunuto na úroveň { $level }

table-header-filter-trigger = Filtrovat { $column }
