//! Heft's data folder, and the provider and key saved there, so another app of the same user can
//! start with them. Only reads: Heft's files are never written from here.

use crate::providers::{ApiConf, ApiProvider};
use serde_json::Value;
use std::path::PathBuf;

/// Heft's per-user data folder: %LOCALAPPDATA%\Heft, ~/Library/Application Support/Heft.
/// HEFT_DATA_DIR overrides it (a fresh profile for tests).
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("HEFT_DATA_DIR") {
        return PathBuf::from(d);
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("Heft")
}

/// The provider chosen in Heft's settings (`api` in assistant.json), if Heft has saved one.
pub fn saved_api() -> Option<ApiConf> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(data_dir().join("assistant.json")).ok()?).ok()?;
    serde_json::from_value(v.get("api")?.clone()).ok()
}

/// The key Heft's engine keeps for `conf`'s provider.
pub fn saved_key(conf: &ApiConf) -> Option<String> {
    let engine = data_dir().join("engine");
    let want = conf.provider.info().key_ref;
    // Heft stored the DeepSeek key as DEEPSEEK_API_KEY before it moved to the official route's name.
    dsh_qjs::stored_credential(&engine, want).or_else(|| (conf.provider == ApiProvider::DeepSeek).then(|| dsh_qjs::stored_credential(&engine, "DEEPSEEK_API_KEY")).flatten())
}
