//! `installed_apps`: Windows Uninstall registry keys, macOS app bundles.

use super::common::*;
use heft_core::Tree;
use parking_lot::RwLock;
use serde_json::{Value, json};
use std::sync::Arc;

pub struct App {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub location: String,
    /// Bytes reported by the installer (Windows EstimatedSize), 0 when unknown.
    pub reported: u64,
    pub date: String,
}

#[cfg(windows)]
pub fn list_apps() -> Vec<App> {
    use winreg::RegKey;
    use winreg::enums::*;
    let roots = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];
    let mut out: Vec<App> = Vec::new();
    for (hive, path) in roots {
        let Ok(key) = RegKey::predef(hive).open_subkey(path) else { continue };
        for sub in key.enum_keys().flatten() {
            let Ok(k) = key.open_subkey(&sub) else { continue };
            let get = |n: &str| k.get_value::<String, _>(n).unwrap_or_default();
            let name = get("DisplayName");
            if name.is_empty() || k.get_value::<u32, _>("SystemComponent").unwrap_or(0) == 1 {
                continue;
            }
            let d = get("InstallDate");
            let date = if d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit()) { format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]) } else { d };
            let app = App {
                version: get("DisplayVersion"),
                publisher: get("Publisher"),
                location: get("InstallLocation").trim_matches('"').trim_end_matches('\\').to_string(),
                reported: k.get_value::<u32, _>("EstimatedSize").map(|kb| kb as u64 * 1024).unwrap_or(0),
                date,
                name,
            };
            if !out.iter().any(|o| o.name == app.name && o.version == app.version) {
                out.push(app);
            }
        }
    }
    out
}

#[cfg(target_os = "macos")]
pub fn list_apps() -> Vec<App> {
    let mut dirs = vec![std::path::PathBuf::from("/Applications")];
    if let Some(h) = std::env::var_os("HOME") {
        dirs.push(std::path::Path::new(&h).join("Applications"));
    }
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_none_or(|x| x != "app") {
                continue;
            }
            let info = plist::Value::from_file(p.join("Contents/Info.plist")).ok();
            let dict = info.as_ref().and_then(|v| v.as_dictionary());
            let get = |k: &str| dict.and_then(|d| d.get(k)).and_then(|v| v.as_string()).unwrap_or("").to_string();
            let date = e.metadata().and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| heft_core::fmt::format_date_utc(d.as_secs() as i64)).unwrap_or_default();
            out.push(App {
                name: p.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(),
                version: get("CFBundleShortVersionString"),
                publisher: get("CFBundleIdentifier"),
                location: p.to_string_lossy().into_owned(),
                reported: 0,
                date,
            });
        }
    }
    out
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn list_apps() -> Vec<App> {
    Vec::new()
}

/// Sizes come from the first of `trees` that has the program's folder.
pub fn installed_apps(trees: &[Arc<RwLock<Tree>>], a: &Value) -> Res {
    let filter = s(a, "filter").map(str::to_lowercase);
    let mut apps = list_apps();
    if let Some(f) = &filter {
        apps.retain(|x| [&x.name, &x.publisher, &x.location].iter().any(|v| v.to_lowercase().contains(f.as_str())));
    }
    // Size from the scan when the install folder is in it, else what the installer reported.
    let trees: Vec<_> = trees.iter().map(|t| t.read()).collect();
    let mut rows: Vec<(u64, Value)> = apps.iter().map(|x| {
        let scanned = trees.iter().filter(|_| !x.location.is_empty()).find_map(|t| resolve(t, &x.location).map(|id| t.get(id).allocated));
        let bytes = scanned.unwrap_or(x.reported);
        let mut v = json!({ "name": x.name, "version": x.version, "publisher": x.publisher, "folder": x.location });
        if scanned.is_none() && x.reported == 0 {
            v["size_from"] = json!("unknown");
        } else {
            v["size"] = json!(bytes);
            v["size_text"] = json!(human(bytes));
            v["size_from"] = json!(if scanned.is_some() { "scan" } else { "installer" });
        }
        if !x.date.is_empty() {
            v["installed"] = json!(x.date);
        }
        (bytes, v)
    }).collect();
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    let total = rows.len();
    Ok(Value::Object(envelope(total, rows.into_iter().take(limit(a, 30, 40)).map(|x| x.1).collect(), "Biggest first; size_from unknown: its folder is in no scan yet. Narrow with filter=<name, publisher or folder part>.")))
}
