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
unit-auto = Auto
# A size: $value is the number with your decimal separator ("50.5"), $unit one of the units above.
# The {" "} is a non-breaking space, so the number and the unit stay on one line.
size = { $value }{" "}{ $unit }
# A share: $value is "75.8". French and others put a non-breaking space before %, Turkish puts % first.
percent = { $value }{" "}%
# A date: $y = 2026, $m = 03, $d = 07 (already zero-padded). Use your usual numeric order.
date = { $y }-{ $m }-{ $d }
# Date and time: $date from above, $time is "14:05".
datetime = { $date } { $time }
# A duration in seconds: $s is "0.8" or "12".
seconds = { $s }{" "}s
# How long ago something happened.
ago-now = just now
ago-min = { $n } min ago
ago-hours = { $n } h ago
ago-days = { $n ->
    [one] { $n } day ago
   *[other] { $n } days ago
}

## Common words

# Button in confirmation dialogs.
cancel = Cancel
# Tooltip of an × button that closes a panel.
close = Close
# Context menu item: shows the file in the system file manager. Windows and macOS.
reveal-explorer = Show in Explorer
reveal-finder = Show in Finder

## Toolbar (tooltips of icon buttons, short labels)

toolbar-drives = Drives
# Tooltip; the shortcut (Ctrl+O) is added after it.
toolbar-choose-folder = Choose folder…
toolbar-scan-parent = Scan the parent folder
# Tooltips; the shortcut (Esc / F5) is added after them.
toolbar-stop = Stop
toolbar-rescan = Rescan
toolbar-show-files = Show files in the tree
toolbar-treemap = Treemap
toolbar-findings-only = Show only the assistant's findings
# Toolbar button that gives Heft administrator rights to read protected folders. Keep it short.
toolbar-admin = Administrator
toolbar-admin-waiting = Waiting for approval…
toolbar-admin-tip = Read protected folders without restarting
search-placeholder = Search names

# What the sizes in the tree and on the map measure. Segmented control: keep each one short.
mode-size = Size
# Space the files really take on the disk (clusters), not their length.
mode-allocated = On disk
mode-files = Files
mode-percent = Percent

# Tabs above the table.
tab-tree = Tree
tab-top-files = Largest files
tab-extensions = Extensions

## Table columns (narrow: about 12 characters)

col-name = Name
col-size = Size
col-allocated = On disk
col-files = Files
col-folders = Folders
# Share of the parent folder, drawn as a bar.
col-percent = % of parent
col-modified = Modified
col-path = Path
col-extension = Extension

table-scanning = Scanning…
table-unreadable = This folder could not be read
table-unreadable-hint = Try again as administrator
table-no-match = Nothing matches the search
table-empty = This folder is empty
# Next to a row while it is being moved to the trash or deleted.
table-deleting = deleting…
panel-after-scan = Available when the scan ends
panel-empty = Nothing to show here

## File types (legend of the map, the Extensions tab)

type-video = Video
type-audio = Audio
type-images = Images
type-archives = Archives
type-documents = Documents
type-code = Code and text
type-programs = Programs
type-data = Databases and disks
type-models = AI models
type-system = System
type-other = Other

## Treemap

# Toggle that dims everything except what the assistant flagged.
map-spotlight = Spotlight
map-folder = Folder
# A block that joins many small files and folders.
map-small-items = Small items
map-items = { $n ->
    [one] { $n } item
   *[other] { $n } items
}
# $share is a percentage like "12.5 %".
map-share = { $share } of the map

## Status bar

status-scanning = Scanning
status-stopped = Stopped
status-done = Done
# Short labels before numbers: "Files 682,904".
status-files = Files
status-folders = Folders
status-size = Size
status-allocated = On disk
status-time = Time
# Scan speed.
status-rate = { $n } files/s
elev-waiting = Waiting for administrator approval…
elev-queued = Protected folders will be read when the scan ends
elev-reading = Reading protected folders…
elev-done = Protected folders read
elev-declined = Administrator access declined
# Folders the scan was not allowed to read.
denied-count = { $n } without access
denied-hint-mac = Allow Full Disk Access in System Settings › Privacy & Security, then click to read these folders again
denied-hint-reread = Click to read these folders again
denied-hint-admin = Click to read them as administrator, without restarting
# Free space of a disk: "120 GB free of 1 TB".
free-of = { $free } free of { $total }

## Start screen

start-title = What takes the space?
start-subtitle = Pick a disk, choose a folder or drop one here
start-volumes = Disks
start-recent = Recent folders

## Context menu of a row

menu-open = Open
menu-copy-path = Copy path
menu-scan-folder = Scan this folder
menu-ask-ai = Ask the assistant about this folder
menu-trash = Move to Recycle Bin
# The same on macOS, where the bin is called Trash. Every *-mac key: the text on macOS; without it the key above shows there.
menu-trash-mac = Move to Trash
menu-delete = Delete permanently

## Removing files

remove-trash-title = Move to Recycle Bin?
remove-trash-title-mac = Move to Trash?
remove-delete-title = Delete permanently?
# Dialog buttons.
remove-trash-ok = Move to Recycle Bin
remove-trash-ok-mac = Move to Trash
remove-delete-ok = Delete
remove-cannot-undo = This cannot be undone.
remove-self-warning = This contains Heft itself. Heft will stop working after removal.
remove-nothing = Nothing to remove: these paths are no longer in the scan
remove-items = { $n ->
    [one] { $n } item
   *[other] { $n } items
}
# A notification; $error is the system's message, usually in English.
op-failed = Did not work: { $error }
# A notification after a part of Heft failed and was stopped; $error is the program's message in English, $log the path of the log file.
internal-error = Internal error: { $error }. Heft keeps working; details are in { $log }

## Snapshots (a saved copy of the last scan, shown at once and refreshed in the background)

# Status bar: "Snapshot · 5 min ago". $age is one of the ago-… texts.
snapshot-age = Snapshot · { $age }
snapshot-updating = updating…
# Tooltip, first sentence. $when is a date and time.
snapshot-shown = Shown from the snapshot of { $when }.
snapshot-refreshing = A fresh scan runs in the background and replaces it when done.
snapshot-rescan = Rescan to bring it up to date.
snapshot-offer = The disk changed in folders from the analysis. Update the analysis?
# Button.
snapshot-offer-update = Update

## Version in the title bar

# Tooltip. $build is a commit and a date.
version-tip = Build { $build } · About and updates
version-new-tip = New version available: { $version }
# Small button in the title bar.
version-restart = New version available: restart

## About and updates (the window opened by a click on the version)

upd-stable = Stable
upd-dev-build = Development build
# $kind is upd-stable or upd-dev-build.
upd-current = Current version { $version } · { $kind }
upd-checking = Checking for updates…
upd-not-checked = Not checked yet
# $ago is one of the ago-… texts.
upd-last-checked = Last checked { $ago }
upd-check-now = Check now
upd-up-to-date = Heft is up to date.
# $error explains why, often in English (network messages).
upd-check-failed = Could not check for updates: { $error }
upd-new-version = New version available: { $version }
# $done and $total are sizes.
upd-downloading = Downloading and checking the signature… { $done } / { $total }
upd-installed = Installed version { $version }
upd-restart-hint = Restart Heft to run it. The same folder opens again.
upd-restart = Restart
upd-failed = The update was not installed
upd-release-page = Release page
# Button: download and install the new version.
upd-install = Update
upd-no-install-build = Started from a build folder: download the release by hand.
upd-no-install-readonly = The program folder is not writable: download the release by hand.
upd-no-install-bundle = Not started from Heft.app: download the release by hand.
upd-no-install = Download the release by hand.
upd-download = Download
upd-whats-new = What's new in Heft { $version }
# Small labels above version numbers.
upd-current-label = Current version
upd-new-label = New version
upd-no-notes = No release notes.
upd-skip = Skip this version
upd-skipped = Skipped: no dot on the version for this release
upd-auto = Check for updates automatically
upd-build = Build { $build }
# Why an update failed. $error is a system message, usually in English.
upd-err-key = bad public key: { $error }
upd-err-signature = bad signature: { $error }
upd-err-signature-text = bad signature: not text
upd-err-verify = the signature does not match: { $error }
upd-err-manifest = bad release description: { $error }
upd-err-manifest-other = the release description is signed for another file
upd-err-address = unexpected download address { $url }
upd-err-file-other = the file is signed as another file
upd-err-too-large = the file is larger than the release description says
upd-err-size = downloaded { $got } bytes, expected { $want }
upd-err-checksum = the SHA-256 checksum does not match
upd-err-no-build = this release has no build for this computer
upd-err-move-old = could not move the running copy aside: { $error }
upd-err-move-new = could not put the new version in place: { $error }
upd-err-archive = the downloaded archive does not contain Heft.app
# The interface language picker.
lang-label = Language
# First item of the list: follow the system. $name is that language's own name.
lang-system = System ({ $name })
# About page: copy the text that tells the person's own AI agent (Claude Code, Codex...) how to connect to Heft as an MCP server.
mcp-connect-title = Connect to your AI agent
mcp-connect-hint = Lets Claude Code, Codex and other agents read Heft's scans. Copy the setup text and paste it into your agent.
mcp-connect-copy = Copy setup text
mcp-connect-copied = Copied. Paste it into your agent's chat: it will connect Heft by itself.

## The assistant: verdicts (how safe removing something is)

verdict-safe = Safe
verdict-probably-safe = Probably safe
# Needs the person to look before deciding.
verdict-review = Check first
verdict-keep = Keep
# Heading of the group of findings shown only to explain them.
ai-group-keep = Leave as is

## The assistant: the panel with its findings

# Button in the toolbar that opens the panel; "AI" is fine to keep short.
ai-chip = AI
ai-chip-error = AI · error
ai-chip-freeable = AI · { $size }
ai-offline-tip = The assistant is not available. Click to open the findings panel
# Title of the panel with the assistant's findings.
ai-insights = Findings
ai-chat = Chat
ai-thinking = Thinking
# Tool calls made so far in this answer.
ai-steps = { $n ->
    [one] { $n } step
   *[other] { $n } steps
}
ai-stop = Stop
ai-can-free = Can be freed
ai-nothing-yet = Nothing is flagged yet. The assistant looks at this scan and suggests what is safe to remove; it never deletes anything itself.
# Main button: the standard analysis.
ai-analyze = Analyse this disk
# Under the big number of what can be freed.
ai-safe-and-probably = safe and probably safe
ai-what-takes = What takes the space
ai-selected = { $n ->
    [one] { $n } selected
   *[other] { $n } selected
}
ai-trash-selected = Move to Recycle Bin…
ai-trash-selected-mac = Move to Trash…
# Card of one finding.
ai-card-folders = { $n ->
    [one] { $n } folder
   *[other] { $n } folders
}
ai-card-after = after removal:
ai-card-more = { $n ->
    [one] + { $n } smaller one
   *[other] + { $n } smaller ones
}
ai-card-show = Show
ai-card-ask = Ask the assistant
ai-card-hide = Hide
# Status texts.
ai-status-offline = the assistant is not available
ai-status-starting = starting the assistant
ai-status-nokey = add a DeepSeek API key in the assistant settings
ai-status-failed = the answer failed

# Questions sent to the assistant by buttons; the person sees them in the chat.
ask-delete = What can I delete?
ask-space = What takes the most space?
ask-what-folder = What is this folder?
ask-folder = What is this folder, and can any of it be removed?
# $title is the name of a finding.
ask-group = Tell me more about the group “{ $title }”: what is in it and what happens if I remove it?

## The assistant: chat

chat-placeholder = Ask the assistant…
chat-placeholder-queue = Type: it goes out after the answer…
chat-untitled = Untitled chat
chat-new = New chat
chat-settings = Assistant settings
# Tooltip; $pct is a whole number of percent.
chat-settings-memory = Assistant settings · memory { $pct }%
chat-jump-latest = Jump to latest
chat-opening = Opening the chat…
chat-intro-title = How can I help?
chat-intro-body = The assistant sees this scan: folder sizes, file types and ages. It only recommends; deleting is always your click.
chat-queue-held = Queued, not sent: the answer was stopped
chat-queue-waiting = Queued: goes out after the answer
chat-send = Send
# Small button: put the queued message into the running answer.
chat-queue-now = Now
chat-queue-now-tip = Add it to the current answer
chat-send-tip = Send (Enter); Shift+Enter: new line
chat-copied = Copied
chat-stopped = Stopped
chat-compacting = Shortening the conversation memory…
chat-compacted = Conversation memory shortened
chat-compact-failed = Could not shorten the conversation memory
# Labels in the developer details of a tool call.
chat-tool = Tool
chat-request = Request
chat-result = Result
chat-no-result = (no result)
chat-running = running…
# Error cards in the chat.
err-nokey-title = The assistant needs a DeepSeek key
err-nokey-body = Paste your key in the assistant settings; it is stored encrypted for this user.
err-nokey-action = Add the key
err-network-title = No connection to DeepSeek
err-network-body = The request did not go through. Check the connection and try again.
err-other-title = Something went wrong
err-other-body = The assistant could not finish this answer.
err-retry = Try again
err-details = Details for developers
err-hide-details = Hide details

## The assistant: list of chats and settings

chats-title = Chats
chats-removed = Chat removed from the list
chats-undo = Undo
chats-empty = No chats yet
chats-busy = Other chats open when the answer is finished
settings-key = DeepSeek key
settings-key-store-win = Stored encrypted for this Windows user (DPAPI); never shown again or sent anywhere but DeepSeek.
settings-key-store-mac = Stored in your macOS Keychain; never shown again or sent anywhere but DeepSeek.
settings-key-store-other = Stored in Heft's data folder for this user; never sent anywhere but DeepSeek.
# Followed by the last four characters of the key.
settings-key-saved = Key saved
settings-key-remove = Remove key
settings-key-save = Save
settings-starting = The assistant is starting…
settings-key-checking = Checking the key with DeepSeek…
settings-key-ok = The key works.
# $balance is an amount with its currency, like "12.50 USD".
settings-key-ok-balance = The key works. Balance: { $balance }
settings-key-rejected = DeepSeek did not accept this key. Remove it and paste the right one.
settings-key-offline = Could not reach DeepSeek to check the key; it is saved.
# Link; platform.deepseek.com is an address, keep it.
settings-key-get = Get a key at platform.deepseek.com
settings-model = Model
# How long the model thinks before answering.
settings-reasoning = Reasoning
effort-default = Default
effort-off = Off
effort-low = Low
effort-high = High
effort-max = Max
settings-actions = Actions
settings-details = Always show details (requests and results)
settings-memory = Memory
# $pct is a whole number of percent.
settings-memory-used = This chat uses { $pct }%
settings-memory-hint = When it fills up, the assistant shortens the conversation by itself.

## The assistant: what it is doing, as lines in the chat (running / done)
## $path is a folder name, $title a finding's name, $what a file type or name, $query a web search, $host a site.

act-overview-run = Looking at the disk as a whole
act-overview-done = Looked at the disk as a whole
act-list-run = Looking inside { $path }
act-list-done = Looked inside { $path }
act-describe-run = Studying { $path }
act-describe-done = Studied { $path }
act-find-run = Searching for { $what }
act-find-done = Searched for { $what }
act-find-files-run = Searching files
act-find-files-done = Searched files
act-detect-run = Checking caches, builds and temporary files
act-detect-done = Checked caches, builds and temporary files
act-query-run = Counting over the scan
act-query-done = Counted over the scan
act-look-run = Looking at the map of { $path }
act-look-done = Looked at the map of { $path }
act-look-disk-run = Looking at the map of the disk
act-look-disk-done = Looked at the map of the disk
act-image-run = Studying the picture
act-image-done = Studied the picture
act-apps-run = Checking installed programs
act-apps-done = Checked installed programs
act-web-search-run = Searching the web: “{ $query }”
act-web-search-done = Searched the web: “{ $query }”
act-web-read-run = Reading { $host }
act-web-read-done = Read { $host }
act-flag-run = Flagging: { $title }
act-flag-done = Flagged: { $title }
act-unflag-run = Removing the flag: { $title }
act-unflag-done = Removed the flag: { $title }
act-highlight-run = Highlighting { $path }
act-highlight-done = Highlighted { $path }
act-summary-run = Writing the summary
act-summary-done = Wrote the summary
act-tip-run = Writing a tip
act-tip-done = Left a tip
act-clear-run = Clearing my marks
act-clear-done = Cleared my marks
act-skill-run = Opening the disk analysis guide
act-skill-done = Opened the disk analysis guide
act-read-run = Reading a file
act-read-done = Read a file
# $name is a tool's technical name.
act-other-run = Working…
act-other-done = Ran { $name }
# $action is one of the …-done lines above, with a small first letter (except in German).
act-failed = Failed: { $action }
act-thinking-run = Thinking…
act-thinking-done = Thought it over
# Collapsed block of a finished answer: "4 actions · 6 s".
act-count = { $n ->
    [one] { $n } action
   *[other] { $n } actions
}

## Ready-made groups the assistant finds (detect). Title: short, a kind of thing.
## Consequence: what happens after removal, lowercase, no full stop.

detect-build-title = Build output
detect-build-consequence = rebuilt by the next build of that project; the first build is slower
detect-deps-title = Project dependencies (node_modules, venv)
detect-deps-consequence = restored by npm install or pip install in that project
detect-pkg-cache-title = Package manager caches
detect-pkg-cache-consequence = packages are downloaded again when needed
detect-app-cache-title = Browser and app caches
detect-app-cache-consequence = apps recreate them; close the app first
detect-temp-title = Temporary files
detect-temp-consequence = nothing; files in use are skipped
detect-logs-title = Log files
detect-logs-consequence = only needed for troubleshooting
detect-dumps-title = Crash dumps
detect-dumps-consequence = only developers analysing old crashes need them
detect-old-downloads-title = Old installers and disk images in Downloads
detect-old-downloads-consequence = download again if you need to reinstall
detect-big-old-title = Big files untouched for over a year
detect-big-old-consequence = depends on the file: check each one
detect-duplicates-title = Large files that look duplicated
detect-duplicates-consequence = same name and size in different folders; keep one copy (contents not compared)
detect-recycle-title = Recycle Bin
detect-recycle-title-mac = Trash
detect-recycle-consequence = deleted files can no longer be restored
detect-system-files-title = Hibernation and page files
detect-system-files-consequence = managed by the system; shrink them in system settings, never delete
detect-models-title = AI model weights
detect-models-consequence = the models must be downloaded again (often many GB)
detect-vm-title = Virtual machines and Docker disks
detect-vm-consequence = everything inside the virtual machine or container is lost
detect-games-title = Game libraries
detect-games-consequence = games must be downloaded again; uninstall them in the launcher
detect-old-system-title = Previous Windows installation
detect-old-system-consequence = you can no longer roll back to the previous Windows; remove it with Disk Cleanup
detect-backups-title = Device backups
detect-backups-consequence = the backup is lost; keep the newest one
detect-other-title = Other

## Made-up findings for screenshots and testing (HEFT_AI_DEMO). Written like the assistant's.

demo-rust-title = Rust build output
demo-rust-reason = Compiled files of Rust projects (target folders next to Cargo.toml). Cargo writes them on every build and can always recreate them; incremental caches grow without limit over months.
demo-rust-consequence = rebuilt on the next cargo build, which takes longer once
demo-tools-title = Tool caches
demo-tools-reason = Caches of Python, test runners and web bundlers. Each tool fills them again on its next run.
demo-tools-consequence = the first run of each tool is a little slower
demo-node-title = Node.js dependencies
demo-node-reason = Installed npm packages of JavaScript projects. npm install restores them from package-lock.json, but an old project may no longer install cleanly.
demo-node-consequence = run npm install in the project before working on it again
demo-venv-title = Python virtual environments
demo-venv-reason = Separate Python installs with a project's packages. They are recreated from requirements or pyproject, at the cost of a download.
demo-venv-consequence = recreate with uv sync or pip install -r requirements.txt
demo-dist-title = Build and release output
demo-dist-reason = Folders that usually hold generated files, but sometimes hold the only copy of a release build. Look inside before removing.
demo-dist-consequence = rebuilt by the project's build, if it still builds
demo-git-title = Git history
demo-git-reason = The full history of each repository. Removing it loses every commit not pushed anywhere.
# $name is a folder name, $share a percentage.
demo-summary-share = { $name }: { $share } of this folder
demo-summary-build = { $n ->
    [one] Build output and dependencies of { $n } project, spread over many folders
   *[other] Build output and dependencies of { $n } projects, spread over many folders
}
demo-largest-label = largest file
demo-largest-note = The largest single file in this scan.
# $title is a finding's name, $size a size.
demo-tip-first = { $title }: { $size }. Running cargo clean in each project frees it.
demo-tip-sort = Switch to “On disk” to see what really occupies the disk.
demo-status = checking caches in AppData

## Through what the assistant runs (settings), agents and other API providers
settings-via = Assistant runs through
settings-via-auto = Automatic
settings-via-auto-hint = A key saved here wins; without one, Claude Code or Codex if installed and signed in.
settings-via-key = API key
settings-via-detecting = looking…
settings-via-missing = not installed
settings-via-signed-out = not signed in
settings-agent-model = Model
settings-agent-default = agent's default
settings-recommended = recommended
settings-agent-other = Another model (Enter to use)
settings-agent-note = Works on your { $agent } subscription and its limits. Heft gives it only its own tools and web search: no commands, no files, nothing deleted.
settings-provider = Provider
settings-provider-custom = OpenAI-compatible
settings-api-base = Address (base URL), Enter to save
settings-api-model = Model, Enter to save
settings-api-key = { $provider } key
settings-api-key-store-win = Stored encrypted for this Windows user (DPAPI); never shown again or sent anywhere but { $provider }.
settings-api-key-store-mac = Stored in your macOS Keychain; never shown again or sent anywhere but { $provider }.
settings-api-key-store-other = Stored in Heft's data folder for this user; never sent anywhere but { $provider }.
settings-api-key-checking = Checking the key with { $provider }…
settings-api-key-rejected = { $provider } did not accept this key. Remove it and paste the right one.
settings-api-key-offline = Could not reach { $provider } to check the key; it is saved.
settings-api-key-get = Get a { $provider } key
err-nokey-agents = Or install Claude Code or Codex and sign in: the assistant will use it without a key.
settings-via-unsupported = not supported
agent-unsupported = This { $agent } installation is not supported: Heft cannot lock it down. Update it or choose another option in the assistant settings.
settings-models-refresh = Refresh the list
settings-models-refreshing = updating the list…
settings-models-more = More models: { $n }. Find one below (Enter to choose)
settings-model-use = Use “{ $name }”
