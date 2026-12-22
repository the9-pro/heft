//! Windows: names the plain Win32 form of a path cannot carry. Win32 drops a
//! trailing dot or space and reads `nul` as a device, so the plain path of
//! `foo.` opens its neighbour `foo`; the scanner lists such items by their real
//! names. File operations therefore take the verbatim form (`\\?\C:\...`),
//! built as text: GetFullPathName and canonicalize would change the name first.
//! The shell accepts no verbatim paths, so there such items are refused.

use super::{Refusal, refuse};
use std::ffi::{OsStr, OsString};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Component, Path, PathBuf, Prefix};

/// What the tree shows for a character that is no text (half of a surrogate
/// pair) or that would split the path (see `Tree::path`).
const LOST: char = '\u{FFFD}';

/// The verbatim path of the very item a tree path names. Reads a folder only
/// when a name in the path was not kept exactly.
pub(crate) fn exact(path: &Path) -> io::Result<PathBuf> {
    let mut parts = path.components();
    let mut out = OsString::new();
    match parts.next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::Disk(letter) => out.push(format!(r"\\?\{}:", letter as char)),
            Prefix::UNC(server, share) => {
                for part in [OsStr::new(r"\\?\UNC\"), server, OsStr::new(r"\"), share] {
                    out.push(part);
                }
            }
            _ => out.push(p.as_os_str()),
        },
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    }
    if parts.next() != Some(Component::RootDir) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let root = out.len();
    for part in parts {
        let Component::Normal(name) = part else { return Err(io::ErrorKind::InvalidInput.into()) };
        let found = if name.to_string_lossy().contains(LOST) { Some(find_name(&out, name)?) } else { None };
        let name = found.as_deref().unwrap_or(name);
        // Written by another system; in a path they mean a stream or another folder.
        if name.to_string_lossy().contains([':', '\\', '/']) {
            return Err(refuse(Refusal::Unclear));
        }
        out.push(r"\");
        out.push(name);
    }
    if out.len() == root {
        out.push(r"\");
    }
    Ok(out.into())
}

/// The only entry of `dir` that the tree would show as `shown`.
fn find_name(dir: &OsStr, shown: &OsStr) -> io::Result<OsString> {
    let mut path = dir.to_os_string();
    path.push(r"\");
    let shown = shown.to_string_lossy();
    let mut found = None;
    for entry in std::fs::read_dir(path)? {
        let name = entry?.file_name();
        if name.to_string_lossy().replace(['\\', '/'], "\u{FFFD}") == shown && found.replace(name).is_some() {
            return Err(refuse(Refusal::Unclear));
        }
    }
    found.ok_or_else(|| io::ErrorKind::NotFound.into())
}

/// Names Win32 or the shell takes for a device, alone in a path part.
fn is_device(name: &str) -> bool {
    let n = name.to_lowercase();
    let port = |n: &str| n.strip_prefix("com").or_else(|| n.strip_prefix("lpt")).is_some_and(|d| matches!(d, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"));
    matches!(n.as_str(), "con" | "prn" | "aux" | "nul" | "conin$" | "conout$") || port(&n)
}

/// The plain form (`C:\...`, `\\server\share\...`) of a verbatim path; `None`
/// when Win32 or the shell would read it as another item. CreateFile keeps a
/// space at the end of a parent folder, but the shell's parser drops it.
fn plain(path: &Path) -> Option<PathBuf> {
    let changed = |c: Component| matches!(c, Component::Normal(n) if { let n = n.to_string_lossy(); n.ends_with(['.', ' ']) || is_device(&n) });
    if path.components().any(changed) {
        return None;
    }
    let text: Vec<u16> = path.as_os_str().encode_wide().collect();
    let after = |prefix: &str| {
        let prefix: Vec<u16> = prefix.encode_utf16().collect();
        text.strip_prefix(prefix.as_slice()).map(OsString::from_wide)
    };
    if let Some(rest) = after(r"\\?\UNC\") {
        let mut s = OsString::from(r"\\");
        s.push(rest);
        return Some(s.into());
    }
    // Only drives have a plain form; a volume id (`\\?\Volume{...}`) has none.
    match (after(r"\\?\"), text.get(5)) {
        (Some(rest), Some(&c)) if c == b':' as u16 => Some(rest.into()),
        _ => Some(path.to_path_buf()),
    }
}

/// The path for the shell and for other programs, or `refusal` when they
/// would act on another item.
pub(crate) fn for_shell(path: &Path, refusal: Refusal) -> io::Result<PathBuf> {
    plain(&exact(path)?).ok_or_else(|| refuse(refusal))
}

/// See `platform::real_path`.
pub(crate) fn real(path: &Path) -> Option<PathBuf> {
    let mut parts = path.components();
    // To Win32 `C:` is the current folder on that drive; a person means the drive.
    let drive = matches!((parts.next(), parts.next()), (Some(Component::Prefix(_)), None));
    let mut path = path.as_os_str().to_os_string();
    if drive {
        path.push("\\");
    }
    let path = PathBuf::from(path);
    let real = match exact(&path) {
        Ok(p) => std::fs::canonicalize(p).or_else(|_| std::fs::canonicalize(&path)),
        Err(e) if super::refusal(&e).is_some() => return None,
        // Relative, or with `..`.
        Err(_) => std::fs::canonicalize(&path),
    }
    .ok()?;
    Some(plain(&real).unwrap_or(real))
}
