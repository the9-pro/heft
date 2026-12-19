### Heft — Persian (Iran).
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
unit-auto = خودکار
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $y }-{ $m }-{ $d }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}ثانیه
# How long ago something happened.
ago-now = همین الان
ago-min = { $n } دقیقه پیش
ago-hours = { $n } ساعت پیش
ago-days = { $n ->
    [one] { $n } روز پیش
   *[other] { $n } روز پیش
}

## Common words

# Button in confirmation dialogs.
cancel = انصراف
# Tooltip of an × button that closes a panel.
close = بستن
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = نمایش در کاوشگر فایل
reveal-finder = نمایش در Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = درایوها
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = انتخاب پوشه…
toolbar-scan-parent = اسکن پوشه بالاتر
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = توقف
toolbar-rescan = اسکن مجدد
toolbar-show-files = نمایش فایل‌ها در درخت
toolbar-treemap = نقشه درختی
toolbar-findings-only = نمایش فقط یافته‌های دستیار
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = مدیر
toolbar-admin-waiting = در انتظار تأیید…
toolbar-admin-tip = خواندن پوشه‌های محافظت‌شده بدون راه‌اندازی مجدد
search-placeholder = جست‌وجوی نام‌ها

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = حجم
# Space the files really take on the disk (clusters), not their length.
mode-allocated = روی دیسک
mode-files = فایل‌ها
mode-percent = درصد

# Tabs above the table.
tab-tree = درخت
tab-top-files = بزرگ‌ترین فایل‌ها
tab-extensions = پسوندها

## Table columns (narrow: about 12 characters)

col-name = نام
col-size = حجم
col-allocated = روی دیسک
col-files = فایل‌ها
col-folders = پوشه‌ها
# Share of the parent folder, drawn as a bar.
col-percent = درصد از والد
col-modified = تاریخ تغییر
col-path = مسیر
col-extension = پسوند

table-scanning = در حال اسکن…
table-unreadable = خواندن این پوشه ممکن نشد
table-unreadable-hint = با دسترسی مدیر دوباره تلاش کنید
table-no-match = چیزی با جست‌وجو مطابقت ندارد
table-empty = این پوشه خالی است
# Next to a row while it is being moved to the trash or deleted.
table-deleting = در حال حذف…
panel-after-scan = پس از پایان اسکن در دسترس است
panel-empty = چیزی برای نمایش نیست

## File types (legend of the map, the Extensions tab)

type-video = ویدیو
type-audio = صدا
type-images = تصاویر
type-archives = بایگانی‌ها
type-documents = اسناد
type-code = کد و متن
type-programs = برنامه‌ها
type-data = پایگاه‌های داده و دیسک‌ها
type-models = مدل‌های هوش مصنوعی
type-system = سیستم
type-other = سایر

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = تمرکز
map-folder = پوشه
# A block that joins many small files and folders.
map-small-items = موارد کوچک
map-items = { $n ->
    [one] { $n } مورد
   *[other] { $n } مورد
}
# $share is a percentage like "12.5 %".
map-share = { $share } از نقشه

## Status bar

status-scanning = در حال اسکن
status-stopped = متوقف شد
status-done = انجام شد
# Short labels before numbers: "Files 682,904".
status-files = فایل‌ها
status-folders = پوشه‌ها
status-size = حجم
status-allocated = روی دیسک
status-time = زمان
# Scan speed.
status-rate = { $n } فایل در ثانیه
elev-waiting = در انتظار تأیید مدیر سیستم…
elev-queued = پوشه‌های محافظت‌شده پس از پایان اسکن خوانده می‌شوند
elev-reading = در حال خواندن پوشه‌های محافظت‌شده…
elev-done = پوشه‌های محافظت‌شده خوانده شدند
elev-declined = دسترسی مدیر رد شد
# Folders the scan was not allowed to read.
denied-count = { $n } پوشه بدون دسترسی
denied-hint-mac = در تنظیمات سیستم › حریم خصوصی و امنیت، دسترسی کامل به دیسک را مجاز کنید، سپس برای خواندن دوباره این پوشه‌ها کلیک کنید
denied-hint-reread = برای خواندن دوباره این پوشه‌ها کلیک کنید
denied-hint-admin = برای خواندن با دسترسی مدیر، بدون راه‌اندازی مجدد، کلیک کنید
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } از { $total } آزاد است

## Start screen

start-title = چه چیزی فضا را گرفته است؟
start-subtitle = یک دیسک انتخاب کنید یا پوشه‌ای را اینجا رها کنید
start-volumes = دیسک‌ها
start-recent = پوشه‌های اخیر

## Context menu of a row

menu-open = باز کردن
menu-copy-path = کپی مسیر
menu-scan-folder = اسکن این پوشه
menu-ask-ai = پرسیدن از دستیار درباره این پوشه
menu-trash = انتقال به سطل بازیافت
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = انتقال به سطل زباله
menu-delete = حذف دائمی

## Removing files

remove-trash-title = به سطل بازیافت منتقل شود؟
remove-trash-title-mac = به سطل زباله منتقل شود؟
remove-delete-title = برای همیشه حذف شود؟
# Dialog buttons.
remove-trash-ok = انتقال به سطل بازیافت
remove-trash-ok-mac = انتقال به سطل زباله
remove-delete-ok = حذف
remove-cannot-undo = این کار قابل بازگشت نیست.
remove-self-warning = این مورد شامل خود Heft است. پس از حذف، Heft دیگر کار نمی‌کند.
remove-nothing = چیزی برای حذف نیست: این مسیرها دیگر در اسکن نیستند
remove-items = { $n ->
    [one] { $n } مورد
   *[other] { $n } مورد
}
# A notification; $error is the system's message, usually in English.
op-failed = انجام نشد: { $error }
internal-error = خطای داخلی: { $error }. Heft به کار ادامه می‌دهد؛ جزئیات در { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = نسخه ذخیره‌شده · { $age }
snapshot-updating = در حال به‌روزرسانی…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = این نمایش از روی نسخه ذخیره‌شده { $when } است.
snapshot-refreshing = اسکن جدیدی در پس‌زمینه اجرا می‌شود و پس از پایان، جای آن را می‌گیرد.
snapshot-rescan = برای به‌روز شدن، دوباره اسکن کنید.
snapshot-offer = دیسک در پوشه‌های تحلیل‌شده تغییر کرده است. تحلیل به‌روز شود؟
# Button.
snapshot-offer-update = به‌روزرسانی

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = ساخت { $build } · درباره و به‌روزرسانی‌ها
version-new-tip = نسخه جدید در دسترس است: { $version }
# Small button in the title bar.
version-restart = نسخه جدید در دسترس است: راه‌اندازی مجدد

## About and updates (the window opened by a click on the version)

upd-stable = پایدار
upd-dev-build = نسخه توسعه
# $kind is upd-stable or upd-dev-build.
upd-current = نسخه فعلی { $version } · { $kind }
upd-checking = در حال بررسی به‌روزرسانی‌ها…
upd-not-checked = هنوز بررسی نشده است
# $ago is one of the ago-… texts.
upd-last-checked = آخرین بررسی: { $ago }
upd-check-now = بررسی اکنون
upd-up-to-date = برنامه Heft به‌روز است.
# $error explains why, often in English (network messages).
upd-check-failed = بررسی به‌روزرسانی ممکن نشد: { $error }
upd-new-version = نسخه جدید در دسترس است: { $version }
# $done and $total are sizes.
upd-downloading = در حال دانلود و بررسی امضا… { $done } / { $total }
upd-installed = نسخه { $version } نصب شد
upd-restart-hint = برای اجرای آن، Heft را مجدداً راه‌اندازی کنید. همین پوشه دوباره باز می‌شود.
upd-restart = راه‌اندازی مجدد
upd-failed = به‌روزرسانی نصب نشد
upd-release-page = صفحه انتشار
# Button: download and install the new version.
upd-install = به‌روزرسانی
upd-no-install-build = برنامه از پوشه ساخت اجرا شده است: نسخه منتشرشده را خودتان دانلود کنید.
upd-no-install-readonly = امکان نوشتن در پوشه برنامه نیست: نسخه منتشرشده را خودتان دانلود کنید.
upd-no-install-bundle = برنامه از Heft.app اجرا نشده است: نسخه منتشرشده را خودتان دانلود کنید.
upd-no-install = نسخه منتشرشده را خودتان دانلود کنید.
upd-download = دانلود
upd-whats-new = تازه‌های Heft { $version }
# Small labels above version numbers.
upd-current-label = نسخه فعلی
upd-new-label = نسخه جدید
upd-no-notes = یادداشتی برای این نسخه نیست.
upd-skip = نادیده گرفتن این نسخه
upd-skipped = نادیده گرفته شد: شماره نسخه این انتشار نقطه ندارد
upd-auto = بررسی خودکار به‌روزرسانی‌ها
upd-build = ساخت { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = کلید عمومی نامعتبر: { $error }
upd-err-signature = امضای نامعتبر: { $error }
upd-err-signature-text = امضای نامعتبر: متن نیست
upd-err-verify = امضا مطابقت ندارد: { $error }
upd-err-manifest = شرح انتشار نامعتبر است: { $error }
upd-err-manifest-other = شرح انتشار برای فایل دیگری امضا شده است
upd-err-address = نشانی دانلود غیرمنتظره است: { $url }
upd-err-file-other = فایل به‌عنوان فایل دیگری امضا شده است
upd-err-too-large = حجم فایل از مقدار اعلام‌شده در شرح انتشار بیشتر است
upd-err-size = { $got } بایت دانلود شد، اما { $want } بایت انتظار می‌رفت
upd-err-checksum = مجموع کنترلی SHA-256 مطابقت ندارد
upd-err-no-build = این انتشار برای این رایانه ساختی ندارد
upd-err-move-old = جابه‌جا کردن نسخه در حال اجرا ممکن نشد: { $error }
upd-err-move-new = قرار دادن نسخه جدید در جای خود ممکن نشد: { $error }
upd-err-archive = بایگانی دانلودشده Heft.app را در بر ندارد
# The interface language picker.
lang-label = زبان
# First item of the list: follow the system. $name is that language's own name.
lang-system = سیستم ({ $name })
mcp-connect-title = اتصال به عامل هوش مصنوعی شما
mcp-connect-hint = به Claude Code، Codex و عامل‌های دیگر اجازه می‌دهد اسکن‌های Heft را بخوانند. متن راه‌اندازی را کپی کنید و در عامل خود جای‌گذاری کنید.
mcp-connect-copy = کپی متن راه‌اندازی
mcp-connect-copied = کپی شد. آن را در گفت‌وگوی عامل خود جای‌گذاری کنید: خودش به Heft وصل می‌شود.

## The assistant: verdicts (how safe removing something is)

verdict-safe = بی‌خطر
verdict-probably-safe = احتمالاً بی‌خطر
# Needs the person to look before deciding.
verdict-review = اول بررسی کنید
verdict-keep = نگه دارید
# Heading of the group of findings shown only to explain them.
ai-group-keep = دست نزنید

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = هوش مصنوعی
ai-chip-error = هوش مصنوعی · خطا
ai-chip-freeable = هوش مصنوعی · { $size }
ai-offline-tip = دستیار در دسترس نیست. برای باز کردن پنل یافته‌ها کلیک کنید
# Title of the panel with the assistant's findings.
ai-insights = یافته‌ها
ai-chat = گفتگو
ai-thinking = در حال فکر کردن
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } گام
   *[other] { $n } گام
}
ai-stop = توقف
ai-can-free = قابل آزادسازی
ai-nothing-yet = هنوز چیزی علامت‌گذاری نشده است. دستیار این اسکن را بررسی می‌کند و پیشنهاد می‌دهد چه چیزی را می‌شود بی‌خطر حذف کرد؛ خودش هرگز چیزی را حذف نمی‌کند.
# Main button: the standard analysis.
ai-analyze = تحلیل این دیسک
# Under the big number of what can be freed.
ai-safe-and-probably = بی‌خطر و احتمالاً بی‌خطر
ai-what-takes = چه چیزی فضا را گرفته است
ai-selected = { $n ->
    [one] { $n } مورد انتخاب‌شده
   *[other] { $n } مورد انتخاب‌شده
}
ai-trash-selected = انتقال به سطل بازیافت…
ai-trash-selected-mac = انتقال به سطل زباله…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } پوشه
   *[other] { $n } پوشه
}
ai-card-after = پس از حذف:
ai-card-more = { $n ->
    [one] و { $n } مورد کوچک‌تر دیگر
   *[other] و { $n } مورد کوچک‌تر دیگر
}
ai-card-show = نمایش
ai-card-ask = پرسیدن از دستیار
ai-card-hide = پنهان کردن
# Status texts.
ai-status-offline = دستیار در دسترس نیست
ai-status-starting = دستیار در حال راه‌اندازی است
ai-status-nokey = در تنظیمات دستیار یک کلید API از DeepSeek اضافه کنید
ai-status-failed = پاسخ ناموفق بود

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = چه چیزی را می‌توانم حذف کنم؟
ask-space = چه چیزی بیشترین فضا را گرفته است؟
ask-what-folder = این پوشه چیست؟
ask-folder = این پوشه چیست و می‌شود چیزی از آن را حذف کرد؟
# $title is the name of a finding.
ask-group = درباره گروه «{ $title }» بیشتر توضیح بده: چه چیزی در آن است و اگر حذفش کنم چه می‌شود؟

## The assistant: chat

chat-placeholder = از دستیار بپرسید…
chat-placeholder-queue = بنویسید: بعد از پاسخ ارسال می‌شود…
chat-untitled = گفتگوی بدون عنوان
chat-new = گفتگوی جدید
chat-settings = تنظیمات دستیار
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = تنظیمات دستیار · حافظه { $pct }%
chat-jump-latest = رفتن به آخرین پیام
chat-opening = در حال باز کردن گفتگو…
chat-intro-title = چه کمکی از من برمی‌آید؟
chat-intro-body = دستیار این اسکن را می‌بیند: حجم پوشه‌ها، نوع و قدمت فایل‌ها. فقط پیشنهاد می‌دهد؛ حذف همیشه با کلیک خود شماست.
chat-queue-held = در صف است و ارسال نشد: پاسخ متوقف شد
chat-queue-waiting = در صف است: بعد از پاسخ ارسال می‌شود
chat-send = ارسال
# Small button: put the queued message into the running answer.
chat-queue-now = الان
chat-queue-now-tip = به پاسخ جاری اضافه شود
chat-send-tip = ارسال (Enter)؛ Shift+Enter: خط جدید
chat-copied = کپی شد
chat-stopped = متوقف شد
chat-compacting = در حال کوتاه کردن حافظه گفتگو…
chat-compacted = حافظه گفتگو کوتاه شد
chat-compact-failed = کوتاه کردن حافظه گفتگو ممکن نشد
# Labels in the developer details of a tool call.
chat-tool = ابزار
chat-request = درخواست
chat-result = نتیجه
chat-no-result = (بدون نتیجه)
chat-running = در حال اجرا…
# Error cards in the chat.
err-nokey-title = دستیار به کلید DeepSeek نیاز دارد
err-nokey-body = کلید خود را در تنظیمات دستیار بچسبانید؛ به‌صورت رمزگذاری‌شده برای همین کاربر ذخیره می‌شود.
err-nokey-action = افزودن کلید
err-network-title = اتصال به DeepSeek برقرار نیست
err-network-body = درخواست انجام نشد. اتصال را بررسی کنید و دوباره تلاش کنید.
err-other-title = مشکلی پیش آمد
err-other-body = دستیار نتوانست این پاسخ را کامل کند.
err-retry = تلاش دوباره
err-details = جزئیات برای توسعه‌دهندگان
err-hide-details = پنهان کردن جزئیات

## The assistant: list of chats and settings

chats-title = گفتگوها
chats-removed = گفتگو از فهرست حذف شد
chats-undo = بازگردانی
chats-empty = هنوز گفتگویی نیست
chats-busy = گفتگوهای دیگر پس از پایان پاسخ باز می‌شوند
settings-key = کلید DeepSeek
settings-key-store-win = برای این کاربر ویندوز رمزگذاری‌شده ذخیره می‌شود (DPAPI)؛ دیگر نمایش داده نمی‌شود و جز به DeepSeek به هیچ جای دیگری ارسال نمی‌شود.
settings-key-store-mac = در Keychain مک شما ذخیره می‌شود؛ دیگر نمایش داده نمی‌شود و جز به DeepSeek به هیچ جای دیگری ارسال نمی‌شود.
settings-key-store-other = برای این کاربر در پوشه داده‌های Heft ذخیره می‌شود؛ جز به DeepSeek به هیچ جای دیگری ارسال نمی‌شود.
# Followed by the last four characters of the key.
settings-key-saved = کلید ذخیره شد
settings-key-remove = حذف کلید
settings-key-save = ذخیره
settings-starting = دستیار در حال راه‌اندازی است…
settings-key-checking = در حال بررسی کلید با DeepSeek…
settings-key-ok = کلید کار می‌کند.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = کلید کار می‌کند. موجودی: { $balance }
settings-key-rejected = این کلید را DeepSeek نپذیرفت. آن را حذف کنید و کلید درست را بچسبانید.
settings-key-offline = اتصال به DeepSeek برای بررسی کلید برقرار نشد؛ کلید ذخیره شده است.
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = دریافت کلید از platform.deepseek.com
settings-model = مدل
# How long the model thinks before answering.
settings-reasoning = استدلال
effort-default = پیش‌فرض
effort-off = خاموش
effort-low = کم
effort-high = زیاد
effort-max = حداکثر
settings-actions = اقدامات
settings-details = همیشه جزئیات را نشان بده (درخواست‌ها و نتیجه‌ها)
settings-memory = حافظه
# $pct is a whole number of percent.
settings-memory-used = این گفتگو { $pct }% از حافظه را پر کرده است
settings-memory-hint = وقتی حافظه پر شود، دستیار خودش گفتگو را کوتاه می‌کند.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = در حال بررسی کلی دیسک
act-overview-done = دیسک به‌طور کلی بررسی شد
act-list-run = در حال بررسی محتوای { $path }
act-list-done = محتوای { $path } بررسی شد
act-describe-run = در حال مطالعه { $path }
act-describe-done = مطالعه { $path } انجام شد
act-find-run = در حال جست‌وجوی { $what }
act-find-done = جست‌وجوی { $what } انجام شد
act-find-files-run = در حال جست‌وجوی فایل‌ها
act-find-files-done = جست‌وجوی فایل‌ها انجام شد
act-detect-run = در حال بررسی کش‌ها، خروجی‌های ساخت و فایل‌های موقت
act-detect-done = کش‌ها، خروجی‌های ساخت و فایل‌های موقت بررسی شدند
act-query-run = در حال محاسبه روی نتایج اسکن
act-query-done = محاسبه روی نتایج اسکن انجام شد
act-look-run = در حال مشاهده نقشه { $path }
act-look-done = نقشه { $path } مشاهده شد
act-look-disk-run = در حال مشاهده نقشه دیسک
act-look-disk-done = نقشه دیسک مشاهده شد
act-image-run = در حال بررسی تصویر
act-image-done = تصویر بررسی شد
act-apps-run = در حال بررسی برنامه‌های نصب‌شده
act-apps-done = برنامه‌های نصب‌شده بررسی شدند
act-web-search-run = جست‌وجو در وب: «{ $query }»
act-web-search-done = جست‌وجو در وب انجام شد: «{ $query }»
act-web-read-run = در حال خواندن { $host }
act-web-read-done = سایت { $host } خوانده شد
act-flag-run = علامت‌گذاری: { $title }
act-flag-done = علامت‌گذاری شد: { $title }
act-unflag-run = برداشتن علامت: { $title }
act-unflag-done = علامت برداشته شد: { $title }
act-highlight-run = در حال برجسته کردن: { $path }
act-highlight-done = برجسته شد: { $path }
act-summary-run = در حال نوشتن جمع‌بندی
act-summary-done = جمع‌بندی نوشته شد
act-tip-run = در حال نوشتن نکته
act-tip-done = نکته‌ای نوشته شد
act-clear-run = در حال پاک کردن علامت‌های خودم
act-clear-done = علامت‌های خودم پاک شدند
act-skill-run = در حال باز کردن راهنمای تحلیل دیسک
act-skill-done = راهنمای تحلیل دیسک باز شد
act-read-run = در حال خواندن یک فایل
act-read-done = یک فایل خوانده شد
# $name is a tool's technical name.
act-other-run = در حال کار…
act-other-done = اجرای { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = ناموفق: { $action }
act-thinking-run = در حال فکر کردن…
act-thinking-done = فکر کردن تمام شد
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } اقدام
   *[other] { $n } اقدام
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = خروجی ساخت
detect-build-consequence = با ساخت بعدی همان پروژه دوباره ساخته می‌شود؛ ساخت اول کندتر است
detect-deps-title = وابستگی‌های پروژه (node_modules، venv)
detect-deps-consequence = با npm install یا pip install در همان پروژه بازیابی می‌شود
detect-pkg-cache-title = کش مدیرهای بسته
detect-pkg-cache-consequence = بسته‌ها در صورت نیاز دوباره دانلود می‌شوند
detect-app-cache-title = کش مرورگرها و برنامه‌ها
detect-app-cache-consequence = برنامه‌ها آن را دوباره می‌سازند؛ ابتدا برنامه را ببندید
detect-temp-title = فایل‌های موقت
detect-temp-consequence = اتفاقی نمی‌افتد؛ فایل‌های در حال استفاده رد می‌شوند
detect-logs-title = فایل‌های گزارش
detect-logs-consequence = فقط برای عیب‌یابی لازم‌اند
detect-dumps-title = دامپ‌های خرابی
detect-dumps-consequence = فقط توسعه‌دهندگانی که خرابی‌های قدیمی را تحلیل می‌کنند به آن‌ها نیاز دارند
detect-old-downloads-title = فایل‌های نصب و ایمیج‌های دیسک قدیمی در Downloads
detect-old-downloads-consequence = اگر بخواهید دوباره نصب کنید، باید دوباره دانلودشان کنید
detect-big-old-title = فایل‌های بزرگی که بیش از یک سال است تغییر نکرده‌اند
detect-big-old-consequence = به خود فایل بستگی دارد: هر کدام را جداگانه بررسی کنید
detect-duplicates-title = فایل‌های بزرگی که تکراری به نظر می‌رسند
detect-duplicates-consequence = نام و حجم یکسان در پوشه‌های مختلف؛ یک نسخه را نگه دارید (محتوا مقایسه نشده است)
detect-recycle-title = سطل بازیافت
detect-recycle-title-mac = سطل زباله
detect-recycle-consequence = فایل‌های حذف‌شده دیگر قابل بازیابی نیستند
detect-system-files-title = فایل‌های خواب زمستانی و صفحه‌بندی
detect-system-files-consequence = سیستم آن‌ها را مدیریت می‌کند؛ در تنظیمات سیستم کوچکشان کنید و هرگز حذفشان نکنید
detect-models-title = وزن‌های مدل‌های هوش مصنوعی
detect-models-consequence = مدل‌ها باید دوباره دانلود شوند (اغلب چندین گیگابایت)
detect-vm-title = ماشین‌های مجازی و دیسک‌های Docker
detect-vm-consequence = هر چیزی که درون ماشین مجازی یا کانتینر است از بین می‌رود
detect-games-title = کتابخانه‌های بازی
detect-games-consequence = بازی‌ها باید دوباره دانلود شوند؛ آن‌ها را از خود لانچر حذف کنید
detect-old-system-title = نصب قبلی ویندوز
detect-old-system-consequence = دیگر نمی‌توانید به ویندوز قبلی برگردید؛ آن را با پاک‌سازی دیسک حذف کنید
detect-backups-title = پشتیبان‌های دستگاه‌ها
detect-backups-consequence = پشتیبان از بین می‌رود؛ جدیدترین را نگه دارید
detect-other-title = سایر

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = خروجی ساخت Rust
demo-rust-reason = فایل‌های کامپایل‌شده پروژه‌های Rust (پوشه‌های target کنار Cargo.toml). Cargo در هر ساخت آن‌ها را می‌نویسد و همیشه می‌تواند دوباره بسازدشان؛ کش‌های افزایشی ظرف چند ماه بی‌حد بزرگ می‌شوند.
demo-rust-consequence = در cargo build بعدی دوباره ساخته می‌شود که یک بار زمان بیشتری می‌برد
demo-tools-title = کش ابزارها
demo-tools-reason = کش‌های Python، ابزارهای اجرای تست و بسته‌بندهای وب. هر ابزار در اجرای بعدی خودش دوباره آن را پر می‌کند.
demo-tools-consequence = اجرای اول هر ابزار کمی کندتر است
demo-node-title = وابستگی‌های Node.js
demo-node-reason = بسته‌های npm نصب‌شده در پروژه‌های JavaScript. npm install آن‌ها را از package-lock.json بازیابی می‌کند، اما ممکن است پروژه‌ای قدیمی دیگر درست نصب نشود.
demo-node-consequence = پیش از کار دوباره روی پروژه، در آن npm install را اجرا کنید
demo-venv-title = محیط‌های مجازی Python
demo-venv-reason = نصب‌های جداگانه Python همراه با بسته‌های یک پروژه. آن‌ها از requirements یا pyproject دوباره ساخته می‌شوند، به بهای یک دانلود.
demo-venv-consequence = با uv sync یا pip install -r requirements.txt دوباره بسازید
demo-dist-title = خروجی ساخت و انتشار
demo-dist-reason = پوشه‌هایی که معمولاً فایل‌های تولیدشده دارند، اما گاهی تنها نسخه موجود از یک ساخت انتشار در آن‌هاست. پیش از حذف داخلشان را ببینید.
demo-dist-consequence = اگر پروژه هنوز ساخته شود، با ساخت آن دوباره تولید می‌شود
demo-git-title = تاریخچه Git
demo-git-reason = تاریخچه کامل هر مخزن. با حذف آن هر کامیتی که جایی ارسال نشده باشد از بین می‌رود.
# $name is a folder name, $share a percentage.
demo-summary-share = سهم «{ $name }» از این پوشه: { $share }
demo-summary-build = { $n ->
    [one] خروجی ساخت و وابستگی‌های { $n } پروژه، پراکنده در پوشه‌های بسیار
   *[other] خروجی ساخت و وابستگی‌های { $n } پروژه، پراکنده در پوشه‌های بسیار
}
demo-largest-label = بزرگ‌ترین فایل
demo-largest-note = بزرگ‌ترین فایل تکی در این اسکن.
# $title is a finding's name, $size a size.
demo-tip-first = مورد «{ $title }»: { $size }. با اجرای cargo clean در هر پروژه آزاد می‌شود.
demo-tip-sort = برای دیدن آنچه واقعاً دیسک را اشغال کرده، به حالت «روی دیسک» تغییر دهید.
demo-status = در حال بررسی کش‌ها در AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = دستیار از طریق این اجرا می‌شود
settings-via-auto = خودکار
settings-via-auto-hint = کلید ذخیره‌شده در اینجا اولویت دارد؛ بدون کلید، Claude Code یا Codex در صورت نصب و ورود به حساب.
settings-via-key = کلید API
settings-via-detecting = در حال جست‌وجو…
settings-via-missing = نصب نشده
settings-via-signed-out = وارد نشده‌اید
settings-agent-model = مدل
settings-agent-default = پیش‌فرض عامل
settings-recommended = پیشنهادی
settings-agent-other = مدل دیگر (برای استفاده Enter بزنید)
settings-agent-note = با اشتراک { $agent } شما و محدودیت‌های آن کار می‌کند. Heft فقط ابزارهای خودش و جست‌وجوی وب را به آن می‌دهد: بدون فرمان، بدون فایل، بدون حذف چیزی.
settings-provider = ارائه‌دهنده
settings-provider-custom = سازگار با OpenAI
settings-api-base = نشانی (base URL)، برای ذخیره Enter بزنید
settings-api-model = مدل، برای ذخیره Enter بزنید
settings-api-key = کلید { $provider }
settings-api-key-store-win = برای این کاربر ویندوز رمزگذاری‌شده ذخیره می‌شود (DPAPI)؛ دیگر نمایش داده نمی‌شود و جز به { $provider } به هیچ جای دیگری ارسال نمی‌شود.
settings-api-key-store-mac = در Keychain مک شما ذخیره می‌شود؛ دیگر نمایش داده نمی‌شود و جز به { $provider } به هیچ جای دیگری ارسال نمی‌شود.
settings-api-key-store-other = برای این کاربر در پوشه داده‌های Heft ذخیره می‌شود؛ جز به { $provider } به هیچ جای دیگری ارسال نمی‌شود.
settings-api-key-checking = در حال بررسی کلید با { $provider }…
settings-api-key-rejected = این کلید را { $provider } نپذیرفت. آن را حذف کنید و کلید درست را بچسبانید.
settings-api-key-offline = اتصال به { $provider } برای بررسی کلید برقرار نشد؛ کلید ذخیره شده است.
settings-api-key-get = دریافت کلید { $provider }
err-nokey-agents = یا Claude Code یا Codex را نصب کنید و وارد شوید: دستیار بدون کلید از آن استفاده می‌کند.
settings-via-unsupported = پشتیبانی نمی‌شود
agent-unsupported = این نصب { $agent } پشتیبانی نمی‌شود: Heft نمی‌تواند آن را محدود کند. آن را به‌روز کنید یا در تنظیمات دستیار گزینهٔ دیگری انتخاب کنید.
settings-models-refresh = تازه‌سازی فهرست
settings-models-refreshing = در حال تازه‌سازی فهرست…
settings-models-more = مدل‌های دیگر: { $n }. پایین جست‌وجو کنید (Enter برای انتخاب)
settings-model-use = استفاده از «{ $name }»
