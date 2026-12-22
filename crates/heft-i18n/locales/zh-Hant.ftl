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
unit-auto = 自動
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $y }/{ $m }/{ $d }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s } 秒
# How long ago something happened.
ago-now = 剛剛
ago-min = { $n } 分鐘前
ago-hours = { $n } 小時前
ago-days = { $n } 天前

## Common words

# Button in confirmation dialogs.
cancel = 取消
# Tooltip of an × button that closes a panel.
close = 關閉
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = 在檔案總管中顯示
reveal-finder = 在 Finder 中顯示

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = 磁碟機
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = 選擇資料夾…
toolbar-scan-parent = 掃描上層資料夾
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = 停止
toolbar-rescan = 重新掃描
toolbar-show-files = 在樹狀清單中顯示檔案
toolbar-treemap = 區塊圖
toolbar-findings-only = 只顯示助理的發現
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = 系統管理員
toolbar-admin-waiting = 等待核准…
toolbar-admin-tip = 不必重新啟動即可讀取受保護的資料夾
search-placeholder = 搜尋名稱

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = 大小
# Space the files really take on the disk (clusters), not their length.
mode-allocated = 磁碟用量
mode-files = 檔案數

# Tabs above the table.
tab-tree = 樹狀檢視
tab-top-files = 最大檔案
tab-extensions = 副檔名

## Table columns (narrow: about 12 characters)

col-name = 名稱
col-size = 大小
col-allocated = 磁碟用量
col-files = 檔案數
col-folders = 資料夾數
# Share of the parent folder, drawn as a bar.
col-percent = 上層佔比
col-percent-tip-size = 佔所在資料夾的比例（依大小）
col-percent-tip-allocated = 佔所在資料夾的比例（依磁碟用量）
col-percent-tip-files = 佔所在資料夾的比例（依檔案數量）
col-modified = 修改日期
col-path = 路徑
col-extension = 副檔名

table-scanning = 正在掃描…
table-unreadable = 無法讀取此資料夾
table-unreadable-hint = 請以系統管理員身分再試一次
table-unreadable-hint-mac = 請在「系統設定 › 隱私權與安全性」中允許「完整磁碟取用權限」，然後重新掃描
table-no-match = 沒有符合搜尋的項目
table-empty = 此資料夾是空的
table-missing = 找不到此資料夾
table-missing-hint = 它可能已被移動或刪除，或其所在的磁碟機未連接
table-no-findings = 助理沒有在這裡標記任何項目
# Next to a row while it is being moved to the trash or deleted.
table-deleting = 刪除中…
table-shared-file = 此檔案位於磁碟上的多個位置，但只儲存一份。其大小只計入其中一處。
panel-after-scan = 掃描完成後可用
panel-empty = 這裡沒有可顯示的內容

## File types (legend of the map, the Extensions tab)

type-video = 影片
type-audio = 音訊
type-images = 圖片
type-archives = 壓縮檔
type-documents = 文件
type-code = 程式碼與文字
type-programs = 程式
type-data = 資料庫與磁碟映像
type-models = AI 模型
type-system = 系統
type-other = 其他

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = 聚焦
map-folder = 資料夾
# A block that joins many small files and folders.
map-small-items = 小型項目
map-items = { $n } 個項目
# $share is a percentage like "12.5 %".
map-share = 佔整體的 { $share }

## Status bar

status-scanning = 掃描中
status-stopped = 已停止
status-done = 完成
# Short labels before numbers: "Files 682,904".
status-files = 檔案
status-folders = 資料夾
status-size = 大小
status-allocated = 磁碟用量
status-system-volumes = macOS 本身還使用另外 { $size } 來存放啟動檔案和記憶體。本機快照佔用的空間也未計入。
status-time = 時間
# Scan speed.
status-rate = { $n } 個檔案/秒
elev-waiting = 等待系統管理員核准…
elev-queued = 掃描結束後會讀取受保護的資料夾
elev-reading = 正在讀取受保護的資料夾…
elev-done = 已讀取受保護的資料夾
elev-partial = 部分資料夾仍受保護
elev-declined = 未取得系統管理員權限
# Folders the scan was not allowed to read.
denied-count = { $n } 個無法存取
denied-hint-mac = 請在「系統設定 › 隱私權與安全性」中開啟「完整磁碟取用權限」，然後按一下以重新讀取這些資料夾
denied-hint-reread = 按一下以重新讀取這些資料夾
denied-hint-admin = 按一下即可以系統管理員身分讀取，不必重新啟動
# Free space of a disk: "120 GB free of 1 TB".
free-of = 可用 { $free }，共 { $total }

## Start screen

start-title = 空間被什麼佔用了？
start-subtitle = 選擇磁碟或資料夾，或直接拖曳資料夾到這裡
start-volumes = 磁碟
start-recent = 最近使用的資料夾

## Context menu of a row

menu-open = 開啟
menu-copy-path = 複製路徑
menu-scan-folder = 掃描此資料夾
menu-ask-ai = 向助理詢問此資料夾
menu-trash = 移至資源回收筒
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = 移至垃圾桶
menu-delete = 永久刪除

## Removing files

remove-trash-title = 移至資源回收筒？
remove-trash-title-mac = 移至垃圾桶？
remove-delete-title = 永久刪除？
# Dialog buttons.
remove-trash-ok = 移至資源回收筒
remove-trash-ok-mac = 移至垃圾桶
remove-delete-ok = 刪除
remove-cannot-undo = 此動作無法復原。
remove-self-warning = 其中包含 Heft 本身，移除後 Heft 將無法運作。
remove-shared-note = 其中一些檔案也被其他資料夾使用，因此釋放的空間可能少於其大小。
remove-last-copy-warning = 就 Heft 所見，醒目標示的項目不會留下任何備份。
remove-nothing = 沒有可移除的項目：這些路徑已不在掃描結果中
remove-items = { $n } 個項目
# A notification; $error is the system's message, usually in English.
op-failed = 操作失敗：{ $error }
internal-error = 內部錯誤：{ $error }。Heft 繼續執行，詳情見 { $log }
crash-closed = Heft 因發生錯誤而關閉。詳細資料請見 { $log }
crash-no-start = Heft 無法啟動：{ $error }。詳細資料請見 { $log }
crash-folder-left-out = Heft 在顯示 { $folder } 時因發生錯誤而關閉，因此已在不開啟該資料夾的情況下重新啟動。詳細資料請見 { $log }
mac-menu-about = 關於 Heft
mac-menu-hide = 隱藏 Heft
mac-menu-hide-others = 隱藏其他
mac-menu-show-all = 顯示全部
mac-menu-quit = 結束 Heft
mac-menu-edit = 編輯
mac-menu-undo = 還原
mac-menu-redo = 重做
mac-menu-cut = 剪下
mac-menu-copy = 拷貝
mac-menu-paste = 貼上
mac-menu-select-all = 全選
mac-menu-window = 視窗
mac-menu-minimize = 最小化
mac-menu-close = 關閉視窗

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = 快照 · { $age }
snapshot-updating = 更新中…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = 目前顯示的是 { $when } 的快照。
snapshot-refreshing = 背景正在重新掃描，完成後會取代快照。
snapshot-rescan = 重新掃描即可更新。
snapshot-offer = 自上次分析後，磁碟上有些資料夾已變動。要更新分析嗎？
# Button.
snapshot-offer-update = 更新

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = 組建 { $build } · 關於與更新
version-new-tip = 有新版本可用：{ $version }
# Small button in the title bar.
version-restart = 有新版本，請重新啟動
version-restarting = 正在重新啟動…
version-restart-waiting = 移除完成後 Heft 會重新啟動…
version-restart-failed = 新版本未能啟動：{ $error }。此視窗仍可繼續使用。如果下次 Heft 打不開，請從發行頁面重新下載。

## About and updates (the window opened by a click on the version)

upd-stable = 正式版
upd-dev-build = 開發版
# $kind is upd-stable or upd-dev-build.
upd-current = 目前版本 { $version } · { $kind }
upd-checking = 正在檢查更新…
upd-not-checked = 尚未檢查
# $ago is one of the ago-… texts.
upd-last-checked = 上次檢查：{ $ago }
upd-check-now = 立即檢查
upd-up-to-date = Heft 已是最新版本。
# $error explains why, often in English (network messages).
upd-check-failed = 無法檢查更新：{ $error }
upd-check-failing = 上次成功檢查更新：{ $ago }。最近一次失敗：{ $error }
upd-new-version = 有新版本可用：{ $version }
# $done and $total are sizes.
upd-downloading = 正在下載並驗證簽章… { $done } / { $total }
upd-installed = 已安裝版本 { $version }
upd-replaced = 已安裝較新的版本
upd-restart-hint = 重新啟動 Heft 即可使用新版本，並會重新開啟同一個資料夾。
upd-restart = 重新啟動
upd-failed = 無法安裝更新
upd-release-page = 發行頁面
# Button: download and install the new version.
upd-install = 更新
upd-no-install-build = 目前是從建置資料夾啟動的，請手動下載發行版本。
upd-no-install-readonly = 程式資料夾無法寫入，請手動下載發行版本。
upd-no-install-bundle = 目前不是從 Heft.app 啟動的，請手動下載發行版本。
upd-no-install = 請手動下載發行版本。
upd-download = 下載
upd-whats-new = Heft { $version } 的新內容
# Small labels above version numbers.
upd-current-label = 目前版本
upd-new-label = 新版本
upd-no-notes = 沒有版本說明。
upd-skip = 略過此版本
upd-skipped = 已略過：此版本不會再於版本號旁顯示圓點
upd-auto = 自動檢查更新
upd-build = 組建 { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = 公開金鑰無效：{ $error }
upd-err-signature = 簽章無效：{ $error }
upd-err-signature-text = 簽章無效：不是文字
upd-err-verify = 簽章不相符：{ $error }
upd-err-manifest = 發行資訊清單無效：{ $error }
upd-err-manifest-other = 發行資訊清單是為另一個檔案簽署的
upd-err-address = 非預期的下載位址 { $url }
upd-err-file-other = 此檔案是以另一個檔案的名義簽署的
upd-err-too-large = 檔案大小超出發行資訊清單所載
upd-err-size = 已下載 { $got } 位元組，預期為 { $want } 位元組
upd-err-checksum = SHA-256 檢查碼不相符
upd-err-no-build = 此發行版本沒有適用於這部電腦的組建
upd-err-move-old = 無法移開正在執行的副本：{ $error }
upd-err-move-new = 無法放置新版本：{ $error }
upd-err-archive = 下載的壓縮檔中沒有 Heft.app
# The interface language picker.
lang-label = 語言
# First item of the list: follow the system. $name is that language's own name.
lang-system = 系統預設（{ $name }）
mcp-connect-title = 連接到你的 AI 代理
mcp-connect-hint = 讓 Claude Code、Codex 等代理讀取 Heft 的掃描結果。複製設定文字，貼到你的代理中。
mcp-connect-copy = 複製設定文字
mcp-connect-copied = 已複製。貼到代理的對話中，它會自行連接 Heft。

## The assistant: verdicts (how safe removing something is)

verdict-safe = 安全
verdict-probably-safe = 應該安全
# Needs the person to look before deciding.
verdict-review = 請先確認
verdict-keep = 保留
# Heading of the group of findings shown only to explain them.
ai-group-keep = 維持原狀

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · 錯誤
ai-chip-freeable = AI · { $size }
ai-offline-tip = 助理目前無法使用。按一下開啟發現面板
# Title of the panel with the assistant's findings.
ai-insights = 發現
ai-chat = 對話
ai-thinking = 思考中
# Tool calls made so far in this answer.
ai-steps = { $n } 個步驟
ai-stop = 停止
ai-can-free = 可釋出
ai-nothing-yet = 目前還沒有標記任何項目。助理會檢視這次掃描的結果，並建議哪些可以安全移除；它不會自行刪除任何檔案。
# Main button: the standard analysis.
ai-analyze = 分析此磁碟
ai-analyze-via = 透過 { $via } 運作。它讀取的資料夾和檔案名稱會傳送到那裡。
# Under the big number of what can be freed.
ai-safe-and-probably = 安全與應該安全的項目
ai-what-takes = 空間都用在哪裡
ai-selected = 已選取 { $n } 項
ai-trash-selected = 移至資源回收筒…
ai-trash-selected-mac = 移至垃圾桶…
# Card of one finding.
ai-card-folders = { $n } 個資料夾
ai-card-after = 移除後：
ai-card-more = 另有 { $n } 個較小的項目
ai-card-read-more = 更多
ai-card-less = 收合
ai-card-show = 顯示
ai-card-ask = 詢問助理
ai-card-hide = 隱藏
ai-group-hidden = 已隱藏
ai-card-restore = 重新顯示
# Status texts.
ai-status-offline = 助理無法使用
ai-status-starting = 正在啟動助理
ai-status-nokey = 請在助理設定中加入 DeepSeek API 金鑰
ai-status-nokey-api = 請在助理設定中加入 { $provider } 金鑰
ai-waiting = 助理準備好後立即開始
ai-status-failed = 無法完成回答

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = 有哪些可以刪除？
ask-space = 哪些佔用最多空間？
ask-what-folder = 這個資料夾是做什麼的？
ask-folder = 這個資料夾是做什麼的？裡面有哪些可以移除？
# $title is the name of a finding.
ask-group = 請多說明「{ $title }」這一組：裡面有什麼？移除後會怎麼樣？

## The assistant: chat

chat-placeholder = 詢問助理…
chat-placeholder-queue = 可以先輸入，回答結束後送出…
chat-untitled = 未命名的對話
chat-new = 新對話
chat-settings = 助理設定
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = 助理設定 · 記憶 { $pct }%
chat-jump-latest = 跳到最新
chat-opening = 正在開啟對話…
chat-intro-title = 需要什麼協助？
chat-intro-body = 助理看得到這次掃描的結果：資料夾大小、檔案類型和檔案的新舊。它只會提出建議，要不要刪除永遠由你決定。
chat-queue-held = 已排入佇列但尚未送出：回答已被停止
chat-queue-unsent = 已排入佇列，尚未傳送
chat-queue-waiting = 已排入佇列：回答結束後送出
chat-send = 送出
# Small button: put the queued message into the running answer.
chat-queue-now = 立即
chat-queue-now-tip = 加入目前的回答
chat-send-tip = 送出（Enter）；Shift+Enter：換行
chat-copied = 已複製
chat-stopped = 已停止
chat-compacting = 正在精簡對話記憶…
chat-compacted = 已精簡對話記憶
chat-compact-failed = 無法精簡對話記憶
chat-not-saved = 尚未儲存（{ $error }）。Heft 會持續嘗試。若現在關閉，此對話或新金鑰可能會遺失。
chat-open-failed = 無法開啟此對話：{ $error }
chat-open-elsewhere = 此對話已在另一個 Heft 視窗中開啟。請在那裡繼續。
chat-changed-elsewhere = 此對話已在另一個 Heft 視窗中繼續。請重新啟動 Heft 以在此開啟。
# Labels in the developer details of a tool call.
chat-tool = 工具
chat-request = 要求
chat-result = 結果
chat-no-result = （無結果）
chat-running = 執行中…
# Error cards in the chat.
err-nokey-title = 助理需要 DeepSeek 金鑰
err-nokey-body = 請在助理設定中貼上你的金鑰。金鑰會加密儲存在這個使用者帳戶下。
err-nokey-action = 加入金鑰
err-network-title = 無法連線到 DeepSeek
err-network-body = 要求未能送出。請檢查網路連線後再試一次。
err-other-title = 發生問題
err-other-body = 助理無法完成這次回答。
err-retry = 再試一次
err-details = 開發人員詳細資料
err-hide-details = 隱藏詳細資料
err-provider-any = AI 供應商
err-nokey-title-api = 助理需要 { $provider } 金鑰
err-key-refused-title = { $provider } 不接受此金鑰
err-key-refused-body = 請在助理設定中貼上正確的金鑰。
err-balance-title = { $provider }：帳戶餘額不足
err-balance-body = 請在供應商網站為帳戶儲值，然後再試一次。
err-balance-action = 儲值
err-limit-title = { $who } 目前無法回答
err-limit-body = 額度已用完，或服務忙碌中。請稍候再試。
err-network-title-api = 無法連線到 { $provider }
err-signin-title = { $agent } 需要你重新登入
err-signin-body = 請開啟 { $agent }，登入後再試一次。
err-agent-title = { $agent } 無法回答

## The assistant: list of chats and settings

chats-title = 對話
chats-removed = 已從清單移除對話
chats-undo = 復原
chats-empty = 還沒有對話
chats-busy = 回答結束後才能開啟其他對話
settings-key = DeepSeek 金鑰
settings-key-store-win = 已加密儲存在這個 Windows 使用者帳戶下（DPAPI）；不會再次顯示，也只會傳送給 DeepSeek。
settings-key-store-mac = 已儲存在 macOS 的鑰匙圈中；不會再次顯示，也只會傳送給 DeepSeek。
settings-key-store-other = 已儲存在這個使用者的 Heft 資料夾中；只會傳送給 DeepSeek。
# Followed by the last four characters of the key.
settings-key-saved = 金鑰已儲存
settings-key-remove = 移除金鑰
settings-key-save = 儲存
settings-starting = 助理正在啟動…
settings-key-checking = 正在向 DeepSeek 驗證金鑰…
settings-key-ok = 金鑰可以使用。
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = 金鑰可以使用。餘額：{ $balance }
settings-key-rejected = DeepSeek 不接受這組金鑰。請移除後貼上正確的金鑰。
settings-key-offline = 無法連線到 DeepSeek 驗證金鑰，但金鑰已儲存。
settings-key-no-balance = 金鑰有效，但帳戶餘額不足（{ $balance }）。請儲值，否則提問會失敗。
settings-key-not-stored = 無法儲存金鑰：{ $error }
settings-key-unreadable = 無法讀取先前儲存的金鑰。請重新貼上。
settings-key-change-lost = 對 API 金鑰的最後一次變更未能儲存（{ $error }），Heft 關閉後會遺失。請開啟助理設定，移除金鑰後重新輸入。如果 macOS 要求存取鑰匙圈，請允許。
settings-key-none = 不需金鑰即可使用
settings-key-optional = 如果伺服器不需要金鑰，請留空。
settings-engine-failed = 助理的這個部分未能啟動，因此目前無法使用金鑰。請重新啟動 Heft 再試一次。{ $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = 前往 platform.deepseek.com 取得金鑰
settings-model = 模型
# How long the model thinks before answering.
settings-reasoning = 推理程度
effort-default = 預設
effort-off = 關閉
effort-low = 低
effort-high = 高
effort-max = 最高
settings-actions = 動作
settings-details = 一律顯示詳細資料（要求與結果）
settings-memory = 記憶
# $pct is a whole number of percent.
settings-memory-used = 這個對話已使用 { $pct }%
settings-memory-hint = 記憶滿了之後，助理會自動精簡對話。

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = 正在檢視整個磁碟
act-overview-done = 已檢視整個磁碟
act-list-run = 正在查看 { $path } 的內容
act-list-done = 已查看 { $path } 的內容
act-describe-run = 正在分析 { $path }
act-describe-done = 已分析 { $path }
act-find-run = 正在搜尋 { $what }
act-find-done = 已搜尋 { $what }
act-find-files-run = 正在搜尋檔案
act-find-files-done = 已搜尋檔案
act-detect-run = 正在檢查快取、建置輸出和暫存檔
act-detect-done = 已檢查快取、建置輸出和暫存檔
act-query-run = 正在統計掃描結果
act-query-done = 已統計掃描結果
act-look-run = 正在查看 { $path } 的區塊圖
act-look-done = 已查看 { $path } 的區塊圖
act-look-disk-run = 正在查看整個磁碟的區塊圖
act-look-disk-done = 已查看整個磁碟的區塊圖
act-image-run = 正在查看圖片
act-image-done = 已查看圖片
act-apps-run = 正在檢查已安裝的程式
act-apps-done = 已檢查已安裝的程式
act-web-search-run = 正在搜尋網路：「{ $query }」
act-web-search-done = 已搜尋網路：「{ $query }」
act-web-read-run = 正在讀取 { $host }
act-web-read-done = 已讀取 { $host }
act-flag-run = 正在標記：{ $title }
act-flag-done = 已標記：{ $title }
act-unflag-run = 正在取消標記：{ $title }
act-unflag-done = 已取消標記：{ $title }
act-highlight-run = 正在標示 { $path }
act-highlight-done = 已標示 { $path }
act-summary-run = 正在撰寫摘要
act-summary-done = 已撰寫摘要
act-tip-run = 正在撰寫提示
act-tip-done = 已留下提示
act-clear-run = 正在清除我的標記
act-clear-done = 已清除我的標記
act-skill-run = 正在開啟磁碟分析指南
act-skill-done = 已開啟磁碟分析指南
act-read-run = 正在讀取檔案
act-read-done = 已讀取檔案
# $name is a tool's technical name.
act-other-run = 處理中…
act-other-done = 已執行 { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = 失敗：{ $action }
act-thinking-run = 思考中…
act-thinking-done = 思考完成
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n } 個動作

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = 建置輸出
detect-build-consequence = 該專案下次建置時會重新產生，第一次建置會比較慢
detect-deps-title = 專案相依套件（node_modules、venv）
detect-deps-consequence = 在該專案中執行 npm install 或 pip install 即可還原
detect-pkg-cache-title = 套件管理員快取
detect-pkg-cache-consequence = 需要時會重新下載套件
detect-app-cache-title = 瀏覽器與應用程式快取
detect-app-cache-consequence = 應用程式會自行重新建立；請先關閉該應用程式
detect-temp-title = 暫存檔
detect-temp-consequence = 沒有影響；使用中的檔案會被略過
detect-logs-title = 記錄檔
detect-logs-consequence = 只有疑難排解時才會用到
detect-dumps-title = 當機傾印檔
detect-dumps-consequence = 只有要分析舊當機問題的開發人員才需要
detect-old-downloads-title = 「下載」中舊的安裝程式與磁碟映像
detect-old-downloads-consequence = 需要重新安裝時再下載即可
detect-big-old-title = 超過一年未使用的大型檔案
detect-big-old-consequence = 視檔案而定：請逐一確認
detect-extra-copies-title = 看起來是多餘備份的大型檔案
detect-extra-copies-consequence = 每個檔案會保留一份；僅比較了名稱和大小，因此移除前請先開啟檔案確認
detect-last-copies-consequence = 其中一些檔案，Heft 找不到會保留下來的備份；僅比較了名稱和大小，因此移除前請確認你還有另一份備份
detect-old-archives-title = 下載資料夾中的舊壓縮檔
detect-old-archives-consequence = 可能是照片、備份或工作檔案的唯一副本：請先查看內容
detect-win-update-title = 已下載的 Windows 更新
detect-win-update-consequence = Windows 會重新下載仍然需要的更新
detect-recycle-title = 資源回收筒
detect-recycle-title-mac = 垃圾桶
detect-recycle-consequence = 已刪除的檔案將無法再還原
detect-system-files-title = 休眠檔與分頁檔
detect-system-files-consequence = 由系統管理；請在系統設定中縮小它們，切勿直接刪除
detect-models-title = AI 模型權重
detect-models-consequence = 之後必須重新下載模型（通常檔案很大）
detect-vm-title = 虛擬機器與 Docker 磁碟
detect-vm-consequence = 虛擬機器或容器內的所有內容都會遺失
detect-games-title = 遊戲庫
detect-games-consequence = 遊戲必須重新下載；請在遊戲啟動器中解除安裝
detect-old-system-title = 先前的 Windows 安裝
detect-old-system-consequence = 之後就無法回復到先前的 Windows；請使用「磁碟清理」來移除
detect-backups-title = 裝置備份
detect-backups-consequence = 備份會遺失；請保留最新的一份
detect-other-title = 其他

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust 建置輸出
demo-rust-reason = Rust 專案的編譯檔案（Cargo.toml 旁的 target 資料夾）。Cargo 每次建置都會寫入，隨時可以重新產生；增量快取經過數月會不斷變大。
demo-rust-consequence = 下次執行 cargo build 時會重新建置，只有那一次會比較久
demo-tools-title = 工具快取
demo-tools-reason = Python、測試執行器和網頁打包工具的快取。各工具下次執行時會再自行填滿。
demo-tools-consequence = 各工具第一次執行時會稍微慢一點
demo-node-title = Node.js 相依套件
demo-node-reason = JavaScript 專案已安裝的 npm 套件。npm install 可依 package-lock.json 還原，但太舊的專案可能無法順利安裝。
demo-node-consequence = 再次處理該專案前，請先在專案中執行 npm install
demo-venv-title = Python 虛擬環境
demo-venv-reason = 內含專案套件的獨立 Python 環境。可依 requirements 或 pyproject 重新建立，但需要重新下載。
demo-venv-consequence = 用 uv sync 或 pip install -r requirements.txt 重新建立
demo-dist-title = 建置與發行輸出
demo-dist-reason = 這類資料夾通常只放自動產生的檔案，但有時會是發行版本唯一的一份。移除前請先看一下內容。
demo-dist-consequence = 由專案的建置流程重新產生（前提是它仍能建置）
demo-git-title = Git 歷史記錄
demo-git-reason = 每個儲存庫的完整歷史記錄。移除後，所有尚未推送到其他地方的提交都會遺失。
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }：佔此資料夾的 { $share }
demo-summary-build = { $n } 個專案的建置輸出與相依套件，分散在許多資料夾中
demo-largest-label = 最大的檔案
demo-largest-note = 這次掃描中最大的單一檔案。
# $title is a finding's name, $size a size.
demo-tip-first = { $title }：{ $size }。在每個專案中執行 cargo clean 即可釋出。
demo-tip-sort = 切換到「磁碟用量」，就能看到實際佔用磁碟的大小。
demo-status = 正在檢查 AppData 中的快取

## Through what the assistant runs (settings), agents and other API providers
settings-via = 助理的執行方式
settings-via-auto = 自動
settings-via-auto-hint = 優先使用這裡儲存的金鑰；沒有金鑰時，使用已安裝並已登入的 Claude Code 或 Codex。
settings-via-key = API 金鑰
settings-via-detecting = 偵測中…
settings-via-missing = 未安裝
settings-via-signed-out = 未登入
settings-agent-model = 模型
settings-agent-default = 代理程式預設
settings-recommended = 建議
settings-agent-other = 其他模型（按 Enter 使用）
settings-agent-note = 使用您的 { $agent } 訂閱及其額度。Heft 只提供自己的工具和網路搜尋：不執行指令，不存取檔案，不刪除任何內容。
settings-provider = 供應商
settings-provider-custom = 相容 OpenAI
settings-api-base = 位址（基礎 URL），按 Enter 儲存
settings-api-base-bad = 無法使用此位址。請以 https:// 開頭。http:// 位址僅適用於本機和區域網路。
settings-api-base-missing = 請先輸入伺服器位址，例如 http://localhost:11434/v1。
settings-api-model = 模型，按 Enter 儲存
settings-api-key = { $provider } 金鑰
settings-api-key-store-win = 已加密儲存在這個 Windows 使用者帳戶下（DPAPI）；不會再次顯示，也只會傳送給 { $provider }。
settings-api-key-store-mac = 已儲存在 macOS 的鑰匙圈中；不會再次顯示，也只會傳送給 { $provider }。
settings-api-key-store-other = 已儲存在這個使用者的 Heft 資料夾中；只會傳送給 { $provider }。
settings-api-key-checking = 正在向 { $provider } 驗證金鑰…
settings-api-key-rejected = { $provider } 不接受這組金鑰。請移除後貼上正確的金鑰。
settings-api-key-offline = 無法連線到 { $provider } 驗證金鑰，但金鑰已儲存。
settings-api-key-get = 取得 { $provider } 金鑰
err-nokey-agents = 或者安裝 Claude Code 或 Codex 並登入：助理無需金鑰即可使用。
settings-via-unsupported = 不受支援
agent-unsupported = 不支援此 { $agent } 安裝：Heft 無法對其加以限制。請更新它，或在助理設定中選擇其他方式。
settings-models-refresh = 重新整理清單
settings-models-refreshing = 正在重新整理清單…
settings-models-more = 更多模型：{ $n }。在下方搜尋（按 Enter 選擇）
settings-model-use = 使用「{ $name }」
drive-reading = 正在讀取…
drive-unavailable = 目前無法使用
opening-folder = 正在開啟 { $path }…
elev-failed = 系統管理員權限未能啟動。請再試一次
elev-restart = 請重新啟動 Heft 以完成更新，然後再試一次
item-gone = 此項目已不在磁碟上，已從清單中移除
remove-admin-title = 需要系統管理員權限
remove-admin-trash = Windows 不允許 Heft 在沒有系統管理員權限的情況下移除此項目。要以系統管理員身分將其移至資源回收筒嗎？
remove-admin-delete = Windows 不允許 Heft 在沒有系統管理員權限的情況下移除此項目。要以系統管理員身分永久刪除嗎？此動作無法復原。
remove-admin-ok = 以系統管理員身分移除
remove-other-disk = 未移除：此資料夾指向另一個磁碟或系統資料夾，其中的所有內容都會被刪除。Heft 沒有統計其內容
refused-bin-name = 由於此項目或其所在資料夾的名稱，Windows 無法將其放入資源回收筒。要移除它，請按一下滑鼠右鍵並選擇「永久刪除」
refused-shell-name = Windows 無法開啟此項目：其名稱或所在資料夾的名稱以句點或空格結尾，或為系統保留名稱
refused-unclear-name = 名稱包含 Windows 無法處理的字元，或與此處的另一個項目無法區分。未做任何變更
refused-mount = 此資料夾內連接了另一個磁碟：{ $path }。請先中斷連接，否則其中的所有內容都會被刪除
refused-mac-trash = { $error } 如果 macOS 不允許 Heft 移除此項目，請在 Finder 中將其移至垃圾桶
err-setup-title = 助理無法啟動
err-setup-settings = 開啟設定
agent-missing = 在這部電腦上找不到 { $agent }。請安裝並登入後再試一次，或在設定中選擇其他選項。
agent-signed-out = { $agent } 尚未登入。請先開啟 { $agent } 登入一次，然後再試一次，或在設定中選擇其他選項。
snapshot-lost = 資料夾無法使用
snapshot-lost-tip = 無法讀取此資料夾：其所在的磁碟機可能已中斷連接。請連接後按 F5；在此之前顯示的是上次掃描的結果。
remove-size-folder = 佔用磁碟 { $size }，共 { $n } 個檔案
remove-warn-system = 系統和你的程式需要此資料夾。沒有它們可能無法正常運作。
remove-warn-system-file = 此檔案由系統自行管理。請勿手動刪除。
remove-warn-git = 這裡保存著專案的歷史記錄。尚未上傳到其他地方的工作將會遺失。
remove-warn-browser = 此處保存著瀏覽器的書籤、密碼、瀏覽記錄和登入狀態。
remove-warn-installer = 已安裝的程式需要它來修復、更新或解除安裝。
remove-warn-keep = Heft 建議保留此資料夾：仍有程式需要它。
remove-binned = { $size } 已移至資源回收筒。清空資源回收筒後空間才會釋放。
remove-binned-mac = { $size } 已移至垃圾桶。清空垃圾桶後空間才會釋放。
remove-bin-open = 開啟資源回收筒
remove-bin-open-mac = 開啟垃圾桶
remove-bin-refuse = 此項目已在資源回收筒中。請清空資源回收筒以釋放空間。
remove-bin-refuse-mac = 此項目已在垃圾桶中。請清空垃圾桶以釋放空間。
ai-bin-hint = 清空資源回收筒即可釋放這部分空間。
ai-bin-hint-mac = 清空垃圾桶即可釋放這部分空間。
remove-failed = 未移除：{ $total } 項中有 { $n } 項
remove-partial = 其中的部分檔案可能已被刪除（{ $error }）。請重新掃描以查看剩餘內容。
remove-at-least = 至少 { $size }
remove-uncounted-warning = Heft 沒有統計到這裡的全部內容：實際移除的會比顯示的多。
refused-protected = 這是整個磁碟，或者其中包含 Windows、已安裝的程式或使用者設定檔。Heft 不會以系統管理員身分移除它。未做任何變更
remove-admin-needed = 需要系統管理員權限才能移除的項目：{ $n }
remove-admin-continue = 繼續…
remove-failed-internal = 內部錯誤
ai-removing = 正在移除 { $n }/{ $total }…
close-removing = 仍在移除 { $n } 個項目。完成後 Heft 會關閉。再次關閉可立即關閉。
restart-removing = 仍在移除 { $n } 個項目。完成後 Heft 會重新啟動。
