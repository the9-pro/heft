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
unit-auto = Tự động
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $d }/{ $m }/{ $y }
# Date and time: $date from above, $time is "14:05".
datetime = { $time } { $date }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}giây
# How long ago something happened.
ago-now = vừa xong
ago-min = { $n } phút trước
ago-hours = { $n } giờ trước
ago-days = { $n } ngày trước

## Common words

# Button in confirmation dialogs.
cancel = Hủy
# Tooltip of an × button that closes a panel.
close = Đóng
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Hiện trong File Explorer
reveal-finder = Hiện trong Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Ổ đĩa
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Chọn thư mục…
toolbar-scan-parent = Quét thư mục cha
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Dừng
toolbar-rescan = Quét lại
toolbar-show-files = Hiện tệp trong cây
toolbar-treemap = Bản đồ
toolbar-findings-only = Chỉ hiện các phát hiện của trợ lý
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Quản trị viên
toolbar-admin-waiting = Đang chờ xác nhận…
toolbar-admin-tip = Đọc các thư mục được bảo vệ mà không cần khởi động lại
search-placeholder = Tìm theo tên

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Kích thước
# Space the files really take on the disk (clusters), not their length.
mode-allocated = Trên đĩa
mode-files = Tệp
mode-percent = Phần trăm

# Tabs above the table.
tab-tree = Cây
tab-top-files = Tệp lớn nhất
tab-extensions = Đuôi tệp

## Table columns (narrow: about 12 characters)

col-name = Tên
col-size = Kích thước
col-allocated = Trên đĩa
col-files = Tệp
col-folders = Thư mục
# Share of the parent folder, drawn as a bar.
col-percent = % mục cha
col-modified = Sửa đổi
col-path = Đường dẫn
col-extension = Đuôi tệp

table-scanning = Đang quét…
table-unreadable = Không đọc được thư mục này
table-unreadable-hint = Hãy thử lại với quyền quản trị viên
table-no-match = Không có kết quả phù hợp
table-empty = Thư mục này trống
# Next to a row while it is being moved to the trash or deleted.
table-deleting = đang xóa…
panel-after-scan = Có sẵn khi quét xong
panel-empty = Không có gì để hiển thị

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Âm thanh
type-images = Hình ảnh
type-archives = Tệp nén
type-documents = Tài liệu
type-code = Mã nguồn và văn bản
type-programs = Chương trình
type-data = Cơ sở dữ liệu và đĩa
type-models = Mô hình AI
type-system = Hệ thống
type-other = Khác

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Tiêu điểm
map-folder = Thư mục
# A block that joins many small files and folders.
map-small-items = Mục nhỏ
map-items = { $n } mục
# $share is a percentage like "12.5 %".
map-share = chiếm { $share } bản đồ

## Status bar

status-scanning = Đang quét
status-stopped = Đã dừng
status-done = Xong
# Short labels before numbers: "Files 682,904".
status-files = Tệp
status-folders = Thư mục
status-size = Kích thước
status-allocated = Trên đĩa
status-time = Thời gian
# Scan speed.
status-rate = { $n } tệp/giây
elev-waiting = Đang chờ xác nhận quyền quản trị viên…
elev-queued = Các thư mục được bảo vệ sẽ được đọc khi quét xong
elev-reading = Đang đọc các thư mục được bảo vệ…
elev-done = Đã đọc các thư mục được bảo vệ
elev-declined = Quyền quản trị viên bị từ chối
# Folders the scan was not allowed to read.
denied-count = { $n } không có quyền truy cập
denied-hint-mac = Cấp quyền Truy cập toàn bộ ổ đĩa trong Cài đặt hệ thống › Quyền riêng tư & Bảo mật, rồi nhấp để đọc lại
denied-hint-reread = Nhấp để đọc lại các thư mục này
denied-hint-admin = Nhấp để đọc bằng quyền quản trị viên, không cần khởi động lại
# Free space of a disk: "120 GB free of 1 TB".
free-of = Còn trống { $free } / { $total }

## Start screen

start-title = Cái gì đang chiếm dung lượng?
start-subtitle = Chọn ổ đĩa, chọn thư mục hoặc kéo thả thư mục vào đây
start-volumes = Ổ đĩa
start-recent = Thư mục gần đây

## Context menu of a row

menu-open = Mở
menu-copy-path = Sao chép đường dẫn
menu-scan-folder = Quét thư mục này
menu-ask-ai = Hỏi trợ lý về thư mục này
menu-trash = Chuyển vào Thùng rác
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Chuyển vào Thùng rác
menu-delete = Xóa vĩnh viễn

## Removing files

remove-trash-title = Chuyển vào Thùng rác?
remove-trash-title-mac = Chuyển vào Thùng rác?
remove-delete-title = Xóa vĩnh viễn?
# Dialog buttons.
remove-trash-ok = Chuyển vào Thùng rác
remove-trash-ok-mac = Chuyển vào Thùng rác
remove-delete-ok = Xóa
remove-cannot-undo = Không thể hoàn tác thao tác này.
remove-self-warning = Mục này chứa chính Heft. Heft sẽ ngừng hoạt động sau khi xóa.
remove-nothing = Không có gì để xóa: các đường dẫn này không còn trong kết quả quét
remove-items = { $n } mục
# A notification; $error is the system's message, usually in English.
op-failed = Không thực hiện được: { $error }
internal-error = Lỗi nội bộ: { $error }. Heft vẫn tiếp tục chạy; chi tiết trong { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Bản chụp · { $age }
snapshot-updating = đang cập nhật…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Đang hiển thị từ bản chụp lúc { $when }.
snapshot-refreshing = Một lần quét mới đang chạy nền và sẽ thay thế bản chụp khi xong.
snapshot-rescan = Hãy quét lại để cập nhật.
snapshot-offer = Ổ đĩa đã thay đổi trong các thư mục được phân tích. Cập nhật kết quả phân tích?
# Button.
snapshot-offer-update = Cập nhật

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Bản dựng { $build } · Giới thiệu và cập nhật
version-new-tip = Có phiên bản mới: { $version }
# Small button in the title bar.
version-restart = Có phiên bản mới: khởi động lại

## About and updates (the window opened by a click on the version)

upd-stable = Ổn định
upd-dev-build = Bản dựng phát triển
# $kind is upd-stable or upd-dev-build.
upd-current = Phiên bản hiện tại { $version } · { $kind }
upd-checking = Đang kiểm tra cập nhật…
upd-not-checked = Chưa kiểm tra
# $ago is one of the ago-… texts.
upd-last-checked = Kiểm tra lần cuối: { $ago }
upd-check-now = Kiểm tra ngay
upd-up-to-date = Heft đã là bản mới nhất.
# $error explains why, often in English (network messages).
upd-check-failed = Không kiểm tra được cập nhật: { $error }
upd-new-version = Có phiên bản mới: { $version }
# $done and $total are sizes.
upd-downloading = Đang tải xuống và kiểm tra chữ ký… { $done } / { $total }
upd-installed = Đã cài phiên bản { $version }
upd-restart-hint = Hãy khởi động lại Heft để chạy bản mới. Thư mục hiện tại sẽ được mở lại.
upd-restart = Khởi động lại
upd-failed = Không cài được bản cập nhật
upd-release-page = Trang phát hành
# Button: download and install the new version.
upd-install = Cập nhật
upd-no-install-build = Heft đang chạy từ thư mục bản dựng: hãy tự tải bản phát hành về.
upd-no-install-readonly = Không ghi được vào thư mục chương trình: hãy tự tải bản phát hành về.
upd-no-install-bundle = Heft không chạy từ Heft.app: hãy tự tải bản phát hành về.
upd-no-install = Hãy tự tải bản phát hành về.
upd-download = Tải xuống
upd-whats-new = Có gì mới trong Heft { $version }
# Small labels above version numbers.
upd-current-label = Phiên bản hiện tại
upd-new-label = Phiên bản mới
upd-no-notes = Không có ghi chú phát hành.
upd-skip = Bỏ qua phiên bản này
upd-skipped = Đã bỏ qua: bản phát hành này sẽ không còn hiện dấu chấm trên phiên bản
upd-auto = Tự động kiểm tra cập nhật
upd-build = Bản dựng { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = khóa công khai không hợp lệ: { $error }
upd-err-signature = chữ ký không hợp lệ: { $error }
upd-err-signature-text = chữ ký không hợp lệ: không phải văn bản
upd-err-verify = chữ ký không khớp: { $error }
upd-err-manifest = mô tả bản phát hành không hợp lệ: { $error }
upd-err-manifest-other = mô tả bản phát hành được ký cho một tệp khác
upd-err-address = địa chỉ tải xuống không đúng như mong đợi: { $url }
upd-err-file-other = tệp được ký như một tệp khác
upd-err-too-large = tệp lớn hơn kích thước nêu trong mô tả bản phát hành
upd-err-size = đã tải { $got } byte, cần { $want }
upd-err-checksum = giá trị băm SHA-256 không khớp
upd-err-no-build = bản phát hành này không có bản dựng cho máy tính này
upd-err-move-old = không di chuyển được bản đang chạy sang một bên: { $error }
upd-err-move-new = không đặt được phiên bản mới vào đúng vị trí: { $error }
upd-err-archive = tệp nén đã tải không chứa Heft.app
# The interface language picker.
lang-label = Ngôn ngữ
# First item of the list: follow the system. $name is that language's own name.
lang-system = Theo hệ thống ({ $name })
mcp-connect-title = Kết nối với tác tử AI của bạn
mcp-connect-hint = Cho phép Claude Code, Codex và các tác tử khác đọc kết quả quét của Heft. Hãy sao chép văn bản thiết lập và dán vào tác tử của bạn.
mcp-connect-copy = Sao chép văn bản thiết lập
mcp-connect-copied = Đã sao chép. Hãy dán vào khung chat của tác tử: nó sẽ tự kết nối Heft.

## The assistant: verdicts (how safe removing something is)

verdict-safe = An toàn
verdict-probably-safe = Khá an toàn
# Needs the person to look before deciding.
verdict-review = Cần xem lại
verdict-keep = Giữ lại
# Heading of the group of findings shown only to explain them.
ai-group-keep = Để nguyên

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · lỗi
ai-chip-freeable = AI · { $size }
ai-offline-tip = Trợ lý hiện không khả dụng. Nhấp để mở bảng phát hiện
# Title of the panel with the assistant's findings.
ai-insights = Phát hiện
ai-chat = Trò chuyện
ai-thinking = Đang suy nghĩ
# Tool calls made so far in this answer.
ai-steps = { $n } bước
ai-stop = Dừng
ai-can-free = Có thể giải phóng
ai-nothing-yet = Chưa có gì được đánh dấu. Trợ lý xem kết quả quét này và gợi ý những gì có thể xóa an toàn; bản thân nó không bao giờ tự xóa gì.
# Main button: the standard analysis.
ai-analyze = Phân tích ổ đĩa này
# Under the big number of what can be freed.
ai-safe-and-probably = an toàn và khá an toàn
ai-what-takes = Cái gì đang chiếm dung lượng
ai-selected = Đã chọn { $n }
ai-trash-selected = Chuyển vào Thùng rác…
ai-trash-selected-mac = Chuyển vào Thùng rác…
# Card of one finding.
ai-card-folders = { $n } thư mục
ai-card-after = sau khi xóa:
ai-card-more = + { $n } mục nhỏ hơn
ai-card-show = Hiện
ai-card-ask = Hỏi trợ lý
ai-card-hide = Ẩn
# Status texts.
ai-status-offline = trợ lý không khả dụng
ai-status-starting = đang khởi động trợ lý
ai-status-nokey = hãy thêm khóa API DeepSeek trong cài đặt trợ lý
ai-status-failed = không nhận được câu trả lời

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = Tôi có thể xóa gì?
ask-space = Cái gì chiếm nhiều dung lượng nhất?
ask-what-folder = Thư mục này là gì?
ask-folder = Thư mục này là gì, và có thể xóa bớt gì trong đó không?
# $title is the name of a finding.
ask-group = Cho tôi biết thêm về nhóm “{ $title }”: trong đó có gì và điều gì xảy ra nếu tôi xóa nó?

## The assistant: chat

chat-placeholder = Hỏi trợ lý…
chat-placeholder-queue = Cứ nhập: tin sẽ được gửi sau khi có câu trả lời…
chat-untitled = Cuộc trò chuyện chưa đặt tên
chat-new = Cuộc trò chuyện mới
chat-settings = Cài đặt trợ lý
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Cài đặt trợ lý · bộ nhớ { $pct }%
chat-jump-latest = Đến tin mới nhất
chat-opening = Đang mở cuộc trò chuyện…
chat-intro-title = Tôi có thể giúp gì cho bạn?
chat-intro-body = Trợ lý xem được kết quả quét này: dung lượng thư mục, loại và tuổi của tệp. Nó chỉ đưa ra khuyến nghị; việc xóa luôn do bạn tự thực hiện.
chat-queue-held = Đang chờ, chưa gửi: câu trả lời đã bị dừng
chat-queue-waiting = Đang chờ: sẽ gửi sau khi có câu trả lời
chat-send = Gửi
# Small button: put the queued message into the running answer.
chat-queue-now = Ngay
chat-queue-now-tip = Thêm vào câu trả lời hiện tại
chat-send-tip = Gửi (Enter); Shift+Enter: xuống dòng
chat-copied = Đã sao chép
chat-stopped = Đã dừng
chat-compacting = Đang rút gọn bộ nhớ cuộc trò chuyện…
chat-compacted = Đã rút gọn bộ nhớ cuộc trò chuyện
chat-compact-failed = Không rút gọn được bộ nhớ cuộc trò chuyện
# Labels in the developer details of a tool call.
chat-tool = Công cụ
chat-request = Yêu cầu
chat-result = Kết quả
chat-no-result = (không có kết quả)
chat-running = đang chạy…
# Error cards in the chat.
err-nokey-title = Trợ lý cần khóa DeepSeek
err-nokey-body = Hãy dán khóa của bạn vào cài đặt trợ lý; khóa được lưu mã hóa cho người dùng này.
err-nokey-action = Thêm khóa
err-network-title = Không kết nối được với DeepSeek
err-network-body = Yêu cầu chưa được gửi đi. Hãy kiểm tra kết nối và thử lại.
err-other-title = Đã xảy ra lỗi
err-other-body = Trợ lý không thể hoàn tất câu trả lời này.
err-retry = Thử lại
err-details = Chi tiết cho nhà phát triển
err-hide-details = Ẩn chi tiết

## The assistant: list of chats and settings

chats-title = Cuộc trò chuyện
chats-removed = Đã xóa cuộc trò chuyện khỏi danh sách
chats-undo = Hoàn tác
chats-empty = Chưa có cuộc trò chuyện nào
chats-busy = Các cuộc trò chuyện khác sẽ mở được khi câu trả lời hoàn tất
settings-key = Khóa DeepSeek
settings-key-store-win = Được lưu mã hóa cho người dùng Windows này (DPAPI); không bao giờ hiện lại hay gửi đi đâu ngoài DeepSeek.
settings-key-store-mac = Được lưu trong Chuỗi khóa (Keychain) của macOS; không bao giờ hiện lại hay gửi đi đâu ngoài DeepSeek.
settings-key-store-other = Được lưu trong thư mục dữ liệu của Heft cho người dùng này; không bao giờ gửi đi đâu ngoài DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Đã lưu khóa
settings-key-remove = Xóa khóa
settings-key-save = Lưu
settings-starting = Trợ lý đang khởi động…
settings-key-checking = Đang kiểm tra khóa với DeepSeek…
settings-key-ok = Khóa hợp lệ.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = Khóa hợp lệ. Số dư: { $balance }
settings-key-rejected = DeepSeek không chấp nhận khóa này. Hãy xóa khóa và dán khóa đúng.
settings-key-offline = Không kết nối được với DeepSeek để kiểm tra khóa; khóa đã được lưu.
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Lấy khóa tại platform.deepseek.com
settings-model = Mô hình
# How long the model thinks before answering.
settings-reasoning = Mức suy luận
effort-default = Mặc định
effort-off = Tắt
effort-low = Thấp
effort-high = Cao
effort-max = Tối đa
settings-actions = Thao tác
settings-details = Luôn hiện chi tiết (yêu cầu và kết quả)
settings-memory = Bộ nhớ
# $pct is a whole number of percent.
settings-memory-used = Cuộc trò chuyện này dùng { $pct }%
settings-memory-hint = Khi đầy, trợ lý sẽ tự rút gọn cuộc trò chuyện.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Đang xem tổng quan ổ đĩa
act-overview-done = Đã xem tổng quan ổ đĩa
act-list-run = Đang xem bên trong { $path }
act-list-done = Đã xem bên trong { $path }
act-describe-run = Đang tìm hiểu { $path }
act-describe-done = Đã tìm hiểu { $path }
act-find-run = Đang tìm { $what }
act-find-done = Đã tìm { $what }
act-find-files-run = Đang tìm tệp
act-find-files-done = Đã tìm tệp
act-detect-run = Đang kiểm tra bộ nhớ đệm, bản dựng và tệp tạm
act-detect-done = Đã kiểm tra bộ nhớ đệm, bản dựng và tệp tạm
act-query-run = Đang thống kê trên kết quả quét
act-query-done = Đã thống kê trên kết quả quét
act-look-run = Đang xem bản đồ của { $path }
act-look-done = Đã xem bản đồ của { $path }
act-look-disk-run = Đang xem bản đồ của ổ đĩa
act-look-disk-done = Đã xem bản đồ của ổ đĩa
act-image-run = Đang xem hình ảnh
act-image-done = Đã xem hình ảnh
act-apps-run = Đang kiểm tra các chương trình đã cài
act-apps-done = Đã kiểm tra các chương trình đã cài
act-web-search-run = Đang tìm trên web: “{ $query }”
act-web-search-done = Đã tìm trên web: “{ $query }”
act-web-read-run = Đang đọc { $host }
act-web-read-done = Đã đọc { $host }
act-flag-run = Đang đánh dấu: { $title }
act-flag-done = Đã đánh dấu: { $title }
act-unflag-run = Đang bỏ đánh dấu: { $title }
act-unflag-done = Đã bỏ đánh dấu: { $title }
act-highlight-run = Đang làm nổi bật { $path }
act-highlight-done = Đã làm nổi bật { $path }
act-summary-run = Đang viết phần tóm tắt
act-summary-done = Đã viết phần tóm tắt
act-tip-run = Đang viết lời khuyên
act-tip-done = Đã để lại lời khuyên
act-clear-run = Đang gỡ các dấu đánh dấu của tôi
act-clear-done = Đã gỡ các dấu đánh dấu của tôi
act-skill-run = Đang mở hướng dẫn phân tích ổ đĩa
act-skill-done = Đã mở hướng dẫn phân tích ổ đĩa
act-read-run = Đang đọc một tệp
act-read-done = Đã đọc một tệp
# $name is a tool's technical name.
act-other-run = Đang xử lý…
act-other-done = Đã chạy { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Không thành công: { $action }
act-thinking-run = Đang suy nghĩ…
act-thinking-done = Đã suy nghĩ xong
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n } thao tác

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Tệp kết quả bản dựng
detect-build-consequence = sẽ được dựng lại ở lần dựng tiếp theo của dự án đó; lần dựng đầu sẽ chậm hơn
detect-deps-title = Gói phụ thuộc của dự án (node_modules, venv)
detect-deps-consequence = được khôi phục bằng npm install hoặc pip install trong dự án đó
detect-pkg-cache-title = Bộ nhớ đệm của trình quản lý gói
detect-pkg-cache-consequence = các gói sẽ được tải lại khi cần
detect-app-cache-title = Bộ nhớ đệm của trình duyệt và ứng dụng
detect-app-cache-consequence = ứng dụng sẽ tự tạo lại; hãy đóng ứng dụng trước
detect-temp-title = Tệp tạm
detect-temp-consequence = không ảnh hưởng gì; các tệp đang dùng sẽ được bỏ qua
detect-logs-title = Tệp nhật ký
detect-logs-consequence = chỉ cần khi khắc phục sự cố
detect-dumps-title = Tệp kết xuất sự cố
detect-dumps-consequence = chỉ nhà phát triển phân tích các sự cố cũ mới cần đến
detect-old-downloads-title = Trình cài đặt và ảnh đĩa cũ trong Downloads
detect-old-downloads-consequence = hãy tải lại nếu bạn cần cài đặt lại
detect-big-old-title = Tệp lớn không được động đến hơn một năm
detect-big-old-consequence = tùy từng tệp: hãy kiểm tra từng tệp một
detect-duplicates-title = Tệp lớn có vẻ bị trùng lặp
detect-duplicates-consequence = trùng tên và kích thước ở các thư mục khác nhau; hãy giữ lại một bản (nội dung chưa được so sánh)
detect-recycle-title = Thùng rác
detect-recycle-title-mac = Thùng rác
detect-recycle-consequence = không thể khôi phục các tệp đã xóa nữa
detect-system-files-title = Tệp ngủ đông và tệp hoán đổi
detect-system-files-consequence = do hệ thống quản lý; hãy thu nhỏ trong cài đặt hệ thống, đừng bao giờ xóa
detect-models-title = Trọng số của mô hình AI
detect-models-consequence = các mô hình sẽ phải tải lại (thường nhiều GB)
detect-vm-title = Máy ảo và đĩa Docker
detect-vm-consequence = mọi thứ bên trong máy ảo hoặc container sẽ mất
detect-games-title = Thư viện trò chơi
detect-games-consequence = trò chơi sẽ phải tải lại; hãy gỡ cài đặt trong trình khởi chạy
detect-old-system-title = Bản cài đặt Windows trước đó
detect-old-system-consequence = bạn sẽ không thể quay lại Windows cũ nữa; hãy xóa bằng Dọn dẹp ổ đĩa
detect-backups-title = Bản sao lưu thiết bị
detect-backups-consequence = bản sao lưu sẽ mất; hãy giữ lại bản mới nhất
detect-other-title = Khác

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Tệp kết quả bản dựng Rust
demo-rust-reason = Các tệp đã biên dịch của dự án Rust (thư mục target cạnh Cargo.toml). Cargo ghi chúng mỗi lần dựng và luôn có thể tạo lại; bộ nhớ đệm tăng dần cứ phình mãi qua nhiều tháng.
demo-rust-consequence = sẽ được dựng lại ở lần cargo build tiếp theo, lần đó sẽ lâu hơn một chút
demo-tools-title = Bộ nhớ đệm của công cụ
demo-tools-reason = Bộ nhớ đệm của Python, trình chạy kiểm thử và trình đóng gói web. Mỗi công cụ sẽ tạo lại ở lần chạy sau.
demo-tools-consequence = lần chạy đầu của mỗi công cụ sẽ chậm hơn một chút
demo-node-title = Gói phụ thuộc Node.js
demo-node-reason = Các gói npm đã cài của dự án JavaScript. npm install khôi phục chúng từ package-lock.json, nhưng dự án cũ có thể không cài lại được trơn tru.
demo-node-consequence = hãy chạy npm install trong dự án trước khi làm việc lại
demo-venv-title = Môi trường ảo Python
demo-venv-reason = Các bản Python riêng kèm gói của từng dự án. Chúng được tạo lại từ requirements hoặc pyproject, đổi lại là phải tải xuống.
demo-venv-consequence = hãy tạo lại bằng uv sync hoặc pip install -r requirements.txt
demo-dist-title = Kết quả dựng và phát hành
demo-dist-reason = Những thư mục thường chứa tệp được tạo tự động, nhưng đôi khi lại giữ bản duy nhất của bản dựng phát hành. Hãy xem bên trong trước khi xóa.
demo-dist-consequence = sẽ được dựng lại bằng lệnh dựng của dự án, nếu dự án vẫn dựng được
demo-git-title = Lịch sử Git
demo-git-reason = Toàn bộ lịch sử của từng kho mã. Xóa đi sẽ mất mọi commit chưa được đẩy lên đâu.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: chiếm { $share } thư mục này
demo-summary-build = Tệp kết quả bản dựng và gói phụ thuộc của { $n } dự án, nằm rải rác trong nhiều thư mục
demo-largest-label = tệp lớn nhất
demo-largest-note = Tệp đơn lẻ lớn nhất trong lần quét này.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Chạy cargo clean trong từng dự án sẽ giải phóng dung lượng này.
demo-tip-sort = Chuyển sang “Trên đĩa” để xem cái gì thực sự chiếm chỗ trên ổ đĩa.
demo-status = đang kiểm tra bộ nhớ đệm trong AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = Trợ lý chạy qua
settings-via-auto = Tự động
settings-via-auto-hint = Khóa lưu ở đây được ưu tiên; không có khóa thì dùng Claude Code hoặc Codex nếu đã cài và đăng nhập.
settings-via-key = Khóa API
settings-via-detecting = đang tìm…
settings-via-missing = chưa cài đặt
settings-via-signed-out = chưa đăng nhập
settings-agent-model = Mô hình
settings-agent-default = mặc định của tác tử
settings-recommended = đề xuất
settings-agent-other = Mô hình khác (nhấn Enter để dùng)
settings-agent-note = Chạy theo gói đăng ký { $agent } của bạn và giới hạn của gói. Heft chỉ cấp cho nó công cụ riêng và tìm kiếm web: không lệnh, không tệp, không xóa gì cả.
settings-provider = Nhà cung cấp
settings-provider-custom = Tương thích OpenAI
settings-api-base = Địa chỉ (base URL), nhấn Enter để lưu
settings-api-model = Mô hình, nhấn Enter để lưu
settings-api-key = Khóa { $provider }
settings-api-key-store-win = Được lưu mã hóa cho người dùng Windows này (DPAPI); không bao giờ hiện lại hay gửi đi đâu ngoài { $provider }.
settings-api-key-store-mac = Được lưu trong Chuỗi khóa (Keychain) của macOS; không bao giờ hiện lại hay gửi đi đâu ngoài { $provider }.
settings-api-key-store-other = Được lưu trong thư mục dữ liệu của Heft cho người dùng này; không bao giờ gửi đi đâu ngoài { $provider }.
settings-api-key-checking = Đang kiểm tra khóa với { $provider }…
settings-api-key-rejected = { $provider } không chấp nhận khóa này. Hãy xóa khóa và dán khóa đúng.
settings-api-key-offline = Không kết nối được với { $provider } để kiểm tra khóa; khóa đã được lưu.
settings-api-key-get = Lấy khóa { $provider }
err-nokey-agents = Hoặc cài Claude Code hoặc Codex và đăng nhập: trợ lý sẽ dùng nó mà không cần khóa.
settings-via-unsupported = không được hỗ trợ
agent-unsupported = Bản cài đặt { $agent } này không được hỗ trợ: Heft không thể giới hạn nó. Hãy cập nhật hoặc chọn tùy chọn khác trong cài đặt trợ lý.
settings-models-refresh = Làm mới danh sách
settings-models-refreshing = đang làm mới danh sách…
settings-models-more = Thêm mô hình: { $n }. Tìm bên dưới (Enter để chọn)
settings-model-use = Dùng “{ $name }”
