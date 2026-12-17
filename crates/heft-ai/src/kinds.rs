//! What a folder or file looks like: rule tables shared by list, describe,
//! detect and the SQL tables. Rules only look at names and the direct
//! neighbourhood (parent names, children names), never at file contents.

use crate::Verdict;

/// A recognised kind of folder.
pub struct Look {
    /// Short label shown to the model: "Rust build output".
    pub label: &'static str,
    /// Detector group (see `detect`): "build", "deps", "pkg_cache", ...
    pub group: &'static str,
    pub verdict: Verdict,
    /// What removing it costs.
    pub cost: &'static str,
}

const fn look(label: &'static str, group: &'static str, verdict: Verdict, cost: &'static str) -> Look {
    Look { label, group, verdict, cost }
}

use Verdict::*;

static NODE_MODULES: Look = look("npm dependencies (node_modules)", "deps", ProbablySafe, "restored by npm/yarn/pnpm install in that project");
static RUST_TARGET: Look = look("Rust build output (target)", "build", Safe, "rebuilt by the next cargo build; the first build is slow");
static VENV: Look = look("Python virtual environment", "deps", ProbablySafe, "recreate with python -m venv and pip install -r requirements");
static GIT: Look = look("git repository data (.git)", "", Keep, "the project history and unpushed work would be lost");
// No group: thousands of tiny folders inside installed environments, noise in a "build" list.
static PYCACHE: Look = look("Python bytecode cache", "", Safe, "recreated automatically on the next run");
static JS_BUILD: Look = look("JavaScript build cache", "build", Safe, "rebuilt by the next dev/build run");
static PROJECT_BUILD: Look = look("project build output", "build", ProbablySafe, "rebuilt by the project's build command");
static XCODE_DD: Look = look("Xcode DerivedData", "build", Safe, "Xcode rebuilds it; the next build is slower");
static GRADLE: Look = look("Gradle cache", "pkg_cache", Safe, "Gradle re-downloads dependencies on the next build");
static MAVEN: Look = look("Maven repository cache", "pkg_cache", Safe, "Maven re-downloads dependencies on the next build");
static CARGO_REG: Look = look("Cargo registry cache", "pkg_cache", Safe, "cargo re-downloads crates on the next build");
static NPM_CACHE: Look = look("npm/yarn/pnpm cache", "pkg_cache", Safe, "packages are re-downloaded when needed");
static PIP_CACHE: Look = look("pip cache", "pkg_cache", Safe, "pip re-downloads packages when needed");
static NUGET: Look = look("NuGet package cache", "pkg_cache", Safe, "NuGet re-downloads packages on the next restore");
static GO_MOD: Look = look("Go module cache", "pkg_cache", Safe, "go re-downloads modules on the next build");
static UV_CACHE: Look = look("uv cache", "pkg_cache", Safe, "uv re-downloads packages when needed");
static HF_CACHE: Look = look("HuggingFace model cache", "models", Review, "models are re-downloaded (often many GB) next time they are used");
static OLLAMA: Look = look("Ollama models", "models", Review, "removed models must be pulled again");
static DOCKER: Look = look("Docker / WSL disk images", "vm", Review, "containers, images and volumes inside are lost; prune them inside Docker instead");
static VM: Look = look("virtual machines", "vm", Review, "the virtual machine and everything in it is gone");
static STEAM: Look = look("Steam game library", "games", Review, "games must be downloaded again; uninstall them in Steam");
static EPIC: Look = look("Epic Games library", "games", Review, "games must be downloaded again; uninstall them in the launcher");
static BROWSER_CACHE: Look = look("browser or app cache", "app_cache", Safe, "pages load a bit slower until the cache fills again");
static BROWSER_PROFILE: Look = look("browser profile", "", Keep, "bookmarks, passwords, history and logins live here");
static APP_CACHE: Look = look("application cache", "app_cache", ProbablySafe, "the app recreates it; close the app first");
static MAC_CACHES: Look = look("macOS user caches (Library/Caches)", "app_cache", ProbablySafe, "apps recreate them; some may be slower on the next start");
static TEMP: Look = look("temporary files", "temp", Safe, "nothing; files in use are skipped by the system");
static WIN_INSTALLER: Look = look("Windows Installer cache", "", Keep, "programs can no longer be repaired or uninstalled; never delete by hand");
static WINSXS: Look = look("Windows component store (WinSxS)", "", Keep, "breaks Windows; shrink only with Disk Cleanup or DISM");
static WU_DOWNLOAD: Look = look("Windows Update downloads", "temp", ProbablySafe, "Windows re-downloads updates it still needs; use Disk Cleanup");
static WINDOWS_OLD: Look = look("previous Windows installation (Windows.old)", "old_system", ProbablySafe, "you can no longer roll back to the previous Windows; remove with Disk Cleanup");
static IOS_BACKUP: Look = look("iPhone/iPad backups", "backups", Review, "the device backup is lost; keep the newest one");
static DOWNLOADS: Look = look("Downloads folder", "", Review, "files there are whatever the person downloaded");
static RECYCLE: Look = look("Recycle Bin / Trash", "recycle", Safe, "deleted files can no longer be restored");
static DUMPS: Look = look("crash dumps", "dumps", Safe, "only developers analysing crashes need them");
static LOGS: Look = look("log files", "logs", ProbablySafe, "old logs are only needed for troubleshooting");
static PKG_CACHE_WIN: Look = look("installer package cache (Package Cache)", "", Keep, "programs may fail to repair, update or uninstall");
static SHADER: Look = look("GPU shader cache", "app_cache", Safe, "games rebuild shaders; the first start is slower");


/// Classify a directory by its name, its parent's and grandparent's names and
/// a probe for names of its own children.
pub fn classify_dir(name: &str, parent: &str, grand: &str, has_child: &dyn Fn(&str) -> bool) -> Option<&'static Look> {
    let n = name.to_ascii_lowercase();
    let p = parent.to_ascii_lowercase();
    let g = grand.to_ascii_lowercase();
    Some(match n.as_str() {
        "node_modules" if p != "node_modules" => &NODE_MODULES,
        "target" if has_child("CACHEDIR.TAG") || has_child("debug") && has_child(".rustc_info.json") || has_child("release") && has_child(".rustc_info.json") => &RUST_TARGET,
        ".venv" | "venv" | "env" | ".env" if has_child("pyvenv.cfg") => &VENV,
        ".git" => &GIT,
        "__pycache__" => &PYCACHE,
        ".next" | ".nuxt" | ".parcel-cache" | ".turbo" | ".svelte-kit" | ".angular" | ".vite" => &JS_BUILD,
        "deriveddata" if p == "xcode" => &XCODE_DD,
        "caches" if p == "gradle" || p == ".gradle" => &GRADLE,
        ".gradle" if p != "gradle" => &GRADLE,
        "repository" if p == ".m2" => &MAVEN,
        "registry" if p == ".cargo" => &CARGO_REG,
        "_cacache" | "npm-cache" | ".pnpm-store" => &NPM_CACHE,
        "cache" if p == "yarn" || p == "npm" => &NPM_CACHE,
        "store" if p == "pnpm" => &NPM_CACHE,
        "cache" if p == "pip" => &PIP_CACHE,
        "pip" if p == ".cache" || p == "caches" => &PIP_CACHE,
        "uv" if p == ".cache" || p == "caches" => &UV_CACHE,
        "cache" if p == "uv" => &UV_CACHE,
        "packages" if p == ".nuget" => &NUGET,
        "mod" if p == "pkg" && g == "go" => &GO_MOD,
        "huggingface" if p == ".cache" => &HF_CACHE,
        "hub" if p == "huggingface" => &HF_CACHE,
        "models" if p == ".ollama" => &OLLAMA,
        "docker" | "dockerdesktop" | "docker desktop" if p == "programdata" || p == "local" || g == "appdata" => &DOCKER,
        "wsl" if p == "local" => &DOCKER,
        "virtualbox vms" | "virtual machines" | ".vagrant.d" | "vmware" | "parallels" => &VM,
        "steamapps" | "steamlibrary" => &STEAM,
        "epic games" if p != "programdata" => &EPIC,
        "cache" | "code cache" | "gpucache" | "cache_data" | "cachestorage" | "service worker" if is_browserish(&p, &g) => &BROWSER_CACHE,
        "user data" if is_browser_vendor(&p) => &BROWSER_PROFILE,
        "profiles" if p == "firefox" || p == "mozilla" => &BROWSER_PROFILE,
        "caches" if p == "library" => &MAC_CACHES,
        "cache" | ".cache" | "caches" | "cachestorage" => &APP_CACHE,
        "temp" | "tmp" | ".tmp" if p != "src" => &TEMP,
        "installer" if p == "windows" => &WIN_INSTALLER,
        "winsxs" if p == "windows" => &WINSXS,
        "download" if p == "softwaredistribution" => &WU_DOWNLOAD,
        "windows.old" | "$windows.~bt" | "$windows.~ws" => &WINDOWS_OLD,
        "backup" if p == "mobilesync" => &IOS_BACKUP,
        "downloads" | "\u{437}\u{430}\u{433}\u{440}\u{443}\u{437}\u{43a}\u{438}" => &DOWNLOADS,
        "$recycle.bin" | ".trash" | ".trashes" => &RECYCLE,
        "crashdumps" | "minidump" | "crash reports" | "crashpad" | "diagnosticreports" => &DUMPS,
        "logs" | "log" => &LOGS,
        "package cache" if p == "programdata" => &PKG_CACHE_WIN,
        "dxcache" | "glcache" | "nv_cache" | "d3dscache" | "shadercache" => &SHADER,
        "build" | "dist" | "out" | "bin" | "obj" | "cmake-build-debug" | "cmake-build-release" if is_project(has_child) => &PROJECT_BUILD,
        _ => return None,
    })
}

fn is_browser_vendor(p: &str) -> bool {
    matches!(p, "chrome" | "edge" | "chromium" | "brave-browser" | "vivaldi" | "opera stable" | "yandexbrowser" | "arc")
}

fn is_browserish(p: &str, g: &str) -> bool {
    p == "default" || p.starts_with("profile ") || p == "user data" || is_browser_vendor(g) || g == "user data"
}

/// Build folders are recognised only by name; `parent` gives no project
/// marker here, so be conservative: "bin"/"obj" only next to .NET projects is
/// not checkable from the child alone, and those rules stay off.
fn is_project(has_child: &dyn Fn(&str) -> bool) -> bool {
    // The probe is on the folder's own children: a build folder of a CMake
    // or JS project holds typical markers.
    has_child("CMakeCache.txt") || has_child("index.html") && has_child("assets") || has_child(".tsbuildinfo")
}

/// File-type category from the lowercase extension.
pub fn category(ext: &str) -> &'static str {
    match ext {
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" | "flv" | "ts" | "mts" | "m2ts" => "video",
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp" | "heic" | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "psd" | "svg" => "image",
        "mp3" | "flac" | "wav" | "aac" | "ogg" | "m4a" | "wma" | "opus" => "audio",
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "cab" => "archive",
        "iso" | "img" | "dmg" | "vhd" | "vhdx" | "vmdk" | "vdi" | "qcow2" | "wim" | "esd" => "disk_image",
        "exe" | "msi" | "msix" | "msixbundle" | "appx" | "pkg" | "deb" | "rpm" | "apk" | "xapk" => "installer",
        "dll" | "so" | "dylib" | "sys" | "lib" | "a" | "o" | "obj" | "pdb" | "rlib" | "rmeta" | "node" => "binary",
        "safetensors" | "gguf" | "ckpt" | "pt" | "pth" | "onnx" | "bin" | "h5" | "pb" | "tflite" | "mlmodel" | "npz" => "model",
        "rs" | "c" | "cc" | "cpp" | "h" | "hpp" | "cs" | "java" | "kt" | "py" | "js" | "mjs" | "jsx" | "tsx" | "go" | "rb" | "php" | "swift" | "lua" | "sh" | "ps1" => "code",
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "txt" | "md" | "rtf" | "epub" | "csv" => "document",
        "db" | "sqlite" | "sqlite3" | "mdb" | "ldb" | "mdf" | "ndf" | "edb" => "database",
        "log" | "etl" | "evtx" => "log",
        "dmp" | "mdmp" | "hprof" | "core" => "dump",
        "tmp" | "temp" | "bak" | "old" | "part" | "crdownload" => "temp",
        "pak" | "vpk" | "bundle" | "assets" | "uasset" | "ucas" | "utoc" | "bsa" | "ba2" | "big" => "game_data",
        "json" | "xml" | "yml" | "yaml" | "toml" | "ini" | "cfg" | "conf" => "config",
        _ => "other",
    }
}

pub fn ext_of(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => name[i + 1..].to_ascii_lowercase(),
        _ => String::new(),
    }
}

/// Well-known single files with a fixed meaning.
pub fn special_file(name: &str) -> Option<(&'static str, Verdict, &'static str)> {
    let n = name.to_ascii_lowercase();
    Some(match n.as_str() {
        "hiberfil.sys" => ("hibernation file", Keep, "turn hibernation off with 'powercfg /h off' to free it; do not delete by hand"),
        "pagefile.sys" | "swapfile.sys" => ("page file", Keep, "Windows virtual memory; resize it in System settings, never delete"),
        "sleepimage" => ("macOS sleep image", Keep, "managed by macOS; do not delete"),
        "memory.dmp" => ("full crash dump", Safe, "only needed to analyse an old crash"),
        _ => return None,
    })
}

pub fn verdict_str(v: Verdict) -> &'static str {
    match v {
        Safe => "safe",
        ProbablySafe => "probably_safe",
        Review => "review",
        Keep => "keep",
    }
}

pub fn parse_verdict(s: &str) -> Option<Verdict> {
    Some(match s.trim().to_ascii_lowercase().replace([' ', '-'], "_").as_str() {
        "safe" => Safe,
        "probably_safe" | "probablysafe" => ProbablySafe,
        "review" => Review,
        "keep" => Keep,
        _ => return None,
    })
}
