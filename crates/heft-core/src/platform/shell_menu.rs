//! The Explorer context menu for a path: IContextMenu obtained through
//! SHParseDisplayName / SHBindToParent / IShellFolder::GetUIObjectOf, shown
//! with TrackPopupMenuEx below the caller's own items.
//!
//! windows-sys has no COM interfaces, so the three interfaces used here are
//! called through their vtables by slot number. Owner-drawn submenus ("Send
//! to", "Open with", 7-Zip) work because the owner window is subclassed
//! while the menu is open and its menu messages go to IContextMenu2/3.
//!
//! Everything runs on one dedicated thread ("heft-shell-menu", a
//! single-threaded apartment with its own hidden owner window): loading the
//! shell extensions takes anything from a few to hundreds of milliseconds
//! and the menu is modal, and neither may stall the caller's UI thread. The
//! thread lives as long as the process and keeps pumping messages, because
//! shell verbs can leave windows behind that go on living after the menu.

use super::{MenuItem, Refusal, ShellMenuResult, names};
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

type Hwnd = *mut c_void;
type Hmenu = *mut c_void;
type Com = *mut c_void;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const IID_ISHELLFOLDER: Guid = Guid(0x000214E6, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_ICONTEXTMENU: Guid = Guid(0x000214E4, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_ICONTEXTMENU2: Guid = Guid(0x000214F4, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_ICONTEXTMENU3: Guid = Guid(0xBCFCE0A0, 0xEC17, 0x11D0, [0x8D, 0x10, 0x00, 0xA0, 0xC9, 0x0F, 0x27, 0x19]);

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

/// CMINVOKECOMMANDINFOEX.
#[repr(C)]
struct InvokeInfo {
    cb_size: u32,
    mask: u32,
    hwnd: Hwnd,
    verb: *const u8,
    parameters: *const u8,
    directory: *const u8,
    show: i32,
    hot_key: u32,
    icon: *mut c_void,
    title: *const u8,
    verb_w: *const u16,
    parameters_w: *const u16,
    directory_w: *const u16,
    title_w: *const u16,
    invoke_at: Point,
}

type SubclassProc = unsafe extern "system" fn(Hwnd, u32, usize, isize, usize, usize) -> isize;

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHParseDisplayName(name: *const u16, bind_ctx: Com, pidl: *mut *mut c_void, sfgao_in: u32, sfgao_out: *mut u32) -> i32;
    fn SHBindToParent(pidl: *const c_void, iid: *const Guid, out: *mut Com, last: *mut *const c_void) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *const c_void, co_init: u32) -> i32;
    fn CoTaskMemFree(p: *const c_void);
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: Hwnd, proc_: SubclassProc, id: usize, data: usize) -> i32;
    fn RemoveWindowSubclass(hwnd: Hwnd, proc_: SubclassProc, id: usize) -> i32;
    fn DefSubclassProc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreatePopupMenu() -> Hmenu;
    fn DestroyMenu(menu: Hmenu) -> i32;
    fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, text: *const u16) -> i32;
    fn GetMenuItemCount(menu: Hmenu) -> i32;
    fn TrackPopupMenuEx(menu: Hmenu, flags: u32, x: i32, y: i32, hwnd: Hwnd, params: *const c_void) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: *mut c_void,
        param: *const c_void,
    ) -> Hwnd;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn GetForegroundWindow() -> Hwnd;
    fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn GetKeyState(key: i32) -> i16;
}

/// MSG.
#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
}

const PM_REMOVE: u32 = 1;
const COINIT_APARTMENTTHREADED: u32 = 2;
const MF_STRING: u32 = 0;
const MF_GRAYED: u32 = 1;
const MF_SEPARATOR: u32 = 0x800;
const TPM_RIGHTBUTTON: u32 = 2;
const TPM_RETURNCMD: u32 = 0x100;
const WS_POPUP: u32 = 0x8000_0000;
const WM_NULL: u32 = 0;
const WM_DRAWITEM: u32 = 0x2B;
const WM_MEASUREITEM: u32 = 0x2C;
const WM_INITMENUPOPUP: u32 = 0x117;
const WM_MENUCHAR: u32 = 0x120;
const CMF_NORMAL: u32 = 0;
const CMF_EXPLORE: u32 = 4;
const CMF_EXTENDEDVERBS: u32 = 0x100;
const CMIC_MASK_UNICODE: u32 = 0x4000;
const CMIC_MASK_PTINVOKE: u32 = 0x2000_0000;
const CMIC_MASK_SHIFT_DOWN: u32 = 0x1000_0000;
const CMIC_MASK_CONTROL_DOWN: u32 = 0x4000_0000;
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const SW_SHOWNORMAL: i32 = 1;
/// Shell commands get ids from here up; the caller's ids stay below.
const SHELL_FIRST: u32 = 0x1000;
const SHELL_LAST: u32 = 0x7FFF;
const SUBCLASS_ID: usize = 0x4845_4654; // "HEFT"

/// Function pointer in slot `index` of a COM object's vtable.
unsafe fn slot<F: Copy>(obj: Com, index: usize) -> F {
    unsafe {
        let vtable = *(obj as *const *const *const c_void);
        std::mem::transmute_copy(&*vtable.add(index))
    }
}

unsafe fn release(obj: Com) {
    if !obj.is_null() {
        let f: unsafe extern "system" fn(Com) -> u32 = unsafe { slot(obj, 2) };
        unsafe { f(obj) };
    }
}

unsafe fn query(obj: Com, iid: &Guid) -> Com {
    let f: unsafe extern "system" fn(Com, *const Guid, *mut Com) -> i32 = unsafe { slot(obj, 0) };
    let mut out = null_mut();
    if unsafe { f(obj, iid, &mut out) } < 0 { null_mut() } else { out }
}

/// The interfaces that get the owner window's menu messages.
struct Forward {
    menu2: Com,
    menu3: Com,
}

unsafe extern "system" fn subclass(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize, _id: usize, data: usize) -> isize {
    let fw = unsafe { &*(data as *const Forward) };
    // Draw and measure messages with a control id belong to controls, not menus.
    let ours = match msg {
        WM_INITMENUPOPUP | WM_MENUCHAR => true,
        WM_DRAWITEM | WM_MEASUREITEM => wparam == 0,
        _ => false,
    };
    if ours && !fw.menu3.is_null() {
        // IContextMenu3::HandleMenuMsg2
        let f: unsafe extern "system" fn(Com, u32, usize, isize, *mut isize) -> i32 = unsafe { slot(fw.menu3, 7) };
        let mut result = 0isize;
        if unsafe { f(fw.menu3, msg, wparam, lparam, &mut result) } >= 0 {
            return if msg == WM_MENUCHAR || msg == WM_INITMENUPOPUP { result } else { 1 };
        }
    } else if ours && !fw.menu2.is_null() && msg != WM_MENUCHAR {
        // IContextMenu2::HandleMenuMsg
        let f: unsafe extern "system" fn(Com, u32, usize, isize) -> i32 = unsafe { slot(fw.menu2, 6) };
        if unsafe { f(fw.menu2, msg, wparam, lparam) } >= 0 {
            return if msg == WM_INITMENUPOPUP { 0 } else { 1 };
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

/// A shell verb is running on the menu thread.
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn busy() -> bool {
    BUSY.load(Ordering::Acquire)
}

struct Request {
    path: PathBuf,
    app_hwnd: isize,
    x: i32,
    y: i32,
    extra: Vec<MenuItem>,
    reply: mpsc::Sender<ShellMenuResult>,
}

/// Show the menu on the menu thread and wait for the choice. Blocks the
/// caller until the menu closes, so call it from a background thread.
/// `app_hwnd` (may be 0) gets the keyboard focus back afterwards.
pub fn show(path: &Path, app_hwnd: isize, x: i32, y: i32, extra: &[MenuItem]) -> ShellMenuResult {
    static TX: OnceLock<Mutex<mpsc::Sender<Request>>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("heft-shell-menu".into()).spawn(move || menu_thread(rx)).expect("spawn menu thread");
        Mutex::new(tx)
    });
    let (reply, result) = mpsc::channel();
    let req = Request { path: path.to_path_buf(), app_hwnd, x, y, extra: extra.to_vec(), reply };
    if tx.lock().unwrap_or_else(|e| e.into_inner()).send(req).is_err() {
        return ShellMenuResult::Unsupported;
    }
    result.recv().unwrap_or(ShellMenuResult::Unsupported)
}

fn menu_thread(rx: mpsc::Receiver<Request>) {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED);
        // Owns every menu: the menu loop and the subclass must be on the thread of the owner window.
        let class = wide("STATIC");
        let owner = CreateWindowExW(0, class.as_ptr(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), null_mut(), null());
        loop {
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(req) => {
                    let result = show_one(&req, owner);
                    let _ = req.reply.send(result);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            // Windows that shell verbs left on this thread.
            let mut msg: Msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

unsafe fn show_one(req: &Request, owner: Hwnd) -> ShellMenuResult {
    unsafe {
        let t0 = Instant::now();
        let abs = if req.path.is_absolute() { Ok(req.path.clone()) } else { std::path::absolute(&req.path) };
        let Ok(path) = abs.and_then(|p| names::for_shell(&p, Refusal::ShellName)) else { return ShellMenuResult::Failed };
        let name = wide(path);
        let mut pidl: *mut c_void = null_mut();
        if SHParseDisplayName(name.as_ptr(), null_mut(), &mut pidl, 0, null_mut()) < 0 || pidl.is_null() {
            return ShellMenuResult::Failed;
        }
        let result = show_for(pidl, owner, req.x, req.y, &req.extra, t0);
        CoTaskMemFree(pidl);
        // The hidden owner took the keyboard focus for the menu. Give it back
        // to the application, unless a shell verb opened a window of its own.
        if req.app_hwnd != 0 && GetForegroundWindow() == owner {
            SetForegroundWindow(req.app_hwnd as Hwnd);
        }
        result
    }
}

unsafe fn show_for(pidl: *const c_void, owner: Hwnd, x: i32, y: i32, extra: &[MenuItem], t0: Instant) -> ShellMenuResult {
    unsafe {
        let mut folder: Com = null_mut();
        // `child` points into `pidl`.
        let mut child: *const c_void = null();
        if SHBindToParent(pidl, &IID_ISHELLFOLDER, &mut folder, &mut child) < 0 || folder.is_null() {
            return ShellMenuResult::Failed;
        }
        // IShellFolder::GetUIObjectOf
        let get_ui: unsafe extern "system" fn(Com, Hwnd, u32, *const *const c_void, *const Guid, *mut u32, *mut Com) -> i32 = slot(folder, 10);
        let mut menu1: Com = null_mut();
        let hr = get_ui(folder, owner, 1, &child, &IID_ICONTEXTMENU, null_mut(), &mut menu1);
        release(folder);
        if hr < 0 || menu1.is_null() {
            return ShellMenuResult::Failed;
        }
        let fw = Forward { menu2: query(menu1, &IID_ICONTEXTMENU2), menu3: query(menu1, &IID_ICONTEXTMENU3) };

        let hmenu = CreatePopupMenu();
        for (i, item) in extra.iter().enumerate() {
            if item.separator_before && i > 0 {
                AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
            }
            let label = wide(&item.label);
            AppendMenuW(hmenu, if item.enabled { MF_STRING } else { MF_STRING | MF_GRAYED }, item.id as usize, label.as_ptr());
        }
        if !extra.is_empty() {
            AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
        }
        let own_items = GetMenuItemCount(hmenu).max(0);
        let shift = GetKeyState(VK_SHIFT) < 0;
        let flags = CMF_NORMAL | CMF_EXPLORE | if shift { CMF_EXTENDEDVERBS } else { 0 };
        // IContextMenu::QueryContextMenu
        let query_menu: unsafe extern "system" fn(Com, Hmenu, u32, u32, u32, u32) -> i32 = slot(menu1, 3);
        let hr = query_menu(menu1, hmenu, own_items as u32, SHELL_FIRST, SHELL_LAST, flags);
        if std::env::var_os("HEFT_MENU_DEBUG").is_some() {
            eprintln!(
                "shell menu: QueryContextMenu {hr:#x}, {} items ({own_items} own), built in {:.1} ms",
                GetMenuItemCount(hmenu),
                t0.elapsed().as_secs_f64() * 1000.
            );
        }
        let mut result = ShellMenuResult::Failed;
        if hr >= 0 {
            // The owner must be the foreground window, or the menu does not
            // close when the user clicks elsewhere.
            SetForegroundWindow(owner);
            let subclassed = SetWindowSubclass(owner, subclass, SUBCLASS_ID, &fw as *const Forward as usize) != 0;
            let cmd = TrackPopupMenuEx(hmenu, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, owner, null()) as u32;
            // Lets the menu loop finish cleanly when nothing was chosen (see TrackPopupMenu remarks).
            PostMessageW(owner, WM_NULL, 0, 0);
            if subclassed {
                RemoveWindowSubclass(owner, subclass, SUBCLASS_ID);
            }
            result = if cmd == 0 {
                ShellMenuResult::Cancelled
            } else if cmd < SHELL_FIRST {
                ShellMenuResult::Extra(cmd)
            } else {
                let verb = (cmd - SHELL_FIRST) as usize;
                let mut mask = CMIC_MASK_UNICODE | CMIC_MASK_PTINVOKE;
                if GetKeyState(VK_SHIFT) < 0 {
                    mask |= CMIC_MASK_SHIFT_DOWN;
                }
                if GetKeyState(VK_CONTROL) < 0 {
                    mask |= CMIC_MASK_CONTROL_DOWN;
                }
                let info = InvokeInfo {
                    cb_size: size_of::<InvokeInfo>() as u32,
                    mask,
                    hwnd: owner,
                    // MAKEINTRESOURCE: the command offset in place of a verb string.
                    verb: verb as *const u8,
                    parameters: null(),
                    directory: null(),
                    show: SW_SHOWNORMAL,
                    hot_key: 0,
                    icon: null_mut(),
                    title: null(),
                    verb_w: verb as *const u16,
                    parameters_w: null(),
                    directory_w: null(),
                    title_w: null(),
                    invoke_at: Point { x, y },
                };
                // IContextMenu::InvokeCommand
                let invoke: unsafe extern "system" fn(Com, *const InvokeInfo) -> i32 = slot(menu1, 4);
                // Explorer's delete works in here, on this thread, until its progress window closes.
                BUSY.store(true, Ordering::Release);
                invoke(menu1, &info);
                BUSY.store(false, Ordering::Release);
                ShellMenuResult::Shell
            };
        }
        DestroyMenu(hmenu);
        release(fw.menu3);
        release(fw.menu2);
        release(menu1);
        result
    }
}
