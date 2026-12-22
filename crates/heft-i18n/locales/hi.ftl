### Heft — Hindi (हिन्दी). Every other file has the same keys.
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
unit-auto = स्वतः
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
seconds = { $s }{" "}सेकंड
# How long ago something happened.
ago-now = अभी-अभी
ago-min = { $n } मिनट पहले
ago-hours = { $n } घंटे पहले
ago-days = { $n ->
    [one] { $n } दिन पहले
   *[other] { $n } दिन पहले
}

## Common words

# Button in confirmation dialogs.
cancel = रद्द करें
# Tooltip of an × button that closes a panel.
close = बंद करें
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = फ़ाइल एक्सप्लोरर में दिखाएँ
reveal-finder = Finder में दिखाएँ

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = ड्राइव
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = फ़ोल्डर चुनें…
toolbar-scan-parent = ऊपरी फ़ोल्डर स्कैन करें
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = रोकें
toolbar-rescan = दोबारा स्कैन करें
toolbar-show-files = ट्री में फ़ाइलें दिखाएँ
toolbar-treemap = ट्रीमैप
toolbar-findings-only = सिर्फ़ सहायक के निष्कर्ष दिखाएँ
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = व्यवस्थापक
toolbar-admin-waiting = मंज़ूरी का इंतज़ार है…
toolbar-admin-tip = रीस्टार्ट किए बिना सुरक्षित फ़ोल्डर पढ़ें
search-placeholder = नाम खोजें

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = आकार
# Space the files really take on the disk (clusters), not their length.
mode-allocated = डिस्क पर
mode-files = फ़ाइलें

# Tabs above the table.
tab-tree = ट्री
tab-top-files = सबसे बड़ी फ़ाइलें
tab-extensions = एक्सटेंशन

## Table columns (narrow: about 12 characters)

col-name = नाम
col-size = आकार
col-allocated = डिस्क पर
col-files = फ़ाइलें
col-folders = फ़ोल्डर
# Share of the parent folder, drawn as a bar.
col-percent = % मूल का
col-percent-tip-size = जिस फ़ोल्डर में है उसमें इसका हिस्सा, आकार के अनुसार
col-percent-tip-allocated = जिस फ़ोल्डर में है उसमें इसका हिस्सा, डिस्क पर घेरी गई जगह के अनुसार
col-percent-tip-files = जिस फ़ोल्डर में है उसमें इसका हिस्सा, फ़ाइलों की संख्या के अनुसार
col-modified = संशोधित
col-path = पथ
col-extension = एक्सटेंशन

table-scanning = स्कैन हो रहा है…
table-unreadable = यह फ़ोल्डर पढ़ा नहीं जा सका
table-unreadable-hint = व्यवस्थापक के रूप में फिर कोशिश करें
table-unreadable-hint-mac = सिस्टम सेटिंग्स › गोपनीयता और सुरक्षा में “पूरी डिस्क एक्सेस” की अनुमति दें, फिर दोबारा स्कैन करें
table-no-match = खोज से कुछ नहीं मिला
table-empty = यह फ़ोल्डर खाली है
table-missing = यह फ़ोल्डर नहीं मिला
table-missing-hint = हो सकता है इसे कहीं और ले जाया गया हो या हटा दिया गया हो, या इसकी डिस्क जुड़ी न हो
table-no-findings = सहायक ने यहाँ कुछ चिह्नित नहीं किया
# Next to a row while it is being moved to the trash or deleted.
table-deleting = हटाया जा रहा है…
table-shared-file = यह फ़ाइल डिस्क पर कई जगह दिखती है, पर सिर्फ़ एक बार रखी गई है। इसका आकार केवल एक जगह गिना गया है।
panel-after-scan = स्कैन पूरा होने पर उपलब्ध
panel-empty = यहाँ दिखाने को कुछ नहीं है

## File types (legend of the map, the Extensions tab)

type-video = वीडियो
type-audio = ऑडियो
type-images = चित्र
type-archives = आर्काइव
type-documents = दस्तावेज़
type-code = कोड और टेक्स्ट
type-programs = प्रोग्राम
type-data = डेटाबेस और डिस्क
type-models = AI मॉडल
type-system = सिस्टम
type-other = अन्य

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = फ़ोकस
map-folder = फ़ोल्डर
# A block that joins many small files and folders.
map-small-items = छोटे आइटम
map-items = { $n ->
    [one] { $n } आइटम
   *[other] { $n } आइटम
}
# $share is a percentage like "12.5 %".
map-share = मैप का { $share }

## Status bar

status-scanning = स्कैन जारी
status-stopped = रुका हुआ
status-done = पूरा हुआ
# Short labels before numbers: "Files 682,904".
status-files = फ़ाइलें
status-folders = फ़ोल्डर
status-size = आकार
status-allocated = डिस्क पर
status-system-volumes = macOS खुद स्टार्टअप फ़ाइलों और मेमोरी के लिए { $size } और इस्तेमाल करता है। स्थानीय स्नैपशॉट से घिरी जगह भी गिनी नहीं गई है।
status-time = समय
# Scan speed.
status-rate = { $n } फ़ाइल/से
elev-waiting = व्यवस्थापक की मंज़ूरी का इंतज़ार है…
elev-queued = स्कैन पूरा होने पर सुरक्षित फ़ोल्डर पढ़े जाएँगे
elev-reading = सुरक्षित फ़ोल्डर पढ़े जा रहे हैं…
elev-done = सुरक्षित फ़ोल्डर पढ़ लिए गए
elev-partial = कुछ फ़ोल्डर अब भी सुरक्षित हैं
elev-declined = व्यवस्थापक की अनुमति नहीं मिली
# Folders the scan was not allowed to read.
denied-count = { $n } तक पहुँच नहीं
denied-hint-mac = सिस्टम सेटिंग्स › गोपनीयता और सुरक्षा में “पूरी डिस्क एक्सेस” की अनुमति दें, फिर इन फ़ोल्डरों को दोबारा पढ़ने के लिए क्लिक करें
denied-hint-reread = इन फ़ोल्डरों को दोबारा पढ़ने के लिए क्लिक करें
denied-hint-admin = रीस्टार्ट किए बिना व्यवस्थापक के रूप में पढ़ने के लिए क्लिक करें
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $total } में से { $free } खाली

## Start screen

start-title = जगह कौन घेर रहा है?
start-subtitle = कोई डिस्क या फ़ोल्डर चुनें, या फ़ोल्डर को यहाँ खींचकर छोड़ें
start-volumes = डिस्क
start-recent = हाल के फ़ोल्डर

## Context menu of a row

menu-open = खोलें
menu-copy-path = पथ कॉपी करें
menu-scan-folder = यह फ़ोल्डर स्कैन करें
menu-ask-ai = इस फ़ोल्डर के बारे में सहायक से पूछें
menu-trash = रीसायकल बिन में भेजें
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = ट्रैश में भेजें
menu-delete = हमेशा के लिए हटाएँ

## Removing files

remove-trash-title = रीसायकल बिन में भेजें?
remove-trash-title-mac = ट्रैश में भेजें?
remove-delete-title = हमेशा के लिए हटाएँ?
# Dialog buttons.
remove-trash-ok = रीसायकल बिन में भेजें
remove-trash-ok-mac = ट्रैश में भेजें
remove-delete-ok = हटाएँ
remove-cannot-undo = इसे वापस नहीं लाया जा सकेगा।
remove-self-warning = इसमें खुद Heft मौजूद है। हटाने के बाद Heft काम करना बंद कर देगा।
remove-shared-note = इनमें से कुछ फ़ाइलें दूसरे फ़ोल्डरों से भी इस्तेमाल होती हैं, इसलिए उनके आकार से कम जगह खाली हो सकती है।
remove-last-copy-warning = जहाँ तक Heft देख पा रहा है, चुनी हुई चीज़ों की कोई कॉपी नहीं बचेगी।
remove-nothing = हटाने के लिए कुछ नहीं है: ये पथ अब स्कैन में नहीं हैं
remove-items = { $n ->
    [one] { $n } आइटम
   *[other] { $n } आइटम
}
# A notification; $error is the system's message, usually in English.
op-failed = नहीं हो सका: { $error }
internal-error = आंतरिक त्रुटि: { $error }। Heft चलता रहेगा; विवरण { $log } में है
crash-closed = किसी त्रुटि के कारण Heft बंद हो गया। विवरण { $log } में है
crash-no-start = Heft शुरू नहीं हो सका: { $error }। विवरण { $log } में है
crash-folder-left-out = { $folder } दिखाते समय किसी त्रुटि के कारण Heft बंद हो गया, इसलिए वह उस फ़ोल्डर के बिना शुरू हुआ। विवरण { $log } में है
mac-menu-about = Heft के बारे में
mac-menu-hide = Heft छिपाएँ
mac-menu-hide-others = बाकी छिपाएँ
mac-menu-show-all = सभी दिखाएँ
mac-menu-quit = Heft बंद करें
mac-menu-edit = संपादित करें
mac-menu-undo = पूर्ववत करें
mac-menu-redo = फिर से करें
mac-menu-cut = कट करें
mac-menu-copy = कॉपी करें
mac-menu-paste = पेस्ट करें
mac-menu-select-all = सभी चुनें
mac-menu-window = विंडो
mac-menu-minimize = छोटा करें
mac-menu-close = विंडो बंद करें

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = स्नैपशॉट · { $age }
snapshot-updating = अपडेट हो रहा है…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = { $when } का स्नैपशॉट दिखाया जा रहा है।
snapshot-refreshing = नया स्कैन बैकग्राउंड में चल रहा है और पूरा होने पर इसकी जगह ले लेगा।
snapshot-rescan = ताज़ा करने के लिए दोबारा स्कैन करें।
snapshot-offer = विश्लेषण किए गए फ़ोल्डरों में बदलाव हुए हैं। विश्लेषण अपडेट करें?
# Button.
snapshot-offer-update = अपडेट करें

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = बिल्ड { $build } · के बारे में और अपडेट
version-new-tip = नया संस्करण उपलब्ध है: { $version }
# Small button in the title bar.
version-restart = नया संस्करण उपलब्ध: रीस्टार्ट करें
version-restarting = रीस्टार्ट हो रहा है…
version-restart-waiting = हटाने का काम पूरा होने पर Heft रीस्टार्ट होगा…
version-restart-failed = नया संस्करण शुरू नहीं हुआ: { $error }। यह विंडो चलती रहेगी। अगली बार Heft न खुले तो इसे रिलीज़ पेज से दोबारा डाउनलोड करें।

## About and updates (the window opened by a click on the version)

upd-stable = स्थिर
upd-dev-build = डेवलपमेंट बिल्ड
# $kind is upd-stable or upd-dev-build.
upd-current = मौजूदा संस्करण { $version } · { $kind }
upd-checking = अपडेट जाँचे जा रहे हैं…
upd-not-checked = अभी तक जाँच नहीं हुई
# $ago is one of the ago-… texts.
upd-last-checked = आख़िरी जाँच: { $ago }
upd-check-now = अभी जाँचें
upd-up-to-date = Heft अप-टू-डेट है।
# $error explains why, often in English (network messages).
upd-check-failed = अपडेट की जाँच नहीं हो सकी: { $error }
upd-check-failing = अपडेट की पिछली सफल जाँच: { $ago }। ताज़ा जाँच विफल रही: { $error }
upd-new-version = नया संस्करण उपलब्ध है: { $version }
# $done and $total are sizes.
upd-downloading = डाउनलोड हो रहा है और हस्ताक्षर जाँचा जा रहा है… { $done } / { $total }
upd-installed = संस्करण { $version } इंस्टॉल हो गया
upd-replaced = नया संस्करण पहले से इंस्टॉल है
upd-restart-hint = चलाने के लिए Heft को रीस्टार्ट करें। यही फ़ोल्डर फिर खुलेगा।
upd-restart = रीस्टार्ट करें
upd-failed = अपडेट इंस्टॉल नहीं हुआ
upd-release-page = रिलीज़ पेज
# Button: download and install the new version.
upd-install = अपडेट करें
upd-no-install-build = बिल्ड फ़ोल्डर से चलाया गया है: रिलीज़ खुद डाउनलोड करें।
upd-no-install-readonly = प्रोग्राम फ़ोल्डर में लिखा नहीं जा सकता: रिलीज़ खुद डाउनलोड करें।
upd-no-install-bundle = Heft.app से नहीं चलाया गया: रिलीज़ खुद डाउनलोड करें।
upd-no-install = रिलीज़ खुद डाउनलोड करें।
upd-download = डाउनलोड करें
upd-whats-new = Heft { $version } में नया क्या है
# Small labels above version numbers.
upd-current-label = मौजूदा संस्करण
upd-new-label = नया संस्करण
upd-no-notes = रिलीज़ नोट्स नहीं हैं।
upd-skip = यह संस्करण छोड़ें
upd-skipped = छोड़ दिया गया: इस रिलीज़ के संस्करण में बिंदु नहीं है
upd-auto = अपडेट अपने-आप जाँचें
upd-build = बिल्ड { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = सार्वजनिक कुंजी गलत है: { $error }
upd-err-signature = हस्ताक्षर गलत है: { $error }
upd-err-signature-text = हस्ताक्षर गलत है: यह टेक्स्ट नहीं है
upd-err-verify = हस्ताक्षर मेल नहीं खाता: { $error }
upd-err-manifest = रिलीज़ का विवरण गलत है: { $error }
upd-err-manifest-other = रिलीज़ के विवरण पर किसी और फ़ाइल के लिए हस्ताक्षर हैं
upd-err-address = डाउनलोड का अनपेक्षित पता { $url }
upd-err-file-other = फ़ाइल पर किसी और फ़ाइल के रूप में हस्ताक्षर हैं
upd-err-too-large = फ़ाइल रिलीज़ विवरण में बताए आकार से बड़ी है
upd-err-size = { $got } बाइट डाउनलोड हुए, { $want } अपेक्षित थे
upd-err-checksum = SHA-256 चेकसम मेल नहीं खाता
upd-err-no-build = इस रिलीज़ में इस कंप्यूटर के लिए बिल्ड नहीं है
upd-err-move-old = चल रही कॉपी को अलग नहीं किया जा सका: { $error }
upd-err-move-new = नया संस्करण उसकी जगह पर नहीं रखा जा सका: { $error }
upd-err-archive = डाउनलोड किए आर्काइव में Heft.app नहीं है
# The interface language picker.
lang-label = भाषा
# First item of the list: follow the system. $name is that language's own name.
lang-system = सिस्टम ({ $name })
mcp-connect-title = अपने एआई एजेंट से जोड़ें
mcp-connect-hint = Claude Code, Codex और दूसरे एजेंट Heft के स्कैन पढ़ सकेंगे। सेटअप टेक्स्ट कॉपी करें और अपने एजेंट में पेस्ट करें।
mcp-connect-copy = सेटअप टेक्स्ट कॉपी करें
mcp-connect-copied = कॉपी किया गया। इसे अपने एजेंट की चैट में पेस्ट करें: वह Heft से खुद जुड़ जाएगा।

## The assistant: verdicts (how safe removing something is)

verdict-safe = सुरक्षित
verdict-probably-safe = शायद सुरक्षित
# Needs the person to look before deciding.
verdict-review = पहले जाँचें
verdict-keep = रखें
# Heading of the group of findings shown only to explain them.
ai-group-keep = जैसा है वैसा रहने दें

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · त्रुटि
ai-chip-freeable = AI · { $size }
ai-offline-tip = सहायक उपलब्ध नहीं है। निष्कर्ष पैनल खोलने के लिए क्लिक करें
# Title of the panel with the assistant's findings.
ai-insights = निष्कर्ष
ai-chat = चैट
ai-thinking = सोच रहा है
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } चरण
   *[other] { $n } चरण
}
ai-stop = रोकें
ai-can-free = खाली हो सकता है
ai-nothing-yet = अभी कुछ चिह्नित नहीं है। सहायक इस स्कैन को देखकर सुझाता है कि क्या हटाना सुरक्षित है; वह खुद कभी कुछ नहीं हटाता।
# Main button: the standard analysis.
ai-analyze = इस डिस्क का विश्लेषण करें
ai-analyze-via = यह { $via } के ज़रिए चलता है। जो फ़ोल्डर और फ़ाइलों के नाम यह पढ़ता है, वे वहीं भेजे जाते हैं।
# Under the big number of what can be freed.
ai-safe-and-probably = सुरक्षित और शायद सुरक्षित
ai-what-takes = जगह कौन घेर रहा है
ai-selected = { $n ->
    [one] { $n } चुना गया
   *[other] { $n } चुने गए
}
ai-trash-selected = रीसायकल बिन में भेजें…
ai-trash-selected-mac = ट्रैश में भेजें…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } फ़ोल्डर
   *[other] { $n } फ़ोल्डर
}
ai-card-after = हटाने के बाद:
ai-card-more = { $n ->
    [one] + { $n } और छोटा
   *[other] + { $n } और छोटे
}
ai-card-read-more = और देखें
ai-card-less = कम दिखाएँ
ai-card-show = दिखाएँ
ai-card-ask = सहायक से पूछें
ai-card-hide = छिपाएँ
ai-group-hidden = छिपाए गए
ai-card-restore = फिर दिखाएँ
# Status texts.
ai-status-offline = सहायक उपलब्ध नहीं है
ai-status-starting = सहायक शुरू हो रहा है
ai-status-nokey = सहायक की सेटिंग में DeepSeek API कुंजी जोड़ें
ai-status-nokey-api = सहायक की सेटिंग में { $provider } कुंजी जोड़ें
ai-waiting = सहायक तैयार होते ही शुरू होगा
ai-status-failed = जवाब नहीं मिल सका

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = क्या हटाया जा सकता है?
ask-space = सबसे ज़्यादा जगह क्या घेर रहा है?
ask-what-folder = यह फ़ोल्डर क्या है?
ask-folder = यह फ़ोल्डर क्या है, और क्या इसमें से कुछ हटाया जा सकता है?
# $title is the name of a finding.
ask-group = “{ $title }” समूह के बारे में और बताइए: इसमें क्या है और हटाने पर क्या होगा?

## The assistant: chat

chat-placeholder = सहायक से पूछें…
chat-placeholder-queue = लिखें: यह जवाब पूरा होने के बाद जाएगा…
chat-untitled = बिना नाम की चैट
chat-new = नई चैट
chat-settings = सहायक की सेटिंग
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = सहायक की सेटिंग · मेमोरी { $pct }%
chat-jump-latest = सबसे नए पर जाएँ
chat-opening = चैट खुल रही है…
chat-intro-title = मैं क्या मदद करूँ?
chat-intro-body = सहायक इस स्कैन को देख सकता है: फ़ोल्डरों के आकार, फ़ाइलों के प्रकार और उम्र। वह सिर्फ़ सुझाव देता है; हटाने का फ़ैसला हमेशा आपका रहता है।
chat-queue-held = कतार में है, भेजा नहीं गया: जवाब रोक दिया गया था
chat-queue-unsent = कतार में है, अभी भेजा नहीं गया
chat-queue-waiting = कतार में है: जवाब के बाद जाएगा
chat-send = भेजें
# Small button: put the queued message into the running answer.
chat-queue-now = अभी
chat-queue-now-tip = इसे चल रहे जवाब में जोड़ें
chat-send-tip = भेजें (Enter); Shift+Enter: नई पंक्ति
chat-copied = कॉपी किया गया
chat-stopped = रोक दिया गया
chat-compacting = बातचीत की मेमोरी छोटी की जा रही है…
chat-compacted = बातचीत की मेमोरी छोटी कर दी गई
chat-compact-failed = बातचीत की मेमोरी छोटी नहीं की जा सकी
chat-not-saved = अभी सहेजा नहीं गया ({ $error })। Heft फिर कोशिश कर रहा है। अभी बंद करने पर यह चैट या नई कुंजी खो सकती है।
chat-open-failed = यह चैट खोली नहीं जा सकी: { $error }
chat-open-elsewhere = यह चैट Heft की दूसरी विंडो में खुली है। इसे वहीं जारी रखें।
chat-changed-elsewhere = इस चैट को Heft की दूसरी विंडो में जारी रखा गया। इसे यहाँ खोलने के लिए Heft रीस्टार्ट करें।
# Labels in the developer details of a tool call.
chat-tool = टूल
chat-request = अनुरोध
chat-result = नतीजा
chat-no-result = (कोई नतीजा नहीं)
chat-running = चल रहा है…
# Error cards in the chat.
err-nokey-title = सहायक को DeepSeek कुंजी चाहिए
err-nokey-body = अपनी कुंजी सहायक की सेटिंग में चिपकाएँ; वह इस उपयोगकर्ता के लिए एन्क्रिप्ट करके रखी जाती है।
err-nokey-action = कुंजी जोड़ें
err-network-title = DeepSeek से कनेक्शन नहीं हुआ
err-network-body = अनुरोध पूरा नहीं हो सका। कनेक्शन जाँचकर फिर कोशिश करें।
err-other-title = कुछ गड़बड़ हो गई
err-other-body = सहायक यह जवाब पूरा नहीं कर सका।
err-retry = फिर कोशिश करें
err-details = डेवलपर के लिए ब्योरा
err-hide-details = ब्योरा छिपाएँ
err-provider-any = AI सेवा
err-nokey-title-api = सहायक को { $provider } कुंजी चाहिए
err-key-refused-title = { $provider } ने कुंजी स्वीकार नहीं की
err-key-refused-body = सहायक की सेटिंग में सही कुंजी चिपकाएँ।
err-balance-title = { $provider }: खाते में पैसे नहीं बचे
err-balance-body = सेवा की वेबसाइट पर खाते में पैसे जोड़ें और फिर कोशिश करें।
err-balance-action = पैसे जोड़ें
err-limit-title = { $who } अभी जवाब नहीं दे सकता
err-limit-body = सीमा पूरी हो गई है या सेवा व्यस्त है। थोड़ा रुकें और फिर कोशिश करें।
err-network-title-api = { $provider } से कनेक्शन नहीं हुआ
err-signin-title = { $agent } में दोबारा साइन इन करना होगा
err-signin-body = { $agent } खोलें, साइन इन करें और फिर कोशिश करें।
err-agent-title = { $agent } जवाब नहीं दे सका

## The assistant: list of chats and settings

chats-title = चैट
chats-removed = चैट सूची से हटा दी गई
chats-undo = वापस लाएँ
chats-empty = अभी कोई चैट नहीं है
chats-busy = जवाब पूरा होने पर बाकी चैट खुलेंगी
settings-key = DeepSeek कुंजी
settings-key-store-win = इस Windows उपयोगकर्ता के लिए एन्क्रिप्ट करके रखी गई है (DPAPI); दोबारा दिखाई नहीं जाती और DeepSeek के अलावा कहीं नहीं भेजी जाती।
settings-key-store-mac = आपकी macOS कीचेन में रखी गई है; दोबारा दिखाई नहीं जाती और DeepSeek के अलावा कहीं नहीं भेजी जाती।
settings-key-store-other = इस उपयोगकर्ता के लिए Heft के डेटा फ़ोल्डर में रखी गई है; DeepSeek के अलावा कहीं नहीं भेजी जाती।
# Followed by the last four characters of the key.
settings-key-saved = कुंजी सहेजी गई
settings-key-remove = कुंजी हटाएँ
settings-key-save = सहेजें
settings-starting = सहायक शुरू हो रहा है…
settings-key-checking = DeepSeek से कुंजी जाँची जा रही है…
settings-key-ok = कुंजी काम कर रही है।
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = कुंजी काम कर रही है। बैलेंस: { $balance }
settings-key-rejected = DeepSeek ने यह कुंजी स्वीकार नहीं की। इसे हटाकर सही कुंजी चिपकाएँ।
settings-key-offline = कुंजी जाँचने के लिए DeepSeek तक पहुँच नहीं हो सकी; कुंजी सहेज ली गई है।
settings-key-no-balance = कुंजी काम कर रही है, पर खाते में पैसे नहीं बचे ({ $balance })। पैसे जोड़ें, वरना सवाल नहीं चलेंगे।
settings-key-not-stored = कुंजी सहेजी नहीं जा सकी: { $error }
settings-key-unreadable = पहले सहेजी गई कुंजी पढ़ी नहीं जा सकी। उसे दोबारा चिपकाएँ।
settings-key-change-lost = API कुंजी में हुआ आख़िरी बदलाव सहेजा नहीं गया ({ $error }) और Heft बंद होने पर खो जाएगा। सहायक की सेटिंग खोलें, कुंजी हटाएँ और दोबारा डालें। अगर macOS कीचेन तक पहुँच माँगे तो अनुमति दें।
settings-key-none = बिना कुंजी के चलता है
settings-key-optional = अगर सर्वर को कुंजी नहीं चाहिए तो इसे खाली छोड़ दें।
settings-engine-failed = सहायक का यह हिस्सा शुरू नहीं हो सका, इसलिए अभी कुंजी इस्तेमाल नहीं हो सकती। दोबारा कोशिश के लिए Heft रीस्टार्ट करें। { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = कुंजी platform.deepseek.com से लें
settings-model = मॉडल
# How long the model thinks before answering.
settings-reasoning = सोचने की गहराई
effort-default = डिफ़ॉल्ट
effort-off = बंद
effort-low = कम
effort-high = अधिक
effort-max = अधिकतम
settings-actions = क्रियाएँ
settings-details = ब्योरा हमेशा दिखाएँ (अनुरोध और नतीजे)
settings-memory = मेमोरी
# $pct is a whole number of percent.
settings-memory-used = यह चैट { $pct }% इस्तेमाल कर रही है
settings-memory-hint = भर जाने पर सहायक बातचीत को खुद छोटा कर देता है।

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = पूरी डिस्क पर नज़र डाल रहा है
act-overview-done = पूरी डिस्क पर नज़र डाली
act-list-run = { $path } के अंदर देख रहा है
act-list-done = { $path } के अंदर देखा
act-describe-run = { $path } को समझ रहा है
act-describe-done = { $path } को समझा
act-find-run = { $what } खोज रहा है
act-find-done = { $what } खोजा
act-find-files-run = फ़ाइलें खोज रहा है
act-find-files-done = फ़ाइलें खोजीं
act-detect-run = कैश, बिल्ड और अस्थायी फ़ाइलें जाँच रहा है
act-detect-done = कैश, बिल्ड और अस्थायी फ़ाइलें जाँचीं
act-query-run = स्कैन में गिनती कर रहा है
act-query-done = स्कैन में गिनती की
act-look-run = { $path } का मैप देख रहा है
act-look-done = { $path } का मैप देखा
act-look-disk-run = डिस्क का मैप देख रहा है
act-look-disk-done = डिस्क का मैप देखा
act-image-run = चित्र देख रहा है
act-image-done = चित्र देखा
act-apps-run = इंस्टॉल किए प्रोग्राम जाँच रहा है
act-apps-done = इंस्टॉल किए प्रोग्राम जाँचे
act-web-search-run = वेब पर खोज रहा है: “{ $query }”
act-web-search-done = वेब पर खोजा: “{ $query }”
act-web-read-run = { $host } पढ़ रहा है
act-web-read-done = { $host } पढ़ा
act-flag-run = चिह्नित कर रहा है: { $title }
act-flag-done = चिह्नित किया: { $title }
act-unflag-run = निशान हटा रहा है: { $title }
act-unflag-done = निशान हटाया: { $title }
act-highlight-run = { $path } को हाइलाइट कर रहा है
act-highlight-done = { $path } को हाइलाइट किया
act-summary-run = सारांश लिख रहा है
act-summary-done = सारांश लिखा
act-tip-run = सुझाव लिख रहा है
act-tip-done = सुझाव छोड़ा
act-clear-run = अपने निशान मिटा रहा है
act-clear-done = अपने निशान मिटाए
act-skill-run = डिस्क विश्लेषण गाइड खोल रहा है
act-skill-done = डिस्क विश्लेषण गाइड खोली
act-read-run = फ़ाइल पढ़ रहा है
act-read-done = फ़ाइल पढ़ी
# $name is a tool's technical name.
act-other-run = काम कर रहा है…
act-other-done = { $name } चलाया
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = नहीं हो सका: { $action }
act-thinking-run = सोच रहा है…
act-thinking-done = सोच लिया
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } क्रिया
   *[other] { $n } क्रियाएँ
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = बिल्ड आउटपुट
detect-build-consequence = उस प्रोजेक्ट का अगला बिल्ड इन्हें दोबारा बना देगा; पहला बिल्ड धीमा होगा
detect-deps-title = प्रोजेक्ट की डिपेंडेंसी (node_modules, venv)
detect-deps-consequence = उस प्रोजेक्ट में npm install या pip install से वापस आ जाएँगी
detect-pkg-cache-title = पैकेज मैनेजर के कैश
detect-pkg-cache-consequence = ज़रूरत पड़ने पर पैकेज फिर डाउनलोड होंगे
detect-app-cache-title = ब्राउज़र और ऐप के कैश
detect-app-cache-consequence = ऐप इन्हें खुद दोबारा बना लेंगे; पहले ऐप बंद कर दें
detect-temp-title = अस्थायी फ़ाइलें
detect-temp-consequence = कोई असर नहीं; इस्तेमाल में चल रही फ़ाइलें छोड़ दी जाती हैं
detect-logs-title = लॉग फ़ाइलें
detect-logs-consequence = सिर्फ़ गड़बड़ी खोजने के काम आती हैं
detect-dumps-title = क्रैश डंप
detect-dumps-consequence = सिर्फ़ पुराने क्रैश जाँचने वाले डेवलपर को इनकी ज़रूरत होती है
detect-old-downloads-title = डाउनलोड में पुराने इंस्टॉलर और डिस्क इमेज
detect-old-downloads-consequence = दोबारा इंस्टॉल करना हो तो फिर डाउनलोड कर लें
detect-big-old-title = एक साल से ज़्यादा समय से अनछुई बड़ी फ़ाइलें
detect-big-old-consequence = फ़ाइल पर निर्भर है: हर एक को खुद जाँचें
detect-extra-copies-title = बड़ी फ़ाइलें जो फ़ालतू कॉपी लगती हैं
detect-extra-copies-consequence = हर फ़ाइल की एक कॉपी बची रहेगी; सिर्फ़ नाम और आकार मिलाए गए हैं, इसलिए हटाने से पहले फ़ाइल खोलकर देखें
detect-last-copies-consequence = इनमें से कुछ की ऐसी कॉपी Heft को नहीं मिली जो बची रहे; सिर्फ़ नाम और आकार मिलाए गए हैं, इसलिए हटाने से पहले देख लें कि आपके पास दूसरी कॉपी है
detect-old-archives-title = डाउनलोड में पुराने आर्काइव
detect-old-archives-consequence = हो सकता है ये फ़ोटो, बैकअप या काम की इकलौती कॉपी हों: पहले अंदर देख लें
detect-win-update-title = डाउनलोड किए गए Windows अपडेट
detect-win-update-consequence = जो अपडेट Windows को अब भी चाहिए, वह उन्हें दोबारा डाउनलोड कर लेगा
detect-recycle-title = रीसायकल बिन
detect-recycle-title-mac = ट्रैश
detect-recycle-consequence = हटाई गई फ़ाइलें फिर वापस नहीं लाई जा सकेंगी
detect-system-files-title = हाइबरनेशन और पेज फ़ाइलें
detect-system-files-consequence = इन्हें सिस्टम संभालता है; इन्हें सिस्टम सेटिंग्स में छोटा करें, कभी न हटाएँ
detect-models-title = AI मॉडल के वेट
detect-models-consequence = मॉडल दोबारा डाउनलोड करने होंगे (अक्सर कई GB)
detect-vm-title = वर्चुअल मशीन और Docker डिस्क
detect-vm-consequence = वर्चुअल मशीन या कंटेनर के अंदर का सब कुछ चला जाएगा
detect-games-title = गेम लाइब्रेरी
detect-games-consequence = गेम दोबारा डाउनलोड करने होंगे; उन्हें लॉन्चर से अनइंस्टॉल करें
detect-old-system-title = पिछला Windows इंस्टॉलेशन
detect-old-system-consequence = पिछले Windows पर वापस नहीं लौट पाएँगे; इसे डिस्क क्लीनअप से हटाएँ
detect-backups-title = डिवाइस बैकअप
detect-backups-consequence = बैकअप चला जाएगा; सबसे नया रखें
detect-other-title = अन्य

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust बिल्ड आउटपुट
demo-rust-reason = Rust प्रोजेक्ट की कंपाइल की हुई फ़ाइलें (Cargo.toml के बगल में target फ़ोल्डर)। Cargo इन्हें हर बिल्ड पर लिखता है और कभी भी दोबारा बना सकता है; इन्क्रीमेंटल कैश महीनों में बेहिसाब बढ़ जाते हैं।
demo-rust-consequence = अगले cargo build में दोबारा बन जाएँगी, जो एक बार ज़्यादा समय लेगा
demo-tools-title = टूल के कैश
demo-tools-reason = Python, टेस्ट रनर और वेब बंडलर के कैश। हर टूल अगली बार चलने पर इन्हें फिर भर लेता है।
demo-tools-consequence = हर टूल का पहला रन थोड़ा धीमा होगा
demo-node-title = Node.js डिपेंडेंसी
demo-node-reason = JavaScript प्रोजेक्ट के इंस्टॉल किए npm पैकेज। npm install इन्हें package-lock.json से लौटा देता है, पर पुराना प्रोजेक्ट शायद अब ठीक से इंस्टॉल न हो।
demo-node-consequence = प्रोजेक्ट पर दोबारा काम करने से पहले उसमें npm install चलाएँ
demo-venv-title = Python वर्चुअल एनवायरनमेंट
demo-venv-reason = किसी प्रोजेक्ट के पैकेजों वाले अलग Python इंस्टॉल। इन्हें requirements या pyproject से दोबारा बनाया जा सकता है, बस डाउनलोड करना पड़ेगा।
demo-venv-consequence = uv sync या pip install -r requirements.txt से दोबारा बनाएँ
demo-dist-title = बिल्ड और रिलीज़ आउटपुट
demo-dist-reason = ऐसे फ़ोल्डर जिनमें आम तौर पर अपने-आप बनी फ़ाइलें होती हैं, पर कभी-कभी रिलीज़ बिल्ड की इकलौती कॉपी भी होती है। हटाने से पहले अंदर देख लें।
demo-dist-consequence = प्रोजेक्ट का बिल्ड इन्हें दोबारा बना देगा, अगर वह अब भी बनता है
demo-git-title = Git इतिहास
demo-git-reason = हर रिपॉज़िटरी का पूरा इतिहास। इसे हटाने पर वे सारे कमिट चले जाएँगे जो कहीं पुश नहीं किए गए हैं।
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: इस फ़ोल्डर का { $share }
demo-summary-build = { $n ->
    [one] { $n } प्रोजेक्ट का बिल्ड आउटपुट और डिपेंडेंसी, कई फ़ोल्डरों में बिखरी हुई
   *[other] { $n } प्रोजेक्ट का बिल्ड आउटपुट और डिपेंडेंसी, कई फ़ोल्डरों में बिखरी हुई
}
demo-largest-label = सबसे बड़ी फ़ाइल
demo-largest-note = इस स्कैन की सबसे बड़ी अकेली फ़ाइल।
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }। हर प्रोजेक्ट में cargo clean चलाने से यह जगह खाली हो जाती है।
demo-tip-sort = असल में डिस्क पर क्या जगह घेरता है, यह देखने के लिए “डिस्क पर” चुनें।
demo-status = AppData में कैश जाँच रहा है

## Through what the assistant runs (settings), agents and other API providers
settings-via = सहायक इसके ज़रिए चलता है
settings-via-auto = अपने आप
settings-via-auto-hint = यहाँ सहेजी गई कुंजी को प्राथमिकता मिलती है; कुंजी न होने पर Claude Code या Codex, अगर इंस्टॉल हो और साइन इन हो।
settings-via-key = API कुंजी
settings-via-detecting = खोज रहा है…
settings-via-missing = इंस्टॉल नहीं है
settings-via-signed-out = साइन इन नहीं है
settings-agent-model = मॉडल
settings-agent-default = एजेंट का डिफ़ॉल्ट
settings-recommended = अनुशंसित
settings-agent-other = दूसरा मॉडल (उपयोग के लिए Enter)
settings-agent-note = आपकी { $agent } सदस्यता और उसकी सीमाओं पर चलता है। Heft इसे सिर्फ़ अपने टूल और वेब खोज देता है: कोई कमांड नहीं, कोई फ़ाइल नहीं, कुछ नहीं हटता।
settings-provider = प्रदाता
settings-provider-custom = OpenAI-संगत
settings-api-base = पता (base URL), सहेजने के लिए Enter
settings-api-base-bad = यह पता इस्तेमाल नहीं हो सकता। इसे https:// से शुरू करें। http:// वाला पता सिर्फ़ इसी कंप्यूटर और आपके स्थानीय नेटवर्क के लिए चलता है।
settings-api-base-missing = पहले सर्वर का पता लिखें, जैसे http://localhost:11434/v1।
settings-api-model = मॉडल, सहेजने के लिए Enter
settings-api-key = { $provider } कुंजी
settings-api-key-store-win = इस Windows उपयोगकर्ता के लिए एन्क्रिप्ट करके रखी गई है (DPAPI); दोबारा दिखाई नहीं जाती और { $provider } के अलावा कहीं नहीं भेजी जाती।
settings-api-key-store-mac = आपकी macOS कीचेन में रखी गई है; दोबारा दिखाई नहीं जाती और { $provider } के अलावा कहीं नहीं भेजी जाती।
settings-api-key-store-other = इस उपयोगकर्ता के लिए Heft के डेटा फ़ोल्डर में रखी गई है; { $provider } के अलावा कहीं नहीं भेजी जाती।
settings-api-key-checking = { $provider } से कुंजी जाँची जा रही है…
settings-api-key-rejected = { $provider } ने यह कुंजी स्वीकार नहीं की। इसे हटाकर सही कुंजी चिपकाएँ।
settings-api-key-offline = कुंजी जाँचने के लिए { $provider } तक पहुँच नहीं हो सकी; कुंजी सहेज ली गई है।
settings-api-key-get = { $provider } कुंजी लें
err-nokey-agents = या Claude Code या Codex इंस्टॉल करके साइन इन करें: सहायक इसे बिना कुंजी के इस्तेमाल करेगा।
settings-via-unsupported = समर्थित नहीं
agent-unsupported = यह { $agent } इंस्टॉलेशन समर्थित नहीं है: Heft इसे सीमित नहीं कर सकता। इसे अपडेट करें या सहायक सेटिंग्स में कोई दूसरा विकल्प चुनें।
settings-models-refresh = सूची ताज़ा करें
settings-models-refreshing = सूची ताज़ा हो रही है…
settings-models-more = और मॉडल: { $n }. नीचे खोजें (चुनने के लिए Enter)
settings-model-use = “{ $name }” इस्तेमाल करें
drive-reading = पढ़ा जा रहा है…
drive-unavailable = अभी उपलब्ध नहीं
opening-folder = { $path } खुल रहा है…
elev-failed = व्यवस्थापक की पहुँच शुरू नहीं हो सकी। फिर कोशिश करें
elev-restart = अपडेट पूरा करने के लिए Heft रीस्टार्ट करें, फिर कोशिश करें
item-gone = यह चीज़ अब डिस्क पर नहीं है। इसे सूची से हटा दिया गया
remove-admin-title = व्यवस्थापक के अधिकार चाहिए
remove-admin-trash = Windows व्यवस्थापक के अधिकार के बिना Heft को इसे हटाने नहीं देता। क्या इसे व्यवस्थापक के रूप में रीसायकल बिन में भेजें?
remove-admin-delete = Windows व्यवस्थापक के अधिकार के बिना Heft को इसे हटाने नहीं देता। क्या इसे व्यवस्थापक के रूप में हमेशा के लिए हटाएँ? इसे वापस नहीं लाया जा सकेगा।
remove-admin-ok = व्यवस्थापक के रूप में हटाएँ
remove-other-disk = हटाया नहीं गया: यह फ़ोल्डर किसी दूसरी डिस्क या सिस्टम फ़ोल्डर तक ले जाता है, और वहाँ का सब कुछ मिट जाता। Heft ने इसकी सामग्री नहीं गिनी
refused-bin-name = Windows इसके नाम, या इसके किसी फ़ोल्डर के नाम की वजह से इसे रीसायकल बिन में नहीं डाल सकता। हटाने के लिए इस पर राइट-क्लिक करें और “हमेशा के लिए हटाएँ” चुनें
refused-shell-name = Windows इसे खोल नहीं सकता: इसका नाम या इसके रास्ते के किसी फ़ोल्डर का नाम बिंदु या खाली जगह पर खत्म होता है, या सिस्टम के लिए आरक्षित है
refused-unclear-name = नाम में ऐसे अक्षर हैं जिन्हें Windows संभाल नहीं सकता, या इसे यहाँ की किसी दूसरी चीज़ से अलग नहीं पहचाना जा सकता। कुछ नहीं बदला गया
refused-mount = इस फ़ोल्डर के अंदर दूसरी डिस्क जुड़ी है: { $path }। पहले उसे निकालें, वरना उस पर मौजूद सब कुछ हट जाएगा
refused-mac-trash = त्रुटि: { $error } अगर macOS Heft को यह चीज़ हटाने नहीं देता, तो इसे Finder में ट्रैश में भेजें
err-setup-title = सहायक शुरू नहीं हो सकता
err-setup-settings = सेटिंग खोलें
agent-missing = { $agent } इस कंप्यूटर पर नहीं मिला। उसे इंस्टॉल करके साइन इन करें, फिर कोशिश करें, या सेटिंग में कोई दूसरा विकल्प चुनें।
agent-signed-out = { $agent } में साइन इन नहीं है। { $agent } को एक बार खोलकर साइन इन करें, फिर कोशिश करें, या सेटिंग में कोई दूसरा विकल्प चुनें।
snapshot-lost = फ़ोल्डर उपलब्ध नहीं है
snapshot-lost-tip = फ़ोल्डर पढ़ा नहीं जा सका: हो सकता है उसकी डिस्क निकाल दी गई हो। उसे जोड़ें और F5 दबाएँ; तब तक पिछला स्कैन दिखाया जा रहा है।
remove-size-folder = { $n ->
    [one] डिस्क पर { $size }, { $n } फ़ाइल
   *[other] डिस्क पर { $size }, { $n } फ़ाइलें
}
remove-warn-system = सिस्टम और आपके प्रोग्रामों को इस फ़ोल्डर की ज़रूरत है। इसके बिना वे काम करना बंद कर सकते हैं।
remove-warn-system-file = इस फ़ाइल को सिस्टम खुद सँभालता है। इसे हाथ से न हटाएँ।
remove-warn-git = यहाँ किसी प्रोजेक्ट का इतिहास रखा है। जो काम कहीं और अपलोड नहीं हुआ, वह मिट जाएगा।
remove-warn-browser = यहाँ किसी ब्राउज़र के बुकमार्क, पासवर्ड, इतिहास और लॉगिन रखे हैं।
remove-warn-installer = इंस्टॉल किए गए प्रोग्रामों को ठीक करने, अपडेट करने और हटाने के लिए इसकी ज़रूरत है।
remove-warn-keep = Heft सलाह देता है कि यह फ़ोल्डर रहने दें: किसी चीज़ को अब भी इसकी ज़रूरत है।
remove-binned = { $size } रीसायकल बिन में भेजा गया। बिन खाली करने पर जगह खाली होगी।
remove-binned-mac = { $size } ट्रैश में भेजा गया। ट्रैश खाली करने पर जगह खाली होगी।
remove-bin-open = रीसायकल बिन खोलें
remove-bin-open-mac = ट्रैश खोलें
remove-bin-refuse = यह पहले से रीसायकल बिन में है। जगह खाली करने के लिए बिन खाली करें।
remove-bin-refuse-mac = यह पहले से ट्रैश में है। जगह खाली करने के लिए ट्रैश खाली करें।
ai-bin-hint = यह जगह खाली करने के लिए रीसायकल बिन खाली करें।
ai-bin-hint-mac = यह जगह खाली करने के लिए ट्रैश खाली करें।
remove-failed = हटाया नहीं गया: { $total } में से { $n }
remove-partial = इसकी कुछ फ़ाइलें शायद पहले ही हट चुकी हैं ({ $error })। जो बचा है उसे देखने के लिए दोबारा स्कैन करें।
remove-at-least = कम से कम { $size }
remove-uncounted-warning = Heft ने इसके अंदर का सब कुछ नहीं गिना: जितना दिख रहा है, उससे ज़्यादा हटेगा।
refused-protected = यह पूरी ड्राइव है, या इसमें Windows, इंस्टॉल किए गए प्रोग्राम या उपयोगकर्ता प्रोफ़ाइलें हैं। Heft इसे व्यवस्थापक के रूप में नहीं हटाता। कुछ भी नहीं बदला गया
remove-admin-needed = जिन आइटम को हटाने के लिए व्यवस्थापक के अधिकार चाहिए: { $n }
remove-admin-continue = जारी रखें…
remove-failed-internal = आंतरिक त्रुटि
ai-removing = { $total } में से { $n } हटाया जा रहा है…
close-removing = { $n ->
    [one] अभी { $n } आइटम हटाया जा रहा है। पूरा होने पर Heft बंद हो जाएगा। तुरंत बंद करने के लिए दोबारा बंद करें।
   *[other] अभी { $n } आइटम हटाए जा रहे हैं। पूरा होने पर Heft बंद हो जाएगा। तुरंत बंद करने के लिए दोबारा बंद करें।
}
restart-removing = { $n ->
    [one] अभी { $n } आइटम हटाया जा रहा है। पूरा होने पर Heft रीस्टार्ट होगा।
   *[other] अभी { $n } आइटम हटाए जा रहे हैं। पूरा होने पर Heft रीस्टार्ट होगा।
}
