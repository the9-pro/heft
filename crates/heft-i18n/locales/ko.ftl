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
unit-auto = 자동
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
seconds = { $s }초
# How long ago something happened.
ago-now = 방금 전
ago-min = { $n }분 전
ago-hours = { $n }시간 전
ago-days = { $n }일 전

## Common words

# Button in confirmation dialogs.
cancel = 취소
# Tooltip of an × button that closes a panel.
close = 닫기
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = 파일 탐색기에서 보기
reveal-finder = Finder에서 보기

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = 드라이브
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = 폴더 선택…
toolbar-scan-parent = 상위 폴더 스캔
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = 중지
toolbar-rescan = 다시 스캔
toolbar-show-files = 트리에 파일 표시
toolbar-treemap = 트리맵
toolbar-findings-only = 어시스턴트가 찾은 항목만 표시
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = 관리자
toolbar-admin-waiting = 승인 대기 중…
toolbar-admin-tip = 다시 시작하지 않고 보호된 폴더 읽기
search-placeholder = 이름 검색

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = 크기
# Space the files really take on the disk (clusters), not their length.
mode-allocated = 할당 크기
mode-files = 파일 수

# Tabs above the table.
tab-tree = 트리
tab-top-files = 큰 파일
tab-extensions = 확장명

## Table columns (narrow: about 12 characters)

col-name = 이름
col-size = 크기
col-allocated = 할당 크기
col-files = 파일
col-folders = 폴더
# Share of the parent folder, drawn as a bar.
col-percent = 상위 비율
col-percent-tip-size = 속한 폴더에서 차지하는 비율 (크기 기준)
col-percent-tip-allocated = 속한 폴더에서 차지하는 비율 (디스크 사용량 기준)
col-percent-tip-files = 속한 폴더에서 차지하는 비율 (파일 수 기준)
col-modified = 수정한 날짜
col-path = 경로
col-extension = 확장명

table-scanning = 스캔하는 중…
table-unreadable = 이 폴더를 읽을 수 없습니다
table-unreadable-hint = 관리자 권한으로 다시 시도하세요
table-unreadable-hint-mac = 시스템 설정 › 개인정보 보호 및 보안에서 전체 디스크 접근 권한을 허용한 다음 다시 검사하세요
table-no-match = 검색 결과가 없습니다
table-empty = 비어 있는 폴더입니다
table-missing = 이 폴더를 찾을 수 없습니다
table-missing-hint = 폴더가 이동되거나 삭제되었거나, 드라이브가 연결되어 있지 않을 수 있습니다
table-no-findings = 어시스턴트가 여기서 표시한 항목이 없습니다
# Next to a row while it is being moved to the trash or deleted.
table-deleting = 삭제하는 중…
table-shared-file = 이 파일은 디스크의 여러 위치에 있지만 실제로는 한 번만 저장됩니다. 크기는 그중 한 곳에만 계산됩니다.
panel-after-scan = 스캔이 끝나면 사용할 수 있습니다
panel-empty = 표시할 내용이 없습니다

## File types (legend of the map, the Extensions tab)

type-video = 동영상
type-audio = 오디오
type-images = 이미지
type-archives = 압축 파일
type-documents = 문서
type-code = 코드 및 텍스트
type-programs = 프로그램
type-data = 데이터베이스 및 디스크
type-models = AI 모델
type-system = 시스템
type-other = 기타

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = 강조
map-folder = 폴더
# A block that joins many small files and folders.
map-small-items = 작은 항목
map-items = 항목 { $n }개
# $share is a percentage like "12.5 %".
map-share = 전체의 { $share }

## Status bar

status-scanning = 스캔 중
status-stopped = 중지됨
status-done = 완료
# Short labels before numbers: "Files 682,904".
status-files = 파일
status-folders = 폴더
status-size = 크기
status-allocated = 할당 크기
status-system-volumes = macOS 자체가 시작 파일과 메모리용으로 { $size }을(를) 더 사용합니다. 로컬 스냅숏이 차지하는 공간도 포함되지 않았습니다.
status-time = 시간
# Scan speed.
status-rate = 초당 { $n }개
elev-waiting = 관리자 승인을 기다리는 중…
elev-queued = 스캔이 끝나면 보호된 폴더를 읽습니다
elev-reading = 보호된 폴더를 읽는 중…
elev-done = 보호된 폴더를 읽었습니다
elev-partial = 아직 보호된 폴더가 있습니다
elev-declined = 관리자 권한이 거부되었습니다
# Folders the scan was not allowed to read.
denied-count = 접근 불가 { $n }개
denied-hint-mac = 시스템 설정 › 개인정보 보호 및 보안에서 전체 디스크 접근 권한을 허용한 다음, 클릭해 이 폴더를 다시 읽으세요
denied-hint-reread = 클릭해서 이 폴더를 다시 읽기
denied-hint-admin = 클릭하면 다시 시작하지 않고 관리자 권한으로 읽습니다
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $total } 중 { $free } 사용 가능

## Start screen

start-title = 무엇이 공간을 차지하고 있을까요?
start-subtitle = 디스크나 폴더를 선택하거나 여기에 폴더를 끌어다 놓으세요
start-volumes = 디스크
start-recent = 최근 폴더

## Context menu of a row

menu-open = 열기
menu-copy-path = 경로 복사
menu-scan-folder = 이 폴더 스캔
menu-ask-ai = 이 폴더에 대해 어시스턴트에게 질문
menu-trash = 휴지통으로 이동
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = 휴지통으로 이동
menu-delete = 완전히 삭제

## Removing files

remove-trash-title = 휴지통으로 이동할까요?
remove-trash-title-mac = 휴지통으로 이동할까요?
remove-delete-title = 완전히 삭제할까요?
# Dialog buttons.
remove-trash-ok = 휴지통으로 이동
remove-trash-ok-mac = 휴지통으로 이동
remove-delete-ok = 삭제
remove-cannot-undo = 이 작업은 되돌릴 수 없습니다.
remove-self-warning = 선택 항목에 Heft 자체가 포함되어 있습니다. 삭제하면 Heft가 작동하지 않습니다.
remove-shared-note = 이 파일 중 일부는 다른 폴더에서도 사용하고 있어, 확보되는 공간이 크기보다 적을 수 있습니다.
remove-last-copy-warning = Heft가 확인한 바로는 강조 표시된 항목의 사본이 하나도 남지 않습니다.
remove-nothing = 삭제할 항목이 없습니다. 이 경로는 더 이상 스캔 결과에 없습니다
remove-items = 항목 { $n }개
# A notification; $error is the system's message, usually in English.
op-failed = 실패했습니다: { $error }
internal-error = 내부 오류: { $error }. Heft는 계속 작동합니다. 자세한 내용은 { $log }
crash-closed = 오류로 인해 Heft가 종료되었습니다. 자세한 내용은 { $log }에 있습니다
crash-no-start = Heft를 시작할 수 없습니다: { $error }. 자세한 내용은 { $log }에 있습니다
crash-folder-left-out = { $folder }을(를) 표시하는 중 오류로 Heft가 종료되어, 그 폴더 없이 다시 시작했습니다. 자세한 내용은 { $log }에 있습니다
mac-menu-about = Heft 정보
mac-menu-hide = Heft 가리기
mac-menu-hide-others = 다른 항목 가리기
mac-menu-show-all = 모두 보기
mac-menu-quit = Heft 종료
mac-menu-edit = 편집
mac-menu-undo = 실행 취소
mac-menu-redo = 실행 복귀
mac-menu-cut = 오려두기
mac-menu-copy = 복사
mac-menu-paste = 붙여넣기
mac-menu-select-all = 전체 선택
mac-menu-window = 윈도우
mac-menu-minimize = 최소화
mac-menu-close = 윈도우 닫기

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = 스냅샷 · { $age }
snapshot-updating = 갱신 중…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = { $when }의 스냅샷을 표시하고 있습니다.
snapshot-refreshing = 백그라운드에서 새로 스캔하며, 끝나면 이 내용을 대체합니다.
snapshot-rescan = 최신 상태로 보려면 다시 스캔하세요.
snapshot-offer = 분석한 폴더의 내용이 바뀌었습니다. 분석을 갱신할까요?
# Button.
snapshot-offer-update = 갱신

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = 빌드 { $build } · 정보 및 업데이트
version-new-tip = 새 버전이 있습니다: { $version }
# Small button in the title bar.
version-restart = 새 버전 있음: 다시 시작
version-restarting = 다시 시작하는 중…
version-restart-waiting = 삭제가 끝나면 Heft가 다시 시작됩니다…
version-restart-failed = 새 버전이 시작되지 않았습니다: { $error }. 이 창은 계속 사용할 수 있습니다. 다음에 Heft가 열리지 않으면 릴리스 페이지에서 다시 내려받으세요.

## About and updates (the window opened by a click on the version)

upd-stable = 정식 버전
upd-dev-build = 개발 빌드
# $kind is upd-stable or upd-dev-build.
upd-current = 현재 버전 { $version } · { $kind }
upd-checking = 업데이트를 확인하는 중…
upd-not-checked = 아직 확인하지 않음
# $ago is one of the ago-… texts.
upd-last-checked = 마지막 확인: { $ago }
upd-check-now = 지금 확인
upd-up-to-date = Heft가 최신 버전입니다.
# $error explains why, often in English (network messages).
upd-check-failed = 업데이트를 확인하지 못했습니다: { $error }
upd-check-failing = 마지막으로 업데이트 확인에 성공한 시각: { $ago }. 가장 최근 확인은 실패했습니다: { $error }
upd-new-version = 새 버전이 있습니다: { $version }
# $done and $total are sizes.
upd-downloading = 다운로드하고 서명을 확인하는 중… { $done } / { $total }
upd-installed = 버전 { $version } 설치 완료
upd-replaced = 더 최신 버전이 이미 설치되어 있습니다
upd-restart-hint = 다시 시작하면 새 버전이 실행됩니다. 열려 있던 폴더가 그대로 다시 열립니다.
upd-restart = 다시 시작
upd-failed = 업데이트를 설치하지 못했습니다
upd-release-page = 릴리스 페이지
# Button: download and install the new version.
upd-install = 업데이트
upd-no-install-build = 빌드 폴더에서 실행 중입니다. 릴리스를 직접 다운로드하세요.
upd-no-install-readonly = 프로그램 폴더에 쓸 수 없습니다. 릴리스를 직접 다운로드하세요.
upd-no-install-bundle = Heft.app에서 실행 중이 아닙니다. 릴리스를 직접 다운로드하세요.
upd-no-install = 릴리스를 직접 다운로드하세요.
upd-download = 다운로드
upd-whats-new = Heft { $version }의 새로운 기능
# Small labels above version numbers.
upd-current-label = 현재 버전
upd-new-label = 새 버전
upd-no-notes = 릴리스 노트가 없습니다.
upd-skip = 이 버전 건너뛰기
upd-skipped = 건너뜀: 이 릴리스에는 버전 옆에 점이 표시되지 않습니다
upd-auto = 업데이트 자동 확인
upd-build = 빌드 { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = 공개 키가 올바르지 않음: { $error }
upd-err-signature = 서명이 올바르지 않음: { $error }
upd-err-signature-text = 서명이 올바르지 않음: 텍스트가 아님
upd-err-verify = 서명이 일치하지 않음: { $error }
upd-err-manifest = 릴리스 설명이 올바르지 않음: { $error }
upd-err-manifest-other = 릴리스 설명이 다른 파일용으로 서명되어 있음
upd-err-address = 예상하지 못한 다운로드 주소 { $url }
upd-err-file-other = 파일이 다른 파일로 서명되어 있음
upd-err-too-large = 파일이 릴리스 설명에 적힌 크기보다 큼
upd-err-size = { $got }바이트를 받았지만 { $want }바이트여야 함
upd-err-checksum = SHA-256 체크섬이 일치하지 않음
upd-err-no-build = 이 릴리스에는 이 컴퓨터용 빌드가 없음
upd-err-move-old = 실행 중인 사본을 옮기지 못함: { $error }
upd-err-move-new = 새 버전을 제자리에 놓지 못함: { $error }
upd-err-archive = 다운로드한 압축 파일에 Heft.app이 없음
# The interface language picker.
lang-label = 언어
# First item of the list: follow the system. $name is that language's own name.
lang-system = 시스템 ({ $name })
mcp-connect-title = 내 AI 에이전트에 연결
mcp-connect-hint = Claude Code, Codex 등 다른 에이전트가 Heft의 스캔 결과를 읽을 수 있습니다. 설정 텍스트를 복사해 에이전트에 붙여 넣으세요.
mcp-connect-copy = 설정 텍스트 복사
mcp-connect-copied = 복사됨. 에이전트 채팅에 붙여 넣으세요. 에이전트가 알아서 Heft에 연결합니다.

## The assistant: verdicts (how safe removing something is)

verdict-safe = 안전
verdict-probably-safe = 대체로 안전
# Needs the person to look before deciding.
verdict-review = 먼저 확인
verdict-keep = 유지
# Heading of the group of findings shown only to explain them.
ai-group-keep = 그대로 두기

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · 오류
ai-chip-freeable = AI · { $size }
ai-offline-tip = 어시스턴트를 사용할 수 없습니다. 클릭하면 분석 결과 패널이 열립니다
# Title of the panel with the assistant's findings.
ai-insights = 분석 결과
ai-chat = 대화
ai-thinking = 생각하는 중
# Tool calls made so far in this answer.
ai-steps = { $n }단계
ai-stop = 중지
ai-can-free = 확보 가능
ai-nothing-yet = 아직 표시된 항목이 없습니다. 어시스턴트는 이 스캔 결과를 살펴보고 지워도 되는 항목을 제안할 뿐, 직접 삭제하지는 않습니다.
# Main button: the standard analysis.
ai-analyze = 이 디스크 분석
ai-analyze-via = { $via }을(를) 통해 작동합니다. 읽은 폴더와 파일 이름이 그곳으로 전송됩니다.
# Under the big number of what can be freed.
ai-safe-and-probably = 안전 및 대체로 안전
ai-what-takes = 공간을 차지하는 항목
ai-selected = { $n }개 선택됨
ai-trash-selected = 휴지통으로 이동…
ai-trash-selected-mac = 휴지통으로 이동…
# Card of one finding.
ai-card-folders = 폴더 { $n }개
ai-card-after = 삭제하면:
ai-card-more = + 작은 항목 { $n }개
ai-card-read-more = 더 보기
ai-card-less = 접기
ai-card-show = 보기
ai-card-ask = 어시스턴트에게 질문
ai-card-hide = 숨기기
ai-group-hidden = 숨김
ai-card-restore = 다시 표시
# Status texts.
ai-status-offline = 어시스턴트를 사용할 수 없습니다
ai-status-starting = 어시스턴트를 시작하는 중
ai-status-nokey = 어시스턴트 설정에서 DeepSeek API 키를 추가하세요
ai-status-nokey-api = 어시스턴트 설정에서 { $provider } 키를 추가하세요
ai-waiting = 어시스턴트가 준비되면 바로 시작합니다
ai-status-failed = 응답에 실패했습니다

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = 무엇을 지워도 될까요?
ask-space = 가장 많은 공간을 차지하는 것은 무엇인가요?
ask-what-folder = 이 폴더는 무엇인가요?
ask-folder = 이 폴더는 무엇이고, 지워도 되는 것이 있나요?
# $title is the name of a finding.
ask-group = “{ $title }” 그룹에 대해 더 알려주세요. 무엇이 들어 있고, 지우면 어떻게 되나요?

## The assistant: chat

chat-placeholder = 어시스턴트에게 질문하세요…
chat-placeholder-queue = 입력해 두면 응답이 끝난 뒤 전송됩니다…
chat-untitled = 제목 없는 대화
chat-new = 새 대화
chat-settings = 어시스턴트 설정
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = 어시스턴트 설정 · 메모리 { $pct }%
chat-jump-latest = 최신 메시지로 이동
chat-opening = 대화를 여는 중…
chat-intro-title = 무엇을 도와드릴까요?
chat-intro-body = 어시스턴트는 이 스캔 결과(폴더 크기, 파일 형식, 수정 시기)를 볼 수 있습니다. 제안만 하며, 삭제는 항상 직접 실행하셔야 합니다.
chat-queue-held = 대기 중, 전송되지 않음: 응답이 중지되었습니다
chat-queue-unsent = 대기 중, 아직 전송되지 않음
chat-queue-waiting = 대기 중: 응답이 끝나면 전송됩니다
chat-send = 보내기
# Small button: put the queued message into the running answer.
chat-queue-now = 지금
chat-queue-now-tip = 진행 중인 응답에 추가
chat-send-tip = 보내기(Enter), 줄 바꿈은 Shift+Enter
chat-copied = 복사됨
chat-stopped = 중지됨
chat-compacting = 대화 메모리를 압축하는 중…
chat-compacted = 대화 메모리를 압축했습니다
chat-compact-failed = 대화 메모리를 압축하지 못했습니다
chat-not-saved = 아직 저장되지 않았습니다 ({ $error }). Heft가 계속 시도합니다. 지금 닫으면 이 채팅이나 새 키가 사라질 수 있습니다.
chat-open-failed = 이 채팅을 열 수 없습니다: { $error }
chat-open-elsewhere = 이 채팅은 다른 Heft 창에서 열려 있습니다. 그쪽에서 이어 가세요.
chat-changed-elsewhere = 이 채팅은 다른 Heft 창에서 이어졌습니다. 여기서 열려면 Heft를 다시 시작하세요.
# Labels in the developer details of a tool call.
chat-tool = 도구
chat-request = 요청
chat-result = 결과
chat-no-result = (결과 없음)
chat-running = 실행 중…
# Error cards in the chat.
err-nokey-title = 어시스턴트에 DeepSeek 키가 필요합니다
err-nokey-body = 어시스턴트 설정에 키를 붙여넣으세요. 키는 이 사용자만 쓸 수 있도록 암호화되어 저장됩니다.
err-nokey-action = 키 추가
err-network-title = DeepSeek에 연결할 수 없습니다
err-network-body = 요청이 전달되지 않았습니다. 연결을 확인하고 다시 시도하세요.
err-other-title = 문제가 발생했습니다
err-other-body = 어시스턴트가 이 응답을 끝내지 못했습니다.
err-retry = 다시 시도
err-details = 개발자용 상세 정보
err-hide-details = 상세 정보 숨기기
err-provider-any = AI 제공업체
err-nokey-title-api = 어시스턴트에 { $provider } 키가 필요합니다
err-key-refused-title = { $provider }에서 키를 받아들이지 않았습니다
err-key-refused-body = 어시스턴트 설정에 올바른 키를 붙여넣으세요.
err-balance-title = { $provider }: 계정에 잔액이 없습니다
err-balance-body = 제공업체 웹사이트에서 계정에 충전한 다음 다시 시도하세요.
err-balance-action = 충전
err-limit-title = { $who }이(가) 지금은 답할 수 없습니다
err-limit-body = 사용 한도를 다 썼거나 서비스가 혼잡합니다. 잠시 기다린 후 다시 시도하세요.
err-network-title-api = { $provider }에 연결할 수 없습니다
err-signin-title = { $agent }에 다시 로그인해야 합니다
err-signin-body = { $agent }을(를) 열어 로그인한 다음 다시 시도하세요.
err-agent-title = { $agent }이(가) 답하지 못했습니다

## The assistant: list of chats and settings

chats-title = 대화
chats-removed = 목록에서 대화를 삭제했습니다
chats-undo = 실행 취소
chats-empty = 아직 대화가 없습니다
chats-busy = 응답이 끝나면 다른 대화를 열 수 있습니다
settings-key = DeepSeek 키
settings-key-store-win = 이 Windows 사용자용으로 암호화되어 저장됩니다(DPAPI). 다시 표시되지 않으며 DeepSeek 외에는 어디로도 전송되지 않습니다.
settings-key-store-mac = macOS 키체인에 저장됩니다. 다시 표시되지 않으며 DeepSeek 외에는 어디로도 전송되지 않습니다.
settings-key-store-other = 이 사용자의 Heft 데이터 폴더에 저장됩니다. DeepSeek 외에는 어디로도 전송되지 않습니다.
# Followed by the last four characters of the key.
settings-key-saved = 키 저장됨
settings-key-remove = 키 삭제
settings-key-save = 저장
settings-starting = 어시스턴트를 시작하는 중…
settings-key-checking = DeepSeek에서 키를 확인하는 중…
settings-key-ok = 키가 정상적으로 작동합니다.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = 키가 정상적으로 작동합니다. 잔액: { $balance }
settings-key-rejected = DeepSeek에서 이 키를 받아들이지 않았습니다. 키를 삭제하고 올바른 키를 붙여넣으세요.
settings-key-offline = DeepSeek에 연결하지 못해 키를 확인하지 못했습니다. 키는 저장되었습니다.
settings-key-no-balance = 키는 유효하지만 계정에 잔액이 없습니다 ({ $balance }). 충전하지 않으면 질문이 실패합니다.
settings-key-not-stored = 키를 저장할 수 없습니다: { $error }
settings-key-unreadable = 이전에 저장한 키를 읽을 수 없습니다. 다시 붙여넣으세요.
settings-key-change-lost = API 키의 마지막 변경 사항이 저장되지 않았고 ({ $error }) Heft를 닫으면 사라집니다. 어시스턴트 설정을 열어 키를 삭제한 다음 다시 입력하세요. macOS에서 키체인 접근을 요청하면 허용하세요.
settings-key-none = 키 없이 사용할 수 있습니다
settings-key-optional = 서버에 키가 필요 없으면 비워 두세요.
settings-engine-failed = 어시스턴트의 이 부분을 시작할 수 없어 지금은 키를 사용할 수 없습니다. Heft를 다시 시작한 뒤 시도하세요. { $error }
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = platform.deepseek.com에서 키 받기
settings-model = 모델
# How long the model thinks before answering.
settings-reasoning = 추론
effort-default = 기본
effort-off = 끄기
effort-low = 낮음
effort-high = 높음
effort-max = 최대
settings-actions = 작업
settings-details = 항상 상세 정보 표시(요청 및 결과)
settings-memory = 메모리
# $pct is a whole number of percent.
settings-memory-used = 이 대화에서 { $pct }% 사용 중
settings-memory-hint = 가득 차면 어시스턴트가 대화를 자동으로 압축합니다.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = 디스크 전체를 살펴보는 중
act-overview-done = 디스크 전체를 살펴봤습니다
act-list-run = { $path } 안을 살펴보는 중
act-list-done = { $path } 안을 살펴봤습니다
act-describe-run = { $path } 분석 중
act-describe-done = { $path } 분석을 마쳤습니다
act-find-run = { $what } 검색 중
act-find-done = { $what } 검색을 마쳤습니다
act-find-files-run = 파일 검색 중
act-find-files-done = 파일을 검색했습니다
act-detect-run = 캐시, 빌드 결과, 임시 파일을 확인하는 중
act-detect-done = 캐시, 빌드 결과, 임시 파일을 확인했습니다
act-query-run = 스캔 결과를 집계하는 중
act-query-done = 스캔 결과를 집계했습니다
act-look-run = { $path } 지도를 보는 중
act-look-done = { $path } 지도를 봤습니다
act-look-disk-run = 디스크 지도를 보는 중
act-look-disk-done = 디스크 지도를 봤습니다
act-image-run = 이미지를 살펴보는 중
act-image-done = 이미지를 살펴봤습니다
act-apps-run = 설치된 프로그램을 확인하는 중
act-apps-done = 설치된 프로그램을 확인했습니다
act-web-search-run = 웹 검색 중: “{ $query }”
act-web-search-done = 웹 검색을 마쳤습니다: “{ $query }”
act-web-read-run = { $host } 읽는 중
act-web-read-done = { $host } 읽기를 마쳤습니다
act-flag-run = 항목 표시 중: { $title }
act-flag-done = 항목을 표시했습니다: { $title }
act-unflag-run = 표시 해제 중: { $title }
act-unflag-done = 표시를 해제했습니다: { $title }
act-highlight-run = { $path } 강조 중
act-highlight-done = { $path } 강조를 마쳤습니다
act-summary-run = 요약 작성 중
act-summary-done = 요약을 작성했습니다
act-tip-run = 팁 작성 중
act-tip-done = 팁을 남겼습니다
act-clear-run = 표시를 지우는 중
act-clear-done = 표시를 지웠습니다
act-skill-run = 디스크 분석 안내서를 여는 중
act-skill-done = 디스크 분석 안내서를 열었습니다
act-read-run = 파일 읽는 중
act-read-done = 파일을 읽었습니다
# $name is a tool's technical name.
act-other-run = 작업 중…
act-other-done = 도구를 실행했습니다: { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = 실패: { $action }
act-thinking-run = 생각하는 중…
act-thinking-done = 생각을 마쳤습니다
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = 작업 { $n }개

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = 빌드 결과물
detect-build-consequence = 해당 프로젝트를 다시 빌드하면 만들어집니다. 처음 빌드는 더 느립니다
detect-deps-title = 프로젝트 종속성(node_modules, venv)
detect-deps-consequence = 해당 프로젝트에서 npm install 또는 pip install로 복원됩니다
detect-pkg-cache-title = 패키지 관리자 캐시
detect-pkg-cache-consequence = 필요할 때 패키지를 다시 다운로드합니다
detect-app-cache-title = 브라우저 및 앱 캐시
detect-app-cache-consequence = 앱이 다시 만듭니다. 먼저 앱을 종료하세요
detect-temp-title = 임시 파일
detect-temp-consequence = 영향 없음. 사용 중인 파일은 건너뜁니다
detect-logs-title = 로그 파일
detect-logs-consequence = 문제를 해결할 때만 필요합니다
detect-dumps-title = 크래시 덤프
detect-dumps-consequence = 예전 크래시를 분석하는 개발자만 필요로 합니다
detect-old-downloads-title = 다운로드 폴더의 오래된 설치 파일과 디스크 이미지
detect-old-downloads-consequence = 다시 설치해야 하면 다시 다운로드하세요
detect-big-old-title = 1년 넘게 열지 않은 큰 파일
detect-big-old-consequence = 파일마다 다르니 하나씩 확인하세요
detect-extra-copies-title = 불필요한 사본으로 보이는 큰 파일
detect-extra-copies-consequence = 각각 하나는 남습니다. 이름과 크기만 비교했으므로 삭제하기 전에 파일을 열어 확인하세요
detect-last-copies-consequence = 이 중 일부는 남게 될 사본을 Heft가 찾지 못했습니다. 이름과 크기만 비교했으므로 삭제하기 전에 다른 사본이 있는지 확인하세요
detect-old-archives-title = 다운로드 폴더의 오래된 압축 파일
detect-old-archives-consequence = 사진, 백업, 작업 파일의 유일한 사본일 수 있습니다. 먼저 내용을 확인하세요
detect-win-update-title = 내려받은 Windows 업데이트
detect-win-update-consequence = 아직 필요한 업데이트는 Windows가 다시 내려받습니다
detect-recycle-title = 휴지통
detect-recycle-title-mac = 휴지통
detect-recycle-consequence = 삭제한 파일을 더 이상 복원할 수 없습니다
detect-system-files-title = 최대 절전 모드 파일과 페이지 파일
detect-system-files-consequence = 시스템이 관리합니다. 시스템 설정에서 줄이고 직접 삭제하지는 마세요
detect-models-title = AI 모델 가중치
detect-models-consequence = 모델을 다시 다운로드해야 합니다(수 GB인 경우가 많음)
detect-vm-title = 가상 머신 및 Docker 디스크
detect-vm-consequence = 가상 머신이나 컨테이너 안의 모든 내용이 사라집니다
detect-games-title = 게임 라이브러리
detect-games-consequence = 게임을 다시 다운로드해야 합니다. 삭제는 게임 런처에서 하세요
detect-old-system-title = 이전 Windows 설치
detect-old-system-consequence = 이전 Windows로 되돌릴 수 없게 됩니다. 디스크 정리로 삭제하세요
detect-backups-title = 기기 백업
detect-backups-consequence = 백업이 사라집니다. 가장 최근 백업은 남겨 두세요
detect-other-title = 기타

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust 빌드 결과물
demo-rust-reason = Rust 프로젝트의 컴파일 결과 파일(Cargo.toml 옆의 target 폴더)입니다. Cargo가 빌드할 때마다 만들며 언제든 다시 만들 수 있습니다. 증분 캐시는 몇 달이 지나면 한없이 커집니다.
demo-rust-consequence = 다음 cargo build에서 다시 만들어지며, 처음 한 번은 더 오래 걸립니다
demo-tools-title = 도구 캐시
demo-tools-reason = Python, 테스트 러너, 웹 번들러의 캐시입니다. 각 도구가 다음에 실행될 때 다시 채웁니다.
demo-tools-consequence = 각 도구의 첫 실행이 조금 느려집니다
demo-node-title = Node.js 종속성
demo-node-reason = JavaScript 프로젝트에 설치된 npm 패키지입니다. npm install로 package-lock.json에서 복원할 수 있지만, 오래된 프로젝트는 더 이상 깨끗하게 설치되지 않을 수 있습니다.
demo-node-consequence = 프로젝트에서 다시 작업하기 전에 npm install을 실행하세요
demo-venv-title = Python 가상 환경
demo-venv-reason = 프로젝트의 패키지가 들어 있는 독립된 Python 설치입니다. requirements나 pyproject로 다시 만들 수 있으며, 다운로드가 필요합니다.
demo-venv-consequence = uv sync 또는 pip install -r requirements.txt로 다시 만드세요
demo-dist-title = 빌드 및 릴리스 결과물
demo-dist-reason = 보통은 자동 생성된 파일이 들어 있지만, 릴리스 빌드의 유일한 사본이 있을 때도 있는 폴더입니다. 지우기 전에 안을 확인하세요.
demo-dist-consequence = 프로젝트가 아직 빌드된다면 다시 빌드하면 만들어집니다
demo-git-title = Git 기록
demo-git-reason = 각 저장소의 전체 기록입니다. 지우면 어디에도 푸시하지 않은 커밋이 모두 사라집니다.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: 이 폴더의 { $share }
demo-summary-build = 여러 폴더에 흩어진 프로젝트 { $n }개의 빌드 결과물과 종속성
demo-largest-label = 가장 큰 파일
demo-largest-note = 이 스캔에서 가장 큰 파일입니다.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. 각 프로젝트에서 cargo clean을 실행하면 확보됩니다.
demo-tip-sort = “할당 크기”로 바꾸면 디스크를 실제로 차지하는 양을 볼 수 있습니다.
demo-status = AppData의 캐시를 확인하는 중

## Through what the assistant runs (settings), agents and other API providers
settings-via = 어시스턴트 실행 방식
settings-via-auto = 자동
settings-via-auto-hint = 여기에 저장한 키가 우선합니다. 키가 없으면 설치되어 로그인된 Claude Code 또는 Codex를 사용합니다.
settings-via-key = API 키
settings-via-detecting = 확인하는 중…
settings-via-missing = 설치되지 않음
settings-via-signed-out = 로그인되지 않음
settings-agent-model = 모델
settings-agent-default = 에이전트 기본값
settings-recommended = 권장
settings-agent-other = 다른 모델 (Enter로 사용)
settings-agent-note = { $agent } 구독과 그 한도로 동작합니다. Heft는 자체 도구와 웹 검색만 제공하며 명령, 파일 접근, 삭제는 없습니다.
settings-provider = 제공자
settings-provider-custom = OpenAI 호환
settings-api-base = 주소(기본 URL), Enter로 저장
settings-api-base-bad = 이 주소는 사용할 수 없습니다. https://로 시작하세요. http:// 주소는 이 컴퓨터와 로컬 네트워크에서만 작동합니다.
settings-api-base-missing = 먼저 서버 주소를 입력하세요. 예: http://localhost:11434/v1
settings-api-model = 모델, Enter로 저장
settings-api-key = { $provider } 키
settings-api-key-store-win = 이 Windows 사용자용으로 암호화되어 저장됩니다(DPAPI). 다시 표시되지 않으며 { $provider } 외에는 어디로도 전송되지 않습니다.
settings-api-key-store-mac = macOS 키체인에 저장됩니다. 다시 표시되지 않으며 { $provider } 외에는 어디로도 전송되지 않습니다.
settings-api-key-store-other = 이 사용자의 Heft 데이터 폴더에 저장됩니다. { $provider } 외에는 어디로도 전송되지 않습니다.
settings-api-key-checking = { $provider }에서 키를 확인하는 중…
settings-api-key-rejected = { $provider }에서 이 키를 받아들이지 않았습니다. 키를 삭제하고 올바른 키를 붙여넣으세요.
settings-api-key-offline = { $provider }에 연결하지 못해 키를 확인하지 못했습니다. 키는 저장되었습니다.
settings-api-key-get = { $provider } 키 받기
err-nokey-agents = 또는 Claude Code나 Codex를 설치하고 로그인하세요. 어시스턴트가 키 없이 사용합니다.
settings-via-unsupported = 지원되지 않음
agent-unsupported = 이 { $agent } 설치는 지원되지 않습니다. Heft가 제한을 걸 수 없습니다. 업데이트하거나 도우미 설정에서 다른 방법을 선택하세요.
settings-models-refresh = 목록 새로 고침
settings-models-refreshing = 목록을 새로 고치는 중…
settings-models-more = 다른 모델: { $n }. 아래에서 검색 (Enter로 선택)
settings-model-use = “{ $name }” 사용
drive-reading = 읽는 중…
drive-unavailable = 지금은 사용할 수 없음
opening-folder = { $path } 여는 중…
elev-failed = 관리자 권한으로 시작되지 않았습니다. 다시 시도하세요
elev-restart = Heft를 다시 시작해 업데이트를 마친 다음 다시 시도하세요
item-gone = 이 항목은 더 이상 디스크에 없습니다. 목록에서 제거했습니다
remove-admin-title = 관리자 권한이 필요합니다
remove-admin-trash = Windows에서는 관리자 권한 없이 Heft가 이 항목을 삭제할 수 없습니다. 관리자 권한으로 휴지통으로 이동할까요?
remove-admin-delete = Windows에서는 관리자 권한 없이 Heft가 이 항목을 삭제할 수 없습니다. 관리자 권한으로 완전히 삭제할까요? 이 작업은 되돌릴 수 없습니다.
remove-admin-ok = 관리자 권한으로 삭제
remove-other-disk = 삭제하지 않음: 이 폴더는 다른 디스크나 시스템 폴더로 연결되어 있어 그 안의 모든 것이 삭제됩니다. Heft는 그 내용을 계산하지 않았습니다
refused-bin-name = 이 항목이나 그것이 들어 있는 폴더의 이름 때문에 Windows가 휴지통에 넣을 수 없습니다. 삭제하려면 마우스 오른쪽 버튼으로 클릭한 다음 "완전히 삭제"를 선택하세요
refused-shell-name = Windows에서 이 항목을 열 수 없습니다. 이름이나 그것이 들어 있는 폴더의 이름이 마침표나 공백으로 끝나거나 시스템 예약어입니다
refused-unclear-name = 이름에 Windows가 처리할 수 없는 문자가 있거나 여기 있는 다른 항목과 구별할 수 없습니다. 아무것도 변경하지 않았습니다
refused-mount = 이 폴더 안에 다른 디스크가 연결되어 있습니다: { $path }. 먼저 연결을 해제하세요. 그렇지 않으면 그 안의 모든 것이 삭제됩니다
refused-mac-trash = { $error } macOS에서 Heft의 삭제를 허용하지 않으면 Finder에서 이 항목을 휴지통으로 옮기세요
err-setup-title = 어시스턴트를 시작할 수 없습니다
err-setup-settings = 설정 열기
agent-missing = 이 컴퓨터에서 { $agent }을(를) 찾을 수 없습니다. 설치하고 로그인한 다음 다시 시도하거나, 설정에서 다른 옵션을 선택하세요.
agent-signed-out = { $agent }에 로그인되어 있지 않습니다. { $agent }을(를) 한 번 열어 로그인한 다음 다시 시도하거나, 설정에서 다른 옵션을 선택하세요.
snapshot-lost = 폴더를 사용할 수 없음
snapshot-lost-tip = 폴더를 읽을 수 없습니다. 드라이브 연결이 끊겼을 수 있습니다. 연결한 다음 F5를 누르세요. 그때까지는 마지막 검사 결과가 표시됩니다.
remove-size-folder = 디스크 사용량 { $size }, 파일 { $n }개
remove-warn-system = 시스템과 프로그램이 이 폴더를 필요로 합니다. 삭제하면 제대로 작동하지 않을 수 있습니다.
remove-warn-system-file = 이 파일은 시스템이 직접 관리합니다. 수동으로 삭제하지 마세요.
remove-warn-git = 프로젝트의 기록이 들어 있습니다. 다른 곳에 업로드하지 않은 작업은 사라집니다.
remove-warn-browser = 브라우저의 북마크, 비밀번호, 방문 기록, 로그인 정보가 여기에 저장되어 있습니다.
remove-warn-installer = 설치된 프로그램을 복구, 업데이트 또는 제거하는 데 필요합니다.
remove-warn-keep = Heft는 이 폴더를 그대로 두기를 권합니다. 아직 필요로 하는 것이 있습니다.
remove-binned = { $size }을(를) 휴지통으로 이동했습니다. 휴지통을 비우면 공간이 확보됩니다.
remove-binned-mac = { $size }을(를) 휴지통으로 이동했습니다. 휴지통을 비우면 공간이 확보됩니다.
remove-bin-open = 휴지통 열기
remove-bin-open-mac = 휴지통 열기
remove-bin-refuse = 이미 휴지통에 있습니다. 공간을 확보하려면 휴지통을 비우세요.
remove-bin-refuse-mac = 이미 휴지통에 있습니다. 공간을 확보하려면 휴지통을 비우세요.
ai-bin-hint = 휴지통을 비우면 이 공간이 확보됩니다.
ai-bin-hint-mac = 휴지통을 비우면 이 공간이 확보됩니다.
remove-failed = 삭제하지 못함: { $total }개 중 { $n }개
remove-partial = 일부 파일은 이미 삭제되었을 수 있습니다 ({ $error }). 다시 검사해 남은 항목을 확인하세요.
remove-at-least = 최소 { $size }
remove-uncounted-warning = Heft가 이 안의 모든 항목을 집계하지 못했습니다. 표시된 것보다 더 많이 삭제됩니다.
refused-protected = 드라이브 전체이거나 Windows, 설치된 프로그램 또는 사용자 프로필이 들어 있는 폴더입니다. Heft는 이런 항목을 관리자 권한으로 삭제하지 않습니다. 변경된 것은 없습니다
remove-admin-needed = 삭제하려면 관리자 권한이 필요한 항목: { $n }개
remove-admin-continue = 계속…
remove-failed-internal = 내부 오류
ai-removing = { $total }개 중 { $n }개 삭제하는 중…
close-removing = 아직 항목 { $n }개를 삭제하는 중입니다. 끝나면 Heft가 종료됩니다. 지금 바로 닫으려면 한 번 더 닫으세요.
restart-removing = 아직 항목 { $n }개를 삭제하는 중입니다. 끝나면 Heft가 다시 시작됩니다.
