//! Row context menu (native Explorer menu on Windows, our own elsewhere) and
//! privileged access without restarting.

use crate::actions::copy_text;
use crate::app::{Elev, HeftApp, P_STATUS, P_TABLE, P_TOOLBAR};
use crate::i18n::{reveal_label, t};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use heft_core::platform::{self, MenuItem, Refusal, ShellMenuResult};
use heft_core::{NodeId, NodeKind, Tree, elevate};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const M_SCAN: u32 = 1;
const M_COPY: u32 = 2;
const M_REVEAL: u32 = 3;
const M_TRASH: u32 = 4;
const M_ASK: u32 = 5;

/// A folder the scan did not enter because another disk is mounted there, or
/// because it is a second way to a folder listed elsewhere (macOS). It shows as
/// empty, but removing it would remove what is behind it. On Windows only the
/// link itself goes.
pub fn other_disk(t: &Tree, id: NodeId) -> bool {
    let n = t.get(id);
    !cfg!(windows) && n.flags.boundary && n.kind == NodeKind::Dir
}

/// Our own menu, used where there is no native one.
pub fn row_menu(menu: PopupMenu, this: WeakEntity<HeftApp>, id: NodeId, is_dir: bool, cx: &mut App) -> PopupMenu {
    // Asked now: while the menu is open a refresh can replace the tree, and `id` is another item then.
    let (path, epoch) = this.update(cx, |app, _| (app.node_path(id), app.scan_epoch)).unwrap_or_default();
    let item = |label: &'static str, f: fn(&mut HeftApp, PathBuf, &mut Window, &mut Context<HeftApp>)| {
        let (this, path) = (this.clone(), path.clone());
        PopupMenuItem::new(label).on_click(move |_, window, cx| {
            let _ = this.update(cx, |app, cx| match path.clone() {
                Some(p) => f(app, p, window, cx),
                None if app.scan_epoch == epoch => app.with_path(id, window, cx, f),
                None => {}
            });
        })
    };
    let mut m = menu
        .item(item(t("menu-open"), |a, p, w, cx| a.open_item(p, w, cx)))
        .item(item(reveal_label(), |a, p, w, cx| a.reveal_item(p, w, cx)))
        .item(item(t("menu-copy-path"), |_, p, _, cx| copy_text(&p, cx)));
    if is_dir {
        m = m.item(item(t("menu-scan-folder"), |a, p, _, cx| a.start_scan(p, cx)));
    }
    m = m.separator().item(item(t("menu-ask-ai"), |a, p, w, cx| a.ai_ask_path(p, w, cx)));
    m.separator()
        .item(item(crate::i18n::t_os("menu-trash", "menu-trash-mac"), |a, p, w, cx| a.confirm_remove_path(p, false, w, cx)))
        .item(item(t("menu-delete"), |a, p, w, cx| a.confirm_remove_path(p, true, w, cx)))
}

#[cfg(windows)]
fn window_hwnd(window: &Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

#[cfg(not(windows))]
fn window_hwnd(_: &Window) -> isize {
    0
}

/// Where the pointer is on the screen, in physical pixels: the menu opens there.
#[cfg(windows)]
fn cursor_screen_pos() -> (i32, i32) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut pt) };
    (pt.x, pt.y)
}

#[cfg(not(windows))]
fn cursor_screen_pos() -> (i32, i32) {
    (0, 0)
}

impl HeftApp {
    /// Show the native shell menu with our items on top. The core builds and
    /// runs it on a thread of its own (shell extensions load slowly and the
    /// menu is modal); a background task waits for the choice, so the window
    /// keeps rendering while the menu is open.
    pub fn native_row_menu(&mut self, id: NodeId, is_dir: bool, pos: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        if self.own_menu_for.take().is_some() {
            self.touch(P_TABLE, cx);
        }
        let epoch = self.scan_epoch;
        self.with_path(id, window, cx, move |this, path, window, cx| this.native_path_menu((epoch, id), path, is_dir, pos, window, cx));
    }

    fn native_path_menu(&mut self, row: (u64, NodeId), path: PathBuf, is_dir: bool, pos: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let hwnd = window_hwnd(window);
        let extra = vec![
            MenuItem { id: M_SCAN, label: t("menu-scan-folder").into(), separator_before: false, enabled: is_dir },
            MenuItem { id: M_COPY, label: t("menu-copy-path").into(), separator_before: false, enabled: true },
            MenuItem { id: M_REVEAL, label: reveal_label().into(), separator_before: false, enabled: true },
            MenuItem { id: M_ASK, label: t("menu-ask-ai").into(), separator_before: true, enabled: true },
            MenuItem { id: M_TRASH, label: crate::i18n::t_os("menu-trash", "menu-trash-mac").into(), separator_before: true, enabled: true },
        ];
        let root = self.root_path.clone();
        let (x, y) = cursor_screen_pos();
        let menu_path = path.clone();
        let task = cx.background_spawn(async move { platform::shell_context_menu(&menu_path, hwnd, x, y, &extra) });
        cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
            let res = task.await;
            let _ = this.update_in(cx, |this, window, cx| match res {
                // A shell verb ran: the item may have been deleted or moved away.
                ShellMenuResult::Shell => this.watch_gone(root, path, cx),
                res => this.menu_result(res, row, root, path, pos, window, cx),
            });
        })
        .detach();
    }

    /// `row`: the scan epoch and the node the menu was opened on.
    #[allow(clippy::too_many_arguments)]
    fn menu_result(
        &mut self,
        res: ShellMenuResult,
        row: (u64, NodeId),
        root: Option<PathBuf>,
        path: PathBuf,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // By path, not by node: a refresh may have replaced the tree while the menu was open.
        match res {
            ShellMenuResult::Extra(M_SCAN) => self.start_scan(path, cx),
            ShellMenuResult::Extra(M_COPY) => copy_text(&path, cx),
            ShellMenuResult::Extra(M_REVEAL) => self.reveal_item(path, window, cx),
            ShellMenuResult::Extra(M_TRASH) => self.confirm_remove_path(path, false, window, cx),
            ShellMenuResult::Extra(M_ASK) => self.ai_ask_path(path, window, cx),
            ShellMenuResult::Failed => {
                // No menu for this one item: it is gone, protected, or has a name the shell cannot address.
                let asked = path.clone();
                let gone = cx.background_spawn(async move { platform::gone(&asked) });
                cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
                    let gone = gone.await;
                    let _ = this.update_in(cx, |this, window, cx| {
                        if gone && this.root_path == root {
                            window.push_notification(t("item-gone"), cx);
                            this.drop_removed(vec![path], cx);
                        } else if !gone && row.0 == this.scan_epoch {
                            this.own_menu_for = Some(row);
                            this.replay_right_click(pos, window, cx);
                        }
                    });
                })
                .detach();
            }
            ShellMenuResult::Unsupported if row.0 == self.scan_epoch => {
                // No native menu here: switch to our own for good.
                self.native_menu = false;
                self.replay_right_click(pos, window, cx);
            }
            _ => {}
        }
    }

    /// The right click again, for our own menu, once the row carries it.
    fn replay_right_click(&mut self, pos: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        self.touch(P_TABLE, cx);
        cx.spawn_in(window, async move |_, cx: &mut AsyncWindowContext| {
            cx.background_executor().timer(Duration::from_millis(40)).await;
            let _ = cx.update(|window, cx| {
                let (button, modifiers) = (MouseButton::Right, Modifiers::default());
                let down = MouseDownEvent { button, position: pos, modifiers, click_count: 1, first_mouse: false };
                window.dispatch_event(PlatformInput::MouseDown(down), cx);
                window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position: pos, modifiers, click_count: 1 }), cx);
            });
        })
        .detach();
    }

    /// Whether a right click on this row opens the system's menu.
    pub fn native_menu_for(&self, id: NodeId) -> bool {
        self.native_menu && self.own_menu_for != Some((self.scan_epoch, id))
    }

    /// After a command of the Explorer menu, which may delete the item: Explorer
    /// asks first and shows its progress, and a big folder takes long. Look until
    /// the item is gone or another folder than `root` is opened, less often after a while.
    fn watch_gone(&mut self, root: Option<PathBuf>, path: PathBuf, cx: &mut Context<Self>) {
        if self.root_path != root || !self.watched.insert(path.clone()) {
            return;
        }
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let since = Instant::now();
            loop {
                let asked = path.clone();
                let gone = cx.background_executor().spawn(async move { platform::gone(&asked) }).await;
                let done = this.update(cx, |this, cx| {
                    let left = this.root_path != root;
                    if left || gone {
                        this.watched.remove(&path);
                    }
                    if gone && !left {
                        this.drop_removed(vec![path.clone()], cx);
                    }
                    left || gone
                });
                if done.unwrap_or(true) {
                    return;
                }
                let pause = if since.elapsed() < Duration::from_secs(120) { 200 } else { 5000 };
                cx.background_executor().timer(Duration::from_millis(pause)).await;
            }
        })
        .detach();
    }

    /// Get privileged access (one UAC prompt, no restart) and re-read only the
    /// directories that were denied; the tree, selection and scroll stay.
    /// On macOS there is no prompt: after granting Full Disk Access the same
    /// action re-reads the denied folders.
    pub fn elevate(&mut self, cx: &mut Context<Self>) {
        if self.scan.is_none() {
            return;
        }
        if elevate::active() || cfg!(not(windows)) {
            self.read_denied(cx);
            return;
        }
        if !elevate::available() || self.elev == Elev::Waiting {
            return;
        }
        self.set_elev(Elev::Waiting, cx);
        let task = cx.background_spawn(async move { crate::crash::guard(elevate::request) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let res = task.await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    // Also when another tree is shown by now: its denied folders are just as wanted.
                    Some(Ok(())) if this.scan.is_some() => this.read_denied(cx),
                    Some(Ok(())) => this.set_elev(Elev::Idle, cx),
                    // ERROR_CANCELLED: "No" in the prompt.
                    Some(Err(e)) if e.raw_os_error() == Some(1223) => this.set_elev(Elev::Declined, cx),
                    Some(Err(e)) if matches!(platform::refusal(&e), Some(Refusal::Replaced)) => this.set_elev(Elev::Restart, cx),
                    Some(Err(e)) => {
                        eprintln!("[elevate] {e}");
                        this.set_elev(Elev::Failed, cx);
                    }
                    None => this.set_elev(Elev::Failed, cx),
                }
            });
        })
        .detach();
    }

    /// Re-read the failed folders now, or as soon as the running scan ends
    /// (the core refuses while it runs; folders the scan reaches from now on
    /// already go through the helper). The status only says "reading" when a
    /// pass really started.
    pub fn read_denied(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        let started = scan.rescan_denied();
        self.pending_rescan = !started && !scan.is_finished();
        if started {
            // The timer must see this pass end, even when it is over before the next look.
            self.progress.finished = false;
        }
        let state = if started {
            Elev::Reading
        } else if self.pending_rescan {
            Elev::Queued
        } else {
            Elev::Idle
        };
        self.set_elev(state, cx);
    }

    fn set_elev(&mut self, state: Elev, cx: &mut Context<Self>) {
        self.elev = state;
        self.elev_at = std::time::Instant::now();
        self.touch(P_STATUS | P_TOOLBAR, cx);
    }
}
