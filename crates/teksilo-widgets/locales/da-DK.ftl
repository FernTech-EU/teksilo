# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework-strenge — dansk oversættelse.
#
# Kun ved kørsel: programmer, der registrerer denne lokalitet via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`,
# får disse oversættelser ved siden af en-US. Nøgler, der mangler i
# da-DK, falder tilbage til en-US-kilden via
# `I18nManager::resolve_widget`s manuelle fallback-kæde
# (programoverstyring aktiv → framework aktiv → programoverstyring kilde
# → framework kilde → nøgleerstatning). Det er teksilo-i18n's egen
# fallback, ikke `fluent-bundle`s indbyggede fallback pr. nøgle — hvert
# `FluentBundle` oprettes med én enkelt lokalitet i sin kæde, og
# opslag på tværs af lokaliteter håndteres i `I18nManager`-laget.

a11y-status-bar-name = Status
a11y-snackbar-name = Meddelelse
a11y-language-switcher-name = Sprog
a11y-splitter-divider-name = Skillelinje
a11y-splitter-pane = Rude
a11y-splitter-collapsed = Sammenfoldet
a11y-splitter-expanded = Udvidet
a11y-breadcrumb-current-page-value = aktuel side
toolbar-more = Mere
a11y-title-bar-name = Vinduets titellinje
a11y-window-controls-name = Vinduesknapper
a11y-window-minimize-name = Minimer
a11y-window-maximize-name = Maksimer
a11y-window-restore-name = Gendan
a11y-window-close-name = Luk
a11y-stepper-indicator-strip-name = Trin
a11y-stepper-step-announcement = Trin { $n } af { $total }, { $title }
a11y-stepper-content-name = Trinindhold
tab-close-tooltip = Luk fane
notifications-title = Notifikationer
notifications-empty = Ingen notifikationer
notifications-mark-all-read = Markér alle som læst
notifications-clear = Ryd alle
notifications-filter-placeholder = Søg i notifikationer
notifications-bucket-today = I dag
notifications-bucket-yesterday = I går
notifications-bucket-this-week = Denne uge
notifications-bucket-earlier = Tidligere
notifications-archive-replay-disabled = (ikke længere tilgængelig)
a11y-shortcut-settings-name = Indstillinger for tastaturgenveje

# MessageBox — standardknapper og visning af detaljer.
messagebox-btn-close = Luk
messagebox-btn-yes = Ja
messagebox-btn-no = Nej
messagebox-btn-yes-to-all = Ja til alle
messagebox-btn-no-to-all = Nej til alle
messagebox-btn-save = Gem
messagebox-btn-save-all = Gem alle
messagebox-btn-discard = Kassér
messagebox-btn-apply = Anvend
messagebox-btn-reset = Nulstil
messagebox-btn-restore-defaults = Gendan standardindstillinger
messagebox-btn-abort = Afbryd
messagebox-btn-retry = Prøv igen
messagebox-btn-ignore = Ignorer
messagebox-btn-open = Åbn
messagebox-btn-help = Hjælp
messagebox-show-details = Vis detaljer

# PrivacySettings-widget. Se crates/teksilo-widgets/src/privacy_settings.rs.
# Oplysningspligt efter GDPR art. 13 + handlingsknapper. Nøgler med
# parametre bruger Fluent-syntaksen { $navn }.
privacy-not-configured = Telemetri er ikke konfigureret for dette program.
privacy-a11y-group-name = Indstillinger for privatliv og telemetri
privacy-heading = Privatliv og telemetri
privacy-notice-controller = Data behandles af { $processor }; den tekniske databehandler er { $adapter } (endepunkt: { $endpoint }).
privacy-notice-purposes = Formål: at forbedre programmet — hvilke funktioner der bruges, hvor fejlene samler sig, hvilke platforme vi kører på. Intet dokumentindhold, ingen udklipsholder, ingen tastetryk, ingen skærmbilleder.
privacy-notice-lawful-anonymous = Retsgrundlag: vores legitime interesse i at forbedre produktet (GDPR art. 6, stk. 1, litra f; CNIL's undtagelse for publikumsmåling).
privacy-notice-lawful-pseudonymous = Retsgrundlag: dit udtrykkelige samtykke (GDPR art. 6, stk. 1, litra a).
privacy-notice-retention = Opbevaring: data på serveren opbevares i højst { $days } døgn.
privacy-notice-withdrawal-right = Ret til at trække samtykket tilbage: du kan til enhver tid slå indstillingerne nedenfor fra, klikke på »Træk samtykke tilbage« for at standse al indsamling, eller i pseudonym tilstand klikke på »Slet mine data« for at slette registreringerne på serveren.
privacy-notice-policy-link = Fuld privatlivspolitik: { $url }

privacy-scope-section-heading = Hvad må programmet dele?
privacy-scope-anonymous-metrics-label = Anonyme brugsstatistikker
privacy-scope-anonymous-metrics-description = Optælling af hvilke knapper/menupunkter/genveje der bruges, samt programversion og operativsystem.
privacy-scope-crash-reports-label = Nedbrudsrapporter
privacy-scope-crash-reports-description = Kaldstakke og procesmetadata, når programmet går ned. Intet dokumentindhold, ingen filstier.
privacy-scope-feature-flags-label = Funktionsflag
privacy-scope-feature-flags-description = Gør det muligt for programmet at modtage opdateringer af funktionsflag (f.eks. gradvis udrulning af nye værktøjer).

privacy-btn-reject-all = Afvis alle
privacy-btn-accept-all = Accepter alle
privacy-btn-erase = Slet mine data
privacy-btn-erase-tooltip = Beder serveren om at slette alle hændelser, der er registreret for denne installation, og trækker derefter samtykket tilbage lokalt.
privacy-btn-fetch = Hent mine data
privacy-btn-fetch-tooltip = Henter alle de hændelser, serveren har registreret under dit installations-id. Resultatet kan gemmes som JSON.
privacy-btn-withdraw = Træk samtykke tilbage
privacy-btn-withdraw-tooltip = Standser al ny dataindsamling. Allerede registrerede data på serveren bevares — brug »Slet mine data« først, hvis de skal slettes.
privacy-btn-switch-to-anonymous = Skift til anonym tilstand
privacy-btn-switch-to-pseudonymous = Skift til pseudonym tilstand

privacy-identity-heading = Dine data på serveren
privacy-identity-install-id = Installations-id: { $id }
privacy-identity-retention = Serveren opbevarer dine registreringer i højst { $days } døgn.

privacy-mode-heading = Privatlivstilstand
privacy-mode-current-anonymous = Aktuelt: Anonym (intet installations-id)
privacy-mode-current-pseudonymous = Aktuelt: Pseudonym (installations-id findes)
privacy-mode-blurb-anonymous = Anonym tilstand sender ingen identifikator pr. enhed. Hvis du skifter, slettes dine eksisterende registreringer på serveren, og den lokale installations-UUID kasseres — det kan ikke fortrydes.
privacy-mode-blurb-pseudonymous = Pseudonym tilstand genererer en tilfældig installations-UUID. Du kan derefter hente eller slette dine registreringer på serveren. Kræver udtrykkeligt samtykke og spørger igen ved skift.

privacy-confirm-mode-switch-title = Vil du skifte privatlivstilstand?
privacy-confirm-mode-switch-leaving-pseudonymous = Dette beder serveren om at slette alle hændelser, der er registreret under dit installations-id, fjerner den lokale installations-UUID, nulstiller din samtykkebeslutning og skifter privatlivstilstand. Vil du fortsætte?
privacy-confirm-mode-switch-leaving-anonymous = Dette nulstiller din samtykkebeslutning og skifter privatlivstilstand. Du bliver spurgt igen, før der indsamles nye data. Vil du fortsætte?
privacy-confirm-erase-title = Vil du slette dine data?
privacy-confirm-erase-text = Dette sender en anmodning om sletning af hver hændelse, der er registreret under dit installations-id, fjerner alt, der stadig ligger i den lokale buffer, og trækker samtykket tilbage, så der ikke indsamles flere data. Handlingen kan ikke fortrydes.
privacy-confirm-withdraw-title = Vil du trække samtykket tilbage?
privacy-confirm-withdraw-text = Der indsamles ikke flere analysehændelser fra dette program. Allerede registrerede data på serveren bevares — brug »Slet mine data«, før du trækker samtykket tilbage, hvis de også skal slettes.

privacy-fetch-success-title = Dine data på serveren
privacy-fetch-success-text = Hentede hændelser for denne installation: { $count }.
privacy-fetch-saved-to = Gemt i: { $path }
privacy-fetch-write-error = Filen { $path } kunne ikke skrives: { $error }
privacy-fetch-error-title = Dine data kunne ikke hentes

privacy-inspect-title = Undersøg sendte data (hændelser i buffer: { $count })
privacy-inspect-empty = Der er endnu ikke sendt nogen hændelser i denne session. Prøv at bruge programmet — klik, menuer og genveje går alle gennem dette.
privacy-inspect-summary = Viser de seneste hændelser, nyeste først (antal: { $count }).

# ThemeSwitcher-widget. Se crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Tema
theme-switcher-light = Lys
theme-switcher-dark = Mørk
theme-switcher-system = System

# FontPicker-widget. Se crates/teksilo-widgets/src/font_picker.rs.
font-picker-label = Skrifttype
font-picker-placeholder = Vælg en skrifttype…

# Notifikation om mislykket skrivning af indstillinger. Se en-US.ftl for
# den fulde kontekst (udløses af ToastRegistry::show_settings_write_failed
# via teksilo::install_toast).
settings-write-failed-toast-title = Indstillingerne kunne ikke gemmes
settings-write-failed-toast-body = { $file } kunne ikke gemmes efter { $attempts } forsøg; antal kasserede ændringer i køen: { $dropped }. { $message }

# Reserve-vinduesmenu, der åbnes ved højreklik på en tilpasset TitleBar,
# hvor styresystemet ikke selv leverer en (X11). Se en-US.ftl for den fulde
# kontekst og crates/teksilo-widgets/src/title_bar/window_menu.rs.
window-menu-restore = Gendan
window-menu-maximize = Maksimer
window-menu-minimize = Minimer
window-menu-close = Luk

# Udfoldning af notifikationens brødtekst. Se en-US.ftl for den fulde
# kontekst og crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Vis mere
toast-show-less = Vis mindre
toast-copy-body = Kopiér
toast-body-copied = Kopieret

# Kommandopalet. Se en-US.ftl for den fulde kontekst og
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Skriv en kommando
command-palette-empty = Ingen matchende kommando
command-palette-category = { $category }:
command-palette-title = Kommandopalet
command-palette-result-count =
    { $count ->
        [0] Ingen matchende kommando
        [one] 1 kommando
       *[other] { $count } kommandoer
    }

# Flisegitter. Se en-US.ftl for den fulde kontekst og
# crates/teksilo-widgets/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Intet element valgt
        [one] 1 element valgt
       *[other] { $count } elementer valgt
    }

grid-view-detail-name = Detaljer for element { $position }

list-view-row-actions-hint = Tryk på { $enter } for at redigere rækken. { $exit } vender tilbage til listen.

shortcut-settings-uncategorized = Generelt
shortcut-settings-search-placeholder = Søg efter kommandoer eller taster
shortcut-settings-search-label = Søg i tastaturgenveje
shortcut-settings-find-by-keys = Søg efter taster
shortcut-settings-find-hint = Tryk på de taster, du leder efter. { $escape } stopper.
shortcut-settings-modified-only = Kun ændrede
shortcut-settings-reset-all = Nulstil alle…
shortcut-settings-reset-all-prompt = Nulstil alle tastaturgenveje til standard?
shortcut-settings-reset-all-confirm = Nulstil alle
shortcut-settings-cancel = Annuller
shortcut-settings-reassign = Tildel igen
shortcut-settings-reset = Nulstil til standard
shortcut-settings-add-alternative = Tilføj en alternativ tastaturgenvej
shortcut-settings-not-set = Ikke angivet
shortcut-settings-recording = Tryk på taster…
shortcut-settings-recording-hint = Tryk på den nye tastaturgenvej. { $escape } annullerer, { $delete } fjerner den.
shortcut-settings-conflict = { $chord } bruges allerede af { $command }.
shortcut-settings-needs-modifier = { $chord } skal have en ændringstast: tilføj { $first } eller { $second }.
shortcut-settings-reserved = { $chord } er reserveret og kan ikke tildeles.
shortcut-settings-unusable = { $chord } kan ikke bruges som tastaturgenvej.
shortcut-settings-empty = Ingen tastaturgenveje at vise.
shortcut-settings-no-match = Ingen tastaturgenvej matcher “{ $query }”.
shortcut-settings-no-chord-match = Ingen tastaturgenvej bruger { $chord }.
shortcut-settings-none-modified = Ingen tastaturgenvej er blevet ændret.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: ingen tastaturgenvej
a11y-shortcut-settings-alternative = { $command }, alternativ: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: tilføj en alternativ tastaturgenvej
a11y-shortcut-settings-reset = Nulstil { $command } til standard
a11y-shortcut-settings-recording = Optager en tastaturgenvej til { $command }
a11y-shortcut-settings-modified = Ændret i forhold til standard.
a11y-shortcut-settings-removed-from = { $chord } fjernet fra { $command }.
a11y-shortcut-settings-reset-all-done = Alle tastaturgenveje er tilbage på standard.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] Ingen tastaturgenvej bruger { $chord }.
        [one] Én tastaturgenvej bruger { $chord }.
       *[other] { $count } tastaturgenveje bruger { $chord }.
    }

# DockingLayout side regions (crates/teksilo-widgets/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Venstre panel
dock-side-right = Højre panel
dock-side-top = Øverste panel
dock-side-bottom = Nederste panel
dock-centre = Hovedområde
dock-rail-left = Venstre aktivitetslinje
dock-rail-right = Højre aktivitetslinje
dock-rail-top = Øverste aktivitetslinje
dock-rail-bottom = Nederste aktivitetslinje
dock-rail-actions-left =
    { $placement ->
        [start] Venstre aktivitetslinje: handlinger (øverst)
        [pinned] Venstre aktivitetslinje: handlinger (nederst)
       *[end] Venstre aktivitetslinje: handlinger
    }
dock-rail-actions-right =
    { $placement ->
        [start] Højre aktivitetslinje: handlinger (øverst)
        [pinned] Højre aktivitetslinje: handlinger (nederst)
       *[end] Højre aktivitetslinje: handlinger
    }
dock-rail-actions-top =
    { $placement ->
        [start] Øverste aktivitetslinje: handlinger (øverst)
        [pinned] Øverste aktivitetslinje: handlinger (nederst)
       *[end] Øverste aktivitetslinje: handlinger
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Nederste aktivitetslinje: handlinger (øverst)
        [pinned] Nederste aktivitetslinje: handlinger (nederst)
       *[end] Nederste aktivitetslinje: handlinger
    }
dock-rail-named = Aktivitetslinjen “{ $label }”
dock-rail-actions-named =
    { $placement ->
        [start] Aktivitetslinjen “{ $label }”: handlinger (øverst)
        [pinned] Aktivitetslinjen “{ $label }”: handlinger (nederst)
       *[end] Aktivitetslinjen “{ $label }”: handlinger
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Venstre
dock-move-right = Højre
dock-move-top = Øverst
dock-move-bottom = Nederst
dock-actions-name = Handlinger: { $title }
dock-more-actions-name = Flere handlinger: { $title }
dock-hide-activity = Skjul “{ $name }”
dock-move-to = Flyt til
dock-move-to-new-activity = Flyt til ny aktivitet
dock-move-to-side = Flyt til side
dock-activity-bar-size = Aktivitetslinjens størrelse
dock-tab-size = Fanernes størrelse
dock-size-default = Standard
dock-size-compact = Kompakt
dock-size-icon-label = Ikon og etiket
dock-display-text = Tekst
dock-display-icon = Ikon
dock-display-icon-text = Ikon og tekst
dock-fallback-title = Panel
dock-hidden-activities = Skjulte aktiviteter
dock-drop-here = Slip et panel her
dock-missing-content = (indhold mangler)
dock-more-panels = Andre paneler
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Rul fanerne til venstre
tab-bar-scroll-right = Rul fanerne til højre
tab-bar-scroll-up = Rul fanerne op
tab-bar-scroll-down = Rul fanerne ned
tab-bar-show-all = Vis alle faner
# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Søjlediagram, { $series ->
        [one] { $series } serie
       *[other] { $series } serier
    }, { $categories ->
        [one] { $categories } kategori
       *[other] { $categories } kategorier
    }
chart-line-summary =
    Kurvediagram, { $series ->
        [one] { $series } serie
       *[other] { $series } serier
    }
chart-pie-summary =
    Cirkeldiagram, { $slices ->
        [one] { $slices } sektor
       *[other] { $slices } sektorer
    }
chart-legend-name = Diagramforklaring

data-view-move-submenu = Flyt
data-view-move-up = Flyt op
data-view-move-down = Flyt ned
data-view-move-to-top = Flyt øverst
data-view-move-to-bottom = Flyt nederst
data-view-move-left = Flyt til venstre
data-view-move-right = Flyt til højre
data-view-move-to-start = Flyt til starten
data-view-move-to-end = Flyt til slutningen
data-view-move-into-previous = Flyt ind i forrige
data-view-move-out-one-level = Flyt ét niveau ud
a11y-data-view-moved-to-position = { $name } flyttet til plads { $position } af { $count }
a11y-data-view-moved-to-position-unnamed = Flyttet til plads { $position } af { $count }
a11y-data-view-moved-to-level = { $name } flyttet til niveau { $level }
a11y-data-view-moved-to-level-unnamed = Flyttet til niveau { $level }

table-header-filter-trigger = Filtrer { $column }
