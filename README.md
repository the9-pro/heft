<p align="center">
  <img src="assets/brand/icon-1024.png" alt="Heft" width="96">
</p>

<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/the9pro/title-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/brand/the9pro/title-light.svg">
    <img alt="The9Pro Heft" src="assets/brand/the9pro/title-light.svg" width="360">
  </picture>
</h1>

<p align="center">A fast, native disk space analyzer for Windows and macOS, with an optional AI assistant that explains what takes up the space.</p>

<p align="center">
  <a href="https://heft.the9.pro">Website</a> &middot;
  <a href="https://github.com/the9-pro/heft/releases/latest">Download</a> &middot;
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <a href="https://github.com/the9-pro/heft/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/the9-pro/heft"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/github/license/the9-pro/heft"></a>
  <a href="https://github.com/the9-pro/heft/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/the9-pro/heft/ci.yml?branch=main&label=CI"></a>
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="Heft window: folder tree, treemap and the assistant's findings" width="900">
</p>

Heft is in the spirit of TreeSize. It is written in Rust with [GPUI Kit](https://github.com/longbridge/gpui-kit) and has an optional AI assistant that explains what takes up the space and what is safe to clean up.

## Features

- **Parallel scanner** that reads sizes straight from directory listings and never opens files. Hard links are counted once; junctions, mount points and symlinks are not followed.
- **Live tree table** that fills in while the scan runs: size, allocated size, files, folders, percent of parent, modified date. Sort by any column, resize columns.
- **Treemap** of the selected folder; click a block to select it in the tree.
- **Top files** and **Extensions** tabs, a name filter, and a start screen with your volumes.
- **Context menu**: open, reveal in Explorer / Finder, copy path, scan this folder, move to trash, delete permanently.
- **Keyboard navigation**, light and dark themes (follow the system), and the interface in 24 languages: English, Arabic, Bengali, Chinese (Simplified and Traditional), Dutch, French, German, Hebrew, Hindi, Indonesian, Italian, Japanese, Korean, Persian, Polish, Portuguese (Brazil), Russian, Spanish, Thai, Turkish, Ukrainian, Urdu, Vietnamese. It follows the system language; pick another one in *About and updates*. How to translate: [docs/TRANSLATING.md](docs/TRANSLATING.md).
- **Assistant** (optional): analyzes the scan, flags what can be freed with the reason and the cost of removing it, and answers questions about folders in a chat. It works through your own API key (DeepSeek, OpenAI, Anthropic, OpenRouter or an OpenAI-compatible address) or, without a key, through Claude Code or Codex when one of them is installed and signed in. What it sends and where: [Privacy and the assistant](#privacy-and-the-assistant).
- **MCP server** for your own AI agent (Claude Code, Codex and others): `heft mcp`, see below.

## Install

**macOS 12+** (Apple Silicon or Intel): open Terminal and run

```sh
curl -fsSL https://heft.the9.pro/install.sh | sh
```

The macOS build is not notarized by Apple yet, so macOS refuses to open a copy downloaded in a browser ("Apple could not verify..."). The [script](https://heft.the9.pro/install.sh) downloads the latest release for your processor, checks its SHA-256 against `SHA256SUMS.txt`, puts `Heft.app` into `/Applications` (or `~/Applications` when that is not writable) and opens it. A file downloaded by curl has no quarantine flag, so it opens without the warning. Run it again to update. `HEFT_NO_OPEN=1` skips opening the app, `HEFT_INSTALL_DIR=<folder>` installs elsewhere.

**Windows, x64**: download [`Heft-windows-x64.exe`](https://github.com/the9-pro/heft/releases/latest/download/Heft-windows-x64.exe), a single portable program, and run it. Or install it with a Start menu shortcut from PowerShell:

```powershell
irm https://heft.the9.pro/install.ps1 | iex
```

The [script](https://heft.the9.pro/install.ps1) checks the SHA-256, puts Heft into `%USERPROFILE%\Programs\Heft\heft.exe`, adds the shortcut and starts Heft (a copy that an earlier script put into `%LOCALAPPDATA%\Programs\Heft` is updated there; the script prints the path). `$env:HEFT_NO_START = "1"` skips starting it, `$env:HEFT_NO_SHORTCUT = "1"` skips the shortcut, `$env:HEFT_INSTALL_DIR` installs elsewhere. Heft is not signed with a paid certificate yet, so SmartScreen may ask to confirm a browser download (*More info* → *Run anyway*).

Heft 0.1.5 and older also need the [Microsoft Visual C++ runtime](https://aka.ms/vs/17/release/vc_redist.x64.exe): without it Windows says that `VCRUNTIME140.dll` was not found. Later versions need nothing.

### Manual download

All files are on [Releases](https://github.com/the9-pro/heft/releases/latest):

| System | File |
|---|---|
| Windows, x64 | `Heft-windows-x64.exe` (portable, no installer) or `Heft-windows-x64.zip` |
| macOS 12+, Apple Silicon | `Heft-macos-arm64.dmg` or `Heft-macos-arm64.zip` |
| macOS 12+, Intel | `Heft-macos-x64.dmg` or `Heft-macos-x64.zip` |

To open the `.dmg` build on macOS: drag Heft to Applications and open it; when macOS says it could not verify Heft (or that Heft is damaged), click *Done*, then open *System Settings* → *Privacy & Security*, scroll to *Security* and click *Open Anyway* next to the message about Heft. If there is no such button, run once in Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/Heft.app
```

Each file has a [minisign](https://jedisct1.github.io/minisign/) signature (`.minisig`) and a line in `SHA256SUMS.txt`. To check a download:

```sh
minisign -Vm Heft-windows-x64.exe -p tools/update-key.pub
```

Heft updates itself from these releases: click the version in the title bar for *About and updates*. It checks at start and every few hours, shows a dot on the version when a new one is out, and installs it only when the size, the SHA-256 and the minisign signature all match; then a restart opens the same folder in the new version. A copy in a folder it cannot write to (such as Program Files) links to the release instead. How it works: [docs/UPDATES.md](docs/UPDATES.md).

### Uninstall

Delete the program: on Windows `heft.exe` (or the folder the script printed) and the shortcut, on macOS `Heft.app`. If your AI agent uses Heft, remove it there too: `claude mcp remove heft`, `codex mcp remove heft`.

Scans (with the names of all files), chats, saved API keys and settings stay on the disk, so a new install finds them. To remove them as well:

- Windows: delete the folders `%LOCALAPPDATA%\Heft` and `%APPDATA%\heft`.
- macOS: delete `~/Library/Application Support/Heft`; the keys are in the Keychain, one command in Terminal removes them:

  ```sh
  security delete-generic-password -s "dsh-qjs credentials" -a "$HOME/Library/Application Support/Heft/engine/vfs"
  ```

## Privacy and the assistant

- Scanning is local. Nothing from your scan leaves the computer until you use the assistant: ask it something or press *Analyse this disk*. Apart from that Heft makes the update check: it downloads the signed `latest.json` of the latest release from github.com, with the User-Agent `Heft/<version>` and nothing else about you or your computer. Turn it off in *About and updates*.
- What the assistant sees is what it reads from your scan (folder and file names, paths, sizes, types, dates) and what you type in the chat. That goes to the service the assistant works through, and the assistant shows which one it is:
  - with a saved API key, to that provider: DeepSeek, OpenAI, Anthropic, OpenRouter or the address you entered;
  - without a key, to Anthropic through Claude Code or to OpenAI through Codex, when one of them is installed and signed in on this computer. Heft picks it by itself (*Automatic*, Claude Code first), and the use counts against your plan there. The agent also keeps its own record of these conversations. The assistant settings let you choose another way.
- An API key is stored encrypted for your user account (DPAPI on Windows, Keychain on macOS) and is sent only to the provider it belongs to.
- When the assistant needs to look something up (for example what a folder belongs to), it searches the web and opens the pages it finds. With an API key that is Heft's own search, through Bing or through a local RustXNG metasearch instance if one is configured (the folder of `rustxng` in the `HEFT_RUSTXNG` environment variable, or a line `HEFT_RUSTXNG=<folder>` in an optional `heft.env` next to the executable); Heft refuses queries that contain a local path or your user or computer name. Claude Code and Codex use their own web search: Heft tells them to search for names only, but cannot check those queries.
- At start Heft looks for Claude Code and Codex and runs them briefly to learn whether they are signed in and which models they offer. Nothing from a scan is passed to them then.
- The assistant only reads and recommends. It has no tool that deletes, moves or changes files: deleting is always your own click.
- With an API key the assistant engine ([DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness)) runs inside Heft; there is no Heft server. Assistant data is kept in `%LOCALAPPDATA%\Heft` on Windows and `~/Library/Application Support/Heft` on macOS.

## Build from source

Requirements:

- Rust 1.99 or newer.
- Windows: the MSVC toolchain (Visual Studio Build Tools with the C++ workload).
- macOS: Xcode command line tools (`xcode-select --install`).

```sh
git clone https://github.com/the9-pro/heft
cd heft
cargo run --release
```

On macOS, `sh tools/bundle-macos.sh` turns the release build into `target/release/Heft.app`.

The assistant engine is prebuilt and kept in `vendor/dsh-engine`; nothing else needs to be downloaded or installed.

## Usage

```sh
heft [path]
```

Without a path, Heft opens the last folder from its saved snapshot and scans it again in the background; the first time it shows the start screen with your volumes. Ctrl+O / Cmd+O picks a folder; you can also drop one onto the window.

| Key | Action |
|---|---|
| Up / Down | Move selection |
| Right / Left | Expand / collapse folder |
| Enter | Expand folder / open file |
| Delete, on macOS Cmd+Delete | Move to trash |
| Ctrl+C / Cmd+C | Copy path |
| F5 | Rescan |
| Esc | Clear the search, leave a text field, stop the scan |
| Ctrl+O / Cmd+O | Choose folder |

## Use from your AI agent

`heft mcp` runs Heft without a window as an [MCP](https://modelcontextprotocol.io) server over stdin/stdout. An agent you already use (Claude Code, Codex or any MCP client) then gets Heft's read-only tools: `scan`, `overview`, `list`, `top`, `describe`, `find`, `detect`, `query`, `installed_apps`. Each takes a path; a folder scanned before answers at once from its saved snapshot and refreshes in the background. The tools only read; nothing is deleted or moved. What they return (folder and file names, sizes, dates) goes to the model your agent runs on, like everything else it reads.

The easiest way is to tell your agent:

> Install Heft and connect it: read https://heft.the9.pro/agents.md

[agents.md](https://heft.the9.pro/agents.md) (also at [llms.txt](https://heft.the9.pro/llms.txt)) has the install commands that open no window, the commands to register the server in Claude Code and Codex, the JSON config for other clients, and the order to use the tools in. With Heft installed by the scripts above, the server is (use the path the script printed if it differs):

| System | Command |
|---|---|
| macOS | `/Applications/Heft.app/Contents/MacOS/heft mcp` |
| Windows | `%USERPROFILE%\Programs\Heft\heft.exe mcp` |

For example, in Claude Code: `claude mcp add --scope user heft -- "/Applications/Heft.app/Contents/MacOS/heft" mcp`. In the Heft window, *About and updates* → *Connect to your AI agent* copies ready-made setup text for the copy you are running.

## Project layout

- `crates/heft-core`: scanner, tree model and OS integration, no UI.
- `crates/heft`: the desktop application.
- `crates/heft-ai`: the assistant: tools over the scan, findings, chat transcript.
- `crates/heft-i18n`: the translations.
- `crates/dsh-agents`: runs Claude Code and Codex for the assistant, limited to Heft's own tools and web search.
- `crates/dsh-app`: shared parts of the assistant: API providers, transcript.
- `crates/dsh-qjs`: the DeepSeek Harness engine on QuickJS for native apps.

## License

MIT, see [LICENSE](LICENSE). Third-party components and their licenses: [THIRD_PARTY.md](THIRD_PARTY.md).

Heft is built on DeepSeek Harness and GPUI Kit; it is not affiliated with or endorsed by DeepSeek or Longbridge.

---

<p align="center">Made by</p>
<p align="center">
  <a href="https://the9.pro">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/brand/the9pro/wordmark-dark.svg">
      <source media="(prefers-color-scheme: light)" srcset="assets/brand/the9pro/wordmark-light.svg">
      <img alt="the9pro" src="assets/brand/the9pro/wordmark-light.svg" width="200">
    </picture>
  </a>
</p>
