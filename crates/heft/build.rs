//! Embeds the application icon and version info into the Windows executable,
//! and the version into every build: `HEFT_SEMVER` is the Cargo.toml version
//! for a build of its release tag `vX.Y.Z`, else `X.Y.Z-dev`; `HEFT_GIT` the
//! short hash ("+" for uncommitted changes), `HEFT_BUILT` the build time.
//! The icon is assets/brand/heft.ico: replacing the file and rebuilding changes it.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    println!("cargo:rerun-if-changed=../../assets/brand/heft.ico");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_NAME");
    // Run again on a commit, a tag or a source change, so the hash and the time are those of this build.
    for dir in ["src", "../heft-core/src", "../heft-ai/src", "../dsh-qjs/src"] {
        println!("cargo:rerun-if-changed={dir}");
    }
    for p in ["HEAD", "refs/heads", "refs/tags", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", p]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let hash = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty());
    println!("cargo:rustc-env=HEFT_GIT={hash}{}", if dirty && !hash.is_empty() { "+" } else { "" });
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    println!("cargo:rustc-env=HEFT_BUILT={now}");
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let tag = format!("v{version}");
    let release = std::env::var("GITHUB_REF_NAME").is_ok_and(|r| r == tag)
        || !dirty && git(&["tag", "--points-at", "HEAD"]).is_some_and(|t| t.lines().any(|l| l.trim() == tag));
    println!("cargo:rustc-env=HEFT_SEMVER={version}{}", if release { "" } else { "-dev" });
    // The DLLs the exe is linked to come from System32 only. Its own folder (Downloads, say) is searched
    // first otherwise, and the elevated helper would run a planted DLL as administrator.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/brand/heft.ico");
        res.set("ProductName", "The9Pro Heft");
        res.set("FileDescription", "The9Pro Heft");
        res.set("CompanyName", "the9pro");
        res.set("LegalCopyright", "Copyright (c) 2026 the9pro. MIT License.");
        res.set("InternalName", "heft");
        res.set("OriginalFilename", "heft.exe");
        res.set("Comments", "Disk space analyzer. https://heft.the9.pro");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon resource not embedded: {e}");
        }
    }
}
