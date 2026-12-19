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
unit-auto = อัตโนมัติ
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
seconds = { $s }{" "}วิ
# How long ago something happened.
ago-now = เมื่อสักครู่
ago-min = { $n } นาทีที่แล้ว
ago-hours = { $n } ชม.ที่แล้ว
ago-days = { $n } วันที่แล้ว

## Common words

# Button in confirmation dialogs.
cancel = ยกเลิก
# Tooltip of an × button that closes a panel.
close = ปิด
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = แสดงใน File Explorer
reveal-finder = แสดงใน Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = ไดรฟ์
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = เลือกโฟลเดอร์…
toolbar-scan-parent = สแกนโฟลเดอร์ระดับบน
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = หยุด
toolbar-rescan = สแกนใหม่
toolbar-show-files = แสดงไฟล์ในโครงสร้างโฟลเดอร์
toolbar-treemap = แผนที่
toolbar-findings-only = แสดงเฉพาะสิ่งที่ผู้ช่วยพบ
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = ผู้ดูแลระบบ
toolbar-admin-waiting = รอการอนุมัติ…
toolbar-admin-tip = อ่านโฟลเดอร์ที่มีการป้องกันโดยไม่ต้องรีสตาร์ท
search-placeholder = ค้นหาชื่อ

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = ขนาด
# Space the files really take on the disk (clusters), not their length.
mode-allocated = บนดิสก์
mode-files = ไฟล์
mode-percent = เปอร์เซ็นต์

# Tabs above the table.
tab-tree = โครงสร้าง
tab-top-files = ไฟล์ใหญ่สุด
tab-extensions = นามสกุล

## Table columns (narrow: about 12 characters)

col-name = ชื่อ
col-size = ขนาด
col-allocated = บนดิสก์
col-files = ไฟล์
col-folders = โฟลเดอร์
# Share of the parent folder, drawn as a bar.
col-percent = สัดส่วน
col-modified = แก้ไขเมื่อ
col-path = พาธ
col-extension = นามสกุล

table-scanning = กำลังสแกน…
table-unreadable = อ่านโฟลเดอร์นี้ไม่ได้
table-unreadable-hint = ลองอีกครั้งในฐานะผู้ดูแลระบบ
table-no-match = ไม่พบรายการที่ตรงกับคำค้นหา
table-empty = โฟลเดอร์นี้ว่างเปล่า
# Next to a row while it is being moved to the trash or deleted.
table-deleting = กำลังลบ…
panel-after-scan = ใช้ได้เมื่อสแกนเสร็จ
panel-empty = ไม่มีอะไรให้แสดงที่นี่

## File types (legend of the map, the Extensions tab)

type-video = วิดีโอ
type-audio = เสียง
type-images = รูปภาพ
type-archives = ไฟล์บีบอัด
type-documents = เอกสาร
type-code = โค้ดและข้อความ
type-programs = โปรแกรม
type-data = ฐานข้อมูลและดิสก์
type-models = โมเดล AI
type-system = ระบบ
type-other = อื่นๆ

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = เน้น
map-folder = โฟลเดอร์
# A block that joins many small files and folders.
map-small-items = รายการเล็กๆ
map-items = { $n } รายการ
# $share is a percentage like "12.5 %".
map-share = { $share } ของแผนที่

## Status bar

status-scanning = กำลังสแกน
status-stopped = หยุดแล้ว
status-done = เสร็จแล้ว
# Short labels before numbers: "Files 682,904".
status-files = ไฟล์
status-folders = โฟลเดอร์
status-size = ขนาด
status-allocated = บนดิสก์
status-time = เวลา
# Scan speed.
status-rate = { $n } ไฟล์/วิ
elev-waiting = รอผู้ดูแลระบบอนุมัติ…
elev-queued = จะอ่านโฟลเดอร์ที่มีการป้องกันเมื่อสแกนเสร็จ
elev-reading = กำลังอ่านโฟลเดอร์ที่มีการป้องกัน…
elev-done = อ่านโฟลเดอร์ที่มีการป้องกันแล้ว
elev-declined = ไม่ได้รับอนุญาตจากผู้ดูแลระบบ
# Folders the scan was not allowed to read.
denied-count = เข้าถึงไม่ได้ { $n } รายการ
denied-hint-mac = อนุญาต "การเข้าถึงดิสก์แบบเต็ม" ใน การตั้งค่าระบบ › ความเป็นส่วนตัวและความปลอดภัย แล้วคลิกเพื่ออ่านโฟลเดอร์เหล่านี้อีกครั้ง
denied-hint-reread = คลิกเพื่ออ่านโฟลเดอร์เหล่านี้อีกครั้ง
denied-hint-admin = คลิกเพื่ออ่านในฐานะผู้ดูแลระบบโดยไม่ต้องรีสตาร์ท
# Free space of a disk: "120 GB free of 1 TB".
free-of = ว่าง { $free } จาก { $total }

## Start screen

start-title = อะไรกินพื้นที่?
start-subtitle = เลือกดิสก์ เลือกโฟลเดอร์ หรือลากโฟลเดอร์มาวางที่นี่
start-volumes = ดิสก์
start-recent = โฟลเดอร์ล่าสุด

## Context menu of a row

menu-open = เปิด
menu-copy-path = คัดลอกพาธ
menu-scan-folder = สแกนโฟลเดอร์นี้
menu-ask-ai = ถามผู้ช่วยเกี่ยวกับโฟลเดอร์นี้
menu-trash = ย้ายไปถังรีไซเคิล
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = ย้ายไปถังขยะ
menu-delete = ลบถาวร

## Removing files

remove-trash-title = ย้ายไปถังรีไซเคิลไหม
remove-trash-title-mac = ย้ายไปถังขยะไหม
remove-delete-title = ลบถาวรไหม
# Dialog buttons.
remove-trash-ok = ย้ายไปถังรีไซเคิล
remove-trash-ok-mac = ย้ายไปถังขยะ
remove-delete-ok = ลบ
remove-cannot-undo = ย้อนกลับไม่ได้
remove-self-warning = รายการนี้มีตัว Heft อยู่ด้วย หลังลบ Heft จะใช้งานไม่ได้
remove-nothing = ไม่มีอะไรให้ลบ: พาธเหล่านี้ไม่อยู่ในผลสแกนแล้ว
remove-items = { $n } รายการ
# A notification; $error is the system's message, usually in English.
op-failed = ไม่สำเร็จ: { $error }
internal-error = ข้อผิดพลาดภายใน: { $error } Heft ยังทำงานต่อได้ ดูรายละเอียดใน { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = สแนปช็อต · { $age }
snapshot-updating = กำลังอัปเดต…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = แสดงจากสแนปช็อตเมื่อ { $when }
snapshot-refreshing = กำลังสแกนใหม่เบื้องหลัง และจะแทนที่ข้อมูลนี้เมื่อเสร็จ
snapshot-rescan = สแกนใหม่เพื่ออัปเดตข้อมูล
snapshot-offer = ดิสก์มีการเปลี่ยนแปลงในโฟลเดอร์ที่วิเคราะห์ไว้ อัปเดตผลวิเคราะห์ไหม
# Button.
snapshot-offer-update = อัปเดต

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = บิลด์ { $build } · เกี่ยวกับและการอัปเดต
version-new-tip = มีเวอร์ชันใหม่: { $version }
# Small button in the title bar.
version-restart = มีเวอร์ชันใหม่: รีสตาร์ท

## About and updates (the window opened by a click on the version)

upd-stable = เสถียร
upd-dev-build = บิลด์สำหรับพัฒนา
# $kind is upd-stable or upd-dev-build.
upd-current = เวอร์ชันปัจจุบัน { $version } · { $kind }
upd-checking = กำลังตรวจหาการอัปเดต…
upd-not-checked = ยังไม่ได้ตรวจสอบ
# $ago is one of the ago-… texts.
upd-last-checked = ตรวจสอบล่าสุด { $ago }
upd-check-now = ตรวจสอบเดี๋ยวนี้
upd-up-to-date = Heft เป็นเวอร์ชันล่าสุดแล้ว
# $error explains why, often in English (network messages).
upd-check-failed = ตรวจหาการอัปเดตไม่สำเร็จ: { $error }
upd-new-version = มีเวอร์ชันใหม่: { $version }
# $done and $total are sizes.
upd-downloading = กำลังดาวน์โหลดและตรวจสอบลายเซ็น… { $done } / { $total }
upd-installed = ติดตั้งเวอร์ชัน { $version } แล้ว
upd-restart-hint = รีสตาร์ท Heft เพื่อใช้เวอร์ชันใหม่ โฟลเดอร์เดิมจะเปิดขึ้นอีกครั้ง
upd-restart = รีสตาร์ท
upd-failed = ติดตั้งการอัปเดตไม่สำเร็จ
upd-release-page = หน้ารุ่นที่เผยแพร่
# Button: download and install the new version.
upd-install = อัปเดต
upd-no-install-build = เปิดจากโฟลเดอร์บิลด์ โปรดดาวน์โหลดรุ่นที่เผยแพร่ด้วยตนเอง
upd-no-install-readonly = โฟลเดอร์โปรแกรมเขียนไม่ได้ โปรดดาวน์โหลดรุ่นที่เผยแพร่ด้วยตนเอง
upd-no-install-bundle = ไม่ได้เปิดจาก Heft.app โปรดดาวน์โหลดรุ่นที่เผยแพร่ด้วยตนเอง
upd-no-install = โปรดดาวน์โหลดรุ่นที่เผยแพร่ด้วยตนเอง
upd-download = ดาวน์โหลด
upd-whats-new = มีอะไรใหม่ใน Heft { $version }
# Small labels above version numbers.
upd-current-label = เวอร์ชันปัจจุบัน
upd-new-label = เวอร์ชันใหม่
upd-no-notes = ไม่มีบันทึกประจำรุ่น
upd-skip = ข้ามเวอร์ชันนี้
upd-skipped = ข้ามแล้ว: จะไม่แสดงจุดแจ้งเตือนที่เวอร์ชันสำหรับรุ่นนี้
upd-auto = ตรวจหาการอัปเดตอัตโนมัติ
upd-build = บิลด์ { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = คีย์สาธารณะไม่ถูกต้อง: { $error }
upd-err-signature = ลายเซ็นไม่ถูกต้อง: { $error }
upd-err-signature-text = ลายเซ็นไม่ถูกต้อง: ไม่ใช่ข้อความ
upd-err-verify = ลายเซ็นไม่ตรงกัน: { $error }
upd-err-manifest = คำอธิบายรุ่นไม่ถูกต้อง: { $error }
upd-err-manifest-other = คำอธิบายรุ่นถูกเซ็นสำหรับไฟล์อื่น
upd-err-address = ที่อยู่ดาวน์โหลดไม่ถูกต้อง { $url }
upd-err-file-other = ไฟล์นี้ถูกเซ็นเป็นไฟล์อื่น
upd-err-too-large = ไฟล์ใหญ่กว่าที่ระบุไว้ในคำอธิบายรุ่น
upd-err-size = ดาวน์โหลดได้ { $got } ไบต์ แต่ควรได้ { $want } ไบต์
upd-err-checksum = ค่าตรวจสอบ SHA-256 ไม่ตรงกัน
upd-err-no-build = รุ่นนี้ไม่มีบิลด์สำหรับคอมพิวเตอร์เครื่องนี้
upd-err-move-old = ย้ายสำเนาที่กำลังทำงานออกไม่ได้: { $error }
upd-err-move-new = วางเวอร์ชันใหม่ลงที่เดิมไม่ได้: { $error }
upd-err-archive = ไฟล์บีบอัดที่ดาวน์โหลดมาไม่มี Heft.app
# The interface language picker.
lang-label = ภาษา
# First item of the list: follow the system. $name is that language's own name.
lang-system = ตามระบบ ({ $name })
mcp-connect-title = เชื่อมต่อกับเอเจนต์ AI ของคุณ
mcp-connect-hint = ให้ Claude Code, Codex และเอเจนต์อื่นอ่านผลสแกนของ Heft ได้ คัดลอกข้อความตั้งค่าแล้ววางในเอเจนต์ของคุณ
mcp-connect-copy = คัดลอกข้อความตั้งค่า
mcp-connect-copied = คัดลอกแล้ว วางในแชตของเอเจนต์ แล้วเอเจนต์จะเชื่อมต่อ Heft เอง

## The assistant: verdicts (how safe removing something is)

verdict-safe = ปลอดภัย
verdict-probably-safe = ค่อนข้างปลอดภัย
# Needs the person to look before deciding.
verdict-review = ตรวจสอบก่อน
verdict-keep = เก็บไว้
# Heading of the group of findings shown only to explain them.
ai-group-keep = ปล่อยไว้ตามเดิม

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · ผิดพลาด
ai-chip-freeable = AI · { $size }
ai-offline-tip = ผู้ช่วยไม่พร้อมใช้งาน คลิกเพื่อเปิดแผงรายการที่พบ
# Title of the panel with the assistant's findings.
ai-insights = รายการที่พบ
ai-chat = แชต
ai-thinking = กำลังคิด
# Tool calls made so far in this answer.
ai-steps = { $n } ขั้นตอน
ai-stop = หยุด
ai-can-free = เพิ่มพื้นที่ว่างได้
ai-nothing-yet = ยังไม่มีการทำเครื่องหมาย ผู้ช่วยจะดูผลสแกนนี้และแนะนำสิ่งที่ลบได้อย่างปลอดภัย แต่ไม่ลบอะไรเอง
# Main button: the standard analysis.
ai-analyze = วิเคราะห์ดิสก์นี้
# Under the big number of what can be freed.
ai-safe-and-probably = ปลอดภัยและค่อนข้างปลอดภัย
ai-what-takes = อะไรกินพื้นที่
ai-selected = เลือกแล้ว { $n } รายการ
ai-trash-selected = ย้ายไปถังรีไซเคิล…
ai-trash-selected-mac = ย้ายไปถังขยะ…
# Card of one finding.
ai-card-folders = { $n } โฟลเดอร์
ai-card-after = หลังลบ:
ai-card-more = และอีก { $n } รายการเล็กกว่า
ai-card-show = แสดง
ai-card-ask = ถามผู้ช่วย
ai-card-hide = ซ่อน
# Status texts.
ai-status-offline = ผู้ช่วยไม่พร้อมใช้งาน
ai-status-starting = กำลังเริ่มผู้ช่วย
ai-status-nokey = เพิ่มคีย์ DeepSeek API ในการตั้งค่าผู้ช่วย
ai-status-failed = ตอบไม่สำเร็จ

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = ลบอะไรได้บ้าง
ask-space = อะไรกินพื้นที่มากที่สุด
ask-what-folder = โฟลเดอร์นี้คืออะไร
ask-folder = โฟลเดอร์นี้คืออะไร และลบอะไรในนี้ได้บ้าง
# $title is the name of a finding.
ask-group = ช่วยอธิบายกลุ่ม “{ $title }” เพิ่มเติมหน่อย มีอะไรอยู่ในนั้น และจะเกิดอะไรขึ้นถ้าลบ

## The assistant: chat

chat-placeholder = ถามผู้ช่วย…
chat-placeholder-queue = พิมพ์ได้เลย ระบบจะส่งหลังคำตอบนี้จบ…
chat-untitled = แชตที่ไม่มีชื่อ
chat-new = แชตใหม่
chat-settings = การตั้งค่าผู้ช่วย
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = การตั้งค่าผู้ช่วย · หน่วยความจำ { $pct }%
chat-jump-latest = ไปที่ข้อความล่าสุด
chat-opening = กำลังเปิดแชต…
chat-intro-title = ให้ช่วยอะไรดี
chat-intro-body = ผู้ช่วยมองเห็นผลสแกนนี้ ทั้งขนาดโฟลเดอร์ ประเภทไฟล์ และอายุของไฟล์ ผู้ช่วยทำได้แค่แนะนำ ส่วนการลบต้องเป็นคุณที่คลิกเองเสมอ
chat-queue-held = อยู่ในคิว ยังไม่ได้ส่ง: คำตอบถูกหยุดไว้
chat-queue-waiting = อยู่ในคิว: จะส่งหลังคำตอบนี้จบ
chat-send = ส่ง
# Small button: put the queued message into the running answer.
chat-queue-now = ส่งเลย
chat-queue-now-tip = เพิ่มเข้าไปในคำตอบที่กำลังทำอยู่
chat-send-tip = ส่ง (Enter) · Shift+Enter: ขึ้นบรรทัดใหม่
chat-copied = คัดลอกแล้ว
chat-stopped = หยุดแล้ว
chat-compacting = กำลังย่อความจำของการสนทนา…
chat-compacted = ย่อความจำของการสนทนาแล้ว
chat-compact-failed = ย่อความจำของการสนทนาไม่สำเร็จ
# Labels in the developer details of a tool call.
chat-tool = เครื่องมือ
chat-request = คำขอ
chat-result = ผลลัพธ์
chat-no-result = (ไม่มีผลลัพธ์)
chat-running = กำลังทำงาน…
# Error cards in the chat.
err-nokey-title = ผู้ช่วยต้องใช้คีย์ DeepSeek
err-nokey-body = วางคีย์ของคุณในการตั้งค่าผู้ช่วย คีย์จะถูกเก็บแบบเข้ารหัสสำหรับผู้ใช้นี้
err-nokey-action = เพิ่มคีย์
err-network-title = เชื่อมต่อ DeepSeek ไม่ได้
err-network-body = ส่งคำขอไม่สำเร็จ ตรวจสอบการเชื่อมต่อแล้วลองอีกครั้ง
err-other-title = เกิดข้อผิดพลาด
err-other-body = ผู้ช่วยตอบไม่จบ
err-retry = ลองอีกครั้ง
err-details = รายละเอียดสำหรับนักพัฒนา
err-hide-details = ซ่อนรายละเอียด

## The assistant: list of chats and settings

chats-title = แชต
chats-removed = นำแชตออกจากรายการแล้ว
chats-undo = เลิกทำ
chats-empty = ยังไม่มีแชต
chats-busy = แชตอื่นจะเปิดได้เมื่อคำตอบเสร็จ
settings-key = คีย์ DeepSeek
settings-key-store-win = เก็บแบบเข้ารหัสสำหรับผู้ใช้ Windows นี้ (DPAPI) จะไม่แสดงอีกและไม่ส่งไปที่ใดนอกจาก DeepSeek
settings-key-store-mac = เก็บไว้ในพวงกุญแจ (Keychain) ของ macOS จะไม่แสดงอีกและไม่ส่งไปที่ใดนอกจาก DeepSeek
settings-key-store-other = เก็บไว้ในโฟลเดอร์ข้อมูลของ Heft สำหรับผู้ใช้นี้ ไม่ส่งไปที่ใดนอกจาก DeepSeek
# Followed by the last four characters of the key.
settings-key-saved = บันทึกคีย์แล้ว
settings-key-remove = ลบคีย์
settings-key-save = บันทึก
settings-starting = กำลังเริ่มผู้ช่วย…
settings-key-checking = กำลังตรวจสอบคีย์กับ DeepSeek…
settings-key-ok = คีย์ใช้งานได้
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = คีย์ใช้งานได้ ยอดคงเหลือ: { $balance }
settings-key-rejected = DeepSeek ไม่รับคีย์นี้ ลบแล้ววางคีย์ที่ถูกต้อง
settings-key-offline = เชื่อมต่อ DeepSeek เพื่อตรวจสอบคีย์ไม่ได้ แต่บันทึกคีย์แล้ว
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = รับคีย์ที่ platform.deepseek.com
settings-model = โมเดล
# How long the model thinks before answering.
settings-reasoning = การให้เหตุผล
effort-default = ค่าเริ่มต้น
effort-off = ปิด
effort-low = ต่ำ
effort-high = สูง
effort-max = สูงสุด
settings-actions = การทำงาน
settings-details = แสดงรายละเอียดเสมอ (คำขอและผลลัพธ์)
settings-memory = หน่วยความจำ
# $pct is a whole number of percent.
settings-memory-used = แชตนี้ใช้ไป { $pct }%
settings-memory-hint = เมื่อเต็ม ผู้ช่วยจะย่อการสนทนาให้เอง

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = กำลังดูภาพรวมของดิสก์
act-overview-done = ดูภาพรวมของดิสก์แล้ว
act-list-run = กำลังดูข้างใน { $path }
act-list-done = ดูข้างใน { $path } แล้ว
act-describe-run = กำลังศึกษา { $path }
act-describe-done = ศึกษา { $path } แล้ว
act-find-run = กำลังค้นหา { $what }
act-find-done = ค้นหา { $what } แล้ว
act-find-files-run = กำลังค้นหาไฟล์
act-find-files-done = ค้นหาไฟล์แล้ว
act-detect-run = กำลังตรวจแคช ไฟล์บิลด์ และไฟล์ชั่วคราว
act-detect-done = ตรวจแคช ไฟล์บิลด์ และไฟล์ชั่วคราวแล้ว
act-query-run = กำลังคำนวณจากผลสแกน
act-query-done = คำนวณจากผลสแกนแล้ว
act-look-run = กำลังดูแผนที่ของ { $path }
act-look-done = ดูแผนที่ของ { $path } แล้ว
act-look-disk-run = กำลังดูแผนที่ของดิสก์
act-look-disk-done = ดูแผนที่ของดิสก์แล้ว
act-image-run = กำลังดูรูปภาพ
act-image-done = ดูรูปภาพแล้ว
act-apps-run = กำลังตรวจโปรแกรมที่ติดตั้งไว้
act-apps-done = ตรวจโปรแกรมที่ติดตั้งไว้แล้ว
act-web-search-run = กำลังค้นหาบนเว็บ: “{ $query }”
act-web-search-done = ค้นหาบนเว็บแล้ว: “{ $query }”
act-web-read-run = กำลังอ่าน { $host }
act-web-read-done = อ่าน { $host } แล้ว
act-flag-run = กำลังทำเครื่องหมาย: { $title }
act-flag-done = ทำเครื่องหมายแล้ว: { $title }
act-unflag-run = กำลังเอาเครื่องหมายออก: { $title }
act-unflag-done = เอาเครื่องหมายออกแล้ว: { $title }
act-highlight-run = กำลังเน้น { $path }
act-highlight-done = เน้น { $path } แล้ว
act-summary-run = กำลังเขียนสรุป
act-summary-done = เขียนสรุปแล้ว
act-tip-run = กำลังเขียนเคล็ดลับ
act-tip-done = เขียนเคล็ดลับแล้ว
act-clear-run = กำลังล้างเครื่องหมายของผู้ช่วย
act-clear-done = ล้างเครื่องหมายของผู้ช่วยแล้ว
act-skill-run = กำลังเปิดคู่มือวิเคราะห์ดิสก์
act-skill-done = เปิดคู่มือวิเคราะห์ดิสก์แล้ว
act-read-run = กำลังอ่านไฟล์
act-read-done = อ่านไฟล์แล้ว
# $name is a tool's technical name.
act-other-run = กำลังทำงาน…
act-other-done = เรียกใช้ { $name } แล้ว
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = ไม่สำเร็จ: { $action }
act-thinking-run = กำลังคิด…
act-thinking-done = คิดเสร็จแล้ว
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n } การดำเนินการ

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = ไฟล์ผลลัพธ์จากการบิลด์
detect-build-consequence = จะถูกสร้างใหม่เมื่อบิลด์โปรเจกต์นั้นครั้งถัดไป การบิลด์ครั้งแรกจะช้ากว่าปกติ
detect-deps-title = ไลบรารีของโปรเจกต์ (node_modules, venv)
detect-deps-consequence = กู้คืนได้ด้วย npm install หรือ pip install ในโปรเจกต์นั้น
detect-pkg-cache-title = แคชของตัวจัดการแพ็กเกจ
detect-pkg-cache-consequence = แพ็กเกจจะถูกดาวน์โหลดใหม่เมื่อต้องใช้
detect-app-cache-title = แคชของเบราว์เซอร์และแอป
detect-app-cache-consequence = แอปจะสร้างขึ้นใหม่เอง ควรปิดแอปก่อน
detect-temp-title = ไฟล์ชั่วคราว
detect-temp-consequence = ไม่มีผลอะไร ไฟล์ที่กำลังใช้งานจะถูกข้าม
detect-logs-title = ไฟล์บันทึก (log)
detect-logs-consequence = ใช้เฉพาะตอนแก้ไขปัญหา
detect-dumps-title = ไฟล์ดัมพ์จากการแครช
detect-dumps-consequence = มีแต่นักพัฒนาที่วิเคราะห์การแครชเก่าเท่านั้นที่ต้องใช้
detect-old-downloads-title = ตัวติดตั้งและไฟล์อิมเมจเก่าในโฟลเดอร์ Downloads
detect-old-downloads-consequence = ดาวน์โหลดใหม่ได้หากต้องติดตั้งซ้ำ
detect-big-old-title = ไฟล์ใหญ่ที่ไม่ได้แตะต้องมานานกว่าหนึ่งปี
detect-big-old-consequence = ขึ้นอยู่กับไฟล์ ควรตรวจสอบทีละไฟล์
detect-duplicates-title = ไฟล์ใหญ่ที่น่าจะซ้ำกัน
detect-duplicates-consequence = ชื่อและขนาดเท่ากันแต่อยู่คนละโฟลเดอร์ ควรเก็บไว้หนึ่งสำเนา (ยังไม่ได้เทียบเนื้อหา)
detect-recycle-title = ถังรีไซเคิล
detect-recycle-title-mac = ถังขยะ
detect-recycle-consequence = กู้คืนไฟล์ที่ลบไปแล้วไม่ได้อีก
detect-system-files-title = ไฟล์จำศีลและไฟล์เพจจิง
detect-system-files-consequence = ระบบจัดการเอง ลดขนาดได้ในการตั้งค่าระบบ แต่ห้ามลบ
detect-models-title = ไฟล์น้ำหนักของโมเดล AI
detect-models-consequence = ต้องดาวน์โหลดโมเดลใหม่ (มักมีขนาดหลาย GB)
detect-vm-title = เครื่องเสมือนและดิสก์ของ Docker
detect-vm-consequence = ทุกอย่างในเครื่องเสมือนหรือคอนเทนเนอร์จะหายไป
detect-games-title = คลังเกม
detect-games-consequence = ต้องดาวน์โหลดเกมใหม่ ถอนการติดตั้งผ่านตัวเปิดเกม
detect-old-system-title = Windows ที่ติดตั้งไว้ก่อนหน้า
detect-old-system-consequence = จะย้อนกลับไปใช้ Windows เวอร์ชันก่อนหน้าไม่ได้อีก ให้ลบผ่านการล้างข้อมูลบนดิสก์ (Disk Cleanup)
detect-backups-title = ข้อมูลสำรองของอุปกรณ์
detect-backups-consequence = ข้อมูลสำรองจะหายไป ควรเก็บชุดล่าสุดไว้
detect-other-title = อื่นๆ

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = ไฟล์ผลลัพธ์จากการบิลด์ Rust
demo-rust-reason = ไฟล์ที่คอมไพล์แล้วของโปรเจกต์ Rust (โฟลเดอร์ target ข้าง Cargo.toml) Cargo เขียนไฟล์เหล่านี้ทุกครั้งที่บิลด์และสร้างใหม่ได้เสมอ แคชแบบ incremental จะโตขึ้นไม่หยุดตามเวลาหลายเดือน
demo-rust-consequence = จะถูกสร้างใหม่ตอน cargo build ครั้งถัดไป ซึ่งใช้เวลานานขึ้นหนึ่งครั้ง
demo-tools-title = แคชของเครื่องมือ
demo-tools-reason = แคชของ Python, เครื่องมือรันเทสต์ และตัวรวมไฟล์เว็บ เครื่องมือแต่ละตัวจะสร้างแคชเหล่านี้ใหม่เมื่อรันครั้งถัดไป
demo-tools-consequence = การรันครั้งแรกของแต่ละเครื่องมือจะช้าลงเล็กน้อย
demo-node-title = ไลบรารี Node.js
demo-node-reason = แพ็กเกจ npm ที่ติดตั้งไว้ของโปรเจกต์ JavaScript npm install กู้คืนได้จาก package-lock.json แต่โปรเจกต์เก่าอาจติดตั้งไม่ผ่านแล้ว
demo-node-consequence = รัน npm install ในโปรเจกต์ก่อนกลับมาทำงานต่อ
demo-venv-title = สภาพแวดล้อมเสมือนของ Python
demo-venv-reason = Python แยกต่างหากพร้อมแพ็กเกจของแต่ละโปรเจกต์ สร้างใหม่ได้จาก requirements หรือ pyproject แต่ต้องดาวน์โหลดอีกครั้ง
demo-venv-consequence = สร้างใหม่ด้วย uv sync หรือ pip install -r requirements.txt
demo-dist-title = ไฟล์ผลลัพธ์จากการบิลด์และการเผยแพร่
demo-dist-reason = โฟลเดอร์ที่มักเก็บไฟล์ที่สร้างขึ้นอัตโนมัติ แต่บางครั้งก็เก็บบิลด์รุ่นเผยแพร่เพียงชุดเดียวไว้ ควรเปิดดูข้างในก่อนลบ
demo-dist-consequence = จะถูกสร้างใหม่เมื่อบิลด์โปรเจกต์ ถ้ายังบิลด์ผ่านอยู่
demo-git-title = ประวัติ Git
demo-git-reason = ประวัติทั้งหมดของแต่ละรีโพซิทอรี หากลบ คอมมิตที่ยังไม่ได้พุชไปที่ไหนจะหายหมด
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } ของโฟลเดอร์นี้
demo-summary-build = ไฟล์บิลด์และไลบรารีของ { $n } โปรเจกต์ กระจายอยู่ในหลายโฟลเดอร์
demo-largest-label = ไฟล์ใหญ่ที่สุด
demo-largest-note = ไฟล์เดี่ยวที่ใหญ่ที่สุดในผลสแกนนี้
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size } รัน cargo clean ในแต่ละโปรเจกต์เพื่อคืนพื้นที่
demo-tip-sort = สลับเป็น “บนดิสก์” เพื่อดูว่าอะไรใช้พื้นที่จริงบนดิสก์
demo-status = กำลังตรวจแคชใน AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = ผู้ช่วยทำงานผ่าน
settings-via-auto = อัตโนมัติ
settings-via-auto-hint = คีย์ที่บันทึกไว้ที่นี่มีลำดับก่อน หากไม่มีคีย์จะใช้ Claude Code หรือ Codex ที่ติดตั้งและเข้าสู่ระบบไว้
settings-via-key = คีย์ API
settings-via-detecting = กำลังค้นหา…
settings-via-missing = ไม่ได้ติดตั้ง
settings-via-signed-out = ยังไม่ได้เข้าสู่ระบบ
settings-agent-model = โมเดล
settings-agent-default = ค่าเริ่มต้นของเอเจนต์
settings-recommended = แนะนำ
settings-agent-other = โมเดลอื่น (กด Enter เพื่อใช้)
settings-agent-note = ทำงานตามการสมัครสมาชิก { $agent } ของคุณและขีดจำกัดของแพ็กเกจ Heft ให้เพียงเครื่องมือของตัวเองและการค้นเว็บ: ไม่มีคำสั่ง ไม่มีไฟล์ ไม่ลบอะไรเลย
settings-provider = ผู้ให้บริการ
settings-provider-custom = เข้ากันได้กับ OpenAI
settings-api-base = ที่อยู่ (base URL) กด Enter เพื่อบันทึก
settings-api-model = โมเดล กด Enter เพื่อบันทึก
settings-api-key = คีย์ { $provider }
settings-api-key-store-win = เก็บแบบเข้ารหัสสำหรับผู้ใช้ Windows นี้ (DPAPI) จะไม่แสดงอีกและไม่ส่งไปที่ใดนอกจาก { $provider }
settings-api-key-store-mac = เก็บไว้ในพวงกุญแจ (Keychain) ของ macOS จะไม่แสดงอีกและไม่ส่งไปที่ใดนอกจาก { $provider }
settings-api-key-store-other = เก็บไว้ในโฟลเดอร์ข้อมูลของ Heft สำหรับผู้ใช้นี้ ไม่ส่งไปที่ใดนอกจาก { $provider }
settings-api-key-checking = กำลังตรวจสอบคีย์กับ { $provider }…
settings-api-key-rejected = { $provider } ไม่รับคีย์นี้ ลบแล้ววางคีย์ที่ถูกต้อง
settings-api-key-offline = เชื่อมต่อ { $provider } เพื่อตรวจสอบคีย์ไม่ได้ แต่บันทึกคีย์แล้ว
settings-api-key-get = รับคีย์ { $provider }
err-nokey-agents = หรือติดตั้ง Claude Code หรือ Codex แล้วเข้าสู่ระบบ: ผู้ช่วยจะใช้โดยไม่ต้องมีคีย์
settings-via-unsupported = ไม่รองรับ
agent-unsupported = การติดตั้ง { $agent } นี้ไม่รองรับ: Heft จำกัดสิทธิ์ของมันไม่ได้ อัปเดตหรือเลือกตัวเลือกอื่นในการตั้งค่าผู้ช่วย
settings-models-refresh = รีเฟรชรายการ
settings-models-refreshing = กำลังรีเฟรชรายการ…
settings-models-more = โมเดลอื่น: { $n } ค้นหาด้านล่าง (Enter เพื่อเลือก)
settings-model-use = ใช้ “{ $name }”
