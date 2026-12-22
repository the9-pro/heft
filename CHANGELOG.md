# Changelog

## 0.1.6

A large review of the whole app: about 200 fixes.

Removing files
- "Large files that look duplicated" no longer puts every copy on the list: one copy of each file always stays out, and Heft warns before the last copy goes. The card says plainly that only names and sizes match, not that the contents were compared.
- Only real system temp folders count as safe. A folder of your own named temp or tmp no longer does.
- A folder whose name ends in a dot or a space is no longer confused with its neighbour.
- The confirmation shows the size and the number of files, and warns about system folders, other disks and files shared by several folders.
- Heft asks before it removes something with administrator rights.
- Closing or restarting Heft waits for a removal that is still running.

Numbers
- Files compressed by Windows (CompactOS) and files that are open in a program show their real size on disk. Folders that share files keep the same size from scan to scan.
- Free space is refreshed after a removal. Scanning a big disk takes about a third less memory.

Window
- Windows: no extra Microsoft component is needed any more ("VCRUNTIME140.dll was not found").
- A saved scan and its findings survive when the disk is unplugged.
- Esc in the search box or the chat no longer stops the scan. Folders found by search open. File names stay readable in a narrow window.
- One slow network drive no longer hides the other disks on the start screen.
- macOS: a menu bar with Cmd+Q, and the Trash without a permission question.

Assistant
- Claude Code and Codex are found without a restart after you install them or sign in, and a conversation continues when the agent has lost its session.
- Errors say what really went wrong instead of blaming the DeepSeek connection.
- Works through system proxies and with a model server on your own network. Two windows no longer overwrite each other's chats and keys.
- Links in answers open web pages only, and the page reader opens only addresses that came from a search or from you.

heft mcp
- Answers say how old the data is, deleted folders are not answered from memory, and memory is given back when idle.

## 0.1.5

- Codex as the assistant is now held to Heft's own tools and web search. Recent Codex versions also gave the model a JavaScript tool and a file-patching tool that could open files on the computer, although Heft promised no shell and no file access. Both are switched off now, and a Codex version that cannot be restricted this way is not used.
- Web searches that Codex runs itself show in the chat with the query and the pages found.

## 0.1.4

- Fixed a crash when opening a file from the tree on Windows.
- An internal error in a background task no longer closes the app: Heft shows a notice and keeps working. If the window itself fails, Heft restarts on the same folder.
- Internal errors are written to crash.log in the data folder.
- Hardened against damaged snapshots, odd registry values and runaway search patterns.

## 0.1.3

- The model list in the assistant settings comes from the agent itself (Claude Code or Codex), is refreshed when the agent is updated or on request, and the model field suggests matches as you type.
- With an API key, the model field suggests the provider's own models.

## 0.1.2

- The assistant works without an API key when Claude Code or Codex is installed and signed in: Heft runs it in the background and gives it Heft's own tools and web search only (no shell, no file access, nothing is deleted). Sonnet is the default model for Claude Code, Codex uses its own default; any other model can be picked or typed in.
- API keys of other providers: OpenAI, Anthropic, OpenRouter, or any OpenAI-compatible address, next to DeepSeek. Each provider keeps its own key.
- "Automatic" picks what is there: a saved key first, otherwise the first signed-in agent.
- The page reader no longer opens local and private network addresses.
- Install with one command on macOS and Windows; see the README.

## 0.1.1

- macOS: the app no longer opens as "damaged". Files added to the bundle after it was sealed broke its signature in 0.1.0; the bundle is now sealed last.
- The assistant finds its DeepSeek key again (enter the key once more after updating).

## 0.1.0

First public release of The9Pro Heft, a native disk space analyzer for Windows and macOS.

- Parallel scanner that reads sizes from directory listings without opening files (NtQueryDirectoryFile on Windows, getattrlistbulk on macOS). Hard links are counted once; junctions, mount points and symlinks are not followed. Protected folders can be read as administrator without restarting.
- Live tree table filled in while the scan runs: size, allocated size, files, folders, percent of parent, modified date; sort and resize any column, filter by name.
- Treemap of the selected folder, Top files and Extensions tabs, a start screen with your volumes.
- Snapshots: a folder scanned before opens at once from its saved tree and refreshes in the background.
- Context menu: open, reveal in Explorer / Finder, copy path, scan this folder, move to trash, delete permanently.
- Optional assistant on your own DeepSeek key: analyzes the scan, flags what can be freed with the reason and the cost, and answers questions about folders in a chat. It only reads and recommends; it cannot delete anything.
- Updates from GitHub releases: a check at start and every few hours, release notes in *About and updates* (click the version), and an in-place install verified by SHA-256 and a minisign signature.
- MCP server for your own AI agent (`heft mcp`): Claude Code, Codex and other MCP clients get Heft's read-only scan tools.
- The interface in 24 languages, light and dark themes, following the system.
