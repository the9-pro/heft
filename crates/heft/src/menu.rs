//! Row context menu (native Explorer menu on Windows, our own elsewhere) and
//! privileged access without restarting.

use crate::app::{Elev, HeftApp, P_STATUS, P_TABLE, P_TOOLBAR};
use crate::i18n::{reveal_label, t};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::*;
use heft_core::platform::{self, MenuItem, ShellMenuResult};
use heft_core::{NodeId, elevate};
use std::path::PathBuf;
use std::time::Duration;

const M_SCAN: u32 = 1;
const M_COPY: u32 = 2;
const M_REVEAL: u32 = 3;
const M_TRASH: u32 = 4;
const M_ASK: u32 = 5;

/// Our own menu, used where there is no native one.
pub fn row_menu(menu: PopupMenu, this: WeakEntity<HeftApp>, id: NodeId, is_dir: bool) -> PopupMenu {
    let item = |label: &'static str, f: fn(&mut HeftApp, NodeId, &mut Window, &mut Context<HeftApp>)| {
        let this = this.clone();
        PopupMenuItem::new(label).on_click(move |_, window, cx| {
            let _ = this.update(cx, |app, cx| f(app, id, window, cx));
        })
    };
    let mut m = menu
        .item(item(t("menu-open"), |a, id, w, cx| a.open_node(id, w, cx)))
        .item(item(reveal_label(), |a, id, w, cx| a.reveal_node(id, w, cx)))
        .item(item(t("menu-copy-path"), |a, id, _, cx| a.copy_path(id, cx)));
    if is_dir {
        m = m.item(item(t("menu-scan-folder"), |a, id, _, cx| {
            if let Some(p) = a.node_path(id) {
                a.start_scan(p, cx);
            }
        }));
    }
    m = m.separator().item(item(t("menu-ask-ai"), |a, id, w, cx| a.ai_ask_node(id, w, cx)));
    m.separator()
        .item(item(crate::i18n::t_os("menu-trash", "menu-trash-mac"), |a, id, w, cx| a.confirm_remove(id, false, w, cx)))
        .item(item(t("menu-delete"), |a, id, w, cx| a.confirm_remove(id, true, w, cx)))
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
        let Some(path) = self.node_path(id) else { return };
        let hwnd = window_hwnd(window);
        let extra = vec![
            MenuItem { id: M_SCAN, label: t("menu-scan-folder").into(), separator_before: false, enabled: is_dir },
            MenuItem { id: M_COPY, label: t("menu-copy-path").into(), separator_before: false, enabled: true },
            MenuItem { id: M_REVEAL, label: reveal_label().into(), separator_before: false, enabled: true },
            MenuItem { id: M_ASK, label: t("menu-ask-ai").into(), separator_before: true, enabled: true },
            MenuItem { id: M_TRASH, label: crate::i18n::t_os("menu-trash", "menu-trash-mac").into(), separator_before: true, enabled: true },
        ];
        let epoch = self.scan_epoch;
        let (x, y) = cursor_screen_pos();
        let menu_path = path.clone();
        let task = cx.background_spawn(async move { platform::shell_context_menu(&menu_path, hwnd, x, y, &extra) });
        cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
            let res = task.await;
            let _ = this.update_in(cx, |this, window, cx| this.menu_result(res, epoch, id, path, pos, window, cx));
        })
        .detach();
    }

    #[allow(clippy::too_many_arguments)]
    fn menu_result(
        &mut self,
        res: ShellMenuResult,
        epoch: u64,
        id: NodeId,
        path: PathBuf,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if epoch != self.scan_epoch {
            return;
        }
        match res {
            ShellMenuResult::Extra(M_SCAN) => self.start_scan(path, cx),
            ShellMenuResult::Extra(M_COPY) => self.copy_path(id, cx),
            ShellMenuResult::Extra(M_REVEAL) => self.reveal_node(id, window, cx),
            ShellMenuResult::Extra(M_TRASH) => self.confirm_remove(id, false, window, cx),
            ShellMenuResult::Extra(M_ASK) => self.ai_ask_node(id, window, cx),
            // A shell verb ran: the item may have been deleted or moved away.
            ShellMenuResult::Shell => {
                // Explorer deletes on its own time (confirmation, progress window), so look for a while.
                let gone = {
                    let path = path.clone();
                    cx.background_spawn(async move {
                        for _ in 0..600 {
                            if std::fs::symlink_metadata(&path).is_err() {
                                return true;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(200));
                        }
                        false
                    })
                };
                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    if gone.await {
                        let _ = this.update(cx, |this, cx| this.remove_node(epoch, id, path, cx));
                    }
                })
                .detach();
            }
            ShellMenuResult::Unsupported => {
                // No native menu here: switch to our own for good and replay the click for it.
                self.native_menu = false;
                self.touch(P_TABLE, cx);
                cx.spawn_in(window, async move |_, cx: &mut AsyncWindowContext| {
                    cx.background_executor().timer(Duration::from_millis(40)).await;
                    let _ = cx.update(|window, cx| {
                        let modifiers = Modifiers::default();
                        window.dispatch_event(
                            PlatformInput::MouseDown(MouseDownEvent {
                                button: MouseButton::Right,
                                position: pos,
                                modifiers,
                                click_count: 1,
                                first_mouse: false,
                            }),
                            cx,
                        );
                        window.dispatch_event(
                            PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Right, position: pos, modifiers, click_count: 1 }),
                            cx,
                        );
                    });
                })
                .detach();
            }
            _ => {}
        }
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
        let epoch = self.scan_epoch;
        let task = cx.background_spawn(async move { elevate::request() });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let res = task.await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) if this.scan_epoch == epoch => this.read_denied(cx),
                    Ok(()) => this.set_elev(Elev::Idle, cx),
                    Err(_) => this.set_elev(Elev::Declined, cx),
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
