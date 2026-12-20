//! The only place this crate writes: files and folders under `App::dir`. A path outside it is refused.

use crate::App;
use std::io::Write;
use std::path::{Path, PathBuf};

fn inside(app: &App, p: &Path) -> Result<(), String> {
    if p.starts_with(&app.dir) && !p.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        Ok(())
    } else {
        Err(format!("refused to write outside {}", app.dir.display()))
    }
}

/// `<dir>/<rel>`, created if missing.
pub fn dir(app: &App, rel: &str) -> Result<PathBuf, String> {
    let d = app.dir.join(rel);
    inside(app, &d)?;
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

/// Replace a file (its folder created if missing).
pub fn write(app: &App, p: &Path, bytes: &[u8]) -> Result<(), String> {
    inside(app, p)?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(p, bytes).map_err(|e| e.to_string())
}

/// Add to the end of a file (created if missing).
pub fn append(app: &App, p: &Path, bytes: &[u8]) -> Result<(), String> {
    inside(app, p)?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::OpenOptions::new().create(true).append(true).open(p).and_then(|mut f| f.write_all(bytes)).map_err(|e| e.to_string())
}
