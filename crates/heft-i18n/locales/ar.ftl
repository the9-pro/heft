### Heft — العربية (الفصحى). Every other file has the same keys as en.ftl.
### Format: Fluent (https://projectfluent.org). How to translate: docs/TRANSLATING.md.
### { $name } is a placeholder: keep it as is, move it where your language needs it.
### Plurals: { $n -> [one] … *[other] … } with your language's CLDR forms; tools/check-locales says which.

## Numbers, sizes, dates

# Size units (binary: 1 KB = 1024 B). Short, as in file managers.
unit-b = بايت
unit-kb = ك.ب
unit-mb = م.ب
unit-gb = ج.ب
unit-tb = ت.ب
# Toolbar button: pick the unit for each value by itself.
unit-auto = تلقائي
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }/{ $m }/{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}ث
# How long ago something happened.
ago-now = الآن
ago-min = قبل { $n } د
ago-hours = قبل { $n } س
ago-days = { $n ->
    [zero] قبل { $n } يوم
    [one] قبل يوم واحد
    [two] قبل يومين
    [few] قبل { $n } أيام
    [many] قبل { $n } يومًا
   *[other] قبل { $n } يوم
}

## Common words

# Button in confirmation dialogs.
cancel = إلغاء
# Tooltip of an × button that closes a panel.
close = إغلاق
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = إظهار في مستكشف الملفات
reveal-finder = إظهار في Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = الأقراص
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = اختيار مجلد…
toolbar-scan-parent = فحص المجلد الأعلى
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = إيقاف
toolbar-rescan = إعادة الفحص
toolbar-show-files = عرض الملفات في الشجرة
toolbar-treemap = الخريطة
toolbar-findings-only = عرض ما علّم عليه المساعد فقط
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = المسؤول
toolbar-admin-waiting = بانتظار الموافقة…
toolbar-admin-tip = قراءة المجلدات المحمية دون إعادة التشغيل
search-placeholder = بحث في الأسماء

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = الحجم
# Space the files really take on the disk (clusters), not their length.
mode-allocated = على القرص
mode-files = الملفات
mode-percent = النسبة

# Tabs above the table.
tab-tree = الشجرة
tab-top-files = الأكبر حجمًا
tab-extensions = الامتدادات

## Table columns (narrow: about 12 characters)

col-name = الاسم
col-size = الحجم
col-allocated = على القرص
col-files = الملفات
col-folders = المجلدات
# Share of the parent folder, drawn as a bar.
col-percent = الحصة
col-modified = آخر تعديل
col-path = المسار
col-extension = الامتداد

table-scanning = جارٍ الفحص…
table-unreadable = تعذرت قراءة هذا المجلد
table-unreadable-hint = جرّب مرة أخرى بصلاحيات المسؤول
table-no-match = لا توجد نتائج مطابقة للبحث
table-empty = هذا المجلد فارغ
# Next to a row while it is being moved to the trash or deleted.
table-deleting = جارٍ الحذف…
panel-after-scan = متاح عند انتهاء الفحص
panel-empty = لا يوجد ما يُعرض هنا

## File types (legend of the map, the Extensions tab)

type-video = فيديو
type-audio = صوت
type-images = صور
type-archives = أرشيفات
type-documents = مستندات
type-code = أكواد ونصوص
type-programs = برامج
type-data = قواعد بيانات وأقراص
type-models = نماذج الذكاء الاصطناعي
type-system = النظام
type-other = أخرى

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = تركيز
map-folder = مجلد
# A block that joins many small files and folders.
map-small-items = عناصر صغيرة
map-items = { $n ->
    [zero] { $n } عنصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $n } عناصر
    [many] { $n } عنصرًا
   *[other] { $n } عنصر
}
# $share is a percentage like "12.5 %".
map-share = { $share } من الخريطة

## Status bar

status-scanning = جارٍ الفحص
status-stopped = متوقف
status-done = اكتمل
# Short labels before numbers: "Files 682,904".
status-files = الملفات
status-folders = المجلدات
status-size = الحجم
status-allocated = على القرص
status-time = الوقت
# Scan speed.
status-rate = { $n } ملف/ث
elev-waiting = بانتظار موافقة المسؤول…
elev-queued = ستُقرأ المجلدات المحمية عند انتهاء الفحص
elev-reading = جارٍ قراءة المجلدات المحمية…
elev-done = تمت قراءة المجلدات المحمية
elev-declined = تم رفض صلاحيات المسؤول
# Folders the scan was not allowed to read.
denied-count = { $n } بلا إذن وصول
denied-hint-mac = اسمح بالوصول الكامل إلى القرص في إعدادات النظام › الخصوصية والأمان، ثم انقر لقراءة هذه المجلدات مرة أخرى
denied-hint-reread = انقر لقراءة هذه المجلدات مرة أخرى
denied-hint-admin = انقر لقراءتها بصلاحيات المسؤول دون إعادة التشغيل
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } متاحة من { $total }

## Start screen

start-title = ما الذي يشغل المساحة؟
start-subtitle = اختر قرصًا أو مجلدًا، أو أفلت مجلدًا هنا
start-volumes = الأقراص
start-recent = المجلدات الأخيرة

## Context menu of a row

menu-open = فتح
menu-copy-path = نسخ المسار
menu-scan-folder = فحص هذا المجلد
menu-ask-ai = اسأل المساعد عن هذا المجلد
menu-trash = نقل إلى سلة المحذوفات
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = نقل إلى سلة المهملات
menu-delete = حذف نهائي

## Removing files

remove-trash-title = نقل إلى سلة المحذوفات؟
remove-trash-title-mac = نقل إلى سلة المهملات؟
remove-delete-title = حذف نهائي؟
# Dialog buttons.
remove-trash-ok = نقل إلى سلة المحذوفات
remove-trash-ok-mac = نقل إلى سلة المهملات
remove-delete-ok = حذف
remove-cannot-undo = لا يمكن التراجع عن هذا الإجراء.
remove-self-warning = يحتوي هذا العنصر على Heft نفسه، وسيتوقف عن العمل بعد الإزالة.
remove-nothing = لا يوجد ما يُزال: هذه المسارات لم تعد في نتيجة الفحص
remove-items = { $n ->
    [zero] { $n } عنصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $n } عناصر
    [many] { $n } عنصرًا
   *[other] { $n } عنصر
}
# A notification; $error is the system's message, usually in English.
op-failed = تعذّر التنفيذ: { $error }
internal-error = خطأ داخلي: { $error }. يواصل Heft العمل، والتفاصيل في { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = لقطة · { $age }
snapshot-updating = جارٍ التحديث…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = المعروض مأخوذ من لقطة { $when }.
snapshot-refreshing = يجري فحص جديد في الخلفية وسيحل محلها عند اكتماله.
snapshot-rescan = أعد الفحص لتحديثها.
snapshot-offer = تغيّرت مجلدات شملها التحليل. هل تريد تحديث التحليل؟
# Button.
snapshot-offer-update = تحديث

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = النسخة { $build } · حول البرنامج والتحديثات
version-new-tip = يتوفر إصدار جديد: { $version }
# Small button in the title bar.
version-restart = يتوفر إصدار جديد: أعد التشغيل

## About and updates (the window opened by a click on the version)

upd-stable = مستقر
upd-dev-build = نسخة تطوير
# $kind is upd-stable or upd-dev-build.
upd-current = الإصدار الحالي { $version } · { $kind }
upd-checking = جارٍ التحقق من التحديثات…
upd-not-checked = لم يُجرَ التحقق بعد
# $ago is one of the ago-… texts.
upd-last-checked = آخر تحقق { $ago }
upd-check-now = تحقق الآن
upd-up-to-date = لديك أحدث إصدار من Heft.
# $error explains why, often in English (network messages).
upd-check-failed = تعذّر التحقق من التحديثات: { $error }
upd-new-version = يتوفر إصدار جديد: { $version }
# $done and $total are sizes.
upd-downloading = جارٍ التنزيل والتحقق من التوقيع… { $done } / { $total }
upd-installed = تم تثبيت الإصدار { $version }
upd-restart-hint = أعد تشغيل Heft لاستخدامه. سيُفتح المجلد نفسه من جديد.
upd-restart = إعادة التشغيل
upd-failed = لم يتم تثبيت التحديث
upd-release-page = صفحة الإصدار
# Button: download and install the new version.
upd-install = تحديث
upd-no-install-build = تم تشغيل البرنامج من مجلد البناء: نزّل الإصدار يدويًا.
upd-no-install-readonly = لا يمكن الكتابة في مجلد البرنامج: نزّل الإصدار يدويًا.
upd-no-install-bundle = لم يُشغَّل البرنامج من Heft.app: نزّل الإصدار يدويًا.
upd-no-install = نزّل الإصدار يدويًا.
upd-download = تنزيل
upd-whats-new = الجديد في Heft { $version }
# Small labels above version numbers.
upd-current-label = الإصدار الحالي
upd-new-label = الإصدار الجديد
upd-no-notes = لا توجد ملاحظات للإصدار.
upd-skip = تخطي هذا الإصدار
upd-skipped = تم التخطي: لن تظهر نقطة التنبيه لهذا الإصدار
upd-auto = التحقق من التحديثات تلقائيًا
upd-build = النسخة { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = المفتاح العام غير صالح: { $error }
upd-err-signature = التوقيع غير صالح: { $error }
upd-err-signature-text = التوقيع غير صالح: ليس نصًا
upd-err-verify = التوقيع لا يطابق الملف: { $error }
upd-err-manifest = وصف الإصدار غير صالح: { $error }
upd-err-manifest-other = وصف الإصدار موقّع لملف آخر
upd-err-address = عنوان التنزيل غير متوقع { $url }
upd-err-file-other = الملف موقّع على أنه ملف آخر
upd-err-too-large = الملف أكبر مما يذكره وصف الإصدار
upd-err-size = تم تنزيل { $got } بايت، والمتوقع { $want }
upd-err-checksum = المجموع الاختباري SHA-256 لا يطابق
upd-err-no-build = لا توجد نسخة من هذا الإصدار تناسب هذا الحاسوب
upd-err-move-old = تعذّر نقل النسخة قيد التشغيل جانبًا: { $error }
upd-err-move-new = تعذّر وضع الإصدار الجديد في مكانه: { $error }
upd-err-archive = الأرشيف الذي تم تنزيله لا يحتوي على Heft.app
# The interface language picker.
lang-label = اللغة
# First item of the list: follow the system. $name is that language's own name.
lang-system = لغة النظام ({ $name })
mcp-connect-title = الاتصال بوكيل الذكاء الاصطناعي لديك
mcp-connect-hint = يتيح لـ Claude Code وCodex وغيرهما من الوكلاء قراءة عمليات المسح في Heft. انسخ نص الإعداد والصقه في وكيلك.
mcp-connect-copy = نسخ نص الإعداد
mcp-connect-copied = تم النسخ. الصقه في محادثة وكيلك وسيتصل بـ Heft بنفسه.

## The assistant: verdicts (how safe removing something is)

verdict-safe = آمن
verdict-probably-safe = غالبًا آمن
# Needs the person to look before deciding.
verdict-review = راجع أولًا
verdict-keep = أبقِه
# Heading of the group of findings shown only to explain them.
ai-group-keep = اتركه كما هو

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = ذكاء
ai-chip-error = ذكاء · خطأ
ai-chip-freeable = ذكاء · { $size }
ai-offline-tip = المساعد غير متاح. انقر لفتح لوحة التوصيات
# Title of the panel with the assistant's findings.
ai-insights = التوصيات
ai-chat = المحادثة
ai-thinking = يفكر
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [zero] { $n } خطوة
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $n } خطوات
    [many] { $n } خطوة
   *[other] { $n } خطوة
}
ai-stop = إيقاف
ai-can-free = يمكن تحريره
ai-nothing-yet = لم توضع أي علامة بعد. يفحص المساعد نتيجة الفحص هذه ويقترح ما يمكن إزالته بأمان، لكنه لا يحذف شيئًا بنفسه.
# Main button: the standard analysis.
ai-analyze = تحليل هذا القرص
# Under the big number of what can be freed.
ai-safe-and-probably = آمن وغالبًا آمن
ai-what-takes = ما الذي يشغل المساحة
ai-selected = { $n ->
    [zero] لا عناصر محددة
    [one] تم تحديد عنصر واحد
    [two] تم تحديد عنصرين
    [few] تم تحديد { $n } عناصر
    [many] تم تحديد { $n } عنصرًا
   *[other] تم تحديد { $n } عنصر
}
ai-trash-selected = نقل إلى سلة المحذوفات…
ai-trash-selected-mac = نقل إلى سلة المهملات…
# Card of one finding.
ai-card-folders = { $n ->
    [zero] { $n } مجلد
    [one] مجلد واحد
    [two] مجلدان
    [few] { $n } مجلدات
    [many] { $n } مجلدًا
   *[other] { $n } مجلد
}
ai-card-after = بعد الإزالة:
ai-card-more = { $n ->
    [zero] و{ $n } عنصر أصغر
    [one] وعنصر أصغر واحد
    [two] وعنصران أصغران
    [few] و{ $n } عناصر أصغر
    [many] و{ $n } عنصرًا أصغر
   *[other] و{ $n } عنصر أصغر
}
ai-card-show = إظهار
ai-card-ask = اسأل المساعد
ai-card-hide = إخفاء
# Status texts.
ai-status-offline = المساعد غير متاح
ai-status-starting = جارٍ تشغيل المساعد
ai-status-nokey = أضف مفتاح DeepSeek في إعدادات المساعد
ai-status-failed = تعذّر الحصول على الإجابة

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = ما الذي يمكنني حذفه؟
ask-space = ما الذي يشغل أكبر مساحة؟
ask-what-folder = ما هذا المجلد؟
ask-folder = ما هذا المجلد، وهل يمكن إزالة شيء منه؟
# $title is the name of a finding.
ask-group = أخبرني أكثر عن المجموعة “{ $title }”: ما الذي تحتويه وماذا يحدث إن أزلتها؟

## The assistant: chat

chat-placeholder = اسأل المساعد…
chat-placeholder-queue = اكتب رسالتك: ستُرسل بعد الإجابة…
chat-untitled = محادثة بلا عنوان
chat-new = محادثة جديدة
chat-settings = إعدادات المساعد
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = إعدادات المساعد · الذاكرة { $pct }%
chat-jump-latest = الانتقال إلى الأحدث
chat-opening = جارٍ فتح المحادثة…
chat-intro-title = كيف يمكنني مساعدتك؟
chat-intro-body = يرى المساعد نتيجة هذا الفحص: أحجام المجلدات وأنواع الملفات وأعمارها. يقترح فقط، أما الحذف فيبقى دائمًا بنقرتك أنت.
chat-queue-held = رسالة في الانتظار ولم تُرسل: تم إيقاف الإجابة
chat-queue-waiting = في الانتظار: ستُرسل بعد الإجابة
chat-send = إرسال
# Small button: put the queued message into the running answer.
chat-queue-now = الآن
chat-queue-now-tip = إضافتها إلى الإجابة الجارية
chat-send-tip = إرسال (Enter)؛ سطر جديد: Shift+Enter
chat-copied = تم النسخ
chat-stopped = تم الإيقاف
chat-compacting = جارٍ تقصير ذاكرة المحادثة…
chat-compacted = تم تقصير ذاكرة المحادثة
chat-compact-failed = تعذّر تقصير ذاكرة المحادثة
# Labels in the developer details of a tool call.
chat-tool = الأداة
chat-request = الطلب
chat-result = النتيجة
chat-no-result = (لا توجد نتيجة)
chat-running = قيد التنفيذ…
# Error cards in the chat.
err-nokey-title = يحتاج المساعد إلى مفتاح DeepSeek
err-nokey-body = الصق مفتاحك في إعدادات المساعد؛ يُحفظ مشفّرًا لهذا المستخدم.
err-nokey-action = إضافة المفتاح
err-network-title = لا يوجد اتصال بـ DeepSeek
err-network-body = لم يصل الطلب. تحقق من الاتصال وحاول مرة أخرى.
err-other-title = حدث خطأ ما
err-other-body = لم يتمكن المساعد من إكمال هذه الإجابة.
err-retry = حاول مرة أخرى
err-details = تفاصيل للمطورين
err-hide-details = إخفاء التفاصيل

## The assistant: list of chats and settings

chats-title = المحادثات
chats-removed = تمت إزالة المحادثة من القائمة
chats-undo = تراجع
chats-empty = لا توجد محادثات بعد
chats-busy = تُفتح المحادثات الأخرى بعد اكتمال الإجابة
settings-key = مفتاح DeepSeek
settings-key-store-win = يُحفظ مشفّرًا لمستخدم Windows هذا (DPAPI)؛ لا يُعرض مرة أخرى ولا يُرسل إلى أي جهة سوى DeepSeek.
settings-key-store-mac = يُحفظ في سلسلة مفاتيح macOS؛ لا يُعرض مرة أخرى ولا يُرسل إلى أي جهة سوى DeepSeek.
settings-key-store-other = يُحفظ في مجلد بيانات Heft لهذا المستخدم؛ لا يُرسل إلى أي جهة سوى DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = تم حفظ المفتاح
settings-key-remove = إزالة المفتاح
settings-key-save = حفظ
settings-starting = جارٍ تشغيل المساعد…
settings-key-checking = جارٍ التحقق من المفتاح لدى DeepSeek…
settings-key-ok = المفتاح يعمل.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = المفتاح يعمل. الرصيد: { $balance }
settings-key-rejected = لم يقبل DeepSeek هذا المفتاح. أزله والصق المفتاح الصحيح.
settings-key-offline = تعذّر الاتصال بـ DeepSeek للتحقق من المفتاح، لكنه محفوظ.
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = احصل على مفتاح من platform.deepseek.com
settings-model = النموذج
# How long the model thinks before answering.
settings-reasoning = مستوى التفكير
effort-default = افتراضي
effort-off = متوقف
effort-low = منخفض
effort-high = مرتفع
effort-max = أقصى
settings-actions = الإجراءات
settings-details = إظهار التفاصيل دائمًا (الطلبات والنتائج)
settings-memory = الذاكرة
# $pct is a whole number of percent.
settings-memory-used = تستخدم هذه المحادثة { $pct }%
settings-memory-hint = عندما تمتلئ، يقصّر المساعد المحادثة من تلقاء نفسه.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = جارٍ النظر في القرص كله
act-overview-done = تم النظر في القرص كله
act-list-run = جارٍ الاطلاع على محتوى { $path }
act-list-done = تم الاطلاع على محتوى { $path }
act-describe-run = جارٍ دراسة { $path }
act-describe-done = تمت دراسة { $path }
act-find-run = جارٍ البحث عن { $what }
act-find-done = تم البحث عن { $what }
act-find-files-run = جارٍ البحث في الملفات
act-find-files-done = تم البحث في الملفات
act-detect-run = جارٍ فحص الذاكرات المؤقتة وملفات البناء والملفات المؤقتة
act-detect-done = تم فحص الذاكرات المؤقتة وملفات البناء والملفات المؤقتة
act-query-run = جارٍ الحساب على نتيجة الفحص
act-query-done = تم الحساب على نتيجة الفحص
act-look-run = جارٍ النظر في خريطة { $path }
act-look-done = تم النظر في خريطة { $path }
act-look-disk-run = جارٍ النظر في خريطة القرص
act-look-disk-done = تم النظر في خريطة القرص
act-image-run = جارٍ دراسة الصورة
act-image-done = تمت دراسة الصورة
act-apps-run = جارٍ فحص البرامج المثبتة
act-apps-done = تم فحص البرامج المثبتة
act-web-search-run = جارٍ البحث في الويب: “{ $query }”
act-web-search-done = تم البحث في الويب: “{ $query }”
act-web-read-run = جارٍ قراءة موقع { $host }
act-web-read-done = تمت قراءة موقع { $host }
act-flag-run = وضع علامة: { $title }
act-flag-done = تم وضع علامة: { $title }
act-unflag-run = إزالة العلامة: { $title }
act-unflag-done = تمت إزالة العلامة: { $title }
act-highlight-run = جارٍ تمييز { $path }
act-highlight-done = تم تمييز { $path }
act-summary-run = جارٍ كتابة الملخص
act-summary-done = تمت كتابة الملخص
act-tip-run = جارٍ كتابة نصيحة
act-tip-done = تمت إضافة نصيحة
act-clear-run = جارٍ مسح علاماتي
act-clear-done = تم مسح علاماتي
act-skill-run = جارٍ فتح دليل تحليل القرص
act-skill-done = تم فتح دليل تحليل القرص
act-read-run = جارٍ قراءة ملف
act-read-done = تمت قراءة ملف
# $name is a tool's technical name.
act-other-run = جارٍ العمل…
act-other-done = تم تشغيل { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = تعذّر: { $action }
act-thinking-run = جارٍ التفكير…
act-thinking-done = تم التفكير
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [zero] { $n } إجراء
    [one] إجراء واحد
    [two] إجراءان
    [few] { $n } إجراءات
    [many] { $n } إجراءً
   *[other] { $n } إجراء
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = ملفات ناتجة عن البناء
detect-build-consequence = يعيد البناء التالي للمشروع إنشاءها؛ ويكون البناء الأول أبطأ
detect-deps-title = تبعيات المشاريع (node_modules، venv)
detect-deps-consequence = تُستعاد بالأمر npm install أو pip install في ذلك المشروع
detect-pkg-cache-title = ذاكرات مؤقتة لمديري الحزم
detect-pkg-cache-consequence = تُنزَّل الحزم مرة أخرى عند الحاجة
detect-app-cache-title = ذاكرات مؤقتة للمتصفحات والتطبيقات
detect-app-cache-consequence = تعيد التطبيقات إنشاءها؛ أغلق التطبيق أولًا
detect-temp-title = ملفات مؤقتة
detect-temp-consequence = لا شيء؛ تُتخطى الملفات المستخدمة
detect-logs-title = ملفات السجل
detect-logs-consequence = لا تلزم إلا لتشخيص الأعطال
detect-dumps-title = ملفات تفريغ الأعطال
detect-dumps-consequence = لا يحتاج إليها سوى المطورين الذين يحللون أعطالًا قديمة
detect-old-downloads-title = برامج تثبيت وصور أقراص قديمة في مجلد التنزيلات
detect-old-downloads-consequence = نزّلها مرة أخرى إن احتجت إلى إعادة التثبيت
detect-big-old-title = ملفات كبيرة لم تُمس منذ أكثر من سنة
detect-big-old-consequence = يعتمد على الملف: راجع كل واحد منها
detect-duplicates-title = ملفات كبيرة يبدو أنها مكررة
detect-duplicates-consequence = الاسم والحجم نفسهما في مجلدات مختلفة؛ احتفظ بنسخة واحدة (لم تُقارن المحتويات)
detect-recycle-title = سلة المحذوفات
detect-recycle-title-mac = سلة المهملات
detect-recycle-consequence = لا يمكن استرجاع الملفات المحذوفة بعد ذلك
detect-system-files-title = ملفات السبات والتبديل
detect-system-files-consequence = يديرها النظام؛ قلّص حجمها من إعدادات النظام ولا تحذفها أبدًا
detect-models-title = أوزان نماذج الذكاء الاصطناعي
detect-models-consequence = يجب تنزيل النماذج مرة أخرى (غالبًا عدة جيجابايت)
detect-vm-title = أقراص الأجهزة الافتراضية وDocker
detect-vm-consequence = يضيع كل ما بداخل الجهاز الافتراضي أو الحاوية
detect-games-title = مكتبات الألعاب
detect-games-consequence = يجب تنزيل الألعاب مرة أخرى؛ أزل تثبيتها من مشغّل الألعاب
detect-old-system-title = تثبيت Windows السابق
detect-old-system-consequence = لن تتمكن من الرجوع إلى إصدار Windows السابق؛ أزله بأداة تنظيف القرص
detect-backups-title = نسخ احتياطية للأجهزة
detect-backups-consequence = تضيع النسخة الاحتياطية؛ احتفظ بالأحدث
detect-other-title = أخرى

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = ملفات ناتجة عن بناء Rust
demo-rust-reason = ملفات مترجمة لمشاريع Rust (مجلدات target بجوار Cargo.toml). يكتبها Cargo عند كل بناء ويمكنه دائمًا إعادة إنشائها؛ وتنمو الذاكرات التزايدية بلا حدود على مدى أشهر.
demo-rust-consequence = تُعاد عند الأمر cargo build التالي، وسيستغرق مرة واحدة وقتًا أطول
demo-tools-title = ذاكرات مؤقتة للأدوات
demo-tools-reason = ذاكرات مؤقتة لـ Python وأدوات الاختبار ومجمّعات الويب. تملؤها كل أداة من جديد عند تشغيلها التالي.
demo-tools-consequence = يكون التشغيل الأول لكل أداة أبطأ قليلًا
demo-node-title = تبعيات Node.js
demo-node-reason = حزم npm المثبتة لمشاريع JavaScript. يستعيدها الأمر npm install من package-lock.json، لكن مشروعًا قديمًا قد لا يُثبَّت بسلاسة بعد الآن.
demo-node-consequence = شغّل npm install في المشروع قبل العمل عليه مرة أخرى
demo-venv-title = بيئات Python الافتراضية
demo-venv-reason = نسخ Python منفصلة بحزم المشروع. تُنشأ من جديد انطلاقًا من requirements أو pyproject على حساب التنزيل.
demo-venv-consequence = أعد إنشاءها بالأمر uv sync أو pip install -r requirements.txt
demo-dist-title = ملفات ناتجة عن البناء والإصدار
demo-dist-reason = مجلدات تحتوي عادةً على ملفات مولّدة، لكنها تحتوي أحيانًا على النسخة الوحيدة من إصدار مبني. انظر في داخلها قبل الإزالة.
demo-dist-consequence = يعيدها بناء المشروع، إن كان لا يزال يُبنى
demo-git-title = سجل Git
demo-git-reason = السجل الكامل لكل مستودع. تؤدي إزالته إلى فقدان كل إيداع لم يُدفع إلى أي مكان.
# $name is a folder name, $share a percentage.
demo-summary-share = المجلد { $name }: { $share } من هذا المجلد
demo-summary-build = { $n ->
    [zero] ملفات البناء والتبعيات لـ{ $n } مشروع، موزعة على مجلدات كثيرة
    [one] ملفات البناء وتبعيات مشروع واحد، موزعة على مجلدات كثيرة
    [two] ملفات البناء والتبعيات لمشروعين، موزعة على مجلدات كثيرة
    [few] ملفات البناء والتبعيات لـ{ $n } مشاريع، موزعة على مجلدات كثيرة
    [many] ملفات البناء والتبعيات لـ{ $n } مشروعًا، موزعة على مجلدات كثيرة
   *[other] ملفات البناء والتبعيات لـ{ $n } مشروع، موزعة على مجلدات كثيرة
}
demo-largest-label = أكبر ملف
demo-largest-note = أكبر ملف منفرد في نتيجة الفحص هذه.
# $title is a finding's name, $size a size.
demo-tip-first = المجموعة { $title } تشغل { $size }. يحرّرها تنفيذ cargo clean في كل مشروع.
demo-tip-sort = انتقل إلى «على القرص» لترى ما يشغل القرص فعلًا.
demo-status = جارٍ فحص الذاكرات المؤقتة في AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = يعمل المساعد عبر
settings-via-auto = تلقائي
settings-via-auto-hint = المفتاح المحفوظ هنا له الأولوية؛ وبدونه يُستخدم Claude Code أو Codex إن كان مثبّتًا وتم تسجيل الدخول.
settings-via-key = مفتاح API
settings-via-detecting = جارٍ البحث…
settings-via-missing = غير مثبّت
settings-via-signed-out = لم يتم تسجيل الدخول
settings-agent-model = النموذج
settings-agent-default = الافتراضي للوكيل
settings-recommended = موصى به
settings-agent-other = نموذج آخر (اضغط Enter للاستخدام)
settings-agent-note = يعمل باشتراكك في { $agent } وبحدوده. يمنحه Heft أدواته الخاصة والبحث في الويب فقط: بلا أوامر ولا ملفات ولا حذف لأي شيء.
settings-provider = المزوّد
settings-provider-custom = متوافق مع OpenAI
settings-api-base = العنوان (base URL)، Enter للحفظ
settings-api-model = النموذج، Enter للحفظ
settings-api-key = مفتاح { $provider }
settings-api-key-store-win = يُحفظ مشفّرًا لمستخدم Windows هذا (DPAPI)؛ لا يُعرض مرة أخرى ولا يُرسل إلى أي جهة سوى { $provider }.
settings-api-key-store-mac = يُحفظ في سلسلة مفاتيح macOS؛ لا يُعرض مرة أخرى ولا يُرسل إلى أي جهة سوى { $provider }.
settings-api-key-store-other = يُحفظ في مجلد بيانات Heft لهذا المستخدم؛ لا يُرسل إلى أي جهة سوى { $provider }.
settings-api-key-checking = جارٍ التحقق من المفتاح لدى { $provider }…
settings-api-key-rejected = لم يقبل { $provider } هذا المفتاح. أزله والصق المفتاح الصحيح.
settings-api-key-offline = تعذّر الاتصال بـ { $provider } للتحقق من المفتاح، لكنه محفوظ.
settings-api-key-get = احصل على مفتاح { $provider }
err-nokey-agents = أو ثبّت Claude Code أو Codex وسجّل الدخول: سيستخدمه المساعد بدون مفتاح.
settings-via-unsupported = غير مدعوم
agent-unsupported = تثبيت { $agent } هذا غير مدعوم: لا يستطيع Heft تقييده. حدّثه أو اختر خيارًا آخر في إعدادات المساعد.
settings-models-refresh = تحديث القائمة
settings-models-refreshing = جارٍ تحديث القائمة…
settings-models-more = نماذج أخرى: { $n }. ابحث أدناه (Enter للاختيار)
settings-model-use = استخدام «{ $name }»
