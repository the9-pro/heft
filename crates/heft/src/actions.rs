//! Keyboard actions, key bindings and file operations (open, reveal, trash, delete).

use crate::app::{HeftApp, P_HOVER, P_STATUS};
use crate::i18n::{Arg, t, t_os, tf};
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use heft_core::NodeId;
use heft_core::platform;
use std::io;
use std::path::{Path, PathBuf};

actions!(
    heft,
    [
        SelectUp, SelectDown, SelectLeft, SelectRight, SelectHome, SelectEnd, SelectPageUp,
        SelectPageDown, Activate, TrashSelected, CopyPath, Rescan, StopScan, ChooseFolder
    ]
);

pub const TREE_CTX: &str = "HeftTree";
pub const APP_CTX: &str = "Heft";

pub fn bind_keys(cx: &mut App) {
    let tree = Some(TREE_CTX);
    let app = Some(APP_CTX);
    cx.bind_keys([
        KeyBinding::new("up", SelectUp, tree),
        KeyBinding::new("down", SelectDown, tree),
        KeyBinding::new("left", SelectLeft, tree),
        KeyBinding::new("right", SelectRight, tree),
        KeyBinding::new("home", SelectHome, tree),
        KeyBinding::new("end", SelectEnd, tree),
        KeyBinding::new("pageup", SelectPageUp, tree),
        KeyBinding::new("pagedown", SelectPageDown, tree),
        KeyBinding::new("enter", Activate, tree),
        KeyBinding::new("delete", TrashSelected, tree),
        KeyBinding::new(if cfg!(target_os = "macos") { "cmd-c" } else { "ctrl-c" }, CopyPath, tree),
        KeyBinding::new("f5", Rescan, app),
        KeyBinding::new("escape", StopScan, app),
        KeyBinding::new(if cfg!(target_os = "macos") { "cmd-o" } else { "ctrl-o" }, ChooseFolder, app),
    ]);
    #[cfg(target_os = "macos")]
    cx.bind_keys([KeyBinding::new("cmd-backspace", TrashSelected, tree)]);
}

/// Open with the default app; falls back to the shell when the core lacks it.
pub fn open_path(path: &Path) -> io::Result<()> {
    platform::open(path).or_else(|e| {
        if e.kind() != io::ErrorKind::Unsupported {
            return Err(e);
        }
        #[cfg(windows)]
        let r = std::process::Command::new("explorer").arg(path).spawn();
        #[cfg(not(windows))]
        let r = std::process::Command::new("open").arg(path).spawn();
        r.map(|_| ())
    })
}

pub fn reveal_path(path: &Path) -> io::Result<()> {
    platform::reveal(path).or_else(|e| {
        if e.kind() != io::ErrorKind::Unsupported {
            return Err(e);
        }
        #[cfg(windows)]
        let r = {
            use std::os::windows::process::CommandExt;
            let mut arg = std::ffi::OsString::from("/select,\"");
            arg.push(path.as_os_str());
            arg.push("\"");
            std::process::Command::new("explorer").raw_arg(arg).spawn()
        };
        #[cfg(not(windows))]
        let r = std::process::Command::new("open").arg("-R").arg(path).spawn();
        r.map(|_| ())
    })
}

impl HeftApp {
    pub fn node_path(&self, id: NodeId) -> Option<PathBuf> {
        self.with_tree(|t| ((id.0 as usize) < t.len()).then(|| t.path(id))).flatten()
    }

    pub fn copy_path(&mut self, id: NodeId, cx: &mut Context<Self>) {
        if let Some(p) = self.node_path(id) {
            cx.write_to_clipboard(ClipboardItem::new_string(p.to_string_lossy().into_owned()));
        }
    }

    pub fn open_node(&mut self, id: NodeId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = self.node_path(id) {
            self.shell_op(window, cx, move || open_path(&p));
        }
    }

    /// Open and reveal go through the shell, which pumps window messages while
    /// it starts the other program. On the UI thread that re-enters the window
    /// procedure in the middle of an event and aborts the app, so they run on
    /// a background thread and only a failure comes back.
    fn shell_op(&mut self, window: &mut Window, cx: &mut Context<Self>, op: impl FnOnce() -> io::Result<()> + Send + 'static) {
        let task = cx.background_spawn(async move { op() });
        cx.spawn_in(window, async move |this, cx| {
            if let Err(e) = task.await {
                let _ = this.update_in(cx, |_, window, cx| {
                    window.push_notification(tf("op-failed", &[("error", Arg::Str(&e.to_string()))]), cx);
                });
            }
        })
        .detach();
    }

    pub fn reveal_node(&mut self, id: NodeId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = self.node_path(id) {
            self.shell_op(window, cx, move || reveal_path(&p));
        }
    }

    /// Ask for confirmation, then trash or delete on a background thread and
    /// drop the node from the tree on success.
    pub fn confirm_remove(&mut self, id: NodeId, permanent: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.rows.first().is_some_and(|r| r.id == id) {
            return;
        }
        let Some(path) = self.node_path(id) else { return };
        let this = cx.entity().downgrade();
        let title = if permanent { t("remove-delete-title") } else { t_os("remove-trash-title", "remove-trash-title-mac") };
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let this = this.clone();
            let path = path.clone();
            let desc = gpui_kit::component::v_flex()
                .gap(px(10.))
                .child(path.display().to_string())
                .children(permanent.then(|| t("remove-cannot-undo")))
                .children(crate::ai_confirm::exe_warning(std::slice::from_ref(&path), cx));
            let ok = if permanent { t("remove-delete-ok") } else { t_os("remove-trash-ok", "remove-trash-ok-mac") };
            alert.title(title).description(desc).confirm().ok_text(ok).cancel_text(t("cancel")).on_ok(move |_, window, cx| {
                let path = path.clone();
                let _ = this.update(cx, |this, cx| this.remove_paths(vec![(id, path)], permanent, window, cx));
                true
            })
        });
    }

    /// Drop a deleted node from the tree, but only if the same scan is still
    /// shown and the id still names that path. The write lock is taken on a
    /// background thread so the UI never waits for it.
    pub fn remove_node(&mut self, epoch: u64, id: NodeId, path: PathBuf, cx: &mut Context<Self>) {
        if epoch != self.scan_epoch {
            return;
        }
        let Some(scan) = self.scan.as_ref() else { return };
        let remover = scan.remover();
        let removed = path.clone();
        let task = cx.background_spawn(async move { remover.remove(id, &removed) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let Some(parent) = task.await else { return };
            let _ = this.update(cx, |this, cx| {
                if this.scan_epoch != epoch {
                    return;
                }
                if this.selected == Some(id) {
                    this.selected = Some(parent);
                }
                this.ai_removed(std::slice::from_ref(&path));
                if this.snap.refresh.is_some() {
                    this.snap.removed.push(path.clone());
                }
                this.save_snapshot();
                // The counters in the status bar lost the removed subtree as well.
                if let Some(scan) = &this.scan {
                    this.progress = scan.progress();
                }
                this.request_rows(cx);
                this.request_map(cx);
                this.refresh_stats(cx);
                this.touch(P_HOVER | P_STATUS, cx);
            });
        })
        .detach();
    }
}
