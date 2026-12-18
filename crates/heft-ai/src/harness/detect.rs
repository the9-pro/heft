//! Finding Claude Code and Codex on this computer, and whether they are signed in. Runs once on a
//! background thread at start (a few short commands, no model call, no usage spent).
//!
//! A GUI app on macOS gets a short PATH, so the usual install folders are searched too. On Windows the
//! Codex desktop app ships its CLI inside its package folder, found through the package repository.

use super::proc;
use crate::backend::{Harness, Via};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

const CHECK: Duration = Duration::from_secs(15);

/// Agents found, Claude Code first. HEFT_NO_HARNESS=1 hides them (testing the no-agent case).
pub fn detect() -> Vec<Harness> {
    if std::env::var_os("HEFT_NO_HARNESS").is_some() {
        return Vec::new();
    }
    let (a, b) = std::thread::scope(|s| {
        let a = s.spawn(claude);
        let b = s.spawn(codex);
        (a.join().ok().flatten(), b.join().ok().flatten())
    });
    a.into_iter().chain(b).collect()
}

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// `name` in PATH and in `extra` folders; the first file that exists.
fn find(name: &str, extra: &[PathBuf]) -> Option<PathBuf> {
    let names: Vec<String> = if cfg!(windows) { vec![format!("{name}.exe"), format!("{name}.cmd")] } else { vec![name.to_string()] };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(extra.iter().cloned())
        .flat_map(|d| names.iter().map(move |n| d.join(n)))
        .find(|p| p.is_file())
}

/// Usual install folders of the agents and of node (an npm-installed agent is a node script).
pub(super) fn common_dirs() -> Vec<PathBuf> {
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

fn version(exe: &Path) -> Option<String> {
    let mut c = proc::command(exe);
    c.arg("--version");
    let (ok, out) = proc::output(c, CHECK)?;
    let v = out.lines().next().unwrap_or("").trim().to_string();
    (ok && !v.is_empty()).then_some(v)
}

fn claude() -> Option<Harness> {
    let mut extra = common_dirs();
    if let Some(h) = home() {
        extra.push(h.join(".claude/local"));
    }
    let exe = find("claude", &extra)?;
    let version = version(&exe)?;
    let signed_in = if std::env::var_os("ANTHROPIC_API_KEY").is_some() {
        Some(true)
    } else {
        let mut c = proc::command(&exe);
        c.args(["auth", "status"]);
        proc::output(c, CHECK).and_then(|(_, out)| serde_json::from_str::<Value>(out.trim()).ok()).and_then(|v| v["loggedIn"].as_bool())
    };
    // Aliases follow the newest model of each family; Sonnet is the recommended one.
    let models = [("sonnet", "Sonnet"), ("opus", "Opus"), ("fable", "Fable"), ("haiku", "Haiku")].map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    // claude.cmd (npm on Windows) is fine: every argument is one line, the prompt and config go in files and stdin.
    Some(Harness { via: Via::Claude, exe, version, signed_in, models, features: Vec::new(), supported: true })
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
            pkgs.sort_by(|a, b| b.cmp(a));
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

/// npm's codex.cmd runs a node launcher; cmd.exe would cut Heft's multi-line instructions at the first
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

fn codex() -> Option<Harness> {
    let mut extra = common_dirs();
    extra.extend(codex_app());
    let found = find("codex", &extra)?;
    let is_cmd = found.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd"));
    let real = if is_cmd { real_codex(&found) } else { Some(found.clone()) };
    let exe = real.clone().unwrap_or(found);
    let version = version(&exe)?;
    let mut c = proc::command(&exe);
    c.args(["login", "status"]);
    let signed_in = if std::env::var_os("OPENAI_API_KEY").is_some() { Some(true) } else { proc::output(c, CHECK).map(|(ok, _)| ok) };
    let mut c = proc::command(&exe);
    c.args(["features", "list"]);
    let mut features: Vec<String> = proc::output(c, CHECK).map(|(_, out)| out.lines().filter_map(|l| l.split_whitespace().next().map(str::to_string)).collect()).unwrap_or_default();
    // Flags of `exec` that older versions lack, kept as "cli:<flag>".
    let mut c = proc::command(&exe);
    c.args(["exec", "--help"]);
    if proc::output(c, CHECK).is_some_and(|(_, out)| out.contains("--no-subagents")) {
        features.push("cli:no-subagents".into());
    }
    // Closed by default: without its shell switches in the list Heft cannot turn the shell off.
    let supported = real.is_some() && super::codex::LOCKS.iter().all(|f| features.iter().any(|k| k == f));
    if !supported {
        eprintln!("heft-ai: this Codex cannot be locked down (real exe: {}, features: {}), not used", real.is_some(), features.len());
    }
    // "" = Codex's own default model, then the catalog it shows in its picker.
    let mut models = vec![(String::new(), String::new())];
    let mut c = proc::command(&exe);
    c.args(["debug", "models"]);
    if let Some((_, out)) = proc::output(c, CHECK) {
        if let Ok(v) = serde_json::from_str::<Value>(&out) {
            for m in v["models"].as_array().into_iter().flatten().filter(|m| m["visibility"] == "list") {
                if let Some(slug) = m["slug"].as_str() {
                    models.push((slug.to_string(), m["display_name"].as_str().unwrap_or(slug).to_string()));
                }
            }
        }
    }
    Some(Harness { via: Via::Codex, exe, version, signed_in, models, features, supported })
}
