//! Putting a verified update in place of the running copy, the same way
//! tools\install.ps1 does on Windows: the running exe is renamed aside to
//! `<name>.<time>.old` (Windows allows that) and the new one takes its name.
//! On macOS the whole `.app` is swapped. The copies set aside are removed at
//! the next start. Everything here touches the disk: background only.

use crate::update::{self, Manifest};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;

/// Why this copy cannot replace itself; it offers a download link instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoInstall {
    /// Started from a cargo build folder (`target\…`).
    BuildFolder,
    /// macOS: not inside an `.app` bundle.
    NotBundle,
    /// The folder is not writable (Program Files, a read-only volume, App Translocation).
    ReadOnly,
}

/// What gets replaced: the exe on Windows, the `.app` on macOS.
fn target() -> Result<PathBuf, NoInstall> {
    let exe = crate::version::exe_path().ok_or(NoInstall::ReadOnly)?;
    if exe.components().any(|c| c.as_os_str() == "target") {
        return Err(NoInstall::BuildFolder);
    }
    if cfg!(target_os = "macos") {
        // …/Heft.app/Contents/MacOS/heft
        let app = exe.parent().and_then(Path::parent).and_then(Path::parent).ok_or(NoInstall::NotBundle)?;
        if app.extension().is_none_or(|e| e != "app") {
            return Err(NoInstall::NotBundle);
        }
        return Ok(app.to_path_buf());
    }
    Ok(exe.to_path_buf())
}

/// Whether this copy can update itself; looks at the disk.
pub fn installable() -> Result<(), NoInstall> {
    let t = target()?;
    let dir = t.parent().ok_or(NoInstall::ReadOnly)?;
    let probe = dir.join(format!(".heft-write-test-{}", std::process::id()));
    match std::fs::File::create(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(_) => Err(NoInstall::ReadOnly),
    }
}

/// Names of what earlier updates left next to the target: `<name>.<time>.old`,
/// and a `.download` or `.old.unpack` that never finished. Those two may belong
/// to another window or an installer at work, so they go only when a day old.
fn leftover(target_name: &str, file: &str) -> bool {
    let Some(rest) = file.strip_prefix(target_name.trim_end_matches(".exe")).and_then(|r| r.strip_prefix('.')) else { return false };
    let Some((time, ext)) = rest.split_once('.') else { return false };
    let Ok(time) = time.parse::<u64>() else { return false };
    match ext {
        "old" => true,
        "download" | "old.unpack" => crate::snapshot::now().abs_diff(time) > 24 * 3600,
        _ => false,
    }
}

/// At start: remove the copies set aside by earlier updates (the ones still
/// running stay until the next time).
pub fn clean_old() {
    let Ok(t) = target() else { return };
    let (Some(dir), Some(name)) = (t.parent(), t.file_name().and_then(|n| n.to_str())) else { return };
    let hidden = format!(".{name}");
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let file = e.file_name();
        let Some(file) = file.to_str() else { continue };
        let ours = leftover(name, file) || leftover(&hidden, file);
        if ours {
            let p = e.path();
            let _ = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
        }
    }
}

/// Download, verify and install the update of `m`. When this returns Ok a
/// newer version sits where this process was started from and a restart runs
/// it: this one (`true`), or what another window or an installer put there
/// meanwhile (`false`), which may be newer than `m` and is left alone.
pub fn install(m: &Manifest, done: &AtomicU64) -> Result<bool, String> {
    let a = m.asset().ok_or_else(|| crate::i18n::t("upd-err-no-build"))?;
    let target = target().map_err(|e| format!("{e:?}"))?;
    let dir = target.parent().ok_or("no folder")?;
    let name = target.file_name().and_then(|n| n.to_str()).ok_or("bad name")?.to_string();
    let ts = crate::snapshot::now().to_string();
    if cfg!(target_os = "macos") {
        let zip = dir.join(format!(".{name}.{ts}.download"));
        update::download(a, &m.version, &zip, done)?;
        let replaced = crate::version::replaced();
        let r = if replaced { Ok(()) } else { swap_app(&zip, dir, &target, &name, &ts) };
        let _ = std::fs::remove_file(&zip);
        r.map(|()| !replaced)
    } else {
        let stem = name.trim_end_matches(".exe");
        let new = dir.join(format!("{stem}.{ts}.download"));
        update::download(a, &m.version, &new, done)?;
        if crate::version::replaced() {
            let _ = std::fs::remove_file(&new);
            return Ok(false);
        }
        let old = dir.join(format!("{stem}.{ts}.old"));
        if let Err(e) = std::fs::rename(&target, &old) {
            let _ = std::fs::remove_file(&new);
            return Err(crate::i18n::tf("upd-err-move-old", &[("error", crate::i18n::Arg::Str(&e.to_string()))]));
        }
        if let Err(e) = std::fs::rename(&new, &target) {
            let _ = std::fs::rename(&old, &target);
            let _ = std::fs::remove_file(&new);
            return Err(crate::i18n::tf("upd-err-move-new", &[("error", crate::i18n::Arg::Str(&e.to_string()))]));
        }
        Ok(true)
    }
}

/// macOS: unpack `Heft.app` from the zip next to the bundle and swap the two directories.
fn swap_app(zip: &Path, dir: &Path, target: &Path, name: &str, ts: &str) -> Result<(), String> {
    let tmp = dir.join(format!(".{name}.{ts}.old.unpack"));
    let _ = std::fs::remove_dir_all(&tmp);
    let ok = std::process::Command::new("/usr/bin/ditto").arg("-x").arg("-k").arg(zip).arg(&tmp).status().is_ok_and(|s| s.success());
    let unpacked = tmp.join("Heft.app");
    if !ok || !unpacked.join("Contents/MacOS/heft").is_file() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(crate::i18n::t("upd-err-archive").into());
    }
    // Downloaded by us, so normally not quarantined; clear it anyway, or Gatekeeper would ask.
    let _ = std::process::Command::new("/usr/bin/xattr").arg("-dr").arg("com.apple.quarantine").arg(&unpacked).status();
    let old = dir.join(format!(".{name}.{ts}.old"));
    if let Err(e) = std::fs::rename(target, &old) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(crate::i18n::tf("upd-err-move-old", &[("error", crate::i18n::Arg::Str(&e.to_string()))]));
    }
    if let Err(e) = std::fs::rename(&unpacked, target) {
        let _ = std::fs::rename(&old, target);
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(crate::i18n::tf("upd-err-move-new", &[("error", crate::i18n::Arg::Str(&e.to_string()))]));
    }
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}
