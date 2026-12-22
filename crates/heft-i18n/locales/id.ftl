### Heft — Indonesian (Bahasa Indonesia). Every other file has the same keys.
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
unit-auto = Otomatis
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }/{ $m }/{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}dtk
# How long ago something happened.
ago-now = baru saja
ago-min = { $n } mnt lalu
ago-hours = { $n } jam lalu
ago-days = { $n } hari lalu

## Common words

# Button in confirmation dialogs.
cancel = Batal
# Tooltip of an × button that closes a panel.
close = Tutup
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Tampilkan di File Explorer
reveal-finder = Tampilkan di Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Drive
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Pilih folder…
toolbar-scan-parent = Pindai folder induk
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Berhenti
toolbar-rescan = Pindai ulang
toolbar-show-files = Tampilkan file dalam pohon
toolbar-treemap = Peta
toolbar-findings-only = Tampilkan hanya temuan asisten
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrator
toolbar-admin-waiting = Menunggu persetujuan…
toolbar-admin-tip = Baca folder terlindungi tanpa memulai ulang
search-placeholder = Cari nama

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Ukuran
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Di disk
mode-files = File

# Tabs above the table.
tab-tree = Pohon
tab-top-files = File terbesar
tab-extensions = Ekstensi

## Table columns (narrow: about 12 characters)

col-name = Nama
col-size = Ukuran
col-allocated = Di disk
col-files = File
col-folders = Folder
# Share of the parent folder, drawn as a bar.
col-percent = % induk
col-percent-tip-size = Bagian dari folder induknya, menurut ukuran
col-percent-tip-allocated = Bagian dari folder induknya, menurut ruang di disk
col-percent-tip-files = Bagian dari folder induknya, menurut jumlah file
col-modified = Diubah
col-path = Jalur
col-extension = Ekstensi

table-scanning = Memindai…
table-unreadable = Folder ini tidak dapat dibaca
table-unreadable-hint = Coba lagi sebagai administrator
table-unreadable-hint-mac = Izinkan Akses Disk Penuh di Pengaturan Sistem › Privasi & Keamanan, lalu pindai lagi
table-no-match = Tidak ada yang cocok dengan pencarian
table-empty = Folder ini kosong
table-missing = Folder ini tidak ditemukan
table-missing-hint = Mungkin sudah dipindahkan atau dihapus, atau drive-nya tidak terhubung
table-no-findings = Asisten tidak menandai apa pun di sini
# Next to a row while it is being moved to the trash or deleted.
table-deleting = menghapus…
table-shared-file = File ini berada di beberapa tempat di disk tetapi hanya disimpan sekali. Ukurannya hanya dihitung di salah satu tempat.
panel-after-scan = Tersedia setelah pemindaian selesai
panel-empty = Tidak ada yang ditampilkan di sini

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Audio
type-images = Gambar
type-archives = Arsip
type-documents = Dokumen
type-code = Kode dan teks
type-programs = Program
type-data = Database dan disk
type-models = Model AI
type-system = Sistem
type-other = Lainnya

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Sorotan
map-folder = Folder
# A block that joins many small files and folders.
map-small-items = Item kecil
map-items = { $n } item
# $share is a percentage like "12.5 %".
map-share = { $share } dari peta

## Status bar

status-scanning = Memindai
status-stopped = Dihentikan
status-done = Selesai
# Short labels before numbers: "Files 682,904".
status-files = File
status-folders = Folder
status-size = Ukuran
status-allocated = Di disk
status-system-volumes = macOS sendiri memakai { $size } lagi untuk file startup dan memori. Ruang yang dipakai snapshot lokal juga tidak dihitung.
status-time = Waktu
# Scan speed.
status-rate = { $n } file/dtk
elev-waiting = Menunggu persetujuan administrator…
elev-queued = Folder terlindungi akan dibaca setelah pemindaian selesai
elev-reading = Membaca folder terlindungi…
elev-done = Folder terlindungi sudah dibaca
elev-partial = Beberapa folder masih terlindungi
elev-declined = Akses administrator ditolak
# Folders the scan was not allowed to read.
denied-count = { $n } tanpa akses
denied-hint-mac = Izinkan Akses Disk Penuh di Pengaturan Sistem › Privasi & Keamanan, lalu klik untuk membaca folder ini lagi
denied-hint-reread = Klik untuk membaca folder ini lagi
denied-hint-admin = Klik untuk membacanya sebagai administrator, tanpa memulai ulang
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } kosong dari { $total }

## Start screen

start-title = Apa yang memakan ruang?
start-subtitle = Pilih disk, pilih folder, atau seret folder ke sini
start-volumes = Disk
start-recent = Folder terbaru

## Context menu of a row

menu-open = Buka
menu-copy-path = Salin jalur
menu-scan-folder = Pindai folder ini
menu-ask-ai = Tanya asisten tentang folder ini
menu-trash = Pindahkan ke Recycle Bin
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Pindahkan ke Sampah
menu-delete = Hapus permanen

## Removing files

remove-trash-title = Pindahkan ke Recycle Bin?
remove-trash-title-mac = Pindahkan ke Sampah?
remove-delete-title = Hapus permanen?
# Dialog buttons.
remove-trash-ok = Pindahkan ke Recycle Bin
remove-trash-ok-mac = Pindahkan ke Sampah
remove-delete-ok = Hapus
remove-cannot-undo = Tindakan ini tidak dapat dibatalkan.
remove-self-warning = Ini berisi Heft sendiri. Heft akan berhenti berfungsi setelah dihapus.
remove-shared-note = Sebagian file ini juga dipakai dari folder lain, jadi ruang yang dibebaskan bisa lebih kecil daripada ukurannya.
remove-last-copy-warning = Sejauh yang Heft lihat, tidak akan ada salinan dari item yang disorot yang tersisa.
remove-nothing = Tidak ada yang dihapus: jalur ini sudah tidak ada dalam hasil pemindaian
remove-items = { $n } item
# A notification; $error is the system's message, usually in English.
op-failed = Gagal: { $error }
internal-error = Kesalahan internal: { $error }. Heft tetap berjalan; detail ada di { $log }
crash-closed = Heft harus ditutup karena terjadi kesalahan. Detailnya ada di { $log }
crash-no-start = Heft tidak dapat dimulai: { $error }. Detailnya ada di { $log }
crash-folder-left-out = Heft ditutup karena kesalahan saat menampilkan { $folder }, jadi dimulai tanpa folder itu. Detailnya ada di { $log }
mac-menu-about = Tentang Heft
mac-menu-hide = Sembunyikan Heft
mac-menu-hide-others = Sembunyikan yang Lain
mac-menu-show-all = Tampilkan Semua
mac-menu-quit = Keluar dari Heft
mac-menu-edit = Edit
mac-menu-undo = Batalkan
mac-menu-redo = Ulangi
mac-menu-cut = Potong
mac-menu-copy = Salin
mac-menu-paste = Tempel
mac-menu-select-all = Pilih Semua
mac-menu-window = Jendela
mac-menu-minimize = Minimalkan
mac-menu-close = Tutup Jendela

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Snapshot · { $age }
snapshot-updating = memperbarui…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Ditampilkan dari snapshot { $when }.
snapshot-refreshing = Pemindaian baru berjalan di latar belakang dan akan menggantikannya setelah selesai.
snapshot-rescan = Pindai ulang untuk memperbaruinya.
snapshot-offer = Isi disk berubah di folder yang dianalisis. Perbarui analisis?
# Button.
snapshot-offer-update = Perbarui

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Build { $build } · Tentang dan pembaruan
version-new-tip = Versi baru tersedia: { $version }
# Small button in the title bar.
version-restart = Versi baru tersedia: mulai ulang
version-restarting = Memulai ulang…
version-restart-waiting = Heft dimulai ulang setelah penghapusan selesai…
version-restart-failed = Versi baru tidak dapat dimulai: { $error }. Jendela ini tetap berfungsi. Jika Heft tidak terbuka lain kali, unduh lagi dari halaman rilis.

## About and updates (the window opened by a click on the version)

upd-stable = Stabil
upd-dev-build = Build pengembangan
# $kind is upd-stable or upd-dev-build.
upd-current = Versi saat ini { $version } · { $kind }
upd-checking = Memeriksa pembaruan…
upd-not-checked = Belum diperiksa
# $ago is one of the ago-… texts.
upd-last-checked = Terakhir diperiksa { $ago }
upd-check-now = Periksa sekarang
upd-up-to-date = Heft sudah versi terbaru.
# $error explains why, often in English (network messages).
upd-check-failed = Tidak dapat memeriksa pembaruan: { $error }
upd-check-failing = Pemeriksaan pembaruan terakhir yang berhasil: { $ago }. Yang terbaru gagal: { $error }
upd-new-version = Versi baru tersedia: { $version }
# $done and $total are sizes.
upd-downloading = Mengunduh dan memeriksa tanda tangan… { $done } / { $total }
upd-installed = Versi { $version } terpasang
upd-replaced = Versi yang lebih baru sudah terpasang
upd-restart-hint = Mulai ulang Heft untuk menjalankannya. Folder yang sama akan terbuka lagi.
upd-restart = Mulai ulang
upd-failed = Pembaruan gagal dipasang
upd-release-page = Halaman rilis
# Button: download and install the new version.
upd-install = Perbarui
upd-no-install-build = Dijalankan dari folder build: unduh rilisnya secara manual.
upd-no-install-readonly = Folder program tidak dapat ditulis: unduh rilisnya secara manual.
upd-no-install-bundle = Tidak dijalankan dari Heft.app: unduh rilisnya secara manual.
upd-no-install = Unduh rilisnya secara manual.
upd-download = Unduh
upd-whats-new = Yang baru di Heft { $version }
# Small labels above version numbers.
upd-current-label = Versi saat ini
upd-new-label = Versi baru
upd-no-notes = Tidak ada catatan rilis.
upd-skip = Lewati versi ini
upd-skipped = Dilewati: titik penanda tidak ditampilkan untuk versi ini
upd-auto = Periksa pembaruan secara otomatis
upd-build = Build { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = kunci publik tidak valid: { $error }
upd-err-signature = tanda tangan tidak valid: { $error }
upd-err-signature-text = tanda tangan tidak valid: bukan teks
upd-err-verify = tanda tangan tidak cocok: { $error }
upd-err-manifest = deskripsi rilis tidak valid: { $error }
upd-err-manifest-other = deskripsi rilis ditandatangani untuk file lain
upd-err-address = alamat unduhan tidak dikenali: { $url }
upd-err-file-other = file ditandatangani sebagai file lain
upd-err-too-large = file lebih besar daripada yang tertulis di deskripsi rilis
upd-err-size = yang diunduh { $got } byte, seharusnya { $want }
upd-err-checksum = checksum SHA-256 tidak cocok
upd-err-no-build = rilis ini tidak memiliki build untuk komputer ini
upd-err-move-old = tidak dapat menyingkirkan salinan yang sedang berjalan: { $error }
upd-err-move-new = tidak dapat memasang versi baru ke tempatnya: { $error }
upd-err-archive = arsip yang diunduh tidak berisi Heft.app
# The interface language picker.
lang-label = Bahasa
# First item of the list: follow the system. $name is that language's own name.
lang-system = Sistem ({ $name })
mcp-connect-title = Hubungkan ke agen AI Anda
mcp-connect-hint = Memungkinkan Claude Code, Codex, dan agen lain membaca hasil pindai Heft. Salin teks penyiapan lalu tempel ke agen Anda.
mcp-connect-copy = Salin teks penyiapan
mcp-connect-copied = Disalin. Tempel ke obrolan agen Anda: agen akan menghubungkan Heft sendiri.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Aman
verdict-probably-safe = Cukup aman
# Needs the person to look before deciding.
verdict-review = Periksa dulu
verdict-keep = Simpan
# Heading of the group of findings shown only to explain them.
ai-group-keep = Biarkan saja

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · error
ai-chip-freeable = AI · { $size }
ai-offline-tip = Asisten tidak tersedia. Klik untuk membuka panel temuan
# Title of the panel with the assistant's findings.
ai-insights = Temuan
ai-chat = Obrolan
ai-thinking = Berpikir
# Tool calls made so far in this answer.
ai-steps = { $n } langkah
ai-stop = Berhenti
ai-can-free = Dapat dibebaskan
ai-nothing-yet = Belum ada yang ditandai. Asisten mempelajari hasil pemindaian ini dan menyarankan apa yang aman dihapus; asisten tidak pernah menghapus apa pun sendiri.
# Main button: the standard analysis.
ai-analyze = Analisis disk ini
ai-analyze-via = Bekerja melalui { $via }. Nama folder dan file yang dibacanya dikirim ke sana.
# Under the big number of what can be freed.
ai-safe-and-probably = aman dan cukup aman
ai-what-takes = Yang memakan ruang
ai-selected = { $n } dipilih
ai-trash-selected = Pindahkan ke Recycle Bin…
ai-trash-selected-mac = Pindahkan ke Sampah…
# Card of one finding.
ai-card-folders = { $n } folder
ai-card-after = setelah dihapus:
ai-card-more = + { $n } lainnya yang lebih kecil
ai-card-read-more = Selengkapnya
ai-card-less = Ringkas
ai-card-show = Tampilkan
ai-card-ask = Tanya asisten
ai-card-hide = Sembunyikan
ai-group-hidden = Disembunyikan
ai-card-restore = Tampilkan lagi
# Status texts.
ai-status-offline = asisten tidak tersedia
ai-status-starting = asisten sedang dimulai
ai-status-nokey = tambahkan kunci API DeepSeek di pengaturan asisten
ai-status-nokey-api = tambahkan kunci { $provider } di pengaturan asisten
ai-waiting = Dimulai segera setelah asisten siap
ai-status-failed = gagal menjawab

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Apa yang bisa saya hapus?
ask-space = Apa yang paling banyak memakan ruang?
ask-what-folder = Folder apa ini?
ask-folder = Folder apa ini, dan adakah isinya yang bisa dihapus?
# $title is the name of a finding.
ask-group = Ceritakan lebih lanjut tentang grup “{ $title }”: apa isinya dan apa yang terjadi jika saya menghapusnya?

## The assistant: chat

chat-placeholder = Tanya asisten…
chat-placeholder-queue = Ketik: terkirim setelah jawaban selesai…
chat-untitled = Obrolan tanpa judul
chat-new = Obrolan baru
chat-settings = Pengaturan asisten
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Pengaturan asisten · memori { $pct }%
chat-jump-latest = Ke pesan terbaru
chat-opening = Membuka obrolan…
chat-intro-title = Ada yang bisa dibantu?
chat-intro-body = Asisten melihat hasil pemindaian ini: ukuran folder, jenis file, dan usianya. Asisten hanya memberi rekomendasi; penghapusan selalu lewat klik Anda.
chat-queue-held = Dalam antrean, belum terkirim: jawaban dihentikan
chat-queue-unsent = Dalam antrean, belum terkirim
chat-queue-waiting = Dalam antrean: terkirim setelah jawaban selesai
chat-send = Kirim
# Small button: put the queued message into the running answer.
chat-queue-now = Sekarang
chat-queue-now-tip = Tambahkan ke jawaban yang sedang berjalan
chat-send-tip = Kirim (Enter); Shift+Enter: baris baru
chat-copied = Disalin
chat-stopped = Dihentikan
chat-compacting = Meringkas memori obrolan…
chat-compacted = Memori obrolan diringkas
chat-compact-failed = Tidak dapat meringkas memori obrolan
chat-not-saved = Belum tersimpan ({ $error }). Heft terus mencoba. Jika Anda menutupnya sekarang, obrolan ini atau kunci baru bisa hilang.
chat-open-failed = Obrolan ini tidak dapat dibuka: { $error }
chat-open-elsewhere = Obrolan ini terbuka di jendela Heft lain. Lanjutkan di sana.
chat-changed-elsewhere = Obrolan ini dilanjutkan di jendela Heft lain. Mulai ulang Heft untuk membukanya di sini.
# Labels in the developer details of a tool call.
chat-tool = Alat
chat-request = Permintaan
chat-result = Hasil
chat-no-result = (tanpa hasil)
chat-running = berjalan…
# Error cards in the chat.
err-nokey-title = Asisten memerlukan kunci DeepSeek
err-nokey-body = Tempel kunci Anda di pengaturan asisten; kunci disimpan terenkripsi untuk pengguna ini.
err-nokey-action = Tambahkan kunci
err-network-title = Tidak ada koneksi ke DeepSeek
err-network-body = Permintaan tidak terkirim. Periksa koneksi lalu coba lagi.
err-other-title = Terjadi kesalahan
err-other-body = Asisten tidak dapat menyelesaikan jawaban ini.
err-retry = Coba lagi
err-details = Detail untuk pengembang
err-hide-details = Sembunyikan detail
err-provider-any = penyedia AI
err-nokey-title-api = Asisten memerlukan kunci { $provider }
err-key-refused-title = { $provider } tidak menerima kunci
err-key-refused-body = Tempel kunci yang benar di pengaturan asisten.
err-balance-title = { $provider }: saldo akun habis
err-balance-body = Isi saldo akun di situs web penyedia, lalu coba lagi.
err-balance-action = Isi saldo
err-limit-title = { $who } tidak dapat menjawab sekarang
err-limit-body = Batas pemakaian habis atau layanan sedang sibuk. Tunggu sebentar lalu coba lagi.
err-network-title-api = Tidak ada koneksi ke { $provider }
err-signin-title = { $agent } meminta Anda masuk lagi
err-signin-body = Buka { $agent }, masuk, lalu coba lagi.
err-agent-title = { $agent } tidak dapat menjawab

## The assistant: list of chats and settings

chats-title = Obrolan
chats-removed = Obrolan dihapus dari daftar
chats-undo = Urungkan
chats-empty = Belum ada obrolan
chats-busy = Obrolan lain dapat dibuka setelah jawaban selesai
settings-key = Kunci DeepSeek
settings-key-store-win = Disimpan terenkripsi untuk pengguna Windows ini (DPAPI); tidak pernah ditampilkan lagi atau dikirim ke mana pun selain DeepSeek.
settings-key-store-mac = Disimpan di Keychain macOS Anda; tidak pernah ditampilkan lagi atau dikirim ke mana pun selain DeepSeek.
settings-key-store-other = Disimpan di folder data Heft untuk pengguna ini; tidak pernah dikirim ke mana pun selain DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Kunci tersimpan
settings-key-remove = Hapus kunci
settings-key-save = Simpan
settings-starting = Asisten sedang dimulai…
settings-key-checking = Memeriksa kunci ke DeepSeek…
settings-key-ok = Kunci berfungsi.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = Kunci berfungsi. Saldo: { $balance }
settings-key-rejected = DeepSeek tidak menerima kunci ini. Hapus lalu tempel kunci yang benar.
settings-key-offline = Tidak dapat menghubungi DeepSeek untuk memeriksa kunci; kunci sudah disimpan.
settings-key-no-balance = Kunci berfungsi, tetapi saldo akun habis ({ $balance }). Isi saldo, atau pertanyaan akan gagal.
settings-key-not-stored = Kunci tidak dapat disimpan: { $error }
settings-key-unreadable = Kunci yang disimpan sebelumnya tidak dapat dibaca. Tempel lagi.
settings-key-change-lost = Perubahan terakhir pada kunci API Anda tidak tersimpan ({ $error }) dan akan hilang saat Heft ditutup. Buka pengaturan asisten, hapus kunci, lalu masukkan lagi. Jika macOS meminta akses ke Keychain, izinkan.
settings-key-none = Berfungsi tanpa kunci
settings-key-optional = Kosongkan jika server tidak memerlukan kunci.
settings-engine-failed = Bagian asisten ini tidak dapat dimulai, jadi kunci belum dapat dipakai. Mulai ulang Heft untuk mencoba lagi. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Dapatkan kunci di platform.deepseek.com
settings-model = Model
# How long the model thinks before answering.
settings-reasoning = Penalaran
effort-default = Bawaan
effort-off = Nonaktif
effort-low = Rendah
effort-high = Tinggi
effort-max = Maks
settings-actions = Tindakan
settings-details = Selalu tampilkan detail (permintaan dan hasil)
settings-memory = Memori
# $pct is a whole number of percent.
settings-memory-used = Obrolan ini memakai { $pct }%
settings-memory-hint = Saat memori penuh, asisten meringkas obrolan dengan sendirinya.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Melihat disk secara keseluruhan
act-overview-done = Selesai melihat disk secara keseluruhan
act-list-run = Melihat isi { $path }
act-list-done = Selesai melihat isi { $path }
act-describe-run = Mempelajari { $path }
act-describe-done = Selesai mempelajari { $path }
act-find-run = Mencari { $what }
act-find-done = Selesai mencari { $what }
act-find-files-run = Mencari file
act-find-files-done = Selesai mencari file
act-detect-run = Memeriksa cache, hasil build, dan file sementara
act-detect-done = Selesai memeriksa cache, hasil build, dan file sementara
act-query-run = Menghitung dari hasil pemindaian
act-query-done = Selesai menghitung dari hasil pemindaian
act-look-run = Melihat peta { $path }
act-look-done = Selesai melihat peta { $path }
act-look-disk-run = Melihat peta disk
act-look-disk-done = Selesai melihat peta disk
act-image-run = Mempelajari gambar
act-image-done = Selesai mempelajari gambar
act-apps-run = Memeriksa program yang terpasang
act-apps-done = Selesai memeriksa program yang terpasang
act-web-search-run = Mencari di web: “{ $query }”
act-web-search-done = Selesai mencari di web: “{ $query }”
act-web-read-run = Membaca { $host }
act-web-read-done = Selesai membaca { $host }
act-flag-run = Menandai: { $title }
act-flag-done = Selesai menandai: { $title }
act-unflag-run = Menghapus tanda: { $title }
act-unflag-done = Selesai menghapus tanda: { $title }
act-highlight-run = Menyorot { $path }
act-highlight-done = Selesai menyorot { $path }
act-summary-run = Menulis ringkasan
act-summary-done = Selesai menulis ringkasan
act-tip-run = Menulis saran
act-tip-done = Selesai menulis saran
act-clear-run = Menghapus tanda saya
act-clear-done = Selesai menghapus tanda saya
act-skill-run = Membuka panduan analisis disk
act-skill-done = Selesai membuka panduan analisis disk
act-read-run = Membaca file
act-read-done = Selesai membaca file
# $name is a tool's technical name.
act-other-run = Bekerja…
act-other-done = Selesai menjalankan { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Gagal: { $action }
act-thinking-run = Berpikir…
act-thinking-done = Selesai berpikir
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n } tindakan

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Hasil build
detect-build-consequence = dibuat ulang oleh build berikutnya dari proyek itu; build pertama lebih lambat
detect-deps-title = Dependensi proyek (node_modules, venv)
detect-deps-consequence = dipulihkan dengan npm install atau pip install di proyek itu
detect-pkg-cache-title = Cache pengelola paket
detect-pkg-cache-consequence = paket diunduh lagi saat dibutuhkan
detect-app-cache-title = Cache browser dan aplikasi
detect-app-cache-consequence = dibuat ulang oleh aplikasi; tutup aplikasinya dulu
detect-temp-title = File sementara
detect-temp-consequence = tidak ada; file yang sedang dipakai dilewati
detect-logs-title = File log
detect-logs-consequence = hanya diperlukan untuk mencari penyebab masalah
detect-dumps-title = Dump crash
detect-dumps-consequence = hanya pengembang yang menganalisis crash lama yang membutuhkannya
detect-old-downloads-title = Installer dan citra disk lama di Downloads
detect-old-downloads-consequence = unduh lagi jika perlu memasang ulang
detect-big-old-title = File besar yang tidak dibuka selama lebih dari setahun
detect-big-old-consequence = tergantung filenya: periksa satu per satu
detect-extra-copies-title = File besar yang tampak seperti salinan tambahan
detect-extra-copies-consequence = satu salinan dari masing-masing tetap ada; hanya nama dan ukuran yang dibandingkan, jadi buka file sebelum Anda menghapusnya
detect-last-copies-consequence = untuk beberapa di antaranya Heft tidak menemukan salinan yang akan tersisa; hanya nama dan ukuran yang dibandingkan, jadi pastikan Anda punya salinan lain sebelum menghapusnya
detect-old-archives-title = Arsip lama di Downloads
detect-old-archives-consequence = mungkin satu-satunya salinan foto, cadangan, atau pekerjaan: lihat isinya dulu
detect-win-update-title = Pembaruan Windows yang sudah diunduh
detect-win-update-consequence = Windows mengunduh lagi pembaruan yang masih diperlukannya
detect-recycle-title = Recycle Bin
detect-recycle-title-mac = Sampah
detect-recycle-consequence = file yang dihapus tidak dapat dipulihkan lagi
detect-system-files-title = File hibernasi dan file paging
detect-system-files-consequence = dikelola oleh sistem; perkecil lewat pengaturan sistem, jangan pernah dihapus
detect-models-title = Bobot model AI
detect-models-consequence = model harus diunduh lagi (sering kali berukuran banyak GB)
detect-vm-title = Mesin virtual dan disk Docker
detect-vm-consequence = semua isi mesin virtual atau container akan hilang
detect-games-title = Pustaka game
detect-games-consequence = game harus diunduh lagi; copot pemasangannya lewat launcher
detect-old-system-title = Instalasi Windows sebelumnya
detect-old-system-consequence = Anda tidak bisa lagi kembali ke Windows sebelumnya; hapus lewat Pembersihan Disk
detect-backups-title = Cadangan perangkat
detect-backups-consequence = cadangan hilang; simpan yang terbaru
detect-other-title = Lainnya

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Hasil build Rust
demo-rust-reason = File hasil kompilasi proyek Rust (folder target di samping Cargo.toml). Cargo menulisnya pada setiap build dan selalu bisa membuatnya lagi; cache inkremental terus membesar tanpa batas selama berbulan-bulan.
demo-rust-consequence = dibuat ulang pada cargo build berikutnya, yang sekali itu berjalan lebih lama
demo-tools-title = Cache alat
demo-tools-reason = Cache Python, test runner, dan bundler web. Setiap alat mengisinya lagi pada proses berikutnya.
demo-tools-consequence = proses pertama tiap alat sedikit lebih lambat
demo-node-title = Dependensi Node.js
demo-node-reason = Paket npm terpasang dari proyek JavaScript. npm install memulihkannya dari package-lock.json, tetapi proyek lama mungkin tidak lagi bisa dipasang dengan mulus.
demo-node-consequence = jalankan npm install di proyek sebelum mengerjakannya lagi
demo-venv-title = Virtual environment Python
demo-venv-reason = Instalasi Python terpisah beserta paket proyek. Dapat dibuat ulang dari requirements atau pyproject, dengan konsekuensi mengunduh lagi.
demo-venv-consequence = buat ulang dengan uv sync atau pip install -r requirements.txt
demo-dist-title = Hasil build dan rilis
demo-dist-reason = Folder yang biasanya berisi file hasil generate, tetapi kadang menyimpan satu-satunya salinan build rilis. Lihat isinya sebelum menghapus.
demo-dist-consequence = dibuat ulang oleh build proyek, jika masih bisa di-build
demo-git-title = Riwayat Git
demo-git-reason = Seluruh riwayat setiap repositori. Jika dihapus, semua commit yang belum di-push ke mana pun akan hilang.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } dari folder ini
demo-summary-build = Hasil build dan dependensi dari { $n } proyek, tersebar di banyak folder
demo-largest-label = file terbesar
demo-largest-note = File tunggal terbesar dalam pemindaian ini.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Menjalankan cargo clean di setiap proyek akan membebaskannya.
demo-tip-sort = Beralih ke “Di disk” untuk melihat apa yang sebenarnya memakai disk.
demo-status = memeriksa cache di AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = Asisten berjalan melalui
settings-via-auto = Otomatis
settings-via-auto-hint = Kunci yang disimpan di sini diutamakan; tanpa kunci, Claude Code atau Codex jika terpasang dan sudah masuk.
settings-via-key = Kunci API
settings-via-detecting = mencari…
settings-via-missing = tidak terpasang
settings-via-signed-out = belum masuk
settings-agent-model = Model
settings-agent-default = bawaan agen
settings-recommended = disarankan
settings-agent-other = Model lain (Enter untuk memakai)
settings-agent-note = Berjalan dengan langganan { $agent } Anda dan batasnya. Heft hanya memberinya alat sendiri dan pencarian web: tanpa perintah, tanpa file, tidak ada yang dihapus.
settings-provider = Penyedia
settings-provider-custom = Kompatibel dengan OpenAI
settings-api-base = Alamat (base URL), Enter untuk menyimpan
settings-api-base-bad = Alamat ini tidak dapat dipakai. Mulai dengan https://. Alamat http:// hanya berfungsi untuk komputer ini dan jaringan lokal Anda.
settings-api-base-missing = Ketik alamat server terlebih dahulu, misalnya http://localhost:11434/v1.
settings-api-model = Model, Enter untuk menyimpan
settings-api-key = Kunci { $provider }
settings-api-key-store-win = Disimpan terenkripsi untuk pengguna Windows ini (DPAPI); tidak pernah ditampilkan lagi atau dikirim ke mana pun selain { $provider }.
settings-api-key-store-mac = Disimpan di Keychain macOS Anda; tidak pernah ditampilkan lagi atau dikirim ke mana pun selain { $provider }.
settings-api-key-store-other = Disimpan di folder data Heft untuk pengguna ini; tidak pernah dikirim ke mana pun selain { $provider }.
settings-api-key-checking = Memeriksa kunci ke { $provider }…
settings-api-key-rejected = { $provider } tidak menerima kunci ini. Hapus lalu tempel kunci yang benar.
settings-api-key-offline = Tidak dapat menghubungi { $provider } untuk memeriksa kunci; kunci sudah disimpan.
settings-api-key-get = Dapatkan kunci { $provider }
err-nokey-agents = Atau pasang Claude Code atau Codex lalu masuk: asisten akan memakainya tanpa kunci.
settings-via-unsupported = tidak didukung
agent-unsupported = Instalasi { $agent } ini tidak didukung: Heft tidak dapat membatasinya. Perbarui atau pilih opsi lain di pengaturan asisten.
settings-models-refresh = Muat ulang daftar
settings-models-refreshing = memperbarui daftar…
settings-models-more = Model lain: { $n }. Cari di bawah (Enter untuk memilih)
settings-model-use = Gunakan “{ $name }”
drive-reading = Membaca…
drive-unavailable = Tidak tersedia saat ini
opening-folder = Membuka { $path }…
elev-failed = Akses administrator tidak dapat dimulai. Coba lagi
elev-restart = Mulai ulang Heft untuk menyelesaikan pembaruan, lalu coba lagi
item-gone = Item ini sudah tidak ada di disk. Item ini dihapus dari daftar
remove-admin-title = Perlu hak administrator
remove-admin-trash = Windows tidak mengizinkan Heft menghapus ini tanpa hak administrator. Pindahkan ke Recycle Bin sebagai administrator?
remove-admin-delete = Windows tidak mengizinkan Heft menghapus ini tanpa hak administrator. Hapus permanen sebagai administrator? Tindakan ini tidak dapat dibatalkan.
remove-admin-ok = Hapus sebagai administrator
remove-other-disk = Tidak dihapus: folder ini mengarah ke disk lain atau folder sistem, dan semua isinya akan terhapus. Heft tidak menghitung isinya
refused-bin-name = Windows tidak dapat memasukkan ini ke Recycle Bin karena namanya atau nama folder tempatnya berada. Untuk menghapusnya, klik kanan lalu pilih “Delete permanently”
refused-shell-name = Windows tidak dapat membuka ini: namanya, atau nama folder tempatnya berada, diakhiri titik atau spasi atau dicadangkan oleh sistem
refused-unclear-name = nama berisi karakter yang tidak dapat ditangani Windows, atau tidak dapat dibedakan dari item lain di sini. Tidak ada yang diubah
refused-mount = disk lain terhubung di dalam folder ini: { $path }. Lepaskan dulu, jika tidak semua isinya akan terhapus
refused-mac-trash = { $error } Jika macOS tidak mengizinkan Heft menghapus item ini, pindahkan ke Sampah di Finder
err-setup-title = Asisten tidak dapat dimulai
err-setup-settings = Buka pengaturan
agent-missing = { $agent } tidak ditemukan di komputer ini. Pasang dan masuk, lalu coba lagi, atau pilih opsi lain di pengaturan.
agent-signed-out = { $agent } belum masuk. Buka { $agent } sekali dan masuk, lalu coba lagi, atau pilih opsi lain di pengaturan.
snapshot-lost = folder tidak tersedia
snapshot-lost-tip = Folder tidak dapat dibaca: drive-nya mungkin terputus. Hubungkan lalu tekan F5; sampai saat itu hasil pemindaian terakhir ditampilkan.
remove-size-folder = { $size } di disk, { $n } file
remove-warn-system = Sistem dan program Anda memerlukan folder ini. Tanpanya, keduanya mungkin berhenti berfungsi.
remove-warn-system-file = Sistem mengelola file ini sendiri. Jangan hapus secara manual.
remove-warn-git = Ini menyimpan riwayat sebuah proyek. Pekerjaan yang belum diunggah ke tempat lain akan hilang.
remove-warn-browser = Bookmark, kata sandi, riwayat, dan data login browser disimpan di sini.
remove-warn-installer = Program yang terpasang memerlukan ini untuk diperbaiki, diperbarui, atau dicopot.
remove-warn-keep = Heft menyarankan agar folder ini dipertahankan: masih ada yang memerlukannya.
remove-binned = { $size } dipindahkan ke Recycle Bin. Ruangnya baru bebas setelah Recycle Bin dikosongkan.
remove-binned-mac = { $size } dipindahkan ke Sampah. Ruangnya baru bebas setelah Sampah dikosongkan.
remove-bin-open = Buka Recycle Bin
remove-bin-open-mac = Buka Sampah
remove-bin-refuse = Ini sudah ada di Recycle Bin. Kosongkan Recycle Bin untuk membebaskan ruang.
remove-bin-refuse-mac = Ini sudah ada di Sampah. Kosongkan Sampah untuk membebaskan ruang.
ai-bin-hint = Kosongkan Recycle Bin untuk membebaskan ruang ini.
ai-bin-hint-mac = Kosongkan Sampah untuk membebaskan ruang ini.
remove-failed = Tidak dihapus: { $n } dari { $total }
remove-partial = sebagian filenya mungkin sudah terhapus ({ $error }). Pindai ulang untuk melihat sisanya.
remove-at-least = setidaknya { $size }
remove-uncounted-warning = Heft belum menghitung semua isinya: yang akan dihapus lebih banyak daripada yang ditampilkan.
refused-protected = ini satu disk utuh, atau berisi Windows, program yang terpasang, atau profil pengguna. Heft tidak menghapusnya sebagai administrator. Tidak ada yang diubah
remove-admin-needed = Item yang memerlukan hak administrator untuk dihapus: { $n }
remove-admin-continue = Lanjutkan…
remove-failed-internal = kesalahan internal
ai-removing = Menghapus { $n } dari { $total }…
close-removing = Masih menghapus { $n } item. Heft akan ditutup setelah selesai. Tutup lagi untuk menutup sekarang.
restart-removing = Masih menghapus { $n } item. Heft akan dimulai ulang setelah selesai.
