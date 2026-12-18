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
- **Assistant** (optional, DeepSeek): analyzes the scan, flags what can be freed with the reason and the cost of removing it, and answers questions about folders in a chat.
- **MCP server** for your own AI agent (Claude Code, Codex and others): `heft mcp`, see below.

## Download

Get the latest version from [Releases](https://github.com/the9-pro/heft/releases/latest):

| System | File |
|---|---|
| Windows, x64 | `Heft-windows-x64.exe` (portable, no installer) or `Heft-windows-x64.zip` |
| macOS 12+, Apple Silicon | `Heft-macos-arm64.dmg` or `Heft-macos-arm64.zip` |
| macOS 12+, Intel | `Heft-macos-x64.dmg` or `Heft-macos-x64.zip` |

Builds that are not code-signed say so in the release notes, with the steps to open them: on Windows SmartScreen may ask to confirm (*More info* → *Run anyway*); on macOS, if it says that Heft is damaged or cannot be opened, move Heft to Applications and run `xattr -dr com.apple.quarantine /Applications/Heft.app` once in Terminal.

Each file has a [minisign](https://jedisct1.github.io/minisign/) signature (`.minisig`) and a line in `SHA256SUMS.txt`. To check a download:

```sh
minisign -Vm Heft-windows-x64.exe -p tools/update-key.pub
```

Heft updates itself from these releases: click the version in the title bar for *About and updates*. It checks at start and every few hours, shows a dot on the version when a new one is out, and installs it only when the size, the SHA-256 and the minisign signature all match; then a restart opens the same folder in the new version. A copy in a folder it cannot write to (such as Program Files) links to the release instead. How it works: [docs/UPDATES.md](docs/UPDATES.md).

## Privacy and the assistant

- Scanning is local. Heft sends nothing anywhere unless you use the assistant, apart from the update check: it downloads the signed `latest.json` of the latest release from github.com, with the User-Agent `Heft/<version>` and nothing else about you or your computer. Turn it off in *About and updates*.
- The assistant uses your own DeepSeek API key. The key is stored encrypted for your user account (DPAPI on Windows, Keychain on macOS) and is sent only to the DeepSeek API.
- What the assistant sees is what it reads from your scan (folder and file names, sizes, dates) and what you type in the chat; that goes to DeepSeek with each request. When it needs to look something up (for example what a folder belongs to), it searches the web through Bing, or through a local RustXNG metasearch instance if one is configured (the folder of `rustxng` in the `HEFT_RUSTXNG` environment variable, or a line `HEFT_RUSTXNG=<folder>` in an optional `heft.env` next to the executable).
- The assistant only reads and recommends. It has no tool that deletes, moves or changes files: deleting is always your own click.
- The assistant engine ([DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness)) runs inside Heft; there is no Heft server. Assistant data is kept in `%LOCALAPPDATA%\Heft` on Windows and `~/Library/Application Support/Heft` on macOS.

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

Without a path, Heft shows the start screen with your volumes. Ctrl+O / Cmd+O picks a folder; you can also drop one onto the window.

| Key | Action |
|---|---|
| Up / Down | Move selection |
| Right / Left | Expand / collapse folder |
| Enter | Expand folder / open file |
| Delete | Move to trash |
| Ctrl+C / Cmd+C | Copy path |
| F5 | Rescan |
| Esc | Stop scan |
| Ctrl+O / Cmd+O | Choose folder |

## MCP server for your own agent

`heft mcp` runs Heft without a window as an [MCP](https://modelcontextprotocol.io) server over stdin/stdout. An agent you already use (Claude Code, Codex or any MCP client) then gets Heft's read-only tools: `scan`, `overview`, `list`, `top`, `describe`, `find`, `detect`, `query`, `installed_apps`. Each takes a path; a folder scanned before answers at once from its saved snapshot and refreshes in the background. *About and updates* → *Connect to your AI agent* copies ready-made setup text for the copy you are running. The tools only read; nothing is deleted or moved.

## Project layout

- `crates/heft-core`: scanner, tree model and OS integration, no UI.
- `crates/heft`: the desktop application.
- `crates/heft-ai`: the assistant: tools over the scan, findings, chat transcript.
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
