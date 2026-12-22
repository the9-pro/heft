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
unit-auto = 自动
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $y }-{ $m }-{ $d }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s } 秒
# How long ago something happened.
ago-now = 刚刚
ago-min = { $n } 分钟前
ago-hours = { $n } 小时前
ago-days = { $n } 天前

## Common words

# Button in confirmation dialogs.
cancel = 取消
# Tooltip of an × button that closes a panel.
close = 关闭
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = 在文件资源管理器中显示
reveal-finder = 在访达中显示

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = 磁盘
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = 选择文件夹…
toolbar-scan-parent = 扫描上一级文件夹
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = 停止
toolbar-rescan = 重新扫描
toolbar-show-files = 在树中显示文件
toolbar-treemap = 矩形树图
toolbar-findings-only = 仅显示助手的发现
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = 管理员
toolbar-admin-waiting = 等待确认…
toolbar-admin-tip = 无需重启即可读取受保护的文件夹
search-placeholder = 搜索名称

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = 大小
# Space the files really take on the disk (clusters), not their length.
mode-allocated = 占用空间
mode-files = 文件数

# Tabs above the table.
tab-tree = 目录树
tab-top-files = 最大文件
tab-extensions = 扩展名

## Table columns (narrow: about 12 characters)

col-name = 名称
col-size = 大小
col-allocated = 占用空间
col-files = 文件数
col-folders = 文件夹数
# Share of the parent folder, drawn as a bar.
col-percent = 占上级比例
col-percent-tip-size = 占所在文件夹的比例（按大小）
col-percent-tip-allocated = 占所在文件夹的比例（按磁盘占用）
col-percent-tip-files = 占所在文件夹的比例（按文件数量）
col-modified = 修改日期
col-path = 路径
col-extension = 扩展名

table-scanning = 正在扫描…
table-unreadable = 无法读取此文件夹
table-unreadable-hint = 请以管理员身份重试
table-unreadable-hint-mac = 请在“系统设置 › 隐私与安全性”中允许“完全磁盘访问权限”，然后重新扫描
table-no-match = 没有符合搜索条件的项目
table-empty = 此文件夹为空
table-missing = 找不到此文件夹
table-missing-hint = 它可能已被移动或删除，或其所在的驱动器未连接
table-no-findings = 助手没有在这里标记任何内容
# Next to a row while it is being moved to the trash or deleted.
table-deleting = 正在删除…
table-shared-file = 此文件位于磁盘上的多个位置，但只存储一份。其大小只计入其中一处。
panel-after-scan = 扫描结束后可用
panel-empty = 这里没有可显示的内容

## File types (legend of the map, the Extensions tab)

type-video = 视频
type-audio = 音频
type-images = 图片
type-archives = 压缩包
type-documents = 文档
type-code = 代码和文本
type-programs = 程序
type-data = 数据库和磁盘映像
type-models = AI 模型
type-system = 系统
type-other = 其他

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = 聚焦
map-folder = 文件夹
# A block that joins many small files and folders.
map-small-items = 零散项目
map-items = { $n } 个项目
# $share is a percentage like "12.5 %".
map-share = 占地图的 { $share }

## Status bar

status-scanning = 正在扫描
status-stopped = 已停止
status-done = 已完成
# Short labels before numbers: "Files 682,904".
status-files = 文件
status-folders = 文件夹
status-size = 大小
status-allocated = 占用空间
status-system-volumes = macOS 自身还用掉另外 { $size }，用于启动文件和内存。本地快照占用的空间也未计入。
status-time = 用时
# Scan speed.
status-rate = { $n } 个文件/秒
elev-waiting = 等待管理员确认…
elev-queued = 扫描结束后将读取受保护的文件夹
elev-reading = 正在读取受保护的文件夹…
elev-done = 已读取受保护的文件夹
elev-partial = 部分文件夹仍受保护
elev-declined = 管理员权限已被拒绝
# Folders the scan was not allowed to read.
denied-count = { $n } 个文件夹无权访问
denied-hint-mac = 请在“系统设置 › 隐私与安全性”中授予“完全磁盘访问权限”，然后点按此处重新读取
denied-hint-reread = 点击重新读取这些文件夹
denied-hint-admin = 点击以管理员身份读取，无需重启
# Free space of a disk: "120 GB free of 1 TB".
free-of = 可用 { $free }，共 { $total }

## Start screen

start-title = 什么占用了空间？
start-subtitle = 选择磁盘或文件夹，也可以将文件夹拖到这里
start-volumes = 磁盘
start-recent = 最近的文件夹

## Context menu of a row

menu-open = 打开
menu-copy-path = 复制路径
menu-scan-folder = 扫描此文件夹
menu-ask-ai = 就此文件夹询问助手
menu-trash = 移到回收站
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = 移到废纸篓
menu-delete = 永久删除

## Removing files

remove-trash-title = 移到回收站？
remove-trash-title-mac = 移到废纸篓？
remove-delete-title = 永久删除？
# Dialog buttons.
remove-trash-ok = 移到回收站
remove-trash-ok-mac = 移到废纸篓
remove-delete-ok = 删除
remove-cannot-undo = 此操作无法撤销。
remove-self-warning = 其中包含 Heft 本身，删除后 Heft 将无法运行。
remove-shared-note = 其中一些文件也被其他文件夹使用，因此释放的空间可能少于其大小。
remove-last-copy-warning = 据 Heft 所见，高亮项目将不会留下任何副本。
remove-nothing = 没有可删除的项目：这些路径已不在扫描结果中
remove-items = { $n } 个项目
# A notification; $error is the system's message, usually in English.
op-failed = 操作失败：{ $error }
internal-error = 内部错误：{ $error }。Heft 继续运行，详情见 { $log }
crash-closed = Heft 因出错而关闭。详情见 { $log }
crash-no-start = Heft 无法启动：{ $error }。详情见 { $log }
crash-folder-left-out = Heft 在显示 { $folder } 时因出错而关闭，因此已在不打开该文件夹的情况下重新启动。详情见 { $log }
mac-menu-about = 关于 Heft
mac-menu-hide = 隐藏 Heft
mac-menu-hide-others = 隐藏其他
mac-menu-show-all = 全部显示
mac-menu-quit = 退出 Heft
mac-menu-edit = 编辑
mac-menu-undo = 撤销
mac-menu-redo = 重做
mac-menu-cut = 剪切
mac-menu-copy = 拷贝
mac-menu-paste = 粘贴
mac-menu-select-all = 全选
mac-menu-window = 窗口
mac-menu-minimize = 最小化
mac-menu-close = 关闭窗口

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = 快照 · { $age }
snapshot-updating = 正在更新…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = 当前显示的是 { $when } 的快照。
snapshot-refreshing = 后台正在进行新的扫描，完成后将替换此快照。
snapshot-rescan = 重新扫描即可获得最新结果。
snapshot-offer = 已分析的文件夹中的内容发生了变化。要更新分析吗？
# Button.
snapshot-offer-update = 更新

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = 构建 { $build } · 关于与更新
version-new-tip = 有新版本可用：{ $version }
# Small button in the title bar.
version-restart = 有新版本：重启
version-restarting = 正在重新启动…
version-restart-waiting = 删除完成后 Heft 将重新启动…
version-restart-failed = 新版本未能启动：{ $error }。此窗口仍可继续使用。如果下次 Heft 打不开，请从发布页面重新下载。

## About and updates (the window opened by a click on the version)

upd-stable = 正式版
upd-dev-build = 开发版
# $kind is upd-stable or upd-dev-build.
upd-current = 当前版本 { $version } · { $kind }
upd-checking = 正在检查更新…
upd-not-checked = 尚未检查
# $ago is one of the ago-… texts.
upd-last-checked = 上次检查：{ $ago }
upd-check-now = 立即检查
upd-up-to-date = Heft 已是最新版本。
# $error explains why, often in English (network messages).
upd-check-failed = 无法检查更新：{ $error }
upd-check-failing = 上次成功检查更新：{ $ago }。最近一次失败：{ $error }
upd-new-version = 有新版本可用：{ $version }
# $done and $total are sizes.
upd-downloading = 正在下载并验证签名… { $done } / { $total }
upd-installed = 已安装版本 { $version }
upd-replaced = 已安装更新的版本
upd-restart-hint = 重启 Heft 即可运行新版本，并重新打开当前文件夹。
upd-restart = 重启
upd-failed = 更新未能安装
upd-release-page = 发布页面
# Button: download and install the new version.
upd-install = 更新
upd-no-install-build = 当前从构建文件夹运行，请手动下载发布版本。
upd-no-install-readonly = 程序所在文件夹不可写，请手动下载发布版本。
upd-no-install-bundle = 当前并非从 Heft.app 启动，请手动下载发布版本。
upd-no-install = 请手动下载发布版本。
upd-download = 下载
upd-whats-new = Heft { $version } 的新功能
# Small labels above version numbers.
upd-current-label = 当前版本
upd-new-label = 新版本
upd-no-notes = 暂无发布说明。
upd-skip = 跳过此版本
upd-skipped = 已跳过：此版本不会在版本号旁显示提示点
upd-auto = 自动检查更新
upd-build = 构建 { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = 公钥无效：{ $error }
upd-err-signature = 签名无效：{ $error }
upd-err-signature-text = 签名无效：不是文本
upd-err-verify = 签名不匹配：{ $error }
upd-err-manifest = 发布清单无效：{ $error }
upd-err-manifest-other = 发布清单的签名对应的是另一个文件
upd-err-address = 意外的下载地址 { $url }
upd-err-file-other = 该文件的签名对应的是另一个文件
upd-err-too-large = 文件大小超出发布清单中的记载
upd-err-size = 已下载 { $got } 字节，应为 { $want } 字节
upd-err-checksum = SHA-256 校验和不匹配
upd-err-no-build = 此发布版本没有适用于这台电脑的构建
upd-err-move-old = 无法移开正在运行的副本：{ $error }
upd-err-move-new = 无法放置新版本：{ $error }
upd-err-archive = 下载的压缩包中不包含 Heft.app
# The interface language picker.
lang-label = 语言
# First item of the list: follow the system. $name is that language's own name.
lang-system = 跟随系统（{ $name }）
mcp-connect-title = 连接到你的 AI 智能体
mcp-connect-hint = 让 Claude Code、Codex 等智能体读取 Heft 的扫描结果。复制设置文本，粘贴到你的智能体中。
mcp-connect-copy = 复制设置文本
mcp-connect-copied = 已复制。粘贴到智能体的对话中，它会自行连接 Heft。

## The assistant: verdicts (how safe removing something is)

verdict-safe = 安全
verdict-probably-safe = 基本安全
# Needs the person to look before deciding.
verdict-review = 请先检查
verdict-keep = 保留
# Heading of the group of findings shown only to explain them.
ai-group-keep = 保持原样

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · 出错
ai-chip-freeable = AI · { $size }
ai-offline-tip = 助手不可用。点击打开发现面板
# Title of the panel with the assistant's findings.
ai-insights = 发现
ai-chat = 对话
ai-thinking = 思考中
# Tool calls made so far in this answer.
ai-steps = { $n } 个步骤
ai-stop = 停止
ai-can-free = 可释放
ai-nothing-yet = 目前还没有标记任何内容。助手会查看本次扫描，并建议哪些内容可以安全删除；它本身绝不会删除任何东西。
# Main button: the standard analysis.
ai-analyze = 分析此磁盘
ai-analyze-via = 通过 { $via } 工作。它读取的文件夹和文件名会发送到那里。
# Under the big number of what can be freed.
ai-safe-and-probably = 安全和基本安全的内容
ai-what-takes = 空间都被什么占用了
ai-selected = 已选 { $n } 项
ai-trash-selected = 移到回收站…
ai-trash-selected-mac = 移到废纸篓…
# Card of one finding.
ai-card-folders = { $n } 个文件夹
ai-card-after = 删除后：
ai-card-more = 另有 { $n } 个较小项
ai-card-read-more = 更多
ai-card-less = 收起
ai-card-show = 显示
ai-card-ask = 询问助手
ai-card-hide = 隐藏
ai-group-hidden = 已隐藏
ai-card-restore = 重新显示
# Status texts.
ai-status-offline = 助手不可用
ai-status-starting = 正在启动助手
ai-status-nokey = 请在助手设置中添加 DeepSeek API 密钥
ai-status-nokey-api = 请在助手设置中添加 { $provider } 密钥
ai-waiting = 助手就绪后立即开始
ai-status-failed = 回答失败

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = 哪些内容可以删除？
ask-space = 什么占用的空间最多？
ask-what-folder = 这个文件夹是什么？
ask-folder = 这个文件夹是什么？其中有哪些可以删除？
# $title is the name of a finding.
ask-group = 请详细介绍“{ $title }”这一组：里面有什么？删除后会怎样？

## The assistant: chat

chat-placeholder = 向助手提问…
chat-placeholder-queue = 可以先输入，将在回答结束后发送…
chat-untitled = 未命名对话
chat-new = 新对话
chat-settings = 助手设置
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = 助手设置 · 记忆 { $pct }%
chat-jump-latest = 跳到最新
chat-opening = 正在打开对话…
chat-intro-title = 有什么可以帮您？
chat-intro-body = 助手能看到本次扫描的结果：文件夹大小、文件类型和存放时间。它只提供建议，删除始终由您自己点击。
chat-queue-held = 已排队但未发送：回答已被停止
chat-queue-unsent = 已排队，尚未发送
chat-queue-waiting = 已排队：将在回答结束后发送
chat-send = 发送
# Small button: put the queued message into the running answer.
chat-queue-now = 立即
chat-queue-now-tip = 加入当前回答
chat-send-tip = 发送（Enter）；Shift+Enter 换行
chat-copied = 已复制
chat-stopped = 已停止
chat-compacting = 正在精简对话记忆…
chat-compacted = 对话记忆已精简
chat-compact-failed = 无法精简对话记忆
chat-not-saved = 尚未保存（{ $error }）。Heft 会继续尝试。若现在关闭，此对话或新密钥可能会丢失。
chat-open-failed = 无法打开此对话：{ $error }
chat-open-elsewhere = 此对话已在另一个 Heft 窗口中打开。请在那里继续。
chat-changed-elsewhere = 此对话已在另一个 Heft 窗口中继续。请重新启动 Heft 以在此打开。
# Labels in the developer details of a tool call.
chat-tool = 工具
chat-request = 请求
chat-result = 结果
chat-no-result = （无结果）
chat-running = 运行中…
# Error cards in the chat.
err-nokey-title = 助手需要 DeepSeek 密钥
err-nokey-body = 请将密钥粘贴到助手设置中，它会加密保存在当前用户名下。
err-nokey-action = 添加密钥
err-network-title = 无法连接 DeepSeek
err-network-body = 请求未能送达。请检查网络连接后重试。
err-other-title = 出了点问题
err-other-body = 助手未能完成此次回答。
err-retry = 重试
err-details = 开发者详情
err-hide-details = 隐藏详情
err-provider-any = AI 服务商
err-nokey-title-api = 助手需要 { $provider } 密钥
err-key-refused-title = { $provider } 不接受此密钥
err-key-refused-body = 请在助手设置中粘贴正确的密钥。
err-balance-title = { $provider }：账户余额不足
err-balance-body = 请在服务商网站上为账户充值，然后重试。
err-balance-action = 充值
err-limit-title = { $who } 暂时无法回答
err-limit-body = 额度已用完，或服务繁忙。请稍等片刻再试。
err-network-title-api = 无法连接 { $provider }
err-signin-title = { $agent } 需要你重新登录
err-signin-body = 请打开 { $agent }，登录后再试。
err-agent-title = { $agent } 无法回答

## The assistant: list of chats and settings

chats-title = 对话
chats-removed = 对话已从列表中移除
chats-undo = 撤销
chats-empty = 还没有对话
chats-busy = 回答结束后才能打开其他对话
settings-key = DeepSeek 密钥
settings-key-store-win = 已为当前 Windows 用户加密保存（DPAPI）；不会再次显示，也不会发送到 DeepSeek 以外的任何地方。
settings-key-store-mac = 已保存在 macOS 钥匙串中；不会再次显示，也不会发送到 DeepSeek 以外的任何地方。
settings-key-store-other = 已保存在当前用户的 Heft 数据文件夹中；不会发送到 DeepSeek 以外的任何地方。
# Followed by the last four characters of the key.
settings-key-saved = 密钥已保存
settings-key-remove = 移除密钥
settings-key-save = 保存
settings-starting = 助手正在启动…
settings-key-checking = 正在向 DeepSeek 验证密钥…
settings-key-ok = 密钥有效。
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = 密钥有效。余额：{ $balance }
settings-key-rejected = DeepSeek 不接受此密钥。请移除后粘贴正确的密钥。
settings-key-offline = 无法连接 DeepSeek 验证密钥，但密钥已保存。
settings-key-no-balance = 密钥有效，但账户余额不足（{ $balance }）。请充值，否则提问会失败。
settings-key-not-stored = 无法保存密钥：{ $error }
settings-key-unreadable = 无法读取之前保存的密钥。请重新粘贴。
settings-key-change-lost = 对 API 密钥的最后一次更改未能保存（{ $error }），Heft 关闭后将丢失。请打开助手设置，删除密钥后重新输入。如果 macOS 请求访问钥匙串，请允许。
settings-key-none = 无需密钥即可使用
settings-key-optional = 如果服务器不需要密钥，请留空。
settings-engine-failed = 助手的这一部分未能启动，因此现在无法使用密钥。请重新启动 Heft 再试。{ $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = 前往 platform.deepseek.com 获取密钥
settings-model = 模型
# How long the model thinks before answering.
settings-reasoning = 推理强度
effort-default = 默认
effort-off = 关闭
effort-low = 低
effort-high = 高
effort-max = 最高
settings-actions = 操作
settings-details = 始终显示详情（请求和结果）
settings-memory = 记忆
# $pct is a whole number of percent.
settings-memory-used = 当前对话已用 { $pct }%
settings-memory-hint = 记忆用满后，助手会自动精简对话。

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = 正在查看磁盘整体情况
act-overview-done = 已查看磁盘整体情况
act-list-run = 正在查看 { $path } 的内容
act-list-done = 已查看 { $path } 的内容
act-describe-run = 正在研究 { $path }
act-describe-done = 已研究 { $path }
act-find-run = 正在查找 { $what }
act-find-done = 已查找 { $what }
act-find-files-run = 正在查找文件
act-find-files-done = 已查找文件
act-detect-run = 正在检查缓存、构建产物和临时文件
act-detect-done = 已检查缓存、构建产物和临时文件
act-query-run = 正在统计扫描结果
act-query-done = 已统计扫描结果
act-look-run = 正在查看 { $path } 的地图
act-look-done = 已查看 { $path } 的地图
act-look-disk-run = 正在查看磁盘地图
act-look-disk-done = 已查看磁盘地图
act-image-run = 正在研究图片
act-image-done = 已研究图片
act-apps-run = 正在检查已安装的程序
act-apps-done = 已检查已安装的程序
act-web-search-run = 正在联网搜索：“{ $query }”
act-web-search-done = 已联网搜索：“{ $query }”
act-web-read-run = 正在阅读 { $host }
act-web-read-done = 已阅读 { $host }
act-flag-run = 正在标记：{ $title }
act-flag-done = 已标记：{ $title }
act-unflag-run = 正在取消标记：{ $title }
act-unflag-done = 已取消标记：{ $title }
act-highlight-run = 正在突出显示 { $path }
act-highlight-done = 已突出显示 { $path }
act-summary-run = 正在撰写总结
act-summary-done = 已撰写总结
act-tip-run = 正在撰写提示
act-tip-done = 已留下提示
act-clear-run = 正在清除我的标记
act-clear-done = 已清除我的标记
act-skill-run = 正在打开磁盘分析指南
act-skill-done = 已打开磁盘分析指南
act-read-run = 正在读取文件
act-read-done = 已读取文件
# $name is a tool's technical name.
act-other-run = 处理中…
act-other-done = 已运行 { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = 失败：{ $action }
act-thinking-run = 思考中…
act-thinking-done = 已思考
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n } 个操作

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = 构建产物
detect-build-consequence = 该项目下次构建时会重新生成，首次构建会慢一些
detect-deps-title = 项目依赖（node_modules、venv）
detect-deps-consequence = 在对应项目中运行 npm install 或 pip install 即可恢复
detect-pkg-cache-title = 包管理器缓存
detect-pkg-cache-consequence = 需要时会重新下载软件包
detect-app-cache-title = 浏览器和应用缓存
detect-app-cache-consequence = 应用会自动重建；请先关闭应用
detect-temp-title = 临时文件
detect-temp-consequence = 没有影响；正在使用的文件会被跳过
detect-logs-title = 日志文件
detect-logs-consequence = 仅在排查问题时才需要
detect-dumps-title = 崩溃转储
detect-dumps-consequence = 只有开发人员分析旧的崩溃问题时才需要
detect-old-downloads-title = “下载”文件夹中的旧安装程序和磁盘映像
detect-old-downloads-consequence = 需要重新安装时再下载即可
detect-big-old-title = 超过一年未改动的大文件
detect-big-old-consequence = 因文件而异：请逐个检查
detect-extra-copies-title = 看起来是多余副本的大文件
detect-extra-copies-consequence = 每个文件会保留一份；仅比较了名称和大小，因此删除前请先打开文件确认
detect-last-copies-consequence = 其中一些文件，Heft 没有找到会保留下来的副本；仅比较了名称和大小，因此删除前请确认你还有另一份副本
detect-old-archives-title = 下载文件夹中的旧压缩包
detect-old-archives-consequence = 可能是照片、备份或工作文件的唯一副本：请先查看内容
detect-win-update-title = 已下载的 Windows 更新
detect-win-update-consequence = Windows 会重新下载仍然需要的更新
detect-recycle-title = 回收站
detect-recycle-title-mac = 废纸篓
detect-recycle-consequence = 删除的文件将无法再恢复
detect-system-files-title = 休眠文件和页面文件
detect-system-files-consequence = 由系统管理；请在系统设置中调小，切勿直接删除
detect-models-title = AI 模型权重
detect-models-consequence = 需要重新下载模型（往往多达数 GB 甚至更多）
detect-vm-title = 虚拟机和 Docker 磁盘
detect-vm-consequence = 虚拟机或容器中的所有内容都会丢失
detect-games-title = 游戏库
detect-games-consequence = 游戏需要重新下载；请在游戏平台客户端中卸载
detect-old-system-title = 旧的 Windows 安装
detect-old-system-consequence = 将无法再回退到旧版 Windows；请使用“磁盘清理”删除
detect-backups-title = 设备备份
detect-backups-consequence = 备份会丢失；请保留最新的一份
detect-other-title = 其他

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust 构建产物
demo-rust-reason = Rust 项目的编译文件（Cargo.toml 旁边的 target 文件夹）。Cargo 每次构建都会写入，随时可以重新生成；增量缓存会随时间不断膨胀。
demo-rust-consequence = 下次运行 cargo build 时会重新生成，只是这一次耗时更长
demo-tools-title = 工具缓存
demo-tools-reason = Python、测试工具和前端打包工具的缓存。各个工具下次运行时会重新生成。
demo-tools-consequence = 每个工具首次运行时会稍慢一点
demo-node-title = Node.js 依赖
demo-node-reason = JavaScript 项目已安装的 npm 包。npm install 可以根据 package-lock.json 恢复它们，但较旧的项目可能已无法正常安装。
demo-node-consequence = 再次使用该项目前，请先在项目中运行 npm install
demo-venv-title = Python 虚拟环境
demo-venv-reason = 存放项目依赖包的独立 Python 环境。可以根据 requirements 或 pyproject 重新创建，代价是需要重新下载。
demo-venv-consequence = 可用 uv sync 或 pip install -r requirements.txt 重新创建
demo-dist-title = 构建和发布产物
demo-dist-reason = 这类文件夹通常存放生成的文件，但有时也是某个发布版本的唯一副本。删除前请先看一看里面有什么。
demo-dist-consequence = 由项目的构建流程重新生成（前提是它仍能正常构建）
demo-git-title = Git 历史记录
demo-git-reason = 每个仓库的完整历史。删除后，所有尚未推送到别处的提交都会丢失。
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }：占此文件夹的 { $share }
demo-summary-build = { $n } 个项目的构建产物和依赖，分散在许多文件夹中
demo-largest-label = 最大的文件
demo-largest-note = 本次扫描中最大的单个文件。
# $title is a finding's name, $size a size.
demo-tip-first = { $title }：{ $size }。在每个项目中运行 cargo clean 即可释放。
demo-tip-sort = 切换到“占用空间”，可以看到磁盘上实际被占用的空间。
demo-status = 正在检查 AppData 中的缓存

## Through what the assistant runs (settings), agents and other API providers
settings-via = 助手运行方式
settings-via-auto = 自动
settings-via-auto-hint = 优先使用此处保存的密钥；没有密钥时，使用已安装并已登录的 Claude Code 或 Codex。
settings-via-key = API 密钥
settings-via-detecting = 检测中…
settings-via-missing = 未安装
settings-via-signed-out = 未登录
settings-agent-model = 模型
settings-agent-default = 智能体默认
settings-recommended = 推荐
settings-agent-other = 其他模型（按 Enter 使用）
settings-agent-note = 使用您的 { $agent } 订阅及其额度。Heft 只提供自己的工具和网络搜索：不执行命令，不访问文件，不删除任何内容。
settings-provider = 提供商
settings-provider-custom = 兼容 OpenAI
settings-api-base = 地址（基础 URL），按 Enter 保存
settings-api-base-bad = 无法使用此地址。请以 https:// 开头。http:// 地址只适用于本机和本地网络。
settings-api-base-missing = 请先输入服务器地址，例如 http://localhost:11434/v1。
settings-api-model = 模型，按 Enter 保存
settings-api-key = { $provider } 密钥
settings-api-key-store-win = 已为当前 Windows 用户加密保存（DPAPI）；不会再次显示，也不会发送到 { $provider } 以外的任何地方。
settings-api-key-store-mac = 已保存在 macOS 钥匙串中；不会再次显示，也不会发送到 { $provider } 以外的任何地方。
settings-api-key-store-other = 已保存在当前用户的 Heft 数据文件夹中；不会发送到 { $provider } 以外的任何地方。
settings-api-key-checking = 正在向 { $provider } 验证密钥…
settings-api-key-rejected = { $provider } 不接受此密钥。请移除后粘贴正确的密钥。
settings-api-key-offline = 无法连接 { $provider } 验证密钥，但密钥已保存。
settings-api-key-get = 获取 { $provider } 密钥
err-nokey-agents = 或者安装 Claude Code 或 Codex 并登录：助手无需密钥即可使用。
settings-via-unsupported = 不受支持
agent-unsupported = 不支持此 { $agent } 安装：Heft 无法对其加以限制。请更新它，或在助手设置中选择其他方式。
settings-models-refresh = 刷新列表
settings-models-refreshing = 正在刷新列表…
settings-models-more = 更多模型：{ $n }。在下方搜索（按 Enter 选择）
settings-model-use = 使用“{ $name }”
drive-reading = 正在读取…
drive-unavailable = 暂时不可用
opening-folder = 正在打开 { $path }…
elev-failed = 管理员权限未能启动。请重试
elev-restart = 请重新启动 Heft 以完成更新，然后重试
item-gone = 此项目已不在磁盘上，已从列表中移除
remove-admin-title = 需要管理员权限
remove-admin-trash = Windows 不允许 Heft 在没有管理员权限的情况下删除此项目。要以管理员身份将其移到回收站吗？
remove-admin-delete = Windows 不允许 Heft 在没有管理员权限的情况下删除此项目。要以管理员身份永久删除吗？此操作无法撤销。
remove-admin-ok = 以管理员身份删除
remove-other-disk = 未删除：此文件夹指向另一个磁盘或系统文件夹，其中的所有内容都会被删除。Heft 没有统计其内容
refused-bin-name = 由于此项目或其所在文件夹的名称，Windows 无法将其放入回收站。要删除它，请右键单击并选择“永久删除”
refused-shell-name = Windows 无法打开此项目：其名称或所在文件夹的名称以点或空格结尾，或被系统保留
refused-unclear-name = 名称包含 Windows 无法处理的字符，或与此处的另一个项目无法区分。未做任何更改
refused-mount = 此文件夹内连接了另一个磁盘：{ $path }。请先断开它，否则其中的所有内容都会被删除
refused-mac-trash = { $error } 如果 macOS 不允许 Heft 删除此项目，请在访达中将其移到废纸篓
err-setup-title = 助手无法启动
err-setup-settings = 打开设置
agent-missing = 在此电脑上找不到 { $agent }。请安装并登录后重试，或在设置中选择其他选项。
agent-signed-out = { $agent } 尚未登录。请先打开 { $agent } 登录一次，然后重试，或在设置中选择其他选项。
snapshot-lost = 文件夹不可用
snapshot-lost-tip = 无法读取此文件夹：其所在的驱动器可能已断开。请连接后按 F5；在此之前显示的是上次扫描的结果。
remove-size-folder = 占用磁盘 { $size }，共 { $n } 个文件
remove-warn-system = 系统和你的程序需要此文件夹。没有它们可能无法正常运行。
remove-warn-system-file = 此文件由系统自行管理。请勿手动删除。
remove-warn-git = 这里保存着项目的历史记录。尚未上传到别处的工作将会丢失。
remove-warn-browser = 此处保存着浏览器的书签、密码、历史记录和登录状态。
remove-warn-installer = 已安装的程序需要它来修复、更新或卸载。
remove-warn-keep = Heft 建议保留此文件夹：仍有程序需要它。
remove-binned = { $size } 已移到回收站。清空回收站后空间才会释放。
remove-binned-mac = { $size } 已移到废纸篓。清空废纸篓后空间才会释放。
remove-bin-open = 打开回收站
remove-bin-open-mac = 打开废纸篓
remove-bin-refuse = 此项目已在回收站中。请清空回收站以释放空间。
remove-bin-refuse-mac = 此项目已在废纸篓中。请清空废纸篓以释放空间。
ai-bin-hint = 清空回收站即可释放这部分空间。
ai-bin-hint-mac = 清空废纸篓即可释放这部分空间。
remove-failed = 未删除：{ $total } 项中有 { $n } 项
remove-partial = 其中的部分文件可能已被删除（{ $error }）。请重新扫描以查看剩余内容。
remove-at-least = 至少 { $size }
remove-uncounted-warning = Heft 没有统计到这里的全部内容：实际删除的会比显示的多。
refused-protected = 这是整个磁盘，或者其中包含 Windows、已安装的程序或用户配置文件。Heft 不会以管理员身份删除它。未做任何更改
remove-admin-needed = 需要管理员权限才能删除的项目：{ $n }
remove-admin-continue = 继续…
remove-failed-internal = 内部错误
ai-removing = 正在删除 { $n }/{ $total }…
close-removing = 仍在删除 { $n } 项。完成后 Heft 将关闭。再次关闭可立即关闭。
restart-removing = 仍在删除 { $n } 项。完成后 Heft 将重新启动。
