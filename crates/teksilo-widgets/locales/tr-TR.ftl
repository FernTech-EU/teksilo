# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets çerçeve metinleri — Türkçe çeviri.
#
# Yalnızca çalışma zamanında geçerlidir: bu yerel ayarı
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# ile kaydeden uygulamalar bu çevirileri en-US ile birlikte alır.
# tr-TR'de bulunmayan anahtarlar, `I18nManager::resolve_widget`in elle
# kurulmuş yedekleme zinciri üzerinden en-US kaynağına döner (uygulama
# geçersiz kılması etkin → çerçeve etkin → uygulama geçersiz kılma
# kaynağı → çerçeve kaynağı → anahtar yer tutucusu). Bu, teksilo-i18n'in
# kendi yedeklemesidir; `fluent-bundle`in anahtar başına yerleşik
# yedeklemesi değildir — her `FluentBundle` zincirinde tek bir yerel ayarla
# oluşturulur ve çok yerel ayarlı arama `I18nManager` katmanında yapılır.

a11y-snackbar-name = Bildirim
a11y-language-switcher-name = Dil
a11y-stepper-indicator-strip-name = Adımlar
a11y-stepper-step-announcement = Adım { $n }, toplam { $total }, { $title }
a11y-stepper-content-name = Adım içeriği
notifications-title = Bildirimler
notifications-empty = Bildirim yok
notifications-mark-all-read = Tümünü okundu olarak işaretle
notifications-clear = Tümünü temizle
notifications-filter-placeholder = Bildirimlerde ara
notifications-bucket-today = Bugün
notifications-bucket-yesterday = Dün
notifications-bucket-this-week = Bu hafta
notifications-bucket-earlier = Daha eski
notifications-archive-replay-disabled = (artık kullanılamıyor)
a11y-shortcut-settings-name = Kısayol ayarları

# MessageBox — standart düğmeler ve ayrıntı açma.
messagebox-btn-close = Kapat
messagebox-btn-yes = Evet
messagebox-btn-no = Hayır
messagebox-btn-yes-to-all = Tümüne Evet
messagebox-btn-no-to-all = Tümüne Hayır
messagebox-btn-save = Kaydet
messagebox-btn-save-all = Tümünü Kaydet
messagebox-btn-discard = Gözden Çıkar
messagebox-btn-apply = Uygula
messagebox-btn-reset = Sıfırla
messagebox-btn-restore-defaults = Varsayılanları Geri Yükle
messagebox-btn-abort = Durdur
messagebox-btn-retry = Yeniden Dene
messagebox-btn-ignore = Yoksay
messagebox-btn-open = Aç
messagebox-btn-help = Yardım
messagebox-show-details = Ayrıntıları göster

# PrivacySettings widget'ı. Bkz. crates/teksilo-widgets/src/privacy_settings.rs.
# KVKK/GDPR Md. 13 aydınlatma metni ve eylem düğmeleri. Parametreli
# anahtarlar Fluent { $ad } sözdizimini kullanır.
privacy-not-configured = Bu uygulama için telemetri yapılandırılmamış.
privacy-a11y-group-name = Gizlilik ve telemetri ayarları
privacy-heading = Gizlilik ve Telemetri
privacy-notice-controller = Veriler { $processor } tarafından işlenir; teknik veri işleyen ise { $adapter } (uç nokta: { $endpoint }).
privacy-notice-purposes = Amaçlar: uygulamayı geliştirmek — hangi özelliklerin kullanıldığı, hataların nerede yoğunlaştığı, hangi platformlarda çalıştığımız. Belge içeriği, pano, tuş vuruşu veya ekran görüntüsü toplanmaz.
privacy-notice-lawful-anonymous = Hukuki sebep: ürünü geliştirmeye yönelik meşru menfaatimiz (GDPR Md. 6(1)(f); CNIL'in kitle ölçümü muafiyeti).
privacy-notice-lawful-pseudonymous = Hukuki sebep: açık rızanız (GDPR Md. 6(1)(a)).
privacy-notice-retention = Saklama: sunucu tarafındaki veriler en fazla { $days } gün saklanır.
privacy-notice-withdrawal-right = Geri çekme hakkı: aşağıdaki anahtarları istediğiniz zaman kapatabilir, tüm toplamayı durdurmak için “Rızayı geri çek” düğmesine tıklayabilir ya da takma adlı modda kayıtları sunucudan silmek için “Verilerimi sil” düğmesini kullanabilirsiniz.
privacy-notice-policy-link = Gizlilik politikasının tamamı: { $url }

privacy-scope-section-heading = Uygulama neleri paylaşabilir?
privacy-scope-anonymous-metrics-label = Anonim kullanım ölçümleri
privacy-scope-anonymous-metrics-description = Hangi düğmelerin / menü ögelerinin / kısayolların kullanıldığının sayımı, ayrıca uygulama sürümü ve işletim sistemi.
privacy-scope-crash-reports-label = Çökme raporları
privacy-scope-crash-reports-description = Uygulama çöktüğünde yığın izleri ve süreç üstverileri. Belge içeriği yok, dosya yolu yok.
privacy-scope-feature-flags-label = Özellik bayrakları
privacy-scope-feature-flags-description = Uygulamanın özellik bayrağı güncellemelerini almasını sağlar (örneğin yeni araçların kademeli dağıtımı).

privacy-btn-reject-all = Tümünü reddet
privacy-btn-accept-all = Tümünü kabul et
privacy-btn-erase = Verilerimi sil
privacy-btn-erase-tooltip = Bu kurulum için kaydedilmiş tüm olayların silinmesini sunucudan ister, ardından rızayı yerel olarak geri çeker.
privacy-btn-fetch = Verilerimi getir
privacy-btn-fetch-tooltip = Sunucunun, kurulum kimliğiniz altında kaydettiği tüm olayları getirir. Sonucu JSON olarak kaydedebilirsiniz.
privacy-btn-withdraw = Rızayı geri çek
privacy-btn-withdraw-tooltip = Yeni veri toplamayı durdurur. Sunucuda kayıtlı veriler korunur — silinmesini istiyorsanız önce “Verilerimi sil” düğmesini kullanın.
privacy-btn-switch-to-anonymous = Anonim moda geç
privacy-btn-switch-to-pseudonymous = Takma adlı moda geç

privacy-identity-heading = Sunucudaki verileriniz
privacy-identity-install-id = Kurulum kimliği: { $id }
privacy-identity-retention = Sunucu, kayıtlarınızı en fazla { $days } gün saklar.

privacy-mode-heading = Gizlilik modu
privacy-mode-current-anonymous = Şu an: Anonim (kurulum kimliği yok)
privacy-mode-current-pseudonymous = Şu an: Takma adlı (kurulum kimliği var)
privacy-mode-blurb-anonymous = Anonim mod, cihaz başına hiçbir tanımlayıcı iletmez. Geçiş yapmak, sunucudaki mevcut kayıtlarınızı silecek ve yerel kurulum UUID'sini kaldıracaktır — bu işlem geri alınamaz.
privacy-mode-blurb-pseudonymous = Takma adlı mod, rastgele bir kurulum UUID'si üretir. Sunucudaki kayıtlarınızı getirebilir ya da silebilirsiniz. Açık rıza gerektirir ve geçişte yeniden sorulur.

privacy-confirm-mode-switch-title = Gizlilik modu değiştirilsin mi?
privacy-confirm-mode-switch-leaving-pseudonymous = Bu işlem, kurulum kimliğiniz altında kaydedilmiş tüm olayların silinmesini sunucudan isteyecek, yerel kurulum UUID'sini kaldıracak, rıza kararınızı sıfırlayacak ve gizlilik modunu değiştirecek. Devam etmek istiyor musunuz?
privacy-confirm-mode-switch-leaving-anonymous = Bu işlem, rıza kararınızı sıfırlayacak ve gizlilik modunu değiştirecek. Yeni veri toplanmadan önce size yeniden sorulacak. Devam edilsin mi?
privacy-confirm-erase-title = Verileriniz silinsin mi?
privacy-confirm-erase-text = Bu işlem, kurulum kimliğiniz altında kaydedilmiş her olay için silme isteği gönderir, yerelde ara bellekte bekleyen her şeyi atar ve başka veri toplanmaması için rızayı geri çeker. İşlem geri alınamaz.
privacy-confirm-withdraw-title = Rıza geri çekilsin mi?
privacy-confirm-withdraw-text = Bu uygulamadan başka analiz olayı toplanmayacak. Sunucuda kayıtlı veriler korunur — bunların da silinmesini istiyorsanız geri çekmeden önce “Verilerimi sil” düğmesini kullanın.

privacy-fetch-success-title = Sunucudaki verileriniz
privacy-fetch-success-text = Bu kurulum için { $count } olay getirildi.
privacy-fetch-saved-to = Şuraya kaydedildi: { $path }
privacy-fetch-write-error = { $path } dosyası yazılamadı: { $error }
privacy-fetch-error-title = Verileriniz getirilemedi

privacy-inspect-title = Gönderilen verileri incele (ara bellekte { $count } olay)
privacy-inspect-empty = Bu oturumda henüz hiçbir olay yayımlanmadı. Uygulamayla etkileşime geçin — tıklamalar, menüler ve kısayolların tümü buradan geçer.
privacy-inspect-summary = Son { $count } olay, en yenisi başta olacak şekilde gösteriliyor.

# ThemeSwitcher widget'ı. Bkz. crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Tema
theme-switcher-light = Açık
theme-switcher-dark = Koyu
theme-switcher-system = Sistem

# Ayar yazma hatası bildirimi. Tam bağlam için bkz. en-US.ftl
# (ToastRegistry::show_settings_write_failed tarafından, teksilo::install_toast
# üzerinden tetiklenir).
settings-write-failed-toast-title = Ayarlar kaydedilemedi
settings-write-failed-toast-body = { $file } dosyası { $attempts } denemeden sonra kaydedilemedi; sırada bekleyen { $dropped } değişiklik atıldı. { $message }

# Bildirim gövdesinin açılması. Tam bağlam için bkz. en-US.ftl ve
# crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Daha fazla göster
toast-show-less = Daha az göster
toast-copy-body = Kopyala
toast-body-copied = Kopyalandı

# Komut paleti. Tam bağlam için bkz. en-US.ftl ve
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Bir komut yazın
command-palette-empty = Eşleşen komut yok
command-palette-category = { $category }:
command-palette-title = Komut paleti
command-palette-result-count =
    { $count ->
        [0] Eşleşen komut yok
        [one] 1 komut
       *[other] { $count } komut
    }

shortcut-settings-uncategorized = Genel
shortcut-settings-search-placeholder = Komut veya tuş ara
shortcut-settings-search-label = Kısayollarda ara
shortcut-settings-find-by-keys = Tuşlarla bul
shortcut-settings-find-hint = Aradığınız tuşlara basın. { $escape } durdurur.
shortcut-settings-modified-only = Yalnızca değiştirilenler
shortcut-settings-reset-all = Tümünü sıfırla…
shortcut-settings-reset-all-prompt = Tüm kısayollar varsayılana sıfırlansın mı?
shortcut-settings-reset-all-confirm = Tümünü sıfırla
shortcut-settings-cancel = İptal
shortcut-settings-reassign = Yeniden ata
shortcut-settings-reset = Varsayılana sıfırla
shortcut-settings-add-alternative = Alternatif kısayol ekle
shortcut-settings-not-set = Ayarlanmadı
shortcut-settings-recording = Tuşlara basın…
shortcut-settings-recording-hint = Yeni kısayola basın. { $escape } iptal eder, { $delete } kısayolu kaldırır.
shortcut-settings-conflict = { $chord } zaten { $command } tarafından kullanılıyor.
shortcut-settings-needs-modifier = { $chord } için bir değiştirici tuş gerekir: { $first } veya { $second } ekleyin.
shortcut-settings-reserved = { $chord } ayrılmış, atanamaz.
shortcut-settings-unusable = { $chord } kısayol olarak kullanılamaz.
shortcut-settings-empty = Gösterilecek kısayol yok.
shortcut-settings-no-match = “{ $query }” ile eşleşen kısayol yok.
shortcut-settings-no-chord-match = { $chord } kullanan kısayol yok.
shortcut-settings-none-modified = Hiçbir kısayol değiştirilmedi.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: kısayol yok
a11y-shortcut-settings-alternative = { $command }, alternatif: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: alternatif kısayol ekle
a11y-shortcut-settings-reset = { $command } kısayolunu varsayılana sıfırla
a11y-shortcut-settings-recording = { $command } için kısayol kaydediliyor
a11y-shortcut-settings-modified = Varsayılandan farklı.
a11y-shortcut-settings-removed-from = { $chord }, { $command } komutundan kaldırıldı.
a11y-shortcut-settings-reset-all-done = Tüm kısayollar varsayılana döndü.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] { $chord } kullanan kısayol yok.
        [one] { $chord } kısayolunu bir komut kullanıyor.
       *[other] { $chord } kısayolunu { $count } komut kullanıyor.
    }

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Çubuk grafik, { $series ->
        [one] { $series } seri
       *[other] { $series } seri
    }, { $categories ->
        [one] { $categories } kategori
       *[other] { $categories } kategori
    }
chart-line-summary =
    Çizgi grafik, { $series ->
        [one] { $series } seri
       *[other] { $series } seri
    }
chart-pie-summary =
    Pasta grafik, { $slices ->
        [one] { $slices } dilim
       *[other] { $slices } dilim
    }
chart-legend-name = Grafik açıklaması

