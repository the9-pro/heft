//! Keyboard actions, key bindings and file operations (open, reveal; removing is in `ai_confirm` and `removal`).

use crate::app::{HeftApp, P_STATUS, P_TOOLBAR};
use crate::i18n::{Arg, tf};
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use heft_core::{NodeId, Tree};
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

    /// Read the tree in the background, however long the scan keeps it.
    pub fn read_tree<R: Send + 'static>(&self, cx: &App, f: impl FnOnce(&Tree) -> R + Send + 'static) -> Option<Task<R>> {
        let tree = self.scan.as_ref()?.tree().clone();
        Some(cx.background_spawn(async move { f(&tree.read()) }))
    }

    /// Go on with the path of `id`: at once when the tree is free, else when the scan lets go of it.
    /// An action the person asked for must not come to nothing because of that.
    pub fn with_path(
        &mut self,
        id: NodeId,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if let Some(p) = self.node_path(id) {
            return then(self, p, window, cx);
        }
        let Some(task) = self.read_tree(cx, move |t| ((id.0 as usize) < t.len()).then(|| t.path(id))) else { return };
        cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
            if let Some(p) = task.await {
                let _ = this.update_in(cx, |this, window, cx| then(this, p, window, cx));
            }
        })
        .detach();
    }

    pub fn copy_path(&mut self, id: NodeId, cx: &mut Context<Self>) {
        if let Some(p) = self.node_path(id) {
            return copy_text(&p, cx);
        }
        let Some(task) = self.read_tree(cx, move |t| ((id.0 as usize) < t.len()).then(|| t.path(id))) else { return };
        cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Some(p) = task.await {
                cx.update(|cx| copy_text(&p, cx));
            }
        })
        .detach();
    }

    pub fn open_node(&mut self, id: NodeId, window: &mut Window, cx: &mut Context<Self>) {
        self.with_path(id, window, cx, |this, p, window, cx| this.open_item(p, window, cx));
    }

    pub fn open_item(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.shell_op(window, cx, move || open_path(&path));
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
                    window.push_notification(tf("op-failed", &[("error", Arg::Str(&crate::i18n::error_text(&e)))]), cx);
                });
            }
        })
        .detach();
    }

    pub fn reveal_node(&mut self, id: NodeId, window: &mut Window, cx: &mut Context<Self>) {
        self.with_path(id, window, cx, |this, p, window, cx| this.reveal_item(p, window, cx));
    }

    pub fn reveal_item(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.shell_op(window, cx, move || reveal_path(&path));
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        match (&self.scan, &self.snap.refresh) {
            (Some(s), _) if !s.is_finished() => s.cancel(),
            // The scan behind a snapshot; `snap_tick` drops it, the snapshot stays.
            (_, Some(s)) if !self.snap.swapping => s.cancel(),
            _ => {}
        }
        self.touch(P_TOOLBAR | P_STATUS, cx);
    }

    /// Esc takes back the nearest thing, one per press: the page on top, the search, the field being
    /// typed in; only then the scan.
    pub fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.upd.open {
            return self.toggle_about(cx);
        }
        let filter = self.filter.clone();
        let cu = &self.ai.cu;
        let mut typing = cu.composer.focus_handle(cx).is_focused(window);
        for input in [&cu.key_input, &cu.agent_model_input, &cu.api_base_input, &cu.api_model_input].into_iter().chain(cu.rename.as_ref().map(|r| &r.1)) {
            typing |= input.focus_handle(cx).is_focused(window);
        }
        // Also with the focus on a row it found.
        if !typing && !self.filter_text.is_empty() {
            self.filter_text.clear();
            filter.update(cx, |s, cx| s.set_value("", window, cx));
            return self.request_rows(cx);
        }
        if typing || filter.focus_handle(cx).is_focused(window) {
            self.focus.focus(window, cx);
        } else {
            self.stop(cx);
        }
    }
}

pub fn copy_text(path: &Path, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(path.to_string_lossy().into_owned()));
}
