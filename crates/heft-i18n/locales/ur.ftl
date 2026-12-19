### Heft — English, the source language. Every other file has the same keys.
### Format: Fluent (https://projectfluent.org). How to translate: docs/TRANSLATING.md.
### { $name } is a placeholder: keep it as is, move it where your language needs it.
### Plurals: { $n -> [one] … *[other] … } with your language's CLDR forms; tools/check-locales says which.

## Numbers, sizes, dates

# Size units (binary: 1 KB = 1024 B). Short, as in file managers.
unit-b = بائٹ
unit-kb = کے بی
unit-mb = ایم بی
unit-gb = جی بی
unit-tb = ٹی بی
# Toolbar button: pick the unit for each value by itself.
unit-auto = خودکار
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }-{ $m }-{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}سیکنڈ
# How long ago something happened.
ago-now = ابھی ابھی
ago-min = { $n } منٹ پہلے
ago-hours = { $n } گھنٹے پہلے
ago-days = { $n ->
    [one] { $n } دن پہلے
   *[other] { $n } دن پہلے
}

## Common words

# Button in confirmation dialogs.
cancel = منسوخ کریں
# Tooltip of an × button that closes a panel.
close = بند کریں
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = فائل ایکسپلورر میں دکھائیں
reveal-finder = فائنڈر میں دکھائیں

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = ڈرائیوز
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = فولڈر منتخب کریں…
toolbar-scan-parent = بالائی فولڈر اسکین کریں
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = روکیں
toolbar-rescan = دوبارہ اسکین کریں
toolbar-show-files = درخت میں فائلیں دکھائیں
toolbar-treemap = ٹری میپ
toolbar-findings-only = صرف معاون کی نشاندہیاں دکھائیں
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = ایڈمنسٹریٹر
toolbar-admin-waiting = منظوری کا انتظار…
toolbar-admin-tip = پابندی والے فولڈرز دوبارہ شروع کیے بغیر پڑھیں
search-placeholder = نام تلاش کریں

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = سائز
# Space the files really take on the disk (clusters), not their length.
mode-allocated = ڈسک پر
mode-files = فائلیں
mode-percent = فیصد

# Tabs above the table.
tab-tree = درخت
tab-top-files = بڑی فائلیں
tab-extensions = ایکسٹینشنز

## Table columns (narrow: about 12 characters)

col-name = نام
col-size = سائز
col-allocated = ڈسک پر
col-files = فائلیں
col-folders = فولڈرز
# Share of the parent folder, drawn as a bar.
col-percent = بالائی کا فیصد
col-modified = ترمیم شدہ
col-path = راستہ
col-extension = ایکسٹینشن

table-scanning = اسکین جاری ہے…
table-unreadable = یہ فولڈر پڑھا نہیں جا سکا
table-unreadable-hint = ایڈمنسٹریٹر کے طور پر دوبارہ کوشش کریں
table-no-match = تلاش سے کچھ نہیں ملا
table-empty = یہ فولڈر خالی ہے
# Next to a row while it is being moved to the trash or deleted.
table-deleting = حذف ہو رہا ہے…
panel-after-scan = اسکین مکمل ہونے پر دستیاب ہوگا
panel-empty = یہاں دکھانے کو کچھ نہیں

## File types (legend of the map, the Extensions tab)

type-video = ویڈیو
type-audio = آڈیو
type-images = تصاویر
type-archives = آرکائیوز
type-documents = دستاویزات
type-code = کوڈ اور متن
type-programs = پروگرام
type-data = ڈیٹا بیس اور ڈسکیں
type-models = اے آئی ماڈلز
type-system = سسٹم
type-other = دیگر

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = نمایاں
map-folder = فولڈر
# A block that joins many small files and folders.
map-small-items = چھوٹی اشیا
map-items = { $n ->
    [one] { $n } شے
   *[other] { $n } اشیا
}
# $share is a percentage like "12.5 %".
map-share = نقشے کا { $share } حصہ

## Status bar

status-scanning = اسکین جاری
status-stopped = رکا ہوا
status-done = مکمل
# Short labels before numbers: "Files 682,904".
status-files = فائلیں
status-folders = فولڈرز
status-size = سائز
status-allocated = ڈسک پر
status-time = وقت
# Scan speed.
status-rate = { $n } فائلیں/سیکنڈ
elev-waiting = ایڈمنسٹریٹر کی منظوری کا انتظار…
elev-queued = اسکین ختم ہونے پر پابندی والے فولڈرز پڑھے جائیں گے
elev-reading = پابندی والے فولڈرز پڑھے جا رہے ہیں…
elev-done = پابندی والے فولڈرز پڑھ لیے گئے
elev-declined = ایڈمنسٹریٹر کی رسائی مسترد کر دی گئی
# Folders the scan was not allowed to read.
denied-count = { $n } تک رسائی نہیں
denied-hint-mac = سسٹم سیٹنگز › پرائیویسی اور سیکیورٹی میں «مکمل ڈسک رسائی» کی اجازت دیں، پھر ان فولڈرز کو دوبارہ پڑھنے کے لیے کلک کریں
denied-hint-reread = ان فولڈرز کو دوبارہ پڑھنے کے لیے کلک کریں
denied-hint-admin = انہیں ایڈمنسٹریٹر کے طور پر، دوبارہ شروع کیے بغیر، پڑھنے کے لیے کلک کریں
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $total } میں سے { $free } خالی

## Start screen

start-title = جگہ کون گھیر رہا ہے؟
start-subtitle = ڈسک چنیں، فولڈر منتخب کریں یا یہاں گھسیٹ کر چھوڑیں
start-volumes = ڈسکیں
start-recent = حالیہ فولڈرز

## Context menu of a row

menu-open = کھولیں
menu-copy-path = راستہ کاپی کریں
menu-scan-folder = یہ فولڈر اسکین کریں
menu-ask-ai = اس فولڈر کے بارے میں معاون سے پوچھیں
menu-trash = ری سائیکل بن میں منتقل کریں
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = ٹریش میں منتقل کریں
menu-delete = ہمیشہ کے لیے حذف کریں

## Removing files

remove-trash-title = ری سائیکل بن میں منتقل کریں؟
remove-trash-title-mac = ٹریش میں منتقل کریں؟
remove-delete-title = ہمیشہ کے لیے حذف کریں؟
# Dialog buttons.
remove-trash-ok = ری سائیکل بن میں منتقل کریں
remove-trash-ok-mac = ٹریش میں منتقل کریں
remove-delete-ok = حذف کریں
remove-cannot-undo = اسے واپس نہیں کیا جا سکتا۔
remove-self-warning = اس میں خود Heft شامل ہے۔ ہٹانے کے بعد Heft کام کرنا بند کر دے گا۔
remove-nothing = ہٹانے کو کچھ نہیں: یہ راستے اب اسکین میں موجود نہیں
remove-items = { $n ->
    [one] { $n } شے
   *[other] { $n } اشیا
}
# A notification; $error is the system's message, usually in English.
op-failed = کام نہیں ہو سکا: { $error }
internal-error = اندرونی خرابی: { $error }۔ Heft کام کرتا رہے گا؛ تفصیل { $log } میں ہے

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = اسنیپ شاٹ · { $age }
snapshot-updating = تازہ ہو رہا ہے…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = یہ { $when } کے اسنیپ شاٹ سے دکھایا گیا ہے۔
snapshot-refreshing = نیا اسکین پس منظر میں چل رہا ہے اور مکمل ہونے پر اسے بدل دے گا۔
snapshot-rescan = تازہ ترین کرنے کے لیے دوبارہ اسکین کریں۔
snapshot-offer = تجزیے والے فولڈرز میں ڈسک بدل گئی ہے۔ کیا تجزیہ اپ ڈیٹ کریں؟
# Button.
snapshot-offer-update = اپ ڈیٹ کریں

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = بلڈ { $build } · ایپ کے بارے میں اور اپ ڈیٹس
version-new-tip = نیا ورژن دستیاب ہے: { $version }
# Small button in the title bar.
version-restart = نیا ورژن دستیاب ہے: دوبارہ شروع کریں

## About and updates (the window opened by a click on the version)

upd-stable = مستحکم
upd-dev-build = ڈویلپمنٹ بلڈ
# $kind is upd-stable or upd-dev-build.
upd-current = موجودہ ورژن { $version } · { $kind }
upd-checking = اپ ڈیٹس کی جانچ ہو رہی ہے…
upd-not-checked = ابھی جانچ نہیں ہوئی
# $ago is one of the ago-… texts.
upd-last-checked = آخری جانچ { $ago }
upd-check-now = ابھی جانچیں
upd-up-to-date = آپ کے پاس Heft کا تازہ ترین ورژن ہے۔
# $error explains why, often in English (network messages).
upd-check-failed = اپ ڈیٹس کی جانچ نہیں ہو سکی: { $error }
upd-new-version = نیا ورژن دستیاب ہے: { $version }
# $done and $total are sizes.
upd-downloading = ڈاؤن لوڈ اور دستخط کی جانچ جاری ہے… { $done } / { $total }
upd-installed = ورژن { $version } انسٹال ہو گیا
upd-restart-hint = اسے چلانے کے لیے Heft دوبارہ شروع کریں۔ وہی فولڈر دوبارہ کھلے گا۔
upd-restart = دوبارہ شروع کریں
upd-failed = اپ ڈیٹ انسٹال نہیں ہوئی
upd-release-page = ریلیز کا صفحہ
# Button: download and install the new version.
upd-install = اپ ڈیٹ کریں
upd-no-install-build = ایپ بلڈ فولڈر سے چلائی گئی ہے: ریلیز خود ڈاؤن لوڈ کریں۔
upd-no-install-readonly = پروگرام فولڈر میں لکھا نہیں جا سکتا: ریلیز خود ڈاؤن لوڈ کریں۔
upd-no-install-bundle = ایپ Heft.app سے نہیں چلائی گئی: ریلیز خود ڈاؤن لوڈ کریں۔
upd-no-install = ریلیز خود ڈاؤن لوڈ کریں۔
upd-download = ڈاؤن لوڈ کریں
upd-whats-new = ورژن { $version } میں نیا کیا ہے
# Small labels above version numbers.
upd-current-label = موجودہ ورژن
upd-new-label = نیا ورژن
upd-no-notes = ریلیز نوٹس موجود نہیں۔
upd-skip = یہ ورژن چھوڑ دیں
upd-skipped = چھوڑ دیا گیا: اس ریلیز کے لیے ورژن پر نشان نہیں آئے گا
upd-auto = اپ ڈیٹس خود بخود جانچیں
upd-build = بلڈ { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = غلط عوامی کلید: { $error }
upd-err-signature = غلط دستخط: { $error }
upd-err-signature-text = غلط دستخط: متن نہیں ہے
upd-err-verify = دستخط مطابقت نہیں رکھتا: { $error }
upd-err-manifest = ریلیز کی تفصیل درست نہیں: { $error }
upd-err-manifest-other = ریلیز کی تفصیل پر کسی اور فائل کے لیے دستخط ہیں
upd-err-address = ڈاؤن لوڈ کا غیر متوقع پتہ { $url }
upd-err-file-other = فائل پر کسی اور فائل کے طور پر دستخط ہیں
upd-err-too-large = فائل ریلیز کی تفصیل میں بتائے گئے سائز سے بڑی ہے
upd-err-size = { $got } بائٹ ڈاؤن لوڈ ہوئے، توقع { $want } کی تھی
upd-err-checksum = چیک سم (SHA-256) مطابقت نہیں رکھتا
upd-err-no-build = اس ریلیز میں اس کمپیوٹر کے لیے بلڈ موجود نہیں
upd-err-move-old = چل رہی کاپی کو الگ نہیں کیا جا سکا: { $error }
upd-err-move-new = نیا ورژن اپنی جگہ پر نہیں رکھا جا سکا: { $error }
upd-err-archive = ڈاؤن لوڈ کیے گئے آرکائیو میں Heft.app موجود نہیں
# The interface language picker.
lang-label = زبان
# First item of the list: follow the system. $name is that language's own name.
lang-system = سسٹم ({ $name })
mcp-connect-title = اپنے اے آئی ایجنٹ سے جوڑیں
mcp-connect-hint = Claude Code، Codex اور دوسرے ایجنٹ Heft کے اسکین پڑھ سکیں گے۔ سیٹ اپ ٹیکسٹ کاپی کریں اور اپنے ایجنٹ میں پیسٹ کریں۔
mcp-connect-copy = سیٹ اپ ٹیکسٹ کاپی کریں
mcp-connect-copied = کاپی ہو گیا۔ اسے اپنے ایجنٹ کی چیٹ میں پیسٹ کریں: وہ خود Heft سے جڑ جائے گا۔

## The assistant: verdicts (how safe removing something is)

verdict-safe = محفوظ
verdict-probably-safe = غالباً محفوظ
# Needs the person to look before deciding.
verdict-review = پہلے جانچیں
verdict-keep = رکھیں
# Heading of the group of findings shown only to explain them.
ai-group-keep = جیسا ہے ویسا رہنے دیں

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = اے آئی
ai-chip-error = اے آئی · خرابی
ai-chip-freeable = اے آئی · { $size }
ai-offline-tip = معاون دستیاب نہیں۔ نشاندہیوں کا پینل کھولنے کے لیے کلک کریں
# Title of the panel with the assistant's findings.
ai-insights = نشاندہیاں
ai-chat = گفتگو
ai-thinking = غور جاری ہے
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } قدم
   *[other] { $n } قدم
}
ai-stop = روکیں
ai-can-free = خالی کی جا سکتی ہے
ai-nothing-yet = ابھی کوئی نشاندہی نہیں ہے۔ معاون اس اسکین کو دیکھ کر بتاتا ہے کہ کیا ہٹانا محفوظ ہے؛ وہ خود کچھ حذف نہیں کرتا۔
# Main button: the standard analysis.
ai-analyze = اس ڈسک کا تجزیہ کریں
# Under the big number of what can be freed.
ai-safe-and-probably = محفوظ اور غالباً محفوظ
ai-what-takes = جگہ کون گھیر رہا ہے
ai-selected = { $n ->
    [one] { $n } منتخب
   *[other] { $n } منتخب
}
ai-trash-selected = ری سائیکل بن میں منتقل کریں…
ai-trash-selected-mac = ٹریش میں منتقل کریں…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } فولڈر
   *[other] { $n } فولڈرز
}
ai-card-after = ہٹانے کے بعد:
ai-card-more = { $n ->
    [one] مزید { $n } چھوٹا
   *[other] مزید { $n } چھوٹے
}
ai-card-show = دکھائیں
ai-card-ask = معاون سے پوچھیں
ai-card-hide = چھپائیں
# Status texts.
ai-status-offline = معاون دستیاب نہیں
ai-status-starting = معاون شروع ہو رہا ہے
ai-status-nokey = معاون کی سیٹنگز میں DeepSeek API کلید شامل کریں
ai-status-failed = جواب مکمل نہیں ہو سکا

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = کیا حذف کیا جا سکتا ہے؟
ask-space = سب سے زیادہ جگہ کیا گھیر رہا ہے؟
ask-what-folder = یہ فولڈر کیا ہے؟
ask-folder = یہ فولڈر کیا ہے، اور کیا اس میں سے کچھ ہٹایا جا سکتا ہے؟
# $title is the name of a finding.
ask-group = مجھے گروپ “{ $title }” کے بارے میں مزید بتائیں: اس میں کیا ہے اور اسے ہٹانے سے کیا ہوگا؟

## The assistant: chat

chat-placeholder = معاون سے پوچھیں…
chat-placeholder-queue = لکھیں: جواب کے بعد بھیجا جائے گا…
chat-untitled = بے نام گفتگو
chat-new = نئی گفتگو
chat-settings = معاون کی سیٹنگز
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = معاون کی سیٹنگز · میموری { $pct }%
chat-jump-latest = تازہ ترین پر جائیں
chat-opening = گفتگو کھل رہی ہے…
chat-intro-title = کیسے مدد کروں؟
chat-intro-body = معاون اس اسکین کو دیکھتا ہے: فولڈرز کے سائز، فائلوں کی اقسام اور ان کی عمر۔ وہ صرف سفارش کرتا ہے؛ حذف کرنا ہمیشہ آپ کے کلک سے ہوتا ہے۔
chat-queue-held = قطار میں ہے، بھیجا نہیں گیا: جواب روک دیا گیا تھا
chat-queue-waiting = قطار میں ہے: جواب کے بعد بھیجا جائے گا
chat-send = بھیجیں
# Small button: put the queued message into the running answer.
chat-queue-now = ابھی
chat-queue-now-tip = اسے موجودہ جواب میں شامل کریں
chat-send-tip = بھیجیں (Enter)؛ نئی سطر: Shift+Enter
chat-copied = کاپی ہو گیا
chat-stopped = روک دیا گیا
chat-compacting = گفتگو کی میموری مختصر کی جا رہی ہے…
chat-compacted = گفتگو کی میموری مختصر کر دی گئی
chat-compact-failed = گفتگو کی میموری مختصر نہیں ہو سکی
# Labels in the developer details of a tool call.
chat-tool = ٹول
chat-request = درخواست
chat-result = نتیجہ
chat-no-result = (کوئی نتیجہ نہیں)
chat-running = جاری ہے…
# Error cards in the chat.
err-nokey-title = معاون کو DeepSeek کلید چاہیے
err-nokey-body = معاون کی سیٹنگز میں اپنی کلید پیسٹ کریں؛ یہ اس صارف کے لیے خفیہ کاری کے ساتھ محفوظ ہوتی ہے۔
err-nokey-action = کلید شامل کریں
err-network-title = کنکشن نہیں بن سکا: DeepSeek
err-network-body = درخواست پوری نہیں ہو سکی۔ کنکشن دیکھیں اور دوبارہ کوشش کریں۔
err-other-title = کچھ غلط ہو گیا
err-other-body = معاون یہ جواب مکمل نہیں کر سکا۔
err-retry = دوبارہ کوشش کریں
err-details = ڈویلپرز کے لیے تفصیل
err-hide-details = تفصیل چھپائیں

## The assistant: list of chats and settings

chats-title = گفتگوئیں
chats-removed = گفتگو فہرست سے ہٹا دی گئی
chats-undo = واپس کریں
chats-empty = ابھی کوئی گفتگو نہیں
chats-busy = جواب مکمل ہونے پر دوسری گفتگوئیں کھلیں گی
settings-key = کلید برائے DeepSeek
settings-key-store-win = اس Windows صارف کے لیے خفیہ کاری کے ساتھ محفوظ (DPAPI)؛ دوبارہ نہیں دکھائی جاتی اور DeepSeek کے سوا کہیں نہیں بھیجی جاتی۔
settings-key-store-mac = آپ کی macOS کی چین (Keychain) میں محفوظ؛ دوبارہ نہیں دکھائی جاتی اور DeepSeek کے سوا کہیں نہیں بھیجی جاتی۔
settings-key-store-other = اس صارف کے لیے Heft کے ڈیٹا فولڈر میں محفوظ؛ DeepSeek کے سوا کہیں نہیں بھیجی جاتی۔
# Followed by the last four characters of the key.
settings-key-saved = کلید محفوظ ہو گئی
settings-key-remove = کلید ہٹائیں
settings-key-save = محفوظ کریں
settings-starting = معاون شروع ہو رہا ہے…
settings-key-checking = کلید کی جانچ ہو رہی ہے (DeepSeek)…
settings-key-ok = کلید کام کر رہی ہے۔
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = کلید کام کر رہی ہے۔ بیلنس: { $balance }
settings-key-rejected = یہ کلید DeepSeek نے قبول نہیں کی۔ اسے ہٹا کر درست کلید پیسٹ کریں۔
settings-key-offline = کلید کی جانچ کے لیے DeepSeek تک رسائی نہیں ہو سکی؛ کلید محفوظ ہے۔
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = کلید حاصل کریں: platform.deepseek.com
settings-model = ماڈل
# How long the model thinks before answering.
settings-reasoning = استدلال
effort-default = ڈیفالٹ
effort-off = بند
effort-low = کم
effort-high = زیادہ
effort-max = انتہائی
settings-actions = اقدامات
settings-details = تفصیل ہمیشہ دکھائیں (درخواستیں اور نتائج)
settings-memory = میموری
# $pct is a whole number of percent.
settings-memory-used = یہ گفتگو { $pct }% استعمال کر رہی ہے
settings-memory-hint = بھر جانے پر معاون گفتگو کو خود مختصر کر دیتا ہے۔

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = پوری ڈسک کا جائزہ لیا جا رہا ہے
act-overview-done = پوری ڈسک کا جائزہ لیا گیا
act-list-run = اندر دیکھا جا رہا ہے: { $path }
act-list-done = اندر دیکھا گیا: { $path }
act-describe-run = مطالعہ جاری ہے: { $path }
act-describe-done = مطالعہ کیا گیا: { $path }
act-find-run = تلاش جاری ہے: { $what }
act-find-done = تلاش مکمل ہوئی: { $what }
act-find-files-run = فائلیں تلاش کی جا رہی ہیں
act-find-files-done = فائلیں تلاش کی گئیں
act-detect-run = کیشے، بلڈ اور عارضی فائلیں جانچی جا رہی ہیں
act-detect-done = کیشے، بلڈ اور عارضی فائلیں جانچی گئیں
act-query-run = اسکین پر حساب لگایا جا رہا ہے
act-query-done = اسکین پر حساب لگایا گیا
act-look-run = نقشہ دیکھا جا رہا ہے: { $path }
act-look-done = نقشہ دیکھا گیا: { $path }
act-look-disk-run = ڈسک کا نقشہ دیکھا جا رہا ہے
act-look-disk-done = ڈسک کا نقشہ دیکھا گیا
act-image-run = تصویر کا مطالعہ جاری ہے
act-image-done = تصویر کا مطالعہ کیا گیا
act-apps-run = انسٹال شدہ پروگرام جانچے جا رہے ہیں
act-apps-done = انسٹال شدہ پروگرام جانچے گئے
act-web-search-run = ویب پر تلاش جاری ہے: “{ $query }”
act-web-search-done = ویب پر تلاش مکمل ہوئی: “{ $query }”
act-web-read-run = صفحہ پڑھا جا رہا ہے: { $host }
act-web-read-done = صفحہ پڑھا گیا: { $host }
act-flag-run = نشاندہی کی جا رہی ہے: { $title }
act-flag-done = نشاندہی کی گئی: { $title }
act-unflag-run = نشاندہی ہٹائی جا رہی ہے: { $title }
act-unflag-done = نشاندہی ہٹا دی گئی: { $title }
act-highlight-run = نمایاں کیا جا رہا ہے: { $path }
act-highlight-done = نمایاں کیا گیا: { $path }
act-summary-run = خلاصہ لکھا جا رہا ہے
act-summary-done = خلاصہ لکھ دیا گیا
act-tip-run = مشورہ لکھا جا رہا ہے
act-tip-done = مشورہ درج کیا گیا
act-clear-run = میرے نشان صاف کیے جا رہے ہیں
act-clear-done = میرے نشان صاف کر دیے گئے
act-skill-run = ڈسک تجزیے کی رہنمائی کھولی جا رہی ہے
act-skill-done = ڈسک تجزیے کی رہنمائی کھولی گئی
act-read-run = فائل پڑھی جا رہی ہے
act-read-done = فائل پڑھی گئی
# $name is a tool's technical name.
act-other-run = کام جاری ہے…
act-other-done = چلایا گیا: { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = ناکام: { $action }
act-thinking-run = غور جاری ہے…
act-thinking-done = غور مکمل ہوا
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } عمل
   *[other] { $n } عمل
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = بلڈ کا آؤٹ پٹ
detect-build-consequence = اس پروجیکٹ کی اگلی بلڈ میں دوبارہ بن جاتا ہے؛ پہلی بلڈ سست ہوتی ہے
detect-deps-title = پروجیکٹ کی ڈیپنڈنسیز (node_modules, venv)
detect-deps-consequence = اس پروجیکٹ میں npm install یا pip install سے بحال ہو جاتی ہیں
detect-pkg-cache-title = پیکیج مینیجرز کے کیشے
detect-pkg-cache-consequence = ضرورت پڑنے پر پیکیج دوبارہ ڈاؤن لوڈ ہو جاتے ہیں
detect-app-cache-title = براؤزر اور ایپس کے کیشے
detect-app-cache-consequence = ایپس انہیں دوبارہ بنا لیتی ہیں؛ پہلے ایپ بند کریں
detect-temp-title = عارضی فائلیں
detect-temp-consequence = کچھ نہیں؛ استعمال میں موجود فائلیں چھوڑ دی جاتی ہیں
detect-logs-title = لاگ فائلیں
detect-logs-consequence = صرف مسئلے کی تشخیص کے لیے درکار ہوتی ہیں
detect-dumps-title = کریش ڈمپ
detect-dumps-consequence = صرف پرانے کریش کا تجزیہ کرنے والے ڈویلپرز کو ان کی ضرورت ہوتی ہے
detect-old-downloads-title = ڈاؤن لوڈز میں پرانے انسٹالر اور ڈسک امیجز
detect-old-downloads-consequence = دوبارہ انسٹال کرنا ہو تو دوبارہ ڈاؤن لوڈ کر لیں
detect-big-old-title = ایک سال سے زیادہ عرصے سے استعمال نہ ہونے والی بڑی فائلیں
detect-big-old-consequence = فائل پر منحصر ہے: ہر ایک کو دیکھ لیں
detect-duplicates-title = ایسی بڑی فائلیں جو نقل لگتی ہیں
detect-duplicates-consequence = مختلف فولڈرز میں ایک ہی نام اور سائز؛ ایک کاپی رکھیں (مواد کا موازنہ نہیں کیا گیا)
detect-recycle-title = ری سائیکل بن
detect-recycle-title-mac = ٹریش
detect-recycle-consequence = حذف شدہ فائلیں پھر بحال نہیں ہو سکیں گی
detect-system-files-title = ہائبرنیشن اور پیج فائلیں
detect-system-files-consequence = سسٹم خود سنبھالتا ہے؛ انہیں سسٹم سیٹنگز سے چھوٹا کریں، کبھی حذف نہ کریں
detect-models-title = اے آئی ماڈلز کے ویٹس
detect-models-consequence = ماڈل دوبارہ ڈاؤن لوڈ کرنے پڑیں گے (اکثر کئی جی بی)
detect-vm-title = ورچوئل مشینیں اور ڈاکر ڈسکیں
detect-vm-consequence = ورچوئل مشین یا کنٹینر کے اندر کا سب کچھ ضائع ہو جاتا ہے
detect-games-title = گیمز کی لائبریریاں
detect-games-consequence = گیمز دوبارہ ڈاؤن لوڈ کرنی پڑیں گی؛ انہیں لانچر سے ان انسٹال کریں
detect-old-system-title = ونڈوز کی پچھلی انسٹالیشن
detect-old-system-consequence = آپ پچھلی ونڈوز پر واپس نہیں جا سکیں گے؛ اسے ڈسک کلین اپ سے ہٹائیں
detect-backups-title = آلات کے بیک اپ
detect-backups-consequence = بیک اپ ضائع ہو جاتا ہے؛ تازہ ترین رکھیں
detect-other-title = دیگر

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = رسٹ پروجیکٹس کا بلڈ آؤٹ پٹ
demo-rust-reason = رسٹ پروجیکٹس کی کمپائل شدہ فائلیں (Cargo.toml کے ساتھ والے target فولڈر)۔ Cargo انہیں ہر بلڈ پر لکھتا ہے اور ہمیشہ دوبارہ بنا سکتا ہے؛ انکریمنٹل کیشے مہینوں میں بے حد بڑھ جاتے ہیں۔
demo-rust-consequence = اگلی cargo build پر دوبارہ بن جاتا ہے، جس میں ایک بار زیادہ وقت لگتا ہے
demo-tools-title = ٹولز کے کیشے
demo-tools-reason = پائتھن، ٹیسٹ رنرز اور ویب بنڈلرز کے کیشے۔ ہر ٹول اگلی بار چلنے پر انہیں دوبارہ بھر لیتا ہے۔
demo-tools-consequence = ہر ٹول کا پہلی بار چلنا ذرا سست ہوگا
demo-node-title = نوڈ جے ایس کی ڈیپنڈنسیز
demo-node-reason = جاوا اسکرپٹ پروجیکٹس کے انسٹال شدہ npm پیکیج۔ npm install انہیں package-lock.json سے بحال کر دیتا ہے، لیکن پرانا پروجیکٹ شاید صاف انسٹال نہ ہو سکے۔
demo-node-consequence = دوبارہ کام کرنے سے پہلے پروجیکٹ میں npm install چلائیں
demo-venv-title = پائتھن ورچوئل انوائرنمنٹس
demo-venv-reason = پروجیکٹ کے پیکیجز کے ساتھ پائتھن کی الگ انسٹالیشنز۔ انہیں requirements یا pyproject سے دوبارہ بنایا جا سکتا ہے، ڈاؤن لوڈ کی قیمت پر۔
demo-venv-consequence = دوبارہ بنانے کے لیے uv sync یا pip install -r requirements.txt چلائیں
demo-dist-title = بلڈ اور ریلیز کا آؤٹ پٹ
demo-dist-reason = وہ فولڈر جن میں عموماً خودکار بنی فائلیں ہوتی ہیں، مگر کبھی کبھی ریلیز بلڈ کی واحد کاپی بھی ہوتی ہے۔ ہٹانے سے پہلے اندر دیکھ لیں۔
demo-dist-consequence = پروجیکٹ کی بلڈ سے دوبارہ بن جاتا ہے، بشرطیکہ وہ اب بھی بلڈ ہوتا ہو
demo-git-title = گٹ ہسٹری
demo-git-reason = ہر ریپوزٹری کی مکمل ہسٹری۔ اسے ہٹانے سے وہ تمام کمٹس ضائع ہو جاتے ہیں جو کہیں پُش نہیں ہوئے۔
# $name is a folder name, $share a percentage.
demo-summary-share = اس فولڈر کا { $share }: { $name }
demo-summary-build = { $n ->
    [one] { $n } پروجیکٹ کا بلڈ آؤٹ پٹ اور ڈیپنڈنسیز، کئی فولڈرز میں بکھری ہوئی
   *[other] { $n } پروجیکٹس کا بلڈ آؤٹ پٹ اور ڈیپنڈنسیز، کئی فولڈرز میں بکھری ہوئی
}
demo-largest-label = سب سے بڑی فائل
demo-largest-note = اس اسکین کی سب سے بڑی واحد فائل۔
# $title is a finding's name, $size a size.
demo-tip-first = ہر پروجیکٹ میں cargo clean چلانے سے { $size } خالی ہو جاتے ہیں: { $title }۔
demo-tip-sort = یہ دیکھنے کے لیے کہ ڈسک پر اصل میں کیا جگہ گھیرتا ہے، “ڈسک پر” پر جائیں۔
demo-status = کیشے جانچے جا رہے ہیں: AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = معاون جس کے ذریعے چلتا ہے
settings-via-auto = خودکار
settings-via-auto-hint = یہاں محفوظ کلید کو ترجیح ملتی ہے؛ کلید نہ ہو تو Claude Code یا Codex، اگر انسٹال ہوں اور سائن اِن ہو۔
settings-via-key = API کلید
settings-via-detecting = تلاش جاری ہے…
settings-via-missing = انسٹال نہیں ہے
settings-via-signed-out = سائن اِن نہیں ہے
settings-agent-model = ماڈل
settings-agent-default = ایجنٹ کا ڈیفالٹ
settings-recommended = تجویز کردہ
settings-agent-other = دوسرا ماڈل (استعمال کے لیے Enter)
settings-agent-note = آپ کی { $agent } سبسکرپشن اور اس کی حدوں پر چلتا ہے۔ Heft اسے صرف اپنے ٹولز اور ویب سرچ دیتا ہے: نہ کمانڈز، نہ فائلیں، کچھ حذف نہیں ہوتا۔
settings-provider = فراہم کنندہ
settings-provider-custom = OpenAI سے مطابقت رکھنے والا
settings-api-base = پتہ (base URL)، محفوظ کرنے کے لیے Enter
settings-api-model = ماڈل، محفوظ کرنے کے لیے Enter
settings-api-key = { $provider } کلید
settings-api-key-store-win = اس Windows صارف کے لیے خفیہ کاری کے ساتھ محفوظ (DPAPI)؛ دوبارہ نہیں دکھائی جاتی اور { $provider } کے سوا کہیں نہیں بھیجی جاتی۔
settings-api-key-store-mac = آپ کی macOS کی چین (Keychain) میں محفوظ؛ دوبارہ نہیں دکھائی جاتی اور { $provider } کے سوا کہیں نہیں بھیجی جاتی۔
settings-api-key-store-other = اس صارف کے لیے Heft کے ڈیٹا فولڈر میں محفوظ؛ { $provider } کے سوا کہیں نہیں بھیجی جاتی۔
settings-api-key-checking = کلید کی جانچ ہو رہی ہے ({ $provider })…
settings-api-key-rejected = یہ کلید { $provider } نے قبول نہیں کی۔ اسے ہٹا کر درست کلید پیسٹ کریں۔
settings-api-key-offline = کلید کی جانچ کے لیے { $provider } تک رسائی نہیں ہو سکی؛ کلید محفوظ ہے۔
settings-api-key-get = { $provider } کی کلید حاصل کریں
err-nokey-agents = یا Claude Code یا Codex انسٹال کر کے سائن اِن کریں: معاون اسے بغیر کلید کے استعمال کرے گا۔
settings-via-unsupported = معاون نہیں
agent-unsupported = یہ { $agent } انسٹالیشن معاون نہیں: Heft اسے محدود نہیں کر سکتا۔ اسے اپ ڈیٹ کریں یا معاون کی ترتیبات میں کوئی اور اختیار چنیں۔
settings-models-refresh = فہرست تازہ کریں
settings-models-refreshing = فہرست تازہ ہو رہی ہے…
settings-models-more = مزید ماڈل: { $n }۔ نیچے تلاش کریں (چننے کے لیے Enter)
settings-model-use = “{ $name }” استعمال کریں
