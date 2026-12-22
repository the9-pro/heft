### Heft — English, the source language. Every other file has the same keys.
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
unit-auto = স্বয়ংক্রিয়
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
seconds = { $s }{" "}সে.
# How long ago something happened.
ago-now = এইমাত্র
ago-min = { $n } মিনিট আগে
ago-hours = { $n } ঘণ্টা আগে
ago-days = { $n ->
    [one] { $n } দিন আগে
   *[other] { $n } দিন আগে
}

## Common words

# Button in confirmation dialogs.
cancel = বাতিল
# Tooltip of an × button that closes a panel.
close = বন্ধ করুন
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = ফাইল এক্সপ্লোরারে দেখান
reveal-finder = Finder-এ দেখান

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = ড্রাইভ
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = ফোল্ডার বেছে নিন…
toolbar-scan-parent = উপরের ফোল্ডার স্ক্যান করুন
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = থামান
toolbar-rescan = আবার স্ক্যান
toolbar-show-files = ট্রিতে ফাইল দেখান
toolbar-treemap = ট্রিম্যাপ
toolbar-findings-only = শুধু সহকারীর চিহ্নিত আইটেম দেখান
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = অ্যাডমিনিস্ট্রেটর
toolbar-admin-waiting = অনুমতির অপেক্ষায়…
toolbar-admin-tip = রিস্টার্ট ছাড়াই সুরক্ষিত ফোল্ডার পড়ুন
search-placeholder = নাম খুঁজুন

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = আকার
# Space the files really take on the disk (clusters), not their length.
mode-allocated = ডিস্কে আকার
mode-files = ফাইল

# Tabs above the table.
tab-tree = ট্রি
tab-top-files = সবচেয়ে বড় ফাইল
tab-extensions = এক্সটেনশন

## Table columns (narrow: about 12 characters)

col-name = নাম
col-size = আকার
col-allocated = ডিস্কে আকার
col-files = ফাইল
col-folders = ফোল্ডার
# Share of the parent folder, drawn as a bar.
col-percent = ফোল্ডারের %
col-percent-tip-size = যে ফোল্ডারে আছে তাতে এর অংশ, আকার অনুযায়ী
col-percent-tip-allocated = যে ফোল্ডারে আছে তাতে এর অংশ, ডিস্কে দখল করা জায়গা অনুযায়ী
col-percent-tip-files = যে ফোল্ডারে আছে তাতে এর অংশ, ফাইলের সংখ্যা অনুযায়ী
col-modified = পরিবর্তিত
col-path = পাথ
col-extension = এক্সটেনশন

table-scanning = স্ক্যান চলছে…
table-unreadable = এই ফোল্ডারটি পড়া যায়নি
table-unreadable-hint = অ্যাডমিনিস্ট্রেটর হিসেবে আবার চেষ্টা করুন
table-unreadable-hint-mac = সিস্টেম সেটিংস › গোপনীয়তা ও নিরাপত্তায় “সম্পূর্ণ ডিস্ক অ্যাক্সেস” দিন, তারপর আবার স্ক্যান করুন
table-no-match = কোনো মিল পাওয়া যায়নি
table-empty = এই ফোল্ডারটি খালি
table-missing = এই ফোল্ডারটি পাওয়া যায়নি
table-missing-hint = হয়তো এটি সরানো বা মুছে ফেলা হয়েছে, কিংবা এর ডিস্ক যুক্ত নেই
table-no-findings = সহকারী এখানে কিছু চিহ্নিত করেনি
# Next to a row while it is being moved to the trash or deleted.
table-deleting = মুছছে…
table-shared-file = এই ফাইলটি ডিস্কের কয়েক জায়গায় দেখা যায়, কিন্তু সংরক্ষিত আছে একবারই। এর আকার শুধু একটি জায়গায় গোনা হয়েছে।
panel-after-scan = স্ক্যান শেষ হলে পাওয়া যাবে
panel-empty = এখানে দেখানোর কিছু নেই

## File types (legend of the map, the Extensions tab)

type-video = ভিডিও
type-audio = অডিও
type-images = ছবি
type-archives = আর্কাইভ
type-documents = ডকুমেন্ট
type-code = কোড ও টেক্সট
type-programs = প্রোগ্রাম
type-data = ডেটাবেস ও ডিস্ক ইমেজ
type-models = এআই মডেল
type-system = সিস্টেম
type-other = অন্যান্য

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = ফোকাস
map-folder = ফোল্ডার
# A block that joins many small files and folders.
map-small-items = ছোট আইটেম
map-items = { $n ->
    [one] { $n }টি আইটেম
   *[other] { $n }টি আইটেম
}
# $share is a percentage like "12.5 %".
map-share = ম্যাপের { $share }

## Status bar

status-scanning = স্ক্যান চলছে
status-stopped = থামানো হয়েছে
status-done = শেষ
# Short labels before numbers: "Files 682,904".
status-files = ফাইল
status-folders = ফোল্ডার
status-size = আকার
status-allocated = ডিস্কে আকার
status-system-volumes = macOS নিজেও স্টার্টআপ ফাইল ও মেমরির জন্য আরও { $size } ব্যবহার করে। লোকাল স্ন্যাপশটে আটকে থাকা জায়গাও গোনা হয়নি।
status-time = সময়
# Scan speed.
status-rate = { $n } ফাইল/সে.
elev-waiting = অ্যাডমিনিস্ট্রেটরের অনুমতির অপেক্ষায়…
elev-queued = স্ক্যান শেষ হলে সুরক্ষিত ফোল্ডার পড়া হবে
elev-reading = সুরক্ষিত ফোল্ডার পড়া হচ্ছে…
elev-done = সুরক্ষিত ফোল্ডার পড়া হয়েছে
elev-partial = কিছু ফোল্ডার এখনও সুরক্ষিত
elev-declined = অ্যাডমিনিস্ট্রেটরের অনুমতি দেওয়া হয়নি
# Folders the scan was not allowed to read.
denied-count = { $n }টিতে অনুমতি নেই
denied-hint-mac = সিস্টেম সেটিংস › গোপনীয়তা ও নিরাপত্তায় “সম্পূর্ণ ডিস্ক অ্যাক্সেস” দিন, তারপর ক্লিক করে এই ফোল্ডারগুলো আবার পড়ুন
denied-hint-reread = এই ফোল্ডারগুলো আবার পড়তে ক্লিক করুন
denied-hint-admin = রিস্টার্ট ছাড়াই অ্যাডমিনিস্ট্রেটর হিসেবে পড়তে ক্লিক করুন
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $total }-এর মধ্যে { $free } খালি

## Start screen

start-title = কীসে জায়গা যাচ্ছে?
start-subtitle = একটি ডিস্ক বা ফোল্ডার বেছে নিন, অথবা এখানে টেনে আনুন
start-volumes = ডিস্ক
start-recent = সাম্প্রতিক ফোল্ডার

## Context menu of a row

menu-open = খুলুন
menu-copy-path = পাথ কপি করুন
menu-scan-folder = এই ফোল্ডার স্ক্যান করুন
menu-ask-ai = এই ফোল্ডার সম্পর্কে সহকারীকে জিজ্ঞাসা করুন
menu-trash = রিসাইকেল বিনে সরান
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = ট্র্যাশে সরান
menu-delete = স্থায়ীভাবে মুছুন

## Removing files

remove-trash-title = রিসাইকেল বিনে সরাবেন?
remove-trash-title-mac = ট্র্যাশে সরাবেন?
remove-delete-title = স্থায়ীভাবে মুছবেন?
# Dialog buttons.
remove-trash-ok = রিসাইকেল বিনে সরান
remove-trash-ok-mac = ট্র্যাশে সরান
remove-delete-ok = মুছুন
remove-cannot-undo = এটি আর ফেরানো যাবে না।
remove-self-warning = এর মধ্যে Heft নিজেও আছে। সরালে Heft আর চলবে না।
remove-shared-note = এই ফাইলগুলোর কিছু অন্য ফোল্ডার থেকেও ব্যবহার হয়, তাই এদের আকারের চেয়ে কম জায়গা খালি হতে পারে।
remove-last-copy-warning = Heft যতটা দেখতে পাচ্ছে, বেছে নেওয়া জিনিসগুলোর কোনো কপি আর থাকবে না।
remove-nothing = সরানোর কিছু নেই: এই পাথগুলো আর স্ক্যানে নেই
remove-items = { $n ->
    [one] { $n }টি আইটেম
   *[other] { $n }টি আইটেম
}
# A notification; $error is the system's message, usually in English.
op-failed = হয়নি: { $error }
internal-error = অভ্যন্তরীণ ত্রুটি: { $error }। Heft চলতে থাকবে; বিস্তারিত { $log } ফাইলে
crash-closed = একটি ত্রুটির কারণে Heft বন্ধ হয়ে গেছে। বিস্তারিত { $log } ফাইলে
crash-no-start = Heft চালু করা যায়নি: { $error }। বিস্তারিত { $log } ফাইলে
crash-folder-left-out = { $folder } দেখানোর সময় ত্রুটির কারণে Heft বন্ধ হয়ে গিয়েছিল, তাই সেই ফোল্ডার ছাড়াই চালু হয়েছে। বিস্তারিত { $log } ফাইলে
mac-menu-about = Heft সম্পর্কে
mac-menu-hide = Heft লুকান
mac-menu-hide-others = অন্যগুলো লুকান
mac-menu-show-all = সব দেখান
mac-menu-quit = Heft থেকে বেরিয়ে যান
mac-menu-edit = সম্পাদনা
mac-menu-undo = পূর্বাবস্থায় ফেরান
mac-menu-redo = আবার করুন
mac-menu-cut = কাট
mac-menu-copy = কপি
mac-menu-paste = পেস্ট
mac-menu-select-all = সব বেছে নিন
mac-menu-window = উইন্ডো
mac-menu-minimize = ছোট করুন
mac-menu-close = উইন্ডো বন্ধ করুন

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = স্ন্যাপশট · { $age }
snapshot-updating = আপডেট হচ্ছে…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = { $when }-এর স্ন্যাপশট থেকে দেখানো হচ্ছে।
snapshot-refreshing = নতুন স্ক্যান পেছনে চলছে, শেষ হলে এটির জায়গা নেবে।
snapshot-rescan = আপডেট করতে আবার স্ক্যান করুন।
snapshot-offer = বিশ্লেষণ করা ফোল্ডারগুলো ডিস্কে বদলেছে। বিশ্লেষণ আপডেট করবেন?
# Button.
snapshot-offer-update = আপডেট

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = বিল্ড { $build } · সম্পর্কে ও আপডেট
version-new-tip = নতুন সংস্করণ পাওয়া যাচ্ছে: { $version }
# Small button in the title bar.
version-restart = নতুন সংস্করণ এসেছে: রিস্টার্ট করুন
version-restarting = রিস্টার্ট হচ্ছে…
version-restart-waiting = সরানোর কাজ শেষ হলে Heft রিস্টার্ট হবে…
version-restart-failed = নতুন সংস্করণ চালু হয়নি: { $error }। এই উইন্ডো কাজ করতে থাকবে। পরের বার Heft না খুললে রিলিজ পেজ থেকে আবার ডাউনলোড করুন।

## About and updates (the window opened by a click on the version)

upd-stable = স্থিতিশীল
upd-dev-build = ডেভেলপমেন্ট বিল্ড
# $kind is upd-stable or upd-dev-build.
upd-current = বর্তমান সংস্করণ { $version } · { $kind }
upd-checking = আপডেট খোঁজা হচ্ছে…
upd-not-checked = এখনো যাচাই করা হয়নি
# $ago is one of the ago-… texts.
upd-last-checked = সর্বশেষ যাচাই: { $ago }
upd-check-now = এখনই যাচাই করুন
upd-up-to-date = Heft-এর সর্বশেষ সংস্করণই চলছে।
# $error explains why, often in English (network messages).
upd-check-failed = আপডেট খোঁজা যায়নি: { $error }
upd-check-failing = আপডেটের শেষ সফল যাচাই: { $ago }। সর্বশেষ যাচাই ব্যর্থ হয়েছে: { $error }
upd-new-version = নতুন সংস্করণ পাওয়া যাচ্ছে: { $version }
# $done and $total are sizes.
upd-downloading = ডাউনলোড ও স্বাক্ষর যাচাই চলছে… { $done } / { $total }
upd-installed = সংস্করণ { $version } ইনস্টল হয়েছে
upd-replaced = আরও নতুন একটি সংস্করণ আগেই ইনস্টল করা আছে
upd-restart-hint = নতুন সংস্করণ চালাতে Heft রিস্টার্ট করুন। একই ফোল্ডার আবার খুলবে।
upd-restart = রিস্টার্ট
upd-failed = আপডেট ইনস্টল হয়নি
upd-release-page = রিলিজ পেজ
# Button: download and install the new version.
upd-install = আপডেট
upd-no-install-build = বিল্ড ফোল্ডার থেকে চালানো হয়েছে: রিলিজটি নিজে ডাউনলোড করুন।
upd-no-install-readonly = প্রোগ্রামের ফোল্ডারে লেখা যায় না: রিলিজটি নিজে ডাউনলোড করুন।
upd-no-install-bundle = Heft.app থেকে চালানো হয়নি: রিলিজটি নিজে ডাউনলোড করুন।
upd-no-install = রিলিজটি নিজে ডাউনলোড করুন।
upd-download = ডাউনলোড
upd-whats-new = Heft { $version }-এ নতুন কী
# Small labels above version numbers.
upd-current-label = বর্তমান সংস্করণ
upd-new-label = নতুন সংস্করণ
upd-no-notes = রিলিজ নোট নেই।
upd-skip = এই সংস্করণ বাদ দিন
upd-skipped = বাদ দেওয়া হয়েছে: এই রিলিজের জন্য সংস্করণে আর বিন্দু দেখানো হবে না
upd-auto = নিজে থেকে আপডেট খুঁজুন
upd-build = বিল্ড { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = পাবলিক কী ঠিক নয়: { $error }
upd-err-signature = স্বাক্ষর ঠিক নয়: { $error }
upd-err-signature-text = স্বাক্ষর ঠিক নয়: এটি টেক্সট নয়
upd-err-verify = স্বাক্ষর মেলেনি: { $error }
upd-err-manifest = রিলিজের বিবরণ ঠিক নয়: { $error }
upd-err-manifest-other = রিলিজের বিবরণ অন্য একটি ফাইলের জন্য স্বাক্ষরিত
upd-err-address = অপ্রত্যাশিত ডাউনলোড ঠিকানা { $url }
upd-err-file-other = ফাইলটি অন্য ফাইল হিসেবে স্বাক্ষরিত
upd-err-too-large = ফাইলটি রিলিজের বিবরণে দেওয়া আকারের চেয়ে বড়
upd-err-size = { $got } বাইট ডাউনলোড হয়েছে, প্রত্যাশিত { $want }
upd-err-checksum = SHA-256 চেকসাম মেলেনি
upd-err-no-build = এই রিলিজে এই কম্পিউটারের জন্য কোনো বিল্ড নেই
upd-err-move-old = চলমান কপিটি সরানো যায়নি: { $error }
upd-err-move-new = নতুন সংস্করণ জায়গামতো বসানো যায়নি: { $error }
upd-err-archive = ডাউনলোড করা আর্কাইভে Heft.app নেই
# The interface language picker.
lang-label = ভাষা
# First item of the list: follow the system. $name is that language's own name.
lang-system = সিস্টেম ({ $name })
mcp-connect-title = আপনার এআই এজেন্টের সঙ্গে সংযুক্ত করুন
mcp-connect-hint = Claude Code, Codex ও অন্যান্য এজেন্ট Heft-এর স্ক্যান পড়তে পারবে। সেটআপ টেক্সট কপি করে আপনার এজেন্টে পেস্ট করুন।
mcp-connect-copy = সেটআপ টেক্সট কপি করুন
mcp-connect-copied = কপি হয়েছে। এজেন্টের চ্যাটে পেস্ট করুন: সে নিজেই Heft-এর সঙ্গে সংযুক্ত হবে।

## The assistant: verdicts (how safe removing something is)

verdict-safe = নিরাপদ
verdict-probably-safe = সম্ভবত নিরাপদ
# Needs the person to look before deciding.
verdict-review = আগে দেখে নিন
verdict-keep = রাখুন
# Heading of the group of findings shown only to explain them.
ai-group-keep = যেমন আছে থাকুক

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · ত্রুটি
ai-chip-freeable = AI · { $size }
ai-offline-tip = সহকারী এখন পাওয়া যাচ্ছে না। ক্লিক করে চিহ্নিত আইটেমের প্যানেল খুলুন
# Title of the panel with the assistant's findings.
ai-insights = চিহ্নিত আইটেম
ai-chat = চ্যাট
ai-thinking = ভাবছে
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n }টি ধাপ
   *[other] { $n }টি ধাপ
}
ai-stop = থামান
ai-can-free = খালি করা যাবে
ai-nothing-yet = এখনো কিছু চিহ্নিত হয়নি। সহকারী এই স্ক্যান দেখে কী সরানো নিরাপদ তা বলে দেয়; নিজে কিছুই মোছে না।
# Main button: the standard analysis.
ai-analyze = এই ডিস্ক বিশ্লেষণ করুন
ai-analyze-via = এটি { $via } দিয়ে কাজ করে। এটি যে ফোল্ডার ও ফাইলের নাম পড়ে, সেগুলো সেখানে পাঠানো হয়।
# Under the big number of what can be freed.
ai-safe-and-probably = নিরাপদ ও সম্ভবত নিরাপদ
ai-what-takes = কীসে জায়গা নিচ্ছে
ai-selected = { $n ->
    [one] { $n }টি নির্বাচিত
   *[other] { $n }টি নির্বাচিত
}
ai-trash-selected = রিসাইকেল বিনে সরান…
ai-trash-selected-mac = ট্র্যাশে সরান…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n }টি ফোল্ডার
   *[other] { $n }টি ফোল্ডার
}
ai-card-after = সরালে:
ai-card-more = { $n ->
    [one] + আরও { $n }টি ছোট
   *[other] + আরও { $n }টি ছোট
}
ai-card-read-more = আরও
ai-card-less = কম
ai-card-show = দেখান
ai-card-ask = সহকারীকে জিজ্ঞাসা করুন
ai-card-hide = লুকান
ai-group-hidden = লুকানো
ai-card-restore = আবার দেখান
# Status texts.
ai-status-offline = সহকারী পাওয়া যাচ্ছে না
ai-status-starting = সহকারী চালু হচ্ছে
ai-status-nokey = সহকারীর সেটিংসে DeepSeek API কী যোগ করুন
ai-status-nokey-api = সহকারীর সেটিংসে { $provider } কী যোগ করুন
ai-waiting = সহকারী তৈরি হলেই শুরু হবে
ai-status-failed = উত্তর পাওয়া যায়নি

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = কী কী মুছে ফেলতে পারি?
ask-space = সবচেয়ে বেশি জায়গা নিচ্ছে কী?
ask-what-folder = এই ফোল্ডারটি কীসের?
ask-folder = এই ফোল্ডারটি কীসের, আর এর কিছু কি সরানো যায়?
# $title is the name of a finding.
ask-group = “{ $title }” গ্রুপ সম্পর্কে আরও বলুন: এতে কী আছে, আর সরালে কী হবে?

## The assistant: chat

chat-placeholder = সহকারীকে জিজ্ঞাসা করুন…
chat-placeholder-queue = লিখে রাখুন: উত্তর শেষ হলে যাবে…
chat-untitled = নামহীন চ্যাট
chat-new = নতুন চ্যাট
chat-settings = সহকারীর সেটিংস
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = সহকারীর সেটিংস · মেমরি { $pct }%
chat-jump-latest = সর্বশেষে যান
chat-opening = চ্যাট খোলা হচ্ছে…
chat-intro-title = কীভাবে সাহায্য করতে পারি?
chat-intro-body = সহকারী এই স্ক্যান দেখতে পায়: ফোল্ডারের আকার, ফাইলের ধরন ও বয়স। সে শুধু পরামর্শ দেয়; মোছার সিদ্ধান্ত সবসময় আপনার।
chat-queue-held = সারিতে আছে, পাঠানো হয়নি: উত্তর থামানো হয়েছিল
chat-queue-unsent = সারিতে আছে, এখনও পাঠানো হয়নি
chat-queue-waiting = সারিতে আছে: উত্তর শেষ হলে যাবে
chat-send = পাঠান
# Small button: put the queued message into the running answer.
chat-queue-now = এখনই
chat-queue-now-tip = চলমান উত্তরে যোগ করুন
chat-send-tip = পাঠান (Enter); Shift+Enter: নতুন লাইন
chat-copied = কপি হয়েছে
chat-stopped = থামানো হয়েছে
chat-compacting = কথোপকথনের মেমরি ছোট করা হচ্ছে…
chat-compacted = কথোপকথনের মেমরি ছোট করা হয়েছে
chat-compact-failed = কথোপকথনের মেমরি ছোট করা যায়নি
chat-not-saved = এখনও সংরক্ষণ হয়নি ({ $error })। Heft আবার চেষ্টা করছে। এখন বন্ধ করলে এই চ্যাট বা নতুন কী হারিয়ে যেতে পারে।
chat-open-failed = এই চ্যাট খোলা যায়নি: { $error }
chat-open-elsewhere = এই চ্যাট Heft-এর অন্য একটি উইন্ডোতে খোলা আছে। সেখানেই চালিয়ে যান।
chat-changed-elsewhere = এই চ্যাট Heft-এর অন্য একটি উইন্ডোতে চালানো হয়েছে। এখানে খুলতে Heft রিস্টার্ট করুন।
# Labels in the developer details of a tool call.
chat-tool = টুল
chat-request = অনুরোধ
chat-result = ফলাফল
chat-no-result = (ফলাফল নেই)
chat-running = চলছে…
# Error cards in the chat.
err-nokey-title = সহকারীর জন্য DeepSeek কী লাগবে
err-nokey-body = সহকারীর সেটিংসে আপনার কী পেস্ট করুন; এটি এই ব্যবহারকারীর জন্য এনক্রিপ্ট করে রাখা হয়।
err-nokey-action = কী যোগ করুন
err-network-title = DeepSeek-এর সাথে সংযোগ নেই
err-network-body = অনুরোধটি পৌঁছায়নি। সংযোগ দেখে আবার চেষ্টা করুন।
err-other-title = কিছু একটা ভুল হয়েছে
err-other-body = সহকারী এই উত্তরটি শেষ করতে পারেনি।
err-retry = আবার চেষ্টা করুন
err-details = ডেভেলপারদের জন্য বিবরণ
err-hide-details = বিবরণ লুকান
err-provider-any = এআই পরিষেবা
err-nokey-title-api = সহকারীর জন্য { $provider } কী লাগবে
err-key-refused-title = { $provider } কীটি নেয়নি
err-key-refused-body = সহকারীর সেটিংসে সঠিক কীটি পেস্ট করুন।
err-balance-title = { $provider }: অ্যাকাউন্টে টাকা নেই
err-balance-body = পরিষেবার ওয়েবসাইটে অ্যাকাউন্টে টাকা যোগ করুন, তারপর আবার চেষ্টা করুন।
err-balance-action = টাকা যোগ করুন
err-limit-title = { $who } এখন উত্তর দিতে পারছে না
err-limit-body = সীমা শেষ হয়ে গেছে বা পরিষেবায় ভিড় বেশি। একটু অপেক্ষা করে আবার চেষ্টা করুন।
err-network-title-api = { $provider }-এর সাথে সংযোগ নেই
err-signin-title = { $agent }-এ আবার সাইন ইন করতে হবে
err-signin-body = { $agent } খুলুন, সাইন ইন করুন, তারপর আবার চেষ্টা করুন।
err-agent-title = { $agent } উত্তর দিতে পারেনি

## The assistant: list of chats and settings

chats-title = চ্যাট
chats-removed = চ্যাটটি তালিকা থেকে সরানো হয়েছে
chats-undo = ফিরিয়ে আনুন
chats-empty = এখনো কোনো চ্যাট নেই
chats-busy = উত্তর শেষ হলে অন্য চ্যাট খুলবে
settings-key = DeepSeek কী
settings-key-store-win = এই Windows ব্যবহারকারীর জন্য এনক্রিপ্ট করে রাখা হয় (DPAPI); আর দেখানো হয় না, DeepSeek ছাড়া কোথাও পাঠানোও হয় না।
settings-key-store-mac = আপনার macOS কীচেইনে রাখা হয়; আর দেখানো হয় না, DeepSeek ছাড়া কোথাও পাঠানোও হয় না।
settings-key-store-other = এই ব্যবহারকারীর জন্য Heft-এর ডেটা ফোল্ডারে রাখা হয়; DeepSeek ছাড়া কোথাও পাঠানো হয় না।
# Followed by the last four characters of the key.
settings-key-saved = কী সংরক্ষিত
settings-key-remove = কী সরান
settings-key-save = সংরক্ষণ
settings-starting = সহকারী চালু হচ্ছে…
settings-key-checking = DeepSeek-এ কী যাচাই হচ্ছে…
settings-key-ok = কীটি ঠিকঠাক কাজ করছে।
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = কীটি ঠিকঠাক কাজ করছে। ব্যালান্স: { $balance }
settings-key-rejected = DeepSeek এই কী নেয়নি। এটি সরিয়ে সঠিক কীটি পেস্ট করুন।
settings-key-offline = কী যাচাইয়ের জন্য DeepSeek-এর সাথে যোগাযোগ করা যায়নি; কীটি সংরক্ষিত আছে।
settings-key-no-balance = কীটি কাজ করছে, কিন্তু অ্যাকাউন্টে টাকা নেই ({ $balance })। টাকা যোগ করুন, না হলে প্রশ্নগুলো ব্যর্থ হবে।
settings-key-not-stored = কী সংরক্ষণ করা যায়নি: { $error }
settings-key-unreadable = আগে সংরক্ষিত কীটি পড়া যায়নি। এটি আবার পেস্ট করুন।
settings-key-change-lost = API কী-তে শেষ পরিবর্তনটি সংরক্ষণ হয়নি ({ $error }) এবং Heft বন্ধ হলে হারিয়ে যাবে। সহকারীর সেটিংস খুলে কী সরিয়ে আবার দিন। macOS কীচেইন ব্যবহারের অনুমতি চাইলে অনুমতি দিন।
settings-key-none = কী ছাড়াই কাজ করে
settings-key-optional = সার্ভারের কী না লাগলে এটি খালি রাখুন।
settings-engine-failed = সহকারীর এই অংশ চালু হয়নি, তাই এখন কী ব্যবহার করা যাবে না। আবার চেষ্টা করতে Heft রিস্টার্ট করুন। { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = platform.deepseek.com থেকে কী নিন
settings-model = মডেল
# How long the model thinks before answering.
settings-reasoning = চিন্তার গভীরতা
effort-default = ডিফল্ট
effort-off = বন্ধ
effort-low = কম
effort-high = বেশি
effort-max = সর্বোচ্চ
settings-actions = কাজের ধাপ
settings-details = সবসময় বিবরণ দেখান (অনুরোধ ও ফলাফল)
settings-memory = মেমরি
# $pct is a whole number of percent.
settings-memory-used = এই চ্যাট { $pct }% ব্যবহার করছে
settings-memory-hint = ভরে গেলে সহকারী নিজেই কথোপকথন ছোট করে নেয়।

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = পুরো ডিস্কটা দেখছি
act-overview-done = পুরো ডিস্কটা দেখেছি
act-list-run = { $path }-এর ভেতরটা দেখছি
act-list-done = { $path }-এর ভেতরটা দেখেছি
act-describe-run = { $path } খুঁটিয়ে দেখছি
act-describe-done = { $path } খুঁটিয়ে দেখেছি
act-find-run = { $what } খুঁজছি
act-find-done = { $what } খুঁজেছি
act-find-files-run = ফাইল খুঁজছি
act-find-files-done = ফাইল খুঁজেছি
act-detect-run = ক্যাশ, বিল্ড ও অস্থায়ী ফাইল দেখছি
act-detect-done = ক্যাশ, বিল্ড ও অস্থায়ী ফাইল দেখেছি
act-query-run = স্ক্যানের হিসাব কষছি
act-query-done = স্ক্যানের হিসাব কষেছি
act-look-run = { $path }-এর ম্যাপ দেখছি
act-look-done = { $path }-এর ম্যাপ দেখেছি
act-look-disk-run = ডিস্কের ম্যাপ দেখছি
act-look-disk-done = ডিস্কের ম্যাপ দেখেছি
act-image-run = ছবিটা দেখছি
act-image-done = ছবিটা দেখেছি
act-apps-run = ইনস্টল করা প্রোগ্রাম দেখছি
act-apps-done = ইনস্টল করা প্রোগ্রাম দেখেছি
act-web-search-run = ওয়েবে খুঁজছি: “{ $query }”
act-web-search-done = ওয়েবে খুঁজেছি: “{ $query }”
act-web-read-run = { $host } পড়ছি
act-web-read-done = { $host } পড়েছি
act-flag-run = চিহ্নিত করছি: { $title }
act-flag-done = চিহ্নিত করেছি: { $title }
act-unflag-run = চিহ্ন তুলে নিচ্ছি: { $title }
act-unflag-done = চিহ্ন তুলে নিয়েছি: { $title }
act-highlight-run = { $path } হাইলাইট করছি
act-highlight-done = { $path } হাইলাইট করেছি
act-summary-run = সারসংক্ষেপ লিখছি
act-summary-done = সারসংক্ষেপ লিখেছি
act-tip-run = একটি পরামর্শ লিখছি
act-tip-done = একটি পরামর্শ রেখেছি
act-clear-run = আমার চিহ্নগুলো মুছছি
act-clear-done = আমার চিহ্নগুলো মুছেছি
act-skill-run = ডিস্ক বিশ্লেষণের নির্দেশিকা খুলছি
act-skill-done = ডিস্ক বিশ্লেষণের নির্দেশিকা খুলেছি
act-read-run = একটি ফাইল পড়ছি
act-read-done = একটি ফাইল পড়েছি
# $name is a tool's technical name.
act-other-run = কাজ চলছে…
act-other-done = { $name } চালিয়েছি
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = হয়নি: { $action }
act-thinking-run = ভাবছি…
act-thinking-done = ভেবেছি
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n }টি কাজ
   *[other] { $n }টি কাজ
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = বিল্ডের আউটপুট
detect-build-consequence = ওই প্রজেক্টের পরের বিল্ডে আবার তৈরি হবে; প্রথম বিল্ড ধীর হবে
detect-deps-title = প্রজেক্টের ডিপেন্ডেন্সি (node_modules, venv)
detect-deps-consequence = ওই প্রজেক্টে npm install বা pip install চালালে ফিরে আসবে
detect-pkg-cache-title = প্যাকেজ ম্যানেজারের ক্যাশ
detect-pkg-cache-consequence = দরকার হলে প্যাকেজ আবার ডাউনলোড হবে
detect-app-cache-title = ব্রাউজার ও অ্যাপের ক্যাশ
detect-app-cache-consequence = অ্যাপ নিজেই আবার বানিয়ে নেয়; আগে অ্যাপটি বন্ধ করুন
detect-temp-title = অস্থায়ী ফাইল
detect-temp-consequence = কিছুই হারায় না; যেগুলো ব্যবহার হচ্ছে সেগুলো বাদ যায়
detect-logs-title = লগ ফাইল
detect-logs-consequence = শুধু সমস্যা খুঁজতে লাগে
detect-dumps-title = ক্র্যাশ ডাম্প
detect-dumps-consequence = শুধু পুরোনো ক্র্যাশ বিশ্লেষণ করা ডেভেলপারদের লাগে
detect-old-downloads-title = ডাউনলোডে পুরোনো ইনস্টলার ও ডিস্ক ইমেজ
detect-old-downloads-consequence = আবার ইনস্টল করতে হলে নতুন করে ডাউনলোড করুন
detect-big-old-title = এক বছরের বেশি ছোঁয়া হয়নি এমন বড় ফাইল
detect-big-old-consequence = ফাইলভেদে আলাদা: প্রতিটি দেখে নিন
detect-extra-copies-title = বড় ফাইল, যেগুলো বাড়তি কপি মনে হচ্ছে
detect-extra-copies-consequence = প্রতিটির একটি করে কপি থেকে যাবে; শুধু নাম ও আকার মেলানো হয়েছে, তাই সরানোর আগে ফাইল খুলে দেখুন
detect-last-copies-consequence = এদের কিছুর জন্য Heft এমন কোনো কপি পায়নি যা থেকে যাবে; শুধু নাম ও আকার মেলানো হয়েছে, তাই সরানোর আগে দেখে নিন আপনার কাছে আরেকটি কপি আছে
detect-old-archives-title = ডাউনলোডে পুরনো আর্কাইভ
detect-old-archives-consequence = এগুলো ছবি, ব্যাকআপ বা কাজের একমাত্র কপি হতে পারে: আগে ভেতরে দেখে নিন
detect-win-update-title = ডাউনলোড করা Windows আপডেট
detect-win-update-consequence = Windows-এর যে আপডেট এখনও দরকার, সেগুলো সে আবার ডাউনলোড করে নেবে
detect-recycle-title = রিসাইকেল বিন
detect-recycle-title-mac = ট্র্যাশ
detect-recycle-consequence = মোছা ফাইল আর ফিরিয়ে আনা যাবে না
detect-system-files-title = হাইবারনেশন ও পেজ ফাইল
detect-system-files-consequence = সিস্টেম নিজে সামলায়; সিস্টেম সেটিংসে ছোট করুন, কখনো মুছবেন না
detect-models-title = এআই মডেলের ওয়েট
detect-models-consequence = মডেল আবার ডাউনলোড করতে হবে (প্রায়ই কয়েক জিবি)
detect-vm-title = ভার্চুয়াল মেশিন ও Docker ডিস্ক
detect-vm-consequence = ভার্চুয়াল মেশিন বা কন্টেইনারের ভেতরের সবকিছু হারিয়ে যাবে
detect-games-title = গেম লাইব্রেরি
detect-games-consequence = গেম আবার ডাউনলোড করতে হবে; লঞ্চার থেকে আনইনস্টল করুন
detect-old-system-title = আগের Windows ইনস্টলেশন
detect-old-system-consequence = আগের Windows-এ আর ফিরে যাওয়া যাবে না; ডিস্ক ক্লিনআপ দিয়ে সরান
detect-backups-title = ডিভাইসের ব্যাকআপ
detect-backups-consequence = ব্যাকআপ হারিয়ে যাবে; সবচেয়ে নতুনটি রাখুন
detect-other-title = অন্যান্য

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust বিল্ডের আউটপুট
demo-rust-reason = Rust প্রজেক্টের কম্পাইল করা ফাইল (Cargo.toml-এর পাশের target ফোল্ডার)। Cargo প্রতিবার বিল্ডে এগুলো লেখে এবং সবসময় আবার বানাতে পারে; ইনক্রিমেন্টাল ক্যাশ কয়েক মাসে সীমাহীন বেড়ে যায়।
demo-rust-consequence = পরের cargo build-এ আবার তৈরি হবে, একবার একটু বেশি সময় লাগবে
demo-tools-title = টুলের ক্যাশ
demo-tools-reason = Python, টেস্ট রানার ও ওয়েব বান্ডলারের ক্যাশ। প্রতিটি টুল পরের বার চালালে আবার ভরে নেয়।
demo-tools-consequence = প্রতিটি টুলের প্রথম চালানো একটু ধীর হবে
demo-node-title = Node.js ডিপেন্ডেন্সি
demo-node-reason = JavaScript প্রজেক্টের ইনস্টল করা npm প্যাকেজ। npm install এগুলো package-lock.json থেকে ফিরিয়ে আনে, তবে পুরোনো প্রজেক্ট আর ঠিকমতো ইনস্টল নাও হতে পারে।
demo-node-consequence = প্রজেক্টে আবার কাজ করার আগে সেখানে npm install চালান
demo-venv-title = Python ভার্চুয়াল এনভায়রনমেন্ট
demo-venv-reason = প্রজেক্টের প্যাকেজসহ আলাদা Python ইনস্টল। requirements বা pyproject থেকে আবার বানানো যায়, তবে ডাউনলোড করতে হয়।
demo-venv-consequence = uv sync বা pip install -r requirements.txt দিয়ে আবার বানান
demo-dist-title = বিল্ড ও রিলিজের আউটপুট
demo-dist-reason = সাধারণত তৈরি-করা ফাইল থাকে এমন ফোল্ডার, কিন্তু কখনো কখনো রিলিজ বিল্ডের একমাত্র কপিও এখানে থাকে। সরানোর আগে ভেতরটা দেখে নিন।
demo-dist-consequence = প্রজেক্টের বিল্ডে আবার তৈরি হবে, যদি এখনো বিল্ড হয়
demo-git-title = Git ইতিহাস
demo-git-reason = প্রতিটি রিপোজিটরির পুরো ইতিহাস। সরালে যেসব কমিট কোথাও পুশ করা হয়নি সেগুলো হারিয়ে যাবে।
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: এই ফোল্ডারের { $share }
demo-summary-build = { $n ->
    [one] অনেক ফোল্ডারে ছড়ানো { $n }টি প্রজেক্টের বিল্ড আউটপুট ও ডিপেন্ডেন্সি
   *[other] অনেক ফোল্ডারে ছড়ানো { $n }টি প্রজেক্টের বিল্ড আউটপুট ও ডিপেন্ডেন্সি
}
demo-largest-label = সবচেয়ে বড় ফাইল
demo-largest-note = এই স্ক্যানের সবচেয়ে বড় একক ফাইল।
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }। প্রতিটি প্রজেক্টে cargo clean চালালে এটি খালি হয়।
demo-tip-sort = ডিস্কে সত্যিই কতটা জায়গা যাচ্ছে দেখতে “ডিস্কে আকার”-এ যান।
demo-status = AppData-র ক্যাশ দেখছি

## Through what the assistant runs (settings), agents and other API providers
settings-via = সহকারী যার মাধ্যমে চলে
settings-via-auto = স্বয়ংক্রিয়
settings-via-auto-hint = এখানে সংরক্ষিত কী অগ্রাধিকার পায়; কী না থাকলে Claude Code বা Codex, যদি ইনস্টল থাকে ও সাইন ইন করা থাকে।
settings-via-key = API কী
settings-via-detecting = খোঁজা হচ্ছে…
settings-via-missing = ইনস্টল করা নেই
settings-via-signed-out = সাইন ইন করা নেই
settings-agent-model = মডেল
settings-agent-default = এজেন্টের ডিফল্ট
settings-recommended = প্রস্তাবিত
settings-agent-other = অন্য মডেল (ব্যবহারে Enter)
settings-agent-note = আপনার { $agent } সাবস্ক্রিপশন ও তার সীমায় চলে। Heft একে শুধু নিজের টুল ও ওয়েব সার্চ দেয়: কোনো কমান্ড নেই, কোনো ফাইল নেই, কিছু মোছা হয় না।
settings-provider = প্রদানকারী
settings-provider-custom = OpenAI-সামঞ্জস্যপূর্ণ
settings-api-base = ঠিকানা (base URL), সংরক্ষণে Enter
settings-api-base-bad = এই ঠিকানা ব্যবহার করা যাবে না। এটি https:// দিয়ে শুরু করুন। http:// ঠিকানা শুধু এই কম্পিউটার ও আপনার লোকাল নেটওয়ার্কের জন্য কাজ করে।
settings-api-base-missing = আগে সার্ভারের ঠিকানা লিখুন, যেমন http://localhost:11434/v1।
settings-api-model = মডেল, সংরক্ষণে Enter
settings-api-key = { $provider } কী
settings-api-key-store-win = এই Windows ব্যবহারকারীর জন্য এনক্রিপ্ট করে রাখা হয় (DPAPI); আর দেখানো হয় না, { $provider } ছাড়া কোথাও পাঠানোও হয় না।
settings-api-key-store-mac = আপনার macOS কীচেইনে রাখা হয়; আর দেখানো হয় না, { $provider } ছাড়া কোথাও পাঠানোও হয় না।
settings-api-key-store-other = এই ব্যবহারকারীর জন্য Heft-এর ডেটা ফোল্ডারে রাখা হয়; { $provider } ছাড়া কোথাও পাঠানো হয় না।
settings-api-key-checking = { $provider }-এ কী যাচাই হচ্ছে…
settings-api-key-rejected = { $provider } এই কী নেয়নি। এটি সরিয়ে সঠিক কীটি পেস্ট করুন।
settings-api-key-offline = কী যাচাইয়ের জন্য { $provider }-এর সাথে যোগাযোগ করা যায়নি; কীটি সংরক্ষিত আছে।
settings-api-key-get = { $provider } কী নিন
err-nokey-agents = অথবা Claude Code বা Codex ইনস্টল করে সাইন ইন করুন: সহকারী কী ছাড়াই এটি ব্যবহার করবে।
settings-via-unsupported = সমর্থিত নয়
agent-unsupported = এই { $agent } ইনস্টলেশন সমর্থিত নয়: Heft এটিকে সীমাবদ্ধ করতে পারে না। এটি আপডেট করুন বা সহকারীর সেটিংসে অন্য বিকল্প বেছে নিন।
settings-models-refresh = তালিকা রিফ্রেশ করুন
settings-models-refreshing = তালিকা রিফ্রেশ হচ্ছে…
settings-models-more = আরও মডেল: { $n }। নিচে খুঁজুন (বাছতে Enter)
settings-model-use = “{ $name }” ব্যবহার করুন
drive-reading = পড়া হচ্ছে…
drive-unavailable = এখন পাওয়া যাচ্ছে না
opening-folder = { $path } খোলা হচ্ছে…
elev-failed = অ্যাডমিনিস্ট্রেটর অ্যাক্সেস চালু হয়নি। আবার চেষ্টা করুন
elev-restart = আপডেট শেষ করতে Heft রিস্টার্ট করুন, তারপর আবার চেষ্টা করুন
item-gone = এই জিনিসটি আর ডিস্কে নেই। এটি তালিকা থেকে সরানো হয়েছে
remove-admin-title = অ্যাডমিনিস্ট্রেটরের অধিকার লাগবে
remove-admin-trash = অ্যাডমিনিস্ট্রেটরের অধিকার ছাড়া Windows Heft-কে এটি সরাতে দেয় না। অ্যাডমিনিস্ট্রেটর হিসেবে রিসাইকেল বিনে সরাবেন?
remove-admin-delete = অ্যাডমিনিস্ট্রেটরের অধিকার ছাড়া Windows Heft-কে এটি সরাতে দেয় না। অ্যাডমিনিস্ট্রেটর হিসেবে স্থায়ীভাবে মুছবেন? এটি আর ফেরানো যাবে না।
remove-admin-ok = অ্যাডমিনিস্ট্রেটর হিসেবে সরান
remove-other-disk = সরানো হয়নি: এই ফোল্ডার অন্য ডিস্কে বা সিস্টেম ফোল্ডারে গেছে, আর সেখানকার সবকিছু মুছে যেত। Heft এর ভেতরের জিনিস গোনেনি
refused-bin-name = এর নামের কারণে, বা এটি যে ফোল্ডারে আছে তার নামের কারণে, Windows এটি রিসাইকেল বিনে রাখতে পারছে না। সরাতে এতে ডান-ক্লিক করে “স্থায়ীভাবে মুছুন” বেছে নিন
refused-shell-name = Windows এটি খুলতে পারছে না: এর নাম বা এটি যে ফোল্ডারে আছে তার নাম ডট বা স্পেস দিয়ে শেষ হয়েছে, কিংবা সিস্টেম সেটি সংরক্ষিত রেখেছে
refused-unclear-name = নামে এমন অক্ষর আছে যা Windows সামলাতে পারে না, অথবা এখানকার অন্য একটি জিনিস থেকে একে আলাদা করা যায় না। কিছু বদলানো হয়নি
refused-mount = এই ফোল্ডারের ভেতরে আরেকটি ডিস্ক যুক্ত আছে: { $path }। আগে সেটি খুলে নিন, না হলে তার সবকিছু মুছে যাবে
refused-mac-trash = ত্রুটি: { $error } macOS Heft-কে এই জিনিসটি সরাতে না দিলে এটি Finder থেকে ট্র্যাশে সরান
err-setup-title = সহকারী চালু হতে পারছে না
err-setup-settings = সেটিংস খুলুন
agent-missing = { $agent } এই কম্পিউটারে পাওয়া যায়নি। এটি ইনস্টল করে সাইন ইন করুন, তারপর আবার চেষ্টা করুন, কিংবা সেটিংসে অন্য একটি বিকল্প বেছে নিন।
agent-signed-out = { $agent }-এ সাইন ইন করা নেই। { $agent } একবার খুলে সাইন ইন করুন, তারপর আবার চেষ্টা করুন, কিংবা সেটিংসে অন্য একটি বিকল্প বেছে নিন।
snapshot-lost = ফোল্ডারটি পাওয়া যাচ্ছে না
snapshot-lost-tip = ফোল্ডারটি পড়া যায়নি: হয়তো এর ডিস্ক খুলে নেওয়া হয়েছে। সেটি যুক্ত করে F5 চাপুন; ততক্ষণ আগের স্ক্যান দেখানো হচ্ছে।
remove-size-folder = { $n ->
    [one] ডিস্কে { $size }, { $n }টি ফাইল
   *[other] ডিস্কে { $size }, { $n }টি ফাইল
}
remove-warn-system = সিস্টেম ও আপনার প্রোগ্রামগুলোর এই ফোল্ডার দরকার। এটি ছাড়া সেগুলো কাজ বন্ধ করে দিতে পারে।
remove-warn-system-file = এই ফাইল সিস্টেম নিজেই সামলায়। এটি হাত দিয়ে মুছবেন না।
remove-warn-git = এখানে একটি প্রজেক্টের ইতিহাস রাখা আছে। অন্য কোথাও আপলোড না করা কাজ হারিয়ে যাবে।
remove-warn-browser = এখানে একটি ব্রাউজারের বুকমার্ক, পাসওয়ার্ড, ইতিহাস ও লগইন রাখা আছে।
remove-warn-installer = ইনস্টল করা প্রোগ্রাম মেরামত, আপডেট ও আনইনস্টল করতে এটি লাগে।
remove-warn-keep = Heft পরামর্শ দেয় এই ফোল্ডার রেখে দিতে: কিছু একটার এখনও এটি দরকার।
remove-binned = { $size } রিসাইকেল বিনে সরানো হয়েছে। বিন খালি করলে জায়গা খালি হবে।
remove-binned-mac = { $size } ট্র্যাশে সরানো হয়েছে। ট্র্যাশ খালি করলে জায়গা খালি হবে।
remove-bin-open = রিসাইকেল বিন খুলুন
remove-bin-open-mac = ট্র্যাশ খুলুন
remove-bin-refuse = এটি আগেই রিসাইকেল বিনে আছে। জায়গা খালি করতে বিন খালি করুন।
remove-bin-refuse-mac = এটি আগেই ট্র্যাশে আছে। জায়গা খালি করতে ট্র্যাশ খালি করুন।
ai-bin-hint = এই জায়গা খালি করতে রিসাইকেল বিন খালি করুন।
ai-bin-hint-mac = এই জায়গা খালি করতে ট্র্যাশ খালি করুন।
remove-failed = সরানো হয়নি: { $total }-এর মধ্যে { $n }
remove-partial = এর কিছু ফাইল হয়তো এর মধ্যেই মুছে গেছে ({ $error })। কী বাকি আছে দেখতে আবার স্ক্যান করুন।
remove-at-least = কমপক্ষে { $size }
remove-uncounted-warning = Heft এর ভেতরের সবকিছু গোনেনি: যা দেখানো হয়েছে তার চেয়ে বেশি সরানো হবে।
refused-protected = এটি একটি পুরো ড্রাইভ, অথবা এতে Windows, ইনস্টল করা প্রোগ্রাম বা ব্যবহারকারীর প্রোফাইল আছে। Heft অ্যাডমিনিস্ট্রেটর হিসেবে এটি সরায় না। কিছুই বদলানো হয়নি
remove-admin-needed = যেসব আইটেম সরাতে অ্যাডমিনিস্ট্রেটরের অধিকার লাগবে: { $n }টি
remove-admin-continue = চালিয়ে যান…
remove-failed-internal = অভ্যন্তরীণ ত্রুটি
ai-removing = { $total }-এর মধ্যে { $n } সরানো হচ্ছে…
close-removing = { $n ->
    [one] এখনও { $n }টি আইটেম সরানো হচ্ছে। শেষ হলে Heft বন্ধ হবে। এখনই বন্ধ করতে আবার বন্ধ করুন।
   *[other] এখনও { $n }টি আইটেম সরানো হচ্ছে। শেষ হলে Heft বন্ধ হবে। এখনই বন্ধ করতে আবার বন্ধ করুন।
}
restart-removing = { $n ->
    [one] এখনও { $n }টি আইটেম সরানো হচ্ছে। শেষ হলে Heft রিস্টার্ট হবে।
   *[other] এখনও { $n }টি আইটেম সরানো হচ্ছে। শেষ হলে Heft রিস্টার্ট হবে।
}
