# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Frameworkteksten van teksilo-widgets — Nederlandse vertaling.
#
# Alleen tijdens runtime: toepassingen die deze locale registreren via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# krijgen deze vertalingen naast en-US. Sleutels die in nl-NL ontbreken
# vallen terug op de bron en-US via de handmatige terugvalketen van
# `I18nManager::resolve_widget` (app-override actief → framework actief →
# app-override bron → framework bron → sleutelplaatshouder). Dit is de
# eigen terugval van teksilo-i18n, niet de ingebouwde terugval per sleutel
# van `fluent-bundle` — elke `FluentBundle` wordt met één enkele locale in
# zijn keten opgebouwd, en het opzoeken over meerdere locales gebeurt op
# het niveau van `I18nManager`.

a11y-snackbar-name = Melding
a11y-language-switcher-name = Taal
a11y-stepper-indicator-strip-name = Stappen
a11y-stepper-step-announcement = Stap { $n } van { $total }, { $title }
a11y-stepper-content-name = Inhoud van de stap
notifications-title = Meldingen
notifications-empty = Geen meldingen
notifications-mark-all-read = Alles als gelezen markeren
notifications-clear = Alles wissen
notifications-filter-placeholder = Meldingen zoeken
notifications-bucket-today = Vandaag
notifications-bucket-yesterday = Gisteren
notifications-bucket-this-week = Deze week
notifications-bucket-earlier = Eerder
notifications-archive-replay-disabled = (niet meer beschikbaar)
a11y-shortcut-settings-name = Sneltoetsinstellingen

# MessageBox — standaardknoppen en het tonen van details.
messagebox-btn-close = Sluiten
messagebox-btn-yes = Ja
messagebox-btn-no = Nee
messagebox-btn-yes-to-all = Ja op alles
messagebox-btn-no-to-all = Nee op alles
messagebox-btn-save = Opslaan
messagebox-btn-save-all = Alles opslaan
messagebox-btn-discard = Wijzigingen negeren
messagebox-btn-apply = Toepassen
messagebox-btn-reset = Herstellen
messagebox-btn-restore-defaults = Standaardwaarden herstellen
messagebox-btn-abort = Afbreken
messagebox-btn-retry = Opnieuw proberen
messagebox-btn-ignore = Negeren
messagebox-btn-open = Openen
messagebox-btn-help = Help
messagebox-show-details = Details tonen

# Widget PrivacySettings. Zie crates/teksilo-widgets/src/privacy_settings.rs.
# Informatieverstrekking volgens AVG art. 13 + actieknoppen. Sleutels met
# parameters gebruiken de Fluent-syntaxis { $naam }.
privacy-not-configured = Telemetrie is niet geconfigureerd voor deze toepassing.
privacy-a11y-group-name = Instellingen voor privacy en telemetrie
privacy-heading = Privacy en telemetrie
privacy-notice-controller = De gegevens worden verwerkt door { $processor }; de technische verwerker is { $adapter } (eindpunt: { $endpoint }).
privacy-notice-purposes = Doeleinden: verbetering van de toepassing — welke functies worden gebruikt, waar fouten zich opstapelen, op welke platformen we draaien. Geen documentinhoud, geen klembord, geen toetsaanslagen, geen schermafbeeldingen.
privacy-notice-lawful-anonymous = Rechtsgrond: ons gerechtvaardigd belang bij productverbetering (AVG art. 6, lid 1, onder f; CNIL-vrijstelling voor publieksmeting).
privacy-notice-lawful-pseudonymous = Rechtsgrond: uw uitdrukkelijke toestemming (AVG art. 6, lid 1, onder a).
privacy-notice-retention =
    Bewaartermijn: gegevens op de server worden maximaal { $days ->
        [one] { $days } dag
       *[other] { $days } dagen
    } bewaard.
privacy-notice-withdrawal-right = Recht op intrekking: u kunt de onderstaande schakelaars op elk moment uitzetten, op "Toestemming intrekken" klikken om alle verzameling te stoppen, of in de pseudonieme modus op "Mijn gegevens wissen" klikken om de records van de server te laten verwijderen.
privacy-notice-policy-link = Volledig privacybeleid: { $url }

privacy-scope-section-heading = Wat mag de toepassing delen?
privacy-scope-anonymous-metrics-label = Anonieme gebruiksstatistieken
privacy-scope-anonymous-metrics-description = Hoe vaak knoppen, menu-items en sneltoetsen worden gebruikt, plus de versie van de toepassing en het besturingssysteem.
privacy-scope-crash-reports-label = Crashrapporten
privacy-scope-crash-reports-description = Stacktraces en procesmetagegevens wanneer de toepassing vastloopt. Geen documentinhoud, geen bestandspaden.
privacy-scope-feature-flags-label = Functievlaggen
privacy-scope-feature-flags-description = Stelt de toepassing in staat updates van functievlaggen te ontvangen (bijvoorbeeld de geleidelijke uitrol van nieuwe hulpmiddelen).

privacy-btn-reject-all = Alles weigeren
privacy-btn-accept-all = Alles accepteren
privacy-btn-erase = Mijn gegevens wissen
privacy-btn-erase-tooltip = Vraagt de server om elke gebeurtenis die voor deze installatie is vastgelegd te wissen en trekt daarna lokaal de toestemming in.
privacy-btn-fetch = Mijn gegevens opvragen
privacy-btn-fetch-tooltip = Haalt elke gebeurtenis op die de server onder uw installatie-ID heeft vastgelegd. U kunt het resultaat als JSON opslaan.
privacy-btn-withdraw = Toestemming intrekken
privacy-btn-withdraw-tooltip = Stopt het verzamelen van nieuwe gegevens. Reeds vastgelegde gegevens op de server blijven bewaard — gebruik eerst "Mijn gegevens wissen" als u die wilt laten verwijderen.
privacy-btn-switch-to-anonymous = Overschakelen naar de anonieme modus
privacy-btn-switch-to-pseudonymous = Overschakelen naar de pseudonieme modus

privacy-identity-heading = Uw gegevens op de server
privacy-identity-install-id = Installatie-ID: { $id }
privacy-identity-retention =
    De server bewaart uw records maximaal { $days ->
        [one] { $days } dag
       *[other] { $days } dagen
    }.

privacy-mode-heading = Privacymodus
privacy-mode-current-anonymous = Nu: anoniem (geen installatie-ID)
privacy-mode-current-pseudonymous = Nu: pseudoniem (installatie-ID aanwezig)
privacy-mode-blurb-anonymous = De anonieme modus verzendt geen identificatie per apparaat. Overschakelen wist uw bestaande records op de server en verwijdert de lokale installatie-UUID — dit kan niet ongedaan worden gemaakt.
privacy-mode-blurb-pseudonymous = De pseudonieme modus genereert een willekeurige installatie-UUID. U kunt uw records op de server dan opvragen of wissen. Vereist uitdrukkelijke toestemming en vraagt bij het overschakelen opnieuw om uw keuze.

privacy-confirm-mode-switch-title = Privacymodus wijzigen?
privacy-confirm-mode-switch-leaving-pseudonymous = Hiermee wordt de server gevraagd elke gebeurtenis die onder uw installatie-ID is vastgelegd te wissen, wordt de lokale installatie-UUID verwijderd, wordt uw toestemmingskeuze opnieuw ingesteld en wordt de privacymodus gewijzigd. Wilt u doorgaan?
privacy-confirm-mode-switch-leaving-anonymous = Hiermee wordt uw toestemmingskeuze opnieuw ingesteld en wordt de privacymodus gewijzigd. U wordt opnieuw om toestemming gevraagd voordat er nieuwe gegevens worden verzameld. Doorgaan?
privacy-confirm-erase-title = Uw gegevens wissen?
privacy-confirm-erase-text = Hiermee wordt een verwijderingsverzoek verstuurd voor elke gebeurtenis die onder uw installatie-ID is vastgelegd, wordt alles wat lokaal nog in de buffer staat verwijderd en wordt de toestemming ingetrokken zodat er geen gegevens meer worden verzameld. Deze actie kan niet ongedaan worden gemaakt.
privacy-confirm-withdraw-title = Toestemming intrekken?
privacy-confirm-withdraw-text = Er worden vanuit deze toepassing geen analysegebeurtenissen meer verzameld. Reeds vastgelegde gegevens op de server blijven bewaard — gebruik "Mijn gegevens wissen" voordat u de toestemming intrekt als u die ook wilt laten verwijderen.

privacy-fetch-success-title = Uw gegevens op de server
privacy-fetch-success-text = Aantal opgehaalde gebeurtenissen voor deze installatie: { $count }.
privacy-fetch-saved-to = Opgeslagen in: { $path }
privacy-fetch-write-error = Kan bestand { $path } niet schrijven: { $error }
privacy-fetch-error-title = Kan uw gegevens niet ophalen

privacy-inspect-title = Verzonden gegevens inspecteren (aantal gebufferde gebeurtenissen: { $count })
privacy-inspect-empty = Er zijn in deze sessie nog geen gebeurtenissen verzonden. Werk even met de toepassing — klikken, menu's en sneltoetsen komen hier allemaal langs.
privacy-inspect-summary = Weergave van de laatste gebeurtenissen (aantal: { $count }), nieuwste eerst.

# Widget ThemeSwitcher. Zie crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Thema
theme-switcher-light = Licht
theme-switcher-dark = Donker
theme-switcher-system = Systeem

# Melding bij een mislukte schrijfactie van de instellingen. Zie en-US.ftl
# voor de volledige context (uitgestuurd door
# ToastRegistry::show_settings_write_failed via teksilo::install_toast).
settings-write-failed-toast-title = Kan de instellingen niet opslaan
settings-write-failed-toast-body = Opslaan van { $file } is na { $attempts } pogingen mislukt; aantal genegeerde wijzigingen in de wachtrij: { $dropped }. { $message }

# Uitklappen van de tekst van een melding. Zie en-US.ftl voor de volledige
# context en crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Meer tonen
toast-show-less = Minder tonen
toast-copy-body = Kopiëren
toast-body-copied = Gekopieerd

# Opdrachtenpalet. Zie en-US.ftl voor de volledige context en
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Typ een opdracht
command-palette-empty = Geen overeenkomende opdracht
command-palette-category = { $category }:
command-palette-title = Opdrachtenpalet
command-palette-result-count =
    { $count ->
        [0] Geen overeenkomende opdracht
        [one] 1 opdracht
       *[other] { $count } opdrachten
    }

shortcut-settings-uncategorized = Algemeen
shortcut-settings-search-placeholder = Opdrachten of toetsen zoeken
shortcut-settings-search-label = Sneltoetsen zoeken
shortcut-settings-find-by-keys = Zoeken op toetsen
shortcut-settings-find-hint = Druk op de toetsen die je zoekt. { $escape } stopt.
shortcut-settings-modified-only = Alleen gewijzigd
shortcut-settings-reset-all = Alles herstellen…
shortcut-settings-reset-all-prompt = Alle sneltoetsen terugzetten naar de standaard?
shortcut-settings-reset-all-confirm = Alles herstellen
shortcut-settings-cancel = Annuleren
shortcut-settings-reassign = Opnieuw toewijzen
shortcut-settings-reset = Standaard herstellen
shortcut-settings-add-alternative = Alternatieve sneltoets toevoegen
shortcut-settings-not-set = Niet ingesteld
shortcut-settings-recording = Druk op toetsen…
shortcut-settings-recording-hint = Druk op de nieuwe sneltoets. { $escape } annuleert, { $delete } verwijdert hem.
shortcut-settings-conflict = { $chord } wordt al gebruikt door { $command }.
shortcut-settings-needs-modifier = { $chord } heeft een modificatietoets nodig: voeg { $first } of { $second } toe.
shortcut-settings-reserved = { $chord } is gereserveerd en kan niet worden toegewezen.
shortcut-settings-unusable = { $chord } kan niet als sneltoets worden gebruikt.
shortcut-settings-empty = Geen sneltoetsen om te tonen.
shortcut-settings-no-match = Geen sneltoets komt overeen met ‘{ $query }’.
shortcut-settings-no-chord-match = Geen sneltoets gebruikt { $chord }.
shortcut-settings-none-modified = Er is geen sneltoets gewijzigd.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: geen sneltoets
a11y-shortcut-settings-alternative = { $command }, alternatief: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: alternatieve sneltoets toevoegen
a11y-shortcut-settings-reset = { $command } terugzetten naar de standaard
a11y-shortcut-settings-recording = Sneltoets opnemen voor { $command }
a11y-shortcut-settings-modified = Gewijzigd ten opzichte van de standaard.
a11y-shortcut-settings-removed-from = { $chord } verwijderd van { $command }.
a11y-shortcut-settings-reset-all-done = Alle sneltoetsen staan weer op de standaard.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] Geen sneltoets gebruikt { $chord }.
        [one] Eén sneltoets gebruikt { $chord }.
       *[other] { $count } sneltoetsen gebruiken { $chord }.
    }

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Staafdiagram, { $series ->
        [one] { $series } reeks
       *[other] { $series } reeksen
    }, { $categories ->
        [one] { $categories } categorie
       *[other] { $categories } categorieën
    }
chart-line-summary =
    Lijndiagram, { $series ->
        [one] { $series } reeks
       *[other] { $series } reeksen
    }
chart-pie-summary =
    Cirkeldiagram, { $slices ->
        [one] { $slices } segment
       *[other] { $slices } segmenten
    }
chart-legend-name = Legenda van de grafiek

