//! Which conversation a window has open, so that a second Heft window does not go on with the same one: a
//! lock file per conversation, held while it is open. The system lets go of it when the process ends.

use std::fs::{File, TryLockError};
use std::path::PathBuf;

pub struct Claim {
    pub id: String,
    path: PathBuf,
    /// None: the file could not be made; then nothing is guarded.
    file: Option<File>,
}

impl Claim {
    /// None: another window has it.
    pub fn take(id: &str) -> Option<Claim> {
        let dir = crate::prefs::data_dir().join("open");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(id.replace(|c: char| !c.is_ascii_alphanumeric() && c != '-', "_") + ".lock");
        let file = File::options().write(true).create(true).truncate(false).open(&path).ok();
        if file.as_ref().is_some_and(|f| matches!(f.try_lock(), Err(TryLockError::WouldBlock))) {
            return None;
        }
        Some(Claim { id: id.to_string(), path, file })
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        if self.file.is_some() {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
