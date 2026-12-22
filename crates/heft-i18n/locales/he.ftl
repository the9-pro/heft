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
unit-auto = אוטומטי
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{"  "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }.{ $m }.{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{"  "}שנ׳
# How long ago something happened.
ago-now = הרגע
ago-min = לפני { $n } דק׳
ago-hours = לפני { $n } שע׳
ago-days = { $n ->
    [one] לפני יום
    [two] לפני יומיים
   *[other] לפני { $n } ימים
}

## Common words

# Button in confirmation dialogs.
cancel = ביטול
# Tooltip of an × button that closes a panel.
close = סגירה
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = הצגה בסייר הקבצים
reveal-finder = הצגה ב-Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = כוננים
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = בחירת תיקייה…
toolbar-scan-parent = סריקת תיקיית האב
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = עצירה
toolbar-rescan = סריקה חוזרת
toolbar-show-files = הצגת קבצים בעץ
toolbar-treemap = מפה
toolbar-findings-only = הצגת הממצאים של העוזר בלבד
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = מנהל
toolbar-admin-waiting = ממתין לאישור…
toolbar-admin-tip = קריאת תיקיות מוגנות בלי הפעלה מחדש
search-placeholder = חיפוש שמות

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = גודל
# Space the files really take on the disk (clusters), not their length.
mode-allocated = בדיסק
mode-files = קבצים

# Tabs above the table.
tab-tree = עץ
tab-top-files = קבצים גדולים
tab-extensions = סיומות

## Table columns (narrow: about 12 characters)

col-name = שם
col-size = גודל
col-allocated = בדיסק
col-files = קבצים
col-folders = תיקיות
# Share of the parent folder, drawn as a bar.
col-percent = חלק מהתיקייה
col-percent-tip-size = החלק מהתיקייה שבה הפריט נמצא, לפי גודל
col-percent-tip-allocated = החלק מהתיקייה שבה הפריט נמצא, לפי המקום שהוא תופס בדיסק
col-percent-tip-files = החלק מהתיקייה שבה הפריט נמצא, לפי מספר הקבצים
col-modified = תאריך שינוי
col-path = נתיב
col-extension = סיומת

table-scanning = סורק…
table-unreadable = לא ניתן לקרוא את התיקייה הזו
table-unreadable-hint = אפשר לנסות שוב כמנהל
table-unreadable-hint-mac = יש לאפשר גישה מלאה לדיסק בהגדרות המערכת › פרטיות ואבטחה, ואז לסרוק שוב
table-no-match = אין תוצאות התואמות לחיפוש
table-empty = התיקייה ריקה
table-missing = התיקייה לא נמצאה
table-missing-hint = ייתכן שהיא הועברה או נמחקה, או שהדיסק שלה לא מחובר
table-no-findings = העוזר לא סימן כאן דבר
# Next to a row while it is being moved to the trash or deleted.
table-deleting = מוחק…
table-shared-file = הקובץ הזה מופיע בכמה מקומות בדיסק, אך נשמר פעם אחת בלבד. גודלו נספר רק באחד מהם.
panel-after-scan = זמין בתום הסריקה
panel-empty = אין כאן מה להציג

## File types (legend of the map, the Extensions tab)

type-video = וידאו
type-audio = שמע
type-images = תמונות
type-archives = ארכיונים
type-documents = מסמכים
type-code = קוד וטקסט
type-programs = תוכנות
type-data = מסדי נתונים ודיסקים
type-models = מודלי בינה מלאכותית
type-system = מערכת
type-other = אחר

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = הדגשה
map-folder = תיקייה
# A block that joins many small files and folders.
map-small-items = פריטים קטנים
map-items = { $n ->
    [one] פריט אחד
    [two] { $n } פריטים
   *[other] { $n } פריטים
}
# $share is a percentage like "12.5 %".
map-share = { $share } מהמפה

## Status bar

status-scanning = סורק
status-stopped = נעצר
status-done = הושלם
# Short labels before numbers: "Files 682,904".
status-files = קבצים
status-folders = תיקיות
status-size = גודל
status-allocated = בדיסק
status-system-volumes = מערכת macOS עצמה משתמשת ב-{ $size } נוספים לקובצי ההפעלה ולזיכרון. גם המקום שתופסות תמונות מצב מקומיות אינו נספר.
status-time = זמן
# Scan speed.
status-rate = { $n } קבצים בשנייה
elev-waiting = ממתין לאישור מנהל המערכת…
elev-queued = תיקיות מוגנות ייקראו בתום הסריקה
elev-reading = קורא תיקיות מוגנות…
elev-done = התיקיות המוגנות נקראו
elev-partial = חלק מהתיקיות עדיין מוגנות
elev-declined = הגישה כמנהל נדחתה
# Folders the scan was not allowed to read.
denied-count = { $n } ללא גישה
denied-hint-mac = יש לאפשר גישה מלאה לדיסק בהגדרות המערכת › פרטיות ואבטחה, ואז ללחוץ כאן כדי לקרוא שוב את התיקיות האלה
denied-hint-reread = יש ללחוץ כדי לקרוא שוב את התיקיות האלה
denied-hint-admin = יש ללחוץ כדי לקרוא אותן כמנהל, בלי הפעלה מחדש
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } פנויים מתוך { $total }

## Start screen

start-title = מה תופס את המקום?
start-subtitle = אפשר לבחור דיסק או תיקייה, או לגרור תיקייה לכאן
start-volumes = דיסקים
start-recent = תיקיות אחרונות

## Context menu of a row

menu-open = פתיחה
menu-copy-path = העתקת נתיב
menu-scan-folder = סריקת התיקייה הזו
menu-ask-ai = שאלה לעוזר על התיקייה הזו
menu-trash = העברה לסל המחזור
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = העברה לאשפה
menu-delete = מחיקה לצמיתות

## Removing files

remove-trash-title = להעביר לסל המחזור?
remove-trash-title-mac = להעביר לאשפה?
remove-delete-title = למחוק לצמיתות?
# Dialog buttons.
remove-trash-ok = העברה לסל המחזור
remove-trash-ok-mac = העברה לאשפה
remove-delete-ok = מחיקה
remove-cannot-undo = לא ניתן לבטל פעולה זו.
remove-self-warning = בפריטים האלה נמצאת התוכנה Heft עצמה. לאחר ההסרה היא תפסיק לעבוד.
remove-shared-note = חלק מהקבצים האלה משמשים גם תיקיות אחרות, ולכן ייתכן שיתפנה פחות מקום מגודלם.
remove-last-copy-warning = ככל ש-Heft יכול לראות, לא יישאר עותק של הפריטים המסומנים.
remove-nothing = אין מה להסיר: הנתיבים האלה כבר אינם בסריקה
remove-items = { $n ->
    [one] פריט אחד
    [two] { $n } פריטים
   *[other] { $n } פריטים
}
# A notification; $error is the system's message, usually in English.
op-failed = הפעולה נכשלה: { $error }
internal-error = שגיאה פנימית: { $error }. Heft ממשיך לעבוד; הפרטים ב־{ $log }
crash-closed = התוכנה Heft נסגרה בגלל שגיאה. הפרטים ב-{ $log }
crash-no-start = לא ניתן היה להפעיל את Heft: { $error }. הפרטים ב-{ $log }
crash-folder-left-out = התוכנה Heft נסגרה בגלל שגיאה בזמן הצגת { $folder }, ולכן הופעלה בלי התיקייה הזו. הפרטים ב-{ $log }
mac-menu-about = על אודות Heft
mac-menu-hide = הסתרת Heft
mac-menu-hide-others = הסתרת האחרים
mac-menu-show-all = הצגת הכול
mac-menu-quit = יציאה מ-Heft
mac-menu-edit = עריכה
mac-menu-undo = ביטול
mac-menu-redo = ביצוע חוזר
mac-menu-cut = גזירה
mac-menu-copy = העתקה
mac-menu-paste = הדבקה
mac-menu-select-all = בחירת הכול
mac-menu-window = חלון
mac-menu-minimize = מזעור
mac-menu-close = סגירת החלון

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = תמונת מצב · { $age }
snapshot-updating = מתעדכן…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = מוצג מתוך תמונת המצב מ-{ $when }.
snapshot-refreshing = סריקה חדשה מתבצעת ברקע, והיא תחליף אותה עם סיומה.
snapshot-rescan = אפשר לסרוק מחדש כדי לעדכן.
snapshot-offer = הדיסק השתנה בתיקיות שנותחו. לעדכן את הניתוח?
# Button.
snapshot-offer-update = עדכון

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = בנייה { $build } · אודות ועדכונים
version-new-tip = גרסה חדשה זמינה: { $version }
# Small button in the title bar.
version-restart = גרסה חדשה זמינה: הפעלה מחדש
version-restarting = מופעל מחדש…
version-restart-waiting = התוכנה Heft תופעל מחדש בתום ההסרה…
version-restart-failed = הגרסה החדשה לא הופעלה: { $error }. החלון הזה ממשיך לעבוד. אם בפעם הבאה Heft לא ייפתח, יש להוריד אותו שוב מדף הגרסה.

## About and updates (the window opened by a click on the version)

upd-stable = יציבה
upd-dev-build = גרסת פיתוח
# $kind is upd-stable or upd-dev-build.
upd-current = הגרסה הנוכחית { $version } · { $kind }
upd-checking = בודק עדכונים…
upd-not-checked = טרם נבדק
# $ago is one of the ago-… texts.
upd-last-checked = נבדק לאחרונה { $ago }
upd-check-now = בדיקה עכשיו
upd-up-to-date = התוכנה Heft מעודכנת.
# $error explains why, often in English (network messages).
upd-check-failed = לא ניתן לבדוק עדכונים: { $error }
upd-check-failing = הבדיקה המוצלחת האחרונה של עדכונים: { $ago }. הבדיקה האחרונה נכשלה: { $error }
upd-new-version = גרסה חדשה זמינה: { $version }
# $done and $total are sizes.
upd-downloading = מוריד ובודק את החתימה… { $done } / { $total }
upd-installed = הותקנה גרסה { $version }
upd-replaced = גרסה חדשה יותר כבר מותקנת
upd-restart-hint = יש להפעיל מחדש את Heft כדי להשתמש בגרסה החדשה. אותה תיקייה תיפתח שוב.
upd-restart = הפעלה מחדש
upd-failed = העדכון לא הותקן
upd-release-page = דף הגרסה
# Button: download and install the new version.
upd-install = עדכון
upd-no-install-build = התוכנה הופעלה מתיקיית בנייה: יש להוריד את הגרסה ידנית.
upd-no-install-readonly = אין הרשאת כתיבה לתיקיית התוכנה: יש להוריד את הגרסה ידנית.
upd-no-install-bundle = התוכנה לא הופעלה מתוך Heft.app: יש להוריד את הגרסה ידנית.
upd-no-install = יש להוריד את הגרסה ידנית.
upd-download = הורדה
upd-whats-new = החידושים ב-Heft { $version }
# Small labels above version numbers.
upd-current-label = הגרסה הנוכחית
upd-new-label = גרסה חדשה
upd-no-notes = אין הערות גרסה.
upd-skip = דילוג על גרסה זו
upd-skipped = דולגה: אין נקודה בגרסה של הפרסום הזה
upd-auto = בדיקת עדכונים אוטומטית
upd-build = בנייה { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = מפתח ציבורי שגוי: { $error }
upd-err-signature = חתימה שגויה: { $error }
upd-err-signature-text = חתימה שגויה: אינה טקסט
upd-err-verify = החתימה אינה תואמת: { $error }
upd-err-manifest = תיאור הגרסה שגוי: { $error }
upd-err-manifest-other = תיאור הגרסה חתום עבור קובץ אחר
upd-err-address = כתובת הורדה לא צפויה { $url }
upd-err-file-other = הקובץ חתום כקובץ אחר
upd-err-too-large = הקובץ גדול ממה שמצוין בתיאור הגרסה
upd-err-size = הורדו { $got } בייטים, אך צפויים { $want }
upd-err-checksum = סכום הביקורת SHA-256 אינו תואם
upd-err-no-build = לגרסה זו אין בנייה למחשב הזה
upd-err-move-old = לא ניתן להזיז הצידה את העותק הפועל: { $error }
upd-err-move-new = לא ניתן להציב את הגרסה החדשה: { $error }
upd-err-archive = הארכיון שהורד אינו כולל את Heft.app
# The interface language picker.
lang-label = שפה
# First item of the list: follow the system. $name is that language's own name.
lang-system = מערכת ({ $name })
mcp-connect-title = חיבור לסוכן הבינה המלאכותית שלכם
mcp-connect-hint = מאפשר ל-Claude Code, ל-Codex ולסוכנים אחרים לקרוא את הסריקות של Heft. העתיקו את טקסט ההגדרה והדביקו אותו בסוכן שלכם.
mcp-connect-copy = העתקת טקסט ההגדרה
mcp-connect-copied = הועתק. הדביקו אותו בצ׳אט של הסוכן שלכם, והוא יתחבר ל-Heft בעצמו.

## The assistant: verdicts (how safe removing something is)

verdict-safe = בטוח
verdict-probably-safe = כנראה בטוח
# Needs the person to look before deciding.
verdict-review = כדאי לבדוק
verdict-keep = להשאיר
# Heading of the group of findings shown only to explain them.
ai-group-keep = להשאיר כמות שהם

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = עוזר
ai-chip-error = עוזר · שגיאה
ai-chip-freeable = עוזר · { $size }
ai-offline-tip = העוזר אינו זמין. יש ללחוץ כדי לפתוח את חלונית הממצאים
# Title of the panel with the assistant's findings.
ai-insights = ממצאים
ai-chat = שיחה
ai-thinking = חושב
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] שלב אחד
    [two] { $n } שלבים
   *[other] { $n } שלבים
}
ai-stop = עצירה
ai-can-free = אפשר לפנות
ai-nothing-yet = עדיין לא סומן דבר. העוזר בוחן את הסריקה ומציע מה בטוח להסיר; הוא לעולם לא מוחק דבר בעצמו.
# Main button: the standard analysis.
ai-analyze = ניתוח הדיסק הזה
ai-analyze-via = פועל דרך { $via }. שמות התיקיות והקבצים שהוא קורא נשלחים לשם.
# Under the big number of what can be freed.
ai-safe-and-probably = בטוח וכנראה בטוח
ai-what-takes = מה תופס את המקום
ai-selected = { $n ->
    [one] נבחר פריט אחד
    [two] נבחרו { $n } פריטים
   *[other] נבחרו { $n } פריטים
}
ai-trash-selected = העברה לסל המחזור…
ai-trash-selected-mac = העברה לאשפה…
# Card of one finding.
ai-card-folders = { $n ->
    [one] תיקייה אחת
    [two] { $n } תיקיות
   *[other] { $n } תיקיות
}
ai-card-after = לאחר ההסרה:
ai-card-more = { $n ->
    [one] ועוד אחד קטן יותר
    [two] ועוד { $n } קטנים יותר
   *[other] ועוד { $n } קטנים יותר
}
ai-card-read-more = עוד
ai-card-less = פחות
ai-card-show = הצגה
ai-card-ask = שאלה לעוזר
ai-card-hide = הסתרה
ai-group-hidden = מוסתרות
ai-card-restore = הצגה מחדש
# Status texts.
ai-status-offline = העוזר אינו זמין
ai-status-starting = מפעיל את העוזר
ai-status-nokey = יש להוסיף מפתח DeepSeek API בהגדרות העוזר
ai-status-nokey-api = יש להוסיף מפתח { $provider } בהגדרות העוזר
ai-waiting = יתחיל ברגע שהעוזר יהיה מוכן
ai-status-failed = התשובה נכשלה

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = מה אפשר למחוק?
ask-space = מה תופס הכי הרבה מקום?
ask-what-folder = מה התיקייה הזו?
ask-folder = מה התיקייה הזו, והאם אפשר להסיר ממנה משהו?
# $title is the name of a finding.
ask-group = ספר לי עוד על הקבוצה “{ $title }”: מה יש בה ומה יקרה אם אסיר אותה?

## The assistant: chat

chat-placeholder = שאלה לעוזר…
chat-placeholder-queue = אפשר להקליד: ההודעה תישלח אחרי התשובה…
chat-untitled = שיחה ללא שם
chat-new = שיחה חדשה
chat-settings = הגדרות העוזר
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = הגדרות העוזר · זיכרון { $pct }%
chat-jump-latest = מעבר להודעה האחרונה
chat-opening = פותח את השיחה…
chat-intro-title = איך אפשר לעזור?
chat-intro-body = העוזר רואה את הסריקה הזו: גדלי תיקיות, סוגי קבצים וגילם. הוא רק ממליץ; המחיקה תמיד בלחיצה שלך.
chat-queue-held = ממתינה ולא נשלחה: התשובה נעצרה
chat-queue-unsent = ממתינה בתור, עדיין לא נשלחה
chat-queue-waiting = ממתינה: תישלח אחרי התשובה
chat-send = שליחה
# Small button: put the queued message into the running answer.
chat-queue-now = עכשיו
chat-queue-now-tip = הוספה לתשובה הנוכחית
chat-send-tip = שליחה (Enter); Shift+Enter: שורה חדשה
chat-copied = הועתק
chat-stopped = נעצר
chat-compacting = מקצר את זיכרון השיחה…
chat-compacted = זיכרון השיחה קוצר
chat-compact-failed = לא ניתן לקצר את זיכרון השיחה
chat-not-saved = עדיין לא נשמרה ({ $error }). התוכנה Heft ממשיכה לנסות. אם תיסגר עכשיו, ייתכן שהשיחה הזו או מפתח חדש יאבדו.
chat-open-failed = לא ניתן היה לפתוח את השיחה הזו: { $error }
chat-open-elsewhere = השיחה הזו פתוחה בחלון אחר של Heft. יש להמשיך אותה שם.
chat-changed-elsewhere = השיחה הזו נמשכה בחלון אחר של Heft. כדי לפתוח אותה כאן יש להפעיל את Heft מחדש.
# Labels in the developer details of a tool call.
chat-tool = כלי
chat-request = בקשה
chat-result = תוצאה
chat-no-result = (אין תוצאה)
chat-running = פועל…
# Error cards in the chat.
err-nokey-title = העוזר צריך מפתח DeepSeek
err-nokey-body = יש להדביק את המפתח בהגדרות העוזר; הוא נשמר מוצפן עבור משתמש זה.
err-nokey-action = הוספת מפתח
err-network-title = אין חיבור ל-DeepSeek
err-network-body = הבקשה לא עברה. יש לבדוק את החיבור ולנסות שוב.
err-other-title = משהו השתבש
err-other-body = העוזר לא הצליח להשלים את התשובה.
err-retry = ניסיון חוזר
err-details = פרטים למפתחים
err-hide-details = הסתרת הפרטים
err-provider-any = שירות הבינה המלאכותית
err-nokey-title-api = העוזר צריך מפתח { $provider }
err-key-refused-title = המפתח לא התקבל ב-{ $provider }
err-key-refused-body = יש להדביק את המפתח הנכון בהגדרות העוזר.
err-balance-title = אין יתרה בחשבון ב-{ $provider }
err-balance-body = יש להטעין את החשבון באתר השירות ולנסות שוב.
err-balance-action = טעינת יתרה
err-limit-title = { $who } לא יכול להשיב כרגע
err-limit-body = המכסה נוצלה או שהשירות עמוס. יש להמתין מעט ולנסות שוב.
err-network-title-api = אין חיבור ל-{ $provider }
err-signin-title = יש להתחבר מחדש ל-{ $agent }
err-signin-body = יש לפתוח את { $agent }, להתחבר ולנסות שוב.
err-agent-title = { $agent } לא הצליח להשיב

## The assistant: list of chats and settings

chats-title = שיחות
chats-removed = השיחה הוסרה מהרשימה
chats-undo = ביטול
chats-empty = אין שיחות עדיין
chats-busy = שיחות אחרות ייפתחו בתום התשובה
settings-key = מפתח DeepSeek
settings-key-store-win = נשמר מוצפן עבור משתמש Windows זה (DPAPI); לא יוצג שוב ולא יישלח לשום מקום מלבד DeepSeek.
settings-key-store-mac = נשמר בשרשרת המפתחות של macOS; לא יוצג שוב ולא יישלח לשום מקום מלבד DeepSeek.
settings-key-store-other = נשמר בתיקיית הנתונים של Heft עבור משתמש זה; לא יישלח לשום מקום מלבד DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = המפתח נשמר
settings-key-remove = הסרת המפתח
settings-key-save = שמירה
settings-starting = העוזר מופעל…
settings-key-checking = בודק את המפתח מול DeepSeek…
settings-key-ok = המפתח תקין.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = המפתח תקין. יתרה: { $balance }
settings-key-rejected = המפתח לא התקבל ב-DeepSeek. יש להסיר אותו ולהדביק מפתח נכון.
settings-key-offline = לא ניתן להגיע ל-DeepSeek כדי לבדוק את המפתח; הוא נשמר.
settings-key-no-balance = המפתח תקין, אך אין יתרה בחשבון ({ $balance }). יש להטעין אותו, אחרת השאלות ייכשלו.
settings-key-not-stored = לא ניתן היה לשמור את המפתח: { $error }
settings-key-unreadable = לא ניתן היה לקרוא את המפתח ששמרתם קודם. יש להדביק אותו שוב.
settings-key-change-lost = השינוי האחרון במפתח ה-API לא נשמר ({ $error }) ויאבד עם סגירת Heft. יש לפתוח את הגדרות העוזר, להסיר את המפתח ולהזין אותו שוב. אם macOS מבקשת גישה לצרור המפתחות, יש לאשר.
settings-key-none = פועל בלי מפתח
settings-key-optional = יש להשאיר ריק אם השרת לא צריך מפתח.
settings-engine-failed = החלק הזה של העוזר לא הופעל, ולכן אי אפשר להשתמש במפתח כרגע. כדי לנסות שוב יש להפעיל את Heft מחדש. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = קבלת מפתח ב-platform.deepseek.com
settings-model = מודל
# How long the model thinks before answering.
settings-reasoning = הנמקה
effort-default = ברירת מחדל
effort-off = כבויה
effort-low = נמוכה
effort-high = גבוהה
effort-max = מרבית
settings-actions = פעולות
settings-details = הצגת פרטים תמיד (בקשות ותוצאות)
settings-memory = זיכרון
# $pct is a whole number of percent.
settings-memory-used = השיחה הזו משתמשת ב-{ $pct }%
settings-memory-hint = כשהזיכרון מתמלא, העוזר מקצר את השיחה בעצמו.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = בוחן את הדיסק כולו
act-overview-done = בחן את הדיסק כולו
act-list-run = בודק מה יש ב-{ $path }
act-list-done = בדק מה יש ב-{ $path }
act-describe-run = לומד את { $path }
act-describe-done = למד את { $path }
act-find-run = מחפש { $what }
act-find-done = חיפש { $what }
act-find-files-run = מחפש קבצים
act-find-files-done = חיפש קבצים
act-detect-run = בודק מטמונים, תוצרי בנייה וקבצים זמניים
act-detect-done = בדק מטמונים, תוצרי בנייה וקבצים זמניים
act-query-run = מחשב על בסיס הסריקה
act-query-done = חישב על בסיס הסריקה
act-look-run = בוחן את המפה של { $path }
act-look-done = בחן את המפה של { $path }
act-look-disk-run = בוחן את מפת הדיסק
act-look-disk-done = בחן את מפת הדיסק
act-image-run = בוחן את התמונה
act-image-done = בחן את התמונה
act-apps-run = בודק תוכנות מותקנות
act-apps-done = בדק תוכנות מותקנות
act-web-search-run = מחפש ברשת: “{ $query }”
act-web-search-done = חיפש ברשת: “{ $query }”
act-web-read-run = קורא את { $host }
act-web-read-done = קרא את { $host }
act-flag-run = מסמן: { $title }
act-flag-done = סימן: { $title }
act-unflag-run = מסיר סימון: { $title }
act-unflag-done = הסיר סימון: { $title }
act-highlight-run = מדגיש את { $path }
act-highlight-done = הדגיש את { $path }
act-summary-run = כותב סיכום
act-summary-done = כתב סיכום
act-tip-run = כותב טיפ
act-tip-done = השאיר טיפ
act-clear-run = מנקה את הסימונים שלי
act-clear-done = ניקה את הסימונים שלי
act-skill-run = פותח את מדריך ניתוח הדיסק
act-skill-done = פתח את מדריך ניתוח הדיסק
act-read-run = קורא קובץ
act-read-done = קרא קובץ
# $name is a tool's technical name.
act-other-run = עובד…
act-other-done = הופעל הכלי { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = נכשל: { $action }
act-thinking-run = חושב…
act-thinking-done = חשב על זה
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] פעולה אחת
    [two] { $n } פעולות
   *[other] { $n } פעולות
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = תוצרי בנייה
detect-build-consequence = ייבנו מחדש בבנייה הבאה של הפרויקט; הבנייה הראשונה איטית יותר
detect-deps-title = תלויות של פרויקטים (node_modules, venv)
detect-deps-consequence = אפשר לשחזר באמצעות npm install או pip install בפרויקט
detect-pkg-cache-title = מטמוני מנהלי חבילות
detect-pkg-cache-consequence = החבילות יורדו שוב לפי הצורך
detect-app-cache-title = מטמוני דפדפנים ותוכנות
detect-app-cache-consequence = התוכנות יוצרות אותם מחדש; יש לסגור קודם את התוכנה
detect-temp-title = קבצים זמניים
detect-temp-consequence = שום דבר; קבצים שבשימוש מדולגים
detect-logs-title = קבצי יומן
detect-logs-consequence = נחוצים רק לאיתור תקלות
detect-dumps-title = קבצי זיכרון של קריסות
detect-dumps-consequence = נחוצים רק למפתחים שמנתחים קריסות ישנות
detect-old-downloads-title = קבצי התקנה ותמונות דיסק ישנים בהורדות
detect-old-downloads-consequence = אפשר להוריד שוב אם יהיה צורך להתקין מחדש
detect-big-old-title = קבצים גדולים שלא נגעו בהם יותר משנה
detect-big-old-consequence = תלוי בקובץ: יש לבדוק כל אחד
detect-extra-copies-title = קבצים גדולים שנראים כעותקים מיותרים
detect-extra-copies-consequence = עותק אחד מכל קובץ יישאר; הושוו רק שמות וגדלים, ולכן יש לפתוח את הקובץ לפני ההסרה
detect-last-copies-consequence = לחלק מהקבצים האלה Heft לא מצא עותק שיישאר; הושוו רק שמות וגדלים, ולכן יש לוודא שיש לכם עותק נוסף לפני ההסרה
detect-old-archives-title = ארכיונים ישנים בהורדות
detect-old-archives-consequence = ייתכן שזה העותק היחיד של תמונות, גיבויים או עבודה: כדאי להציץ פנימה קודם
detect-win-update-title = עדכוני Windows שהורדו
detect-win-update-consequence = Windows תוריד שוב את העדכונים שהיא עדיין צריכה
detect-recycle-title = סל המחזור
detect-recycle-title-mac = האשפה
detect-recycle-consequence = אי אפשר יהיה לשחזר את הקבצים שנמחקו
detect-system-files-title = קבצי שינה עמוקה וקבצי החלפה
detect-system-files-consequence = מנוהלים על ידי המערכת; אפשר להקטין אותם בהגדרות המערכת, אך לא למחוק
detect-models-title = משקולות של מודלי בינה מלאכותית
detect-models-consequence = יהיה צורך להוריד את המודלים שוב (לעיתים עשרות GB)
detect-vm-title = מכונות וירטואליות ודיסקים של Docker
detect-vm-consequence = כל מה שבתוך המכונה הווירטואלית או המכולה יאבד
detect-games-title = ספריות משחקים
detect-games-consequence = יהיה צורך להוריד את המשחקים שוב; יש להסיר אותם דרך תוכנת המשחקים
detect-old-system-title = התקנת Windows קודמת
detect-old-system-consequence = לא יהיה אפשר לחזור ל-Windows הקודם; יש להסיר זאת דרך ניקוי הדיסק
detect-backups-title = גיבויים של מכשירים
detect-backups-consequence = הגיבוי יאבד; כדאי להשאיר את החדש ביותר
detect-other-title = אחר

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = תוצרי בנייה של Rust
demo-rust-reason = קבצים מהודרים של פרויקטי Rust (תיקיות target לצד Cargo.toml). Cargo כותב אותם בכל בנייה ויכול תמיד ליצור אותם מחדש; מטמוני הבנייה המצטברת גדלים ללא גבול במשך חודשים.
demo-rust-consequence = ייבנו מחדש ב-cargo build הבא, שיארך זמן רב יותר פעם אחת
demo-tools-title = מטמוני כלים
demo-tools-reason = מטמונים של Python, של מריצי בדיקות ושל כלי אריזה לאתרים. כל כלי ממלא אותם שוב בהרצה הבאה שלו.
demo-tools-consequence = ההרצה הראשונה של כל כלי תהיה איטית במעט
demo-node-title = תלויות של Node.js
demo-node-reason = חבילות npm מותקנות של פרויקטי JavaScript. הפקודה npm install משחזרת אותן מ-package-lock.json, אבל ייתכן שפרויקט ישן כבר לא יותקן כראוי.
demo-node-consequence = יש להריץ npm install בפרויקט לפני שחוזרים לעבוד בו
demo-venv-title = סביבות וירטואליות של Python
demo-venv-reason = התקנות Python נפרדות עם החבילות של פרויקט. הן נוצרות מחדש מ-requirements או מ-pyproject, במחיר הורדה.
demo-venv-consequence = יצירה מחדש באמצעות uv sync או pip install -r requirements.txt
demo-dist-title = תוצרי בנייה ופרסום
demo-dist-reason = תיקיות שבדרך כלל מכילות קבצים שנוצרו אוטומטית, אך לפעמים מכילות את העותק היחיד של בנייה לפרסום. כדאי להציץ פנימה לפני ההסרה.
demo-dist-consequence = ייבנו מחדש בבנייה של הפרויקט, אם הוא עדיין נבנה
demo-git-title = היסטוריית Git
demo-git-reason = ההיסטוריה המלאה של כל מאגר. הסרתה תאבד כל קומיט שלא נדחף לשום מקום.
# $name is a folder name, $share a percentage.
demo-summary-share = התיקייה { $name }: { $share } מהתיקייה הזו
demo-summary-build = { $n ->
    [one] תוצרי בנייה ותלויות של פרויקט אחד, פזורים בתיקיות רבות
    [two] תוצרי בנייה ותלויות של { $n } פרויקטים, פזורים בתיקיות רבות
   *[other] תוצרי בנייה ותלויות של { $n } פרויקטים, פזורים בתיקיות רבות
}
demo-largest-label = הקובץ הגדול ביותר
demo-largest-note = הקובץ הבודד הגדול ביותר בסריקה הזו.
# $title is a finding's name, $size a size.
demo-tip-first = הקבוצה { $title }: { $size }. הרצת cargo clean בכל פרויקט תפנה אותו.
demo-tip-sort = כדאי לעבור לתצוגה “בדיסק” כדי לראות מה באמת תופס מקום בדיסק.
demo-status = בודק מטמונים ב-AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = העוזר פועל דרך
settings-via-auto = אוטומטי
settings-via-auto-hint = מפתח ששמור כאן מקבל עדיפות; בלעדיו, Claude Code או Codex אם הם מותקנים ומחוברים.
settings-via-key = מפתח API
settings-via-detecting = מחפש…
settings-via-missing = לא מותקן
settings-via-signed-out = לא מחובר
settings-agent-model = מודל
settings-agent-default = ברירת המחדל של הסוכן
settings-recommended = מומלץ
settings-agent-other = מודל אחר (Enter לשימוש)
settings-agent-note = פועל במסגרת המנוי שלך ל-{ $agent } ומגבלותיו. Heft נותן לו רק כלים משלו וחיפוש באינטרנט: בלי פקודות, בלי קבצים, שום דבר לא נמחק.
settings-provider = ספק
settings-provider-custom = תואם OpenAI
settings-api-base = כתובת (base URL), Enter לשמירה
settings-api-base-bad = אי אפשר להשתמש בכתובת הזו. היא צריכה להתחיל ב-https://. כתובת עם http:// פועלת רק עבור המחשב הזה והרשת המקומית שלכם.
settings-api-base-missing = קודם יש להקליד את כתובת השרת, למשל http://localhost:11434/v1.
settings-api-model = מודל, Enter לשמירה
settings-api-key = מפתח { $provider }
settings-api-key-store-win = נשמר מוצפן עבור משתמש Windows זה (DPAPI); לא יוצג שוב ולא יישלח לשום מקום מלבד { $provider }.
settings-api-key-store-mac = נשמר בשרשרת המפתחות של macOS; לא יוצג שוב ולא יישלח לשום מקום מלבד { $provider }.
settings-api-key-store-other = נשמר בתיקיית הנתונים של Heft עבור משתמש זה; לא יישלח לשום מקום מלבד { $provider }.
settings-api-key-checking = בודק את המפתח מול { $provider }…
settings-api-key-rejected = המפתח לא התקבל ב-{ $provider }. יש להסיר אותו ולהדביק מפתח נכון.
settings-api-key-offline = לא ניתן להגיע ל-{ $provider } כדי לבדוק את המפתח; הוא נשמר.
settings-api-key-get = קבלת מפתח { $provider }
err-nokey-agents = או התקינו את Claude Code או Codex והתחברו: העוזר ישתמש בו בלי מפתח.
settings-via-unsupported = לא נתמך
agent-unsupported = ההתקנה הזו של { $agent } אינה נתמכת: Heft לא יכול להגביל אותה. עדכנו אותה או בחרו אפשרות אחרת בהגדרות העוזר.
settings-models-refresh = רענון הרשימה
settings-models-refreshing = מרעננים את הרשימה…
settings-models-more = מודלים נוספים: { $n }. חפשו למטה (Enter לבחירה)
settings-model-use = להשתמש ב־„{ $name }”
drive-reading = קורא…
drive-unavailable = לא זמין כרגע
opening-folder = פותח את { $path }…
elev-failed = הגישה כמנהל לא הופעלה. יש לנסות שוב
elev-restart = יש להפעיל את Heft מחדש כדי לסיים את העדכון, ואז לנסות שוב
item-gone = הפריט הזה כבר לא נמצא בדיסק. הוא הוסר מהרשימה
remove-admin-title = נדרשות הרשאות מנהל
remove-admin-trash = Windows לא מאפשרת ל-Heft להסיר את זה בלי הרשאות מנהל. להעביר לסל המחזור כמנהל?
remove-admin-delete = Windows לא מאפשרת ל-Heft להסיר את זה בלי הרשאות מנהל. למחוק לצמיתות כמנהל? לא ניתן לבטל פעולה זו.
remove-admin-ok = הסרה כמנהל
remove-other-disk = לא הוסר: התיקייה הזו מובילה לדיסק אחר או לתיקיית מערכת, וכל מה שנמצא שם היה נמחק. Heft לא ספר את תוכנה
refused-bin-name = Windows לא יכולה להעביר את זה לסל המחזור בגלל השם שלו או שם של אחת התיקיות שהוא נמצא בהן. כדי להסיר, יש ללחוץ עליו לחיצה ימנית ולבחור «מחיקה לצמיתות»
refused-shell-name = Windows לא יכולה לפתוח את זה: השם שלו או שם של אחת התיקיות שהוא נמצא בהן מסתיים בנקודה או ברווח, או שמור למערכת
refused-unclear-name = השם מכיל תווים ש-Windows לא יכולה לטפל בהם, או שאי אפשר להבדיל בינו לבין פריט אחר כאן. דבר לא שונה
refused-mount = דיסק אחר מחובר בתוך התיקייה הזו: { $path }. יש לנתק אותו קודם, אחרת כל מה שנמצא בו יימחק
refused-mac-trash = השגיאה: { $error } אם macOS לא מאפשרת ל-Heft להסיר את הפריט הזה, יש להעביר אותו לאשפה דרך Finder
err-setup-title = העוזר לא יכול להתחיל
err-setup-settings = פתיחת ההגדרות
agent-missing = { $agent } לא נמצא במחשב הזה. יש להתקין אותו ולהתחבר, ואז לנסות שוב, או לבחור אפשרות אחרת בהגדרות.
agent-signed-out = לא מחוברים ל-{ $agent }. יש לפתוח את { $agent } פעם אחת ולהתחבר, ואז לנסות שוב, או לבחור אפשרות אחרת בהגדרות.
snapshot-lost = התיקייה אינה זמינה
snapshot-lost-tip = לא ניתן היה לקרוא את התיקייה: ייתכן שהדיסק שלה מנותק. יש לחבר אותו וללחוץ על F5; בינתיים מוצגת הסריקה האחרונה.
remove-size-folder = { $n ->
    [one] { $size } בדיסק, קובץ אחד
    [two] { $size } בדיסק, { $n } קבצים
   *[other] { $size } בדיסק, { $n } קבצים
}
remove-warn-system = המערכת והתוכנות שלכם זקוקות לתיקייה הזו. בלעדיה הן עלולות להפסיק לעבוד.
remove-warn-system-file = המערכת עצמה מנהלת את הקובץ הזה. אין למחוק אותו ידנית.
remove-warn-git = כאן נשמרת ההיסטוריה של פרויקט. עבודה שלא הועלתה למקום אחר תאבד.
remove-warn-browser = כאן נשמרים הסימניות, הסיסמאות, ההיסטוריה וההתחברויות של דפדפן.
remove-warn-installer = תוכנות מותקנות זקוקות לזה כדי להתקן, לעדכן ולהסיר אותן.
remove-warn-keep = התוכנה Heft ממליצה להשאיר את התיקייה הזו: משהו עדיין זקוק לה.
remove-binned = { $size } הועברו לסל המחזור. המקום יתפנה כשסל המחזור ירוקן.
remove-binned-mac = { $size } הועברו לאשפה. המקום יתפנה כשהאשפה תרוקן.
remove-bin-open = פתיחת סל המחזור
remove-bin-open-mac = פתיחת האשפה
remove-bin-refuse = זה כבר בסל המחזור. יש לרוקן את סל המחזור כדי לפנות מקום.
remove-bin-refuse-mac = זה כבר באשפה. יש לרוקן את האשפה כדי לפנות מקום.
ai-bin-hint = יש לרוקן את סל המחזור כדי לפנות את המקום הזה.
ai-bin-hint-mac = יש לרוקן את האשפה כדי לפנות את המקום הזה.
remove-failed = לא הוסרו: { $n } מתוך { $total }
remove-partial = ייתכן שחלק מהקבצים שבתוכה כבר נמחקו ({ $error }). יש לסרוק שוב כדי לראות מה נשאר.
remove-at-least = לפחות { $size }
remove-uncounted-warning = Heft לא ספר את כל מה שיש כאן: יוסר יותר ממה שמוצג.
refused-protected = זה כונן שלם, או תיקייה שנמצאים בה Windows, התוכנות המותקנות או פרופילי המשתמשים. Heft לא מסיר דבר כזה כמנהל. שום דבר לא השתנה
remove-admin-needed = פריטים שהסרתם דורשת הרשאות מנהל: { $n }
remove-admin-continue = המשך…
remove-failed-internal = שגיאה פנימית
ai-removing = מסיר { $n } מתוך { $total }…
close-removing = { $n ->
    [one] פריט אחד עדיין בהסרה. התוכנה Heft תיסגר כשתסיים. יש לסגור שוב כדי לסגור מיד.
    [two] { $n } פריטים עדיין בהסרה. התוכנה Heft תיסגר כשתסיים. יש לסגור שוב כדי לסגור מיד.
   *[other] { $n } פריטים עדיין בהסרה. התוכנה Heft תיסגר כשתסיים. יש לסגור שוב כדי לסגור מיד.
}
restart-removing = { $n ->
    [one] פריט אחד עדיין בהסרה. התוכנה Heft תופעל מחדש כשתסיים.
    [two] { $n } פריטים עדיין בהסרה. התוכנה Heft תופעל מחדש כשתסיים.
   *[other] { $n } פריטים עדיין בהסרה. התוכנה Heft תופעל מחדש כשתסיים.
}
