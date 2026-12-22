### Heft — Turkish. Every other file has the same keys.
### Format: Fluent (https://projectfluent.org). How to translate: docs/TRANSLATING.md.
### { $name } is a placeholder: keep it as is, move it where your language needs it.
### Plurals: { $n -> [one] … *[other] … } with your language's CLDR forms; tools/check-locales says which.

## Numbers, sizes, dates

# Size units (binary: 1 KB = 1024 B). Short, as in file managers.
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB
# Toolbar button: pick the unit for each value by itself.
unit-auto = Otomatik
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = %{ $value }
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }.{ $m }.{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}sn
# How long ago something happened.
ago-now = az önce
ago-min = { $n } dk önce
ago-hours = { $n } sa önce
ago-days = { $n ->
    [one] { $n } gün önce
   *[other] { $n } gün önce
}

## Common words

# Button in confirmation dialogs.
cancel = Vazgeç
# Tooltip of an × button that closes a panel.
close = Kapat
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Dosya Gezgini'nde göster
reveal-finder = Finder'da göster

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Sürücüler
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Klasör seç…
toolbar-scan-parent = Üst klasörü tara
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Durdur
toolbar-rescan = Yeniden tara
toolbar-show-files = Dosyaları ağaçta göster
toolbar-treemap = Ağaç haritası
toolbar-findings-only = Yalnızca asistanın bulgularını göster
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Yönetici
toolbar-admin-waiting = Onay bekleniyor…
toolbar-admin-tip = Korumalı klasörleri yeniden başlatmadan oku
search-placeholder = Adlarda ara

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Boyut
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Diskte
mode-files = Dosya

# Tabs above the table.
tab-tree = Ağaç
tab-top-files = En büyük dosyalar
tab-extensions = Uzantılar

## Table columns (narrow: about 12 characters)

col-name = Ad
col-size = Boyut
col-allocated = Diskte
col-files = Dosya
col-folders = Klasör
# Share of the parent folder, drawn as a bar.
col-percent = % üst klasör
col-percent-tip-size = Bulunduğu klasördeki payı, boyuta göre
col-percent-tip-allocated = Bulunduğu klasördeki payı, diskte kapladığı yere göre
col-percent-tip-files = Bulunduğu klasördeki payı, dosya sayısına göre
col-modified = Değiştirme
col-path = Yol
col-extension = Uzantı

table-scanning = Taranıyor…
table-unreadable = Bu klasör okunamadı
table-unreadable-hint = Yönetici olarak yeniden deneyin
table-unreadable-hint-mac = Sistem Ayarları › Gizlilik ve Güvenlik bölümünde Tam Disk Erişimi'ne izin verin, sonra yeniden tarayın
table-no-match = Aramayla eşleşen öğe yok
table-empty = Bu klasör boş
table-missing = Bu klasör bulunamadı
table-missing-hint = Taşınmış veya silinmiş olabilir ya da diski bağlı değil
table-no-findings = Asistan burada hiçbir şey işaretlemedi
# Next to a row while it is being moved to the trash or deleted.
table-deleting = siliniyor…
table-shared-file = Bu dosya diskte birkaç yerde görünüyor ama bir kez saklanıyor. Boyutu yalnızca birinde sayıldı.
panel-after-scan = Tarama bitince kullanılabilir
panel-empty = Burada gösterilecek bir şey yok

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Ses
type-images = Resimler
type-archives = Arşivler
type-documents = Belgeler
type-code = Kod ve metin
type-programs = Programlar
type-data = Veritabanları ve diskler
type-models = Yapay zekâ modelleri
type-system = Sistem
type-other = Diğer

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Odak
map-folder = Klasör
# A block that joins many small files and folders.
map-small-items = Küçük öğeler
map-items = { $n ->
    [one] { $n } öğe
   *[other] { $n } öğe
}
# $share is a percentage like "12.5 %".
map-share = haritanın { $share }

## Status bar

status-scanning = Taranıyor
status-stopped = Durduruldu
status-done = Tamamlandı
# Short labels before numbers: "Files 682,904".
status-files = Dosya
status-folders = Klasör
status-size = Boyut
status-allocated = Diskte
status-system-volumes = macOS'in kendisi başlangıç dosyaları ve bellek için { $size } daha kullanıyor. Yerel anlık görüntülerin kapladığı yer de sayılmadı.
status-time = Süre
# Scan speed.
status-rate = { $n } dosya/sn
elev-waiting = Yönetici onayı bekleniyor…
elev-queued = Korumalı klasörler tarama bitince okunacak
elev-reading = Korumalı klasörler okunuyor…
elev-done = Korumalı klasörler okundu
elev-partial = Bazı klasörler hâlâ korumalı
elev-declined = Yönetici erişimi reddedildi
# Folders the scan was not allowed to read.
denied-count = { $n } klasöre erişilemedi
denied-hint-mac = Sistem Ayarları › Gizlilik ve Güvenlik bölümünde Tam Disk Erişimi'ne izin verin, sonra bu klasörleri yeniden okumak için tıklayın
denied-hint-reread = Bu klasörleri yeniden okumak için tıklayın
denied-hint-admin = Yeniden başlatmadan yönetici olarak okumak için tıklayın
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $total } içinde { $free } boş

## Start screen

start-title = Disk alanını ne kaplıyor?
start-subtitle = Bir disk veya klasör seçin ya da buraya bırakın
start-volumes = Diskler
start-recent = Son klasörler

## Context menu of a row

menu-open = Aç
menu-copy-path = Yolu kopyala
menu-scan-folder = Bu klasörü tara
menu-ask-ai = Bu klasörü asistana sor
menu-trash = Geri Dönüşüm Kutusu'na taşı
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Çöp Sepeti'ne taşı
menu-delete = Kalıcı olarak sil

## Removing files

remove-trash-title = Geri Dönüşüm Kutusu'na taşınsın mı?
remove-trash-title-mac = Çöp Sepeti'ne taşınsın mı?
remove-delete-title = Kalıcı olarak silinsin mi?
# Dialog buttons.
remove-trash-ok = Geri Dönüşüm Kutusu'na taşı
remove-trash-ok-mac = Çöp Sepeti'ne taşı
remove-delete-ok = Sil
remove-cannot-undo = Bu işlem geri alınamaz.
remove-self-warning = Bunların arasında Heft'in kendisi var. Kaldırıldıktan sonra Heft çalışmaz.
remove-shared-note = Bu dosyaların bir kısmı başka klasörlerden de kullanılıyor, bu yüzden boyutundan daha az yer açılabilir.
remove-last-copy-warning = Heft'in görebildiği kadarıyla seçilen öğelerin hiçbir kopyası kalmayacak.
remove-nothing = Kaldırılacak bir şey yok: bu yollar artık taramada değil
remove-items = { $n ->
    [one] { $n } öğe
   *[other] { $n } öğe
}
# A notification; $error is the system's message, usually in English.
op-failed = İşlem başarısız: { $error }
internal-error = İç hata: { $error }. Heft çalışmaya devam ediyor; ayrıntılar { $log } dosyasında
crash-closed = Heft bir hata nedeniyle kapandı. Ayrıntılar { $log } içinde
crash-no-start = Heft başlatılamadı: { $error }. Ayrıntılar { $log } içinde
crash-folder-left-out = Heft, { $folder } klasörünü gösterirken bir hata nedeniyle kapandı, bu yüzden o klasör olmadan başlatıldı. Ayrıntılar { $log } içinde
mac-menu-about = Heft Hakkında
mac-menu-hide = Heft'i Gizle
mac-menu-hide-others = Diğerlerini Gizle
mac-menu-show-all = Tümünü Göster
mac-menu-quit = Heft'ten Çık
mac-menu-edit = Düzen
mac-menu-undo = Geri Al
mac-menu-redo = Yinele
mac-menu-cut = Kes
mac-menu-copy = Kopyala
mac-menu-paste = Yapıştır
mac-menu-select-all = Tümünü Seç
mac-menu-window = Pencere
mac-menu-minimize = Dock'a Küçült
mac-menu-close = Pencereyi Kapat

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Kayıtlı tarama · { $age }
snapshot-updating = güncelleniyor…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = { $when } tarihli kayıtlı taramadan gösteriliyor.
snapshot-refreshing = Arka planda yeni bir tarama yapılıyor, bitince bunun yerini alacak.
snapshot-rescan = Güncellemek için yeniden tarayın.
snapshot-offer = Analiz edilen klasörlerde değişiklik var. Analiz yenilensin mi?
# Button.
snapshot-offer-update = Yenile

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Derleme { $build } · Hakkında ve güncellemeler
version-new-tip = Yeni sürüm var: { $version }
# Small button in the title bar.
version-restart = Yeni sürüm var: yeniden başlat
version-restarting = Yeniden başlatılıyor…
version-restart-waiting = Kaldırma bitince Heft yeniden başlatılacak…
version-restart-failed = Yeni sürüm başlatılamadı: { $error }. Bu pencere çalışmaya devam ediyor. Heft bir sonraki seferde açılmazsa sürüm sayfasından yeniden indirin.

## About and updates (the window opened by a click on the version)

upd-stable = Kararlı
upd-dev-build = Geliştirme derlemesi
# $kind is upd-stable or upd-dev-build.
upd-current = Geçerli sürüm { $version } · { $kind }
upd-checking = Güncellemeler denetleniyor…
upd-not-checked = Henüz denetlenmedi
# $ago is one of the ago-… texts.
upd-last-checked = Son denetim: { $ago }
upd-check-now = Şimdi denetle
upd-up-to-date = Heft güncel.
# $error explains why, often in English (network messages).
upd-check-failed = Güncellemeler denetlenemedi: { $error }
upd-check-failing = Son başarılı güncelleme denetimi: { $ago }. Sonuncusu başarısız oldu: { $error }
upd-new-version = Yeni sürüm var: { $version }
# $done and $total are sizes.
upd-downloading = İndiriliyor ve imza doğrulanıyor… { $done } / { $total }
upd-installed = { $version } sürümü kuruldu
upd-replaced = Daha yeni bir sürüm zaten yüklü
upd-restart-hint = Çalıştırmak için Heft'i yeniden başlatın. Aynı klasör yeniden açılır.
upd-restart = Yeniden başlat
upd-failed = Güncelleme kurulamadı
upd-release-page = Sürüm sayfası
# Button: download and install the new version.
upd-install = Güncelle
upd-no-install-build = Derleme klasöründen başlatıldı: sürümü elle indirin.
upd-no-install-readonly = Program klasörüne yazılamıyor: sürümü elle indirin.
upd-no-install-bundle = Heft.app üzerinden başlatılmadı: sürümü elle indirin.
upd-no-install = Sürümü elle indirin.
upd-download = İndir
upd-whats-new = Heft { $version } sürümündeki yenilikler
# Small labels above version numbers.
upd-current-label = Geçerli sürüm
upd-new-label = Yeni sürüm
upd-no-notes = Sürüm notu yok.
upd-skip = Bu sürümü atla
upd-skipped = Atlandı: bu sürümün numarasında nokta yok
upd-auto = Güncellemeleri otomatik denetle
upd-build = Derleme { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = geçersiz genel anahtar: { $error }
upd-err-signature = geçersiz imza: { $error }
upd-err-signature-text = geçersiz imza: metin değil
upd-err-verify = imza eşleşmiyor: { $error }
upd-err-manifest = geçersiz sürüm açıklaması: { $error }
upd-err-manifest-other = sürüm açıklaması başka bir dosya için imzalanmış
upd-err-address = beklenmeyen indirme adresi { $url }
upd-err-file-other = dosya başka bir dosya olarak imzalanmış
upd-err-too-large = dosya, sürüm açıklamasında belirtilenden büyük
upd-err-size = { $got } bayt indirildi, { $want } bayt bekleniyordu
upd-err-checksum = SHA-256 sağlama toplamı eşleşmiyor
upd-err-no-build = bu sürümde bu bilgisayar için derleme yok
upd-err-move-old = çalışan kopya kenara taşınamadı: { $error }
upd-err-move-new = yeni sürüm yerine konamadı: { $error }
upd-err-archive = indirilen arşivde Heft.app yok
# The interface language picker.
lang-label = Dil
# First item of the list: follow the system. $name is that language's own name.
lang-system = Sistem ({ $name })
mcp-connect-title = Yapay zekâ ajanınıza bağlayın
mcp-connect-hint = Claude Code, Codex ve diğer ajanların Heft taramalarını okumasını sağlar. Kurulum metnini kopyalayıp ajanınıza yapıştırın.
mcp-connect-copy = Kurulum metnini kopyala
mcp-connect-copied = Kopyalandı. Ajanınızın sohbetine yapıştırın: Heft’e kendisi bağlanacak.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Güvenli
verdict-probably-safe = Büyük olasılıkla güvenli
# Needs the person to look before deciding.
verdict-review = Önce kontrol edin
verdict-keep = Kalsın
# Heading of the group of findings shown only to explain them.
ai-group-keep = Dokunulmayacaklar

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = YZ
ai-chip-error = YZ · hata
ai-chip-freeable = YZ · { $size }
ai-offline-tip = Asistana ulaşılamıyor. Bulgular panelini açmak için tıklayın
# Title of the panel with the assistant's findings.
ai-insights = Bulgular
ai-chat = Sohbet
ai-thinking = Düşünüyor
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } adım
   *[other] { $n } adım
}
ai-stop = Durdur
ai-can-free = Boşaltılabilir
ai-nothing-yet = Henüz işaretlenen bir şey yok. Asistan bu taramaya bakar ve nelerin güvenle kaldırılabileceğini önerir; hiçbir şeyi kendisi silmez.
# Main button: the standard analysis.
ai-analyze = Bu diski analiz et
ai-analyze-via = { $via } üzerinden çalışır. Okuduğu klasör ve dosya adları oraya gönderilir.
# Under the big number of what can be freed.
ai-safe-and-probably = güvenli ve büyük olasılıkla güvenli
ai-what-takes = Alanı ne kaplıyor
ai-selected = { $n ->
    [one] { $n } seçili
   *[other] { $n } seçili
}
ai-trash-selected = Geri Dönüşüm Kutusu'na taşı…
ai-trash-selected-mac = Çöp Sepeti'ne taşı…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } klasör
   *[other] { $n } klasör
}
ai-card-after = kaldırıldıktan sonra:
ai-card-more = { $n ->
    [one] + { $n } küçük öğe daha
   *[other] + { $n } küçük öğe daha
}
ai-card-read-more = Devamı
ai-card-less = Daralt
ai-card-show = Göster
ai-card-ask = Asistana sor
ai-card-hide = Gizle
ai-group-hidden = Gizlenenler
ai-card-restore = Yeniden göster
# Status texts.
ai-status-offline = asistana ulaşılamıyor
ai-status-starting = asistan başlatılıyor
ai-status-nokey = asistan ayarlarına bir DeepSeek API anahtarı ekleyin
ai-status-nokey-api = asistan ayarlarına bir { $provider } anahtarı ekleyin
ai-waiting = Asistan hazır olur olmaz başlar
ai-status-failed = yanıt alınamadı

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Neleri silebilirim?
ask-space = En çok yeri ne kaplıyor?
ask-what-folder = Bu klasör ne?
ask-folder = Bu klasör ne ve içinden bir şeyler kaldırılabilir mi?
# $title is the name of a finding.
ask-group = “{ $title }” grubu hakkında daha fazla bilgi ver: içinde ne var ve kaldırırsam ne olur?

## The assistant: chat

chat-placeholder = Asistana sorun…
chat-placeholder-queue = Yazın: yanıttan sonra gönderilir…
chat-untitled = Adsız sohbet
chat-new = Yeni sohbet
chat-settings = Asistan ayarları
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Asistan ayarları · bellek %{ $pct }
chat-jump-latest = Sona git
chat-opening = Sohbet açılıyor…
chat-intro-title = Nasıl yardımcı olabilirim?
chat-intro-body = Asistan bu taramayı görür: klasör boyutlarını, dosya türlerini ve son değiştirilme zamanlarını. Yalnızca önerir; silme işlemi her zaman sizin tıklamanızla yapılır.
chat-queue-held = Sırada, gönderilmedi: yanıt durduruldu
chat-queue-unsent = Sırada, henüz gönderilmedi
chat-queue-waiting = Sırada: yanıttan sonra gönderilir
chat-send = Gönder
# Small button: put the queued message into the running answer.
chat-queue-now = Şimdi
chat-queue-now-tip = Devam eden yanıta ekle
chat-send-tip = Gönder (Enter); Shift+Enter: yeni satır
chat-copied = Kopyalandı
chat-stopped = Durduruldu
chat-compacting = Sohbet belleği kısaltılıyor…
chat-compacted = Sohbet belleği kısaltıldı
chat-compact-failed = Sohbet belleği kısaltılamadı
chat-not-saved = Henüz kaydedilmedi ({ $error }). Heft yeniden deniyor. Şimdi kapatırsanız bu sohbet veya yeni anahtar kaybolabilir.
chat-open-failed = Bu sohbet açılamadı: { $error }
chat-open-elsewhere = Bu sohbet başka bir Heft penceresinde açık. Orada devam edin.
chat-changed-elsewhere = Bu sohbete başka bir Heft penceresinde devam edildi. Burada açmak için Heft'i yeniden başlatın.
# Labels in the developer details of a tool call.
chat-tool = Araç
chat-request = İstek
chat-result = Sonuç
chat-no-result = (sonuç yok)
chat-running = çalışıyor…
# Error cards in the chat.
err-nokey-title = Asistan için bir DeepSeek anahtarı gerekli
err-nokey-body = Anahtarınızı asistan ayarlarına yapıştırın; bu kullanıcı için şifrelenerek saklanır.
err-nokey-action = Anahtar ekle
err-network-title = DeepSeek'e bağlanılamadı
err-network-body = İstek iletilemedi. Bağlantınızı kontrol edip yeniden deneyin.
err-other-title = Bir şeyler ters gitti
err-other-body = Asistan bu yanıtı tamamlayamadı.
err-retry = Yeniden dene
err-details = Geliştiriciler için ayrıntılar
err-hide-details = Ayrıntıları gizle
err-provider-any = Yapay zekâ hizmeti
err-nokey-title-api = Asistan için bir { $provider } anahtarı gerekli
err-key-refused-title = { $provider } anahtarı kabul etmedi
err-key-refused-body = Asistan ayarlarına doğru anahtarı yapıştırın.
err-balance-title = { $provider }: hesapta bakiye kalmadı
err-balance-body = Hizmetin web sitesinden hesaba bakiye yükleyin ve yeniden deneyin.
err-balance-action = Bakiye yükle
err-limit-title = { $who } şu an yanıt veremiyor
err-limit-body = Limit doldu veya hizmet meşgul. Biraz bekleyip yeniden deneyin.
err-network-title-api = { $provider } hizmetine bağlanılamadı
err-signin-title = { $agent } için yeniden oturum açmanız gerekiyor
err-signin-body = { $agent } uygulamasını açıp oturum açın, sonra yeniden deneyin.
err-agent-title = { $agent } yanıt veremedi

## The assistant: list of chats and settings

chats-title = Sohbetler
chats-removed = Sohbet listeden kaldırıldı
chats-undo = Geri al
chats-empty = Henüz sohbet yok
chats-busy = Yanıt bitince diğer sohbetler açılır
settings-key = DeepSeek anahtarı
settings-key-store-win = Bu Windows kullanıcısı için şifrelenerek saklanır (DPAPI); bir daha gösterilmez ve DeepSeek dışında hiçbir yere gönderilmez.
settings-key-store-mac = macOS Anahtar Zinciri'nde saklanır; bir daha gösterilmez ve DeepSeek dışında hiçbir yere gönderilmez.
settings-key-store-other = Bu kullanıcı için Heft'in veri klasöründe saklanır; DeepSeek dışında hiçbir yere gönderilmez.
# Followed by the last four characters of the key.
settings-key-saved = Anahtar kaydedildi
settings-key-remove = Anahtarı kaldır
settings-key-save = Kaydet
settings-starting = Asistan başlatılıyor…
settings-key-checking = Anahtar DeepSeek'te denetleniyor…
settings-key-ok = Anahtar çalışıyor.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = Anahtar çalışıyor. Bakiye: { $balance }
settings-key-rejected = DeepSeek bu anahtarı kabul etmedi. Anahtarı kaldırıp doğrusunu yapıştırın.
settings-key-offline = Anahtarı denetlemek için DeepSeek'e ulaşılamadı; anahtar kaydedildi.
settings-key-no-balance = Anahtar çalışıyor ama hesapta bakiye kalmadı ({ $balance }). Bakiye yükleyin, yoksa sorular başarısız olur.
settings-key-not-stored = Anahtar kaydedilemedi: { $error }
settings-key-unreadable = Daha önce kaydedilen anahtar okunamadı. Yeniden yapıştırın.
settings-key-change-lost = API anahtarındaki son değişiklik kaydedilemedi ({ $error }) ve Heft kapanınca kaybolacak. Asistan ayarlarını açıp anahtarı kaldırın ve yeniden girin. macOS Anahtar Zinciri erişimi isterse izin verin.
settings-key-none = Anahtarsız çalışır
settings-key-optional = Sunucu anahtar gerektirmiyorsa boş bırakın.
settings-engine-failed = Asistanın bu bölümü başlatılamadı, bu yüzden anahtar şu an kullanılamaz. Yeniden denemek için Heft'i yeniden başlatın. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = platform.deepseek.com adresinden anahtar alın
settings-model = Model
# How long the model thinks before answering.
settings-reasoning = Akıl yürütme
effort-default = Varsayılan
effort-off = Kapalı
effort-low = Düşük
effort-high = Yüksek
effort-max = En yüksek
settings-actions = İşlemler
settings-details = Ayrıntıları her zaman göster (istekler ve sonuçlar)
settings-memory = Bellek
# $pct is a whole number of percent.
settings-memory-used = Bu sohbet %{ $pct } kullanıyor
settings-memory-hint = Dolunca asistan konuşmayı kendiliğinden kısaltır.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Diske genel olarak bakılıyor
act-overview-done = Diske genel olarak bakıldı
act-list-run = { $path } içine bakılıyor
act-list-done = { $path } içine bakıldı
act-describe-run = { $path } inceleniyor
act-describe-done = { $path } incelendi
act-find-run = Aranıyor: { $what }
act-find-done = Arandı: { $what }
act-find-files-run = Dosyalar aranıyor
act-find-files-done = Dosyalar arandı
act-detect-run = Önbellekler, derleme çıktıları ve geçici dosyalar denetleniyor
act-detect-done = Önbellekler, derleme çıktıları ve geçici dosyalar denetlendi
act-query-run = Tarama üzerinde hesaplanıyor
act-query-done = Tarama üzerinde hesaplandı
act-look-run = { $path } haritasına bakılıyor
act-look-done = { $path } haritasına bakıldı
act-look-disk-run = Diskin haritasına bakılıyor
act-look-disk-done = Diskin haritasına bakıldı
act-image-run = Görsel inceleniyor
act-image-done = Görsel incelendi
act-apps-run = Yüklü programlar denetleniyor
act-apps-done = Yüklü programlar denetlendi
act-web-search-run = Web'de aranıyor: “{ $query }”
act-web-search-done = Web'de arandı: “{ $query }”
act-web-read-run = { $host } okunuyor
act-web-read-done = { $host } okundu
act-flag-run = İşaretleniyor: { $title }
act-flag-done = İşaretlendi: { $title }
act-unflag-run = İşaret kaldırılıyor: { $title }
act-unflag-done = İşaret kaldırıldı: { $title }
act-highlight-run = { $path } vurgulanıyor
act-highlight-done = { $path } vurgulandı
act-summary-run = Özet yazılıyor
act-summary-done = Özet yazıldı
act-tip-run = İpucu yazılıyor
act-tip-done = İpucu eklendi
act-clear-run = İşaretler temizleniyor
act-clear-done = İşaretler temizlendi
act-skill-run = Disk analizi kılavuzu açılıyor
act-skill-done = Disk analizi kılavuzu açıldı
act-read-run = Dosya okunuyor
act-read-done = Dosya okundu
# $name is a tool's technical name.
act-other-run = İşleniyor…
act-other-done = { $name } çalıştırıldı
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Başarısız: { $action }
act-thinking-run = Düşünülüyor…
act-thinking-done = Düşünüldü
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } işlem
   *[other] { $n } işlem
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Derleme çıktıları
detect-build-consequence = o projenin bir sonraki derlemesinde yeniden oluşturulur; ilk derleme daha yavaş olur
detect-deps-title = Proje bağımlılıkları (node_modules, venv)
detect-deps-consequence = o projede npm install veya pip install ile geri yüklenir
detect-pkg-cache-title = Paket yöneticisi önbellekleri
detect-pkg-cache-consequence = paketler gerektiğinde yeniden indirilir
detect-app-cache-title = Tarayıcı ve uygulama önbellekleri
detect-app-cache-consequence = uygulamalar bunları yeniden oluşturur; önce uygulamayı kapatın
detect-temp-title = Geçici dosyalar
detect-temp-consequence = bir şey olmaz; kullanımdaki dosyalar atlanır
detect-logs-title = Günlük dosyaları
detect-logs-consequence = yalnızca sorun giderirken gerekir
detect-dumps-title = Çökme dökümleri
detect-dumps-consequence = yalnızca eski çökmeleri inceleyen geliştiricilerin işine yarar
detect-old-downloads-title = İndirilenler'deki eski yükleyiciler ve disk görüntüleri
detect-old-downloads-consequence = yeniden kurmanız gerekirse tekrar indirin
detect-big-old-title = Bir yıldan uzun süredir kullanılmayan büyük dosyalar
detect-big-old-consequence = dosyaya göre değişir: her birini kontrol edin
detect-extra-copies-title = Fazladan kopya gibi görünen büyük dosyalar
detect-extra-copies-consequence = her birinin bir kopyası kalır; yalnızca adlar ve boyutlar karşılaştırıldı, bu yüzden silmeden önce dosyayı açın
detect-last-copies-consequence = bunların bir kısmı için Heft'in kalacak bir kopya bulamadı; yalnızca adlar ve boyutlar karşılaştırıldı, bu yüzden silmeden önce başka bir kopyanız olduğundan emin olun
detect-old-archives-title = İndirilenler'deki eski arşivler
detect-old-archives-consequence = fotoğrafların, yedeklerin veya işlerin tek kopyası olabilir: önce içine bakın
detect-win-update-title = İndirilen Windows güncellemeleri
detect-win-update-consequence = Windows hâlâ ihtiyaç duyduğu güncellemeleri yeniden indirir
detect-recycle-title = Geri Dönüşüm Kutusu
detect-recycle-title-mac = Çöp Sepeti
detect-recycle-consequence = silinen dosyalar artık geri getirilemez
detect-system-files-title = Hazırda bekletme ve disk belleği dosyaları
detect-system-files-consequence = sistem tarafından yönetilir; sistem ayarlarından küçültün, asla silmeyin
detect-models-title = Yapay zekâ model ağırlıkları
detect-models-consequence = modeller yeniden indirilmelidir (çoğu zaman gigabaytlarca)
detect-vm-title = Sanal makineler ve Docker diskleri
detect-vm-consequence = sanal makinenin veya kapsayıcının içindeki her şey kaybolur
detect-games-title = Oyun kitaplıkları
detect-games-consequence = oyunlar yeniden indirilmelidir; oyunları başlatıcıdan kaldırın
detect-old-system-title = Önceki Windows kurulumu
detect-old-system-consequence = önceki Windows sürümüne artık geri dönemezsiniz; Disk Temizleme ile kaldırın
detect-backups-title = Cihaz yedekleri
detect-backups-consequence = yedek kaybolur; en yenisini saklayın
detect-other-title = Diğer

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust derleme çıktıları
demo-rust-reason = Rust projelerinin derlenmiş dosyaları (Cargo.toml'un yanındaki target klasörleri). Cargo bunları her derlemede yazar ve her zaman yeniden oluşturabilir; artımlı önbellekler aylar içinde sınırsız büyür.
demo-rust-consequence = bir sonraki cargo build ile yeniden oluşturulur; o derleme bir kez daha uzun sürer
demo-tools-title = Araç önbellekleri
demo-tools-reason = Python, test çalıştırıcıları ve web paketleyicilerinin önbellekleri. Her araç bir sonraki çalışmasında bunları yeniden doldurur.
demo-tools-consequence = her aracın ilk çalışması biraz yavaş olur
demo-node-title = Node.js bağımlılıkları
demo-node-reason = JavaScript projelerinin yüklü npm paketleri. npm install bunları package-lock.json'dan geri yükler, ama eski bir proje artık sorunsuz kurulmayabilir.
demo-node-consequence = projede yeniden çalışmadan önce npm install çalıştırın
demo-venv-title = Python sanal ortamları
demo-venv-reason = Bir projenin paketleriyle birlikte ayrı Python kurulumları. requirements veya pyproject'ten yeniden oluşturulur, ancak paketlerin yeniden indirilmesi gerekir.
demo-venv-consequence = uv sync veya pip install -r requirements.txt ile yeniden oluşturun
demo-dist-title = Derleme ve sürüm çıktıları
demo-dist-reason = Genellikle üretilmiş dosyalar içeren, ama bazen bir sürüm derlemesinin tek kopyasını barındıran klasörler. Kaldırmadan önce içine bakın.
demo-dist-consequence = projenin derlemesiyle yeniden oluşturulur, hâlâ derlenebiliyorsa
demo-git-title = Git geçmişi
demo-git-reason = Her deponun tüm geçmişi. Kaldırırsanız hiçbir yere gönderilmemiş tüm commit'ler kaybolur.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: bu klasörün { $share }
demo-summary-build = { $n ->
    [one] { $n } projenin derleme çıktıları ve bağımlılıkları, birçok klasöre dağılmış
   *[other] { $n } projenin derleme çıktıları ve bağımlılıkları, birçok klasöre dağılmış
}
demo-largest-label = en büyük dosya
demo-largest-note = Bu taramadaki en büyük tek dosya.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Her projede cargo clean çalıştırmak bu alanı boşaltır.
demo-tip-sort = Diski gerçekte neyin kapladığını görmek için “Diskte”ye geçin.
demo-status = AppData içindeki önbellekler denetleniyor

## Through what the assistant runs (settings), agents and other API providers
settings-via = Asistan şunun üzerinden çalışır
settings-via-auto = Otomatik
settings-via-auto-hint = Burada kayıtlı bir anahtar varsa o kullanılır; yoksa kuruluysa ve oturum açıksa Claude Code veya Codex.
settings-via-key = API anahtarı
settings-via-detecting = aranıyor…
settings-via-missing = yüklü değil
settings-via-signed-out = oturum açılmamış
settings-agent-model = Model
settings-agent-default = aracının varsayılanı
settings-recommended = önerilen
settings-agent-other = Başka bir model (kullanmak için Enter)
settings-agent-note = { $agent } aboneliğiniz ve limitleriyle çalışır. Heft ona yalnızca kendi araçlarını ve web aramasını verir: komut yok, dosya yok, hiçbir şey silinmez.
settings-provider = Sağlayıcı
settings-provider-custom = OpenAI uyumlu
settings-api-base = Adres (temel URL), kaydetmek için Enter
settings-api-base-bad = Bu adres kullanılamaz. https:// ile başlatın. http:// adresi yalnızca bu bilgisayar ve yerel ağınız için çalışır.
settings-api-base-missing = Önce sunucunun adresini yazın, örneğin http://localhost:11434/v1.
settings-api-model = Model, kaydetmek için Enter
settings-api-key = { $provider } anahtarı
settings-api-key-store-win = Bu Windows kullanıcısı için şifrelenerek saklanır (DPAPI); bir daha gösterilmez ve { $provider } dışında hiçbir yere gönderilmez.
settings-api-key-store-mac = macOS Anahtar Zinciri'nde saklanır; bir daha gösterilmez ve { $provider } dışında hiçbir yere gönderilmez.
settings-api-key-store-other = Bu kullanıcı için Heft'in veri klasöründe saklanır; { $provider } dışında hiçbir yere gönderilmez.
settings-api-key-checking = Anahtar { $provider } ile denetleniyor…
settings-api-key-rejected = { $provider } bu anahtarı kabul etmedi. Anahtarı kaldırıp doğrusunu yapıştırın.
settings-api-key-offline = Anahtarı denetlemek için { $provider }'a ulaşılamadı; anahtar kaydedildi.
settings-api-key-get = { $provider } anahtarı al
err-nokey-agents = Ya da Claude Code veya Codex'i kurup oturum açın: asistan anahtarsız onu kullanır.
settings-via-unsupported = desteklenmiyor
agent-unsupported = Bu { $agent } kurulumu desteklenmiyor: Heft onu kısıtlayamıyor. Güncelleyin veya asistan ayarlarından başka bir seçenek seçin.
settings-models-refresh = Listeyi yenile
settings-models-refreshing = liste yenileniyor…
settings-models-more = Diğer modeller: { $n }. Aşağıda arayın (seçmek için Enter)
settings-model-use = “{ $name }” kullan
drive-reading = Okunuyor…
drive-unavailable = Şu an kullanılamıyor
opening-folder = { $path } açılıyor…
elev-failed = Yönetici erişimi başlatılamadı. Yeniden deneyin
elev-restart = Güncellemeyi tamamlamak için Heft'i yeniden başlatın, sonra yeniden deneyin
item-gone = Bu öğe artık diskte yok. Listeden kaldırıldı
remove-admin-title = Yönetici hakları gerekli
remove-admin-trash = Windows, yönetici hakları olmadan Heft'in bunu kaldırmasına izin vermiyor. Yönetici olarak Geri Dönüşüm Kutusu'na taşınsın mı?
remove-admin-delete = Windows, yönetici hakları olmadan Heft'in bunu kaldırmasına izin vermiyor. Yönetici olarak kalıcı olarak silinsin mi? Bu işlem geri alınamaz.
remove-admin-ok = Yönetici olarak kaldır
remove-other-disk = Kaldırılmadı: bu klasör başka bir diske veya sistem klasörüne çıkıyor ve oradaki her şey silinirdi. Heft içeriğini saymadı
refused-bin-name = Windows, bu öğenin adı veya bulunduğu klasörlerden birinin adı yüzünden onu Geri Dönüşüm Kutusu'na koyamıyor. Kaldırmak için sağ tıklayıp “Kalıcı olarak sil”i seçin
refused-shell-name = Windows bunu açamıyor: adı veya bulunduğu klasörlerden birinin adı nokta ya da boşlukla bitiyor veya sistem tarafından ayrılmış
refused-unclear-name = ad, Windows'un işleyemediği karakterler içeriyor veya buradaki başka bir öğeden ayırt edilemiyor. Hiçbir şey değiştirilmedi
refused-mount = bu klasörün içine başka bir disk bağlı: { $path }. Önce bağlantısını kesin, yoksa üzerindeki her şey silinir
refused-mac-trash = { $error } macOS, Heft'in bunu kaldırmasına izin vermiyorsa Finder'dan Çöp Sepeti'ne taşıyın
err-setup-title = Asistan başlatılamıyor
err-setup-settings = Ayarları aç
agent-missing = { $agent } bu bilgisayarda bulunamadı. Kurup oturum açın, sonra yeniden deneyin ya da ayarlardan başka bir seçenek seçin.
agent-signed-out = { $agent } için oturum açılmamış. { $agent } uygulamasını bir kez açıp oturum açın, sonra yeniden deneyin ya da ayarlardan başka bir seçenek seçin.
snapshot-lost = klasör kullanılamıyor
snapshot-lost-tip = Klasör okunamadı: diski bağlı olmayabilir. Bağlayıp F5'e basın; o zamana kadar son tarama gösterilir.
remove-size-folder = { $n ->
    [one] Diskte { $size }, { $n } dosya
   *[other] Diskte { $size }, { $n } dosya
}
remove-warn-system = Sistem ve programlarınız bu klasöre ihtiyaç duyuyor. O olmadan çalışmayabilirler.
remove-warn-system-file = Bu dosyayı sistemin kendisi yönetiyor. Elle silmeyin.
remove-warn-git = Burada bir projenin geçmişi tutuluyor. Başka bir yere yüklenmemiş çalışmalar kaybolur.
remove-warn-browser = Bir tarayıcının yer imleri, parolaları, geçmişi ve oturumları burada tutuluyor.
remove-warn-installer = Yüklü programların onarılması, güncellenmesi ve kaldırılması için bu gerekli.
remove-warn-keep = Heft bu klasörü saklamanızı öneriyor: hâlâ gerekli.
remove-binned = { $size } Geri Dönüşüm Kutusu'na taşındı. Kutu boşaltılınca yer açılır.
remove-binned-mac = { $size } Çöp Sepeti'ne taşındı. Çöp Sepeti boşaltılınca yer açılır.
remove-bin-open = Geri Dönüşüm Kutusu'nu aç
remove-bin-open-mac = Çöp Sepeti'ni aç
remove-bin-refuse = Bu zaten Geri Dönüşüm Kutusu'nda. Yer açmak için kutuyu boşaltın.
remove-bin-refuse-mac = Bu zaten Çöp Sepeti'nde. Yer açmak için Çöp Sepeti'ni boşaltın.
ai-bin-hint = Bu yeri açmak için Geri Dönüşüm Kutusu'nu boşaltın.
ai-bin-hint-mac = Bu yeri açmak için Çöp Sepeti'ni boşaltın.
remove-failed = Kaldırılmadı: { $n } / { $total }
remove-partial = bazı dosyaları şimdiden silinmiş olabilir ({ $error }). Kalanı görmek için yeniden tarayın.
remove-at-least = en az { $size }
remove-uncounted-warning = Heft buradaki her şeyi saymadı: gösterilenden fazlası kaldırılacak.
refused-protected = bu, bir diskin tamamı ya da Windows'un, yüklü programların veya kullanıcı profillerinin bulunduğu bir klasör. Heft bunu yönetici olarak kaldırmaz. Hiçbir şey değiştirilmedi
remove-admin-needed = Kaldırmak için yönetici hakları gereken öğeler: { $n }
remove-admin-continue = Devam…
remove-failed-internal = iç hata
ai-removing = { $n } / { $total } kaldırılıyor…
close-removing = { $n ->
    [one] { $n } öğe hâlâ kaldırılıyor. Heft işi bitince kapanacak. Hemen kapatmak için yeniden kapatın.
   *[other] { $n } öğe hâlâ kaldırılıyor. Heft işi bitince kapanacak. Hemen kapatmak için yeniden kapatın.
}
restart-removing = { $n ->
    [one] { $n } öğe hâlâ kaldırılıyor. Heft işi bitince yeniden başlatılacak.
   *[other] { $n } öğe hâlâ kaldırılıyor. Heft işi bitince yeniden başlatılacak.
}
