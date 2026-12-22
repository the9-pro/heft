### Heft — 日本語。キーとコメントは en.ftl と同じ。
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
seconds = { $s }秒
# How long ago something happened.
ago-now = たった今
ago-min = { $n }分前
ago-hours = { $n }時間前
ago-days = { $n }日前

## Common words

# Button in confirmation dialogs.
cancel = キャンセル
# Tooltip of an × button that closes a panel.
close = 閉じる
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = エクスプローラーで表示
reveal-finder = Finder で表示

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = ドライブ
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = フォルダーを選択…
toolbar-scan-parent = 親フォルダーをスキャン
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = 停止
toolbar-rescan = 再スキャン
toolbar-show-files = ツリーにファイルを表示
toolbar-treemap = ツリーマップ
toolbar-findings-only = アシスタントの検出項目のみ表示
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = 管理者
toolbar-admin-waiting = 承認を待っています…
toolbar-admin-tip = 再起動せずに保護されたフォルダーを読み取る
search-placeholder = 名前を検索

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = サイズ
# Space the files really take on the disk (clusters), not their length.
mode-allocated = ディスク上
mode-files = ファイル数

# Tabs above the table.
tab-tree = ツリー
tab-top-files = 大きいファイル
tab-extensions = 拡張子

## Table columns (narrow: about 12 characters)

col-name = 名前
col-size = サイズ
col-allocated = ディスク上
col-files = ファイル数
col-folders = フォルダー数
# Share of the parent folder, drawn as a bar.
col-percent = 親内の割合
col-percent-tip-size = 所属フォルダーに占める割合 (サイズ基準)
col-percent-tip-allocated = 所属フォルダーに占める割合 (ディスク使用量基準)
col-percent-tip-files = 所属フォルダーに占める割合 (ファイル数基準)
col-modified = 更新日時
col-path = パス
col-extension = 拡張子

table-scanning = スキャン中…
table-unreadable = このフォルダーを読み取れませんでした
table-unreadable-hint = 管理者として再試行してください
table-unreadable-hint-mac = システム設定 › プライバシーとセキュリティ で「フルディスクアクセス」を許可してから、もう一度スキャンしてください
table-no-match = 検索に一致する項目はありません
table-empty = このフォルダーは空です
table-missing = このフォルダーが見つかりません
table-missing-hint = 移動または削除されたか、ドライブが接続されていない可能性があります
table-no-findings = アシスタントがここにマークした項目はありません
# Next to a row while it is being moved to the trash or deleted.
table-deleting = 削除中…
table-shared-file = このファイルはディスク上の複数の場所にありますが、実体は 1 つだけです。サイズはそのうち 1 か所にだけ計上されます。
panel-after-scan = スキャン完了後に利用できます
panel-empty = 表示する項目はありません

## File types (legend of the map, the Extensions tab)

type-video = ビデオ
type-audio = オーディオ
type-images = 画像
type-archives = アーカイブ
type-documents = ドキュメント
type-code = コードとテキスト
type-programs = プログラム
type-data = データベースとディスク
type-models = AI モデル
type-system = システム
type-other = その他

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = 強調表示
map-folder = フォルダー
# A block that joins many small files and folders.
map-small-items = 小さい項目
map-items = { $n }個の項目
# $share is a percentage like "12.5 %".
map-share = マップ全体の { $share }

## Status bar

status-scanning = スキャン中
status-stopped = 停止しました
status-done = 完了
# Short labels before numbers: "Files 682,904".
status-files = ファイル
status-folders = フォルダー
status-size = サイズ
status-allocated = ディスク上
status-system-volumes = macOS 自体が、起動用ファイルとメモリのためにさらに { $size } を使用しています。ローカルスナップショットが占める容量も含まれていません。
status-time = 時間
# Scan speed.
status-rate = { $n } ファイル/秒
elev-waiting = 管理者の承認を待っています…
elev-queued = スキャン完了後に保護されたフォルダーを読み取ります
elev-reading = 保護されたフォルダーを読み取っています…
elev-done = 保護されたフォルダーを読み取りました
elev-partial = 保護されたままのフォルダーがあります
elev-declined = 管理者権限が許可されませんでした
# Folders the scan was not allowed to read.
denied-count = アクセス不可 { $n } 件
denied-hint-mac = システム設定 › プライバシーとセキュリティ › フルディスクアクセスで Heft を許可してから、クリックしてこれらのフォルダーを再度読み取ります
denied-hint-reread = クリックしてこれらのフォルダーを再度読み取る
denied-hint-admin = クリックすると、再起動せずに管理者として読み取ります
# Free space of a disk: "120 GB free of 1 TB".
free-of = 空き { $free } / { $total }

## Start screen

start-title = 何が容量を使っていますか？
start-subtitle = ディスクまたはフォルダーを選択するか、ここにドロップしてください
start-volumes = ディスク
start-recent = 最近使ったフォルダー

## Context menu of a row

menu-open = 開く
menu-copy-path = パスをコピー
menu-scan-folder = このフォルダーをスキャン
menu-ask-ai = このフォルダーについてアシスタントに質問
menu-trash = ごみ箱に移動
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = ゴミ箱に移動
menu-delete = 完全に削除

## Removing files

remove-trash-title = ごみ箱に移動しますか？
remove-trash-title-mac = ゴミ箱に移動しますか？
remove-delete-title = 完全に削除しますか？
# Dialog buttons.
remove-trash-ok = ごみ箱に移動
remove-trash-ok-mac = ゴミ箱に移動
remove-delete-ok = 削除
remove-cannot-undo = この操作は元に戻せません。
remove-self-warning = Heft 自身が含まれています。削除すると Heft は動作しなくなります。
remove-shared-note = これらのファイルの一部は他のフォルダーからも使われているため、解放される容量がサイズより小さくなる場合があります。
remove-last-copy-warning = Heft が確認できる範囲では、強調表示された項目のコピーは残りません。
remove-nothing = 削除するものがありません。これらのパスはスキャン結果に存在しません
remove-items = { $n }個の項目
# A notification; $error is the system's message, usually in English.
op-failed = 失敗しました: { $error }
internal-error = 内部エラー: { $error }。Heft はそのまま動作します。詳細は { $log }
crash-closed = エラーのため Heft を終了しました。詳細は { $log } を参照してください
crash-no-start = Heft を起動できませんでした: { $error }。詳細は { $log } を参照してください
crash-folder-left-out = { $folder } の表示中にエラーが発生して Heft が終了したため、そのフォルダーを開かずに起動しました。詳細は { $log } を参照してください
mac-menu-about = Heft について
mac-menu-hide = Heft を隠す
mac-menu-hide-others = ほかを隠す
mac-menu-show-all = すべてを表示
mac-menu-quit = Heft を終了
mac-menu-edit = 編集
mac-menu-undo = 取り消す
mac-menu-redo = やり直す
mac-menu-cut = 切り取り
mac-menu-copy = コピー
mac-menu-paste = ペースト
mac-menu-select-all = すべてを選択
mac-menu-window = ウインドウ
mac-menu-minimize = 最小化
mac-menu-close = ウインドウを閉じる

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = スナップショット · { $age }
snapshot-updating = 更新中…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = { $when } のスナップショットを表示しています。
snapshot-refreshing = 最新のスキャンをバックグラウンドで実行し、完了すると置き換えます。
snapshot-rescan = 再スキャンすると最新の状態になります。
snapshot-offer = 分析したフォルダーの内容が、その後ディスク上で変更されました。分析を更新しますか？
# Button.
snapshot-offer-update = 更新

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = ビルド { $build } · バージョン情報とアップデート
version-new-tip = 新しいバージョンがあります: { $version }
# Small button in the title bar.
version-restart = 新バージョンあり: 再起動
version-restarting = 再起動しています…
version-restart-waiting = 削除が終わったら Heft を再起動します…
version-restart-failed = 新しいバージョンを起動できませんでした: { $error }。このウィンドウはそのまま使えます。次回 Heft が開かない場合は、リリースページからもう一度ダウンロードしてください。

## About and updates (the window opened by a click on the version)

upd-stable = 安定版
upd-dev-build = 開発ビルド
# $kind is upd-stable or upd-dev-build.
upd-current = 現在のバージョン { $version } · { $kind }
upd-checking = アップデートを確認中…
upd-not-checked = 未確認
# $ago is one of the ago-… texts.
upd-last-checked = 最終確認: { $ago }
upd-check-now = 今すぐ確認
upd-up-to-date = Heft は最新です。
# $error explains why, often in English (network messages).
upd-check-failed = アップデートを確認できませんでした: { $error }
upd-check-failing = 最後に更新確認に成功した時刻: { $ago }。直近の確認は失敗しました: { $error }
upd-new-version = 新しいバージョンがあります: { $version }
# $done and $total are sizes.
upd-downloading = ダウンロードして署名を確認中… { $done } / { $total }
upd-installed = バージョン { $version } をインストールしました
upd-replaced = より新しいバージョンがすでにインストールされています
upd-restart-hint = Heft を再起動すると反映されます。同じフォルダーが再び開きます。
upd-restart = 再起動
upd-failed = アップデートをインストールできませんでした
upd-release-page = リリースページ
# Button: download and install the new version.
upd-install = アップデート
upd-no-install-build = ビルドフォルダーから起動しています。リリースを手動でダウンロードしてください。
upd-no-install-readonly = プログラムのフォルダーに書き込めません。リリースを手動でダウンロードしてください。
upd-no-install-bundle = Heft.app から起動していません。リリースを手動でダウンロードしてください。
upd-no-install = リリースを手動でダウンロードしてください。
upd-download = ダウンロード
upd-whats-new = Heft { $version } の新機能
# Small labels above version numbers.
upd-current-label = 現在のバージョン
upd-new-label = 新しいバージョン
upd-no-notes = リリースノートはありません。
upd-skip = このバージョンをスキップ
upd-skipped = スキップしました。このリリースの通知マークはバージョン表示に付きません
upd-auto = アップデートを自動的に確認する
upd-build = ビルド { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = 公開鍵が正しくありません: { $error }
upd-err-signature = 署名が正しくありません: { $error }
upd-err-signature-text = 署名が正しくありません: テキストではありません
upd-err-verify = 署名が一致しません: { $error }
upd-err-manifest = リリース情報が正しくありません: { $error }
upd-err-manifest-other = リリース情報の署名が別のファイル用です
upd-err-address = 想定外のダウンロード先: { $url }
upd-err-file-other = ファイルの署名が別のファイル用です
upd-err-too-large = ファイルがリリース情報の記載より大きくなっています
upd-err-size = { $got } バイトをダウンロードしましたが、想定は { $want } バイトです
upd-err-checksum = SHA-256 チェックサムが一致しません
upd-err-no-build = このリリースにはこのコンピューター用のビルドがありません
upd-err-move-old = 実行中のコピーを移動できませんでした: { $error }
upd-err-move-new = 新しいバージョンを配置できませんでした: { $error }
upd-err-archive = ダウンロードしたアーカイブに Heft.app が含まれていません
# The interface language picker.
lang-label = 言語
# First item of the list: follow the system. $name is that language's own name.
lang-system = システム ({ $name })
mcp-connect-title = AIエージェントに接続
mcp-connect-hint = Claude Code、Codexなどのエージェントが Heft のスキャン結果を読めるようになります。設定用テキストをコピーして、お使いのエージェントに貼り付けてください。
mcp-connect-copy = 設定用テキストをコピー
mcp-connect-copied = コピーしました。エージェントのチャットに貼り付けてください。Heft には自動で接続されます。

## The assistant: verdicts (how safe removing something is)

verdict-safe = 安全
verdict-probably-safe = ほぼ安全
# Needs the person to look before deciding.
verdict-review = 要確認
verdict-keep = 残す
# Heading of the group of findings shown only to explain them.
ai-group-keep = そのままにする

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · エラー
ai-chip-freeable = AI · { $size }
ai-offline-tip = アシスタントを利用できません。クリックして検出項目パネルを開きます
# Title of the panel with the assistant's findings.
ai-insights = 検出項目
ai-chat = チャット
ai-thinking = 考え中
# Tool calls made so far in this answer.
ai-steps = { $n }ステップ
ai-stop = 停止
ai-can-free = 解放できる容量
ai-nothing-yet = まだ検出項目はありません。アシスタントはこのスキャン結果を調べ、安全に削除できるものを提案します。自分では何も削除しません。
# Main button: the standard analysis.
ai-analyze = このディスクを分析
ai-analyze-via = { $via } 経由で動作します。読み取ったフォルダー名とファイル名はそこに送信されます。
# Under the big number of what can be freed.
ai-safe-and-probably = 安全・ほぼ安全
ai-what-takes = 容量を使っているもの
ai-selected = { $n }件を選択中
ai-trash-selected = ごみ箱に移動…
ai-trash-selected-mac = ゴミ箱に移動…
# Card of one finding.
ai-card-folders = { $n }個のフォルダー
ai-card-after = 削除後:
ai-card-more = ほか { $n }件
ai-card-read-more = もっと見る
ai-card-less = 閉じる
ai-card-show = 表示
ai-card-ask = アシスタントに質問
ai-card-hide = 非表示
ai-group-hidden = 非表示
ai-card-restore = もう一度表示
# Status texts.
ai-status-offline = アシスタントを利用できません
ai-status-starting = アシスタントを起動中
ai-status-nokey = アシスタントの設定で DeepSeek API キーを追加してください
ai-status-nokey-api = アシスタントの設定で { $provider } キーを追加してください
ai-waiting = アシスタントの準備ができ次第、開始します
ai-status-failed = 回答に失敗しました

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = 削除しても大丈夫なものは何ですか？
ask-space = 一番容量を使っているのは何ですか？
ask-what-folder = このフォルダーは何ですか？
ask-folder = このフォルダーは何ですか？中身は削除できますか？
# $title is the name of a finding.
ask-group = 「{ $title }」について詳しく教えてください。何が入っていて、削除するとどうなりますか？

## The assistant: chat

chat-placeholder = アシスタントに質問…
chat-placeholder-queue = 入力すると、回答のあとに送信されます…
chat-untitled = 無題のチャット
chat-new = 新しいチャット
chat-settings = アシスタントの設定
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = アシスタントの設定 · メモリ { $pct }%
chat-jump-latest = 最新へ移動
chat-opening = チャットを開いています…
chat-intro-title = どのようなご用件ですか？
chat-intro-body = アシスタントは、このスキャン結果のフォルダーサイズ、ファイルの種類、更新時期を確認できます。提案するだけで、削除は必ずご自身の操作で行います。
chat-queue-held = 未送信: 回答が停止されたため、送信待ちのままです
chat-queue-unsent = 待機中 (未送信)
chat-queue-waiting = 送信待ち: 回答のあとに送信されます
chat-send = 送信
# Small button: put the queued message into the running answer.
chat-queue-now = 今すぐ
chat-queue-now-tip = 現在の回答に追加する
chat-send-tip = 送信 (Enter)、Shift+Enter で改行
chat-copied = コピーしました
chat-stopped = 停止しました
chat-compacting = 会話の履歴を要約しています…
chat-compacted = 会話の履歴を要約しました
chat-compact-failed = 会話の履歴を要約できませんでした
chat-not-saved = まだ保存されていません ({ $error })。Heft は保存を試み続けます。今閉じると、このチャットまたは新しいキーが失われる可能性があります。
chat-open-failed = このチャットを開けませんでした: { $error }
chat-open-elsewhere = このチャットは別の Heft ウィンドウで開いています。そちらで続けてください。
chat-changed-elsewhere = このチャットは別の Heft ウィンドウで続きが行われました。ここで開くには Heft を再起動してください。
# Labels in the developer details of a tool call.
chat-tool = ツール
chat-request = リクエスト
chat-result = 結果
chat-no-result = (結果なし)
chat-running = 実行中…
# Error cards in the chat.
err-nokey-title = アシスタントには DeepSeek キーが必要です
err-nokey-body = アシスタントの設定にキーを貼り付けてください。キーはこのユーザー専用に暗号化して保存されます。
err-nokey-action = キーを追加
err-network-title = DeepSeek に接続できません
err-network-body = リクエストが完了しませんでした。接続を確認して、もう一度お試しください。
err-other-title = 問題が発生しました
err-other-body = アシスタントがこの回答を完了できませんでした。
err-retry = 再試行
err-details = 開発者向けの詳細
err-hide-details = 詳細を非表示
err-provider-any = AI プロバイダー
err-nokey-title-api = アシスタントには { $provider } キーが必要です
err-key-refused-title = { $provider } がキーを受け付けませんでした
err-key-refused-body = アシスタントの設定で正しいキーを貼り付けてください。
err-balance-title = { $provider }: アカウントの残高がありません
err-balance-body = プロバイダーのサイトでアカウントにチャージしてから、もう一度お試しください。
err-balance-action = チャージ
err-limit-title = { $who } は現在応答できません
err-limit-body = 利用上限に達したか、サービスが混み合っています。しばらくしてからもう一度お試しください。
err-network-title-api = { $provider } に接続できません
err-signin-title = { $agent } への再サインインが必要です
err-signin-body = { $agent } を開いてサインインしてから、もう一度お試しください。
err-agent-title = { $agent } が応答できませんでした

## The assistant: list of chats and settings

chats-title = チャット
chats-removed = チャットを一覧から削除しました
chats-undo = 元に戻す
chats-empty = チャットはまだありません
chats-busy = 回答が終わると、ほかのチャットを開けます
settings-key = DeepSeek キー
settings-key-store-win = この Windows ユーザー用に暗号化して保存されます (DPAPI)。再表示されることはなく、DeepSeek 以外には送信されません。
settings-key-store-mac = macOS のキーチェーンに保存されます。再表示されることはなく、DeepSeek 以外には送信されません。
settings-key-store-other = このユーザー用に Heft のデータフォルダーに保存されます。DeepSeek 以外には送信されません。
# Followed by the last four characters of the key.
settings-key-saved = キーを保存しました
settings-key-remove = キーを削除
settings-key-save = 保存
settings-starting = アシスタントを起動しています…
settings-key-checking = DeepSeek でキーを確認しています…
settings-key-ok = キーは有効です。
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = キーは有効です。残高: { $balance }
settings-key-rejected = DeepSeek がこのキーを受け付けませんでした。キーを削除して、正しいキーを貼り付けてください。
settings-key-offline = DeepSeek に接続できず、キーを確認できませんでした。キーは保存されています。
settings-key-no-balance = キーは有効ですが、アカウントの残高がありません ({ $balance })。チャージしないと質問は失敗します。
settings-key-not-stored = キーを保存できませんでした: { $error }
settings-key-unreadable = 以前保存したキーを読み取れませんでした。もう一度貼り付けてください。
settings-key-change-lost = API キーへの最後の変更が保存されず ({ $error })、Heft を閉じると失われます。アシスタントの設定を開き、キーを削除してからもう一度入力してください。macOS がキーチェーンへのアクセスを求めたら、許可してください。
settings-key-none = キーなしで使えます
settings-key-optional = サーバーでキーが不要な場合は、空のままにしてください。
settings-engine-failed = アシスタントのこの部分を起動できなかったため、今はキーを使えません。Heft を再起動してもう一度お試しください。{ $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = platform.deepseek.com でキーを取得
settings-model = モデル
# How long the model thinks before answering.
settings-reasoning = 推論
effort-default = 既定
effort-off = オフ
effort-low = 低
effort-high = 高
effort-max = 最大
settings-actions = 操作の表示
settings-details = 詳細(リクエストと結果)を常に表示する
settings-memory = メモリ
# $pct is a whole number of percent.
settings-memory-used = このチャットで { $pct }% 使用中
settings-memory-hint = いっぱいになると、アシスタントが自動的に会話の履歴を要約します。

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = ディスク全体を確認中
act-overview-done = ディスク全体を確認しました
act-list-run = { $path } の中を確認中
act-list-done = { $path } の中を確認しました
act-describe-run = { $path } を調査中
act-describe-done = { $path } を調査しました
act-find-run = { $what } を検索中
act-find-done = { $what } を検索しました
act-find-files-run = ファイルを検索中
act-find-files-done = ファイルを検索しました
act-detect-run = キャッシュ、ビルド成果物、一時ファイルを確認中
act-detect-done = キャッシュ、ビルド成果物、一時ファイルを確認しました
act-query-run = スキャン結果を集計中
act-query-done = スキャン結果を集計しました
act-look-run = { $path } のマップを確認中
act-look-done = { $path } のマップを確認しました
act-look-disk-run = ディスクのマップを確認中
act-look-disk-done = ディスクのマップを確認しました
act-image-run = 画像を調べています
act-image-done = 画像を調べました
act-apps-run = インストール済みのプログラムを確認中
act-apps-done = インストール済みのプログラムを確認しました
act-web-search-run = Web を検索中: 「{ $query }」
act-web-search-done = Web を検索しました: 「{ $query }」
act-web-read-run = { $host } を読み込み中
act-web-read-done = { $host } を読み込みました
act-flag-run = マーク中: { $title }
act-flag-done = マークしました: { $title }
act-unflag-run = マークを外しています: { $title }
act-unflag-done = マークを外しました: { $title }
act-highlight-run = { $path } を強調表示中
act-highlight-done = { $path } を強調表示しました
act-summary-run = まとめを作成中
act-summary-done = まとめを作成しました
act-tip-run = ヒントを作成中
act-tip-done = ヒントを追加しました
act-clear-run = マークを消去中
act-clear-done = マークを消去しました
act-skill-run = ディスク分析ガイドを開いています
act-skill-done = ディスク分析ガイドを開きました
act-read-run = ファイルを読み込み中
act-read-done = ファイルを読み込みました
# $name is a tool's technical name.
act-other-run = 処理中…
act-other-done = { $name } を実行しました
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = 失敗: { $action }
act-thinking-run = 考え中…
act-thinking-done = 考えました
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n }件の操作

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = ビルド成果物
detect-build-consequence = そのプロジェクトの次回ビルドで再生成されます。初回のビルドは遅くなります
detect-deps-title = プロジェクトの依存関係 (node_modules、venv)
detect-deps-consequence = そのプロジェクトで npm install や pip install を実行すると復元されます
detect-pkg-cache-title = パッケージマネージャーのキャッシュ
detect-pkg-cache-consequence = 必要になったときにパッケージが再ダウンロードされます
detect-app-cache-title = ブラウザーとアプリのキャッシュ
detect-app-cache-consequence = アプリが再作成します。先にアプリを終了してください
detect-temp-title = 一時ファイル
detect-temp-consequence = 影響はありません。使用中のファイルはスキップされます
detect-logs-title = ログファイル
detect-logs-consequence = トラブルシューティングにのみ必要です
detect-dumps-title = クラッシュダンプ
detect-dumps-consequence = 過去のクラッシュを調べる開発者だけが必要とします
detect-old-downloads-title = ダウンロードフォルダー内の古いインストーラーとディスクイメージ
detect-old-downloads-consequence = 再インストールが必要なときは、もう一度ダウンロードしてください
detect-big-old-title = 1 年以上使われていない大きなファイル
detect-big-old-consequence = ファイルによって異なります。1 つずつ確認してください
detect-extra-copies-title = 余分なコピーに見える大きなファイル
detect-extra-copies-consequence = それぞれ 1 つは残ります。比較したのは名前とサイズだけなので、削除する前にファイルを開いて確認してください
detect-last-copies-consequence = この中には、残るコピーが Heft で見つからなかったものがあります。比較したのは名前とサイズだけなので、削除する前に別のコピーがあることを確認してください
detect-old-archives-title = ダウンロードフォルダー内の古いアーカイブ
detect-old-archives-consequence = 写真、バックアップ、仕事のファイルの唯一のコピーかもしれません。先に中身を確認してください
detect-win-update-title = ダウンロード済みの Windows 更新プログラム
detect-win-update-consequence = まだ必要な更新プログラムは、Windows が再びダウンロードします
detect-recycle-title = ごみ箱
detect-recycle-title-mac = ゴミ箱
detect-recycle-consequence = 削除したファイルは復元できなくなります
detect-system-files-title = 休止状態ファイルとページファイル
detect-system-files-consequence = システムが管理しています。サイズはシステム設定で縮小でき、削除はしないでください
detect-models-title = AI モデルの重み
detect-models-consequence = モデルを再ダウンロードする必要があります (多くは数 GB 以上)
detect-vm-title = 仮想マシンと Docker のディスク
detect-vm-consequence = 仮想マシンやコンテナー内のすべてのデータが失われます
detect-games-title = ゲームライブラリ
detect-games-consequence = ゲームを再ダウンロードする必要があります。アンインストールはランチャーから行ってください
detect-old-system-title = 以前の Windows のインストール
detect-old-system-consequence = 以前の Windows に戻せなくなります。ディスククリーンアップで削除してください
detect-backups-title = デバイスのバックアップ
detect-backups-consequence = バックアップが失われます。最新のものは残してください
detect-other-title = その他

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust のビルド成果物
demo-rust-reason = Rust プロジェクトのコンパイル済みファイル (Cargo.toml の隣にある target フォルダー) です。Cargo がビルドのたびに書き込み、いつでも再生成できます。インクリメンタルキャッシュは数か月で際限なく増えます。
demo-rust-consequence = 次回の cargo build で再生成されます。初回のみ時間がかかります
demo-tools-title = ツールのキャッシュ
demo-tools-reason = Python、テストランナー、Web バンドラーのキャッシュです。次回の実行時に、各ツールが再び作成します。
demo-tools-consequence = 各ツールの初回の実行が少し遅くなります
demo-node-title = Node.js の依存関係
demo-node-reason = JavaScript プロジェクトにインストールされた npm パッケージです。npm install で package-lock.json から復元できますが、古いプロジェクトは正常にインストールできないことがあります。
demo-node-consequence = 作業を再開する前に、そのプロジェクトで npm install を実行してください
demo-venv-title = Python 仮想環境
demo-venv-reason = プロジェクトのパッケージを含む、独立した Python 環境です。requirements や pyproject から再作成できますが、ダウンロードが必要です。
demo-venv-consequence = uv sync または pip install -r requirements.txt で再作成してください
demo-dist-title = ビルドとリリースの成果物
demo-dist-reason = 通常は生成されたファイルが入っていますが、リリースビルドの唯一のコピーが入っていることもあります。削除する前に中身を確認してください。
demo-dist-consequence = プロジェクトのビルドで再生成されます (まだビルドできる場合)
demo-git-title = Git の履歴
demo-git-reason = 各リポジトリの完全な履歴です。削除すると、どこにもプッシュしていないコミットがすべて失われます。
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: このフォルダーの { $share }
demo-summary-build = 多数のフォルダーに分散した { $n }個のプロジェクトのビルド成果物と依存関係
demo-largest-label = 最大のファイル
demo-largest-note = このスキャンで最大の単一ファイルです。
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }。各プロジェクトで cargo clean を実行すると解放されます。
demo-tip-sort = 「ディスク上」に切り替えると、実際にディスクを占めている容量がわかります。
demo-status = AppData のキャッシュを確認中

## Through what the assistant runs (settings), agents and other API providers
settings-via = アシスタントの動作方法
settings-via-auto = 自動
settings-via-auto-hint = ここに保存したキーが優先されます。キーがない場合は、インストール済みでログイン済みの Claude Code または Codex を使います。
settings-via-key = API キー
settings-via-detecting = 確認中…
settings-via-missing = 未インストール
settings-via-signed-out = 未ログイン
settings-agent-model = モデル
settings-agent-default = エージェントの既定
settings-recommended = 推奨
settings-agent-other = 別のモデル (Enter で使用)
settings-agent-note = { $agent } のサブスクリプションとその上限で動作します。Heft が渡すのは独自のツールと Web 検索のみで、コマンドもファイルも使わず、何も削除しません。
settings-provider = プロバイダー
settings-provider-custom = OpenAI 互換
settings-api-base = アドレス (ベース URL)、Enter で保存
settings-api-base-bad = このアドレスは使えません。https:// で始めてください。http:// のアドレスは、このコンピューターとローカルネットワークでのみ使えます。
settings-api-base-missing = 先にサーバーのアドレスを入力してください。例: http://localhost:11434/v1
settings-api-model = モデル、Enter で保存
settings-api-key = { $provider } キー
settings-api-key-store-win = この Windows ユーザー用に暗号化して保存されます (DPAPI)。再表示されることはなく、{ $provider } 以外には送信されません。
settings-api-key-store-mac = macOS のキーチェーンに保存されます。再表示されることはなく、{ $provider } 以外には送信されません。
settings-api-key-store-other = このユーザー用に Heft のデータフォルダーに保存されます。{ $provider } 以外には送信されません。
settings-api-key-checking = { $provider } でキーを確認しています…
settings-api-key-rejected = { $provider } がこのキーを受け付けませんでした。キーを削除して、正しいキーを貼り付けてください。
settings-api-key-offline = { $provider } に接続できず、キーを確認できませんでした。キーは保存されています。
settings-api-key-get = { $provider } のキーを取得
err-nokey-agents = または Claude Code か Codex をインストールしてログインしてください。アシスタントがキーなしで使います。
settings-via-unsupported = 非対応
agent-unsupported = この { $agent } のインストールには対応していません。Heft が制限をかけられません。更新するか、アシスタント設定で別の方法を選んでください。
settings-models-refresh = 一覧を更新
settings-models-refreshing = 一覧を更新中…
settings-models-more = ほかのモデル: { $n }。下で検索 (Enter で選択)
settings-model-use = 「{ $name }」を使う
drive-reading = 読み取り中…
drive-unavailable = 現在は利用できません
opening-folder = { $path } を開いています…
elev-failed = 管理者権限で起動できませんでした。もう一度お試しください
elev-restart = Heft を再起動して更新を完了してから、もう一度お試しください
item-gone = この項目はディスク上にもうありません。一覧から削除しました
remove-admin-title = 管理者権限が必要です
remove-admin-trash = Windows では、管理者権限がないと Heft はこれを削除できません。管理者としてごみ箱に移動しますか？
remove-admin-delete = Windows では、管理者権限がないと Heft はこれを削除できません。管理者として完全に削除しますか？この操作は元に戻せません。
remove-admin-ok = 管理者として削除
remove-other-disk = 削除しませんでした: このフォルダーは別のディスクまたはシステムフォルダーにつながっており、その中身がすべて削除されてしまいます。Heft は中身を集計していません
refused-bin-name = この項目、またはそれを含むフォルダーの名前が原因で、Windows はごみ箱に入れられません。削除するには、右クリックして「完全に削除」を選んでください
refused-shell-name = Windows でこれを開けません。名前、またはそれを含むフォルダーの名前が、ピリオドか空白で終わっているか、システムで予約されています
refused-unclear-name = 名前に Windows で扱えない文字が含まれているか、ここにある別の項目と区別できません。何も変更していません
refused-mount = このフォルダー内に別のディスクが接続されています: { $path }。先に切断してください。そのままだと、その中身がすべて削除されてしまいます
refused-mac-trash = { $error } macOS が Heft による削除を許可しない場合は、Finder でこの項目をゴミ箱に移動してください
err-setup-title = アシスタントを起動できません
err-setup-settings = 設定を開く
agent-missing = このコンピューターに { $agent } が見つかりません。インストールしてサインインしてからもう一度お試しいただくか、設定で別の方法を選んでください。
agent-signed-out = { $agent } にサインインしていません。{ $agent } を一度開いてサインインしてからもう一度お試しいただくか、設定で別の方法を選んでください。
snapshot-lost = フォルダーを利用できません
snapshot-lost-tip = フォルダーを読み取れませんでした。ドライブが切断されている可能性があります。接続して F5 を押してください。それまでは前回のスキャン結果を表示します。
remove-size-folder = ディスク使用量 { $size }、{ $n } 個のファイル
remove-warn-system = システムとプログラムがこのフォルダーを必要としています。削除すると動作しなくなる可能性があります。
remove-warn-system-file = このファイルはシステムが自分で管理しています。手動で削除しないでください。
remove-warn-git = プロジェクトの履歴が入っています。ほかにアップロードしていない作業内容は失われます。
remove-warn-browser = ブラウザーのブックマーク、パスワード、履歴、ログイン情報がここに保存されています。
remove-warn-installer = インストール済みのプログラムの修復、更新、アンインストールに必要です。
remove-warn-keep = Heft はこのフォルダーを残すことをおすすめします。まだ必要としているものがあります。
remove-binned = { $size } をごみ箱に移動しました。ごみ箱を空にすると容量が空きます。
remove-binned-mac = { $size } をゴミ箱に移動しました。ゴミ箱を空にすると容量が空きます。
remove-bin-open = ごみ箱を開く
remove-bin-open-mac = ゴミ箱を開く
remove-bin-refuse = これはすでにごみ箱に入っています。容量を空けるには、ごみ箱を空にしてください。
remove-bin-refuse-mac = これはすでにゴミ箱に入っています。容量を空けるには、ゴミ箱を空にしてください。
ai-bin-hint = ごみ箱を空にすると、この容量が空きます。
ai-bin-hint-mac = ゴミ箱を空にすると、この容量が空きます。
remove-failed = 削除できませんでした: { $total } 件中 { $n } 件
remove-partial = 中のファイルの一部はすでに削除されている可能性があります ({ $error })。もう一度スキャンして残りを確認してください。
remove-at-least = 少なくとも { $size }
remove-uncounted-warning = Heft はこの中をすべて数えられていません。表示より多くのものが削除されます。
refused-protected = ドライブ全体、または Windows、インストール済みのプログラム、ユーザープロファイルを含むフォルダーです。Heft はこれを管理者として削除しません。何も変更されていません
remove-admin-needed = 削除に管理者権限が必要な項目: { $n } 件
remove-admin-continue = 続ける…
remove-failed-internal = 内部エラー
ai-removing = { $total } 件中 { $n } 件を削除しています…
close-removing = まだ { $n } 件の項目を削除中です。終わったら Heft を閉じます。今すぐ閉じるには、もう一度閉じる操作をしてください。
restart-removing = まだ { $n } 件の項目を削除中です。終わったら Heft を再起動します。
