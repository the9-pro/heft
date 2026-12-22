//! Finding Claude Code and Codex on this computer, and whether they are signed in. `detect` runs a few
//! short commands (no model call, no usage spent) on a background thread; `locate` only looks at files.
//!
//! A GUI app on macOS gets a short PATH, so the usual install folders are searched too. On Windows the
//! Codex desktop app ships its CLI inside its package folder, found through the package repository.

use crate::App;
use crate::backend::{Harness, Via};
use crate::{proc, store};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const CHECK: Duration = Duration::from_secs(15);

/// Agents found, Claude Code first. `App::no_harness_env` set hides them (testing the no-agent case).
pub fn detect(app: &App) -> Vec<Harness> {
    if std::env::var_os(app.no_harness_env).is_some() {
        return Vec::new();
    }
    let (a, b) = std::thread::scope(|s| {
        let a = s.spawn(|| claude(app));
        let b = s.spawn(|| codex(app));
        (a.join().ok().flatten(), b.join().ok().flatten())
    });
    a.into_iter().chain(b).collect()
}

/// The agents' executables only, Claude Code first: no process is started, so nothing is known about
/// version, sign-in or locks yet (`version` empty, `signed_in` None).
pub fn locate(app: &App) -> Vec<Harness> {
    if std::env::var_os(app.no_harness_env).is_some() {
        return Vec::new();
    }
    let codex = find("codex", &codex_dirs()).into_iter().next().map(|f| if is_cmd(&f) { real_codex(&f).unwrap_or(f) } else { f });
    [(Via::Claude, find("claude", &claude_dirs()).into_iter().next()), (Via::Codex, codex)]
        .into_iter()
        .filter_map(|(via, exe)| {
            let exe = exe?;
            Some(Harness { via, exe, version: String::new(), signed_in: None, models: crate::models::fallback(via), models_fresh: false, features: Vec::new(), supported: true })
        })
        .collect()
}

pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// PATH, absolute folders only (an empty or relative entry would mean whatever folder the app runs in). On
/// Windows also what an installer added to the saved PATH since the app started.
pub(crate) fn path_dirs() -> Vec<PathBuf> {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut v: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).filter(|d| d.is_absolute()).collect();
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        for (root, key) in [(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment"), (HKEY_CURRENT_USER, "Environment")] {
            let Ok(path) = winreg::RegKey::predef(root).open_subkey(key).and_then(|k| k.get_value::<String, _>("Path")) else { continue };
            for d in path.split(';').map(|d| PathBuf::from(expand(d))) {
                if d.is_absolute() && !v.contains(&d) {
                    v.push(d);
                }
            }
        }
    }
    v
}

/// `%NAME%` in a registry PATH entry.
#[cfg(windows)]
fn expand(s: &str) -> String {
    let mut out = String::new();
    // Every second piece is a name between two percent signs.
    for (i, part) in s.split('%').enumerate() {
        match std::env::var(part) {
            Ok(v) if i % 2 == 1 => out.push_str(&v),
            _ => out.push_str(part),
        }
    }
    out
}

/// Every `name` in PATH and in `extra` folders, in that order.
fn find(name: &str, extra: &[PathBuf]) -> Vec<PathBuf> {
    let names: Vec<String> = if cfg!(windows) { vec![format!("{name}.exe"), format!("{name}.cmd")] } else { vec![name.to_string()] };
    let mut seen = std::collections::HashSet::new();
    path_dirs()
        .into_iter()
        .chain(extra.iter().cloned())
        .flat_map(|d| names.iter().map(move |n| d.join(n)))
        // The same file under two names (a folder listed twice, a link) is one.
        .filter(|p| p.is_file() && seen.insert(p.canonicalize().unwrap_or_else(|_| p.clone())))
        .collect()
}

/// Usual install folders of the agents and of node (an npm-installed agent is a node script).
pub(crate) fn common_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(h) = home() {
        v.push(h.join(".local/bin"));
        if cfg!(windows) {
            if let Some(a) = std::env::var_os("APPDATA") {
                v.push(PathBuf::from(a).join("npm"));
            }
        } else {
            v.push(h.join(".npm-global/bin"));
            v.push(h.join(".bun/bin"));
            v.push(h.join(".volta/bin"));
            // nvm keeps one bin folder per node version.
            if let Ok(rd) = std::fs::read_dir(h.join(".nvm/versions/node")) {
                v.extend(rd.flatten().map(|e| e.path().join("bin")));
            }
        }
    }
    if !cfg!(windows) {
        v.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    v
}

/// The agent's own list kept for this version, else the fallback (the driver then asks the agent).
fn models_for(app: &App, via: Via, version: &str) -> (Vec<crate::backend::AgentModel>, bool) {
    match crate::models::cached(app, via, version) {
        Some(m) => (m, true),
        None => (crate::models::fallback(via), false),
    }
}

/// A check runs in the app's own empty folder, like the turn: not in whatever folder the app was started from.
fn command(app: &App, exe: &Path, args: &[&str]) -> Command {
    let mut c = proc::command(exe);
    c.args(args);
    if let Ok(d) = store::dir(app, "cwd") {
        c.current_dir(d);
    }
    c
}

fn version(app: &App, exe: &Path) -> Option<String> {
    let (ok, out) = proc::output(command(app, exe, &["--version"]), CHECK)?;
    let v = out.lines().next().unwrap_or("").trim().to_string();
    (ok && !v.is_empty()).then_some(v)
}

fn claude_dirs() -> Vec<PathBuf> {
    let mut extra = common_dirs();
    if let Some(h) = home() {
        extra.push(h.join(".claude/local"));
    }
    extra
}

fn claude(app: &App) -> Option<Harness> {
    let (exe, version) = find("claude", &claude_dirs()).into_iter().find_map(|e| version(app, &e).map(|v| (e, v)))?;
    let signed_in = if std::env::var_os("ANTHROPIC_API_KEY").is_some() {
        Some(true)
    } else {
        // Without the user's settings, as the turn runs: only what `claude_auth` passes on counts.
        let mut c = command(app, &exe, &["--setting-sources="]);
        crate::claude_auth::apply(app, &mut c);
        c.args(["auth", "status"]);
        proc::output(c, CHECK).and_then(|(_, out)| serde_json::from_str::<Value>(out.trim()).ok()).and_then(|v| v["loggedIn"].as_bool())
    };
    let (models, models_fresh) = models_for(app, Via::Claude, &version);
    // claude.cmd (npm on Windows) is fine: every argument is one line, the prompt and config go in files and stdin.
    Some(Harness { via: Via::Claude, exe, version, signed_in, models, models_fresh, features: Vec::new(), supported: true })
}

/// The CLI inside the Codex desktop app (Windows: MSIX package; macOS: the app bundle).
fn codex_app() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(windows)]
    {
        let key = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
        if let Ok(k) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(key) {
            let mut pkgs: Vec<String> = k.enum_keys().flatten().filter(|n| n.starts_with("OpenAI.Codex_")).collect();
            // Newest version first (the name carries it).
            pkgs.sort_by_key(|n| std::cmp::Reverse(package_version(n)));
            for p in pkgs {
                if let Ok(root) = k.open_subkey(&p).and_then(|s| s.get_value::<String, _>("PackageRootFolder")) {
                    v.push(PathBuf::from(root).join(r"app\resources"));
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        v.push(PathBuf::from("/Applications/Codex.app/Contents/Resources"));
        if let Some(h) = home() {
            v.push(h.join("Applications/Codex.app/Contents/Resources"));
        }
    }
    v
}

/// `OpenAI.Codex_26.1215.8310.0_x64__<publisher>`: the numbers, to compare as numbers.
#[cfg(windows)]
fn package_version(name: &str) -> Vec<u64> {
    name.split('_').nth(1).unwrap_or("").split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// npm's codex.cmd runs a node launcher; cmd.exe would cut the app's multi-line instructions at the first
/// line break, so the real codex.exe the package ships is used instead (None: not found, not run).
fn real_codex(cmd: &Path) -> Option<PathBuf> {
    fn walk(d: &Path, depth: u32) -> Option<PathBuf> {
        for e in std::fs::read_dir(d).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() && depth > 0 {
                if let Some(f) = walk(&p, depth - 1) {
                    return Some(f);
                }
            } else if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("codex.exe")) {
                return Some(p);
            }
        }
        None
    }
    walk(&cmd.parent()?.join(r"node_modules\@openai\codex"), 7)
}

fn codex_dirs() -> Vec<PathBuf> {
    let mut extra = common_dirs();
    extra.extend(codex_app());
    extra
}

fn is_cmd(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd"))
}

/// The first Codex that can be locked down; if none can, the first that runs, as unsupported (the settings say so).
fn codex(app: &App) -> Option<Harness> {
    let mut unsupported = None;
    for found in find("codex", &codex_dirs()) {
        match codex_at(app, found) {
            Some(h) if h.supported => return Some(h),
            Some(h) => {
                unsupported.get_or_insert(h);
            }
            None => {}
        }
    }
    unsupported
}

fn codex_at(app: &App, found: PathBuf) -> Option<Harness> {
    let real = if is_cmd(&found) { real_codex(&found) } else { Some(found.clone()) };
    let exe = real.clone().unwrap_or(found);
    let version = version(app, &exe)?;
    // `codex exec` takes this key from the environment (not OPENAI_API_KEY), and `login status` does not see it.
    let signed_in = if std::env::var_os("CODEX_API_KEY").is_some() {
        Some(true)
    } else {
        proc::output(command(app, &exe, &["login", "status"]), CHECK).map(|(ok, _)| ok)
    };
    let mut features: Vec<String> = proc::output(command(app, &exe, &["features", "list"]), CHECK)
        .map(|(_, out)| out.lines().filter_map(|l| l.split_whitespace().next().map(str::to_string)).collect())
        .unwrap_or_default();
    // Flags of `exec` that older versions lack, kept as "cli:<flag>".
    if proc::output(command(app, &exe, &["exec", "--help"]), CHECK).is_some_and(|(_, out)| out.contains("--no-subagents")) {
        features.push("cli:no-subagents".into());
    }
    // Closed by default: without its shell switches in the list the shell cannot be turned off.
    let has = |locks: &[&str]| locks.iter().all(|f| features.iter().any(|k| k == f));
    let mut supported = real.is_some() && has(crate::codex::LOCKS);
    if supported && app.strict {
        // Code mode and apply_patch must go too, or this Codex is not run.
        let catalog = if has(crate::codex_lock::LOCKS) { crate::codex_lock::write_catalog(app, command(app, &exe, &["debug", "models"])) } else { Err("no code-mode host switch".into()) };
        if let Err(e) = catalog {
            eprintln!("{}: this Codex cannot be locked down strictly ({e}), not used", app.log);
            supported = false;
        }
    } else if !supported {
        eprintln!("{}: this Codex cannot be locked down (real exe: {}, features: {}), not used", app.log, real.is_some(), features.len());
    }
    let (models, models_fresh) = models_for(app, Via::Codex, &version);
    Some(Harness { via: Via::Codex, exe, version, signed_in, models, models_fresh, features, supported })
}
