# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-kehyksen käyttöliittymätekstit — suomenkielinen käännös.
#
# Vain ajonaikainen: sovellukset, jotka rekisteröivät tämän kielialueen
# kutsulla `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`,
# saavat nämä käännökset en-US-tiedoston rinnalle. Avaimet, joita fi-FI:stä
# puuttuu, haetaan varalta en-US-lähdetiedostosta `I18nManager::resolve_widget`-
# funktion varamekanismilla (sovelluksen ohitus aktiivisena → kehys aktiivisena
# → sovelluksen ohitus lähdekielellä → kehys lähdekielellä → avaimen nimi).
# Kyseessä on teksilo-i18n:n oma varamekanismi, ei `fluent-bundle`-kirjaston
# avainkohtainen vara — jokainen `FluentBundle` rakennetaan yhdellä
# kielialueella, ja monikielinen haku hoidetaan `I18nManager`-kerroksessa.

a11y-snackbar-name = Ilmoitus
a11y-language-switcher-name = Kieli
a11y-stepper-indicator-strip-name = Vaiheet
a11y-stepper-step-announcement = Vaihe { $n }, yhteensä { $total }, { $title }
a11y-stepper-content-name = Vaiheen sisältö
notifications-title = Ilmoitukset
notifications-empty = Ei ilmoituksia
notifications-mark-all-read = Merkitse kaikki luetuiksi
notifications-clear = Tyhjennä kaikki
notifications-filter-placeholder = Hae ilmoituksia
notifications-bucket-today = Tänään
notifications-bucket-yesterday = Eilen
notifications-bucket-this-week = Tällä viikolla
notifications-bucket-earlier = Aiemmin
notifications-archive-replay-disabled = (ei enää käytettävissä)
a11y-shortcut-settings-name = Pikanäppäinasetukset

# MessageBox — vakiopainikkeet ja lisätietojen näyttäminen.
messagebox-btn-close = Sulje
messagebox-btn-yes = Kyllä
messagebox-btn-no = Ei
messagebox-btn-yes-to-all = Kyllä kaikkiin
messagebox-btn-no-to-all = Ei kaikkiin
messagebox-btn-save = Tallenna
messagebox-btn-save-all = Tallenna kaikki
messagebox-btn-discard = Hylkää
messagebox-btn-apply = Käytä
messagebox-btn-reset = Palauta
messagebox-btn-restore-defaults = Palauta oletusasetukset
messagebox-btn-abort = Keskeytä
messagebox-btn-retry = Yritä uudelleen
messagebox-btn-ignore = Ohita
messagebox-btn-open = Avaa
messagebox-btn-help = Ohje
messagebox-show-details = Näytä tiedot

# PrivacySettings-osa. Katso crates/teksilo-widgets/src/privacy_settings.rs.
# Tietosuoja-asetuksen 13 artiklan mukainen informointi + toimintopainikkeet.
# Parametrilliset avaimet käyttävät Fluentin { $nimi }-syntaksia.
privacy-not-configured = Telemetriaa ei ole määritetty tälle sovellukselle.
privacy-a11y-group-name = Tietosuoja- ja telemetria-asetukset
privacy-heading = Tietosuoja ja telemetria
privacy-notice-controller = Tietoja käsittelee { $processor }; tekninen käsittelijä on { $adapter } (päätepiste: { $endpoint }).
privacy-notice-purposes = Käsittelyn tarkoitukset: sovelluksen kehittäminen — mitä toimintoja käytetään, mihin virheet keskittyvät ja millä alustoilla sovellusta suoritetaan. Ei asiakirjojen sisältöä, ei leikepöytää, ei näppäinpainalluksia, ei näyttökuvia.
privacy-notice-lawful-anonymous = Käsittelyn oikeusperuste: oikeutettu etumme tuotteen kehittämisessä (yleinen tietosuoja-asetus, 6 artiklan 1 kohdan f alakohta; CNIL:n kävijämittausta koskeva poikkeus).
privacy-notice-lawful-pseudonymous = Käsittelyn oikeusperuste: nimenomainen suostumuksesi (yleinen tietosuoja-asetus, 6 artiklan 1 kohdan a alakohta).
privacy-notice-retention = Säilytysaika: palvelimella olevia tietoja säilytetään enintään { $days } päivän ajan.
privacy-notice-withdrawal-right = Oikeus peruuttaa suostumus: voit poistaa alla olevat valinnat käytöstä milloin tahansa, lopettaa kaiken keräämisen valitsemalla ”Peruuta suostumus” tai pseudonyymitilassa poistaa tiedot palvelimelta valitsemalla ”Poista tietoni”.
privacy-notice-policy-link = Koko tietosuojaseloste: { $url }

privacy-scope-section-heading = Mitä sovellus saa jakaa?
privacy-scope-anonymous-metrics-label = Anonyymit käyttötiedot
privacy-scope-anonymous-metrics-description = Tiedot siitä, kuinka usein painikkeita, valikkokomentoja ja pikanäppäimiä käytetään, sekä sovelluksen versio ja käyttöjärjestelmä.
privacy-scope-crash-reports-label = Kaatumisraportit
privacy-scope-crash-reports-description = Kutsupinot ja prosessin metatiedot sovelluksen kaatuessa. Ei asiakirjojen sisältöä, ei tiedostopolkuja.
privacy-scope-feature-flags-label = Ominaisuusliput
privacy-scope-feature-flags-description = Sallii sovelluksen vastaanottaa ominaisuuslippujen päivityksiä (esimerkiksi uusien työkalujen vaiheittainen käyttöönotto).

privacy-btn-reject-all = Hylkää kaikki
privacy-btn-accept-all = Hyväksy kaikki
privacy-btn-erase = Poista tietoni
privacy-btn-erase-tooltip = Pyytää palvelinta poistamaan kaikki tälle asennukselle tallennetut tapahtumat ja peruuttaa sitten suostumuksen paikallisesti.
privacy-btn-fetch = Hae tietoni
privacy-btn-fetch-tooltip = Hakee kaikki tapahtumat, jotka palvelin on tallentanut asennustunnuksellasi. Voit tallentaa tuloksen JSON-muodossa.
privacy-btn-withdraw = Peruuta suostumus
privacy-btn-withdraw-tooltip = Lopettaa uusien tietojen keräämisen. Palvelimelle jo tallennetut tiedot säilytetään — valitse ensin ”Poista tietoni”, jos haluat poistaa myös ne.
privacy-btn-switch-to-anonymous = Vaihda anonyymitilaan
privacy-btn-switch-to-pseudonymous = Vaihda pseudonyymitilaan

privacy-identity-heading = Tietosi palvelimella
privacy-identity-install-id = Asennustunnus: { $id }
privacy-identity-retention = Palvelin säilyttää tietosi enintään { $days } päivän ajan.

privacy-mode-heading = Tietosuojatila
privacy-mode-current-anonymous = Nykyinen: anonyymi (ei asennustunnusta)
privacy-mode-current-pseudonymous = Nykyinen: pseudonyymi (asennustunnus käytössä)
privacy-mode-blurb-anonymous = Anonyymitila ei lähetä laitekohtaista tunnistetta. Vaihtaminen poistaa palvelimella olevat tietosi ja hävittää paikallisen asennus-UUID:n — tätä ei voi kumota.
privacy-mode-blurb-pseudonymous = Pseudonyymitila luo satunnaisen asennus-UUID:n. Voit hakea tai poistaa tietosi palvelimelta. Edellyttää nimenomaista suostumusta ja kysyy sen uudelleen tilaa vaihdettaessa.

privacy-confirm-mode-switch-title = Vaihdetaanko tietosuojatilaa?
privacy-confirm-mode-switch-leaving-pseudonymous = Tämä pyytää palvelinta poistamaan kaikki asennustunnuksellasi tallennetut tapahtumat, hävittää paikallisen asennus-UUID:n, palauttaa suostumusvalintasi alkutilaan ja vaihtaa tietosuojatilan. Haluatko jatkaa?
privacy-confirm-mode-switch-leaving-anonymous = Tämä palauttaa suostumusvalintasi alkutilaan ja vaihtaa tietosuojatilan. Sinulta kysytään uudelleen ennen kuin uusia tietoja kerätään. Jatketaanko?
privacy-confirm-erase-title = Poistetaanko tietosi?
privacy-confirm-erase-text = Tämä lähettää poistopyynnön kaikista asennustunnuksellasi tallennetuista tapahtumista, hävittää paikallisesti vielä puskurissa olevat tiedot ja peruuttaa suostumuksen, jottei uusia tietoja enää kerätä. Toimintoa ei voi kumota.
privacy-confirm-withdraw-title = Peruutetaanko suostumus?
privacy-confirm-withdraw-text = Tästä sovelluksesta ei enää kerätä analytiikkatapahtumia. Palvelimelle jo tallennetut tiedot säilytetään — valitse ”Poista tietoni” ennen suostumuksen peruuttamista, jos haluat poistaa myös ne.

privacy-fetch-success-title = Tietosi palvelimella
privacy-fetch-success-text = Tälle asennukselle haettiin tapahtumia: { $count }.
privacy-fetch-saved-to = Tallennettu sijaintiin: { $path }
privacy-fetch-write-error = Tiedostoa { $path } ei voitu kirjoittaa: { $error }
privacy-fetch-error-title = Tietojasi ei voitu hakea

privacy-inspect-title = Tarkastele lähetettyjä tietoja (tapahtumia puskurissa: { $count })
privacy-inspect-empty = Tässä istunnossa ei ole vielä lähetetty yhtään tapahtumaa. Kokeile käyttää sovellusta — napsautukset, valikot ja pikanäppäimet kulkevat kaikki tämän kautta.
privacy-inspect-summary = Näytetään viimeisimmät tapahtumat ({ $count } kpl), uusin ensin.

# ThemeSwitcher-osa. Katso crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Teema
theme-switcher-light = Vaalea
theme-switcher-dark = Tumma
theme-switcher-system = Järjestelmä

# Asetusten tallennusvirheen ilmoitus. Katso en-US.ftl koko konteksti
# (laukaisee ToastRegistry::show_settings_write_failed teksilo::install_toast
# -koukun kautta).
settings-write-failed-toast-title = Asetuksia ei voitu tallentaa
settings-write-failed-toast-body = Kohteen { $file } tallennus epäonnistui { $attempts } yrityksen jälkeen; jonossa olleita muutoksia hylättiin: { $dropped }. { $message }

# Ilmoituksen tekstin laajennus. Katso en-US.ftl koko konteksti ja
# crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Näytä lisää
toast-show-less = Näytä vähemmän
toast-copy-body = Kopioi
toast-body-copied = Kopioitu

# Komentopaletti. Katso en-US.ftl koko konteksti ja
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Kirjoita komento
command-palette-empty = Ei vastaavia komentoja
command-palette-category = { $category }:
command-palette-title = Komentopaletti
command-palette-result-count =
    { $count ->
        [0] Ei vastaavia komentoja
        [one] 1 komento
       *[other] { $count } komentoa
    }

shortcut-settings-uncategorized = Yleiset
shortcut-settings-search-placeholder = Hae komentoja tai näppäimiä
shortcut-settings-search-label = Hae pikanäppäimiä
shortcut-settings-find-by-keys = Hae näppäimillä
shortcut-settings-find-hint = Paina etsittäviä näppäimiä. { $escape } lopettaa.
shortcut-settings-modified-only = Vain muutetut
shortcut-settings-reset-all = Palauta kaikki…
shortcut-settings-reset-all-prompt = Palautetaanko kaikki pikanäppäimet oletuksiin?
shortcut-settings-reset-all-confirm = Palauta kaikki
shortcut-settings-cancel = Peruuta
shortcut-settings-reassign = Määritä uudelleen
shortcut-settings-reset = Palauta oletus
shortcut-settings-add-alternative = Lisää vaihtoehtoinen pikanäppäin
shortcut-settings-not-set = Ei asetettu
shortcut-settings-recording = Paina näppäimiä…
shortcut-settings-recording-hint = Paina uutta pikanäppäintä. { $escape } peruuttaa, { $delete } poistaa sen.
shortcut-settings-conflict = { $chord } on jo komennon { $command } käytössä.
shortcut-settings-needs-modifier = { $chord } tarvitsee muokkausnäppäimen: lisää { $first } tai { $second }.
shortcut-settings-reserved = { $chord } on varattu, eikä sitä voi määrittää.
shortcut-settings-unusable = { $chord } ei kelpaa pikanäppäimeksi.
shortcut-settings-empty = Ei näytettäviä pikanäppäimiä.
shortcut-settings-no-match = Mikään pikanäppäin ei vastaa hakua ”{ $query }”.
shortcut-settings-no-chord-match = Mikään pikanäppäin ei käytä yhdistelmää { $chord }.
shortcut-settings-none-modified = Pikanäppäimiä ei ole muutettu.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: ei pikanäppäintä
a11y-shortcut-settings-alternative = { $command }, vaihtoehto: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: lisää vaihtoehtoinen pikanäppäin
a11y-shortcut-settings-reset = Palauta komennon { $command } oletus
a11y-shortcut-settings-recording = Tallennetaan pikanäppäintä komennolle { $command }
a11y-shortcut-settings-modified = Muutettu oletuksesta.
a11y-shortcut-settings-removed-from = { $chord } poistettu komennolta { $command }.
a11y-shortcut-settings-reset-all-done = Kaikki pikanäppäimet on palautettu oletuksiin.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] Mikään pikanäppäin ei käytä yhdistelmää { $chord }.
        [one] Yksi pikanäppäin käyttää yhdistelmää { $chord }.
       *[other] { $count } pikanäppäintä käyttää yhdistelmää { $chord }.
    }

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Pylväskaavio, { $series ->
        [one] { $series } sarja
       *[other] { $series } sarjaa
    }, { $categories ->
        [one] { $categories } luokka
       *[other] { $categories } luokkaa
    }
chart-line-summary =
    Viivakaavio, { $series ->
        [one] { $series } sarja
       *[other] { $series } sarjaa
    }
chart-pie-summary =
    Ympyräkaavio, { $slices ->
        [one] { $slices } sektori
       *[other] { $slices } sektoria
    }
chart-legend-name = Kaavion selite

